//! Trusted: the code around the 2 tasks, which we do not prove. Each function says what we believe.
use crate::hyper::*;
use crate::waker::current;
use std::task::{Context, Poll};
use verus_state_machines_macros::*;
use vstd::prelude::*;

verus! {

pub open spec fn current_task(cx: Context<'_>) -> int { current(cx) }

#[allow(non_camel_case_types)]
pub enum Reason { CANCEL, Other }

#[verifier::external_body] pub struct ConnDropRef {}
#[verifier::external_body] pub struct Recorder {}
#[verifier::external_body] pub struct SendStream {}
#[verifier::external_body] pub struct Body {}
#[verifier::external_body] pub struct ResponseFuture {}
#[verifier::external_body] pub struct Response {}
#[verifier::external_body] pub struct Error {}

#[verifier::external_body] pub fn drop_conn_ref(x: ConnDropRef) { unimplemented!() }
#[verifier::external_body] pub fn drop_ping(x: Recorder) { unimplemented!() }
impl ConnDropRef { #[verifier::external_body] pub fn clone_ref(&self) -> ConnDropRef { unimplemented!() } }
impl Recorder { #[verifier::external_body] pub fn clone_ping(&self) -> Recorder { unimplemented!() } }

/// Sends the request body into the HTTP/2 stream.
#[verifier::external_body]
pub struct PipeToSendStream {}

impl PipeToSendStream {
    /// `h2::SendStream::send_reset` was called on the stream, last with this reason.
    pub uninterp spec fn reset(&self) -> Option<Reason>;

    /// The body is over: all sent, or an error.
    pub uninterp spec fn ended(&self) -> bool;

    /// The body ended with an error.
    pub uninterp spec fn failed(&self) -> bool;

    /// This task will be woken to send more.
    pub uninterp spec fn wakes(&self, task: int) -> bool;

    #[verifier::external_body]
    pub fn new(body: Body, tx: SendStream) -> (r: Self)
        ensures r.reset() is None,
    { unimplemented!() }

    #[verifier::external_body]
    pub fn send_reset(&mut self, reason: Reason)
        ensures final(self).reset() == (if old(self).reset() is None { Some(reason) } else { old(self).reset() }),
    { unimplemented!() }

    #[verifier::external_body]
    pub fn poll(&mut self, cx: &mut Context<'_>) -> (r: Poll<Result<(), Error>>)
        ensures
            // after an error in the caller's body, it resets the stream by itself
            !(r matches Poll::Ready(Err(_))) ==> final(self).reset() == old(self).reset(),
            r is Ready ==> final(self).ended(),
            r matches Poll::Ready(Err(_)) ==> final(self).failed(),
            r matches Poll::Ready(Ok(_)) ==> !final(self).failed(),
            r is Pending ==> final(self).wakes(current(*old(cx))),
            *final(cx) == *old(cx),
    { unimplemented!() }
}

/// The answer task without its end of the mailbox.
#[verifier::external_body]
pub struct ResponseRest {}

impl ResponseRest {
    /// The server's answer or an error came.
    pub uninterp spec fn answered(&self) -> bool;

    /// What came.
    pub uninterp spec fn result(&self) -> Result<Response, Error>;

    /// This task will be woken when the answer comes.
    pub uninterp spec fn wakes(&self, task: int) -> bool;

    #[verifier::external_body]
    pub fn new(fut: ResponseFuture, ping: Recorder, send_stream: Option<SendStream>) -> Self { unimplemented!() }

    /// `ResponseFutMap::poll`, which does not touch `cancel_tx`.
    #[verifier::external_body]
    pub fn poll(&mut self, cx: &mut Context<'_>) -> (r: Poll<Result<Response, Error>>)
        ensures
            r matches Poll::Ready(v) ==> final(self).answered() && final(self).result() == v,
            r is Pending ==> final(self).wakes(current(*old(cx))),
            *final(cx) == *old(cx),
    { unimplemented!() }
}

/// The line back to the caller: a Tokio `oneshot`, whose other end is dropped when the caller gives up.
#[verifier::external_body]
pub struct Callback {}

impl Callback {
    /// The caller gave up.
    pub uninterp spec fn gone(&self) -> bool;

    /// This task will be woken to ask again: when the caller gives up, or, if Tokio put the question
    /// off, soon.
    pub uninterp spec fn wakes(&self, task: int) -> bool;

    #[verifier::external_body]
    pub fn poll_canceled(&mut self, cx: &mut Context<'_>) -> (r: Poll<()>)
        ensures
            r is Pending ==> final(self).wakes(current(*old(cx))),
            r is Ready ==> final(self).gone(),
            *final(cx) == *old(cx),
    { unimplemented!() }

    #[verifier::external_body]
    pub fn send(self, val: Result<Response, Error>) -> (r: Tracked<Delivered>)
        ensures r@.line() == self, r@.val() == val,
    { unimplemented!() }
}

/// Each right and each permission below has such a field. It is not `Copy`, and private to this file, so nobody else can declare any of them to be `Copy`.
#[verifier::external_body]
struct Once;

/// Proof that `send` was called on the line `line()` with `val()`.
#[verifier::external_body]
pub tracked struct Delivered { once: Once }

impl Delivered {
    pub uninterp spec fn line(&self) -> Callback;
    pub uninterp spec fn val(&self) -> Result<Response, Error>;
}

pub struct FutCtx {
    pub is_connect: bool,
    pub eos: bool,
    pub fut: ResponseFuture,
    pub body_tx: SendStream,
    pub body: Body,
    pub cb: Callback,
}

/// The user's runtime, which runs the tasks.
#[verifier::external_body]
pub struct Executor {}

pub ghost enum Spawned { Upload(InstanceId), Answer(InstanceId) }

impl Executor {
    /// The tasks handed over so far, each with its mailbox.
    pub uninterp spec fn log(&self) -> Seq<Spawned>;
}

#[verifier::external_body]
pub fn execute_pipe(e: &mut Executor, pipe: PipeMap)
    requires
        pipe.wf(),
        pipe.cancel_rx is Some,
        pipe.cancel_rx->0.last() is Fresh,
    ensures final(e).log() == old(e).log().push(Spawned::Upload(pipe.cancel_rx->0.chan())),
{ unimplemented!() }

#[verifier::external_body]
pub fn execute_send(e: &mut Executor, send: SendWhen)
    requires send.wf(),
    ensures final(e).log() == old(e).log().push(Spawned::Answer(send.when.cancel_tx->0.chan())),
{ unimplemented!() }

} // verus!
