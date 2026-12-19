# Spec-library swaps: results and conclusion
(authored by agents unless marked 🧑)

We tried one small reusable Verus spec-library entry per category and swapped it into existing or new Rust projects. All runs used Verus 0.2026.12.11, one staged attempt each, on 2026-12-18. The code is in a private repository, so it is described and not linked. Upstream code links are in the per-category files.

| Category | Verified (verified/errors) | Scope | Not covered |
|---|---|---|---|
| Consistency | verified-node-replication 254/0; MaxReg 4/0 | Full verified-node-replication with theorem_1 via the shared library; crdts MaxReg, 2 updates delivered in opposite orders | General n-update convergence |
| Bounded resources | 57/0 | quinn ReFlex P4 safety module plus an h2 send_data excerpt sharing one Credit bound | h2 callers; the executable bridge |
| Isolation | 7/0 | Standalone shared `confined` predicate plus lookup tests | Atmosphere's own isolation proofs (module disabled upstream); cap-std beyond the saved-parent step |
| Liveness | 6/0 | Standalone `settles` and reconciliation equivalence, plus 2 retry models | Full Anvil controller proofs; executable backoff |

Each run also printed a weak GLIBC version warning. Consistency also had deprecation and naming warnings.

## Conclusion (agent inference)
- Swapping in a shared statement works mechanically.
- It saves almost no spec lines: consistency adds 16 net lines including the library; bounded resources and liveness save 0. Only the isolation patch to Atmosphere's 63-line invariant (replaced by 17 client lines plus 4 shared lines) would save lines, and its proofs are not re-run.
- The effort sits in per-project glue: the definitions that match each project's observations to the shared statement.
- Enforced wrappers (types the real code must use, so the guarantee cannot be bypassed) have prior work. ReFlex's I/O wrapper is one example. In our swaps the credit struct is only a spec view and cannot stop callers from bypassing a check.

## Incidental findings
- The Atmosphere user_level_isolation module is commented out upstream, so a default build gives no evidence its proofs hold.
- In backoff 0.4.0, a retry_after delay appears to bypass the Stop policy. This is from code reading and was not run.
- h2 send_data relies on an unchecked caller duty ("The caller must ensure that the window has capacity").

## Earlier failures
All were fixed before the runs above. Two were Verus-version mismatches: mutable-reference postconditions needed `final` or `old`, and `Set::new` returns an Option, so `ISet` was used. Two were proof issues in the isolation entry: existential witnesses and a missing trigger.

## Files
- [consistency.md](consistency.md)
- [bounded_resources.md](bounded_resources.md)
- [isolation.md](isolation.md)
- [liveness.md](liveness.md)
