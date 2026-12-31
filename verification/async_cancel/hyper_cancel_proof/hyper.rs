//! Hyper master `c8161f43`, `src/proto/h2/client.rs` and `src/client/dispatch.rs`: the 2 tasks of an
//! HTTP/2 request. Lines marked `VERUS:` differ from the original; `Pin` is left out everywhere.
use crate::chan::*;
use crate::oneshot;
use crate::outside::*;
use std::task::{Context, Poll};
use verus_state_machines_macros::*;
use vstd::prelude::*;

verus! {

// ---- src/proto/h2/client.rs: the upload task ----

pub struct PipeMap {
    pub pipe: PipeToSendStream,
    pub conn_drop_ref: Option<ConnDropRef>,
    pub ping: Option<Recorder>,
    pub cancel_rx: Option<oneshot::Receiver<()>>,
    // VERUS: how the last look into the mailbox ended
    pub looked: Ghost<Last<()>>,
    pub left: Tracked<Option<Chan::rx<()>>>,
}

impl PipeMap {
    /// The upload task before and after each `poll` that returns `Pending`.
    pub open spec fn wf(&self) -> bool {
        &&& self.conn_drop_ref is Some
        &&& self.ping is Some
        &&& self.pipe.reset() is None
        &&& self.cancel_rx matches Some(rx) ==> rx.wf()
    }

    fn poll(&mut self, cx: &mut Context<'_>) -> (r: Poll<()>)
        requires old(self).wf(),
        ensures
            old(self).cancel_rx is None ==> final(self).cancel_rx is None,
            old(self).cancel_rx is Some ==> upload_turn(final(self).looked@, r, final(self).pipe, current_task(*old(cx))),
            // it keeps the mailbox until it knows that no note will come
            old(self).cancel_rx is Some ==> (final(self).cancel_rx is None <==> final(self).looked@ is Canceled),
            final(self).cancel_rx matches Some(rx) ==> rx.wf() && rx.chan() == old(self).cancel_rx->0.chan()
                && rx.last() == final(self).looked@,
            r is Pending ==> final(self).wf(),
            old(self).cancel_rx is Some && final(self).cancel_rx is None ==> (final(self).left@ matches Some(t)
                && t.instance_id() == old(self).cancel_rx->0.chan() && t.value() == Rx::<()>::Gone(Last::Canceled)),
            old(self).cancel_rx is None ==> body_turn(r, final(self).pipe, current_task(*old(cx))),
    {
        // VERUS: `this.cancel_rx.as_mut().map(|rx| Pin::new(rx).poll(cx))`
        let cancel_result = match &mut self.cancel_rx {
            Some(rx) => Some(rx.poll(cx)),
            None => None,
        };
        proof {
            if cancel_result is Some {
                self.looked@ = self.cancel_rx->0.last();
            }
        }
        match cancel_result {
            Some(Poll::Ready(Ok(()))) => {
                self.pipe.send_reset(Reason::CANCEL);
                drop_conn_ref(self.conn_drop_ref.take().expect("Future polled twice"));
                drop_ping(self.ping.take().expect("Future polled twice"));
                return Poll::Ready(());
            }
            Some(Poll::Ready(Err(_))) => {
                // VERUS: `*this.cancel_rx = None;`, which drops the receiver
                if let Some(rx) = self.cancel_rx.take() {
                    let Tracked(t) = rx.drop();
                    proof { *self.left.borrow_mut() = Some(t); }
                }
            }
            Some(Poll::Pending) | None => {}
        }

        match self.pipe.poll(cx) {
            Poll::Ready(result) => {
                drop_conn_ref(self.conn_drop_ref.take().expect("Future polled twice"));
                drop_ping(self.ping.take().expect("Future polled twice"));
                return Poll::Ready(());
            }
            Poll::Pending => (),
        }
        Poll::Pending
    }
}

/// One turn of the upload task, whose look into the mailbox ended as `looked`.
/// - the note is there: it resets the stream with `CANCEL` and ends
/// - otherwise it goes on with the body. If it sleeps, the mailbox knows whom to wake
pub open spec fn upload_turn(looked: Last<()>, r: Poll<()>, pipe: PipeToSendStream, me: int) -> bool {
    match looked {
        Last::Got(_) => r is Ready && pipe.reset() == Some(Reason::CANCEL),
        Last::Waiting(w) => w == me && body_turn(r, pipe, me),
        Last::Canceled => body_turn(r, pipe, me),
        Last::Fresh => false,
    }
}

/// It ends only when the body does, and resets the stream only when the body failed. If it sleeps, it
/// has asked the body for more.
pub open spec fn body_turn(r: Poll<()>, pipe: PipeToSendStream, me: int) -> bool {
    if r is Ready {
        pipe.ended() && (pipe.reset() is None || pipe.failed())
    } else {
        pipe.reset() is None && pipe.wakes(me)
    }
}

// ---- src/proto/h2/client.rs: the part of the answer task that holds the mailbox ----

pub struct ResponseFutMap {
    // VERUS: `fut`, `is_head`, `ping`, `send_stream`, `exec`: everything but `cancel_tx`
    pub rest: ResponseRest,
    pub cancel_tx: Option<oneshot::Sender<()>>,
    // VERUS: where the sender ended
    pub sent: Tracked<Option<Chan::tx<()>>>,
}

impl ResponseFutMap {
    pub open spec fn wf(&self) -> bool {
        self.cancel_tx matches Some(tx) && tx.wf()
    }

    /// `cancel` was called: the note went into this channel, or the upload task was gone.
    pub open spec fn told(&self, chan: InstanceId) -> bool {
        &&& self.sent@ matches Some(tx)
        &&& tx.instance_id() == chan
        &&& tx.value() matches Tx::Done(n)
        &&& n is Sent || n is Refused
    }

    pub fn cancel(&mut self)
        requires old(self).wf(),
        ensures final(self).told(old(self).cancel_tx->0.chan()),
    {
        if let Some(cancel_tx) = self.cancel_tx.take() {
            let (_, Tracked(tx)) = cancel_tx.send(());
            proof { *self.sent.borrow_mut() = Some(tx); }
        }
    }
}

// ---- src/client/dispatch.rs: the answer task ----

pub struct SendWhen {
    pub when: ResponseFutMap,
    pub call_back: Option<Callback>,
    // VERUS: the line back to the caller, as it was when it said that the caller gave up
    pub gave_up: Ghost<Option<Callback>>,
    // VERUS: proof that the caller was sent something
    pub delivered: Tracked<Option<Delivered>>,
}

impl SendWhen {
    pub open spec fn wf(&self) -> bool {
        self.when.wf() && self.call_back is Some
    }

    fn poll(&mut self, cx: &mut Context<'_>) -> (r: Poll<()>)
        requires old(self).wf(),
        ensures
            answer_turn(*old(self), r, *final(self), current_task(*old(cx))),
    {
        let mut call_back = self.call_back.take().expect("polled after complete");

        // VERUS: `Pin::new(&mut this.when).poll(cx)`; see `ResponseRest::poll`
        proof { self.gave_up@ = None; }
        match self.when.rest.poll(cx) {
            Poll::Ready(Ok(res)) => {
                let Tracked(d) = call_back.send(Ok(res));
                proof { *self.delivered.borrow_mut() = Some(d); }
                Poll::Ready(())
            }
            Poll::Pending => {
                match call_back.poll_canceled(cx) {
                    Poll::Ready(v) => v,
                    Poll::Pending => {
                        self.call_back = Some(call_back);
                        return Poll::Pending;
                    }
                }
                proof { self.gave_up@ = Some(call_back); }
                self.when.cancel();
                Poll::Ready(())
            }
            Poll::Ready(Err(e)) => {
                let Tracked(d) = call_back.send(Err(e));
                proof { *self.delivered.borrow_mut() = Some(d); }
                Poll::Ready(())
            }
        }
    }
}

/// One turn of the answer task.
/// - it sleeps, and will be woken when the answer comes and when the caller gives up
/// - it ends: the server's answer (or an error) came, it sends that to the caller and leaves the
///   mailbox alone; or the caller gave up, and it told the upload task
pub open spec fn answer_turn(pre: SendWhen, r: Poll<()>, post: SendWhen, me: int) -> bool {
    match r {
        Poll::Pending => post.wf() && post.when.cancel_tx == pre.when.cancel_tx && post.call_back->0.wakes(me)
            && post.when.rest.wakes(me),
        Poll::Ready(_) => match post.gave_up@ {
            None => post.when.rest.answered() && post.when.cancel_tx == pre.when.cancel_tx
                && (post.delivered@ matches Some(d) && d.line() == pre.call_back->0 && d.val() == post.when.rest.result()),
            Some(line) => line.gone() && post.when.told(pre.when.cancel_tx->0.chan()),
        },
    }
}

// ---- src/proto/h2/client.rs: where both tasks are born ----

/// VERUS: `ClientTask::poll_pipe`, with `ping` and `is_head` inside `rest`
fn poll_pipe(
    executor: &mut Executor, conn_drop_ref: &ConnDropRef, ping: Recorder, f: FutCtx, cx: &mut Context<'_>,
) -> (r: (Ghost<InstanceId>, Option<PipeToSendStream>))
    ensures
        // the 2 tasks share one mailbox
        final(executor).log() == old(executor).log().push(Spawned::Upload(r.0@)).push(Spawned::Answer(r.0@))
        // or there is nothing left to upload, so there is no upload task
        || final(executor).log() == old(executor).log().push(Spawned::Answer(r.0@))
            && (f.is_connect || f.eos || (r.1 matches Some(pipe) && pipe.ended())),
        r.1 matches Some(pipe) ==> pipe.reset() is None || pipe.failed(),
{
    let mut done: Option<PipeToSendStream> = None;
    let (cancel_tx, cancel_rx) = oneshot::channel::<()>();
    let ghost chan = cancel_tx.chan();
    let FutCtx { is_connect, eos, fut, body_tx, body, cb } = f;

    let send_stream = if !is_connect {
        if !eos {
            let mut pipe = PipeToSendStream::new(body, body_tx);

            match pipe.poll(cx) {
                // VERUS: Rust drops the receiver by itself
                Poll::Ready(_) => {
                    done = Some(pipe);
                    cancel_rx.drop();
                }
                Poll::Pending => {
                    let pipe = PipeMap {
                        pipe,
                        conn_drop_ref: Some(conn_drop_ref.clone_ref()),
                        ping: Some(ping.clone_ping()),
                        cancel_rx: Some(cancel_rx),
                        looked: Ghost(Last::Fresh),
                        left: Tracked(None),
                    };
                    execute_pipe(executor, pipe);
                }
            }
        } else {
            cancel_rx.drop();
        }

        None
    } else {
        cancel_rx.drop();
        Some(body_tx)
    };

    execute_send(executor, SendWhen {
        when: ResponseFutMap {
            rest: ResponseRest::new(fut, ping, send_stream),
            cancel_tx: Some(cancel_tx),
            sent: Tracked(None),
        },
        call_back: Some(cb),
        gave_up: Ghost(None),
        delivered: Tracked(None),
    });
    (Ghost(chan), done)
}

} // verus!
