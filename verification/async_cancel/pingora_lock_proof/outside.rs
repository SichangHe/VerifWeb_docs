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
    /// `self.0.age_timeout.checked_sub(self.0.lock_start.elapsed())`
    #[verifier::external_body] pub fn left(&self) -> Option<Duration> { unimplemented!() }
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
    pub fn new(n: usize, Ghost(gate): Ghost<InstanceId>) -> (r: Self)
        requires n == 0,
        ensures r.gate() == gate,
    { unimplemented!() }
}

/// Proof that `add_permits(n)` was called on the semaphore of this gate.
#[verifier::external_body]
pub tracked struct Added {}

impl Added {
    pub uninterp spec fn gate(&self) -> InstanceId;
    pub uninterp spec fn n(&self) -> usize;
}

impl Permit {
    pub uninterp spec fn gate(&self) -> InstanceId;

    /// `SemaphorePermit::drop`
    #[verifier::external_body]
    pub fn give_back(self) -> (o: Tracked<Gate::open>)
        ensures o@.instance_id() == self.gate(),
    { unimplemented!() }
}

/// `timeout(duration, sem.acquire()).await`
#[verifier::external_body]
pub fn timeout_acquire(d: Duration, sem: &Semaphore) -> (r: Result<Permit, Elapsed>)
    ensures r matches Ok(p) ==> p.gate() == sem.gate(),
{ unimplemented!() }

} // verus!
