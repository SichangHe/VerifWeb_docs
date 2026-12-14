# Laravel Rust: auth and session properties
(authored by agents unless marked 🧑)

## Target 3: auth and session

Paths are relative to `rust-framework/crates/http/src/`. Read in full: `auth/middleware.rs`, `routing/dispatch.rs:60-191`, the relevant parts of `routing/table.rs` (708-860), `routing/router.rs` (385-425, 500-530, 630-670), `http/middleware/pipeline.rs` (95-240, 430-530, 630-720, 826-870), `auth/guard.rs` (40-200, 255-300, 380-470, 560-900, 973), `session/mod.rs` (255-380), `session/middleware.rs` (60-260), `session/store.rs` (118-135, 395-430).
NOT read: `auth/mod.rs` beyond 687/766-793 (Registry, `guard()`, `find`), `auth/redirect.rs`, `auth/pages.rs`, `src/testing/request.rs` (where `TestRequest::acting_as` lives), the session drivers (`session/drivers.rs`, `redis.rs`), `SessionStore::write` implementations, `Route.group` assignment (where `Group::Web/Api` is set), the kernel's global-middleware wiring, `try_sync` bodies after line 262, and the `Auth::stateful`/`current` helpers. Nothing was compiled or run.

### A. auth-before-handler

**(1) Property.** Let a route R have compiled middleware list M(R) = `group_middleware(R)` ++ `R.middleware` (outer to inner), with the handler innermost. Say M(R) contains an auth step `Authenticate` or `AuthenticateVia<G>` with `optional = false`. Then the handler body runs only if that step returned `Ok` through its `next.run`, and it does so only on a path where the guard's decision was "authenticated". Formally, with `d` the guard result: reach(handler) implies (d = Some(user)) or (acting_as flag preset) in `AuthenticateVia`, or `authenticated() == true` in `Authenticate`. The claim is conditional: it says nothing about routes whose M(R) lacks the step.

**(2) Code path.**
- Attach: `Router::route` copies `attributes.middleware` and `attributes.excluded` into the `Route` (`routing/router.rs:405,407`). `Route::middleware` appends (`:633-634`), `without_middleware` does `middleware.remove::<M>()` plus `excluded.push(TypeId)` (`:660-662`). The group version does the same (`:520-521`).
- Compile: `compile_route` (`routing/table.rs:815`). `group_middleware` removes `excluded` TypeIds from the web or api group (`:741-751`), then `route.middleware.apply_to_route(...)` wraps the handler (`:839`) and the group wraps that (`:840`). So group middleware is OUTER, route middleware is inner, handler innermost. Each entry becomes its own `route_layer(ChainLayer{chain:[that one middleware]})` (`pipeline.rs:861-866`), applied in reverse order so the first runs first (`:717-719`).
- Fast path: with no route and no group middleware, no layers except limits/boundary (`table.rs:824-835`). That branch cannot contain auth, so it is consistent.
- Run: `Erased::call` (`pipeline.rs:229-238`) turns `Err(e)` into a rendered response and never calls `next`. `Next::call` (`:123-143`) runs the next chain element or, at the end, `call_next(layer)` (the handler/inner router).
- Decision: `Authenticate::handle` calls `next.run` only after `registry.guard()?.authenticated(&request).await?` is true (`auth/middleware.rs:35-36`), else `Err(unauthenticated())` (`:39`). `ErasedGuard::authenticated` is `Auth::<U>::of(..).check()` (`auth/guard.rs:63-65`), and `check` is `user().is_some()` (`:~510-515`). `AuthenticateVia::handle` (`middleware.rs:346-384`) reaches `next.run` (`:383`) only via: (i) `acting_as` preset skips the whole check (`:358-361`); (ii) guard/fallback returned `Some(user)` (`:363-366`); (iii) `self.session` and not optional and `Auth::check()` true, otherwise `Err` (`:367-374`); (iv) `self.session && self.optional` guest (`:367-374`, intended); (v) `optional` guest (`:375-378`, intended); (vi) else `Err` (`:379`).
- Dispatch: all routes (including domain routes and HEAD) go through `dispatch` (`routing/dispatch.rs:82-113`) and end in `router.clone().oneshot(request)` of a router built from `compile_route` output (`table.rs:715-731`). No other entry to the handler exists in what I read.

