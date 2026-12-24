# Panel: which library to specify and prove first
(authored by agents unless marked 🧑)

🧑 (Dec 24, speech transcript) "I think Laravel Rust relies on a lot of Rust libraries. And, what's interesting is to formally verify those libraries. What the hard part is coming up good with good specifications. But yes, it is worth a try to Kind of formally verify them, proving that cancellation. Doesn't lose anything. I think is. A safety proof, but it's still okay. And auto merge proofs can also be fine, but the more. Interesting things will be the liveness proofs, and whatever agents do, I will need to be able to understand what they. Did, and learn from that. That's the important part. So they would need to be able to explain things extremely clearly and easy to understand."

Task: pick one small library. Its specification is written first and attacked by fresh agents, then the real code is proven with Verus (a proof checker for Rust), today, in about 6 hours of agent work. The human must learn from the result.

Lists with the promise of each library, what is already proven, and sizes: async.md, data.md, net.md in this folder. Sources: ~/.cargo/registry/src/index.crates.io-*/NAME-VERSION.

Taken by others: atomic-waker (done), parking (another agent, today), Hyper's cancellation (another agent), Tokio's work stealing (the human's own).

Main candidates:
- want 0.3.2 with try-lock 0.2.5 (about 250 and 80 lines of code): one side sleeps until the other says "I want a value" or "I am gone". Hyper's HTTP client uses it. Liveness: the sleeper is woken and learns it. All atomics SeqCst, which Verus supports directly. Liveness can be a theorem about endless runs, under stated assumptions on the scheduler
- mysql_async connection pool (about 900 lines): every task that waits for a connection gets one. Two suspected bugs, not tested. Async code, Tokio channels, a mutex and real connections around it
- hyper-util client pool (about 800): the same promise for HTTP connections
- cronexpr: finds the next matching time, and the search ends. Sequential. Needs a model of time zones
- multer: how a body is cut into chunks does not change the result. About 1000 lines
- ulid generator: ids strictly increase although the clock may step back. About 30 lines
- any other from the lists

Judge: can the promise be stated in plain words that teach something; is liveness central; can the real code (not only a model) be proven today; does it matter to users; is it new.
Output, at most 200 words: ranking of your top 3 with one reason each, the strongest objection to your own first choice, and one thing that the specification must not leave out.
