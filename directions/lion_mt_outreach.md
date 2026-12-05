# Lion authors: multi-threaded plans and email drafts
(authored by agents unless marked 🧑)

Short answer: no public sign that the Lion authors are building a multi-threaded verified Lion. They list it as future work. Nothing is sent; the drafts below need the human's approval.

## Evidence (searched 2026-12-05)

- paper, Section 6, verbatim: "Extending the verification to cover cross-thread work-stealing, where tasks migrate between cores and shared queues require concurrent reasoning, is a challenging direction for future work." (<https://coladog.github.io/assets/lion-sosp26.pdf>)
- repo <https://github.com/stonysystems/lion>: last push 2026-10-31, all by Ti Zhou (GitHub `coladog`, sole contributor)
  - branches: `main`, `SOSP26AE`, `srpc-lion` (last commit 2026-10-05, "utility: rebuild the sockets on lion-net; make mio, socket2 and tokio optional")
  - the only work-stealing code is a benchmark, `lion-benchmark/real-world/axum-work-stealing/README.md`, verbatim: "Where does a **thread-per-core** runtime (Lion) stand against a **multi-threaded work-stealing** one (Tokio) when per-request CPU cost is highly variable?"
  - no GitHub issues mention threads
- the paper argues work-stealing matters little, verbatim: "the majority of the confirmed liveness bugs in Tokio occur in single-threaded scheduling logic, not in multi-threaded synchronization."
- inference: active work is on networking (`srpc-lion`, `lion-net`), not multi-threading; private work would not show in these sources
- contacts: Ti Zhou, `tizhou1@cs.stonybrook.edu` (GitHub profile); Shuai Mu, Stony Brook faculty, advisor (email not checked)
  - Zihao Zhang and Omar Chowdhury not drafted; add if the human wants

## Draft 1: Ti Zhou (first author, maintainer)

To: tizhou1@cs.stonybrook.edu
Subject: Multi-threaded Lion?

Hi Ti,

I'm Steven Hé, a PhD student at USC working on verifying async Rust systems. I enjoyed the Lion paper and have been reading the SOSP26AE artifact.

Section 6 calls verifying cross-thread work-stealing a challenging direction for future work. Two questions:

1. Are you or your group working on a multi-threaded Lion, or planning to?
2. Do you want Lion to support multi-threaded async programs, e.g. Tokio's work-stealing runtime, or do you see thread-per-core as the intended design?

We are considering starting with the cross-thread pieces Lion currently trusts (`InterruptHandle::wake` and the cross-thread action queue). If that overlaps with your plans, we would rather collaborate than duplicate effort.

Thanks,
Steven

## Draft 2: Shuai Mu (advisor)

To: (Shuai Mu's Stony Brook email; to look up)
Subject: Lion and multi-threaded async runtimes

Dear Prof. Mu,

I'm Steven Hé, a PhD student at USC working on verified async Rust systems. Lion is very relevant to us.

Does your group plan to extend Lion's verification to multi-threaded, work-stealing runtimes, which the paper names as future work? And would you want Lion to support multi-threaded async programs?

We are thinking of verifying Lion's trusted cross-thread wake path as a first step. If this fits your plans, we would be glad to discuss coordinating or collaborating.

Best regards,
Steven Hé
