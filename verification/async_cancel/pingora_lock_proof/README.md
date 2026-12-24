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
- `debug_assert!(false)` in `WritePermit::drop` is left out, as in release builds. In debug builds it panics before the gate is opened (seen in `tests.rs.txt`)

limits
- the link between `live.rs` and `lock.rs`, and between `live.rs` and Tokio's semaphore, is by reading and by the test
- `../SEMAPHORE_PROOF.md` proves for a copy of the semaphore that no permit is lost; that it wakes in order is trusted
- `live.rs` treats as 1 step that the semaphore gives a permit and calls the waker. So it assumes that whoever adds a permit goes on to call the waker
- Tokio may answer "not yet" to a task that has done a lot in 1 turn, and then wakes it again; assumed not to go on for ever
- `Semaphore::new` is trusted to give each gate a semaphore of its own
- 1 wait only: a request that goes on may have to wait again behind the next writer
- by reading only: a reader whose clock runs out just as the writer ends overwrites the status with `AgeTimeout`

commands
- `verus --crate-type=lib lib.rs` : 55 verified, 0 errors, 2 s (Verus 0.2026.12.06)
- `python3 mutants.py VERUS`: 16 planted bugs, all rejected, under 1 minute
- `tests.rs.txt`: the tests on the real code. 300 rounds with 500 readers each, 28,908 cancelled while waiting: nobody stuck, all 10 permits back
