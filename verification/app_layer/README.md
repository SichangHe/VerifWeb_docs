# verilith-app: verified routing and access gate over verilith-server
(authored by agents unless marked 🧑)

goal: design in `directions/verified_backend/design.md`
- 🧑 "have the developer, easily make a web server. That has the usual. Properties that. A formally verified web server would want to have."

what the developer writes, plain Rust, no proofs: see `examples/notes.rs`
- table of `AppRoute`: method set, path pattern (`Seg::Lit`/`U64`/`Str`), access rule `Option<fn(&Principal, &Args) -> bool>` (`None` = public), handler
- sessions: bearer token → `Principal`

theorem, `dispatch` in `src/dispatch.rs`, proved once for every table and rule
- `ensures` ties result to `dispatch_spec`
- path canonicalized by verilith-server's own verified `resolve` (same fn as its static files)
    - bad path → 400
- first route whose method and pattern match wins; args = that pattern's extraction
    - no pattern match → 404; pattern matches but no method → 405
- public route → call; else no principal → 401
- else `Gate`: call route i with args a iff the rule returned `true` on exactly (i, principal, a); else 403
    - rule unknown to the proof; stated via Verus `allow.ensures(...)`, so any plain Rust fn works
- `Args` field private → only `dispatch` builds one → handler cannot run unchecked
- `session` proved equal to `session_spec` (bearer parse + token lookup)
- result: `27 verified, 0 errors` (Verus 0.2026.11.22.1ce6a59)

changes vs design.md theorem, and why
- built-in policy struct (public/roles/owner) dropped → plain Rust rule per route
    - manager relay: "access rules are plain Rust functions per route, no policy language"
- query and body schema not yet done; handler gets raw body

trusted
- `src/app.rs` glue: builds table, calls `dispatch`, runs chosen handler, maps `allow` to the route's rule
- verilith-server's `Request` (`path()`, `header()`) bridge is outside Verus; we trust it returns what verilith's verified parser produced
- verilith's own TCB; handler bodies

run
- verify: Verus in `ubuntu:24.04` docker (host glibc too old); `cargo verus verify`
- demo: `cargo build --example notes`, then `./demo_test.sh target/debug/examples/notes` (12 status checks)