**Skip-path audit (each checked).**
- `without_middleware`: removes ONLY by exact `TypeId` of `M` (`pipeline.rs:830` ids = `[TypeId::of::<M>(); 2]`). `without_middleware::<Authenticate>()` does NOT remove `AuthenticateVia<G>` and vice versa (different types). This is an opt-out working as designed, but a spec must say "not opted out" = TypeId not in `excluded`.
- Order sensitivity (gap, not a vulnerability): `excluded` filters only the web/api GROUP list (`table.rs:743-744`), not `route.middleware`. `.without_middleware::<A>()` followed later by `.middleware(A)` re-adds A (`append` after `remove`, `router.rs:633 vs 660`). Final state depends on call order. For a group `RouteGroup`, `attributes.middleware.remove` happens at group-build time and only affects middleware appended earlier; middleware appended to the group after the `without_middleware` call stays.
- Fallbacks: `compile_route` is reused with `is_fallback` (`table.rs:820,846-850`). A fallback's other methods get `not_found` and skip middleware (404, no handler). Static assets (`ServeAssets`, `table.rs:779`) are served before the fallback route; this is a public-asset path that bypasses fallback middleware by design. Worth stating in the spec: "handler" excludes `ServeAssets`.
- HEAD→GET: `match_method` returns the GET route's own `axum::Router` (`dispatch.rs:37-43`) with the same compiled middleware, so auth is inherited. No bypass.
- Domain routes: selection only picks which compiled router; middleware is inside it (`dispatch.rs:99-113`). No bypass. Priority `(domain.is_none(), order)` just decides which route wins.
- 405/OPTIONS path (`dispatch.rs:139-157`): returns `abort(405)` or API 405 without running any handler or middleware; `Allow` header discloses methods of auth-protected paths (information leak at most, not a handler run).
- Error/abort: `Err` is rendered by `Erased::call` and does not call `next`. A panic in the guard unwinds past `next.run`, so the handler does not run; I did not check how the boundary layer catches the panic (`serving.boundary`, `table.rs:489-545` not read).
- `Precognition`: `HandlePrecognitiveRequests` is PREPENDED to the group for `precognitive` routes (`table.rs:746-748`), so it runs before auth. I did not read it; whether it short-circuits (returning 204 without calling the handler) before `Authenticate` is the thing to check. It matters for the leak of validation results to unauthenticated clients, not for handler execution.
- Fast sync chain (`ChainService::call`, `pipeline.rs:451-478`): only built-in global steps (SecurityHeaders, TrustHosts, Cors, SpoofMethods, TrimStrings, ConvertEmpty). Auth is not a built-in sync step (`:241-248`), so it always goes through the async `Erased` path (default `try_sync` returns `Async`, `:157-159`). Note global middleware runs BEFORE routing, so `SpoofMethods` can change the method before `dispatch` picks the route; the picked route's own middleware still applies. No bypass.
- Extractor defence in depth: `Authenticated<U>` re-checks and fails with `unauthenticated()` (`guard.rs:382-391`).

**(3) Bugs/gaps found.** No bypass of the middleware chain found. Findings:
1. `acting_as` flag (`guard.rs:106,144-146`, consumed `middleware.rs:358-361`): `AuthenticateVia` skips authentication entirely if an extension `RequestUser<U>{acting_as:true}` is present. `RequestUser::acting_as` is `pub` and re-exported (`auth/mod.rs:26`). Extensions are not client-controlled, but any earlier middleware or the test harness can mint "authenticated". Production use I found: none in `crates/` (only `src/testing/request.rs`, unread). The spec must assume "no code outside testing calls `RequestUser::acting_as`". Cheap hardening: `#[cfg(any(test, feature="testing"))]`. Also note `Authenticate` (session variant, `middleware.rs:35`) does not look at `acting_as` directly but `Auth::create` picks up the preset `RequestUser` (`guard.rs:~395`), so the same assumption applies there.
2. Name-based opt-out plus call-order dependence above (design, spec must model `excluded` ∪ order).
3. `optional` is an auth-by-name that lets guests through; the property must exclude `optional = true`.

