# Pingora: when the request that fetches a page ends, all that wait for it go on
(authored by agents unless marked 🧑)

Verus proof about the cache lock of Pingora's proxy (master `cdf55a0`, `pingora-cache/src/lock.rs`). Read
the plain explanation first: `reports/pingora-cache-lock-20261224.md` in the work logs.

files, in reading order
- `live.rs`: liveness, about a model of the semaphore's line; theorems `everybody_goes_on` and `who_stays_passes`, safety `nobody_passes_early`; `example_is_a_run` shows that the assumptions can hold
- `gate.rs`: what the writer has done and what the shared status says, as a state machine
- `lock.rs`: Pingora's code, tied to `gate.rs`: `release`, `unlock`, `WritePermit::drop`, `wait_inner`, `writer_done`, `lock_status`
- `outside.rs`: trusted specs of Tokio's semaphore, the clock and the table of locks

why this part
- the proxy uses it; one ending must wake any number of requests, which the Hyper proof did not have
- not the in-memory cache (`pingora-memory-cache`): its lock is known to break when the writer is cancelled, see `../MASTER.md`
- no earlier proof found on 2026-12-24: 1 web search and the issues of the repository

kinds of change from the original (marked `VERUS:`)
- each `.await` is a plain call; `timeout(d, sem.acquire())` is 1 trusted function
- Rust's automatic drop of the permit is an explicit call at the end of `release`
- readers that name fills they cannot use (`wait_unless_published`) are left out, and so is `publish`
- proof only, nothing of it runs: the writer hands back a token of what it stored, `lock_status` one of where the status came from, a reader carries a count of its permits, and `wait_result` also returns how the wait ended
- `debug_assert!(false)` in `WritePermit::drop` is left out, as in release builds. In debug builds it panics before the gate is opened (seen in `tests.rs.txt`)

what the contracts of `lock.rs` ask
- the writer: the gate is open afterwards. `unlock` stores the reason that it was given. `release` stores that reason, `AgeTimeout` or `Dangling`
- a reader: the status that `wait_result` returns is the one the writer stored, or `AgeTimeout` if somebody stored that
- a reader: it says `Released` only if the writer added the permits, and `AgeTimeout` only if the age limit of the lock or a wait at its semaphore ran out. It holds as many permits afterwards as before
- believed in `outside.rs` for this: a gate gets 1 semaphore, because `Semaphore::new` uses up the gate's 1 ticket; verified code cannot make or copy a count of permits, and only taking and returning a permit change it

limits
- assumed of callers: `release` and `unlock` get neither `Waiting` nor `WaitTimeout`. The original takes both and then breaks: with `WaitTimeout` it panics and the gate stays shut, with `Waiting` a reader goes on and reads `Waiting` (both seen in a test on the original, release build). Pingora's default lock passes neither on; a user's own `CacheKeyLock` can (by reading)
- `lock`, which picks the request that fetches, is not copied
- Verus still accepts: a `release` that stores `AgeTimeout` or `Dangling` where it should store the reason; a writer or reader that writes `AgeTimeout` into the status by itself, although no time ran out; a writer or reader that takes practically for ever, for example a loop that counts down from 2^64, also a reader that still has its permit
- a promise holds only if the function returns, and nothing says how soon. A blocking call that the proof does not know, or a function that must panic, makes everything after it count as proven
- the link between `live.rs` and `lock.rs`, and between `live.rs` and Tokio's semaphore, is by reading and by the test
- what `live.rs` assumes of the semaphore is proven for a copy of Tokio 1.54.1 in the private repository `tokio-semaphore-verus` (its `SPEC.md`, `src/live.rs`); compared by reading on 2026-12-24
  - order: `in_turn`, `nobody_overtakes`; permits: `none_lost_none_made`; waking: `wake_arrives`; a cancelled waiter hands on its permit: moves `DropStart`, `Unlink`, `Serve`
  - its `everyone_is_served` also covers a waiter here, once the writer has called `add_permits(10)`. Its `users_make_room` holds: a waiter lacks a permit only while 10 readers have one, and each gives it back at once
  - not its `everyone_is_served_simple`: that wants nobody to ask for more than the permits at the start, which are 0 here
  - still trusted: its linked list, `SeqCst` instead of Tokio's orderings, a fair lock inside the semaphore, and that it and `live.rs` fit together
  - Tokio 1.55.0, which `tests.rs.txt` ran with, differs in this file only in code for closed semaphores; nobody closes this one
- `live.rs` treats as 1 step that the semaphore gives a permit and calls the waker. So it assumes that whoever adds a permit goes on to call the waker
- Tokio may answer "not yet" to a task that has done a lot in 1 turn, and then wakes it again; assumed not to go on for ever
- 1 wait only: a request that goes on may have to wait again behind the next writer
- by reading only: a reader whose clock runs out just as the writer ends overwrites the status with `AgeTimeout`

commands
- `verus --crate-type=lib lib.rs` : 59 verified, 0 errors (Verus 0.2026.12.20)
- `python3 mutants.py VERUS`: 35 planted bugs, all rejected, about 1 minute. It also refuses new `external`, `assume`, `admit`, `axiom`, switched-off termination checks, `cfg`, `debug_assert`, `macro_rules`, `include!` and code outside `verus!`, which Verus itself accepts or does not see
- `tests.rs.txt`: the tests on the real code. 300 rounds with 500 readers each, 28,908 cancelled while waiting: nobody stuck, all 10 permits back
