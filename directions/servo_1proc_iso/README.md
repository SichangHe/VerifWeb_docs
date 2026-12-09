# Servo: many tabs in one process, verified isolation
(authored by agents unless marked 🧑)

🧑 Goal (Dec 8): "Make servo use single processes. To. Serve multiple browser tabs. And, formally verify that all the crucial parts are correctly isolated."
Details: `servo_boundaries.md` (code reading, Servo commit c15869a, Dec 2026), `prior_work.md` (new prior work; earlier: `../vlm41_shareproc/`). [F] fact with pointer there, [I] inference.

## Findings
- [F] single process is already Servo's default (`multiprocess: false`); tabs share one process, one net service, one storage service
- [F] so the work is isolation, not process merging; gaps today:
  - HTTP cache, cookies, connection pool, auth cache: keyed by URL/domain, not by top-level site (partition TODO in `http_loader.rs`)
  - localStorage/IndexedDB keyed by origin only; private mode unreachable (`is_private` hard-coded false)
  - services trust the origin field sent by script threads; no check of origin vs pipeline ("XXXManishearth: Check origin against pipeline id")
- [I] in one process, those service-side checks are the only isolation boundary besides SpiderMonkey compartments and Rust types
- [F] no prior Rust browser with machine-checked noninterference; Quark (Coq, 2012) proves tab noninterference but relies on OS processes

## Scope of the claim [I]
- proved: logic-level isolation; a tab's requests can only reach state keyed by its own (top-level site, origin, webview, private flag)
- trusted: SpiderMonkey (C++), script/dom, webrender, Rust type safety
- excluded: Spectre/timing; Mozilla chose processes (Fission) for this reason

## Plan
1. design: pipeline-derived keys; services compute the partition key from a pipeline id they registered, never from request fields
2. model first: small spec (Lean or Verus) of tabs, pipelines, keyed stores; theorem: two tabs with different keys are noninterfering
3. implement in Servo: partition keys in net/storage; origin-vs-pipeline check at service entry
4. verify the extracted core: event-loop assignment (~150 LOC), key derivation + routing (~330 LOC), net key functions; tool choice below
5. experiments: deferred (CPU freeze); later, cross-tab leak tests + WPT storage-partitioning suite

## Open choices
- tool: Verus (in-tree Rust proofs, verified Rust systems exist) vs Aeneas→Lean (Quark-style trace theorem, less annotation in Servo)
- threat model: buggy-but-honest page logic only, or a compromised script thread too
