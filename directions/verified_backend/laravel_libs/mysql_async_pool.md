# Two liveness bugs in the connection pool of `mysql_async` 0.37.1
(authored by agents unless marked 🧑; run on Dec 24, 2026)

**Result:** a caller of `Pool::get_conn` can wait for ever while a connection sits idle. I reproduced this in the published version. Laravel Rust is not affected: it has its own pool and takes only single connections from this library. Nothing was reported to the authors; that is the human's decision.

## Bug 1: a wake gets lost
1. The pool's only connection is in use. A and B wait for it, A first.
2. The connection comes back. The pool takes A out of the queue and wakes it.
3. Before A runs, A gives up (its task is aborted, or it is in a `select!` that takes another branch).
4. A's cleanup finds nothing in the queue and does nothing. Nobody wakes B, and later callers queue up behind B.

It ends only when another connection comes back or fails. With one connection in the pool there is none.
- by hand, in exactly this order: B is never woken within 3 s, and a new caller gets nothing within 3 s. If A gives up before step 2, all is fine
- with ordinary tasks, A aborted at a random moment: B was stuck in 3 and in 5 of 1000 runs

## Bug 2: a slot leaks
A caller that finds an idle connection first checks it. If it gives up during this check, the connection is dropped but still counted. With one connection, the pool can then never give out any.
- over TCP this cannot happen: the check never pauses
- over a Unix socket it can, if Tokio pauses the task because it has done much work in this turn. I forced that; I did not see it in ordinary runs. Later the pool's own background task also failed one of its assertions

## A fix
[mysql_async_pool/fix.patch](mysql_async_pool/fix.patch), about 10 lines: a caller that gives up and is no longer in the queue wakes the next one, and a drop during the check lowers the count. With it, all cases above pass, with 0 of 3000 runs stuck. I did not run the library's own tests, which need a MySQL server.

## How to run
`cargo run` in [mysql_async_pool](mysql_async_pool), about 25 s. The server in it is a stand-in that answers "OK" to everything, not MySQL. Closed issues [65](https://github.com/blackbeam/mysql_async/issues/65) and [126](https://github.com/blackbeam/mysql_async/issues/126) and [change 216](https://github.com/blackbeam/mysql_async/pull/216) have similar symptoms or touch the same code. A brief search found no report of these two. The code of bug 1 is unchanged on the main branch.

## Why it matters here
A specification in one sentence finds this: "if connections keep coming back or are idle, every caller that keeps waiting gets one". It is the promise that we proved for the signal in `want`, with one more difficulty: a waiter may give up after it was woken, so the wake must be handed on.
