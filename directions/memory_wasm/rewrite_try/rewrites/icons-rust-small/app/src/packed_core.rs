//! The verified part of `packed.rs`: the byte code itself. Checked by `../../verify/verify.sh`.
//! The app compiles this file unchanged; `verus!` erases specifications and proofs.
use vstd::prelude::*;
#[allow(unused_imports)] // used only by the proofs
use vstd::utf8::*;

verus! {

// The app is built for wasm32 only. Rustc checks this line when it builds the app.
global size_of usize == 4;

/// Trusted: the arena (thread-local, leaking; outside Verus) returns a copy of its argument.
pub assume_specification[ crate::arena::bytes ](bytes: &[u8]) -> (r: &'static [u8])
    ensures
        r@ == bytes@,
;

#[verifier::external_type_specification]
#[verifier::external_body]
pub struct ExFromUtf8Error(std::string::FromUtf8Error);

/// Trusted: `String::from_utf8` accepts valid UTF-8 and yields the characters it encodes.
pub assume_specification[ String::from_utf8 ](v: Vec<u8>) -> (r: Result<String, std::string::FromUtf8Error>)
    ensures
        valid_utf8(v@) ==> r is Ok && r->Ok_0@ == decode_utf8(v@),
;

/// Chosen from a profile of this field: the commonest bytes of the sample data.
const COMMON: &[u8; 15] = b".102- 3456789ca";
const ESCAPE: u8 = 15;

/// The first position of `b` in `table`, searching from `i`; 15 if there is none.
spec fn index_from(table: Seq<u8>, b: u8, i: int) -> int
    decreases 15 - i,
{
    if i >= 15 { 15 } else if table[i] == b { i } else { index_from(table, b, i + 1) }
}

/// The 4-bit units that stand for one byte.
spec fn units(table: Seq<u8>, b: u8) -> Seq<u8> {
    let i = index_from(table, b, 0);
    if i < 15 { seq![i as u8] } else { seq![ESCAPE, b >> 4u8, b & 15u8] }
}

/// The 4-bit units of a whole text.
spec fn stream(table: Seq<u8>, text: Seq<u8>) -> Seq<u8>
    decreases text.len(),
{
    if text.len() == 0 { seq![] } else { stream(table, text.drop_last()) + units(table, text.last()) }
}

/// Units two to a byte, high half first; an odd last unit is padded with 0.
spec fn pack(u: Seq<u8>) -> Seq<u8> {
    Seq::new(((u.len() + 1) / 2) as nat, |i: int|
        ((u[2 * i] << 4u8) | (if 2 * i + 1 < u.len() { u[2 * i + 1] } else { 0u8 })) as u8)
}

spec fn small(u: Seq<u8>) -> bool {
    forall|i: int| 0 <= i < u.len() ==> #[trigger] u[i] < 16
}

proof fn lemma_index(table: Seq<u8>, b: u8, i: int)
    requires
        table.len() == 15,
        0 <= i <= 15,
    ensures
        i <= index_from(table, b, i) <= 15,
        index_from(table, b, i) < 15 ==> table[index_from(table, b, i)] == b,
    decreases 15 - i,
{
    if i < 15 && table[i] != b {
        lemma_index(table, b, i + 1);
    }
}

proof fn lemma_units(table: Seq<u8>, b: u8)
    requires
        table.len() == 15,
    ensures
        small(units(table, b)),
{
    lemma_index(table, b, 0);
    assert(b >> 4u8 < 16 && b & 15u8 < 16) by (bit_vector);
}

/// The units of the first `i` bytes, then those of byte `i`, start the units of the whole text.
proof fn lemma_stream_prefix(table: Seq<u8>, text: Seq<u8>, i: int)
    requires
        0 <= i < text.len(),
    ensures
        (stream(table, text.take(i)) + units(table, text[i])).is_prefix_of(stream(table, text)),
    decreases text.len(),
{
    let init = text.drop_last();
    if i == text.len() - 1 {
        assert(text.take(i) =~= init);
    } else {
        lemma_stream_prefix(table, init, i);
        assert(init.take(i) =~= text.take(i));
    }
}

/// `code` and `half` hold the units `u`: whole bytes in `code`, an unpaired unit in `half`.
spec fn holds(code: Seq<u8>, half: Option<u8>, u: Seq<u8>) -> bool {
    &&& small(u)
    &&& u.len() % 2 == 0 ==> half is None && code == pack(u)
    &&& u.len() % 2 == 1 ==> half == Some(u.last()) && code == pack(u.drop_last())
}

fn put(code: &mut Vec<u8>, half: &mut Option<u8>, nibble: u8, Ghost(u): Ghost<Seq<u8>>)
    requires
        holds(old(code)@, *old(half), u),
        nibble < 16,
    ensures
        holds(final(code)@, *final(half), u.push(nibble)),
{
    match half.take() {
        None => {
            *half = Some(nibble);
            assert(u.push(nibble).drop_last() =~= u);
        }
        Some(high) => {
            code.push(high << 4 | nibble);
            assert(code@ =~= pack(u.push(nibble)));
        }
    }
}

fn position(table: &[u8; 15], b: u8) -> (r: u8)
    ensures
        r as int == index_from(table@, b, 0),
{
    let mut i: usize = 0;
    while i < 15
        invariant
            i <= 15,
            index_from(table@, b, 0) == index_from(table@, b, i as int),
        decreases 15 - i,
    {
        if table[i] == b {
            return i as u8;
        }
        i += 1;
    }
    ESCAPE
}

fn encode(table: &[u8; 15], text: &[u8]) -> (code: Vec<u8>)
    ensures
        code@ == pack(stream(table@, text@)),
{
    let mut code = Vec::with_capacity(text.len());
    let mut half: Option<u8> = None;
    let ghost mut u: Seq<u8> = seq![];
    assert(code@ =~= pack(u));
    let mut i: usize = 0;
    while i < text.len()
        invariant
            i <= text@.len(),
            u == stream(table@, text@.take(i as int)),
            holds(code@, half, u),
        decreases text@.len() - i,
    {
        let b = text[i];
        let p = position(table, b);
        proof {
            lemma_index(table@, b, 0);
            assert(text@.take(i + 1).drop_last() =~= text@.take(i as int));
            assert(b >> 4u8 < 16 && b & 15u8 < 16) by (bit_vector);
        }
        if p < ESCAPE {
            put(&mut code, &mut half, p, Ghost(u));
            proof {
                u = u.push(p);
            }
        } else {
            put(&mut code, &mut half, ESCAPE, Ghost(u));
            put(&mut code, &mut half, b >> 4, Ghost(u.push(ESCAPE)));
            put(&mut code, &mut half, b & 15, Ghost(u.push(ESCAPE).push(b >> 4u8)));
            proof {
                u = u.push(ESCAPE).push(b >> 4u8).push(b & 15u8);
            }
        }
        assert(u =~= stream(table@, text@.take(i + 1)));
        i += 1;
    }
    assert(text@.take(i as int) =~= text@);
    if let Some(high) = half {
        code.push(high << 4);
        proof {
            assert((high << 4u8) | 0u8 == high << 4u8) by (bit_vector);
            assert(code@ =~= pack(u));
        }
    }
    code
}

/// Reads unit number `2 * pos + low` and moves on by one.
fn next(code: &[u8], pos: &mut usize, low: &mut bool, Ghost(u): Ghost<Seq<u8>>) -> (n: u8)
    requires
        code@ == pack(u),
        small(u),
        2 * *old(pos) + (if *old(low) { 1int } else { 0 }) < u.len(),
    ensures
        ({
            let k = 2 * *old(pos) + (if *old(low) { 1int } else { 0 });
            &&& n == u[k]
            &&& 2 * *final(pos) + (if *final(low) { 1int } else { 0 }) == k + 1
        }),
{
    let ghost k = 2 * *pos + (if *low { 1int } else { 0 });
    assert(code@.len() == (u.len() + 1) / 2);
    assert(*pos < code@.len());
    let b = code[*pos];
    let ghost high = u[2 * *pos];
    let ghost other = if 2 * *pos + 1 < u.len() { u[2 * *pos + 1] } else { 0u8 };
    assert(b == ((high << 4u8) | other) as u8);
    assert(high < 16 && other < 16);
    assert(((high << 4u8) | other) >> 4u8 == high && ((high << 4u8) | other) & 15u8 == other) by (bit_vector)
        requires
            high < 16,
            other < 16,
    ;
    if *low {
        assert(code@.len() <= usize::MAX);
        *pos += 1;
        *low = false;
        b & 15
    } else {
        *low = true;
        b >> 4
    }
}

fn decode(table: &[u8; 15], code: &[u8], len: u32, Ghost(text): Ghost<Seq<u8>>) -> (out: Vec<u8>)
    requires
        code@ == pack(stream(table@, text)),
        len == text.len(),
    ensures
        out@ == text,
{
    let ghost u = stream(table@, text);
    proof {
        assert forall|i: int| 0 <= i < u.len() implies #[trigger] u[i] < 16 by {
            lemma_stream_small(table@, text);
        }
    }
    let mut pos: usize = 0;
    let mut low = false;
    let mut out = Vec::with_capacity(len as usize);
    let mut i: u32 = 0;
    while i < len
        invariant
            i <= len,
            len == text.len(),
            u == stream(table@, text),
            code@ == pack(u),
            small(u),
            out@ == text.take(i as int),
            2 * pos + (if low { 1int } else { 0 }) == stream(table@, text.take(i as int)).len(),
        decreases len - i,
    {
        let ghost b = text[i as int];
        let ghost k = stream(table@, text.take(i as int)).len() as int;
        proof {
            lemma_stream_prefix(table@, text, i as int);
            lemma_index(table@, b, 0);
            assert(text.take(i + 1).drop_last() =~= text.take(i as int));
            assert(stream(table@, text.take(i + 1)) == stream(table@, text.take(i as int)) + units(table@, b));
            assert forall|j: int| 0 <= j < units(table@, b).len() implies u[k + j] == #[trigger] units(table@, b)[j] by {
                assert((stream(table@, text.take(i as int)) + units(table@, b))[k + j] == units(table@, b)[j]);
            }
            assert(units(table@, b)[0] == u[k]);
        }
        let n = next(code, &mut pos, &mut low, Ghost(u));
        if n == ESCAPE {
            assert(units(table@, b)[1] == u[k + 1]);
            assert(units(table@, b)[2] == u[k + 2]);
            let high = next(code, &mut pos, &mut low, Ghost(u));
            let other = next(code, &mut pos, &mut low, Ghost(u));
            assert(((b >> 4u8) << 4u8) | (b & 15u8) == b) by (bit_vector);
            out.push(high << 4 | other);
        } else {
            out.push(table[n as usize]);
        }
        assert(out@ =~= text.take(i + 1));
        i += 1;
    }
    assert(text.take(i as int) =~= text);
    out
}

