# Async, concurrency and buffer libraries: listing
(authored by agents unless marked 🧑; Dec 24, 2026)

How to read this:
- Users are read from `rust-framework/Cargo.lock`. A lock file lists optional paths too, so "pulled by" does not show that the code runs.
- Line counts are lines that are neither blank nor comment. "whole src" includes tests and all features. "file" counts stop at the file's test module. "unsafe N" counts lines with the word `unsafe`.
- "nothing found" means one web search, often shared between several libraries, plus the public Creusot list below. It is weak evidence of absence.
- Liveness sentences are what a spec should say. They are not checked against the code.
- "Creusot list" = <https://github.com/nyuichi/rust-crate-proofs> (opened; its own claims, not rerun).
- Key related work, "Jackdaw" = <https://arxiv.org/pdf/2610.09198> (opened, evaluation and limitations read). It checks "a registered waker is eventually woken" on: tokio oneshot recv/closed, futures oneshot recv, and smol's EventListener, channel send/recv/close, async I/O and timer. Limits it states: assumes sequential consistency, trusts user annotations and its lifting from compiler IR, no cancellation, no one-at-a-time wake (Mutex, Semaphore), and it prunes tokio's cooperative-yield path.
- No crates source on this machine for crossbeam-queue, tracing-appender, keyed_priority_queue; their sizes are not checked.

## Tokio (direct dependency, 1.54.1)

