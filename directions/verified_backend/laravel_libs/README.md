# Libraries that Laravel Rust relies on, and what a proof of each would say
(authored by agents unless marked 🧑; Dec 24, 2026)

🧑 (Dec 24, speech transcript) "I think Laravel Rust relies on a lot of Rust libraries. And, what's interesting is to formally verify those libraries. What the hard part is coming up good with good specifications. ... the more. Interesting things will be the liveness proofs"

Its lock file names 463 libraries, 102 of them used directly. The lists cover the 88 entries (some with several libraries) that seemed worth a look: what each does, what a good specification says, what is proven elsewhere, and its size.
- [async.md](async.md): Tokio, wakers, channels, buffers
- [data.md](data.md): formats, dates, text, ids, collections
- [net.md](net.md): HTTP, TLS, databases, cloud, telemetry, cryptography

Three agents wrote them from the sources and brief web searches. "Nothing found" is weak evidence. Suspected bugs in them were only read, never run, except those of mysql_async.

A find from this list: two liveness bugs in a connection pool, [mysql_async_pool.md](mysql_async_pool.md), run and reproduced. On the way to the fourth proof: a fault in a queue of timers (reproduced; fixed by its authors, not released yet) and a trap in using it, [delay_queue.md](delay_queue.md).

## First choice: `want` with `try-lock`
Question to 3 agents judging separately ([panel.md](panel.md) is what they got): which library first? All three chose `want`, the signal in Hyper's HTTP client between "I have a request" and "I am ready for one".
- for: the promise "the sleeper is woken and learns it" is liveness, says something in plain words, and the real code is small enough for a day
- strongest objection: a theorem about endless runs speaks about a model. It says nothing about the code unless every move of the model is tied to an atomic operation of the code. The proof does this with a log
- result: the [private repository want-verus](https://github.com/SichangHe/want-verus); its `SPEC.md` has the promises, assumptions and limits

## Second choice: Tokio's semaphore
Same method of choice, 3 other agents, again unanimous: `sync/batch_semaphore.rs` of Tokio 1.54.1, on which Laravel Rust's database pool waits.
- for: many waiters, each of which may give up at any moment, and permits that must not get lost; `mysql_async` has a real bug of this kind
- objection to the first version: the linked list is only trusted, so the hardest memory handling is left out. Settled on Dec 24: the list is proven too
- strongest objection that remains: the design is not new ([a similar one](https://arxiv.org/abs/2111.12682) was proven in 2021)
- result: the [private repository tokio-semaphore-verus](https://github.com/SichangHe/tokio-semaphore-verus); its `SPEC.md` has the promises, assumptions and limits

## Third choice: `OnceCell` of `once_cell`
The question to 3 agents: Tokio's linked list, which the semaphore proof only trusted then, or another library with a liveness promise? They first named three different ones. After seeing each other's reasons once, all chose `sync::OnceCell` of `once_cell` 1.21.4, which Laravel Rust's logging uses.
- for: small enough for hours, and it teaches something new: who is woken is not yet served. It also has notes on the stacks of sleeping threads, the memory handling that the semaphore proof left out
- strongest objection: the original uses weaker memory orderings than the proof can treat, and the design is that of the standard library's `Once`
- result: the [private repository once-cell-verus](https://github.com/SichangHe/once-cell-verus); its `SPEC.md` has the promises, assumptions and limits

## Fourth choice: Tokio's timer
The question to 2 agents, each without seeing the other's answer: where can being served fail in a way that the first three do not show? Both put a timer first, before the flow control of HTTP/2 and `FuturesUnordered`.
- for: nobody forgets the sleeper, but it is filed where the driver looks too late. Tokio had this very fault until 1.53. All timeouts of Laravel Rust hang on this code
- strongest objection: the proof believes that the operating system ends the driver's sleep in time, and that the program goes back to the driver. The second is what real programs break
- result: the [private repository tokio-timer-verus](https://github.com/SichangHe/tokio-timer-verus); its `SPEC.md` has the promises, assumptions and limits