**(4) Pure vs glue, and proof plan.**
- Pure/sync, Verus-able as written: `MiddlewareGroup::without` (`pipeline.rs:663-668`), `remove` (`:652`), `append/prepend/replace` over `Vec<Entry>` with `TypeId` (abstract as `int`); `group_middleware` (`table.rs:741`); the `Next.index` walk (`:131-142`); the case split of `AuthenticateVia::handle` once the guard result is an input.
- Glue: `Arc<dyn Chained>`, `BoxFuture`, tower `route_layer`, axum `MethodRouter`, `Auth::of` (Mutex + `TypeMap`), async guard resolution through the service container, `TypeId` (Verus has no `TypeId`; model as an opaque id with `assume` of injectivity).
- Plan:
  1. Extract `fn auth_gate(session: bool, optional: bool, acting: bool, primary: Option<U>, fallbacks_hit: Option<U>, session_check: bool) -> Gate {Pass, Reject}` from `middleware.rs:358-380` (pure; return enum), and prove `Pass && !optional && !acting ==> (some user found) || (session && session_check)`. Real code calls it after awaiting the guards; the refinement argument is "the async code computes the inputs, then branches exactly on `auth_gate`" (a code-review level argument, or a differential test over the 6 booleans).
  2. Model `Vec<Entry{id, is_auth}>` and prove: after `compile` the order is (group \ excluded) ++ route, auth entries not in `excluded` appear in the list, and `layering(list)` makes entry i run before entry i+1 and the handler last (induction on the list, the `apply_to_route` fold at `pipeline.rs:717-719`).
  3. Prove the end-to-end statement against an abstract `Service` spec: `handler_runs(req) ==> forall m in M(R). m.next_called(req)`; state it as an axiom about `Erased::call` (Ok calls next, Err does not), validated by reading `:229-238` (8 lines). This is the unverified shell.
  4. Keep the three config facts as explicit assumptions in the spec: `excluded` filters group only; `acting_as` is test-only; ServeAssets and 404/405 paths are not handlers.
- Difficulty: step 1 and 2 trivial-moderate; step 3 is the trust boundary (axiom). Do not attempt to verify tower/axum.

### B. session fixation

**(1) Property.** For every transition that sets the authenticated state `_auth.web` (login, remember-cookie login, password change), in that request's `Session` the sequence is: `regenerate()` assigns a fresh random id and records the old id in `replaced`, THEN `put(_auth.web, ..)`; at response time the old id is destroyed in the store BEFORE the new id's payload (containing `_auth.web`) is written, and the response cookie carries the new id. Plus: a client-supplied id that the store does not know yields a fresh random id, so an attacker cannot pick the id.

**(2) Code path.**
- Single choke point: `_auth.web` is written in exactly one place, `start_session` (`auth/guard.rs:883-894`: `state.session.regenerate()?` at `:884`, then `put(SESSION_KEY, ..)` at `:885-891`). grep `SESSION_KEY` shows the only `put` is `:886`. `?` means a RNG failure aborts before the put.
- Callers: `log_in` (`:744-748` `start_session` first, then remember token/cookie, then `set_user`), the remember-cookie login in `load` (`:861`), `update_password` (`:~690-700` `start_session` then `destroy_other_sessions`). `attempt` goes through `login` (not re-read in detail; `PendingLogin` at `:981` not read).
- Regenerate: `Session::regenerate` (`session/mod.rs:300-304`) draws id+token, calls `Store::migrate` (`:373-377`): swaps id, `replaced.get_or_insert(old)` (first old id is kept across repeated regenerations), puts new `_token`. `invalidate` (`:314-320`) clears attributes then migrates.
- Persist: `Session::save` (`:337-353`) takes `replaced` as `destroy` and sets `Write::New` when `destroy.is_some()`. `Backend::save` (`session/middleware.rs:178-190`): `store.destroy(old)` (`:180-182`) BEFORE `store.write(&saved.id, ..)` (`:189-191`); then Set-Cookie with `saved.id` is appended (`:~109-117`). `StartSession::handle` saves after `next.run`, which returns a rendered `Response` even for handler errors, so a login that happened before an error still persists with the new id (consistent: cookie and store agree).
- Entry: `Backend::start` (`:138-158`) accepts an incoming id only if `is_valid_id` and `store.read` finds it; otherwise `try_random` id with `Write::New`. So unknown/attacker-chosen ids are dropped. Cookie driver: id comes from a signed/encrypted payload (`unexpired`, `:~150-155`).
- Logout/invalidate: `log_out` (`guard.rs:799-812`) calls `invalidate` and replaces the cached user with Guest. Stale fingerprint path `load` (`:826-835`) invalidates.

