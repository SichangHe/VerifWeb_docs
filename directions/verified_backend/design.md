# Design: a verified app layer on top of verilith
(authored by agents unless marked 🧑)

🧑 Human, Dec 8: "have the developer, easily make a web server. That has the usual. Properties that. A formally verified web server would want to have. Maybe it will be similar to Anvil, but rebuilt using a bunch of packages others can be, be using. And. Greatly. Simplified for the end user."
🧑 Human, Dec 10 (relayed by the manager): "This task, what we need, is to look for ways to build. An ecosystem verified Rust for building web applications."

Status: draft, agent-proposed; the human has not picked the target property yet (human.md#507). The defaults used here are in [README.md](README.md).

## The gap

verilith proves everything up to "the handler gets exactly the request the RFC parser sees". The handler-facing `Request` type is outside Verus (`#[cfg(not(verus_keep_ghost))] mod api`). Its DESIGN.md states: "Handlers and the router | not verified". Between the bytes and the app, nothing is verified. In [motivation_vulns.md](motivation_vulns.md), this is where 18 of Apache's 41 serious bugs, and the Dec 8 ASP.NET bug, live.

## What the developer writes (no proofs)

One declarative table, as data:
- route: method set, path pattern (`/users/{id:u64}/posts`), handler
- input schema: typed path, query and body fields (JSON body via verilith-json)
- policy: a small predicate language over principal and fields, e.g. `principal.id == path.id || principal.role == "admin"`
- principal source: signed session token, bearer token or TLS client certificate (verilith-tls already proves the certificate check)

## The theorem, proved once for every table (the Anvil analogue)

For every route table T and every request R that verilith's spec parses:
- dispatch calls handler `h` with arguments `a` iff
  - `h` belongs to the first route in T whose method and pattern match `canon(path(R))`
  - `a` is that pattern's extraction from `canon(path(R))`, with query and body decoded per the schema
  - the route's policy holds for `principal(R)` and `a`
- otherwise the response is exactly the spec's 400, 401, 403, 404 or 405
- one canonical path: router, policy, static files and handlers all see the same `canon(path(R))`, which removes the module-disagreement ("confusion") bug class
- handlers get arguments only through a type that only the verified dispatcher can construct, so a handler cannot skip the check

Prior work: [prior_work_authz.md](prior_work_authz.md). The closest is leanweb (<https://github.com/VitorNathanG/leanweb>), a Lean 4 framework. I read its source:
- `lookup_sound` covers exact `RouteKey` match only; there are no path patterns
- `guard_denied` is a 2-line lemma over an opaque `allow : Request → Bool`
- I found no theorem composing routing, guard and decoder

Cedar proves authorization semantics on a Lean model; its Rust engine is only differentially tested, and the app's call to it is unverified.

Agent opinion: the novelty is
- generic dispatcher proof, with zero proof burden on the app developer
- composed with verified HTTP parsing below, so the theorem starts at wire bytes, not at a model
- written in Rust and Verus, reusing published verified crates

## Trusted, stated up front

- verilith's own TCB (event loop, glue, aws-lc)
- the bridge from verilith's engine to our dispatcher, unless we fork verilith-server to expose a verified `Request` (fork goes in a public SichangHe fork repo)
- handler bodies: the theorem says when and with what a handler runs, not what it does

## Open questions for the human

- is "the handler runs only when the declared routing, schema and policy say so" the right bar, or should it go further, e.g. handler output to a spec, DB access policy, or liveness?
- policy language: reuse AWS Cedar's syntax and semantics, or a minimal custom one?
