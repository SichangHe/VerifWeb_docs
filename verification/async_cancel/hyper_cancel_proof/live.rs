//! Liveness: a caller who gives up makes the upload stop, some day.
//! The mailbox moves by the transitions of `chan.rs`, the same ones the real code is tied to; the 2
//! tasks move as the contracts in `hyper.rs` say (`upload_turn`, `answer_turn`).
use crate::chan::*;
use crate::hyper::*;
use crate::oneshot;
use crate::outside::*;
use crate::waker::*;
use std::task::Poll;
use vstd::prelude::*;

verus! {

type Mail = Chan::State<()>;

/// The upload task.
pub ghost enum Upload {
    /// Between 2 turns.
    Rest,
    /// Looking into the mailbox.
    Looking,
    /// Found no note, sends the body.
    Sending,
    /// Ended: it reset the stream.
    Reset,
    /// Ended: the body was over.
    Finished,
    /// Knows that no note will come; it only sends the body from now on.
    NoNote,
}

/// The answer task.
pub ghost enum Answer {
    Rest,
    /// Polls the server's answer, then asks whether the caller gave up.
    Checking,
    /// The caller gave up: runs `cancel`.
    Telling,
    /// `cancel` is over.
    Told,
    /// The server's answer (or an error) came first.
    Answered,
}

/// One request that has an upload task.
pub ghost struct Sys {
    pub mail: Mail,
    pub upload: Upload,
    /// The runtime has the upload task in its queue.
    pub upload_queued: bool,
    pub answer: Answer,
    pub answer_queued: bool,
    /// The caller gave up.
    pub gave_up: bool,
}

/// The number of the upload task.
pub spec const ME: int = 1;

pub open spec fn start(s: Sys) -> bool {
    &&& Mail::initialize(s.mail)
    // both tasks were just handed to the runtime
    &&& s.upload is Rest && s.upload_queued
    &&& s.answer is Rest && s.answer_queued
}

/// Who makes the next step.
pub ghost enum Who {
    /// The runtime starts a turn of the task.
    StartUpload,
    StartAnswer,
    /// The next atomic step of `Receiver::poll`, in the upload task.
    Look,
    /// The upload task's turn ends after its work on the body.
    Send,
    /// The answer task learns whether the answer is there and whether the caller gave up.
    Check,
    /// Tokio puts the question off to the next turn, because the task has done a lot in this one.
    PutOff,
    /// The next atomic step of `cancel`, in the answer task.
    Tell,
    /// Everybody else.
    Others,
}

/// One atomic step of `Sender::send` with the drop at its end.
pub open spec fn tell_step(a: Mail, b: Mail) -> bool {
    ||| Mail::tx_refuse(a, b, ())
    ||| Mail::tx_lock_data(a, b, ())
    ||| Mail::tx_lock_data_fails(a, b, ())
    ||| Mail::tx_put(a, b)
    ||| Mail::tx_put_ok(a, b)
    ||| Mail::tx_put_closed(a, b)
    ||| Mail::tx_relock_data(a, b)
    ||| Mail::tx_relock_data_fails(a, b)
    ||| Mail::tx_retract(a, b)
    ||| leave_step(a, b)
}

/// One atomic step of dropping the sender.
pub open spec fn leave_step(a: Mail, b: Mail) -> bool {
    ||| Mail::tx_complete(a, b)
    ||| Mail::tx_lock_waker(a, b)
    ||| Mail::tx_lock_waker_fails(a, b)
    ||| Mail::tx_take_waker(a, b)
    ||| wake_step(a, b)
}

/// The sender calls the waker of the upload task.
pub open spec fn wake_step(a: Mail, b: Mail) -> bool {
    exists|called: Woken| called.task() == ME && #[trigger] Mail::tx_wake(a, b, called)
}

/// One atomic step of `Receiver::poll`.
pub open spec fn look_step(a: Mail, b: Mail) -> bool {
    ||| Mail::rx_sees_complete(a, b)
    ||| Mail::rx_lock_waker(a, b, ME)
    ||| Mail::rx_lock_waker_fails(a, b)
    ||| Mail::rx_store_waker(a, b)
    ||| Mail::rx_sleep(a, b)
    ||| Mail::rx_lock_data(a, b)
    ||| Mail::rx_lock_data_fails(a, b)
    ||| Mail::rx_take_data(a, b)
}

/// One atomic step of dropping the receiver.
pub open spec fn rx_drop_step(a: Mail, b: Mail) -> bool {
    ||| Mail::rx_drop(a, b)
    ||| Mail::rx_drop_lock(a, b)
    ||| Mail::rx_drop_lock_fails(a, b)
    ||| Mail::rx_drop_take(a, b)
}

/// Where the upload task is once its look into the mailbox ended.
pub open spec fn after_look(looked: Last<()>) -> Upload {
    match looked {
        Last::Got(_) => Upload::Reset,
        Last::Waiting(_) => Upload::Sending,
        _ => Upload::NoNote,
    }
}

/// Whose turn has come, in state `s`.
pub open spec fn can(who: Who, s: Sys) -> bool {
    match who {
        Who::StartUpload => s.upload is Rest && s.upload_queued,
        Who::StartAnswer => s.answer is Rest && s.answer_queued,
        Who::Look => s.upload is Looking,
        Who::Send => s.upload is Sending,
        Who::Check | Who::PutOff => s.answer is Checking,
        Who::Tell => s.answer is Telling,
        Who::Others => false,
    }
}

pub open spec fn step(who: Who, a: Sys, b: Sys) -> bool {
    match who {
        Who::StartUpload => {
            &&& can(who, a)
            &&& Mail::rx_poll(a.mail, b.mail)
            &&& b == Sys { mail: b.mail, upload: Upload::Looking, upload_queued: false, ..a }
        },
        Who::Look => {
            &&& can(who, a)
            &&& look_step(a.mail, b.mail)
            &&& b == Sys {
                mail: b.mail,
                // `upload_turn`
                upload: match b.mail.rx {
                    Rx::Idle(looked) => after_look(looked),
                    _ => Upload::Looking,
                },
                ..a
            }
        },
        Who::Send => {
            &&& can(who, a)
            &&& b == (Sys { upload: Upload::Rest, ..a }) || b == (Sys { upload: Upload::Finished, ..a })
        },
        Who::StartAnswer => can(who, a) && b == (Sys { answer: Answer::Checking, answer_queued: false, ..a }),
        Who::Check => {
            &&& can(who, a)
            // `answer_turn`; it goes to rest only if the caller has not given up yet
            &&& {
                ||| b == Sys { answer: Answer::Answered, mail: b.mail, ..a } && Mail::tx_leave(a.mail, b.mail)
                ||| a.gave_up && b == Sys { answer: Answer::Telling, ..a }
                ||| !a.gave_up && b == Sys { answer: Answer::Rest, ..a }
            }
        },
        Who::PutOff => can(who, a) && b == (Sys { answer: Answer::Rest, answer_queued: true, ..a }),
        Who::Tell => {
            &&& can(who, a)
            &&& tell_step(a.mail, b.mail)
            &&& b == Sys {
                mail: b.mail,
                answer: if b.mail.tx is Done { Answer::Told } else { Answer::Telling },
                // the runtime queues a task that is woken
                upload_queued: a.upload_queued || wake_step(a.mail, b.mail),
                ..a
            }
        },
        Who::Others => {
            ||| b == a
            // the caller gives up, which wakes the answer task
            ||| b == Sys { gave_up: true, answer_queued: true, ..a }
            // a task is woken for another reason, e.g. there is room for more of the body
            ||| b == Sys { upload_queued: true, ..a }
            ||| b == Sys { answer_queued: true, ..a }
            // Rust drops the 2 ends of the mailbox when the tasks no longer need them
            ||| a.answer is Answered && leave_step(a.mail, b.mail) && b == Sys {
                mail: b.mail,
                upload_queued: a.upload_queued || wake_step(a.mail, b.mail),
                ..a
            }
            ||| (a.upload is Reset || a.upload is Finished || a.upload is NoNote) && rx_drop_step(a.mail, b.mail)
                && b == Sys { mail: b.mail, ..a }
        },
    }
}

/// An endless run: `run(i)` is the state after `i` steps.
pub open spec fn is_run(run: spec_fn(nat) -> Sys) -> bool {
    &&& start(run(0))
    &&& forall|i: nat| #[trigger] moves(run, i)
}

pub open spec fn moves(run: spec_fn(nat) -> Sys, i: nat) -> bool {
    exists|who: Who| #[trigger] step(who, run(i), run(i + 1))
}

/// Assumption: whoever can make a step makes it some day.
/// - the runtime runs every queued task
/// - the processor goes on with a function that has started
/// - each look at the body and at the server's answer returns
/// - Tokio does not put off for ever the question whether the caller gave up
pub open spec fn nobody_is_stopped(run: spec_fn(nat) -> Sys) -> bool {
    forall|who: Who, i: nat| #![trigger can(who, run(i))] can(who, run(i)) && !(who is PutOff) ==>
        exists|j: nat| j >= i && #[trigger] step(who, run(j), run(j + 1))
}

/// The upload has stopped, or the server's answer came before the answer task saw that the caller gave up.
pub open spec fn settled(s: Sys) -> bool {
    s.upload is Reset || s.upload is Finished || s.answer is Answered
}

/// **The theorem.** Once the caller has given up, the request settles.
pub proof fn giving_up_stops_the_upload(run: spec_fn(nat) -> Sys, i: nat)
    requires
        is_run(run),
        nobody_is_stopped(run),
        run(i).gave_up,
    ensures
        exists|j: nat| j >= i && settled(#[trigger] run(j)),
{
    always_inv(run, i);
    settles(run, i);
}

// ---- the proof ----

pub open spec fn inv(s: Sys) -> bool {
    &&& s.mail.invariant()
    // the tasks are where the mailbox says
    &&& match s.upload {
        Upload::Rest => s.mail.rx == Rx::<()>::Idle(Last::Fresh) && s.upload_queued
            || s.mail.rx == Rx::<()>::Idle(Last::Waiting(ME)),
        Upload::Sending => s.mail.rx == Rx::<()>::Idle(Last::Waiting(ME)),
        Upload::Looking => s.mail.rx is Polling || s.mail.rx == Rx::<()>::Holding(ME)
            || s.mail.rx == Rx::<()>::Registered(ME) || s.mail.rx is Finishing || s.mail.rx is HoldingData,
        Upload::NoNote => s.answer is Answered,
        _ => true,
    }
    &&& s.upload is Rest || s.upload is Sending || s.upload is Looking ==> !s.mail.closed && !s.mail.taken
    &&& s.mail.waker is Some ==> s.mail.waker == Some(ME)
    &&& s.mail.tx matches Tx::Waking(_, w) ==> w == ME
    &&& match s.answer {
        Answer::Rest => s.mail.tx is Idle && (s.gave_up ==> s.answer_queued),
        Answer::Checking => s.mail.tx is Idle,
        Answer::Telling => !(s.mail.tx is Done) && s.gave_up
            && (s.mail.tx is Idle || s.mail.tx is Putting || !(s.mail.tx.note() is Unsent)),
        Answer::Told => s.mail.tx is Done && !(s.mail.tx.note() is Unsent),
        Answer::Answered => s.mail.tx.note() is Unsent && !(s.mail.tx is Idle),
    }
    // the wake-up is not lost
    &&& s.mail.tx is Done && s.mail.rx == Rx::<()>::Idle(Last::Waiting(ME))
        && (s.upload is Rest || s.upload is Sending) ==> s.upload_queued
}

proof fn step_keeps_inv(who: Who, a: Sys, b: Sys)
    requires inv(a), step(who, a, b),
    ensures inv(b),
{
    mail_keeps_inv(a.mail, b.mail);
    match who {
        Who::StartUpload => { assert(inv(b)); },
        Who::StartAnswer => { assert(inv(b)); },
        Who::Look => { assert(inv(b)); },
        Who::Send => { assert(inv(b)); },
        Who::Check => { assert(inv(b)); },
        Who::PutOff => { assert(inv(b)); },
        Who::Tell => { assert(inv(b)); },
        Who::Others => { assert(inv(b)); },
    }
}

proof fn mail_keeps_inv(a: Mail, b: Mail)
    requires
        a.invariant(),
        a == b || tell_step(a, b) || look_step(a, b) || rx_drop_step(a, b) || Mail::rx_poll(a, b) || Mail::tx_leave(a, b),
    ensures b.invariant(),
{
}

proof fn always_inv(run: spec_fn(nat) -> Sys, i: nat)
    requires is_run(run),
    ensures inv(run(i)),
    decreases i,
{
    hide(inv);
    hide(step);
    assert(inv(run(0))) by { reveal(inv); }
    if i > 0 {
        let k = (i - 1) as nat;
        always_inv(run, k);
        assert(run(k + 1) == run(i));
        assert(moves(run, k));
        let who = choose|who: Who| #[trigger] step(who, run(k), run(k + 1));
        step_keeps_inv(who, run(k), run(k + 1));
    }
}

/// How many steps are still needed at most, once the caller has given up.
pub open spec fn left(s: Sys) -> nat {
    match s.answer {
        Answer::Rest | Answer::Checking => 39,
        Answer::Telling => 20 + tx_left(s.mail.tx),
        _ => match s.upload {
            Upload::Sending => 11,
            Upload::Rest => 10,
            _ => rx_left(s.mail.rx),
        },
    }
}

pub open spec fn tx_left(tx: Tx<()>) -> nat {
    match tx {
        Tx::Idle => 9,
        Tx::Putting(_) => 8,
        Tx::Put(_) => 7,
        Tx::PutClosed(_) => 6,
        Tx::Retracting(_) => 5,
        Tx::Leaving(_) => 4,
        Tx::Completed(_) => 3,
        Tx::Taking(_) => 2,
        Tx::Waking(_, _) => 1,
        Tx::Done(_) => 0,
    }
}

pub open spec fn rx_left(rx: Rx<()>) -> nat {
    match rx {
        Rx::Polling => 5,
        Rx::Holding(_) => 4,
        Rx::Registered(_) => 3,
        Rx::Finishing => 2,
        Rx::HoldingData => 1,
        _ => 0,
    }
}

/// Whose step brings the request closer to the end.
pub open spec fn helper(s: Sys) -> Who {
    match s.answer {
        Answer::Rest | Answer::Checking => Who::Check,
        Answer::Telling => Who::Tell,
        _ => match s.upload {
            Upload::Sending => Who::Send,
            Upload::Rest => Who::StartUpload,
            _ => Who::Look,
        },
    }
}

/// The helper's step brings the end closer; nobody else's step moves it away.
proof fn step_helps(who: Who, a: Sys, b: Sys)
    requires inv(a), step(who, a, b), a.gave_up, !settled(a),
    ensures
        b.gave_up,
        inv(b),
        settled(b) || left(b) < left(a) || (left(b) == left(a) && helper(b) == helper(a) && who != helper(a)),
{
    step_keeps_inv(who, a, b);
}

/// From `i` to `j` the end comes closer, or nothing changes for the helper.
proof fn waits(run: spec_fn(nat) -> Sys, i: nat, j: nat)
    requires is_run(run), i <= j, run(i).gave_up, !settled(run(i)),
    ensures
        (exists|k: nat| i <= k <= j && #[trigger] closer(run, i, k))
        || run(j).gave_up && !settled(run(j)) && left(run(j)) == left(run(i)) && helper(run(j)) == helper(run(i)),
    decreases j - i,
{
    hide(inv);
    hide(step);
    hide(left);
    hide(helper);
    hide(settled);
    if i < j {
        let p = (j - 1) as nat;
        waits(run, i, p);
        if !(exists|k: nat| i <= k <= p && #[trigger] closer(run, i, k)) {
            always_inv(run, p);
            assert(moves(run, p));
            let who = choose|who: Who| #[trigger] step(who, run(p), run(p + 1));
            step_helps(who, run(p), run(p + 1));
            assert(p + 1 == j);
            assert(run(p + 1) == run(j));
            assert(left(run(p)) == left(run(i)) && helper(run(p)) == helper(run(i)));
            if settled(run(j)) || left(run(j)) < left(run(i)) {
                assert(closer(run, i, j));
            } else {
                assert(run(j).gave_up && left(run(j)) == left(run(i)));
                assert(helper(run(j)) == helper(run(i)));
            }
        } else {
            let k = choose|k: nat| i <= k <= p && #[trigger] closer(run, i, k);
            assert(i <= k <= j && closer(run, i, k));
        }
    }
}

/// The request settles at `k`, or needs fewer steps there than at `i`.
spec fn closer(run: spec_fn(nat) -> Sys, i: nat, k: nat) -> bool {
    run(k).gave_up && (settled(run(k)) || left(run(k)) < left(run(i)))
}

proof fn settles(run: spec_fn(nat) -> Sys, i: nat)
    requires is_run(run), nobody_is_stopped(run), run(i).gave_up,
    ensures exists|j: nat| j >= i && settled(#[trigger] run(j)),
    decreases left(run(i)),
{
    hide(inv);
    hide(step);
    hide(left);
    hide(helper);
    hide(settled);
    if !settled(run(i)) {
        always_inv(run, i);
        let who = helper(run(i));
        // the answer task may first have to be started
        let from = if run(i).answer is Rest {
            assert(can(Who::StartAnswer, run(i))) by { reveal(inv); }
            let s = choose|s: nat| s >= i && #[trigger] step(Who::StartAnswer, run(s), run(s + 1));
            assert(run(s + 1).answer is Checking) by { reveal(step); }
            s + 1
        } else {
            i
        };
        assert(can(who, run(from)) && !(who is PutOff)) by { reveal(inv); reveal(helper); reveal(settled); }
        let j = choose|j: nat| j >= from && #[trigger] step(who, run(j), run(j + 1));
        waits(run, i, j);
        if exists|k: nat| i <= k <= j && #[trigger] closer(run, i, k) {
            let k = choose|k: nat| i <= k <= j && #[trigger] closer(run, i, k);
            if !settled(run(k)) {
                settles(run, k);
                let e = choose|e: nat| e >= k && settled(#[trigger] run(e));
                assert(e >= i);
            }
        } else {
            always_inv(run, j);
            step_helps(who, run(j), run(j + 1));
            assert(settled(run(j + 1)) || left(run(j + 1)) < left(run(i)));
            if settled(run(j + 1)) {
                return;
            }
            settles(run, j + 1);
            let e = choose|e: nat| e >= j + 1 && settled(#[trigger] run(e));
            assert(e >= i);
        }
    }
}

// ---- the assumption asks for nothing impossible ----

/// Whoever's turn has come can really make a step: no lock and no missing case stops the code.
pub proof fn never_stuck(who: Who, a: Sys)
    requires inv(a), can(who, a),
    ensures exists|b: Sys| #[trigger] step(who, a, b),
{
    match who {
        Who::StartUpload => {
            let m = Mail { rx: Rx::Polling, ..a.mail };
            assert(step(who, a, Sys { mail: m, upload: Upload::Looking, upload_queued: false, ..a }));
        },
        Who::PutOff => { assert(step(who, a, Sys { answer: Answer::Rest, answer_queued: true, ..a })); },
        Who::StartAnswer => { assert(step(who, a, Sys { answer: Answer::Checking, answer_queued: false, ..a })); },
        Who::Send => { assert(step(who, a, Sys { upload: Upload::Rest, ..a })); },
        Who::Check => {
            if a.gave_up {
                assert(step(who, a, Sys { answer: Answer::Telling, ..a }));
            } else {
                assert(step(who, a, Sys { answer: Answer::Rest, ..a }));
            }
        },
        Who::Look => {
            let m = look_next(a.mail);
            let up = match m.rx {
                Rx::Idle(Last::Got(_)) => Upload::Reset,
                Rx::Idle(Last::Waiting(_)) => Upload::Sending,
                Rx::Idle(_) => Upload::NoNote,
                _ => Upload::Looking,
            };
            assert(step(who, a, Sys { mail: m, upload: up, ..a }));
        },
        Who::Tell => {
            waking_is_possible(ME);
            let called = choose|w: Woken| w.task() == ME;
            let m = tell_next(a.mail, called);
            assert(a.mail.tx is Waking ==> Mail::tx_wake(a.mail, m, called));
            assert(step(who, a, Sys {
                mail: m,
                answer: if m.tx is Done { Answer::Told } else { Answer::Telling },
                upload_queued: a.upload_queued || wake_step(a.mail, m),
                ..a
            }));
        },
        Who::Others => {},
    }
}

spec fn look_next(m: Mail) -> Mail {
    match m.rx {
        Rx::Polling => if m.complete { Mail { rx: Rx::Finishing, ..m } }
            else if m.waker_lk { Mail { rx: Rx::Finishing, ..m } }
            else { Mail { rx: Rx::Holding(ME), waker_lk: true, ..m } },
        Rx::Holding(w) => Mail { rx: Rx::Registered(w), waker: Some(w), waker_lk: false, woken: None, ..m },
        Rx::Registered(w) => if m.complete { Mail { rx: Rx::Finishing, ..m } }
            else { Mail { rx: Rx::Idle(Last::Waiting(w)), ..m } },
        Rx::Finishing => if m.data_lk { Mail { rx: Rx::Idle(Last::Canceled), ..m } }
            else { Mail { rx: Rx::HoldingData, data_lk: true, ..m } },
        _ => Mail {
            rx: Rx::Idle(match m.data { Some(v) => Last::Got(v), None => Last::Canceled }),
            data: None, data_lk: false, taken: m.taken || m.data is Some, ..m
        },
    }
}

spec fn tell_next(m: Mail, called: Woken) -> Mail {
    match m.tx {
        Tx::Idle => if m.complete || m.data_lk { Mail { tx: Tx::Leaving(Note::Refused(())), ..m } }
            else { Mail { tx: Tx::Putting(()), data_lk: true, ..m } },
        Tx::Putting(v) => Mail { tx: Tx::Put(v), data: Some(v), data_lk: false, ..m },
        Tx::Put(v) => if m.complete { Mail { tx: Tx::PutClosed(v), ..m } }
            else { Mail { tx: Tx::Leaving(Note::Sent(v)), ..m } },
        Tx::PutClosed(v) => if m.data_lk { Mail { tx: Tx::Leaving(Note::Sent(v)), ..m } }
            else { Mail { tx: Tx::Retracting(v), data_lk: true, ..m } },
        Tx::Retracting(v) => Mail {
            tx: Tx::Leaving(if m.data is Some { Note::Refused(v) } else { Note::Sent(v) }),
            data: None, data_lk: false, ..m
        },
        Tx::Leaving(n) => Mail { tx: Tx::Completed(n), complete: true, ..m },
        Tx::Completed(n) => if m.waker_lk { Mail { tx: Tx::Done(n), ..m } }
            else { Mail { tx: Tx::Taking(n), waker_lk: true, ..m } },
        Tx::Taking(n) => Mail {
            tx: match m.waker { Some(w) => Tx::Waking(n, w), None => Tx::Done(n) },
            waker: None, waker_lk: false, ..m
        },
        Tx::Waking(n, w) => Mail { tx: Tx::Done(n), woken: Some(w), receipt: Some(called), ..m },
        Tx::Done(n) => m,
    }
}

// ---- the model allows all that the contracts of the real code allow ----

/// However a turn of the upload task ends, the model has that step.
pub proof fn upload_turns_are_modeled(a: Sys, looked: Last<()>, r: Poll<()>, pipe: PipeToSendStream)
    requires
        upload_turn(looked, r, pipe, ME),
        a.upload == after_look(looked),
    ensures
        match a.upload {
            Upload::Reset => r is Ready && pipe.reset() == Some(Reason::CANCEL),
            Upload::Sending => step(Who::Send, a, Sys { upload: if r is Ready { Upload::Finished } else { Upload::Rest }, ..a }),
            // from here on the model only says that no note will come
            Upload::NoNote => looked is Canceled,
            _ => false,
        },
{
}

/// However a turn of the answer task ends, the model has that step. `line` is the caller's line, and
/// the model's `gave_up` says at least as much as `line.gone()`.
pub proof fn answer_turns_are_modeled(a: Sys, pre: SendWhen, r: Poll<()>, post: SendWhen)
    requires
        pre.wf(),
        answer_turn(pre, r, post, ME),
        a.answer is Checking,
        a.mail.tx is Idle,
        post.gave_up@ matches Some(line) && line.gone() ==> a.gave_up,
    ensures
        match (r, post.gave_up@) {
            // it sleeps
            (Poll::Pending, _) => step(Who::Check, a, Sys { answer: Answer::Rest, ..a })
                || step(Who::PutOff, a, Sys { answer: Answer::Rest, answer_queued: true, ..a }),
            // the answer came: the sender is still unused, and Rust drops it
            (Poll::Ready(_), None) => post.when.cancel_tx == pre.when.cancel_tx && {
                let m = Mail { tx: Tx::Leaving(Note::Unsent), ..a.mail };
                step(Who::Check, a, Sys { answer: Answer::Answered, mail: m, ..a })
            },
            // the caller gave up: `cancel` runs to its end, where the model has `Told`
            (Poll::Ready(_), Some(_)) => step(Who::Check, a, Sys { answer: Answer::Telling, ..a })
                && post.when.told(pre.when.cancel_tx->0.chan()),
        },
{
}

} // verus!
