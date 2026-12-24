//! Trusted: Tokio's semaphore, the clock and the table of locks. Each function says what we believe.
use crate::gate::*;
use crate::lock::LockCore;
use std::sync::Arc;
use vstd::prelude::*;

verus! {

#[verifier::external_body] pub struct Duration {}
#[verifier::external_body] pub struct Elapsed {}
#[verifier::external_body] pub struct CacheKey {}

/// `lock_start` and `age_timeout`.
#[verifier::external_body] pub struct Age {}

impl Age {
    /// The age limit of this lock is over.
    pub uninterp spec fn over(&self) -> bool;

    /// `self.0.age_timeout.checked_sub(self.0.lock_start.elapsed())`
    #[verifier::external_body]
    pub fn left(&self) -> (r: Option<Duration>)
        ensures r is None ==> self.over(),
    { unimplemented!() }
    #[verifier::external_body] pub fn new(age_timeout: Duration) -> Age { unimplemented!() }
    #[verifier::external_body] pub fn expired(&self) -> bool { unimplemented!() }
}

impl CacheKey {
    #[verifier::external_body] pub fn combined(&self) -> u128 { unimplemented!() }
}

/// Nothing is said about what is in it: other requests may have replaced or removed any entry.
#[verifier::external_body] pub struct LockTable {}

impl LockTable {
    /// `self.lock_table.write(key).remove(&key)`
    #[verifier::external_body] pub fn remove(&self, key: &u128) -> Option<Arc<LockCore>> { unimplemented!() }
}

pub struct CacheLock { pub lock_table: LockTable }

/// `tokio::sync::Semaphore`, made with 0 permits. How it treats those who wait is in `live.rs`.
#[verifier::external_body] pub struct Semaphore {}

#[verifier::external_body] pub struct Permit {}

impl Semaphore {
    /// The gate that this semaphore is.
    pub uninterp spec fn gate(&self) -> InstanceId;

    /// A wait at this semaphore ran out of time.
    pub uninterp spec fn timed_out(&self) -> bool;

    /// There is a permit only if somebody added some.
    #[verifier::external_body]
    pub fn available_permits(&self) -> (r: (usize, Tracked<Option<Gate::open>>))
        ensures r.0 > 0 ==> (r.1@ matches Some(o) && o.instance_id() == self.gate()),
    { unimplemented!() }

    /// It keeps a copy of `open`, to show to those who get a permit.
    #[verifier::external_body]
    pub fn add_permits(&self, n: usize, Tracked(open): Tracked<Gate::open>) -> (r: Tracked<Added>)
        requires open.instance_id() == self.gate(),
        ensures r@.gate() == self.gate(), r@.n() == n,
    { unimplemented!() }

    #[verifier::external_body]
    pub fn new(n: usize, Tracked(ticket): Tracked<Gate::unmade>) -> (r: Self)
        requires n == 0,
        ensures r.gate() == ticket.instance_id(),
    { unimplemented!() }
}

/// Each right and each permission below has such a field. It is not `Copy`, and private to this file, so nobody else can declare any of them to be `Copy`.
#[verifier::external_body]
struct Once;

/// Proof that `add_permits(n)` was called on the semaphore of this gate.
#[verifier::external_body]
pub tracked struct Added { once: Once }

impl Added {
    pub uninterp spec fn gate(&self) -> InstanceId;
    pub uninterp spec fn n(&self) -> usize;
}

impl Permit {
    pub uninterp spec fn gate(&self) -> InstanceId;

    /// `SemaphorePermit::drop`
    #[verifier::external_body]
    pub fn give_back(self, Tracked(h): Tracked<&mut Holding>) -> (o: Tracked<Gate::open>)
        ensures o@.instance_id() == self.gate(), final(h).permits() == old(h).permits() - 1,
    { unimplemented!() }
}

/// How many permits a request holds. Proof only. Verified code can neither make nor copy one, and
/// only `timeout_acquire` and `give_back` change it.
#[verifier::external_body]
pub tracked struct Holding { once: Once }

impl Holding {
    pub uninterp spec fn permits(&self) -> int;
}

/// `timeout(duration, sem.acquire()).await`
#[verifier::external_body]
pub fn timeout_acquire(d: Duration, sem: &Semaphore, Tracked(h): Tracked<&mut Holding>) -> (r: Result<Permit, Elapsed>)
    ensures
        r matches Ok(p) ==> p.gate() == sem.gate() && final(h).permits() == old(h).permits() + 1,
        r is Err ==> sem.timed_out() && final(h).permits() == old(h).permits(),
{ unimplemented!() }

} // verus!
