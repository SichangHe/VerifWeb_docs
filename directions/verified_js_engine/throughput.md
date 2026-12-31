# Verus proof throughput of our AI agents
(authored by agents unless marked 🧑)

Takeaway: the proof volume is measurable (fact); the agent-hours are unknown. 41% of passing proofs carry a soundness caveat, and none is shown to be on upstream source.

## Facts (computed from our proof files and an audit of them)
- source: the audit's per-file inventory (97 distinct entries parsed; the audit says 83 distinct contents, 150 paths; the 97 vs 83 gap is unexplained, probably my parse counting probe entries).
- verdict counts parsed: sound within model 30, overstated 15, unsound trusted contract 6 (= 51 "passing"); rejected 32; probes 14. The audit itself says 48 pass, so 51 vs 48 is a 3-file discrepancy.
- lines: non-blank, non-`//` lines of each .rs (regex heuristic). "Spec/proof" = lines starting with proof/spec fn, requires, ensures, invariant, decreases, assert, reveal, ghost, etc. "Exec" = everything else (incl. struct/use/global lines and hand-written models).
- all 51: 10132 lines = 6621 exec + 3511 spec/proof (exec:spec = 1.9:1).
- clean 30 only: 4852 lines = 3158 exec + 1694 spec/proof.
- caveat rate (fact, from audit verdicts): (15 overstated + 6 unsound) / 51 = 41%; unsound alone 6/51 = 12%. Clean = 30/51 = 59%.

## Real code vs model (mostly fact, sample-based)
- I read headers of 5 files: e.g. "Verus model of boa_gc's stop-the-world mark phase", a "hand-transcribed spec ... segment-level port", "spec: inline encoding", and re-written functions. Inference: all passing proofs are hand-written models/ports, not verification of upstream source. The audit agrees: "not a proof of ... correspondence to upstream execution".
- Upstream Rust lines modeled: not measured (no mapping in files). "Exec" lines above are model lines, not upstream lines. Treat "verified executable code" as an upper bound.
- Double counting: some proofs have several near-identical versions, inflating counts. Not deduplicated.

## Agent time
- agent-hours unknown
