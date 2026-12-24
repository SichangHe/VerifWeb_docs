//! A list of strings in one buffer. Replaces `Vec<String>` that is only appended to.
use vstd::prelude::*;
#[allow(unused_imports)] // used only by the proofs
use vstd::utf8::*;
#[allow(unused_imports)]
use vstd::string::StringSliceAdditionalSpecFns;

verus! {

/// The text would take the list past `u32::MAX` bytes. Nothing changed.
#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub struct Full;

pub struct TextList {
    /// All texts, one after another.
    buf: String,
    /// `ends[i]` is the byte where text `i` ends; it starts where `i - 1` ends.
    ends: Vec<u32>,
}

impl View for TextList {
    type V = Seq<Seq<char>>;

    /// What a `Vec<String>` given the same pushes would hold.
    closed spec fn view(&self) -> Seq<Seq<char>> {
        Seq::new(self.ends@.len(), |i: int| decode_utf8(self.bytes().subrange(self.start(i), self.ends@[i] as int)))
    }
}

/// A character boundary stays one when more text follows.
proof fn lemma_boundary_kept(a: Seq<u8>, b: Seq<u8>, i: int)
    requires
        valid_utf8(a),
        valid_utf8(b),
        0 <= i <= a.len(),
        is_char_boundary(a, i),
    ensures
        is_char_boundary(a + b, i),
{
    valid_utf8_concat(a, b);
    is_char_boundary_start_end_of_seq(a + b);
    if i == a.len() {
        if b.len() == 0 {
            assert(a + b =~= a);
        } else {
            is_char_boundary_start_end_of_seq(b);
            is_char_boundary_iff_is_leading_byte(b, 0);
            assert((a + b)[i] == b[0]);
            is_char_boundary_iff_is_leading_byte(a + b, i);
        }
    } else {
        is_char_boundary_iff_is_leading_byte(a, i);
        assert((a + b)[i] == a[i]);
        is_char_boundary_iff_is_leading_byte(a + b, i);
    }
}

impl TextList {
    #[verifier::type_invariant]
    spec fn well_formed(self) -> bool {
        &&& self.bytes().len() <= u32::MAX
        &&& forall|i: int| 0 <= i < self.ends@.len() ==> (#[trigger] self.ends@[i]) <= self.bytes().len()
        &&& forall|i: int| 0 <= i < self.ends@.len() ==> is_char_boundary(self.bytes(), (#[trigger] self.ends@[i]) as int)
        &&& forall|i: int, j: int| 0 <= i <= j < self.ends@.len() ==> #[trigger] self.ends@[i] <= #[trigger] self.ends@[j]
        // nothing follows the last text
        &&& self.bytes().len() == self.start(self.ends@.len() as int)
    }

    closed spec fn bytes(self) -> Seq<u8> {
        encode_utf8(self.buf@)
    }

    closed spec fn start(self, i: int) -> int {
        if i == 0 { 0 } else { self.ends@[i - 1] as int }
    }

    /// Bytes of text held.
    pub closed spec fn byte_count(self) -> nat {
        self.bytes().len()
    }

    pub fn new() -> (list: Self)
        ensures
            list@ == Seq::<Seq<char>>::empty(),
            list.byte_count() == 0,
    {
        let list = TextList { buf: String::new(), ends: Vec::new() };
        assert(list@ =~= Seq::<Seq<char>>::empty());
        list
    }

    /// An empty list with room for `texts` texts of `bytes` bytes together,
    /// so that loading does not reallocate. Only a hint.
    pub fn with_capacity(texts: usize, bytes: usize) -> (list: Self)
        ensures
            list@ == Seq::<Seq<char>>::empty(),
            list.byte_count() == 0,
    {
        let list = TextList { buf: String::with_capacity(bytes), ends: Vec::with_capacity(texts) };
        assert(list@ =~= Seq::<Seq<char>>::empty());
        list
    }

    /// Moves the fields out, leaving an empty list, so that they can change one
    /// at a time: the type invariant must hold whenever `self` can be seen.
    fn take(&mut self) -> (taken: Self)
        ensures
            taken == *old(self),
    {
        let mut taken = TextList { buf: String::new(), ends: Vec::new() };
        core::mem::swap(self, &mut taken);
        taken
    }

    /// Appends a copy of `text`. `Err` exactly when the total would pass `u32::MAX` bytes.
    pub fn push(&mut self, text: &str) -> (r: Result<(), Full>)
        ensures
            r is Ok <==> old(self).byte_count() + encode_utf8(text@).len() <= u32::MAX,
            r is Ok ==> final(self)@ == old(self)@.push(text@)
                && final(self).byte_count() == old(self).byte_count() + encode_utf8(text@).len(),
            r is Err ==> final(self)@ == old(self)@ && final(self).byte_count() == old(self).byte_count(),
    {
        proof {
            use_type_invariant(&*self);
        }
        // Through the byte slices, whose lengths Verus knows to fit in `usize`.
        let used = self.buf.as_str().as_bytes().len();
        let more = text.as_bytes().len();
        if more > u32::MAX as usize - used {
            return Err(Full);
        }
        let ghost old_bytes = self.bytes();
        let ghost old_ends = self.ends@;
        proof {
            encode_utf8_concat(self.buf@, text@);
            encode_utf8_valid_utf8(self.buf@);
            encode_utf8_valid_utf8(text@);
            assert forall|i: int| 0 <= i < old_ends.len() implies is_char_boundary(
                old_bytes + encode_utf8(text@), (#[trigger] old_ends[i]) as int) by {
                lemma_boundary_kept(old_bytes, encode_utf8(text@), old_ends[i] as int);
            }
        }
        let TextList { mut buf, mut ends } = self.take();
        buf.push_str(text);
        let end = buf.as_str().as_bytes().len() as u32;
        proof {
            encode_utf8_valid_utf8(buf@);
            is_char_boundary_start_end_of_seq(encode_utf8(buf@));
        }
        ends.push(end);
        proof {
            let bytes = encode_utf8(buf@);
            let n = old_ends.len() as int;
            assert(bytes =~= old_bytes + encode_utf8(text@));
            assert(text.spec_bytes() =~= encode_utf8(text@));
            assert(bytes.len() <= u32::MAX);
            assert(end as int == bytes.len());
            assert forall|i: int| 0 <= i < ends@.len() implies (#[trigger] ends@[i]) <= bytes.len()
                && is_char_boundary(bytes, ends@[i] as int) by {
                if i < n {
                    assert(ends@[i] == old_ends[i]);
                } else {
                    assert(ends@[i] == end);
                }
            }
            assert forall|i: int, j: int| 0 <= i <= j < ends@.len() implies #[trigger] ends@[i] <= #[trigger] ends@[j] by {
                if j < n {
                    assert(old_ends[i] <= old_ends[j]);
                } else if i < n {
                    assert(old_ends[i] <= old_bytes.len());
                }
            }
        }
        *self = TextList { buf, ends };
        proof {
            let n = old_ends.len() as int;
            let t = encode_utf8(text@);
            assert(self.bytes() =~= old_bytes + t);
            assert forall|i: int| 0 <= i < n implies #[trigger] self@[i] == old(self)@[i] by {
                assert(self.bytes().subrange(self.start(i), self.ends@[i] as int)
                    =~= old_bytes.subrange(old(self).start(i), old_ends[i] as int));
            }
            // the last old text ended where the buffer ended
            assert(old(self).start(n) == old_bytes.len());
            assert(self.bytes().subrange(self.start(n), self.ends@[n] as int) =~= t);
            encode_utf8_decode_utf8(text@);
            assert(self@ =~= old(self)@.push(text@));
        }
        Ok(())
    }

    /// Text `i`, borrowed from the buffer: no copy.
    pub fn get(&self, i: usize) -> (r: Option<&str>)
        ensures
            match r {
                Some(text) => i < self@.len() && text@ == self@[i as int],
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
        let all = self.buf.as_str();
        proof {
            encode_utf8_valid_utf8(self.buf@);
            is_char_boundary_start_end_of_seq(self.bytes());
            assert(all.spec_bytes() == self.bytes());
            if i > 0 {
                assert(self.ends@[i - 1] <= self.ends@[i as int]);
            }
        }
        proof {
            assert(is_char_boundary(self.bytes(), end as int));
            assert(is_char_boundary(self.bytes(), start as int)) by {
                if i > 0 {
                    assert(start == self.ends@[i - 1]);
                }
            }
            lemma_is_char_boundary_prefix(self.bytes(), start as int, end as int);
        }
        // Cut at the end, then at the start. Both cuts are checked, and copy nothing.
        let head = all.split_at(end).0;
        proof {
            assert(head.spec_bytes() =~= self.bytes().subrange(0, end as int));
        }
        let text = head.split_at(start).1;
        proof {
            assert(text.spec_bytes() =~= self.bytes().subrange(start as int, end as int));
            encode_utf8_decode_utf8(text@);
        }
        Some(text)
    }

    /// The number of texts.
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
            final(self).byte_count() == old(self).byte_count(),
    {
        proof {
            use_type_invariant(&*self);
        }
        let TextList { mut buf, mut ends } = self.take();
        buf.shrink_to_fit();
        ends.shrink_to_fit();
        *self = TextList { buf, ends };
        proof {
            assert(self@ =~= old(self)@);
        }
    }
}

} // verus!

impl TextList {
    /// The texts in order. Not verified: it only calls `get` for `0..len()`.
    pub fn iter(&self) -> impl DoubleEndedIterator<Item = &str> + ExactSizeIterator + '_ {
        (0..self.len()).map(move |i| self.get(i).unwrap_or_default())
    }
}

impl Default for TextList {
    fn default() -> Self {
        Self::new()
    }
}

// Not verified: copying both fields, and printing what `iter` gives.
impl Clone for TextList {
    fn clone(&self) -> Self {
        TextList { buf: self.buf.clone(), ends: self.ends.clone() }
    }
}

impl std::fmt::Debug for TextList {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_list().entries(self.iter()).finish()
    }
}
