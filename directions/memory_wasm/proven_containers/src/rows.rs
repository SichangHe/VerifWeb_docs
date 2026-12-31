//! Rows of items in one array. Replaces `Vec<Vec<T>>` that is built row by row.
use vstd::prelude::*;

verus! {

pub struct Rows<T> {
    /// All rows' items, one row after another; after the last closed row, the open one.
    items: Vec<T>,
    /// `ends[i]` is where row `i` ends; it starts where row `i - 1` ends.
    ends: Vec<u32>,
}

impl<T> View for Rows<T> {
    type V = Seq<Seq<T>>;

    /// The closed rows: what a `Vec<Vec<T>>` given the same rows would hold.
    closed spec fn view(&self) -> Seq<Seq<T>> {
        Seq::new(self.ends@.len(), |i: int| self.items@.subrange(self.start(i), self.ends@[i] as int))
    }
}

impl<T> Rows<T> {
    #[verifier::type_invariant]
    spec fn well_formed(self) -> bool {
        &&& self.items@.len() <= u32::MAX
        &&& forall|i: int| 0 <= i < self.ends@.len() ==> (#[trigger] self.ends@[i]) <= self.items@.len()
        &&& forall|i: int, j: int| 0 <= i <= j < self.ends@.len() ==> #[trigger] self.ends@[i] <= #[trigger] self.ends@[j]
    }

    closed spec fn start(self, i: int) -> int {
        if i == 0 { 0 } else { self.ends@[i - 1] as int }
    }

    /// Items pushed since the last `end_row`: the row being built.
    pub closed spec fn open_row(self) -> Seq<T> {
        self.items@.subrange(self.start(self.ends@.len() as int), self.items@.len() as int)
    }

    /// Items held, in closed rows and the open one.
    pub closed spec fn item_count(self) -> nat {
        self.items@.len()
    }

    pub fn new() -> (rows: Self)
        ensures
            rows@ == Seq::<Seq<T>>::empty(),
            rows.open_row() == Seq::<T>::empty(),
            rows.item_count() == 0,
    {
        let rows = Rows { items: Vec::new(), ends: Vec::new() };
        assert(rows@ =~= Seq::<Seq<T>>::empty());
        assert(rows.open_row() =~= Seq::<T>::empty());
        rows
    }

    /// An empty one with room for `rows` rows of `items` items together, so
    /// that loading does not reallocate. Only a hint; panics like `Vec` if too big.
    pub fn with_capacity(rows: usize, items: usize) -> (r: Self)
        ensures
            r@ == Seq::<Seq<T>>::empty(),
            r.open_row() == Seq::<T>::empty(),
            r.item_count() == 0,
    {
        let r = Rows { items: Vec::with_capacity(items), ends: Vec::with_capacity(rows) };
        assert(r@ =~= Seq::<Seq<T>>::empty());
        assert(r.open_row() =~= Seq::<T>::empty());
        r
    }

    /// Moves the fields out, leaving no rows, so that they can change one at a
    /// time: the type invariant must hold whenever `self` can be seen.
    fn take(&mut self) -> (taken: Self)
        ensures
            taken == *old(self),
    {
        let mut taken = Rows { items: Vec::new(), ends: Vec::new() };
        core::mem::swap(self, &mut taken);
        taken
    }

    /// Adds an item to the open row. When `u32::MAX` items are held, gives it back.
    pub fn push(&mut self, item: T) -> (r: Result<(), T>)
        ensures
            r is Ok <==> old(self).item_count() < u32::MAX,
            r is Ok ==> {
                &&& final(self)@ == old(self)@
                &&& final(self).open_row() == old(self).open_row().push(item)
                &&& final(self).item_count() == old(self).item_count() + 1
            },
            r matches Err(back) ==> back == item && *final(self) == *old(self),
    {
        proof {
            use_type_invariant(&*self);
        }
        if self.items.len() >= u32::MAX as usize {
            return Err(item);
        }
        let Rows { mut items, ends } = self.take();
        items.push(item);
        *self = Rows { items, ends };
        proof {
            assert forall|i: int| 0 <= i < self.ends@.len() implies #[trigger] self@[i] == old(self)@[i] by {
                assert(self@[i] =~= old(self)@[i]);
            }
            assert(self@ =~= old(self)@);
            let n = self.ends@.len() as int;
            if n > 0 {
                assert(self.ends@[n - 1] <= old(self).items@.len());
            }
            assert(self.open_row() =~= old(self).open_row().push(item));
        }
        Ok(())
    }

    /// Closes the open row (which may be empty).
    pub fn end_row(&mut self)
        ensures
            final(self)@ == old(self)@.push(old(self).open_row()),
            final(self).open_row() == Seq::<T>::empty(),
            final(self).item_count() == old(self).item_count(),
    {
        proof {
            use_type_invariant(&*self);
        }
        let Rows { items, mut ends } = self.take();
        let end = items.len() as u32;
        ends.push(end);
        *self = Rows { items, ends };
        proof {
            let n = old(self).ends@.len() as int;
            assert forall|i: int| 0 <= i < n implies #[trigger] self@[i] == old(self)@[i] by {
                assert(self@[i] =~= old(self)@[i]);
            }
            assert(self@[n] =~= old(self).open_row());
            assert(self@ =~= old(self)@.push(old(self).open_row()));
            assert(self.open_row() =~= Seq::<T>::empty());
        }
    }

    /// Moves all of `row` to the open row and closes it, leaving `row` empty
    /// (its capacity stays, so it can be filled again). `false` when that would
    /// pass `u32::MAX` items; then nothing changes.
    pub fn push_row(&mut self, row: &mut Vec<T>) -> (ok: bool)
        ensures
            ok <==> old(self).item_count() + old(row)@.len() <= u32::MAX,
            ok ==> {
                &&& final(self)@ == old(self)@.push(old(self).open_row() + old(row)@)
                &&& final(self).open_row() == Seq::<T>::empty()
                &&& final(self).item_count() == old(self).item_count() + old(row)@.len()
                &&& final(row)@ == Seq::<T>::empty()
            },
            !ok ==> *final(self) == *old(self) && final(row)@ == old(row)@,
    {
        proof {
            use_type_invariant(&*self);
        }
        if row.len() > u32::MAX as usize - self.items.len() {
            return false;
        }
        let Rows { mut items, ends } = self.take();
        items.append(row);
        *self = Rows { items, ends };
        proof {
            assert forall|i: int| 0 <= i < self.ends@.len() implies #[trigger] self@[i] == old(self)@[i] by {
                assert(self@[i] =~= old(self)@[i]);
            }
            assert(self@ =~= old(self)@);
            let n = self.ends@.len() as int;
            if n > 0 {
                assert(self.ends@[n - 1] <= old(self).items@.len());
            }
            assert(self.open_row() =~= old(self).open_row() + old(row)@);
        }
        self.end_row();
        true
    }

    /// Closed row `i`.
    pub fn get(&self, i: usize) -> (r: Option<&[T]>)
        ensures
            match r {
                Some(row) => i < self@.len() && row@ == self@[i as int],
                None => i >= self@.len(),
            },
    {
        proof {
            use_type_invariant(self);
        }
        if i >= self.ends.len() {
            return None;
        }
        let start: usize = if i == 0 { 0 } else { self.ends[i - 1] as usize };
        let end = self.ends[i] as usize;
        proof {
            if i > 0 {
                assert(self.ends@[i - 1] <= self.ends@[i as int]);
            }
        }
        Some(&vstd::slice::slice_subrange(self.items.as_slice(), start, end))
    }

    /// The number of closed rows.
    pub fn len(&self) -> (n: usize)
        ensures
            n == self@.len(),
    {
        self.ends.len()
    }

    pub fn is_empty(&self) -> (r: bool)
        ensures
            r == (self@.len() == 0),
    {
        self.ends.len() == 0
    }

    /// Gives back spare capacity, after loading.
    pub fn shrink_to_fit(&mut self)
        ensures
            final(self)@ == old(self)@,
            final(self).open_row() == old(self).open_row(),
            final(self).item_count() == old(self).item_count(),
    {
        proof {
            use_type_invariant(&*self);
        }
        let Rows { mut items, mut ends } = self.take();
        items.shrink_to_fit();
        ends.shrink_to_fit();
        *self = Rows { items, ends };
        proof {
            assert(self@ =~= old(self)@);
        }
    }
}

} // verus!

impl<T> Rows<T> {
    /// The closed rows in order. Not verified: it only calls `get` for `0..len()`.
    pub fn iter(&self) -> impl DoubleEndedIterator<Item = &[T]> + ExactSizeIterator + '_ {
        (0..self.len()).map(move |i| self.get(i).unwrap_or_default())
    }
}

impl<T> Default for Rows<T> {
    fn default() -> Self {
        Self::new()
    }
}

// Not verified: copying both fields, and printing what `iter` gives.
impl<T: Clone> Clone for Rows<T> {
    fn clone(&self) -> Self {
        Rows { items: self.items.clone(), ends: self.ends.clone() }
    }
}

impl<T: std::fmt::Debug> std::fmt::Debug for Rows<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_list().entries(self.iter()).finish()
    }
}
