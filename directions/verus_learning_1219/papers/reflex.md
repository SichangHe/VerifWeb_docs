# ReFlex notes (arXiv 2612.17672)
(authored by agents unless marked 🧑)

ReFlex is Zhang, Yang, Chowdhury, Xu, Mu (Stony Brook / UIUC). Quotes are verbatim from the PDF. Page numbers are PDF pages. [INFERENCE] marks the note-taker's reading, not the paper's claim. The paper was skimmed (abstract, intro, §2-3 start, §4.5, §5, related work), not read end to end.

## 1. The problem, in one sentence, and why it matters
Prove that an existing, optimized Rust distributed system refines (is a legal implementation of) its abstract TLA-style spec, without rewriting the system or the spec to look alike.
- "We present REFLEX, a verification framework for proving that optimized distributed system implementations refine their abstract specifications, without forcing either to mirror the other's structure." (Abstract, p1)
- Why it matters: "Formal verification provides stronger correctness guarantees: by proving that a system satisfies its safety properties across all possible executions, it can rule out entire classes of bugs." (§1, p1)
- Payoff claimed: "We verify 35,960 lines of Rust code across these systems." "Verification uncovered 48 bugs, including 34 unknown ones." (§5, p9)

## 2. Why it is hard / why prior work fails
- IronFleet and AutoMan need the code to be shaped like the spec: "IronFleet's implementations are hand-written to mirror their specs, and AutoMan's are generated from them." (§1, p1)
- Real systems batch, pipeline, and use async I/O: "Rewriting such systems to follow the spec would sacrifice the very optimizations that make them fast." (§1, p1)
- Raft batching example: "one code step ... performs part of many spec actions, and each spec action completes only across several code steps." (§1, p1)
- Two concrete difficulties (§3.1, p3-4): (a) intermediate states, e.g. entries appended but not yet acked, have no spec counterpart, so a single state-to-state "view" function is hard to write. (b) Batching changes the observable messages: "the spec sends [ack1,ack2,ack3,ack4], while the implementation sends only [ack2,ack4]."
- The two classic fixes are rejected: "enriching the spec with implementation details makes it less abstract ... while restructuring the implementation is ... impractical." (§1, p1)

## 3. The key new idea
Ghost-log refinement ("flexible refinement"). Prove refinement through the code's effects, not its structure.
- "the proof interprets the code's semantic effects as a legal spec execution with the same observable behavior." (§1, p2)
- Analogy: "This idea is inspired by serializability in transaction processing". (§1, p2)
- Mechanism: "a ghost log: an append-only record of the code's spec-relevant effects, such as state changes and communication. The log exists only for verification and is erased at compilation." (§1, p2)
- Tickets mark which spec step each event belongs to, so interleaved events can be regrouped. (§3.2, p4)
- Two global obligations (§1, p2): "(1) the ghost log faithfully records the implementation's effects, and (2) the recorded effects can be regrouped into a legal execution of the spec."
- Made local: they become per-function contracts (`step_contract!`, `close_contract!`, §4.2, p7), "Each contract states what a step must preserve; proving every step against its contract and composing the resulting proofs establishes both obligations". (§1, p2)
- Soundness trick for batching: the log may contain "abstract sends" the code never performed. These are "safe because the spec's network may lose messages". Deliveries are the observations preserved, not sends. (§3.2, p5)
- Closing discipline: "at the end of each step, every Send event in the log must belong to a closed segment". It is stated as a cost: "Implementations that send a message and defer other effects of the same spec step ... must be restructured before our method applies." (§3.3, p6)
- Concurrency: per-lock local state match plus a shared atomic invariant for the rest (§4.4, p8).
- Reusable library: 9,772 LoC (Table 4, App. C, p20).
- Why it suits agents: "Such self-contained tasks are well suited to AI agents". The contracts "make the resulting proofs human-auditable." (§1, p2)

## 4. What is guaranteed, and what is trusted or unchecked
Guaranteed (checked by Verus):
- "Observable behavior. Every implementation execution has a legal spec execution with the same observable behavior. The implementation therefore satisfies every safety property of the spec that is stated over observable behavior." (§3.3, p6)
- State guarantee only conditionally: "If, at the end of every code step, each open segment contains either all of the state updates of its spec step or none of them, then the implementation's logical state ... is a state the spec can reach". (§3.3, p6) All six studies meet it.
- "This paper focuses on safety properties". (§2.1, p2)
- Fakery by the instrumentation is blocked: correspondence "compares the log with sources that ghost operations cannot modify, namely the implementation's concrete state and the I/O record, so an omitted, wrong, or fabricated event causes verification to fail." (§3.3, p5)

