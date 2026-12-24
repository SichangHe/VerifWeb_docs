//! Pingora master `cdf55a0`, `pingora-cache/src/lock.rs`: how a writer ends, and how a reader waits.
//! Lines marked `VERUS:` differ from the original; `README.md` lists the kinds of change.
use crate::gate::*;
use crate::outside::*;
use std::sync::Arc;
use vstd::atomic_ghost::*;
use vstd::prelude::*;

verus! {

impl LockStatus {
    /// VERUS: `From<LockStatus> for u8`
    fn into(self) -> (r: u8)
        ensures r == code(self),
    {
        match self {
            LockStatus::Waiting => 0,
            LockStatus::Done => 1,
            LockStatus::TransientError => 2,
            LockStatus::GiveUp => 3,
            LockStatus::Dangling => 4,
            LockStatus::WaitTimeout => 5,
            LockStatus::AgeTimeout => 6,
        }
    }

    /// VERUS: `From<u8> for LockStatus`, which uses `strum::FromRepr`
    fn from(v: u8) -> (r: LockStatus)
        ensures forall|s: LockStatus| v == code(s) ==> r == s,
    {
        match v {
            0 => LockStatus::Waiting,
            1 => LockStatus::Done,
            2 => LockStatus::TransientError,
            4 => LockStatus::Dangling,
            5 => LockStatus::WaitTimeout,
            6 => LockStatus::AgeTimeout,
            _ => LockStatus::GiveUp,
        }
    }
}

pub open spec fn code(s: LockStatus) -> u8 {
    match s {
        LockStatus::Waiting => 0,
        LockStatus::Done => 1,
        LockStatus::TransientError => 2,
        LockStatus::GiveUp => 3,
        LockStatus::Dangling => 4,
        LockStatus::WaitTimeout => 5,
        LockStatus::AgeTimeout => 6,
    }
}

struct_with_invariants!{
    // VERUS: `fill`, `published_any`, `stale_writer` and `extensions` are left out: not used here
    pub struct LockCore {
        pub age: Age,
        pub lock: Semaphore,
        pub lock_status: AtomicU8<_, Gate::status, _>,
        pub inst: Tracked<Gate::Instance>,
    }

    pub open spec fn wf(&self) -> bool {
        predicate { self.lock.gate() == self.inst@.id() }
        invariant on lock_status with (inst) is (v: u8, g: Gate::status) {
            &&& g.instance_id() == inst@.id()
            &&& v == code(g.value())
        }
    }
}

impl LockCore {
    pub fn locked(&self) -> (r: (bool, Tracked<Option<Gate::open>>))
        requires self.wf(),
        ensures !r.0 ==> is_open(r.1@, self.inst@.id()),
    {
        let (n, open) = self.lock.available_permits();
        (n == 0, open)
    }

    pub fn unlock(&self, reason: LockStatus, Tracked(w): Tracked<&mut Gate::writer>) -> (r: Tracked<Added>)
        requires
            self.wf(),
            old(w).instance_id() == self.inst@.id(),
            old(w).value() is Fetching,
            !(reason is Waiting),
            // VERUS: the original asserts this
            !(reason is WaitTimeout),
        ensures
            final(w).instance_id() == self.inst@.id(),
            opened(r@, self.inst@.id()),
    {
        let v = reason.into();
        atomic_with_ghost!(&self.lock_status => store(v); ghost g => {
            self.inst.borrow().store_status(reason, &mut g, w);
        });
        let tracked open = self.inst.borrow().add_permits(w);
        self.lock.add_permits(10, Tracked(open))
    }

    /// VERUS: `self.0.lock_status.store(LockStatus::AgeTimeout.into(), Ordering::SeqCst)`
    fn store_age_timeout(&self) -> (r: Tracked<Waited>)
        requires self.wf(),
        ensures r@.says(WaitOutcome::AgeTimeout, self.inst@.id()),
    {
        let v = LockStatus::AgeTimeout.into();
        let tracked told;
        atomic_with_ghost!(&self.lock_status => store(v); ghost g => {
            told = self.inst.borrow().store_age_timeout(&mut g);
        });
        Tracked(Waited { told, open: None })
    }

    pub fn lock_status(&self, Tracked(told): Tracked<Option<&Gate::told>>) -> (r: LockStatus)
        requires
            self.wf(),
            told matches Some(t) ==> t.instance_id() == self.inst@.id(),
        ensures told is Some ==> !(r is Waiting),
    {
        LockStatus::from(atomic_with_ghost!(&self.lock_status => load(); ghost g => {
            if let Some(t) = told {
                self.inst.borrow().told_is_told(&g, t);
            }
        }))
    }
}

/// The writer has added 10 permits to the semaphore of this gate.
pub open spec fn opened(r: Added, gate: InstanceId) -> bool {
    r.gate() == gate && r.n() == 10
}

pub open spec fn is_open(o: Option<Gate::open>, gate: InstanceId) -> bool {
    o matches Some(t) && t.instance_id() == gate
}

/// What a reader knows after its wait: the status is not `Waiting`, and maybe that the gate is open.
pub tracked struct Waited {
    pub told: Gate::told,
    pub open: Option<Gate::open>,
}

impl Waited {
    pub open spec fn says(&self, r: WaitOutcome, gate: InstanceId) -> bool {
        &&& self.told.instance_id() == gate
        &&& r is Released ==> is_open(self.open, gate)
    }
}

// ---- the writer ----

pub struct WritePermit {
    pub lock: Arc<LockCore>,
    pub finished: bool,
    // VERUS: what the writer has done, and the proof that it added the permits
    pub w: Tracked<Gate::writer>,
    pub added: Tracked<Option<Added>>,
}

impl WritePermit {
    pub open spec fn gate(&self) -> InstanceId { self.lock.inst@.id() }

    pub open spec fn wf(&self) -> bool {
        &&& self.lock.wf()
        &&& self.w@.instance_id() == self.gate()
        &&& if self.finished { self.added@ matches Some(r) && opened(r, self.gate()) } else { self.w@.value() is Fetching }
    }

    /// VERUS: without the `LockStub`, which is another `Arc` of the same `LockCore`
    pub fn new(timeout: Duration) -> (r: WritePermit)
        ensures r.wf(), !r.finished,
    {
        let tracked (Tracked(inst), Tracked(status), Tracked(w), _, _) = Gate::Instance::initialize();
        let ghost gate = inst.id();
        let inst = Tracked(inst);
        let v = LockStatus::Waiting.into();
        let lock = Arc::new(LockCore {
            lock: Semaphore::new(0, Ghost(gate)),
            age: Age::new(timeout),
            lock_status: AtomicU8::new(Ghost(inst), v, Tracked(status)),
            inst,
        });
        WritePermit { lock, finished: false, w: Tracked(w), added: Tracked(None) }
    }

    pub fn unlock(&mut self, reason: LockStatus)
        requires old(self).wf(), !old(self).finished, !(reason is Waiting), !(reason is WaitTimeout),
        ensures final(self).wf(), final(self).finished, final(self).gate() == old(self).gate(),
    {
        self.finished = true;
        let Tracked(added) = self.lock.unlock(reason, Tracked(self.w.borrow_mut()));
        proof { *self.added.borrow_mut() = Some(added); }
    }

    /// VERUS: `Drop::drop`, which Rust runs by itself. Whatever happened before, the gate is open after it.
    pub fn drop(mut self) -> (r: Tracked<Added>)
        requires self.wf(),
        ensures opened(r@, self.gate()),
    {
        if !self.finished {
            // VERUS: `debug_assert!(false, ..)`, which release builds leave out
            self.unlock(LockStatus::Dangling);
        }
        Tracked(self.added.get().tracked_unwrap())
    }
}

impl CacheLock {
    /// However `release` goes, the gate is open after it, whatever others did to the table.
    pub fn release(&self, key: &CacheKey, mut permit: WritePermit, reason: LockStatus) -> (r: Tracked<Added>)
        requires permit.wf(), !permit.finished, !(reason is Waiting), !(reason is WaitTimeout),
        ensures opened(r@, permit.gate()),
    {
        let key = key.combined();
        if let LockStatus::AgeTimeout = permit.lock.lock_status(Tracked(None)) {
            permit.unlock(LockStatus::AgeTimeout);
        } else if let Some(_lock) = self.lock_table.remove(&key) {
            permit.unlock(reason);
        }
        // VERUS: Rust drops the permit here by itself
        permit.drop()
    }
}

// ---- a reader ----

pub enum WaitOutcome { Released, AgeTimeout }

pub struct ReadLock(pub Arc<LockCore>);

impl ReadLock {
    pub open spec fn gate(&self) -> InstanceId { self.0.inst@.id() }

    /// VERUS: `wait_inner(None)`, for a request that names no fills. Each `.await` is a plain call.
    pub fn wait_inner(&self) -> (r: (WaitOutcome, Tracked<Waited>))
        requires self.0.wf(),
        ensures r.1@.says(r.0, self.gate()),
    {
        let (locked, Tracked(open)) = self.0.locked();
        if !locked {
            let tracked o = open.tracked_unwrap();
            let tracked told = self.0.inst.borrow().open_means_told(&o);
            return (WaitOutcome::Released, Tracked(Waited { told, open: Some(o) }));
        }

        let Some(duration) = self.0.age.left() else {
            return (WaitOutcome::AgeTimeout, self.0.store_age_timeout());
        };
        Self::writer_done(&self.0, duration)
    }

    fn writer_done(core: &LockCore, duration: Duration) -> (r: (WaitOutcome, Tracked<Waited>))
        requires core.wf(),
        ensures r.1@.says(r.0, core.inst@.id()),
    {
        // VERUS: `timeout(duration, core.lock.acquire()).await`; `Ok(Err(_))` means a closed semaphore,
        // and nobody closes this one
        match timeout_acquire(duration, &core.lock) {
            Ok(permit) => {
                let Tracked(o) = permit.give_back();
                let tracked told = core.inst.borrow().open_means_told(&o);
                (WaitOutcome::Released, Tracked(Waited { told, open: Some(o) }))
            }
            Err(_) => (WaitOutcome::AgeTimeout, core.store_age_timeout()),
        }
    }

    pub fn lock_status(&self, Tracked(told): Tracked<Option<&Gate::told>>) -> (r: LockStatus)
        requires self.0.wf(), told matches Some(t) ==> t.instance_id() == self.gate(),
        ensures told is Some ==> !(r is Waiting),
    {
        let status = self.0.lock_status(Tracked(told));
        if let LockStatus::Waiting = status {
            if self.0.age.expired() { LockStatus::AgeTimeout } else { status }
        } else {
            status
        }
    }

    /// The part of `HttpCache::cache_lock_wait` after the wait. The original says of the status
    /// "a released lock cannot still be Waiting"; here it is proven.
    pub fn wait_result(&self) -> (r: LockStatus)
        requires self.0.wf(),
        ensures !(r is Waiting),
    {
        let (_, Tracked(waited)) = self.wait_inner();
        self.lock_status(Tracked(Some(&waited.told)))
    }
}

} // verus!