**(3) Bugs/gaps found.** No ordering bug in the single request flow. Gaps worth stating in the spec:
1. Cookie driver: old id remains valid until expiry (`session/mod.rs:293-295`, `Backend::Cookie` has no destroy). The property must be restricted to `Backend::Store`.
2. Persist-time fail-open/closed: if `store.destroy(old)` errors, `?` aborts before `write`, so the new session (and login) is lost and a 500 is returned. Fail-closed, safe. If `write(new)` fails after `destroy(old)`, user is logged out; safe.
3. Race: a concurrent request that read the old id before the login can `write(old, .., Write::Existing)` after `destroy(old)`; `Write::Existing` is documented as "another request may have destroyed the session since" (`store.rs:125-128`), so store implementations are expected to refuse to recreate it. That behaviour lives in `SessionStore::write` implementations (drivers, not read); the old id could be resurrected, but only with pre-login data, so it carries no authenticated state. Not a fixation hole; verify in drivers if a stronger statement ("old id is never readable after the response") is wanted.
4. `Session::put` is public API and `_auth.web` is a guessable string, so application code can write the auth key without regeneration (`SESSION_KEY` is `pub(crate)` at `auth/mod.rs:687` but the string is not hidden). `SessionSeed` (`session/mod.rs:36`, applied `middleware.rs:69-73`) also writes arbitrary attributes pre-handler. I did not find a non-test inserter; not read in `testing`. The property must be scoped to "writes through `start_session`".
5. Precognitive requests return before saving (`middleware.rs:~87-89`): no persistence and no cookie, so no auth state is ever persisted; safe.
6. Privilege change other than password: `update_password` regenerates; no other privilege change API found in `auth/guard.rs`. Role/ability changes (`Ability`, `policy.rs`) are not session-backed and were not read.

**(4) Pure vs glue, and proof plan.**
- Pure/sync, Verus-able nearly as written: `Store` (`session/mod.rs:96-115`: id, attributes `Map`, `replaced`, `origin`), `migrate` (`:373`), `Session::save`'s computation of `Saved` (`:337-353`), and the invariant machine below. Needs `serde_json::Map` and `Value` abstracted as `Map<Seq<char>, Val>`; `try_random` as an external spec fn returning a fresh id (assume the RNG output differs from `old`, as an `assume`/axiom, since collision is probabilistic).
- Glue: `Arc<Mutex<Store>>` (`:50`), async `store.destroy/write`, boxed `ErasedStore` (`store.rs:395-400`), axum `Response`/Set-Cookie construction, `Auth` with `Arc<dyn Provider>`.
- Plan:
  1. Model `Store` as a struct with ghost field `authed: bool` (= attributes contains `_auth.web`). Prove state invariant I: `authed ==> replaced.is_some() || origin_authed_at_start`, i.e. any session that gained `_auth.web` in this request has `replaced = Some(old)` and `id != old`. Proof obligations: `migrate` establishes `replaced.is_some()` and `id != old` (needs the freshness axiom), `put` of the auth key is only reachable through a function that requires `replaced.is_some()`.
  2. Extract `fn start_session_pure(store: &mut Store, new_id, new_token, auth_val)` = `migrate` then `put`; prove post-condition `store.id != old_id && store.replaced == Some(old_id) && store.attrs[_auth.web] == auth_val`. Real `start_session` = two calls that equal this function (read-only refinement: `?` on RNG occurs before any mutation, which the `try_random` pair at `mod.rs:301` does).
  3. Prove `save_plan(store) -> Saved` gives `destroy == replaced && (destroy.is_some() ==> write == New) && saved.id == store.id`.
  4. For `Backend::save`, state two sequencing postconditions by inspection or a thin ghost-trace model of the shell: trace has `Destroy(old)` before `Write(new_id)` and the cookie value = `new_id`. This is a 3-line straight-line sequence (`middleware.rs:178-190`); verify by a trace spec with the store as an assumed external interface.
  5. Entry rule as a pure fn `accept_incoming(valid_id: bool, found: bool) -> use_incoming` proved to produce a server-generated id whenever `!found`.
