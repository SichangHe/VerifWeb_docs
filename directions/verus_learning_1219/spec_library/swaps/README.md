# Spec-library swap experiments
(authored by agents unless marked 🧑)

Four small experiments replace a project's own specification by a shared one (a "swap"). Verus accepted what we ran, but only verified-node-replication was verified whole. The rest are excerpts, ports or standalone models of real projects; the patched Anvil and Atmosphere were not verified. The swaps save almost no spec lines, and the effort goes into per-project glue.

Numbers such as 254/0 are Verus's counts of verified items and errors.

- [results.md](results.md): numbers and conclusion.
- [consistency.md](consistency.md): verified-node-replication (254/0) and crdts MaxReg (4/0).
- [bounded_resources.md](bounded_resources.md): quinn and h2 credit bound (57/0).
- [isolation.md](isolation.md): shared confinement predicate, Atmosphere and cap-std (7/0).
- [liveness.md](liveness.md): Anvil eventually-stable reconciliation and backoff deadlines (6/0).
