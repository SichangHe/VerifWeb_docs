# Servo: many tabs in one process, verified isolation
(authored by agents unless marked 🧑)

Warning (Dec 23): an independent review found that the isolation claims below do not hold yet for a compromised script thread at Servo fork commit 743028730: it can run its own HTML as any site, read local files, and reach other sites' IndexedDB and Cache API data. The proofs check, but these paths are outside them. Fixes in progress.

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

## Decisions
- 🧑 Dec 10 (speech transcript): "The whole reason why we chose servo is you. We can use Rust. And ideally, the guarantee should be as strong as possible. As we can do them, of course. Ultimately, it depends."
- [I] read as: tool = Verus (proofs in Rust); threat model = compromised script thread (sends arbitrary requests, forged origins)

## Status
- `partition.rs`: Verus model of a shared service, verified (Verus 0.2026.12.06, z3 4.16.0; 8 verified, 0 errors)
  - service derives the key from the channel's pipeline id via the constellation registry, ignores the request's claimed key
  - theorem_noninterference: a partition's state after any interleaving = after deleting all other partitions' events, forged ones included
  - theorem_outputs: same for every reply to that partition
  - sanity check: making the service trust the claimed key breaks the proof ("postcondition not satisfied")
- [I] limits: abstract model, not Servo code yet; registry fixed (no pipeline creation/teardown); key function abstract; one store
- `lifecycle.rs`: adds script threads, pipeline create/close; verified (7 verified, 0 errors)
  - attacker: a compromised thread sends anything on any channel it ever held, incl. closed pipelines'
  - theorem_noninterference: a partition's store entry and control state are unchanged by deleting all sends from other partitions' threads
  - key invariant: every channel a thread holds names a closed pipeline or one with the thread's key
  - sanity checks, each breaks the proof: reusing pipeline ids; trusting the claimed key; re-keying a live thread
  - [I] implication for Servo: isolation granularity = script thread; a thread must host only one partition, so event-loop assignment (keyed by eTLD+1 today) must match the partition key, and pipeline ids must never be reused
- next: port to Servo's storage thread as verified exec code; needs a Servo build (CPU freeze, so via `cpu-run LOW`)
- `verified_core.md`: decision logic (storage grants + `script_may_send`, net grants + routing) moved into Servo crate `isolation_core`; the same file is built by cargo and verified by Verus (15 verified, 0 errors); storage and net partition tests pass, `cargo check -p servo` passes
- `toplevel_partition.md`: partition key is now (top-level site, frame site) for cookies, HTTP cache, web storage; per-pipeline channels granted by the constellation; Verus 18 verified, 0 errors; 16 sanity variants fail; storage and net partition tests pass, incl. iframe under two top-level sites; open judgment call: event loops per (top, site) for compromised-thread isolation (breaks web compat)
- `loop_split.md`: preference (default off) that keys event loops by (top-level site, site), so all channels a loop holds are of one partition; Verus 33 verified, 0 errors; 29 sanity variants fail; page-level tests pass; third-party iframes lose popups; open: script messages to the constellation are not authenticated
- `redirects.md`: a cross-site redirect or CSP-sandboxed response moves to a new pipeline with the loop and channels of its final site, without repeating a request; URLs claimed by a loop are checked against its grant; Verus 42 verified, 0 errors; 44 sanity variants fail; 17 page tests pass; a loop naming another pipeline in constellation messages: closed by the next item
- `constellation_messages.md`: each script event loop and worker manager has its own stamped channel to the constellation, which refuses messages that claim another loop's pipeline, origin, iframe or port; table of every message; Verus 71 verified, 0 errors; 79 sanity variants fail; 32 page tests pass, 10 of them forge messages; open: other channels (embedder, paint, canvas, WebGPU) not stamped, one address space