- Difficulty: steps 1-3, 5 moderate and worth doing; 4 is a trace argument (research for a mechanised link to the async code). Do not try to prove "old id never readable" (needs driver semantics, Cookie counterexample).

### Summary
No bypass or fixation bug found in the code read. Gaps are assumptions the proofs must make explicit: (a) `acting_as` is test-only; (b) `without()` is TypeId-exact and order-dependent; (c) `optional` and `ServeAssets` and 404/405 are outside "handler"; (d) the Store backend only (cookie driver keeps old ids); (e) auth state only enters the session through `start_session`.

## Verus proof: auth-before-handler
(authored by agents unless marked 🧑)

Crate: `laravel_verus/` (git repo, `auth_gate.rs`, `pipeline.rs`). Verus via `verus FILE.rs` (needs rustup on PATH).

**Verification output.** `auth_gate.rs`: 8 verified, 0 errors. `pipeline.rs --triggers-mode silent`: 17 verified, 0 errors.

**Proven.**
- (a) `auth_step(acting, found, session, optional)` (extracted from `AuthenticateVia::handle`) with `next_called(step, check)`: `next_called ==> acting || optional || found || (session && check)`; with `acting=false, optional=false`: `found || (session && check)`; non-session, non-optional, no user never passes.
- (b) Over `Entry{ids:[Id;2]}`: `retain_not_has` (= `remove`), `retain_not_excluded` (= `without`), `route_without` (= `without_middleware`: removes then pushes to `excluded`), `route_middleware` (append), `compile_list` (= `group.without(excluded) ++ route.middleware`). `auth_in_list_iff`: auth id A is in the final list iff (a group entry has A and no id of it is excluded) or the route middleware has A. `readd_after_without`: without then middleware(A) keeps A. Without-after-add removes it from route list but group copy is excluded.

**Trusted / axiomatized.**
- `TypeId` modelled as `u64`, assumed injective.
- Vec::retain / iter().any / contains are replaced in Verus by loops with the same behaviour (equivalence is reviewed, not machine-checked). Ordering inside retain output is not stated (membership only).
- `compile_list` ignores the precognitive prepend and the web/api group choice; Entry has only `ids`.
- Async boundary: `Erased::call` (`pipeline.rs:229-238`: `Ok` calls `next`, `Err` does not) and layer order (`:717-719`) are NOT modelled; `Authenticate` (non-Via) not covered; `Auth::check()` result and `authenticate()` result are inputs.
- `acting_as` is test-only; `excluded` filters only the group; ServeAssets/404/405 are not handlers (as stated in A above).
- The edited real code was NOT compiled: `cargo check -p laravel-rust-http --offline` failed on dependency resolution (`redis` not in the offline index). Edits are small and were checked by reading only.

**How the real code calls the extracted functions** (`crates/http/src/`).
- `auth/middleware.rs`: new private `enum Step` and `fn auth_step` (identical logic to the Verus copy). `AuthenticateVia::handle` computes `acting_as`, awaits `authenticate` only if not acting, then `match (auth_step(..), found)` with one arm per original branch; `Ok(next.run(request).await)` is reached only through arms that did not return `Err`: Skip, User, Session (after `need_check` check), Guest.
- `http/middleware/pipeline.rs`: `remove` calls `entry_has(&entry.ids, TypeId::of::<M>())`; `without` calls `entry_excluded(&entry.ids, excluded)`. Bodies are the original expressions.
- Unchanged: `Route::without_middleware`, `Route::middleware`, `group_middleware`, `compile_route` (their code already equals the Verus model).

**Edits to original code and why.**
1. `auth_step` + `Step` added: pure decision for Verus.
2. `handle`: original nested `match self.authenticate()` with guards `None if self.session`, `None if self.optional` rewritten as a `match` on `Step`; the `acting_as` `if` became a `let`. Behaviour kept: `authenticate` is not called when acting; `Auth::check` is called only in the session, non-optional case (lazy, `need_check`). Extra arm `(Step::User, None)` is unreachable (`found` implies `Some`) and returns the unauthenticated error.
3. `entry_has`, `entry_excluded` free fns: so the closures in `remove`/`without` call named pure predicates.

