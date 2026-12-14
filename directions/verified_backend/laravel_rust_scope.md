# Laravel Rust: verification scope
(authored by agents unless marked 🧑)

Repo: rust-framework. Paths are relative to `crates/http/src/` unless prefixed `macros/`.
Verus facts used throughout: no async/await, no `dyn` of async traits, no tower/axum types,
no regex crate, no serde. So the realistic plan is "verify the pure core, leave an
unverified shell, assume a spec for the boundary".

## Request flow (axum -> handler)
1. `routing/table.rs:561` `compile()` builds routes; `:725` folds routes into an `axum::Router` per method.
2. `routing/dispatch.rs:77` `router()` installs ONE `fallback_service` calling `dispatch` (`:82`), so axum's own routing is bypassed; matching is `matchit` (`dispatch.rs:24-45`).
3. `dispatch.rs:99-113`: picks host+route by `(domain.is_none(), order)`, then `router.clone().oneshot(request)` into the per-route axum router.
4. Per-route middleware: `table.rs:~745` `group_middleware` (web = EncryptCookies, StartSession, PreventRequestForgery: `pipeline.rs:996-998`; api empty `:999`). `without(&excluded)` (`pipeline.rs:663`) lets a route REMOVE middleware by TypeId.
5. `pipeline.rs:443-500` `ChainService::call` runs sync built-ins, else `Next::call` (`:123`) walks `chain[index]` and ends at `call_next(layer, ...)` (`:139`) = handler.
6. Handler args are axum extractors (`routing/handler.rs:69-78`). Validation is NOT a middleware: it is pull-based, via `Valid<T>` extractor (`validation/mod.rs:3014`) or `request.validate()` (`validation/request.rs:89`) -> `check_input` (`:127`) runs `T::authorize` first (`:134`), then decode+rules.

## Components (LoC from wc)