Trusted / human-audited (not machine-checked):
- The spec: "As in any verification effort, the spec itself is trusted." (§4.5, p9)
- The I/O boundary: "The argument trusts only that the I/O record captures the messages that actually cross the network and that their contents are interpreted correctly". (§3.3, p5) Humans audit "the I/O boundary" and "the external contracts". (§4.5, p9)
- Trusted base: "Besides the verifier, compiler, and OS, the verification trusts two kinds of code. Trusted external APIs ... Unverified functions ... I/O wrappers whose ... bodies perform the actual I/O and remain unverified." (§5, p9)
- Scope is a component, not the whole system: "We use REFLEX to verify the core components of the target systems" (§5.1, p9), e.g. "Raft core", "TCP", "Progress tracking" (Table 1, p10).
- The code is a port, not the original binary: "Verus supports a subset of Rust's language features ... so porting ... requires changing the original code." "86.1%–93.4% of the selected original code remains unchanged. We use differential testing ... but correctness does not depend on exact equivalence to the original code." (§5.2.1, p10)
- Unsafe code replaced: "Timely's SmallVec, are replaced by safe implementations". (§5.2.1, p10)
- Audit is not optional: "auditing ... uncovered mistakes in how our proofs were connected to the real systems, one of which had hidden a bug". (§4.5, p9) In OpenRaft a wrong I/O boundary "left the actual message-construction code outside verification". (§5.3, p11)

## 5. Evaluation
Systems (Table 1, p10): raft-rs (TiKV's Raft), OpenRaft, TiKV transaction layer, smoltcp (TCP), libp2p Kademlia, Timely progress tracking.

| System | Impl LoC | Proof LoC | Audit LoC | Bugs (total/new) | Hours |
|---|---|---|---|---|---|
| raft-rs | 6,563 | 21,041 | 242 | 8/3 | 19 |
| OpenRaft | 10,435 | 24,199 | 136 | 5/3 | 29 |
| TiKV txn | 8,182 | 46,452 | 211 | 5/2 | 42 |
| smoltcp | 3,342 | 5,267 | 114 | 14/11 | 8 |
| Kademlia | 4,746 | 13,902 | 173 | 15/14 | 20 |
| Timely | 2,692 | 10,271 | 52 | 1/1 | 13 |

The table's bug column is "Total / New" per system. The sums in the abstract are 48 total, 34 new. [Inference: the hours column is from the §5.3 text.]
- Totals: "The proofs comprise 121,132 lines; message view functions and I/O wrapper contracts, which require expert auditing, span 52–242 lines per system." (§5, p9) Audit surface is "approximately 0.5–2.2% of the proof code". (§1, p2)
- Role of LLM agents: "We used coding agents (Claude Code with Opus 5.5 and Fable 5.1/5.2) throughout the verification process, including porting code, instrumenting the code, applying contracts, and proving that individual code steps satisfy them. When an obligation could not be discharged, the agents reported potential bugs." (§5.3, p11)
- Cost: "one person verified all using a single individual Claude Ultra subscription. From porting the code to completing the refinement proof, verification took 8 hours for smoltcp, 13 for Timely, 19 for raft-rs, 20 for Kademlia, 29 for OpenRaft, and 42 for TiKV." (§5.3, p11) Total about 131 hours [my sum]. Tokens and dollars are not reported [inference: I found none].
- Human role: "define the verification scope, review bug findings, and audit whether the proofs capture real system behavior". (§5.3, p11)
- Performance: verified OpenRaft throughput "within ±4% of the original's and its p99 latency within ±3%"; raft-rs within ±6% and ±5%; TiKV "within ±1%"; smoltcp "about ±2%". (§6, p11) Timely p99 up to 12% worse with 16 workers (§6, p12). Kademlia cold start "10.9 seconds" original vs "0.4 seconds" verified, because a bug was fixed. (§6, p12)
- Extra bugs from external contracts: "Checking external contracts uncovered six bugs", found "using AI tools". (§5.2.2, p10)
- Agents are a tool, not the contribution: "REFLEX addresses a more foundational problem: structuring refinement proofs for optimized code into contracts that LLM agents can discharge." (§7, p12)

## 6. Limitations admitted
There is no dedicated limitations section [inference]. These are stated in the text:
- Safety only: "This paper focuses on safety properties" (§2.1, p2). Liveness appears only as related work.
- Closing-discipline restriction (quoted in §3.3, p6): code that sends a message and defers other effects of the same spec step "must be restructured before our method applies. We did not encounter this pattern in our six case studies."
- The state guarantee is conditional (§3.3, p6, above).
- Port, not original: some behavior-affecting changes. "invalid inputs that the original only warns about are rejected, because the proof holds only for valid inputs." (§5.2.1, p10)
- Component-level scope and external contracts that "must hold in real deployments" (§4.5, p9).
- Specs are trusted and are sometimes built from RFCs and prose: "When no formal model exists, we construct the spec from protocol standards, technical papers, and documents." (§5.1, p9)
- Wrong external contracts can pass: "a valid refinement proof can still rely on external contracts that are too restrictive for real deployments." (§5.3, p11)
- Proof effort depends on structure. Spec actions spanning code steps, and concurrency (TiKV 5.68:1 proof-to-impl), cost more. (§5.2.3, p10-11)
- Future work: "We plan to extend it into an automated development workflow". (§7, p12)
