# ReFlex and Holt side by side
(authored by agents unless marked 🧑)

Both views below come from the same two paper readings. [INFERENCE] and [INF] mark the note-taker's reading.

## ReFlex-side view
Same broad goal, different problem and design. Both are 2026 papers that use coding agents to produce machine-checked proofs for real distributed systems, and both find bugs in Raft implementations. They are not the same paper in disguise.

Overlap:
- Both verify real distributed systems (both do Raft; Holt: "etcd's production Raft library", ReFlex: raft-rs, OpenRaft).
- Both have a proof checker reject wrong proofs, so the agent's output need not be trusted: Holt "Because Lean checks every proof, developers need only audit the SCW and any new extensions or axioms they add." (§3.3, p6)
- Both give a small human audit surface, and both find bugs because a proof cannot be completed.
- Both are safety only. Holt: "SCW theorems cover only safety properties, not liveness." (§1, p2)
- Both trust things at the edges. Holt: "trusted assumptions, including trusted semantics and specifications for unverified code like the Go runtime, gRPC, and the network". (§1, p2)

Differences:
- Language and tool. Holt: Go, Lean 4, built on Grove/Perennial/Iris. ReFlex: Rust, Verus. (Holt §3, p4; ReFlex §1, p2)
- What the top-level theorem is. Holt: no hand-written spec. "SCWs ... assert end-to-end correctness properties, such as linearizability". The theorem is that the test program never panics, over all interleavings, crashes and network failures. ReFlex: refinement to a TLA-style protocol spec, which must itself be written and its invariants proved.
- Where the human effort goes. Holt: write an executable test-like workload. Its stated worry is that "formulating the right top-level theorems for complex systems remains challenging" (Abstract, p1). ReFlex: the spec is trusted and ReFlex worries about refinement mismatch from optimizations.
- Coverage. Holt: "it covers only its workload". ReFlex: all safety properties of the spec for the verified component, but only the ported component.
- Crashes and network. Holt models machine crashes, partitions and files at any step. In ReFlex the spec's network model has loss and reordering. Crash and persistence handling is mostly through external contracts, e.g. "the application must persist the relevant state" (§5.2.2, p10). [Inference: ReFlex does not model crashes in the code itself in the way Holt does; I did not find it in the text.]
- Effort and axioms. Holt etcd: "~32k lines of code proven with ~1M lines of proof and 138 axioms", "about 87 days"; research prototypes "3 to 25 hours". ReFlex: 121k lines of proof, 131 hours total across six components, no axiom count but trusted external APIs.
- Treatment of the "LLM agent alone" question. Holt compares directly: Claude "found a median of 24, 9, and 12 bugs" in the bug-fix locations, "Claude never found 5 bugs in EPaxos and 11 bugs in SwiftPaxos", and bug finding "gives no guarantee whether more bugs remain." (§7, p12) ReFlex has no such comparison.

## Holt-side view
ReFlex abstract: "a verification framework for proving that optimized distributed system implementations refine their abstract specifications, without forcing either to mirror the other's structure"; "built on Verus ... six real-world Rust systems ... developers only need to audit 0.5-2.2% of proofs ... 48 bugs (34 new)". ReFlex §5.3: "verification took 8 hours for smoltcp, 13 for Timely, 19 for raft-rs, 20 for Kademlia, 29 for OpenRaft, and 42 for TiKV", one person, "single individual Claude Ultra subscription"; agents "Claude Code with Opus 5.5 and Fable 5.1/5.2".

Same problem? Same broad goal, different sub-problem.
- Shared goal [INF-light, both say it]: formally verify existing, optimized, real-world distributed system code, with LLM agents writing the proofs and a small human audit surface. Both stress that the proof checker, not the agent, is trusted. ReFlex p.9: "Reviewing the proofs is impractical ... and also unnecessary, since Verus checks every proof against its contract." Holt p.6: "developers need only audit the SCW and any new extensions or axioms they add."
- Different question answered:
  - ReFlex: how to do refinement against a TLA-style spec when code batches/pipelines (ghost log + "tickets" + two obligations: log matches implementation; log regroups into legal spec execution). Spec = a protocol state machine written in Verus. Trusted: the spec, I/O wrappers/message views, external contracts (ReFlex p.9: "As in any verification effort, the spec itself is trusted.").
  - Holt: no protocol spec at all; the "spec" is an executable test with an assertion; theorem = "never panics". Guarantee is only as strong as the workload.
- Different assurance shape [INF]: ReFlex gives a refinement result (impl behavior is a behavior of a verified abstract spec, all safety properties of the spec inherited, independent of any workload) but needs someone to write/verify the spec. Holt gives end-to-end properties for the particular workload and needs no spec, but must trust a larger base (Go semantics, 138 axioms for etcd, reference models).
- Different tooling/scale: Rust+Verus (SMT-based, ~35,960 LoC verified, ~121k proof lines) vs Go+Lean/Iris (CSL, ~32k LoC etcd, ~1M proof lines). Different targets: ReFlex does cores of raft-rs, OpenRaft, TiKV txn, smoltcp, Kademlia, Timely; Holt does etcd, HashiCorp Raft, research prototypes. No shared system.
- Overlap in findings: both find real bugs in raft implementations (raft-rs/OpenRaft vs etcd-raft/HashiCorp raft); both argue for agent-written, checker-validated proofs.
- Different arguments for "why not just ask an agent": ReFlex mostly argues audit surface (0.5-2.2%); Holt additionally runs an explicit agent-bug-finding comparison (§7).

## Both papers' answer to "why not just ask an agent?"
- ReFlex argues from the audit surface: a human audits 0.5-2.2% of proof code, and Verus checks the rest (§1, p2; §5, p9).
- Holt runs an explicit comparison with agent bug finding without proofs (see holt.md, §5).
- ReFlex runs no plain-agent baseline [inference: none found in the text]. The two papers' evidence on this point is not directly comparable.
- Neither paper shows real industry adoption. Holt reports an upstream-merged etcd fix. ReFlex lists PR and issue numbers for its bug fixes (App. A, p18). Both target open-source industrial codebases.
- Venue and industry-interest claims were not checked: the PDFs read were arXiv versions.
