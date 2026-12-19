# Swap targets for the spec-library experiment
(authored by agents unless marked 🧑)

Date: 2026-12-18. Method: `gh api` reads of public repos, Verus project list. Nothing built or run. "[inf]" = inference. Line counts for crates are bytes/35 from the GitHub tree API [inf, rough]. "Builds with current Verus" is only stated where the repo says so; otherwise unknown.

Categories: (a) replicated-state consistency, (b) bounded resources vs hostile peers, (c) isolation, (d) liveness.

## 0. Biggest finding: ReFlex's repo is public and is itself the largest pool of Verus-verified real crates

- Repo: https://github.com/reflex-prover/reflex (arXiv 2612.17672 badge in README). MIT license. CI workflow "Verus" "resolves the newest rolling prerelease at run time" (https://github.com/reflex-prover/reflex/blob/main/.github/workflows/verus.yml), so it tracks current Verus.
- Verified systems table (https://github.com/reflex-prover/reflex/blob/main/docs/verified-systems.md): raft-rs, OpenRaft, TiKV txn layer, smoltcp TCP, rust-libp2p Kademlia, Timely progress, quinn-proto streams/flow control, delta-rs commit loop, Qdrant consensus, PQSee.
- Consequence [inf]: several of the "unverified crate" ideas in the initial candidate list (raft-rs, quinn-proto flow control) are already verified by ReFlex, but against bespoke specs per system. They are therefore swap targets (part 1), not fresh-crate targets (part 2).
- Quinn example sizes (https://github.com/reflex-prover/reflex/blob/main/docs/ghost-log/quinn/verification-summary.md): "Specification 627 / Verified implementation 2,406 / Proof 7,563 / Trusted code 202" lines. Top theorem `theorem_exec_quinn` in `src/ports/quinn/connection/streams/exec_bridge.rs`. Properties P1-P6 (stream limit, receive credits, credit returned once, send credits, final size, delivery). Quote: "Safety only: nothing says a byte written is ever delivered."
- Caveat [inf]: the ReFlex specs are refinement-to-model (large, 627+ lines of spec + 1,598 proof lines of safety), so swapping means replacing a model-refinement spec with a short property; not a drop-in.

## 1. Existing Verus-verified projects

| Project | Cat | Top-level spec location | Spec size | Current-Verus build |
|---|---|---|---|---|
| verified-node-replication https://github.com/verus-lang/verified-node-replication | (a) linearizability. Best fit. | `verified-node-replication/src/lib.rs` "Top-Level Theorem" (theorem_1/2/3, `#[verus::trusted]`); linearization proof in `src/spec/linearization.rs` | lib.rs 27.7KB, spec/ dir ~ 230KB total (unbounded_log.rs 80KB) | Pushed 2026-12-15; README says build Verus via submodule/`tools/setup-verus.sh`; no version claim [unknown] |
| verified-ironkv https://github.com/verus-lang/verified-ironkv | (a) refinement of KV to abstract service; also (d) only in IronFleet original | `ironsht/src/abstract_service_t.rs` (AppRequest/AppReply only, 535B), `host_protocol_t.rs` (23KB), `main_t.rs` (trusted) | tiny abstract spec, ~60KB trusted `_t.rs` files | Last commit 2026-12-01 "Tighten the specs for the protocol"; builds via scons with Verus path. README: "this repository only verifies the 'host program'... doesn't replicate that layer" (the distributed refinement and liveness are NOT here) |
| anvil https://github.com/anvil-verifier/anvil | (d) ESR (eventually stable reconciliation). Best fit. | `src/controllers/<ctrl>/trusted/liveness_theorem.rs` (rabbitmq 9KB / ~164 lines; vdeployment 7.7KB), `safety_theorem.rs`, `trusted/spec_types.rs` | ~160 lines per controller liveness theorem; proofs 50-130KB per file (e.g. rabbitmq `proof/liveness/resource_match.rs` 128KB) | Active (pushed 2026-12-18). Specs in https://github.com/anvil-verifier/verus-tla (TLA embedding, 43 stars). Quote README: "a controller should *eventually* make the cluster state match its desired state, and stay in that desired state *stably*". Also Welder/CORE rely-guarantee composition |
| Lion https://github.com/stonysystems/lion (moved from coladog/lion, same description) | (d) liveness of async runtime (timers/wakes/IO) | `lion-liveness/src/composed/spec/assumptions.rs`, `.../composed/proof/end_to_end.rs` (54KB); shared spec crates `lion-framework-spec`, `lion-executor-spec`, `lion-reactor-spec` | TCB file: "126 trusted external_body items" ; liveness proof >1MB across inhabitation_*.rs | `TCB_and_limitations.md`: pinned Verus (`setup.sh`, `verus.config`); SOSP'26 AE branch. Strict-monotone-clock idealization disclosed (`assumptions.rs` comment). Rich (d) target with timeouts |
| microsoft/verified-storage (CapybaraKV) https://github.com/microsoft/verified-storage | (a)-adjacent: crash consistency + concurrent KV | `capybaraKV/capybarakv/src/kv2/spec_t.rs` (16.5KB), `concurrentspec_t.rs` (32KB, ConcurrentKvStoreView with frac/ghost_var resources) | ~50KB trusted spec | README only gives manual Verus build; pinned commit option. Linearizability of the concurrent KV is not stated in a named theorem I could find [inf, not confirmed] |
| mars-research/atmosphere https://github.com/mars-research/atmosphere | (c) isolation between containers. Best fit. | `kernel/verified/user_level_isolation/statemachine.rs` (32KB): `IsolationStateMachine`, `memory_inv` commented "//major isolation invariant": `get_address_space(a_p_ptr)[a_va].addr != get_address_space(b_p_ptr)[b_va].addr` for procs in disjoint container subtrees; proofs `new_thread_from_B_preserve_non_interference_A`, `mmap_from_B_preserve_non_interference_A` | ~1 file, one invariant + per-syscall preservation lemmas. Memory-only non-interference | Nix build (README). Pushed 2026-11-18. Verus version unstated [unknown] |
| verismo https://github.com/microsoft/verismo | (c) confidential-VM security module (integrity/confidentiality) | Not located; I did not find a single top-level theorem file | unknown | README: "verismo now builds and verifies against the latest Verus toolchain" (mid-2026 refresh). Also COCONUT-SVSM https://github.com/coconut-svsm/svsm integrates Verus incrementally |
| verified-memory-allocator https://github.com/verus-lang/verified-memory-allocator | none of the four; (b)-ish only as heap-bounds | -- | -- | Skip for this experiment [inf] |
| verified-nrkernel https://github.com/matthias-brun/verified-nrkernel (README: "proofs that it behaves according to a userspace process' expectations") | (c)-adjacent: page-table refines hardware translation model | `page-table/` | -- | Single-threaded; mention only |
| asterinas/vostd https://github.com/asterinas/vostd | (c) OS isolation primitives, unconfirmed | not inspected | -- | Active, pushed 2026-12-18; worth a look [inf] |
| verus-tla https://github.com/anvil-verifier/verus-tla | library for (d) | TLA embedding | -- | Is already a spec library of temporal operators; reuse directly |
| ReFlex cases (part 0) | (a) raft-rs, OpenRaft, TiKV (snapshot isolation), delta-rs, Qdrant; (b) quinn flow control, smoltcp "robustness to any peer"; (d) none stated (safety only) | `docs/ghost-log/<sys>/spec.md`, `docs/ghost-log/spec/raft-spec.md` (75KB), `openraft-spec.md` (86KB), `timely-spec.md` (32KB) | quinn 627 spec lines | CI against newest rolling Verus |

Other Verus-list entries not matching any category: verified-graphs, rlsf-verified (TLSF allocator), hekate-math, blubber (Solana in-place structures; "no unwinding in specified destructive phases"). Source: https://verus-lang.github.io/verus/publications-and-projects/

## 2. Unverified crates (no Verus project found; searched GitHub for "verus crdt verified" and the crates by name, found none) [inf: absence of search hits, not proof]

Sizes: bytes/35 from tree API. Core under ~5k lines is the filter.

### (a) Consistency
- crdts (rust-crdt): https://github.com/rust-crdt/rust-crdt . ~4.2k lines src (GCounter, PNCounter, GSet, ORSWOT, MVReg, LWWReg, VClock, Map, List, MerkleReg). README quote: "`merge(a, b)` is reflexive, commutative and associative"; "merge's are idempotent". Natural fit for a convergence/SEC library spec (commutative+assoc+idempotent merge, or op-based delivery). Per-type files are small (~100-400 lines) so start with GCounter/PNCounter/ORSWOT.
- left-right: https://github.com/jonhoo/left-right . ~2.1k lines. Concurrent read/write with oplog replay (same shape as node-replication). I did not retrieve its docs quote [unverified claim of property]; inspect docs before committing.
- raft-rs: ~11.6k lines src, `src/raft.rs` ~3.4k; and ALREADY verified by ReFlex. Not a fresh target.
- automerge (~83k lines) and diamond-types (~36k) too big.

### (b) Bounded resources
- governor: https://github.com/boinkor-net/governor . ~3.5k lines. GCRA rate limiter: "This library is an implementation of the Generic Cell Rate Algorithm (GCRA) for rate limiting" (README). Property: at most burst + rate*t admitted in any window. Small and arithmetic-heavy (Verus-friendly). Per-key keyed limiter = per-peer bound.
- tower limit (RateLimit/ConcurrencyLimit): https://github.com/tower-rs/tower/tree/master/tower/src/limit . ~330 lines. Smallest. Property: at most N in-flight / N per interval [inf from names].
- tokio batch semaphore: https://github.com/tokio-rs/tokio/blob/master/tokio/src/sync/batch_semaphore.rs ~30KB (<1k lines), but uses unsafe intrusive lists (hard) [inf].
- h2 flow control: https://github.com/hyperium/h2/blob/master/src/proto/streams/flow_control.rs only 8KB (~230 lines); whole streams dir ~7.3k lines. Doc comments describe window arithmetic ("This can go negative if a SETTINGS_INITIAL_WINDOW_SIZE is received"). Flow_control.rs alone is a nice tiny target. Same RFC family as quinn (already ReFlex-verified), so a (b) spec reused across h2 + quinn is a real library test.
- bytes: https://github.com/tokio-rs/bytes ~8.2k lines; unsafe-heavy, no (b) promise. Skip.
- wasmtime pooling allocator: https://github.com/bytecodealliance/wasmtime/tree/main/crates/wasmtime/src/runtime/vm/instance/allocator ~5.4k lines pooling*. Also a (b)/(c) hybrid (bounded memory per instance, slot disjointness). Not read in detail [inf].

### (c) Isolation
- cap-std: https://github.com/bytecodealliance/cap-std . ~4.9k lines. Quote: "Capability-based security seeks to avoid ambient authority, to make sandboxing..."; README example shows `dir.open("../hidden.txt")` fails and "symlink which would lead outside the sandbox also fails". Property: no path resolved through a Dir handle escapes that Dir. Needs a filesystem model [inf]; the path-resolution core (in cap-primitives, not counted) is the real target.
- Browser site partitioning: found no small standalone Rust crate [not found].
- wasmtime pooling: see (b).

### (d) Liveness
- backoff: https://github.com/ihrwein/backoff . ~1k lines. README: "Exponential backoff and retry... retry operations according to backoff policies". Properties: delay sequence bounded by max_interval, total elapsed bounded by max_elapsed_time then stops (eventual give-up). Doc not fully quoted [inf].
- tokio-retry: https://github.com/srijs/rust-tokio-retry (docs say djc/tokio-retry) ~470 lines. README: "Extensible, asynchronous retry behaviours". Smallest.
- tokio timer wheel: https://github.com/tokio-rs/tokio/tree/master/tokio/src/runtime/time ~2.3k lines. Doc: "Timing wheel implementation. This type provides the hashed timing wheel implementation". Property: a timer with deadline d fires by the first tick >= d. Lion already has a verified timer wheel (`lion-timer-wheel`), so this is directly comparable.
- raft-rs election: already ReFlex-verified (safety only).

## 3. Top picks (see summary in chat)
Reasoning: prefer targets with a short, nameable property AND a second independent system to swap against.
- (a) node-replication (linearizability, 3 named theorems, trivially swappable top theorem) and crdts (convergence; new crate).
- (b) governor/tower-limit (new, tiny, arithmetic) and quinn/h2 flow control (ReFlex quinn spec exists; h2 gives the second system).
- (c) atmosphere `memory_inv` (only existing Verus isolation spec found) and cap-std path confinement (new). Weakest category: only one existing Verus example.
- (d) anvil ESR (+verus-tla library) and Lion liveness; new: backoff / tokio-retry.

## Not done / uncertain
- Did not open verismo's isolation theorem, vostd, CapybaraKV linearizability, left-right docs.
- No project was built; "builds with current Verus" is only evidenced for ReFlex (CI tracks newest rolling) and VeriSMo (README claim).
