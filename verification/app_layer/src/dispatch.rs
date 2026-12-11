//! The verified dispatcher. [`dispatch_spec`] is the specification;
//! [`dispatch`] computes exactly it (its `ensures`), for every route table.
//!
//! The path is canonicalized by verilith-server's own verified
//! [`resolve`], the same function its static-file code uses, so routing,
//! policy and handlers all see one canonical segment list.
use vstd::prelude::*;
/// Imported so Verus loads its specs, which `resolve` calls.
#[allow(unused_imports)]
use verilith_text as _;

use vstd::slice::slice_subrange;
#[cfg(verus_keep_ghost)]
use verilith_url::searchparams::find;
use crate::fields::{fields, json_pairs_exec, query_pairs_exec, Field};
#[cfg(verus_keep_ghost)]
use crate::fields::{json_pairs, query_pairs, fields_spec};
use verilith_server::path::resolve_exec;
#[cfg(verus_keep_ghost)]
use verilith_server::path::{resolve, views};

verus! {

pub const GET: u16 = 1;
pub const HEAD: u16 = 2;
pub const POST: u16 = 4;
pub const PUT: u16 = 8;
pub const DELETE: u16 = 16;
pub const PATCH: u16 = 32;

/// One pattern segment: a literal, a decimal `u64`, or any segment.
pub enum Seg {
    Lit(Vec<u8>),
    U64,
    Str,
}

pub struct Route {
    /// A set of the method bits above.
    pub methods: u16,
    pub pattern: Vec<Seg>,
    /// No principal needed and no access rule run. Otherwise the app's
    /// access rule for this route decides (see [`dispatch`]).
    pub public: bool,
    /// Declared query fields, then JSON body fields; their values follow
    /// the path arguments in [`Args`]. No body fields: the body is not read.
    pub query: Vec<Field>,
    pub body: Vec<Field>,
}

pub struct Principal {
    pub id: u64,
    pub role: Vec<u8>,
}

pub struct Session {
    pub token: Vec<u8>,
    pub who: Principal,
}

/// An extracted argument, one per pattern position; literals give `Str`.
pub enum Arg {
    U64(u64),
    Str(Vec<u8>),
}

pub ghost enum ArgV {
    U64(u64),
    Str(Seq<u8>),
}

impl Arg {
    pub open spec fn view(&self) -> ArgV {
        match self {
            Arg::U64(n) => ArgV::U64(*n),
            Arg::Str(s) => ArgV::Str(s@),
        }
    }
}

/// Handler arguments. The field is private, so only [`dispatch`] can make
/// one: a handler that takes `&Args` cannot run without the check.
pub struct Args {
    v: Vec<Arg>,
}

impl Args {
    pub closed spec fn view(&self) -> Seq<ArgV> {
        self.v@.map_values(|a: Arg| a@)
    }
}

pub ghost enum OutV {
    Call(usize, Seq<ArgV>),
    Gate(usize, Seq<ArgV>),
    Status(u16),
}

pub enum Outcome {
    Call(usize, Args),
    Status(u16),
}

impl Outcome {
    pub open spec fn view(&self) -> OutV {
        match self {
            Outcome::Call(h, a) => OutV::Call(*h, a@),
            Outcome::Status(c) => OutV::Status(*c),
        }
    }
}

// ---- specification ----

pub open spec fn is_digit(b: u8) -> bool {
    0x30 <= b <= 0x39
}

pub open spec fn digits_val(s: Seq<u8>) -> nat
    decreases s.len(),
{
    if s.len() == 0 { 0 } else { digits_val(s.drop_last()) * 10 + (s.last() - 0x30) as nat }
}

/// Canonical decimal: 1 to 19 digits, no leading zero, so each value has
/// exactly one spelling.
pub open spec fn parse_u64(s: Seq<u8>) -> Option<u64> {
    if 0 < s.len() <= 19 && (forall|k: int| 0 <= k < s.len() ==> is_digit(#[trigger] s[k]))
        && !(s.len() > 1 && s[0] == 0x30) {
        Some(digits_val(s) as u64)
    } else {
        None
    }
}

pub open spec fn seg_ok(p: Seg, s: Seq<u8>) -> bool {
    match p {
        Seg::Lit(l) => s == l@,
        Seg::U64 => parse_u64(s) is Some,
        Seg::Str => true,
    }
}

pub open spec fn arg_of(p: Seg, s: Seq<u8>) -> ArgV {
    match p {
        Seg::U64 => ArgV::U64(parse_u64(s).unwrap()),
        _ => ArgV::Str(s),
    }
}

pub open spec fn pat_match(pat: Seq<Seg>, segs: Seq<Seq<u8>>) -> bool {
    pat.len() == segs.len() && forall|i: int| 0 <= i < pat.len() ==> #[trigger] seg_ok(pat[i], segs[i])
}

pub open spec fn args_of(pat: Seq<Seg>, segs: Seq<Seq<u8>>) -> Seq<ArgV> {
    Seq::new(pat.len(), |i: int| arg_of(pat[i], segs[i]))
}

pub open spec fn method_bit(m: Seq<u8>) -> u16 {
    if m == seq![0x47u8, 0x45, 0x54] { GET }
    else if m == seq![0x48u8, 0x45, 0x41, 0x44] { HEAD }
    else if m == seq![0x50u8, 0x4f, 0x53, 0x54] { POST }
    else if m == seq![0x50u8, 0x55, 0x54] { PUT }
    else if m == seq![0x44u8, 0x45, 0x4c, 0x45, 0x54, 0x45] { DELETE }
    else if m == seq![0x50u8, 0x41, 0x54, 0x43, 0x48] { PATCH }
    else { 0 }
}

pub open spec fn hit(r: Route, segs: Seq<Seq<u8>>, bit: u16) -> bool {
    pat_match(r.pattern@, segs) && r.methods & bit != 0
}

/// The first route from `i` on whose method and pattern match.
pub open spec fn first_hit(t: Seq<Route>, segs: Seq<Seq<u8>>, bit: u16, i: int) -> Option<int>
    decreases t.len() - i,
{
    if 0 <= i < t.len() {
        if hit(t[i], segs, bit) { Some(i) } else { first_hit(t, segs, bit, i + 1) }
    } else {
        None
    }
}

/// The target up to the first `?`, and the query after it.
pub open spec fn target_path(t: Seq<u8>) -> Seq<u8> {
    t.subrange(0, find(t, 0x3f, 0))
}

pub open spec fn target_query(t: Seq<u8>) -> Seq<u8> {
    let q = find(t, 0x3f, 0);
    if q < t.len() { t.subrange(q + 1, t.len() as int) } else { Seq::empty() }
}

/// Route `r`'s query then body field values.
pub open spec fn input_spec(r: Route, q: Seq<u8>, b: Seq<u8>) -> Option<Seq<ArgV>> {
    match fields_spec(query_pairs(q), r.query@, false) {
        None => None,
        Some(qa) => if r.body@.len() == 0 {
            Some(qa)
        } else {
            match json_pairs(b) {
                None => None,
                Some(ps) => match fields_spec(ps, r.body@, true) {
                    None => None,
                    Some(ba) => Some(qa + ba),
                },
            }
        },
    }
}

/// The theorem's right-hand side: what must happen to a request with
/// method `m`, request target `target`, body `b`, and a principal iff
/// `who`. `Gate(i, a)`: route `i`'s access rule decides between calling it
/// with `a` and 403.
pub open spec fn dispatch_spec(t: Seq<Route>, m: Seq<u8>, target: Seq<u8>, b: Seq<u8>, who: bool) -> OutV {
    match resolve(target_path(target)) {
        None => OutV::Status(400),
        Some(segs) => match first_hit(t, segs, method_bit(m), 0) {
            None => if exists|j: int| 0 <= j < t.len() && #[trigger] pat_match(t[j].pattern@, segs) {
                OutV::Status(405)
            } else {
                OutV::Status(404)
            },
            Some(i) => if !t[i].public && !who {
                OutV::Status(401)
            } else {
                match input_spec(t[i], target_query(target), b) {
                    None => OutV::Status(400),
                    Some(x) => {
                        let a = args_of(t[i].pattern@, segs) + x;
                        if t[i].public { OutV::Call(i as usize, a) } else { OutV::Gate(i as usize, a) }
                    },
                }
            },
        },
    }
}

pub open spec fn bearer(h: Option<Seq<u8>>) -> Option<Seq<u8>> {
    match h {
        Some(v) => if v.len() > 7 && v.take(7) == seq![0x42u8, 0x65, 0x61, 0x72, 0x65, 0x72, 0x20] {
            Some(v.skip(7))
        } else {
            None
        },
        None => None,
    }
}

pub open spec fn find_session(s: Seq<Session>, tok: Seq<u8>, i: int) -> Option<int>
    decreases s.len() - i,
{
    if 0 <= i < s.len() {
        if s[i].token@ == tok { Some(i) } else { find_session(s, tok, i + 1) }
    } else {
        None
    }
}

/// The session an `Authorization: Bearer <token>` value names.
pub open spec fn session_spec(s: Seq<Session>, h: Option<Seq<u8>>) -> Option<int> {
    match bearer(h) {
        None => None,
        Some(tok) => find_session(s, tok, 0),
    }
}

pub open spec fn opt_view(h: Option<&[u8]>) -> Option<Seq<u8>> {
    match h {
        Some(v) => Some(v@),
        None => None,
    }
}

// ---- implementation ----

pub open spec fn pow10(n: nat) -> nat
    decreases n,
{
    if n == 0 { 1 } else { 10 * pow10((n - 1) as nat) }
}

proof fn lemma_pow10_mono(i: nat, j: nat)
    requires i <= j,
    ensures pow10(i) <= pow10(j),
    decreases j,
{
    if i < j {
        lemma_pow10_mono(i, (j - 1) as nat);
    }
}

fn parse_u64_exec(s: &[u8]) -> (r: Option<u64>)
    ensures r == parse_u64(s@),
{
    let n = s.len();
    if n == 0 || n > 19 || (n > 1 && s[0] == 0x30) {
        return None;
    }
    let mut acc: u64 = 0;
    let mut i: usize = 0;
    proof {
        assert(s@.take(0) =~= Seq::<u8>::empty());
        assert(pow10(18) == 1000000000000000000nat) by (compute_only);
    }
    while i < n
        invariant
            n == s@.len(),
            0 < n <= 19,
            i <= n,
            acc as nat == digits_val(s@.take(i as int)),
            (acc as nat) < pow10(i as nat),
            pow10(18) == 1000000000000000000nat,
            forall|k: int| 0 <= k < i ==> is_digit(#[trigger] s@[k]),
        decreases n - i,
    {
        let b = s[i];
        if b < 0x30 || b > 0x39 {
            assert(!is_digit(s@[i as int]));
            return None;
        }
        proof {
            assert(s@.take(i + 1).drop_last() =~= s@.take(i as int));
            lemma_pow10_mono(i as nat, 18);
            let d = (b - 0x30) as nat;
            assert(acc * 10 + d < pow10(i as nat) * 10) by (nonlinear_arith)
                requires (acc as nat) < pow10(i as nat), d <= 9;
            assert(pow10(i as nat) * 10 <= 10000000000000000000nat) by (nonlinear_arith)
                requires pow10(i as nat) <= 1000000000000000000nat;
        }
        acc = acc * 10 + (b - 0x30) as u64;
        i += 1;
    }
    assert(s@.take(n as int) =~= s@);
    Some(acc)
}

pub(crate) fn bytes_eq(a: &[u8], b: &[u8]) -> (r: bool)
    ensures r == (a@ == b@),
{
    if a.len() != b.len() {
        return false;
    }
    let mut i: usize = 0;
    while i < a.len()
        invariant
            a@.len() == b@.len(),
            i <= a@.len(),
            forall|k: int| 0 <= k < i ==> a@[k] == b@[k],
        decreases a@.len() - i,
    {
        if a[i] != b[i] {
            return false;
        }
        i += 1;
    }
    assert(a@ =~= b@);
    true
}

pub(crate) fn copy(s: &[u8]) -> (r: Vec<u8>)
    ensures r@ == s@,
{
    let mut r: Vec<u8> = Vec::new();
    let mut i: usize = 0;
    while i < s.len()
        invariant
            i <= s@.len(),
            r@ == s@.take(i as int),
        decreases s@.len() - i,
    {
        r.push(s[i]);
        i += 1;
        assert(r@ =~= s@.take(i as int));
    }
    assert(s@.take(s@.len() as int) =~= s@);
    r
}

fn method_bit_exec(m: &[u8]) -> (r: u16)
    ensures r == method_bit(m@),
{
    assert(seq![0x47u8, 0x45, 0x54] =~= [0x47u8, 0x45, 0x54]@);
    assert(seq![0x48u8, 0x45, 0x41, 0x44] =~= [0x48u8, 0x45, 0x41, 0x44]@);
    assert(seq![0x50u8, 0x4f, 0x53, 0x54] =~= [0x50u8, 0x4f, 0x53, 0x54]@);
    assert(seq![0x50u8, 0x55, 0x54] =~= [0x50u8, 0x55, 0x54]@);
    assert(seq![0x44u8, 0x45, 0x4c, 0x45, 0x54, 0x45] =~= [0x44u8, 0x45, 0x4c, 0x45, 0x54, 0x45]@);
    assert(seq![0x50u8, 0x41, 0x54, 0x43, 0x48] =~= [0x50u8, 0x41, 0x54, 0x43, 0x48]@);
    if bytes_eq(m, &[0x47u8, 0x45, 0x54]) { GET }
    else if bytes_eq(m, &[0x48u8, 0x45, 0x41, 0x44]) { HEAD }
    else if bytes_eq(m, &[0x50u8, 0x4f, 0x53, 0x54]) { POST }
    else if bytes_eq(m, &[0x50u8, 0x55, 0x54]) { PUT }
    else if bytes_eq(m, &[0x44u8, 0x45, 0x4c, 0x45, 0x54, 0x45]) { DELETE }
    else if bytes_eq(m, &[0x50u8, 0x41, 0x54, 0x43, 0x48]) { PATCH }
    else { 0 }
}

pub(crate) fn seg_exec(p: &Seg, s: &Vec<u8>) -> (r: Option<Arg>)
    ensures
        r is Some == seg_ok(*p, s@),
        r matches Some(a) ==> a@ == arg_of(*p, s@),
{
    match p {
        Seg::Lit(l) => if bytes_eq(l.as_slice(), s.as_slice()) { Some(Arg::Str(copy(s.as_slice()))) } else { None },
        Seg::U64 => match parse_u64_exec(s.as_slice()) {
            Some(n) => Some(Arg::U64(n)),
            None => None,
        },
        Seg::Str => Some(Arg::Str(copy(s.as_slice()))),
    }
}

fn match_exec(pat: &Vec<Seg>, segs: &Vec<Vec<u8>>) -> (r: Option<Args>)
    ensures
        r is Some == pat_match(pat@, views(segs@)),
        r matches Some(a) ==> a@ == args_of(pat@, views(segs@)),
{
    let ghost sv = views(segs@);
    if pat.len() != segs.len() {
        return None;
    }
    let mut v: Vec<Arg> = Vec::new();
    let mut i: usize = 0;
    while i < pat.len()
        invariant
            sv == views(segs@),
            pat@.len() == segs@.len(),
            i <= pat@.len(),
            v@.len() == i,
            forall|k: int| 0 <= k < i ==> seg_ok(pat@[k], sv[k]),
            forall|k: int| 0 <= k < i ==> (#[trigger] v@[k])@ == arg_of(pat@[k], sv[k]),
        decreases pat@.len() - i,
    {
        match seg_exec(&pat[i], &segs[i]) {
            Some(a) => v.push(a),
            None => {
                assert(!seg_ok(pat@[i as int], sv[i as int]));
                return None;
            },
        }
        i += 1;
    }
    let r = Args { v };
    assert(r@ =~= args_of(pat@, sv));
    Some(r)
}

fn split_target(t: &[u8]) -> (r: (&[u8], &[u8]))
    ensures r.0@ == target_path(t@), r.1@ == target_query(t@),
{
    let mut i: usize = 0;
    while i < t.len()
        invariant i <= t@.len(), find(t@, 0x3f, 0) == find(t@, 0x3f, i as int),
        decreases t@.len() - i,
    {
        if t[i] == 0x3f {
            return (slice_subrange(t, 0, i), slice_subrange(t, i + 1, t.len()));
        }
        i += 1;
    }
    (t, slice_subrange(t, 0, 0))
}

/// Exactly [`input_spec`].
fn input(r: &Route, q: &[u8], b: &[u8]) -> (x: Option<Vec<Arg>>)
    ensures
        x is Some == input_spec(*r, q@, b@) is Some,
        x matches Some(v) ==> v@.map_values(|a: Arg| a@) == input_spec(*r, q@, b@).unwrap(),
{
    let mut qa = match fields(&query_pairs_exec(q), &r.query, false) {
        None => return None,
        Some(v) => v,
    };
    if r.body.len() == 0 {
        return Some(qa);
    }
    let ps = match json_pairs_exec(b) {
        None => return None,
        Some(ps) => ps,
    };
    let mut ba = match fields(&ps, &r.body, true) {
        None => return None,
        Some(v) => v,
    };
    let ghost (q0, b0) = (qa@, ba@);
    qa.append(&mut ba);
    assert(qa@.map_values(|a: Arg| a@) =~= q0.map_values(|a: Arg| a@) + b0.map_values(|a: Arg| a@));
    Some(qa)
}

/// Exactly [`dispatch_spec`], where `allow(i, p, a)` is route `i`'s access
/// rule: plain Rust, verified or not. On `Gate(i, a)` the result is
/// `Call(i, a)` iff `allow` returned `true` on exactly `(i, p, a)`, else 403.
pub fn dispatch<F: Fn(usize, &Principal, &Args) -> bool>(
    t: &Vec<Route>, m: &[u8], target: &[u8], body: &[u8], who: Option<&Principal>, allow: F,
) -> (r: Outcome)
    requires forall|i: usize, p: &Principal, a: &Args| #[trigger] allow.requires((i, p, a)),
    ensures
        match dispatch_spec(t@, m@, target@, body@, who is Some) {
            OutV::Gate(i, a) => match r {
                Outcome::Call(j, x) => j == i && x@ == a && allow.ensures((i, who.unwrap(), &x), true),
                Outcome::Status(c) => c == 403 && exists|x: Args| x@ == a && #[trigger] allow.ensures((i, who.unwrap(), &x), false),
            },
            s => r@ == s,
        },
{
    let (path, query) = split_target(target);
    let segs = match resolve_exec(path) {
        None => return Outcome::Status(400),
        Some((v, _)) => v,
    };
    let ghost sv = views(segs@);
    let bit = method_bit_exec(m);
    let mut seen = false;
    let mut i: usize = 0;
    while i < t.len()
        invariant
            path@ == target_path(target@),
            query@ == target_query(target@),
            resolve(path@) == Some(sv),
            sv == views(segs@),
            bit == method_bit(m@),
            forall|i: usize, p: &Principal, a: &Args| #[trigger] allow.requires((i, p, a)),
            i <= t@.len(),
            first_hit(t@, sv, bit, 0) == first_hit(t@, sv, bit, i as int),
            seen == exists|j: int| 0 <= j < i && #[trigger] pat_match(t@[j].pattern@, sv),
        decreases t@.len() - i,
    {
        let r = &t[i];
        match match_exec(&r.pattern, &segs) {
            Some(a) => {
                if r.methods & bit != 0 {
                    assert(first_hit(t@, sv, bit, i as int) == Some(i as int));
                    if !r.public && who.is_none() {
                        return Outcome::Status(401);
                    }
                    let mut a = a;
                    match input(r, query, body) {
                        None => return Outcome::Status(400),
                        Some(mut x) => a.v.append(&mut x),
                    }
                    assert(a@ =~= args_of(r.pattern@, sv) + input_spec(*r, query@, body@).unwrap());
                    if r.public {
                        return Outcome::Call(i, a);
                    }
                    let p = who.unwrap();
                    return if allow(i, p, &a) { Outcome::Call(i, a) } else { Outcome::Status(403) };
                }
                seen = true;
            },
            None => {},
        }
        assert(first_hit(t@, sv, bit, i as int) == first_hit(t@, sv, bit, i + 1));
        i += 1;
    }
    if seen { Outcome::Status(405) } else { Outcome::Status(404) }
}

/// Exactly [`session_spec`]: the index of the session a
/// `Authorization` header value names.
pub fn session(s: &Vec<Session>, h: Option<&[u8]>) -> (r: Option<usize>)
    ensures
        r matches Some(i) ==> session_spec(s@, opt_view(h)) == Some(i as int),
        r is None ==> session_spec(s@, opt_view(h)) is None,
{
    let v = match h {
        None => return None,
        Some(v) => v,
    };
    let pre = [0x42u8, 0x65, 0x61, 0x72, 0x65, 0x72, 0x20];
    assert(seq![0x42u8, 0x65, 0x61, 0x72, 0x65, 0x72, 0x20] =~= pre@);
    if v.len() <= 7 || !bytes_eq(slice_subrange(v, 0, 7), &pre) {
        assert(v.len() <= 7 || v@.take(7) =~= v@.subrange(0, 7));
        return None;
    }
    assert(v@.take(7) =~= v@.subrange(0, 7));
    let tok = slice_subrange(v, 7, v.len());
    assert(tok@ =~= v@.skip(7));
    assert(bearer(opt_view(h)) == Some(tok@));
    let mut i: usize = 0;
    while i < s.len()
        invariant
            bearer(opt_view(h)) == Some(tok@),
            i <= s@.len(),
            find_session(s@, tok@, 0) == find_session(s@, tok@, i as int),
        decreases s@.len() - i,
    {
        if bytes_eq(s[i].token.as_slice(), tok) {
            return Some(i);
        }
        i += 1;
    }
    None
}

} // verus!

impl Args {
    /// The `u64` captured at pattern position `i`.
    pub fn u64_at(&self, i: usize) -> Option<u64> {
        match self.v.get(i) {
            Some(Arg::U64(n)) => Some(*n),
            _ => None,
        }
    }

    /// The segment at pattern position `i`, if it was not a `u64`.
    pub fn str_at(&self, i: usize) -> Option<&[u8]> {
        match self.v.get(i) {
            Some(Arg::Str(s)) => Some(s),
            _ => None,
        }
    }
}
