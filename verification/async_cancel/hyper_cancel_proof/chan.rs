//! The channel as a state machine: who holds which lock, who is where in the code, what is stored.
//! Every atomic operation of `oneshot.rs` is one transition here.
use crate::waker::Woken;
use verus_state_machines_macros::tokenized_state_machine;
use vstd::prelude::*;

verus! {

/// What the sender did with the note.
pub ghost enum Note<T> {
    Unsent,
    Sent(T),
    /// `send` gave the note back.
    Refused(T),
}

/// Where the sender is.
pub ghost enum Tx<T> {
    Idle,
    /// Holds the lock of the note, to store it.
    Putting(T),
    /// The note is stored; `send` has yet to look at `complete` again.
    Put(T),
    /// `send` saw that the receiver closed the channel meanwhile.
    PutClosed(T),
    /// Holds the lock of the note again, to take it back.
    Retracting(T),
    /// `send` is over, or was never called; the sender is about to be dropped.
    Leaving(Note<T>),
    /// `complete` is set.
    Completed(Note<T>),
    /// Holds the lock of the waker.
    Taking(Note<T>),
    /// Took the waker of this task, has yet to call it.
    Waking(Note<T>, int),
    Done(Note<T>),
}

/// How the receiver's last `poll` ended.
pub ghost enum Last<T> {
    Fresh,
    /// `Pending`: this task went to sleep.
    Waiting(int),
    Got(T),
    Canceled,
}

/// Where the receiver is.
pub ghost enum Rx<T> {
    /// Not inside a call.
    Idle(Last<T>),
    Polling,
    /// Holds the lock of the waker, to store this task's.
    Holding(int),
    /// The waker is stored; `poll` has yet to look at `complete` again.
    Registered(int),
    /// Saw that the channel is complete.
    Finishing,
    /// Holds the lock of the note.
    HoldingData,
    /// Being dropped: `complete` is set; holds the waker's lock; done with it.
    Dropping(Last<T>),
    DropHolding(Last<T>),
    Gone(Last<T>),
}

impl<T> Tx<T> {
    /// The sender has set `complete`.
    pub open spec fn completed(self) -> bool {
        self is Completed || self is Taking || self is Waking || self is Done
    }

    pub open spec fn note(self) -> Note<T> {
        match self {
            Tx::Idle | Tx::Putting(_) => Note::Unsent,
            Tx::Put(v) | Tx::PutClosed(v) | Tx::Retracting(v) => Note::Sent(v),
            Tx::Leaving(n) | Tx::Completed(n) | Tx::Taking(n) | Tx::Waking(n, _) | Tx::Done(n) => n,
        }
    }
}

tokenized_state_machine!{
    Chan<T> {
        fields {
            #[sharding(variable)] pub complete: bool,
            #[sharding(variable)] pub waker_lk: bool,
            #[sharding(variable)] pub waker: Option<int>,
            #[sharding(variable)] pub data_lk: bool,
            #[sharding(variable)] pub data: Option<T>,
            #[sharding(variable)] pub tx: Tx<T>,
            #[sharding(variable)] pub rx: Rx<T>,
            /// The receiver closed the channel or was dropped.
            #[sharding(not_tokenized)] pub closed: bool,
            /// The receiver took the note.
            #[sharding(not_tokenized)] pub taken: bool,
            /// The task woken since the receiver last stored a waker.
            #[sharding(not_tokenized)] pub woken: Option<int>,
            /// The proof that the sender really called the waker; it is given up here.
            #[sharding(storage_option)] pub receipt: Option<Woken>,
        }

        init!{
            initialize() {
                init complete = false;
                init waker_lk = false;
                init waker = None;
                init data_lk = false;
                init data = None;
                init tx = Tx::Idle;
                init rx = Rx::Idle(Last::Fresh);
                init closed = false;
                init taken = false;
                init woken = None;
                init receipt = None;
            }
        }

        // ---- sender ----
        /// `send` finds the channel closed before it stored the note.
        transition!{
            tx_refuse(v: T) {
                require pre.tx is Idle;
                require pre.complete;
                update tx = Tx::Leaving(Note::Refused(v));
            }
        }
        transition!{
            tx_lock_data(v: T) {
                require pre.tx is Idle;
                require !pre.data_lk;
                update data_lk = true;
                update tx = Tx::Putting(v);
            }
        }
        /// The note's lock is taken: the receiver closed the channel and polls.
        transition!{
            tx_lock_data_fails(v: T) {
                require pre.tx is Idle;
                require pre.data_lk;
                update tx = Tx::Leaving(Note::Refused(v));
            }
        }
        transition!{
            tx_put() {
                require let Tx::Putting(v) = pre.tx;
                update data = Some(v);
                update data_lk = false;
                update tx = Tx::Put(v);
            }
        }
        transition!{
            tx_put_ok() {
                require let Tx::Put(v) = pre.tx;
                require !pre.complete;
                update tx = Tx::Leaving(Note::Sent(v));
            }
        }
        transition!{
            tx_put_closed() {
                require let Tx::Put(v) = pre.tx;
                require pre.complete;
                update tx = Tx::PutClosed(v);
            }
        }
        transition!{
            tx_relock_data() {
                require let Tx::PutClosed(v) = pre.tx;
                require !pre.data_lk;
                update data_lk = true;
                update tx = Tx::Retracting(v);
            }
        }
        transition!{
            tx_relock_data_fails() {
                require let Tx::PutClosed(v) = pre.tx;
                require pre.data_lk;
                update tx = Tx::Leaving(Note::Sent(v));
            }
        }
        transition!{
            tx_retract() {
                require let Tx::Retracting(v) = pre.tx;
                update data = None;
                update data_lk = false;
                update tx = Tx::Leaving(if pre.data is Some { Note::Refused(v) } else { Note::Sent(v) });
            }
        }
        transition!{
            tx_leave() {
                require pre.tx is Idle;
                update tx = Tx::Leaving(Note::Unsent);
            }
        }
        transition!{
            tx_complete() {
                require let Tx::Leaving(n) = pre.tx;
                update complete = true;
                update tx = Tx::Completed(n);
            }
        }
        transition!{
            tx_lock_waker() {
                require let Tx::Completed(n) = pre.tx;
                require !pre.waker_lk;
                update waker_lk = true;
                update tx = Tx::Taking(n);
            }
        }
        /// The waker's lock is taken: the receiver is inside `poll` and will see `complete`.
        transition!{
            tx_lock_waker_fails() {
                require let Tx::Completed(n) = pre.tx;
                require pre.waker_lk;
                update tx = Tx::Done(n);
            }
        }
        transition!{
            tx_take_waker() {
                require let Tx::Taking(n) = pre.tx;
                update waker = None;
                update waker_lk = false;
                update tx = match pre.waker { Some(w) => Tx::Waking(n, w), None => Tx::Done(n) };
            }
        }
        transition!{
            tx_wake(called: Woken) {
                require let Tx::Waking(n, w) = pre.tx;
                require called.task() == w;
                deposit receipt += Some(called);
                update woken = Some(w);
                update tx = Tx::Done(n);
            }
        }

        // ---- receiver ----
        transition!{
            rx_poll() {
                require pre.rx is Idle;
                update rx = Rx::Polling;
            }
        }
        /// `poll` finds the channel complete, at its first or its second look.
        transition!{
            rx_sees_complete() {
                require pre.rx is Polling || pre.rx is Registered;
                require pre.complete;
                update rx = Rx::Finishing;
            }
        }
        transition!{
            rx_lock_waker(w: int) {
                require pre.rx is Polling;
                require !pre.waker_lk;
                update waker_lk = true;
                update rx = Rx::Holding(w);
            }
        }
        /// The waker's lock is taken: the sender is taking the waker, so the channel is complete.
        transition!{
            rx_lock_waker_fails() {
                require pre.rx is Polling;
                require pre.waker_lk;
                update rx = Rx::Finishing;
            }
        }
        transition!{
            rx_store_waker() {
                require let Rx::Holding(w) = pre.rx;
                update waker = Some(w);
                update waker_lk = false;
                update woken = None;
                update rx = Rx::Registered(w);
            }
        }
        transition!{
            rx_sleep() {
                require let Rx::Registered(w) = pre.rx;
                require !pre.complete;
                update rx = Rx::Idle(Last::Waiting(w));
            }
        }
        transition!{
            rx_lock_data() {
                require pre.rx is Finishing;
                require !pre.data_lk;
                update data_lk = true;
                update rx = Rx::HoldingData;
            }
        }
        transition!{
            rx_lock_data_fails() {
                require pre.rx is Finishing;
                require pre.data_lk;
                update rx = Rx::Idle(Last::Canceled);
            }
        }
        transition!{
            rx_take_data() {
                require pre.rx is HoldingData;
                update data = None;
                update data_lk = false;
                update taken = pre.taken || pre.data is Some;
                update rx = Rx::Idle(match pre.data { Some(v) => Last::Got(v), None => Last::Canceled });
            }
        }
        transition!{
            rx_close() {
                require pre.rx is Idle;
                update complete = true;
                update closed = true;
            }
        }
        transition!{
            rx_drop() {
                require let Rx::Idle(l) = pre.rx;
                update complete = true;
                update closed = true;
                update rx = Rx::Dropping(l);
            }
        }
        transition!{
            rx_drop_lock() {
                require let Rx::Dropping(l) = pre.rx;
                require !pre.waker_lk;
                update waker_lk = true;
                update rx = Rx::DropHolding(l);
            }
        }
        transition!{
            rx_drop_lock_fails() {
                require let Rx::Dropping(l) = pre.rx;
                require pre.waker_lk;
                update rx = Rx::Gone(l);
            }
        }
        transition!{
            rx_drop_take() {
                require let Rx::DropHolding(l) = pre.rx;
                update waker = None;
                update waker_lk = false;
                update rx = Rx::Gone(l);
            }
        }

        // ---- what always holds ----
        #[invariant]
        pub open spec fn complete_ok(&self) -> bool {
            &&& self.complete == (self.closed || self.tx.completed())
            &&& self.receipt is Some ==> self.tx is Done
            &&& self.tx is PutClosed || self.tx is Retracting ==> self.closed
            &&& self.rx is Finishing || self.rx is HoldingData ==> self.complete
            &&& self.rx is Dropping || self.rx is DropHolding || self.rx is Gone ==> self.closed
        }

        #[invariant]
        pub open spec fn locks_ok(&self) -> bool {
            &&& self.waker_lk == (self.tx is Taking || self.rx is Holding || self.rx is DropHolding)
            &&& !(self.tx is Taking && (self.rx is Holding || self.rx is DropHolding))
            &&& self.data_lk == (self.tx is Putting || self.tx is Retracting || self.rx is HoldingData)
            &&& !((self.tx is Putting || self.tx is Retracting) && self.rx is HoldingData)
        }

        /// Where the note is.
        #[invariant]
        pub open spec fn note_ok(&self) -> bool {
            match self.tx.note() {
                Note::Sent(v) => if self.taken { self.data is None } else { self.data == Some(v) },
                Note::Unsent => self.data is None && !self.taken,
                Note::Refused(_) => self.data is None && !self.taken && self.closed,
            }
        }

        /// Promise 1, no note is lost: an empty-handed end of `poll` has one of 3 honest reasons.
        #[invariant]
        pub open spec fn no_note_lost(&self) -> bool {
            &&& self.rx matches Rx::Idle(Last::Got(v)) ==> self.taken && self.tx.note() == Note::Sent(v)
            &&& self.rx is Idle && self.rx->Idle_0 is Canceled ==>
                self.closed || self.taken || (self.tx.completed() && self.tx.note() is Unsent)
        }

        /// Promise 2, no wake-up is lost: while the receiver sleeps, the sender either has its waker
        /// before it, or is just calling it, or has called it.
        #[invariant]
        pub open spec fn no_wake_lost(&self) -> bool {
            !self.closed ==> {
                &&& self.rx matches Rx::Idle(Last::Waiting(w)) ==> match self.tx {
                    Tx::Waking(_, w2) => w2 == w,
                    Tx::Done(_) => self.woken == Some(w),
                    _ => self.waker == Some(w),
                }
                &&& self.rx matches Rx::Registered(w) ==> !self.tx.completed() ==> self.waker == Some(w)
            }
        }

        #[inductive(initialize)] fn i0(post: Self) { }
        #[inductive(tx_refuse)] fn i1(pre: Self, post: Self, v: T) { }
        #[inductive(tx_lock_data)] fn i2(pre: Self, post: Self, v: T) { }
        #[inductive(tx_lock_data_fails)] fn i3(pre: Self, post: Self, v: T) { }
        #[inductive(tx_put)] fn i4(pre: Self, post: Self) { }
        #[inductive(tx_put_ok)] fn i5(pre: Self, post: Self) { }
        #[inductive(tx_put_closed)] fn i5b(pre: Self, post: Self) { }
        #[inductive(tx_relock_data)] fn i6(pre: Self, post: Self) { }
        #[inductive(tx_relock_data_fails)] fn i7(pre: Self, post: Self) { }
        #[inductive(tx_retract)] fn i8(pre: Self, post: Self) { }
        #[inductive(tx_leave)] fn i9(pre: Self, post: Self) { }
        #[inductive(tx_complete)] fn i10(pre: Self, post: Self) { }
        #[inductive(tx_lock_waker)] fn i11(pre: Self, post: Self) { }
        #[inductive(tx_lock_waker_fails)] fn i12(pre: Self, post: Self) { }
        #[inductive(tx_take_waker)] fn i13(pre: Self, post: Self) { }
        #[inductive(tx_wake)] fn i14(pre: Self, post: Self, called: Woken) { }
        #[inductive(rx_poll)] fn i15(pre: Self, post: Self) { }
        #[inductive(rx_sees_complete)] fn i16(pre: Self, post: Self) { }
        #[inductive(rx_lock_waker)] fn i17(pre: Self, post: Self, w: int) { }
        #[inductive(rx_lock_waker_fails)] fn i18(pre: Self, post: Self) { }
        #[inductive(rx_store_waker)] fn i19(pre: Self, post: Self) { }
        #[inductive(rx_sleep)] fn i20(pre: Self, post: Self) { }
        #[inductive(rx_lock_data)] fn i21(pre: Self, post: Self) { }
        #[inductive(rx_lock_data_fails)] fn i22(pre: Self, post: Self) { }
        #[inductive(rx_take_data)] fn i23(pre: Self, post: Self) { }
        #[inductive(rx_close)] fn i24(pre: Self, post: Self) { }
        #[inductive(rx_drop)] fn i25(pre: Self, post: Self) { }
        #[inductive(rx_drop_lock)] fn i26(pre: Self, post: Self) { }
        #[inductive(rx_drop_lock_fails)] fn i27(pre: Self, post: Self) { }
        #[inductive(rx_drop_take)] fn i28(pre: Self, post: Self) { }

        // ---- what the code may conclude ----
        /// What `send` takes back is the note it stored.
        property!{
            sent_is_stored() {
                require let Tx::Retracting(v) = pre.tx;
                assert pre.data is Some ==> pre.data == Some(v);
            }
        }
        /// The `assert!` in `send` holds.
        property!{
            box_is_empty() {
                require pre.tx is Putting;
                assert pre.data is None;
            }
        }
    }
}

} // verus!
