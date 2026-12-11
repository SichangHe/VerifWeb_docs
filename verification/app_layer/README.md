# verilith-app: verified routing and access gate over verilith-server
(authored by agents unless marked 🧑)

goal: design in `directions/verified_backend/design.md`
- 🧑 "have the developer, easily make a web server. That has the usual. Properties that. A formally verified web server would want to have."

what the developer writes, plain Rust, no proofs: see `examples/notes.rs`
- table of `AppRoute`: method set, path pattern (`Seg::Lit`/`U64`/`Str`), required query fields, required JSON body fields, access rule `Option<fn(&Principal, &Args) -> bool>` (`None` = public), handler
- sessions: bearer token → `Principal`

theorem, `dispatch` in `src/dispatch.rs`, proved once for every table and rule
- `ensures` ties result to `dispatch_spec`
- path canonicalized by verilith-server's own verified `resolve` (same fn as its static files)
    - bad path → 400
- first route whose method and pattern match wins; args = that pattern's extraction
    - no pattern match → 404; pattern matches but no method → 405
- public route or principal present → input check; else 401
    - query: verilith-url's verified form parser; body: verilith-json's verified parser, must be one flat object of string/number members
    - each declared field present exactly once, JSON kind fits type (number iff `U64`), value passes its `Seg` type; else 400
    - field values appended to args after path args
    - order means a logged-in user lacking access sees 400 before 403 on bad input; rule can then read the fields
- else `Gate`: call route i with args a iff the rule returned `true` on exactly (i, principal, a); else 403
    - rule unknown to the proof; stated via Verus `allow.ensures(...)`, so any plain Rust fn works
- `Args` field private → only `dispatch` builds one → handler cannot run unchecked
- `session` proved equal to `session_spec` (bearer parse + token lookup)
- result: `38 verified, 0 errors` (Verus 0.2026.11.22.1ce6a59)

changes vs design.md theorem, and why
- built-in policy struct (public/roles/owner) dropped → plain Rust rule per route
    - manager relay: "access rules are plain Rust functions per route, no policy language"
- design's schema types narrowed to path `Seg` types (`U64`/`Str`) on flat query/JSON fields; no nested JSON, no optional fields

trusted
- `src/app.rs` glue: builds table, calls `dispatch`, runs chosen handler, maps `allow` to the route's rule
- verilith-server bridge from its verified parser to `Request`, partly shrunk
    - fork: github.com/SichangHe/verilith-server (crates.io 0.1.0; upstream git repo not public)
    - HTTP/1: new verified `Core::ready_parts` → method, target, body proved equal to the parsed request's spans and body (`first(rest, max)`)
        - still trusted: `h1.rs` calls it and puts results in `Request` (3 lines); `header()` lookup
    - HTTP/2, HTTP/3: `Request` still built by unverified code
    - fork verifies whole: `355 verified, 0 errors`
- verilith's own TCB; handler bodies

run
- verify: Verus in `ubuntu:24.04` docker (host glibc too old); `cargo verus verify`
- demo: `cargo build --example notes`, then `./demo_test.sh target/debug/examples/notes` (16 status checks)
