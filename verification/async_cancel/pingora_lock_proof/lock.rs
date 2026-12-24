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

    pub fn unlock(&self, reason: LockStatus, Tracked(w): Tracked<&mut Gate::writer>)
        -> (r: (Tracked<Added>, Tracked<Gate::said>))
        requires
            self.wf(),
            old(w).instance_id() == self.inst@.id(),
            old(w).value() is Fetching,
            !(reason is Waiting),
            // VERUS: the original asserts this
            !(reason is WaitTimeout),
        ensures
            final(w).instance_id() == self.inst@.id(),
            opened(r.0@, self.inst@.id()),
            said(r.1@, reason, self.inst@.id()),
    {
        let v = reason.into();
        let tracked s;
        atomic_with_ghost!(&self.lock_status => store(v); ghost g => {
            let tracked (_, Tracked(stored), _) = self.inst.borrow().store_status(reason, &mut g, w);
            s = stored;
        });
        let tracked open = self.inst.borrow().add_permits(w);
        (self.lock.add_permits(10, Tracked(open)), Tracked(s))
    }

    /// VERUS: `self.0.lock_status.store(LockStatus::AgeTimeout.into(), Ordering::SeqCst)`
    fn store_age_timeout(&self) -> (r: Tracked<Waited>)
        // VERUS: only a reader that has seen the time run out calls it
        requires self.wf(), self.age.over() || self.lock.timed_out(),
        ensures r@.says(WaitOutcome::AgeTimeout, *self),
    {
        let v = LockStatus::AgeTimeout.into();
        let tracked told;
        atomic_with_ghost!(&self.lock_status => store(v); ghost g => {
            let tracked (Tracked(t), _) = self.inst.borrow().store_age_timeout(&mut g);
            told = t;
        });
        Tracked(Waited { told, open: None })
    }

    // VERUS: also returns, as proof only, where the status came from
    pub fn lock_status(&self, Tracked(told): Tracked<Option<&Gate::told>>) -> (r: (LockStatus, Tracked<Heard>))
        requires
            self.wf(),
            told matches Some(t) ==> t.instance_id() == self.inst@.id(),
        ensures
            told is Some ==> !(r.0 is Waiting),
            !(r.0 is Waiting) ==> r.1@.says(r.0, self.inst@.id()),
    {
        let tracked mut heard = Heard { said: None, late: None };
        let ghost mut seen = LockStatus::Waiting;
        let v = atomic_with_ghost!(&self.lock_status => load(); ghost g => {
            seen = g.value();
            if let Some(t) = told {
                self.inst.borrow().told_is_told(&g, t);
            }
            if seen is AgeTimeout {
                heard.late = Some(self.inst.borrow().read_late(&g));
            } else if !(seen is Waiting) {
                heard.said = Some(self.inst.borrow().read_said(seen, &g));
            }
        });
        let r = LockStatus::from(v);
        assert(r == seen);
        (r, Tracked(heard))
    }
}

/// The writer has added 10 permits to the semaphore of this gate.
pub open spec fn opened(r: Added, gate: InstanceId) -> bool {
    r.gate() == gate && r.n() == 10
}

/// Why a reader reads this status: the writer stored it, or somebody stored `AgeTimeout`.
pub tracked struct Heard {
    pub said: Option<Gate::said>,
    pub late: Option<Gate::late>,
}

impl Heard {
    pub open spec fn says(&self, r: LockStatus, gate: InstanceId) -> bool {
        if r is AgeTimeout {
            self.late matches Some(t) && t.instance_id() == gate
        } else {
            self.said matches Some(s) && said(s, r, gate)
        }
    }
}

/// The writer of this gate stored `reason`.
pub open spec fn said(s: Gate::said, reason: LockStatus, gate: InstanceId) -> bool {
    s.instance_id() == gate && s.value() == reason
}

pub open spec fn is_open(o: Option<Gate::open>, gate: InstanceId) -> bool {
    o matches Some(t) && t.instance_id() == gate
}

/// What a reader knows after its wait: the status is not `Waiting`, and either the gate is open or the
/// time ran out.
pub tracked struct Waited {
    pub told: Gate::told,
    pub open: Option<Gate::open>,
}

impl Waited {
    pub open spec fn says(&self, r: WaitOutcome, core: LockCore) -> bool {
        &&& self.told.instance_id() == core.inst@.id()
        &&& r is Released ==> is_open(self.open, core.inst@.id())
        &&& r is AgeTimeout ==> core.age.over() || core.lock.timed_out()
    }
}

// ---- the writer ----

pub struct WritePermit {
    pub lock: Arc<LockCore>,
    pub finished: bool,
    // VERUS: what the writer has done, and the proof that it added the permits
    pub w: Tracked<Gate::writer>,
    pub added: Tracked<Option<Added>>,
    pub stored: Tracked<Option<Gate::said>>,
}

impl WritePermit {
    pub open spec fn gate(&self) -> InstanceId { self.lock.inst@.id() }

    pub open spec fn wf(&self) -> bool {
        &&& self.lock.wf()
        &&& self.w@.instance_id() == self.gate()
        &&& if self.finished {
            &&& self.added@ matches Some(r) && opened(r, self.gate())
            &&& self.stored@ matches Some(s) && s.instance_id() == self.gate()
        } else {
            self.w@.value() is Fetching
        }
    }

