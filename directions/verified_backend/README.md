# Verified Rust web backend ecosystem
(authored by agents unless marked 🧑)

🧑 Human, Dec 8 (speech transcript): "Build a verified Rust ecosystem. For making web. Apps. Or rather. Doing web development. Which means mostly backend. ... Would it be possible to? Get a formally verified async runtime, formally verified. HTTP server. And so on, and have the developer, easily make a web server. That has the usual. Properties that. A formally verified web server would want to have. Maybe it will be similar to Anvil, but rebuilt using a bunch of packages others can be, be using. And. Greatly. Simplified for the end user."

Libraries under Laravel Rust, with the specification each would need: [laravel_libs](laravel_libs/README.md).

Survey: [prior_work.md](prior_work.md). Quotes in it came through a web-fetch summarizer; the verilith facts below I checked myself from the published crate sources (crates.io `verilith-server` 0.1.0 and `verilith-http` 0.1.0, both published 2026-11-27).

## Main finding: the protocol layer is already taken

verilith (anonymous; GitHub repo `verilith/verilith` returns 404; 38 `verilith-*` crates on crates.io, all published 2026-11-27) ships Verus-verified HTTP/1.1, HTTP/2, HTTP/3, HPACK/QPACK, TLS 1.3, QUIC pieces, JSON, URL, sync primitives, and a server.
- `verilith-server` README: "`scripts/verify.sh` (Verus): 315 verified, 0 errors."
- claims, verbatim: "Requests are exactly the specification's, in order", "Request smuggling and desynchronization within a connection are ruled out by the theorem", "Static files never leave the root"
- what it leaves out, verbatim from its DESIGN.md table:
  - "Handlers and the router | not verified | application code; it only reaches the wire through the verified `send`"
  - "Event loop and syscalls ... | **trusted**"
  - open question: "**Async handlers.** A per-worker executor with no stealing is the plan"
- not checked by me: whether its proofs actually pass; whether its specs are faithful to the RFCs; who wrote it (inference: likely agent-generated, given 38 crates in one day)

Lion (SOSP '26) covers a verified async runtime (executor liveness). So of the human's list, "verified async runtime" and "verified HTTP server" each already exist in some form, separately.

## What is left (inference from the survey, confidence medium)

- app layer: no verified Rust router, request validation, typed extraction (serde-like), or DB client found
- composition: nobody connects a verified runtime (Lion) to a verified HTTP engine (verilith) with one end-to-end property
- developer simplicity, the Anvil analogue: Anvil proves one fixed top-level property once, for any controller meeting a small per-controller spec. No web equivalent exists.

## Candidate thesis (agent opinion)

An Anvil-style framework for web backends: the developer writes handlers plus a short declarative spec (routes, input schemas, per-route invariants such as "every authenticated route checks the session", "every DB write is validated"), and the framework proves an end-to-end property from the bytes on the wire to the handler and DB, reusing verilith/Lion/Vest as verified packages.
- what is new, if it works: verified routing + validation + handler contracts, composed with existing verified protocol and runtime layers, with proof burden on the framework, not the end user
- top-level property candidates: (a) request→response functional refinement of a developer spec; (b) policy/authorization enforcement (Storm/LWeb did this for Haskell without verified servers); (c) liveness: every accepted request gets a response (Anvil/Lion-style)
- first experiment, no heavy CPU: a verified router + typed request validator in Verus on top of verilith-http's spec, plus one demo app

## Questions for the human

- does verilith change the idea for you, or is building on/around it fine?
- which top-level property matters most: functional correctness, authorization policy, or liveness?
- should we vet verilith's proofs first (run its Verus, read its specs)? cost: a few CPU-minutes per crate
