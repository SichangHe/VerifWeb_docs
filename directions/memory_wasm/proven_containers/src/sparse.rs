//! A map from `u32` keys, built in rising key order. Replaces a map, or a
//! `Vec<Option<T>>` holding few entries.
use vstd::prelude::*;

verus! {

/// The key was not above the last one. Gives the value back; nothing changed.
#[derive(Debug, PartialEq, Eq)]
pub struct NotRising<T>(pub T);

pub struct SparseStore<T> {
    /// Strictly rising.
    keys: Vec<u32>,
    /// `values[i]` belongs to `keys[i]`.
    values: Vec<T>,
}

spec fn rising(keys: Seq<u32>) -> bool {
    forall|i: int, j: int| 0 <= i < j < keys.len() ==> #[trigger] keys[i] < #[trigger] keys[j]
}

spec fn map_of<T>(keys: Seq<u32>, values: Seq<T>) -> Map<u32, T>
    decreases keys.len(),
{
    if keys.len() == 0 {
        Map::empty()
    } else {
        map_of(keys.drop_last(), values.drop_last()).insert(keys.last(), values.last())
    }
}

proof fn lemma_map_of<T>(keys: Seq<u32>, values: Seq<T>)
    requires
        rising(keys),
        keys.len() == values.len(),
    ensures
        forall|k: u32| #[trigger] map_of(keys, values).contains_key(k) <==> keys.contains(k),
        forall|i: int| 0 <= i < keys.len() ==> map_of(keys, values)[#[trigger] keys[i]] == values[i],
    decreases keys.len(),
{
    if keys.len() > 0 {
        let k0 = keys.drop_last();
        lemma_map_of(k0, values.drop_last());
        assert forall|k: u32| #[trigger] map_of(keys, values).contains_key(k) <==> keys.contains(k) by {
            if k0.contains(k) {
                let i = choose|i: int| 0 <= i < k0.len() && k0[i] == k;
                assert(keys[i] == k);
            }
            if keys.contains(k) && k != keys.last() {
                let i = choose|i: int| 0 <= i < keys.len() && keys[i] == k;
                assert(k0[i] == k);
            }
            if k == keys.last() {
                assert(keys[keys.len() - 1] == k);
            }
        }
        assert forall|i: int| 0 <= i < keys.len() implies map_of(keys, values)[#[trigger] keys[i]] == values[i] by {
            if i < keys.len() - 1 {
                assert(keys[i] < keys[keys.len() - 1]);
                assert(k0[i] == keys[i]);
            }
        }
    }
}

/// Changing one value changes exactly that key.
proof fn lemma_update<T>(keys: Seq<u32>, values: Seq<T>, at: int, value: T)
    requires
        rising(keys),
        keys.len() == values.len(),
        0 <= at < keys.len(),
    ensures
        map_of(keys, values.update(at, value)) == map_of(keys, values).insert(keys[at], value),
{
    let new = values.update(at, value);
    lemma_map_of(keys, values);
    lemma_map_of(keys, new);
    let a = map_of(keys, new);
    let b = map_of(keys, values).insert(keys[at], value);
    assert(keys.contains(keys[at]));
    assert forall|k: u32| a.contains_key(k) implies #[trigger] a[k] == b[k] by {
        let i = choose|i: int| 0 <= i < keys.len() && keys[i] == k;
        assert(a[keys[i]] == new[i]);
        assert(map_of(keys, values)[keys[i]] == values[i]);
        if i != at {
            assert(keys[i] != keys[at]);
        }
    }
    assert(a =~= b);
}

impl<T> View for SparseStore<T> {
    type V = Map<u32, T>;

    /// What a map given the same entries would hold.
    closed spec fn view(&self) -> Map<u32, T> {
        map_of(self.keys@, self.values@)
    }
}

impl<T> SparseStore<T> {
    #[verifier::type_invariant]
    spec fn well_formed(self) -> bool {
        &&& self.keys@.len() == self.values@.len()
        &&& rising(self.keys@)
    }

    /// The keys, smallest first.
    pub closed spec fn keys(self) -> Seq<u32> {
        self.keys@
    }

