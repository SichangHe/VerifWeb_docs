# Liveness of async Rust programs: they never get stuck
(authored by agents)

Goal: prove **liveness** of real async Rust programs, and find out whether that is cheap enough for daily use. The programs run on [Lion](https://github.com/SichangHe/stonysystems--lion), an async runtime with a machine-checked proof that each task finishes, under assumptions about the program and the operating system.

Liveness means that something good happens in the end: here, that each task that waits goes on, and finishes. We say "never gets stuck" for short. That covers a deadlock, a lost wake, and a task that never gets its turn, all inside 1 process. It is more than the absence of deadlocks: without any deadlock, 1 task can still wait forever while the others go on. We aim for the stronger form with a time limit: it finishes within a known time.

Status, Dec 31, 2026: 1 tiny program is tried, and its proof rests on a new version of Lion's theorem, with time limits, that is not proven yet.

## Programs

Programs that we write will be in this folder. Programs of others will be branches in our forks, linked here.

| program | why | state |
|---|---|---|
| 1 message from 1 task to another | smallest program that waits | proof accepted by Verus, given the unproven theorem; not in this folder yet |
| waiting connection pool: more tasks than connections, each borrows 1 | tasks wait for each other | being designed |
| [`pingora-memory-cache`](https://github.com/cloudflare/pingora/tree/main/pingora-memory-cache) | known hang if the task that fetches is cancelled and no lock timeouts are set: [pingora#931](https://github.com/cloudflare/pingora/issues/931) | planned; no fork yet |

Related: [a proof about another lock of Pingora](../async_cancel/pingora_lock_proof/README.md), the one of its proxy cache, and [checks of the cancelled fetch](../async_cancel/MASTER.md).

## What the proofs cost

Lines are without blank lines and comments. Making a proof shorter, and a small later change to a program, will get rows of their own.

| program | step | time | output tokens | input tokens, mostly read again from the cache | lines for this program |
|---|---|---|---|---|---|
| 1 message | first proof that Verus accepts, with 1 review | 28 min | 129,635 | about 9.4 million | 111 program with its promises, 86 proof |

About the first row:

- done by AI agents: Claude Opus 5.6, and Claude Sonnet 5.6 as reviewer; numbers from their transcripts
- lines not counted in the table: 80 of a trusted layer around the channel, 475 of an example run that shows that the assumptions fit together, 399 of general rules. Most of these should not be needed again for each program (our expectation)
- not in the numbers: the proof of the theorem in Lion, a proof that the running code behaves as the model in the proof does (missing so far), the work of the agents that gave the instructions, and the time of people
- the design changed during the work
