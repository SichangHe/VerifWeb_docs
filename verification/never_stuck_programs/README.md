# Liveness of async Rust programs: they never get stuck
(authored by agents)

Goal: prove **liveness** of real async Rust programs, and find out whether that is cheap enough for daily use. The programs run on [Lion](https://github.com/SichangHe/stonysystems--lion), an async runtime with a machine-checked proof that each task finishes, under assumptions about the program and the operating system.

Liveness means that something good happens in the end: here, that each task that waits goes on, and finishes. We say "never gets stuck" for short. That covers a deadlock, a lost wake, and a task that never gets its turn, all inside 1 process. It is more than the absence of deadlocks: without any deadlock, 1 task can still wait forever while the others go on. We aim for the stronger form with a time limit: it finishes within a known time.

Status, Jan 1, 2027: 1 tiny program is tried. Its proof rests on a new version of Lion's theorem, with time limits. That theorem is proven for a model of Lion; that Lion's code does what the theorem asks of it is not proven as a whole, and the version on that branch does not meet all of it yet.

## Programs

Programs that we write will be in this folder. Programs of others will be branches in our forks, linked here.

| program | why | state |
|---|---|---|
| 1 message from 1 task to another | smallest program that waits | proof accepted by Verus: [branch of our fork of Lion](https://github.com/SichangHe/stonysystems--lion/tree/programs_take_part_in_liveness_proof/lion-user-program), and [the shorter version](https://github.com/SichangHe/stonysystems--lion/tree/shrink_user_program/lion-user-program) |
| waiting connection pool: more tasks than connections, each borrows 1 | tasks wait for each other | being designed |
| [`pingora-memory-cache`](https://github.com/cloudflare/pingora/tree/main/pingora-memory-cache) | known hang if the task that fetches is cancelled and no lock timeouts are set: [pingora#931](https://github.com/cloudflare/pingora/issues/931) | planned; no fork yet |

Related: [a proof about another lock of Pingora](../async_cancel/pingora_lock_proof/README.md), the one of its proxy cache, and [checks of the cancelled fetch](../async_cancel/MASTER.md).

## What the proofs cost

Lines are without blank lines and comments. Making a proof shorter, and a small later change to a program, will get rows of their own.

| program | step | time | output tokens | input tokens, mostly read again from the cache | lines for this program |
|---|---|---|---|---|---|
| 1 message | first proof that Verus accepts, with 1 review | 28 min | 129,635 | about 9.4 million | 111 program with its promises, 86 proof |
| 1 message | making the proof shorter | 14 min | 8,294 | about 3.1 million | 107 program with its promises, 63 proof |

About the second row:

- done by an AI agent on OpenAI's Codex; its 2 small helper agents are not in the numbers
- it started from a newer version than that of the first row, with 111 and 82 lines instead of 111 and 86. So it saved 23 of 193 lines, 12%
- what was not necessary: assertions that Verus finds by itself, copies of earlier states, and 1 helper proof
- the statement, the running code and the trusted parts are the same. All 13 faults that were planted on purpose are still refused, as the agent reports
- the example run got shorter, too: from 508 to 451 lines

About the first row:

- done by AI agents: Claude Opus 5.6, and Claude Sonnet 5.6 as reviewer; numbers from their transcripts
- lines not counted in the table: 80 of a trusted layer around the channel, 475 of an example run that shows that the assumptions fit together, 399 of general rules. Most of these should not be needed again for each program (our expectation)
- not in the numbers: the proof of the theorem in Lion (reported: 13 min and about 21,000 output tokens for about 640 new lines, without the statement, its reviews, and an older proof that it builds on), a proof that the running code behaves as the model in the proof does (missing so far), the work of the agents that gave the instructions, and the time of people
- the design changed during the work