    /// `keys` lists the map's domain in strictly rising order.
    pub proof fn lemma_keys(tracked &self)
        ensures
            forall|i: int, j: int| 0 <= i < j < self.keys().len() ==> #[trigger] self.keys()[i] < #[trigger] self.keys()[j],
            forall|k: u32| #[trigger] self@.contains_key(k) <==> self.keys().contains(k),
    {
        use_type_invariant(self);
        lemma_map_of(self.keys@, self.values@);
    }

    pub fn new() -> (s: Self)
        ensures
            s@ == Map::<u32, T>::empty(),
            s.keys() == Seq::<u32>::empty(),
    {
        let s = SparseStore { keys: Vec::new(), values: Vec::new() };
        assert(s.keys@ =~= Seq::<u32>::empty());
        s
    }

    /// An empty one with room for `entries` entries, so that loading does not
    /// reallocate. Only a hint; panics like `Vec` if too big.
    pub fn with_capacity(entries: usize) -> (s: Self)
        ensures
            s@ == Map::<u32, T>::empty(),
            s.keys() == Seq::<u32>::empty(),
    {
        let s = SparseStore { keys: Vec::with_capacity(entries), values: Vec::with_capacity(entries) };
        assert(s.keys@ =~= Seq::<u32>::empty());
        s
    }

    /// Moves the fields out, leaving an empty store, so that they can change one
    /// at a time: the type invariant must hold whenever `self` can be seen.
    fn take(&mut self) -> (taken: Self)
        ensures
            taken == *old(self),
    {
        let mut taken = SparseStore { keys: Vec::new(), values: Vec::new() };
        core::mem::swap(self, &mut taken);
        taken
    }

