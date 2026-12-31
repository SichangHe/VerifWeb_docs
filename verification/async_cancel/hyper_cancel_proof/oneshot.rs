//! `futures-channel` 0.3.31, `oneshot`: the functions that Hyper's cancellation uses.
//! Lines marked `VERUS:` differ from the original; `README.md` lists the kinds of change.
use crate::chan::*;
use crate::waker::*;
use std::sync::Arc;
use std::task::{Context, Poll, Waker};
use verus_state_machines_macros::*;
use vstd::atomic_ghost::*;
use vstd::cell::pcell::{PCell, PointsTo};
use vstd::cell::CellId;
use vstd::modes::tracked_swap;
use vstd::prelude::*;

verus! {

pub open spec fn task_of(w: Option<Waker>) -> Option<int> {
    match w { Some(w) => Some(task(w)), None => None }
}

/// What the lock of the note keeps while nobody holds it: the right to touch the cell.
pub tracked struct DataG<T> {
    pub lk: Chan::data_lk<T>,
    pub free: Option<(PointsTo<Option<T>>, Chan::data<T>)>,
}

pub tracked struct WakerG<T> {
    pub lk: Chan::waker_lk<T>,
    pub free: Option<(PointsTo<Option<Waker>>, Chan::waker<T>)>,
}

struct_with_invariants!{
    // VERUS: each `Lock<X>` is written as its 2 fields, `locked` and `data`
    pub struct Inner<T> {
        pub complete: AtomicBool<_, Chan::complete<T>, _>,
        pub data_locked: AtomicBool<_, DataG<T>, _>,
        pub data: PCell<Option<T>>,
        pub rx_task_locked: AtomicBool<_, WakerG<T>, _>,
        pub rx_task: PCell<Option<Waker>>,
        pub tx_task_locked: AtomicBool<_, Option<PointsTo<Option<Waker>>>, _>,
        pub tx_task: PCell<Option<Waker>>,
        pub inst: Tracked<Chan::Instance<T>>,
    }

    pub open spec fn wf(&self) -> bool {
        invariant on complete with (inst) is (v: bool, g: Chan::complete<T>) {
            &&& g.instance_id() == inst@.id()
            &&& g.value() == v
        }
        invariant on data_locked with (inst, data) is (v: bool, g: DataG<T>) {
            &&& g.lk.instance_id() == inst@.id()
            &&& g.lk.value() == v
            &&& !v ==> g.free is Some && data_free(inst@.id(), data.id(), g.free->0)
        }
        invariant on rx_task_locked with (inst, rx_task) is (v: bool, g: WakerG<T>) {
            &&& g.lk.instance_id() == inst@.id()
            &&& g.lk.value() == v
            &&& !v ==> g.free is Some && waker_free(inst@.id(), rx_task.id(), g.free->0)
        }
        invariant on tx_task_locked with (tx_task) is (v: bool, g: Option<PointsTo<Option<Waker>>>) {
            !v ==> g is Some && g->0.id() == tx_task.id()
        }
    }
}

pub open spec fn data_free<T>(i: InstanceId, c: CellId, f: (PointsTo<Option<T>>, Chan::data<T>)) -> bool {
    &&& f.0.id() == c
    &&& f.1.instance_id() == i
    &&& *f.0.value() == f.1.value()
}

pub open spec fn waker_free<T>(i: InstanceId, c: CellId, f: (PointsTo<Option<Waker>>, Chan::waker<T>)) -> bool {
    &&& f.0.id() == c
    &&& f.1.instance_id() == i
    &&& task_of(*f.0.value()) == f.1.value()
}

pub struct Receiver<T> {
    pub inner: Arc<Inner<T>>,
    pub rx: Tracked<Chan::rx<T>>,
}

pub struct Sender<T> {
    pub inner: Arc<Inner<T>>,
    pub tx: Tracked<Chan::tx<T>>,
}

#[derive(Clone, Copy)]
pub struct Canceled;

impl<T> Receiver<T> {
    pub open spec fn chan(&self) -> InstanceId { self.inner.inst@.id() }

    /// How the last `poll` ended.
    pub open spec fn last(&self) -> Last<T> { self.rx@.value()->Idle_0 }

    pub open spec fn wf(&self) -> bool {
        &&& self.inner.wf()
        &&& self.rx@.instance_id() == self.chan()
        &&& self.rx@.value() is Idle
    }
}

impl<T> Sender<T> {
    pub open spec fn chan(&self) -> InstanceId { self.inner.inst@.id() }

    pub open spec fn wf(&self) -> bool {
        &&& self.inner.wf()
        &&& self.tx@.instance_id() == self.chan()
        &&& self.tx@.value() is Idle
    }
}

pub fn channel<T>() -> (r: (Sender<T>, Receiver<T>))
    ensures
        r.0.wf(),
        r.1.wf(),
        r.0.chan() == r.1.chan(),
        r.1.last() is Fresh,
{
    // VERUS: `Inner::new()` is inlined, to hand out the 2 ghost tokens
    let tracked (
        Tracked(inst), Tracked(complete), Tracked(waker_lk), Tracked(waker),
        Tracked(data_lk), Tracked(data), Tracked(tx), Tracked(rx),
    ) = Chan::Instance::<T>::initialize(None);
    let tracked i2 = inst.clone();
    let (d, Tracked(dp)) = PCell::new(None);
    let (r, Tracked(rp)) = PCell::new(None);
    let (t, Tracked(tp)) = PCell::new(None);
    let inst = Tracked(i2);
    let inner = Arc::new(Inner {
        complete: AtomicBool::new(Ghost(inst), false, Tracked(complete)),
        data_locked: AtomicBool::new(Ghost((inst, d)), false, Tracked(DataG { lk: data_lk, free: Some((dp, data)) })),
        data: d,
        rx_task_locked: AtomicBool::new(Ghost((inst, r)), false, Tracked(WakerG { lk: waker_lk, free: Some((rp, waker)) })),
        rx_task: r,
        tx_task_locked: AtomicBool::new(Ghost(t), false, Tracked(Some(tp))),
        tx_task: t,
        inst,
    });
    let receiver = Receiver { inner: inner.clone(), rx: Tracked(rx) };
    let sender = Sender { inner, tx: Tracked(tx) };
    (sender, receiver)
}

impl<T> Inner<T> {
    // ---- VERUS: `Lock::try_lock` and `TryLock::drop`, once for each lock and side ----

    #[inline(always)]
    fn unlock_tx_task(&self, Tracked(p): Tracked<PointsTo<Option<Waker>>>)
        requires self.wf(), p.id() == self.tx_task.id(),
    {
        atomic_with_ghost!(&self.tx_task_locked => store(false); ghost g => { g = Some(p); });
    }

    #[inline(always)]
    fn try_lock_tx_task(&self) -> (r: (bool, Tracked<Option<PointsTo<Option<Waker>>>>))
        requires self.wf(),
        ensures r.0 ==> r.1@ is Some && r.1@->0.id() == self.tx_task.id(),
    {
        let tracked mut p = None;
        let was = atomic_with_ghost!(&self.tx_task_locked => swap(true); update prev -> next; ghost g => {
            if !prev { p = g; g = None; }
        });
        (!was, Tracked(p))
    }

    // ---- the original functions ----

    fn send(&self, t: T, Tracked(tx): Tracked<&mut Chan::tx<T>>) -> (r: Result<(), T>)
        requires
            self.wf(),
            old(tx).instance_id() == self.inst@.id(),
            old(tx).value() is Idle,
        ensures
            final(tx).instance_id() == self.inst@.id(),
            final(tx).value() == Tx::Leaving(match r { Ok(_) => Note::Sent(t), Err(_) => Note::Refused(t) }),
            r matches Err(b) ==> b == t,
    {
        if atomic_with_ghost!(&self.complete => load(); returning v; ghost g => {
            if v { self.inst.borrow().tx_refuse(t, &g, tx); }
        }) {
            return Err(t);
        }

        // VERUS: `if let Some(mut slot) = self.data.try_lock()`
        let tracked mut free = None;
        if !atomic_with_ghost!(&self.data_locked => swap(true); update prev -> next; ghost g => {
            if prev {
                self.inst.borrow().tx_lock_data_fails(t, &g.lk, tx);
            } else {
                self.inst.borrow().tx_lock_data(t, &mut g.lk, tx);
                tracked_swap(&mut g.free, &mut free);
            }
        }) {
            let tracked (mut p, mut d) = free.tracked_unwrap();
            proof { self.inst.borrow().box_is_empty(&d, tx); }
            // VERUS: `assert!(slot.is_none())`, now proven
            assert(p.value() is None);
            self.data.replace(Tracked(&mut p), Some(t));
            atomic_with_ghost!(&self.data_locked => store(false); ghost g => {
                self.inst.borrow().tx_put(&mut g.lk, &mut d, tx);
                g.free = Some((p, d));
            });

            if atomic_with_ghost!(&self.complete => load(); returning v; ghost g => {
                if v { self.inst.borrow().tx_put_closed(&g, tx); } else { self.inst.borrow().tx_put_ok(&g, tx); }
            }) {
                // VERUS: `if let Some(mut slot) = self.data.try_lock()`
                let tracked mut free = None;
                if !atomic_with_ghost!(&self.data_locked => swap(true); update prev -> next; ghost g => {
                    if prev {
                        self.inst.borrow().tx_relock_data_fails(&g.lk, tx);
                    } else {
                        self.inst.borrow().tx_relock_data(&mut g.lk, tx);
                        tracked_swap(&mut g.free, &mut free);
                    }
                }) {
                    let tracked (mut p, mut d) = free.tracked_unwrap();
                    let back = self.data.replace(Tracked(&mut p), None);
                    proof { self.inst.borrow().sent_is_stored(&d, tx); }
                    atomic_with_ghost!(&self.data_locked => store(false); ghost g => {
                        self.inst.borrow().tx_retract(&mut g.lk, &mut d, tx);
                        g.free = Some((p, d));
                    });
                    if let Some(t) = back {
                        return Err(t);
                    }
                }
            }
            Ok(())
        } else {
            Err(t)
        }
    }

    fn drop_tx(&self, Tracked(tx): Tracked<&mut Chan::tx<T>>)
        requires
            self.wf(),
            old(tx).instance_id() == self.inst@.id(),
            old(tx).value() is Leaving,
        ensures
            final(tx).instance_id() == self.inst@.id(),
            final(tx).value() == Tx::Done(old(tx).value()->Leaving_0),
    {
        atomic_with_ghost!(&self.complete => store(true); ghost g => {
            self.inst.borrow().tx_complete(&mut g, tx);
        });

        // VERUS: `if let Some(mut slot) = self.rx_task.try_lock()`
        let tracked mut free = None;
        if !atomic_with_ghost!(&self.rx_task_locked => swap(true); update prev -> next; ghost g => {
            if prev {
                self.inst.borrow().tx_lock_waker_fails(&g.lk, tx);
            } else {
                self.inst.borrow().tx_lock_waker(&mut g.lk, tx);
                tracked_swap(&mut g.free, &mut free);
            }
        }) {
            let tracked (mut p, mut w) = free.tracked_unwrap();
            let task = self.rx_task.replace(Tracked(&mut p), None);
            // VERUS: `drop(slot)`, moved in front of `if let Some(task)`
            atomic_with_ghost!(&self.rx_task_locked => store(false); ghost g => {
                self.inst.borrow().tx_take_waker(&mut g.lk, &mut w, tx);
                g.free = Some((p, w));
            });
            if let Some(task) = task {
                let Tracked(woken) = wake(task);
                proof { self.inst.borrow().tx_wake(woken, tx, woken); }
            }
        }

        let (locked, Tracked(p)) = self.try_lock_tx_task();
        if locked {
            let tracked mut p = p.tracked_unwrap();
            let task = self.tx_task.replace(Tracked(&mut p), None);
            drop_waker(task);
            self.unlock_tx_task(Tracked(p));
        }
    }

    fn recv(&self, cx: &mut Context<'_>, Tracked(rx): Tracked<&mut Chan::rx<T>>) -> (r: Poll<Result<T, Canceled>>)
        requires
            self.wf(),
            old(rx).instance_id() == self.inst@.id(),
            old(rx).value() is Idle,
        ensures
            final(rx).instance_id() == self.inst@.id(),
            final(rx).value() == Rx::Idle(outcome(r, current(*old(cx)))),
            *final(cx) == *old(cx),
    {
        proof { self.inst.borrow().rx_poll(rx); }
        let done = if atomic_with_ghost!(&self.complete => load(); returning v; ghost g => {
            if v { self.inst.borrow().rx_sees_complete(&g, rx); }
        }) {
            true
        } else {
            let task = clone_waker(cx);
            // VERUS: `match self.rx_task.try_lock()`
            let tracked mut free = None;
            if !atomic_with_ghost!(&self.rx_task_locked => swap(true); update prev -> next; ghost g => {
                if prev {
                    self.inst.borrow().rx_lock_waker_fails(&g.lk, rx);
                } else {
                    self.inst.borrow().rx_lock_waker(crate::waker::task(task), &mut g.lk, rx);
                    tracked_swap(&mut g.free, &mut free);
                }
            }) {
                let tracked (mut p, mut w) = free.tracked_unwrap();
                let old_task = self.rx_task.replace(Tracked(&mut p), Some(task));
                drop_waker(old_task);
                atomic_with_ghost!(&self.rx_task_locked => store(false); ghost g => {
                    self.inst.borrow().rx_store_waker(&mut g.lk, &mut w, rx);
                    g.free = Some((p, w));
                });
                false
            } else {
                true
            }
        };

        if done || atomic_with_ghost!(&self.complete => load(); returning v; ghost g => {
            if v { self.inst.borrow().rx_sees_complete(&g, rx); } else { self.inst.borrow().rx_sleep(&g, rx); }
        }) {
            // VERUS: `if let Some(mut slot) = self.data.try_lock()`
            let tracked mut free = None;
            if !atomic_with_ghost!(&self.data_locked => swap(true); update prev -> next; ghost g => {
                if prev {
                    self.inst.borrow().rx_lock_data_fails(&g.lk, rx);
                } else {
                    self.inst.borrow().rx_lock_data(&mut g.lk, rx);
                    tracked_swap(&mut g.free, &mut free);
                }
            }) {
                let tracked (mut p, mut d) = free.tracked_unwrap();
                let data = self.data.replace(Tracked(&mut p), None);
                atomic_with_ghost!(&self.data_locked => store(false); ghost g => {
                    self.inst.borrow().rx_take_data(&mut g.lk, &mut d, rx);
                    g.free = Some((p, d));
                });
                if let Some(data) = data {
                    return Poll::Ready(Ok(data));
                }
            }
            Poll::Ready(Err(Canceled))
        } else {
            Poll::Pending
        }
    }

    fn drop_rx(&self, Tracked(rx): Tracked<&mut Chan::rx<T>>)
        requires
            self.wf(),
            old(rx).instance_id() == self.inst@.id(),
            old(rx).value() is Idle,
        ensures
            final(rx).instance_id() == self.inst@.id(),
            final(rx).value() == Rx::<T>::Gone(old(rx).value()->Idle_0),
    {
        atomic_with_ghost!(&self.complete => store(true); ghost g => {
            self.inst.borrow().rx_drop(&mut g, rx);
        });

        // VERUS: `if let Some(mut slot) = self.rx_task.try_lock()`
        let tracked mut free = None;
        if !atomic_with_ghost!(&self.rx_task_locked => swap(true); update prev -> next; ghost g => {
            if prev {
                self.inst.borrow().rx_drop_lock_fails(&g.lk, rx);
            } else {
                self.inst.borrow().rx_drop_lock(&mut g.lk, rx);
                tracked_swap(&mut g.free, &mut free);
            }
        }) {
            let tracked (mut p, mut w) = free.tracked_unwrap();
            let task = self.rx_task.replace(Tracked(&mut p), None);
            atomic_with_ghost!(&self.rx_task_locked => store(false); ghost g => {
                self.inst.borrow().rx_drop_take(&mut g.lk, &mut w, rx);
                g.free = Some((p, w));
            });
            drop_waker(task);
        }

        let (locked, Tracked(p)) = self.try_lock_tx_task();
        if locked {
            let tracked mut p = p.tracked_unwrap();
            let task = self.tx_task.replace(Tracked(&mut p), None);
            // VERUS: `drop(handle)`, moved in front of `if let Some(task)`
            self.unlock_tx_task(Tracked(p));
            if let Some(task) = task {
                let _ = wake(task);
            }
        }
    }
}

/// What a result of `poll` says, when `w` is the task that was polled.
pub open spec fn outcome<T>(r: Poll<Result<T, Canceled>>, w: int) -> Last<T> {
    match r {
        Poll::Pending => Last::Waiting(w),
        Poll::Ready(Ok(v)) => Last::Got(v),
        Poll::Ready(Err(_)) => Last::Canceled,
    }
}

impl<T> Sender<T> {
    /// VERUS: ends with `drop_tx`, which Rust runs by itself when `send` consumes the sender.
    pub fn send(self, t: T) -> (r: (Result<(), T>, Tracked<Chan::tx<T>>))
        requires self.wf(),
        ensures
            r.1@.instance_id() == self.chan(),
            r.1@.value() == Tx::Done(match r.0 { Ok(_) => Note::Sent(t), Err(_) => Note::Refused(t) }),
    {
        let Sender { inner, tx: Tracked(mut tx) } = self;
        let r = inner.send(t, Tracked(&mut tx));
        inner.drop_tx(Tracked(&mut tx));
        (r, Tracked(tx))
    }

    /// VERUS: `Drop::drop`, which Rust runs by itself when the sender goes out of scope.
    pub fn drop(self) -> (r: Tracked<Chan::tx<T>>)
        requires self.wf(),
        ensures
            r@.instance_id() == self.chan(),
            r@.value() == Tx::Done(Note::<T>::Unsent),
    {
        let Sender { inner, tx: Tracked(mut tx) } = self;
        proof { inner.inst.borrow().tx_leave(&mut tx); }
        inner.drop_tx(Tracked(&mut tx));
        Tracked(tx)
    }
}

impl<T> Receiver<T> {
    pub fn poll(&mut self, cx: &mut Context<'_>) -> (r: Poll<Result<T, Canceled>>)
        requires old(self).wf(),
        ensures
            final(self).wf(),
            final(self).chan() == old(self).chan(),
            final(self).last() == outcome(r, current(*old(cx))),
            *final(cx) == *old(cx),
    {
        self.inner.recv(cx, Tracked(self.rx.borrow_mut()))
    }

    /// VERUS: `Drop::drop`
    pub fn drop(self) -> (r: Tracked<Chan::rx<T>>)
        requires self.wf(),
        ensures
            r@.instance_id() == self.chan(),
            r@.value() == Rx::<T>::Gone(self.last()),
    {
        let Receiver { inner, rx: Tracked(mut rx) } = self;
        inner.drop_rx(Tracked(&mut rx));
        Tracked(rx)
    }
}

} // verus!