    /// VERUS: without the `LockStub`, which is another `Arc` of the same `LockCore`
    pub fn new(timeout: Duration) -> (r: WritePermit)
        ensures r.wf(), !r.finished,
    {
        let tracked (Tracked(inst), Tracked(status), Tracked(w), _, _, _, _, Tracked(unmade)) = Gate::Instance::initialize();
        let tracked ticket = unmade.tracked_unwrap();
        let inst = Tracked(inst);
        let v = LockStatus::Waiting.into();
        let lock = Arc::new(LockCore {
            lock: Semaphore::new(0, Tracked(ticket)),
            age: Age::new(timeout),
            lock_status: AtomicU8::new(Ghost(inst), v, Tracked(status)),
            inst,
        });
        WritePermit { lock, finished: false, w: Tracked(w), added: Tracked(None), stored: Tracked(None) }
    }

    pub fn unlock(&mut self, reason: LockStatus)
        requires old(self).wf(), !old(self).finished, !(reason is Waiting), !(reason is WaitTimeout),
        ensures
            final(self).wf(), final(self).finished, final(self).gate() == old(self).gate(),
            said(final(self).stored@->0, reason, old(self).gate()),
    {
        self.finished = true;
        let (Tracked(added), Tracked(stored)) = self.lock.unlock(reason, Tracked(self.w.borrow_mut()));
        proof {
            *self.added.borrow_mut() = Some(added);
            *self.stored.borrow_mut() = Some(stored);
        }
    }

    /// VERUS: `Drop::drop`, which Rust runs by itself. Whatever happened before, the gate is open after it.
    pub fn drop(mut self) -> (r: (Tracked<Added>, Tracked<Gate::said>))
        requires self.wf(),
        ensures
            opened(r.0@, self.gate()),
            r.1@.instance_id() == self.gate(),
            r.1@.value() == if self.finished { self.stored@->0.value() } else { LockStatus::Dangling },
    {
        if !self.finished {
            // VERUS: an assertion that always fails, which release builds leave out
            self.unlock(LockStatus::Dangling);
        }
        (Tracked(self.added.get().tracked_unwrap()), Tracked(self.stored.get().tracked_unwrap()))
    }
}

impl CacheLock {
    /// However `release` goes, the gate is open after it, whatever others did to the table. The writer
    /// stored `reason`, unless the lock was too old or the entry was gone.
    pub fn release(&self, key: &CacheKey, mut permit: WritePermit, reason: LockStatus)
        -> (r: (Tracked<Added>, Tracked<Gate::said>))
        requires permit.wf(), !permit.finished, !(reason is Waiting), !(reason is WaitTimeout),
        ensures
            opened(r.0@, permit.gate()),
            r.1@.instance_id() == permit.gate(),
            r.1@.value() == reason || r.1@.value() is AgeTimeout || r.1@.value() is Dangling,
    {
        let key = key.combined();
        if let LockStatus::AgeTimeout = permit.lock.lock_status(Tracked(None)).0 {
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
    pub fn wait_inner(&self, Tracked(h): Tracked<&mut Holding>) -> (r: (WaitOutcome, Tracked<Waited>))
        requires self.0.wf(),
        ensures r.1@.says(r.0, *self.0), final(h).permits() == old(h).permits(),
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
        Self::writer_done(&self.0, duration, Tracked(h))
    }

    fn writer_done(core: &LockCore, duration: Duration, Tracked(h): Tracked<&mut Holding>)
        -> (r: (WaitOutcome, Tracked<Waited>))
        requires core.wf(),
        ensures r.1@.says(r.0, *core), final(h).permits() == old(h).permits(),
    {
        // VERUS: `timeout(duration, core.lock.acquire()).await`; `Ok(Err(_))` means a closed semaphore,
        // and nobody closes this one
        match timeout_acquire(duration, &core.lock, Tracked(h)) {
            Ok(permit) => {
                let Tracked(o) = permit.give_back(Tracked(h));
                let tracked told = core.inst.borrow().open_means_told(&o);
                (WaitOutcome::Released, Tracked(Waited { told, open: Some(o) }))
            }
            Err(_) => (WaitOutcome::AgeTimeout, core.store_age_timeout()),
        }
    }

    pub fn lock_status(&self, Tracked(told): Tracked<Option<&Gate::told>>) -> (r: (LockStatus, Tracked<Heard>))
        requires self.0.wf(), told matches Some(t) ==> t.instance_id() == self.gate(),
        ensures told is Some ==> !(r.0 is Waiting) && r.1@.says(r.0, self.gate()),
    {
        let (status, heard) = self.0.lock_status(Tracked(told));
        if let LockStatus::Waiting = status {
            if self.0.age.expired() { (LockStatus::AgeTimeout, heard) } else { (status, heard) }
        } else {
            (status, heard)
        }
    }

    /// The part of `HttpCache::cache_lock_wait` after the wait. The original says of the status
    /// "a released lock cannot still be Waiting"; here it is proven.
    // VERUS: also returns, as proof only, how the wait ended and where the status came from
    pub fn wait_result(&self, Tracked(h): Tracked<&mut Holding>)
        -> (r: (LockStatus, Ghost<WaitOutcome>, Tracked<Waited>, Tracked<Heard>))
        requires self.0.wf(),
        ensures
            !(r.0 is Waiting),
            r.2@.says(r.1@, *self.0),
            // what the writer stored, or `AgeTimeout` if somebody stored that
            r.3@.says(r.0, self.gate()),
            final(h).permits() == old(h).permits(),
    {
        let (outcome, Tracked(waited)) = self.wait_inner(Tracked(h));
        let (status, heard) = self.lock_status(Tracked(Some(&waited.told)));
        (status, Ghost(outcome), Tracked(waited), heard)
    }
}

} // verus!
