//! Trusted: what we believe about `core::task::Waker`.
use core::task::{Context, Waker};
use vstd::prelude::*;

verus! {

#[verifier::external_type_specification]
#[verifier::external_body]
pub struct ExWaker(Waker);

/// The task that a waker wakes.
pub uninterp spec fn task(w: Waker) -> int;

/// The task that is being polled.
pub uninterp spec fn current(cx: Context<'_>) -> int;

/// Each right and each permission below has such a field. It is not `Copy`, and private to this file, so nobody else can declare any of them to be `Copy`.
#[verifier::external_body]
struct Once;

/// Proof that `wake` was called on a waker of `task()`.
#[verifier::external_body]
pub tracked struct Woken { once: Once }

impl Woken {
    pub uninterp spec fn task(&self) -> int;
}

/// Every task can be woken. Only says that such a proof is conceivable; it gives nobody one.
pub axiom fn waking_is_possible(t: int)
    ensures
        exists|w: Woken| w.task() == t,
;

/// `cx.waker().clone()`
#[inline(always)]
#[verifier::external_body]
pub fn clone_waker(cx: &Context<'_>) -> (r: Waker)
    ensures
        task(r) == current(*cx),
{
    cx.waker().clone()
}

#[inline(always)]
#[verifier::external_body]
pub fn wake(w: Waker) -> (r: Tracked<Woken>)
    ensures
        r@.task() == task(w),
{
    w.wake();
    Tracked::assume_new()
}

/// `drop(w)`
#[inline(always)]
#[verifier::external_body]
pub fn drop_waker(w: Option<Waker>) {
    drop(w)
}

} // verus!