proof fn lemma_stream_small(table: Seq<u8>, text: Seq<u8>)
    requires
        table.len() == 15,
    ensures
        small(stream(table, text)),
    decreases text.len(),
{
    if text.len() > 0 {
        lemma_stream_small(table, text.drop_last());
        lemma_units(table, text.last());
    }
}

/// Theorem for every table: decoding what was encoded returns the input.
fn round_trip(table: &[u8; 15], text: &[u8]) -> (out: Vec<u8>)
    ensures
        out@ == text@,
{
    let code = encode(table, text);
    let len = text.len() as u32;
    decode(table, code.as_slice(), len, Ghost(text@))
}

#[derive(Clone, Copy)]
pub struct Packed {
    code: &'static [u8],
    /// Length of the decoded text in bytes.
    len: u32,
    /// The text that was encoded. Exists only in the proof; takes no memory.
    text: Ghost<Seq<char>>,
}

impl Packed {
    #[verifier::type_invariant]
    spec fn well_formed(self) -> bool {
        &&& self.code@ == pack(stream(COMMON@, encode_utf8(self.text@)))
        &&& self.len == encode_utf8(self.text@).len()
    }

    /// The text this value stands for.
    pub closed spec fn text(self) -> Seq<char> {
        self.text@
    }

    pub fn new(text: &str) -> (r: Self)
        ensures
            r.text() == text@,
    {
        let bytes = text.as_bytes();
        let code = encode(COMMON, bytes);
        Packed { code: crate::arena::bytes(code.as_slice()), len: bytes.len() as u32, text: Ghost(text@) }
    }

    pub fn decode(&self) -> (r: String)
        ensures
            r@ == self.text(),
    {
        proof {
            use_type_invariant(self);
            encode_utf8_valid_utf8(self.text@);
            encode_utf8_decode_utf8(self.text@);
        }
        let out = decode(COMMON, self.code, self.len, Ghost(encode_utf8(self.text@)));
        String::from_utf8(out).expect("encoded from a str")
    }
}

/// Theorem for the two functions the app calls.
fn packed_round_trip(text: &str) -> (out: String)
    ensures
        out@ == text@,
{
    Packed::new(text).decode()
}

} // verus!
