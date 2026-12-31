//! Typed query and JSON body fields. Both inputs become a list of
//! name-value pairs, through verilith-url's verified form parser and
//! verilith-json's verified parser; [`fields`] then picks each declared
//! field.
use vstd::prelude::*;

use verilith_json::parser::{ex_decode, parse_into, Kind, Tape};
use verilith_json::spec::STok;
#[cfg(verus_keep_ghost)]
use verilith_json::spec::{decode, document};
#[cfg(verus_keep_ghost)]
use verilith_json::lemmas::{in_bounds, lemma_document_in_bounds, tok_in};
use verilith_url::searchparams::form_parse_into;
#[cfg(verus_keep_ghost)]
use verilith_url::searchparams::{form_parse, list_view};

use crate::dispatch::{bytes_eq, copy, seg_exec, Arg, ArgV, Seg};
#[cfg(verus_keep_ghost)]
use crate::dispatch::{arg_of, seg_ok};

verus! {

/// A declared query or body field. `ty` checks and types its value as a
/// path segment would be.
pub struct Field {
    pub name: Vec<u8>,
    pub ty: Seg,
}

/// Name, value, and whether the value was a JSON number.
pub type PairV = (Seq<u8>, Seq<u8>, bool);

pub type Pair = (Vec<u8>, Vec<u8>, bool);

pub open spec fn pairs_view(ps: Seq<Pair>) -> Seq<PairV> {
    ps.map_values(|p: Pair| (p.0@, p.1@, p.2))
}

/// `?a=1&b=x`: the form-urlencoded pairs.
pub open spec fn query_pairs(q: Seq<u8>) -> Seq<PairV> {
    form_parse(q).map_values(|p: (Seq<u8>, Seq<u8>)| (p.0, p.1, false))
}

/// Member `j` of a flat object tape: a key, then a string or number.
pub open spec fn member_ok(t: Seq<STok>, j: int) -> bool {
    t[1 + 2 * j] is Key && (t[2 + 2 * j] is Str || t[2 + 2 * j] is Num)
}

/// One JSON object whose values are all strings or numbers.
pub open spec fn flat(t: Seq<STok>) -> bool {
    t.len() >= 2 && t.len() % 2 == 0 && t[0] is ObjStart && t.last() is ObjEnd
        && forall|j: int| 0 <= j < (t.len() - 2) / 2 ==> #[trigger] member_ok(t, j)
}

pub open spec fn tok_bytes(s: Seq<u8>, k: STok) -> Seq<u8> {
    match k {
        STok::Key { start, end, .. } => decode(s, start, end),
        STok::Str { start, end, .. } => decode(s, start, end),
        STok::Num { start, end } => s.subrange(start, end),
        _ => Seq::empty(),
    }
}

pub open spec fn pair_at(s: Seq<u8>, t: Seq<STok>, j: int) -> PairV {
    (tok_bytes(s, t[1 + 2 * j]), tok_bytes(s, t[2 + 2 * j]), t[2 + 2 * j] is Num)
}

/// A body: the members of a flat JSON object, strings decoded, numbers
/// as their lexeme.
pub open spec fn json_pairs(s: Seq<u8>) -> Option<Seq<PairV>> {
    match document(s, true) {
        Some((t, _)) => if flat(t) {
            Some(Seq::new(((t.len() - 2) / 2) as nat, |j: int| pair_at(s, t, j)))
        } else {
            None
        },
        None => None,
    }
}

/// The first pair from `i` on named `n`.
pub open spec fn find_name(ps: Seq<PairV>, n: Seq<u8>, i: int) -> Option<int>
    decreases ps.len() - i,
{
    if 0 <= i < ps.len() {
        if ps[i].0 == n { Some(i) } else { find_name(ps, n, i + 1) }
    } else {
        None
    }
}

/// The field's value: its name appears exactly once, a JSON value's kind
/// fits `ty` (number iff `U64`), and the value passes `ty`.
pub open spec fn field_val(ps: Seq<PairV>, f: Field, json: bool) -> Option<ArgV> {
    match find_name(ps, f.name@, 0) {
        None => None,
        Some(k) => {
            let v = ps[k].1;
            if find_name(ps, f.name@, k + 1) is Some || (json && ps[k].2 != (f.ty is U64)) || !seg_ok(f.ty, v) {
                None
            } else {
                Some(arg_of(f.ty, v))
            }
        },
    }
}

/// All declared fields' values, in order; `None` if any is bad.
pub open spec fn fields_spec(ps: Seq<PairV>, fs: Seq<Field>, json: bool) -> Option<Seq<ArgV>> {
    if forall|i: int| 0 <= i < fs.len() ==> #[trigger] field_val(ps, fs[i], json) is Some {
        Some(Seq::new(fs.len(), |i: int| field_val(ps, fs[i], json).unwrap()))
    } else {
        None
    }
}