### tokio: scheduler (`runtime/scheduler`, `task`)
- Runs spawned tasks on one or many threads, with work stealing. Everything async in Laravel Rust runs on it.
- Spec: a task is never polled by two threads at once, and is dropped exactly once. Liveness: a woken task is eventually polled, if every other task returns from its poll. Example: one task that re-wakes itself for ever must not stop a second woken task.
- Verified: not the real code. A pen-and-paper fairness argument for a model of the current-thread runtime only (<https://arxiv.org/abs/2610.06003>; search excerpts only; its Lean repo leaves these proofs as future work per those excerpts). Lion is a different runtime.
- Size: about 3.5k (scheduler) + 1.7k (task), whole dirs; unsafe, concurrent.

### tokio: sync primitives (`sync`)
- Mutex, Semaphore, Notify, oneshot, mpsc, watch, broadcast. Used by tokio users throughout (hyper, database clients, laravel-rust).
- Spec: permits are conserved (held + free = total), also when a waiting `acquire` is cancelled. A channel message is delivered once or handed back. Liveness: waiters are served first come first served, so an `acquire(5)` is not starved by a stream of `acquire(1)`, if holders release.
- Verified: only oneshot recv/closed, by Jackdaw (limits above). Nothing found for batch_semaphore, Notify, mpsc. `batch_semaphore.rs` and `notify.rs` contain loom hooks (bounded testing, not proof).
- Size: 9.3k whole dir; `batch_semaphore.rs` (under Mutex, RwLock, bounded mpsc) 576, `notify.rs` 595; unsafe, concurrent.

### tokio: timers (`time`, `runtime/time`)
- `sleep`, `timeout`, `interval`, on a hierarchical timer wheel. Request timeouts and retry delays.
- Spec: a sleep never completes before its deadline; reset or drop never fires the old deadline. Liveness: it completes at some point after the deadline, if the runtime keeps running.
- Verified: nothing found for Tokio's wheel (Jackdaw's timer is smol's).
- Size: 0.8k (`time`) + 1.3k (`runtime/time`); unsafe in the wheel, concurrent.

### tokio: I/O driver (`runtime/io`, `io`)
- Turns OS readiness events (via mio) into task wakeups. All sockets.
- Spec: readiness seen by the OS is not erased by a concurrent "would block" clear. Liveness: a task waiting on a socket that becomes readable is eventually woken.
- Verified: nothing found.
- Size: 1.3k driver, 6.4k `io` helpers; unsafe, concurrent.

## Around Tokio

### tokio-util (via h2, redis, tokio-postgres, reqwest, tower-http)
- Codecs, CancellationToken, TaskTracker, DelayQueue.
- Spec: cancelling a token cancels every child, including one created during the cancel. Liveness: every `cancelled().await` on those tokens then completes; `TaskTracker::wait` completes once closed and all tracked tasks finished.
- Verified: nothing found.
- Size: 6.4k whole src; token 428 (two files), TaskTracker 319; token is plain locks over Notify, concurrent.

### mio (only via tokio)
- Thin layer over epoll/kqueue plus a cross-thread `Waker`.
- Spec: events carry the token that was registered. Liveness: `Waker::wake` makes a current or next `poll` return.
- Verified: nothing found.
- Size: 8.3k whole src, much of it per-OS; unsafe FFI. The promise rests on the kernel, which a proof must assume.

### bytes (direct; also 40+ crates)
- Cheaply cloned and sliced byte buffers for HTTP bodies and protocols.
- Spec: each handle reads exactly its own byte range; `split_to(n)` gives two non-overlapping parts that join to the old one; memory is freed exactly once.
- Verified: partly. Creusot list has a sequential proof of one usage path of `Bytes` 1.11.1 with runtime fixes, not the whole API, no concurrency (<https://raw.githubusercontent.com/nyuichi/rust-crate-proofs/main/bytes/1.11.1/README.md>, opened). Kani harnesses for parts of BytesMut, bounded (<https://model-checking.github.io/kani-verifier-blog/2022/08/17/using-the-kani-rust-verifier-on-tokio-bytes.html>, search excerpt only).
- Size: 4.2k; heavy unsafe (141), atomics. A safety target, little liveness.

### futures-util (direct)
- Combinators, `FuturesUnordered` (many futures in one task), `Shared`, async Mutex, BiLock.
- Spec: `FuturesUnordered` yields each pushed future's output once. Liveness: a woken child is eventually polled, and one that keeps waking itself does not freeze the task (the code yields to the executor).
- Verified: nothing found.
- Size: 16k whole src; FuturesUnordered core 565 (three files); unsafe, concurrent.

### futures-channel (via hyper, tokio-postgres, redis, reqwest)
- oneshot and mpsc channels.
- Spec: a value is received once or returned to the sender. Liveness: dropping either end wakes the other side.
- Verified: oneshot recv only, by Jackdaw. Nothing found for mpsc.
- Size: 1.3k; a little unsafe, concurrent.

### async-stream (direct)
- A macro to write a stream with `yield`; small runtime part behind it.
- Spec: items come out in `yield` order, none lost or duplicated. Liveness: none beyond the body's own.
- Verified: nothing found (not searched by name).
- Size: 188; unsafe 2, plain (thread-local slot).

### event-listener, event-listener-strategy (via async-lock, via redis)
- "Wait until someone notifies me" primitive.
- Spec: `notify(n)` wakes at least n current listeners, or all if fewer; a notified listener that is dropped passes the notice on. Liveness: a listener created before the condition became true is eventually woken.
- Verified: smol's `EventListener` wait side appears in Jackdaw (15 lines checked); the notify list and pass-on logic were not. Nothing else found.
- Size: 1.3k + 0.3k; unsafe, concurrent.

### async-lock (via redis)
- Async Mutex, RwLock, Semaphore, OnceCell.
- Spec: mutual exclusion. Liveness: the Mutex switches to fair hand-off once a locker has waited 0.5 ms, so no locker starves (stated in `mutex.rs`).
- Verified: nothing found.
- Size: 2.4k whole src; mutex file 762 raw; unsafe, concurrent.

### parking (via event-listener)
- Block a thread until another calls `unpark`.
- Spec: one stored token. Liveness: `unpark` before or during `park` makes that `park` return.
- Verified: nothing found.
- Size: 191; no unsafe, concurrent.

### atomic-waker (via hyper, h2)
- Stores one waker so another thread can wake it.
- Spec: liveness: a wake is never lost.
- Verified: by us, Verus, real code, unpublished (`libs/atomic-waker-verus`; not re-opened here).
- Size: 99. Note: tokio and futures carry their own copies, not covered by that proof.

### want, try-lock (via hyper; want uses try-lock)
- want: the consumer tells the producer "I am ready for one item". hyper uses it for client back-pressure. try-lock: a lock that only tries, never blocks.
- Spec: liveness: after `Taker::want()` or cancel/drop, a `Giver` waiting in `poll_want` is eventually woken. try-lock: at most one holder.
- Verified: nothing found for either.
- Size: want 235, no unsafe, lock-free state machine with spin loops; try-lock 137, unsafe cell.

### sync_wrapper (direct; axum, reqwest, tower)
- Makes a non-`Sync` value `Sync` by allowing only `&mut` access.
- Spec: no shared reference to the inner value ever exists across threads. Safety only.
- Verified: nothing found (not searched by name). Size: 108; unsafe 4, plain.

## Data structures and locks

### slab (via futures-util, h2)
- A vector whose free slots are reused; returns integer keys.
- Spec: a live key returns its own value; `insert` never returns a live key.
- Verified: partly, Creusot list: counts and free-head bounds; key-value behaviour not proved.
- Size: 0.75k; unsafe 6, plain.

### sharded-slab (via tracing-subscriber)
- Concurrent slab, per-thread shards; stores tracing spans.
- Spec: a stale key never reads a reused slot's new value (generation check); removal waits for readers. Liveness: a slot marked for removal is freed when its last guard drops.
- Verified: nothing found.
- Size: 4.3k; unsafe, lock-free.

### arc-swap (via aws-sdk crates, redis, mysql_async)
- An `Arc` pointer that can be replaced atomically while many threads read.
- Spec: `load` returns a value that was current during the call; no use after free, no leak. Liveness: readers finish in a bounded number of steps even under constant writes (the crate's claim to check).
- Verified: nothing found.
- Size: 2.4k (core: `debt/` + `hybrid.rs`, about 1.2k raw); unsafe, lock-free, weak orderings.

### crossbeam-channel, crossbeam-queue, crossbeam-utils (channel via tracing-appender; queue via mysql_async)
- Thread channels, lock-free queues, parkers and wait groups.
- Spec: each message is received once, FIFO per sender; a bounded queue never exceeds capacity. Liveness: a blocked receiver wakes on send or disconnect.
- Verified: crossbeam's lock-free code: nothing found. Creusot list covers only `&mut` (sequential) use of the queues. verilith-sync is a separate Verus reimplementation of bounded queues and channels with progress claims (<https://docs.rs/verilith-sync/latest/verilith_sync/>, opened; not rerun).
- Size: channel 4.3k, utils 1.9k; unsafe, lock-free.

### parking_lot, parking_lot_core, lock_api (parking_lot via tokio-postgres, crossterm)
- Small fast mutex, RwLock, condvar; a global table of sleeping threads; generic lock wrappers.
- Spec: mutual exclusion. Liveness: no lost wakeup; "eventual fairness" means a waiter is periodically handed the lock, so it cannot starve.
- Verified: nothing found for these crates. verilith-sync (above) reimplements the API and drops fairness.
- Size: 3.6k + 2.5k + 3.1k; heavy unsafe, concurrent.

### once_cell, lazy_static, spin, thread_local (tracing, rustls; sharded-slab; crc-fast, multer; tracing-subscriber)
- One-time initialisation, spin locks, per-object thread-local storage.
- Spec: the initialiser succeeds at most once and all callers see that value. Liveness: if the initialiser panics or fails, a waiting caller gets to retry instead of sleeping for ever. Spin lock: exclusion only, no fairness.
- Verified: nothing found for these crates (write-once cells and spin locks have textbook proofs, not of this code).
- Size: 1.1k, 0.2k, 2.6k, 0.75k; unsafe, concurrent. thread_local's Laravel need is one per-thread span stack or filter map (not checked).

### keyed_priority_queue (via mysql_async)
- Priority queue whose entries can be updated by key. No source here.
- Spec: `pop` returns a highest-priority entry; index map and heap stay consistent.
- Verified: nothing found. Size not checked; presumably plain.

## Services, signals, logging

### signal-hook, signal-hook-registry (direct: laravel-rust, console; registry also via tokio)
- Run actions on Unix signals: graceful shutdown of servers and workers.
- Spec: handlers touch only async-signal-safe things; unregistering never frees data a running handler reads. Liveness: a delivered signal is eventually seen by the waiting iterator (repeats may merge); `register` returns even if signals keep arriving (its `write_barrier` waits for readers to leave).
- Verified: nothing found.
- Size: 1.2k + 0.7k; `half_lock.rs` 120; unsafe, concurrent, signal context.

### tower, tower-service (direct; axum, reqwest)
- The `Service` trait (ready, then call) and middleware: Buffer, limits, retry, balance, timeout.
- Spec: `call` only after `poll_ready`; a concurrency limit is never exceeded and its permit returns when the response future is dropped. Liveness: every request accepted by `Buffer` gets a response or an error, even if the worker dies.
- Verified: nothing found.
- Size: tower 6.7k (buffer service+worker 255); tower-service 45 (trait only); no unsafe.

### tracing-appender (direct)
- Writes logs from a background thread; rolls files.
- Spec: lines from one thread are written in order; drops are counted. Liveness: dropping the guard flushes queued lines, but only within a timeout (about 1 s), so the honest spec is conditional on a fast enough disk (<https://github.com/bindreams/hole/issues/1390>, search excerpt only).
- Verified: nothing found. Size not checked (no source here).

Skipped: none of the given libraries is only macros, bindings or tables.

## Best small candidates
(agent judgement; "no proof found" as defined above)
1. tokio `batch_semaphore` (576): FIFO, no starvation, cancel returns permits. Against: intrusive list and unsafe make it costly, and CQS (<https://arxiv.org/abs/2111.12682>, search excerpt) already proves a similar semaphore design in Iris.
2. want (235): a waiting producer is always woken. Against: tiny state machine close to atomic-waker, so little new to learn.
3. signal-hook-registry `half_lock` (120): writer finishes despite continuous signal readers. Against: liveness may need strong scheduling assumptions or be false in corner cases, and matters only at registration.
4. FuturesUnordered (565): every woken child is eventually polled. Against: lock-free intrusive queue with unsafe; Lion and Jackdaw make "wake leads to poll" look familiar.
5. tokio-util CancellationToken (428, over Notify): cancel reaches every descendant and waiter. Against: rests on trusting Notify, and locking makes it mostly a tree-invariant proof.
6. tower Buffer (255, over tokio mpsc and semaphore): every accepted request gets an answer. Against: nearly all hard concurrency is inside the trusted tokio primitives.
