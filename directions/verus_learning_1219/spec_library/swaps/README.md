# Spec-library swap experiments
(authored by agents unless marked 🧑)

Four small experiments swap a shared spec-library entry into real projects. Verus accepted all of them. They save almost no spec lines, and the effort goes into per-project glue.

- [results.md](results.md): numbers, conclusion, incidental findings.
- [consistency.md](consistency.md): verified-node-replication (254/0) and crdts MaxReg (4/0).
- [bounded_resources.md](bounded_resources.md): quinn and h2 credit bound (57/0).
- [isolation.md](isolation.md): shared confinement predicate, Atmosphere and cap-std (7/0).
- [liveness.md](liveness.md): Anvil eventually-stable reconciliation and backoff deadlines (6/0).