### Real-code check (Dec 14)

- with the extraction edits applied, `cargo check -p laravel-rust-http` compiles (1 pre-existing unused-import warning)
- `cargo test -p laravel-rust-http --lib`: 250 passed, 0 failed
- still open: the Verus proofs run on hand-written copies, not on the edited functions themselves; closing that needs the functions verified in place (verus! inside the crate) or a checked equivalence

### Verified in place

Crate `rust-framework/crates/auth_verified` (`laravel_auth_verified`), written in Verus syntax. `crates/http` depends on it and runs the same functions, so the verified source is the executed source (no copy). Plain cargo erases the specs (`verus!` macro; deps `vstd`/`verus_builtin`/`verus_builtin_macros` =0.0.0-2026-12-13-1030).

- Verified: `auth_step` (+ `Step`, `auth_step_spec`), `next_called`, theorems `auth_before_next`, `strict`, `rejects_guest`; `entry_has` (= `ids.contains`), `entry_excluded` (= `ids.iter().any(excluded.contains)`), both generic over the id type, proven equal to their specs.
- Command: `PATH=$HOME/.cargo/bin:$PATH verus --crate-type=lib src/lib.rs` in the crate. Output: `verification results:: 11 verified, 0 errors`.
- Framework edits: `middleware.rs` drops the local `Step`/`auth_step` and imports them; `pipeline.rs` `entry_has`/`entry_excluded` delegate to the crate; two Cargo.toml lines.
- Remaining trusted: (1) `same<T>` is `external_body` asserting exec `==` on `TypeId` equals spec equality; (2) the callers (`handle` match arms, `retain` closures) and `Erased::call`/layer order are not verified; (3) `compile_list` and the `Entry` list-level lemmas in `laravel_verus/pipeline.rs` remain on the copy; (4) Verus/rustc/vstd are trusted.
- Build results: NOT obtained. `heavy-run 8 8 -- cargo check -p laravel-rust-http` stayed queued for hours (other jobs hold the 12G heavy.slice), so `cargo check` and `cargo test --lib` with the new dependency have not run. Not yet checked: that plain cargo accepts the `verus!` crate and that the http edits compile.
- Dec 14 update: with crates/auth_verified wired in, `cargo test -p laravel-rust-http --lib` compiles and passes (250 passed, 0 failed); plain cargo accepts the verus! crate

### Session fixation: verified in place

Same crate (`rust-framework/crates/auth_verified`), now also holding the session-fixation logic; `crates/http` calls it.
- Verified: `migrate_ids` (= the id part of `Store::migrate`: new id installed, first old id kept in `replaced` across repeated regenerations), `write_is_new` (= `Session::save` choosing `Write::New` iff an id is to be destroyed), `persist_trace` (store ops of `Backend::save`, Store driver: `Destroy(old)` then `Write(new)`), theorems `fixation` (destroy precedes write, new id != old) and `fixation_repeated` (the destroyed id is the ORIGINAL id after several regenerations), `use_incoming` (an unknown incoming id is never used).
- Command: `PATH=$HOME/.cargo/bin:$PATH ~/.local/bin/verus --crate-type=lib src/lib.rs`. Output: `verification results:: 16 verified, 0 errors`.
- Framework edits (`http/src/session/mod.rs`): `Store::migrate` calls `migrate_ids`; `Session::save` calls `write_is_new`.
- Trusted: (1) random-id freshness (`new_id != old`) is a HYPOTHESIS of the theorems, not proven (collision is probabilistic); (2) the async I/O boundary: that `Backend::save` really issues `store.destroy(old)` before `store.write(new)` and sets the cookie from `saved.id` is NOT mechanically linked (the trace is a spec; the 3-line sequence at `session/middleware.rs:178-190` is checked by reading); (3) `start_session` (`regenerate` then `put`, `guard.rs:883`) is not verified, `use_incoming` is not wired into `Backend::start` (its logic is already a single filter/read expression); (4) Store driver only (Cookie driver keeps old ids); drivers refusing `Write::Existing` on destroyed ids not read; (5) Verus/vstd as before.
- Bug found: none. Ordering is correct as read.
