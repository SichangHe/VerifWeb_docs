//! Every std behaviour assumed beyond vstd. `tests/assumptions.rs` runs them.
use vstd::prelude::*;

verus! {

pub assume_specification<T, A: core::alloc::Allocator>[ Vec::<T, A>::shrink_to_fit ](v: &mut Vec<T, A>)
    ensures
        final(v)@ == old(v)@,
;

pub assume_specification[ String::shrink_to_fit ](s: &mut String)
    ensures
        final(s)@ == old(s)@,
;

pub assume_specification[ String::with_capacity ](capacity: usize) -> (s: String)
    ensures
        s@ == Seq::<char>::empty(),
;

} // verus!