    /// Adds an entry whose key is above every key held.
    pub fn push(&mut self, key: u32, value: T) -> (r: Result<(), NotRising<T>>)
        ensures
            r is Ok <==> (old(self).keys().len() == 0 || old(self).keys().last() < key),
            r is Ok ==> final(self)@ == old(self)@.insert(key, value) && !old(self)@.contains_key(key)
                && final(self).keys() == old(self).keys().push(key),
            r matches Err(e) ==> e.0 == value && *final(self) == *old(self),
    {
        proof {
            use_type_invariant(&*self);
            lemma_map_of(self.keys@, self.values@);
        }
        let n = self.keys.len();
        if n > 0 && self.keys[n - 1] >= key {
            return Err(NotRising(value));
        }
        let ghost old_keys = self.keys@;
        let ghost old_values = self.values@;
        proof {
            assert forall|i: int| 0 <= i < old_keys.len() implies #[trigger] old_keys[i] < key by {
                if i < n - 1 {
                    assert(old_keys[i] < old_keys[n - 1]);
                }
            }
        }
        let SparseStore { mut keys, mut values } = self.take();
        keys.push(key);
        values.push(value);
        proof {
            assert(keys@.drop_last() =~= old_keys);
            assert(values@.drop_last() =~= old_values);
            assert forall|i: int, j: int| 0 <= i < j < keys@.len() implies #[trigger] keys@[i] < #[trigger] keys@[j] by {
                if j < n {
                    assert(old_keys[i] < old_keys[j]);
                } else {
                    assert(old_keys[i] < key);
                }
            }
        }
        *self = SparseStore { keys, values };
        Ok(())
    }

    /// Where `key` is, by binary search.
    fn position(&self, key: u32) -> (r: Option<usize>)
        ensures
            match r {
                Some(i) => i < self.keys@.len() && self.keys@[i as int] == key,
                None => !self.keys@.contains(key),
            },
        no_unwind
    {
        proof {
            use_type_invariant(self);
        }
        let mut low: usize = 0;
        let mut high: usize = self.keys.len();
        while low < high
            invariant
                rising(self.keys@),
                low <= high <= self.keys@.len(),
                forall|i: int| 0 <= i < low ==> #[trigger] self.keys@[i] < key,
                forall|i: int| high <= i < self.keys@.len() ==> #[trigger] self.keys@[i] > key,
            decreases high - low,
        {
            let middle = low + (high - low) / 2;
            let found = self.keys[middle];
            if found == key {
                return Some(middle);
            }
            if found < key {
                proof {
                    assert forall|i: int| 0 <= i < middle + 1 implies #[trigger] self.keys@[i] < key by {
                        if i < middle {
                            assert(self.keys@[i] < self.keys@[middle as int]);
                        }
                    }
                }
                low = middle + 1;
            } else {
                proof {
                    assert forall|i: int| middle <= i < self.keys@.len() implies #[trigger] self.keys@[i] > key by {
                        if middle < i {
                            assert(self.keys@[middle as int] < self.keys@[i]);
                        }
                    }
                }
                high = middle;
            }
        }
        None
    }

    pub fn get(&self, key: u32) -> (r: Option<&T>)
        ensures
            match r {
                Some(v) => self@.contains_key(key) && *v == self@[key],
                None => !self@.contains_key(key),
            },
    {
        proof {
            use_type_invariant(self);
            lemma_map_of(self.keys@, self.values@);
        }
        match self.position(key) {
            Some(i) => {
                assert(self.keys@.contains(self.keys@[i as int]));
                Some(&self.values[i])
            },
            None => None,
        }
    }

    /// The value at `key`, to change in place.
    pub fn get_mut(&mut self, key: u32) -> (r: Option<&mut T>)
        ensures
            match r {
                Some(v) => {
                    &&& old(self)@.contains_key(key)
                    &&& *v == old(self)@[key]
                    &&& final(self)@ == old(self)@.insert(key, *final(v))
                    &&& final(self).keys() == old(self).keys()
                },
                None => !old(self)@.contains_key(key) && *final(self) == *old(self),
            },
        no_unwind
    {
        proof {
            use_type_invariant(&*self);
            lemma_map_of(self.keys@, self.values@);
        }
        match self.position(key) {
            Some(i) => {
                assert(self.keys@.contains(self.keys@[i as int]));
                proof {
                    assert forall|value: T| #[trigger] map_of(self.keys@, self.values@.update(i as int, value))
                        == map_of(self.keys@, self.values@).insert(key, value) by {
                        lemma_update(self.keys@, self.values@, i as int, value);
                    }
                }
                Some(&mut self.values[i])
            },
            None => None,
        }
    }

    /// Entry `i` counting from the smallest key, for going through all entries.
    pub fn entry(&self, i: usize) -> (r: Option<(u32, &T)>)
        ensures
            match r {
                Some((k, v)) => i < self.keys().len() && k == self.keys()[i as int] && self@.contains_key(k)
                    && *v == self@[k],
                None => i >= self.keys().len(),
            },
    {
        proof {
            use_type_invariant(self);
            lemma_map_of(self.keys@, self.values@);
        }
        if i >= self.keys.len() {
            return None;
        }
        assert(self.keys@.contains(self.keys@[i as int]));
        Some((self.keys[i], &self.values[i]))
    }

    /// The number of entries.
    pub fn len(&self) -> (n: usize)
        ensures
            n == self.keys().len(),
    {
        self.keys.len()
    }

    pub fn is_empty(&self) -> (r: bool)
        ensures
            r == (self.keys().len() == 0),
    {
        self.keys.len() == 0
    }

    /// Gives back spare capacity, after loading.
    pub fn shrink_to_fit(&mut self)
        ensures
            final(self)@ == old(self)@,
            final(self).keys() == old(self).keys(),
    {
        proof {
            use_type_invariant(&*self);
        }
        let SparseStore { mut keys, mut values } = self.take();
        keys.shrink_to_fit();
        values.shrink_to_fit();
        *self = SparseStore { keys, values };
    }
}

} // verus!

impl<T> SparseStore<T> {
    /// The entries, smallest key first. Not verified: it only calls `entry` for `0..len()`.
    pub fn iter(&self) -> impl Iterator<Item = (u32, &T)> + '_ {
        (0..self.len()).map_while(move |i| self.entry(i))
    }
}

impl<T> Default for SparseStore<T> {
    fn default() -> Self {
        Self::new()
    }
}

// Not verified: copying both fields, and printing what `iter` gives.
impl<T: Clone> Clone for SparseStore<T> {
    fn clone(&self) -> Self {
        SparseStore { keys: self.keys.clone(), values: self.values.clone() }
    }
}

impl<T: std::fmt::Debug> std::fmt::Debug for SparseStore<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_map().entries(self.iter()).finish()
    }
}