### routing/table.rs (1198) + router.rs (750) + dispatch.rs (191) + pattern.rs (227)
- Does: compile route declarations to per-method `matchit` trees; detect duplicates; expand optional params.
- Property: (a) no two routes with same (domain, method, path) survive compile (duplicate check `table.rs:667-672`); (b) `pattern::paths` (`pattern.rs:3`) output set is exactly prefixes of the optional-param form; (c) HEAD-vs-GET tie rule `is_more_specific` (`dispatch.rs:49`) agrees with matchit priority.
- Blockers: `matchit::Router` is external (`table.rs:696`, `dispatch.rs:12`); `IndexMap`, `Arc<dyn Any>` (`table.rs:872`); tower `Layer` bounds (`table.rs:513-549`); `async fn dispatch`.
- Difficulty: pattern.rs / dup-check = moderate (pure string/Vec code). Dispatch priority vs matchit = research (must model matchit's radix semantics; `is_more_specific` is a hand-written re-implementation of it, `dispatch.rs:46-52`, so a refinement proof against a matchit spec is the interesting part). Rest = not worth it.

### validation/rules.rs (1850), mod.rs (3186), typed.rs (2390), decoded.rs (2043)
- Does: declarative rules (`Rules` builder, `Kind` enum `rules.rs:~150-260`) evaluated over a decoded input tree; typed.rs is a custom serde Deserializer that records per-path failures.
- Property: soundness: if `validate` returns Ok then every declared rule holds on every submitted field; plus completeness for decode failures (no field silently dropped to a default). Hard sub-claim: "decode then validate" cannot accept a value the rules saw differently (see `Decoded` vs raw `InputValue`, `decoded.rs:28-30` modes where serde defaults change presence semantics).
- Blockers: `Kind::Regex(regex::Regex)` (`rules.rs:198`), `Arc<dyn DatabaseRule>` (`rules.rs:217`), async `ValidationRule::validate -> impl Future` (`mod.rs:910-919`), `&mut dyn FnMut` over HRTB (`typed.rs:318`), serde Deserializer/Visitor/`forward_to_deserialize_any` (`typed.rs:1675,1745`), `RefCell`/`Cell`/`RandomState` (`typed.rs:~320-330`), `Box<dyn ConfirmOps>` (`decoded.rs:355`), `serde_json::Value`.
- Difficulty: leaf rules (min/max/digits/between, `numeric.rs`, `collections.rs`, `text.rs`) = trivial-moderate. Rule-evaluation engine soundness over an abstract `Value` = moderate. typed.rs decoder-with-recovery = research (serde protocol, failure recovery loop in `read_with`, `typed.rs:313-330`). Regex rules need an axiomatized matcher.

### http/input.rs (2255)
- Does: `InputValue`/`InputObject` tree (own JSON-like repr `input.rs:203`), form parsing (`parse_form` `:1755`, `key_segments` `:1849`, bracket syntax `a[b][]`), string transforms (TrimStrings, empty->null; `:1600-1601` are `dyn Fn`).
- Property: `key_segments`/`parse_pairs` is total and never loses or aliases a key (prototype-pollution/overwrite style bugs); `get`/`forget` by dotted path (`:1911,1968`) are inverse-consistent; field-count limit enforced (`check_form_fields :1761`).
- Blockers: `dyn Fn` transforms; serde_json::Map; number repr (`InputNumber` f64 `:89`).
- Difficulty: parse_form/key_segments/get/forget = moderate (good first target). Transform closures = moderate with `Fn` specs.

### http/request.rs (1346)
- Does: wrapper over axum request; lazy body/input parse.
- Blockers: `Arc<OnceLock<InputObject>>` (`:66`), `Mutex<Vec<..>>` (`:70`), `OnceLock<Option<Arc<dyn Any>>>` (`:74`), `FromRequest` async (`:914`), `AtomicUsize` in tests.
- Property: "input tree is computed at most once and is the same tree every rule sees". Needs interior-mutability model.
- Difficulty: research-ish for little payoff; skip. Verus lacks OnceLock/Mutex support beyond `vstd` wrappers.

### http/middleware/pipeline.rs (1192)
- Does: ordered middleware chain with sync fast path and async `Next`.
- Property: chain ordering: for every handler, middleware `i` runs before `i+1` and the handler runs iff all call `next`; `Next.index` strictly increases (`pipeline.rs:131-137`). The sync fast path (`ChainService::call :451-478`) must be observationally equal to the async path; `all_builtin`/`try_sync` is an optimization that duplicates semantics = high bug density.
- Blockers: `Arc<dyn Chained>` (`:107`), `BoxFuture` (`:123`), `Pin<Box>`, tower `Service` (`:443`), `Arc<dyn Fn(Router)->Router>` (`:343`), downcast via `Any` (`:319`).
- Difficulty: abstract model (list of `Step -> Continue|Respond|Async`) = moderate. Linking model to real Rust = research (async + dyn).
- Caveat on "auth before every handler": chain is built from config; `without()` (`:663`) lets routes opt out, so the provable property is conditional: "if middleware M is in the compiled chain for route R then M precedes handler", not "M is always present".

### auth/guard.rs (1173) + auth/middleware.rs (460)
- Does: `Auth<U>` extractor with cached user (`Mutex<Current<U>>` `guard.rs:264`), login/logout; `AuthenticateVia<G>` middleware tries guard then fallbacks (`middleware.rs:298-310`), `optional` flag lets anon through.
- Property: (a) a route guarded by non-optional `AuthenticateVia` reaches `next.run` only if some guard returned `Some(user)` (read `middleware.rs:~346-395`); (b) `log_in` calls `start_session` (regenerate) before storing the user (`guard.rs:744-748`, doc `:578`) = fixation resistance; (c) `Authenticated<U>` extractor (`guard.rs:382`) implies guard ran.
- Blockers: `Arc<dyn Provider<U>>` (`guard.rs:270`), `BoxFuture` trait-object methods (`:63-91`), `fn(&dyn Any)->bool` (`:53`), `Mutex` cache + `TypeMap` (`:202`), async everywhere, event `emit` (`:~766`), generics over `RequestGuard`/`Authenticatable`.
- Difficulty: abstract state-machine model of (guard result, optional flag, fallbacks) = moderate. Verified link to async code = research. (b) is a small ordering property, trivial once async is modeled out.

### session/ (mod 817, store 565, middleware 369, forgery 198, drivers 136, redis 75, request 78, redirect 33)
- Does: `Session` = `Arc<Mutex<Store>>` (`mod.rs:50`); `regenerate`/`invalidate` (`:300,:314`) rotate ID+CSRF token; `StartSession` persists and destroys old ID (`middleware.rs:178-190`); `PreventRequestForgery` (`forgery.rs:150-170`).
- Property (CSRF, crisp and proof-friendly): `handle` passes iff `is_reading || excepted || sec-fetch-site ok || token matches` (`forgery.rs:158-162`); token compare is constant-time `ct_eq` (`:115`). Provable: non-safe-method request with neither valid origin nor matching token is rejected; token precedence `_token` > `X-CSRF-TOKEN` > `X-XSRF-TOKEN` (`:131-138`). Session: after `regenerate`, old id != new id and attributes preserved (`:290-303`); `invalidate` clears attributes (`:318`).
- Blockers: `Mutex` (`mod.rs:51,134`), `thread_local RefCell` (`mod.rs:742,769`), `Arc<Mutex<HashMap>>` store (`store.rs:322`), async `SessionStore` trait with `impl Future` (`store.rs:63-92`) + boxed dyn version (`store.rs:389-400`), `try_random` OS RNG, `subtle::ct_eq`, encrypted cookie (xsrf `forgery.rs:191`).
- Difficulty: CSRF decision function as pure predicate = trivial-moderate. Session `Store::migrate` state machine = moderate. "Old id never readable after regenerate" crosses async store + middleware ordering = research. Note doc admits it is false for cookie driver (`mod.rs:293-295`): a precise spec must carve that out.
- Order dependency: forgery.rs:151-153 hard-fails unless StartSession ran earlier; that is a runtime check, not a proof of order. Verifiable on the middleware-group list.

### macros/validation (4.5k LoC total macros/http+validation; validation/src ~2.7k incl 995 tests) and macros/http
- Does: `#[derive(Validate, QueryInput)]` (`macros/validation/src/lib.rs:9,14`) generates `declared_rules()`, field navigators, authorize; macros/http has derives `Authenticatable`, `MustVerifyEmail` and attribute macros (`macros/http/src/lib.rs:22-87`).
- Property: generated `declared_rules()` mirrors the `#[validate(..)]` attributes 1:1 and serde rename/alias (`names.rs`, `rename`) matches what serde will accept; that is the real gap since Verus never sees expanded code the same way.
- Blockers: proc macros cannot themselves be verified in Verus (proc-macro crate with syn/quote/proc_macro2); Verus only sees expansion output. Output uses `impl Future`, `dyn`, serde derives.
- Difficulty: research and low yield. Practical route: verify the target of expansion (`Rules` evaluator), test the macro with differential tests (macros/validation/src/validation/tests.rs 995 lines already exist).

## Ranking by payoff / feasibility
Trivial: leaf numeric/text rules; CSRF predicate; `pattern::paths`.
Moderate: input form parsing; duplicate-route check; chain-ordering model; auth decision model; session migrate model; rule engine over abstract Value.
Research: dispatch priority vs matchit refinement; typed.rs recovering deserializer; any end-to-end claim that crosses async+dyn (auth-before-handler, old-session-unreadable); macro-to-rules correspondence.

## Overall blockers (counts are grep-based, not exhaustive)
Async/BoxFuture/dyn dominate: pipeline.rs and guard.rs use `Arc<dyn Chained>` / `Arc<dyn Provider>` / `BoxFuture` throughout; validation rules and session store are async-trait style (`mod.rs:910`, `store.rs:63`). Verus cannot verify these directly: use the "functional core + assumed shell" split.

## Differential test: is_more_specific vs matchit 0.8.4 (Dec 14)

- harness: /mnt/home/sichang/agents/vl_verif_backend/matchit_diff (not in a repo)
- space: 301 patterns (≤3 segments from a, b, ab, {p}, a{p}, {p}b, plus trailing {*r}) × paths ≤4 segments
- for each pattern pair that matchit accepts together and a path both match, check that is_more_specific(winner, loser) && !is_more_specific(loser, winner)
- result: 38237 cases, 0 mismatches
- inference: on this space the hand-written rule agrees with matchit; a Verus proof would only add the guarantee beyond the tested space, against an axiomatized matchit spec, so target 1 is smaller than "research"
