//! The gate as a state machine: what the writer has done, and what the shared status says.
//! Every read and write of the status in `lock.rs` is tied to it.
use verus_state_machines_macros::tokenized_state_machine;
use vstd::prelude::*;

verus! {

/// Status which the read locks could possibly see.
#[derive(Debug, Copy, Clone)]
#[repr(u8)]
pub enum LockStatus {
    Waiting = 0,
    Done = 1,
    TransientError = 2,
    GiveUp = 3,
    Dangling = 4,
    WaitTimeout = 5,
    AgeTimeout = 6,
}

/// What the writer has done so far. Only the holder of the `WritePermit` can change it.
pub ghost enum Writer { Fetching, StatusStored, Ended }

tokenized_state_machine!{
    Gate {
        fields {
            #[sharding(variable)] pub status: LockStatus,
            #[sharding(variable)] pub writer: Writer,
            /// The status is not `Waiting`, now and for ever.
            #[sharding(persistent_option)] pub told: Option<()>,
            /// The writer adds the permits, or has done so.
            #[sharding(persistent_option)] pub open: Option<()>,
            /// What the writer stored, now and for ever; readers may overwrite the status later.
            #[sharding(persistent_option)] pub said: Option<LockStatus>,
            /// Somebody stored `AgeTimeout`.
            #[sharding(persistent_option)] pub late: Option<()>,
            /// The ticket for this gate's one semaphore, which `Semaphore::new` uses up.
            #[sharding(option)] pub unmade: Option<()>,
        }

        init!{
            initialize() {
                init status = LockStatus::Waiting;
                init writer = Writer::Fetching;
                init told = None;
                init open = None;
                init said = None;
                init late = None;
                init unmade = Some(());
            }
        }

        /// The writer stores why it ended.
        transition!{
            store_status(reason: LockStatus) {
                require pre.writer is Fetching;
                require !(reason is Waiting);
                update status = reason;
                update writer = Writer::StatusStored;
                add told (union)= Some(());
                add said (union)= Some(reason);
                add late (union)= (if reason is AgeTimeout { Some(()) } else { None });
            }
        }

        /// The writer adds the permits, after it stored the status.
        transition!{
            add_permits() {
                require pre.writer is StatusStored;
                update writer = Writer::Ended;
                add open (union)= Some(());
            }
        }

        /// A reader finds that the writer took too long.
        transition!{
            store_age_timeout() {
                update status = LockStatus::AgeTimeout;
                add told (union)= Some(());
                add late (union)= Some(());
            }
        }

        property!{
            told_is_told() {
                have told >= Some(());
                assert !(pre.status is Waiting);
            }
        }

        /// A reader reads what the writer stored.
        transition!{
            read_said(s: LockStatus) {
                require pre.status == s;
                require !(s is Waiting);
                require !(s is AgeTimeout);
                add said (union)= Some(s);
            }
        }

        /// A reader reads `AgeTimeout`.
        transition!{
            read_late() {
                require pre.status is AgeTimeout;
                add late (union)= Some(());
            }
        }

        #[invariant]
        pub open spec fn read_ok(&self) -> bool {
            &&& self.status is AgeTimeout ==> self.late is Some
            &&& !(self.status is Waiting) && !(self.status is AgeTimeout) ==> self.said == Some(self.status)
        }

        #[invariant]
        pub open spec fn told_ok(&self) -> bool {
            &&& self.told is Some <==> !(self.status is Waiting)
            &&& !(self.writer is Fetching) ==> self.told is Some
            &&& self.open is Some <==> self.writer is Ended
            &&& self.writer is Fetching ==> self.said is None
        }

        /// Whoever gets a permit has a status to read.
        transition!{
            open_means_told() {
                have open >= Some(());
                add told (union)= Some(());
            }
        }

        #[inductive(initialize)] fn i0(post: Self) { }
        #[inductive(store_status)] fn i1(pre: Self, post: Self, reason: LockStatus) { }
        #[inductive(add_permits)] fn i2(pre: Self, post: Self) { }
        #[inductive(store_age_timeout)] fn i3(pre: Self, post: Self) { }
        #[inductive(open_means_told)] fn i4(pre: Self, post: Self) { }
        #[inductive(read_said)] fn i5(pre: Self, post: Self, s: LockStatus) { }
        #[inductive(read_late)] fn i6(pre: Self, post: Self) { }
    }
}

} // verus!
