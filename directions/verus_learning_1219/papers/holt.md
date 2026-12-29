# Holt notes: Sharma, Tassarotti, Kaashoek, Zeldovich (MIT)
(authored by agents unless marked 🧑)

Paper: "Verifying Distributed Systems with Self-Checking Workloads", [arXiv 2612.15270](https://arxiv.org/abs/2612.15270). Page numbers are PDF pages. [INF] marks the note-taker's inference, not the paper's claim. Holt is not Verus: it targets Go and uses Lean with Iris/Grove concurrent separation logic. ReFlex targets Rust and is built on Verus. Holt was read in full; ReFlex was only skimmed (see reflex.md).

## 1. Problem in one sentence, and why it matters
LLM agents can now write the proofs, so the bottleneck is stating the right top-level theorem for a distributed system, in a form a developer can audit.
- p.1 Abstract: "While modern LLMs can write formal proofs with little human effort, formulating the right top-level theorems for complex systems remains challenging."
- p.1 Intro: "While LLMs can assist in writing these theorem statements, auditing them after the fact remains difficult, and there is a risk that the LLM has proven a theorem that misses properties that a developer cares about."
- Why it matters (p.6, etcd): "standard Kubernetes clusters, including the managed Kubernetes services of several major cloud providers, store all of their state in etcd." Real bugs remain despite heavy testing: "testing explores only some executions, and the bugs that remain occur in rare interleavings of failures, concurrent requests, and background tasks."

## 2. Why hard / why prior work fails
- Specs are unreadable to developers (p.1): "Prior verified distributed systems prove theorems expressed in mathematical formalisms that are unfamiliar to most developers, such as concurrent separation logic [16, 53, 81] or TLA+ [54]."
- Existing-test-derived theorems are too weak (p.1): "existing fuzz tests may exercise only a small part of a system, and the properties checked by asserts are typically simple, leaving out important aspects of correctness."
- Prior verification needs clean-slate code (p.12): "Prior work on formal verification of distributed and storage system implementations has focused on verifying clean-slate code written with verification in mind". "A key difference in this paper is that we verify existing distributed systems, which were not written for verification, and which therefore do not come with the intermediate specs and abstractions".
- Protocol-level (TLA+) work leaves a gap (p.12): "A limitation of protocol-level verification is that there can be gaps between the model of the protocol and an implementation."
- Testing/model checking (p.11): "distributed systems testing frameworks that run SCWs [24, 26, 98], model checkers [...], and runtime trace validators [27, 44] explore some system executions; Holt proves correctness across all executions."

## 3. Key new idea
Self-checking workload (SCW): an ordinary executable end-to-end test that asserts its own correctness (e.g. Porcupine linearizability check). The theorem is "this program never panics, in any execution."
- p.1 Abstract: "SCWs are as easy to write and understand as end-to-end tests, yet proving that an SCW never fails guarantees correctness across all concurrent interleavings, crashes, and network failures."
- p.2 §2: "Because the theorem quantifies over every choice the SCW and its environment can make (the operations that clients issue, when they issue them, the scheduling of threads, and the messages that the network loses, reorders, or retransmits), it rules out bugs anywhere in the system implementation that such an execution could expose."
- p.3: "SCWs are often simpler to write than good integration tests because they do not require writing harnesses or test code that drives the system into specific concurrency configurations, network setups, or failure modes".
- The paper itself downplays novelty of the test form (p.11): "SCWs are similar to tests that have shown up in various prior work on bug finding; our primary contribution lies in showing that it is possible to prove theorems about end-to-end SCWs for realistic distributed systems."
- Mechanism (p.6, §3.3): "Because Lean checks every proof, developers need only audit the SCW and any new extensions or axioms they add." Agents prove "one function at a time sequentially", and CSL soundness "lifts those per-function proofs to the global SCW theorem." Holt supplies "natural language hints" / a staged agent "skill" (specs for cross-package interfaces first, fresh agent reviews specs, then one agent per package in parallel).
- [INF] The novelty is (a) the choice of theorem statement (test-shaped, audit-friendly), and (b) scale: proofs on unmodified production Go code via agents. It is not a new logic; it reuses Goose/Perennial/Grove/Iris (p.4).

## 4. What is checked vs trusted
Checked (Lean-checked proof): p.2 Theorem 1: "in every execution of this deployment, no thread panics or runs into undefined behavior", over any cluster config, with machines that "may crash at any step and restart", plus network loss/reorder/partition. p.4: this "precludes Go runtime errors ..., data races ..., interface misuse and malformed messages ..., and distributed-protocol or logic bugs that could cause the end-to-end check to fail."
Not checked / trusted:
- Only the workload's scope (p.4): "The key limitation of an SCW theorem is that it covers only its workload. For example, if an SCW does not exercise some operations or configurations, the theorem does not say anything about bugs in those settings."
- Only safety (p.2): "SCW theorems cover only safety properties, not liveness."
- Trusted assumptions (p.2): "the guarantees are subject to the correctness of Holt's trusted assumptions, including trusted semantics and specifications for unverified code like the Go runtime, gRPC, and the network (§3.2)."
- Axioms (p.5): trusted CSL specs "are challenging to audit because they are written with CSL, and it is possible to state axioms with contradictory pre/postconditions." p.6: "Initial axioms have often turned out to be false for subtle reasons". etcd uses 138 axioms (Fig. 7).
- Unsupported Go (p.5): "Holt does not include an operational semantics for reflection or general unsafe Go".
- Reference implementations of external libs are audited only by "differential testing" (p.5).
- The SCW itself, the checker (Porcupine, proven correct by them: "we proved a theorem that Porcupine succeeds if and only if its recorded history is linearizable", p.8), and the models (Porcupine model, TLA+ model) are trusted/audited by humans.
- Real example of an SCW being too weak (p.8): an SCW "persisted entries and the commit index together, so it was possible to prove the SCW without fixing this particular bug"; Antithesis's checker found a bug their SCW missed.

## 5. Evaluation
Systems: etcd (Raft lib, KV, watch, lease, auth, MVCC, WAL, Kubernetes storage layer), HashiCorp Raft, 7 research prototypes (CRAQ, VR, Rabia, EPaxos, QuePaxa, Gryff, SwiftPaxos) = "nine open-source production and research systems" (abstract). Plus an unrelated group's georeplicated transaction system (listed as "Anonymous").
Effort / cost numbers:
- etcd (p.2): "~32k lines of code proven with ~1M lines of proof and 138 axioms". Fig. 7: k8s storage 32,007 verified Go lines, 956,913 proof lines, 138 axioms; SCW itself 3,567+1,513 lines.
- Effort (p.6): "All proofs of these SCW theorems were written by AI agents (Claude Code). The verification effort took about 87 days, including improvements to Holt along the way. We directed the agents, made design decisions for complex APIs (such as the Raft library), and reviewed the SCWs."
- Prototypes (Fig. 9, p.10; "Claude Code with Opus 5.5"): second-run proof from scratch took 3.4 h / 1.0B tokens (CRAQ), 3.5 h / 1.4B (VR), 6.0 h / 2.3B (Rabia), 7.8 h / 3.2B (EPaxos), 4.0 h / 2.2B (QuePaxa), 8.4 h / 4.5B (Gryff), 24.5 h / 6.5B (SwiftPaxos). Conclusion (p.13): "seven research prototypes (3,000 to 10,500 lines of Go each) in 3 to 25 hours, with almost no developer input." Caveat: first agent run found the bugs; fixes were applied by hand before the timed second run (p.9).
- Same SCW template (319 lines Go) reused for all prototypes plus a short adapter each (p.9).
- Maintenance (p.9-10): 366 open etcd PRs; 211 changed no verified code; of the other 155, 143 re-proved (median 13 / 48 / 86 min by category; largest took 8 h); "five had bugs" confirmed with failing tests; 4 PRs agent gave up because they broke an axiom assumption.
- Bugs/fixes (Fig. 8): etcd fork 59 changes (18 bug fixes with failing Go test, 21 without), Raft 4, bbolt 12. HashiCorp Raft: "19 changes to the library, each with a Go test that fails." Prototypes: e.g. SwiftPaxos 24 bugs / 42 fixes, EPaxos 15 / 31 (Fig. 10). Examples: etcd single-voter ReadIndex stale-read bug, "fix was merged upstream into etcd-io/raft" (p.4); some fixes "adopted by their developers" (abstract).
- Performance (p.10-11): verified etcd within 5% of upstream ("0.96 for transactional puts with 1000 clients in memory"). Prototypes: first fixes cost up to 0.39x (EPaxos) / 0.60x (Rabia) / 0.61x (SwiftPaxos) worst-config throughput; after agent-redesigned fixes, 0.76 / 1.03 / 0.70.
Role of LLM agents: write essentially all specs and proofs (Claude Code). Humans write/review SCWs, models, axioms, and steer design. Lean is the trust anchor, not the LLM.

### Comparison with agent bug finding without proofs (§7, p.12)
- Paper's position: "bug finding is effective at finding bugs without having to precisely formulate a specification, but gives no guarantee whether more bugs remain. Formal verification, such as proving an SCW, guarantees that no more bugs remain within the scope of the theorem."
- Their experiment: for the bugs that proofs forced them to fix in etcd, EPaxos, SwiftPaxos ("39, 15, and 24 bugs respectively"), they ran Claude Code (Opus 5.5) per function: "Claude found a median of 24, 9, and 12 bugs in these systems respectively. Claude never found 5 bugs in EPaxos and 11 bugs in SwiftPaxos, largely in the two systems' recovery (8) and in SwiftPaxos's reuse of pooled descriptors (5)". Also: "More powerful models or higher effort levels can find more bugs, but a key difference with formal verification is knowing when to stop looking for bugs in a particular scope."
- Also (p.4): other efforts incl. "our own experiments asking LLMs to find bugs without carrying out proofs (§7) -- did not find this bug" (the etcd ReadIndex bug).
- [INF] Reading of the experiment: the agent was pointed at the specific function that already had a known bug, so it measures recall in a known location. The paper's main argument is the stopping condition: without a proof checker, an agent's answer is probabilistic, while a proof gives a machine-checked certificate within scope plus a small thing to audit. Whether that is worth the cost (87 days of agent-driven work for etcd, billions of tokens per prototype) is a judgment the paper does not settle.

## 6. Limitations admitted
- p.2: "SCW theorems cover only safety properties, not liveness. They also guarantee correctness only for the operations, configurations, and properties exercised by the workload. Finally, the guarantees are subject to the correctness of Holt's trusted assumptions".
- p.4: workload coverage is on the developer: "a developer just needs to focus on ensuring that their SCW adequately invokes the range of operations of the system" (p.12).
- p.9: some bugs "not significant enough for developers to fix yet", e.g. "a panic from overflow caused by 2^31 concurrent watches"; some unreported on a guess about developer interest.
- p.9: fixes cost performance until redesigned (above); verified EPaxos uses fast quorum 4 of 5 instead of 3 because original recovery is wrong and EPaxos* was "not verified".
- p.10: Holt framework gaps (unsupported `sync.Map` internals, 2 PRs); axioms break on config changes (4 PRs).
- Liveness bugs in etcd found by agents were not covered by the theorem (p.9).
- [INF] Scope: Go only, Lean/Iris toolchain, effort heavily tied to frontier-model agents; the human cost of writing good SCWs/models (e.g. 2,000+ lines of model for TLA+ trace SCWs) is not measured.