fn find_name_exec(ps: &Vec<Pair>, n: &[u8], i: usize) -> (r: Option<usize>)
    ensures
        r matches Some(k) ==> find_name(pairs_view(ps@), n@, i as int) == Some(k as int) && k < ps@.len(),
        r is None ==> find_name(pairs_view(ps@), n@, i as int) is None,
    decreases ps@.len() - i,
{
    if i >= ps.len() {
        return None;
    }
    if bytes_eq(ps[i].0.as_slice(), n) { Some(i) } else { find_name_exec(ps, n, i + 1) }
}

/// Exactly [`fields_spec`].
pub fn fields(ps: &Vec<Pair>, fs: &Vec<Field>, json: bool) -> (r: Option<Vec<Arg>>)
    ensures
        r is Some == fields_spec(pairs_view(ps@), fs@, json) is Some,
        r matches Some(v) ==> v@.map_values(|a: Arg| a@) == fields_spec(pairs_view(ps@), fs@, json).unwrap(),
{
    let ghost pv = pairs_view(ps@);
    let mut out: Vec<Arg> = Vec::new();
    let mut i: usize = 0;
    while i < fs.len()
        invariant
            pv == pairs_view(ps@),
            i <= fs@.len(),
            out@.len() == i,
            forall|k: int| 0 <= k < i ==> #[trigger] field_val(pv, fs@[k], json) is Some,
            forall|k: int| 0 <= k < i ==> (#[trigger] out@[k])@ == field_val(pv, fs@[k], json).unwrap(),
        decreases fs@.len() - i,
    {
        let f = &fs[i];
        let k = match find_name_exec(ps, f.name.as_slice(), 0) {
            None => {
                assert(field_val(pv, fs@[i as int], json) is None);
                return None;
            },
            Some(k) => k,
        };
        assert(k < ps.len());
        let is_u64 = match f.ty { Seg::U64 => true, _ => false };
        assert(pv[k as int] == (ps@[k as int].0@, ps@[k as int].1@, ps@[k as int].2));
        if find_name_exec(ps, f.name.as_slice(), k + 1).is_some() || (json && ps[k].2 != is_u64) {
            assert(field_val(pv, fs@[i as int], json) is None);
            return None;
        }
        match seg_exec(&f.ty, &ps[k].1) {
            None => {
                assert(field_val(pv, fs@[i as int], json) is None);
                return None;
            },
            Some(a) => out.push(a),
        }
        i += 1;
    }
    assert(out@.map_values(|a: Arg| a@) =~= fields_spec(pv, fs@, json).unwrap());
    Some(out)
}

/// Exactly [`query_pairs`].
pub fn query_pairs_exec(q: &[u8]) -> (r: Vec<Pair>)
    ensures pairs_view(r@) == query_pairs(q@),
{
    let mut l: Vec<(Vec<u8>, Vec<u8>)> = Vec::new();
    assert(list_view(l@) =~= Seq::<(Seq<u8>, Seq<u8>)>::empty());
    form_parse_into(q, &mut l);
    assert(list_view(l@) =~= form_parse(q@));
    let mut r: Vec<Pair> = Vec::new();
    let mut i: usize = 0;
    while i < l.len()
        invariant
            list_view(l@) == form_parse(q@),
            i <= l@.len(),
            r@.len() == i,
            pairs_view(r@) == query_pairs(q@).take(i as int),
        decreases l@.len() - i,
    {
        let (n, v) = (l[i].0.clone(), l[i].1.clone());
        assert(list_view(l@)[i as int] == (l@[i as int].0@, l@[i as int].1@));
        let ghost r0 = r@;
        r.push((n, v, false));
        assert(pairs_view(r@) =~= pairs_view(r0).push(query_pairs(q@)[i as int]));
        assert(pairs_view(r@) =~= query_pairs(q@).take(i + 1));
        i += 1;
    }
    assert(pairs_view(r@) =~= query_pairs(q@));
    r
}

/// Exactly [`json_pairs`].
pub fn json_pairs_exec(s: &[u8]) -> (r: Option<Vec<Pair>>)
    ensures
        r is Some == json_pairs(s@) is Some,
        r matches Some(v) ==> pairs_view(v@) == json_pairs(s@).unwrap(),
{
    let mut tape = Tape::with_capacity(0);
    if parse_into(s, true, &mut tape).is_err() {
        return None;
    }
    proof { lemma_document_in_bounds(s@, true); }
    let ghost t = tape@;
    assert(document(s@, true) matches Some((t2, _)) && t2 == t);
    let n = tape.toks.len();
    if n < 2 || n % 2 != 0 || !matches!(tape.toks[0].kind, Kind::ObjStart) || !matches!(tape.toks[n - 1].kind, Kind::ObjEnd) {
        assert(n >= 2 ==> t[0] == tape.toks@[0]@ && t.last() == tape.toks@[n - 1]@);
        return None;
    }
    let m = (n - 2) / 2;
    let mut r: Vec<Pair> = Vec::new();
    let mut j: usize = 0;
    while j < m
        invariant
            t == tape@,
            document(s@, true) matches Some((t2, _)) && t2 == t,
            t.len() == n,
            n >= 2,
            m == (n - 2) / 2,
            in_bounds(s@.len() as int, t),
            j <= m,
            r@.len() == j,
            forall|k: int| 0 <= k < j ==> #[trigger] member_ok(t, k),
            pairs_view(r@) == Seq::new(j as nat, |k: int| pair_at(s@, t, k)),
        decreases m - j,
    {
        let kt = tape.toks[1 + 2 * j];
        let vt = tape.toks[2 + 2 * j];
        assert(t[1 + 2 * j] == kt@ && t[2 + 2 * j] == vt@);
        let is_num = matches!(vt.kind, Kind::Num);
        if !matches!(kt.kind, Kind::Key) || !(is_num || matches!(vt.kind, Kind::Str)) {
            assert(!member_ok(t, j as int));
            assert(!flat(t));
            return None;
        }
        assert(tok_in(s@.len() as int, t[1 + 2 * j]) && tok_in(s@.len() as int, t[2 + 2 * j]));
        let mut name: Vec<u8> = Vec::new();
        ex_decode(s, kt.start(), kt.end(), &mut name);
        assert(name@ =~= tok_bytes(s@, kt@));
        let mut val: Vec<u8> = Vec::new();
        if !is_num {
            ex_decode(s, vt.start(), vt.end(), &mut val);
            assert(val@ =~= tok_bytes(s@, vt@));
        } else {
            val = copy(vstd::slice::slice_subrange(s, vt.start(), vt.end()));
            assert(val@ =~= tok_bytes(s@, vt@));
        }
        let ghost r0 = r@;
        r.push((name, val, is_num));
        assert(member_ok(t, j as int));
        assert(pairs_view(r@) =~= pairs_view(r0).push(pair_at(s@, t, j as int)));
        assert(pairs_view(r@) =~= Seq::new((j + 1) as nat, |k: int| pair_at(s@, t, k)));
        j += 1;
    }
    assert(flat(t));
    assert(pairs_view(r@) =~= json_pairs(s@).unwrap());
    Some(r)
}

} // verus!
