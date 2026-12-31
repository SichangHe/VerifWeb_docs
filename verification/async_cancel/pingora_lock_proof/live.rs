//! Liveness: once the writer ends, every request that waits for it goes on, some day, without the
//! help of any clock. Any number of requests may wait, arrive and leave.
use vstd::prelude::*;

verus! {

/// Where the writer is, the request that fetches the page.
pub ghost enum Writer {
    Fetching,
    /// `LockCore::unlock` has stored the status; `add_permits(10)` comes next.
    StatusStored,
    /// `add_permits(10)` is done.
    Ended,
}

/// Where a waiting request is.
pub ghost enum Reader {
    /// Has not asked the semaphore for a permit yet.
    Start,
    /// Sleeps in the semaphore's line.
    InLine,
    /// The semaphore took it out of the line with a permit for it, and woke it.
    Woken,
    /// Its `acquire` returned; it gives the permit back right away.
    Passing,
    /// Goes on. Its permit is given back.
    Passed,
    /// It was cancelled while it waited, or a clock ran out.
    Left,
}

pub ghost struct Sys {
    pub writer: Writer,
    /// All requests that ever waited for this writer.
    pub readers: Map<int, Reader>,
    /// The semaphore: its free permits, and its line, the oldest first.
    pub free: nat,
    pub line: Seq<int>,
}

/// Who makes the next step.
pub ghost enum Who {
    /// The writer ends; whether and when is up to the outside world.
    End,
    /// The next step of `unlock`.
    Unlock,
    /// A new request comes to wait.
    Arrive(int),
    /// The request runs: it asks for a permit, or takes the one it was woken with.
    Run(int),
    /// The request finds the gate open before it asks, and goes on without a permit.
    WalkIn(int),
    /// The request gives its permit back.
    GiveBack(int),
    /// The request is cancelled, or its clock runs out.
    Leave(int),
}

pub open spec fn start(s: Sys) -> bool {
    s == Sys { writer: Writer::Fetching, readers: Map::empty(), free: 0, line: Seq::empty() }
}

pub open spec fn stands(s: Sys, r: int, at: Reader) -> bool {
    s.readers.dom().contains(r) && s.readers[r] == at
}

/// The semaphore gets one permit: the first in line gets it, or it stays free.
pub open spec fn add_one(s: Sys) -> Sys {
    if s.line.len() > 0 {
        Sys { readers: s.readers.insert(s.line[0], Reader::Woken), line: s.line.drop_first(), ..s }
    } else {
        Sys { free: s.free + 1, ..s }
    }
}

pub open spec fn add(s: Sys, n: nat) -> Sys
    decreases n,
{
    if n == 0 { s } else { add_one(add(s, (n - 1) as nat)) }
}

pub open spec fn set(s: Sys, r: int, at: Reader) -> Sys {
    Sys { readers: s.readers.insert(r, at), ..s }
}

pub open spec fn can(who: Who, s: Sys) -> bool {
    match who {
        Who::End => s.writer is Fetching,
        Who::Unlock => s.writer is StatusStored,
        Who::Arrive(r) => !s.readers.dom().contains(r),
        Who::Run(r) => stands(s, r, Reader::Start) || stands(s, r, Reader::Woken),
        Who::WalkIn(r) => stands(s, r, Reader::Start) && s.free > 0,
        Who::GiveBack(r) => stands(s, r, Reader::Passing),
        Who::Leave(r) => stands(s, r, Reader::Start) || stands(s, r, Reader::InLine) || stands(s, r, Reader::Woken),
    }
}

/// What the step makes of `s`.
pub open spec fn next(who: Who, s: Sys) -> Sys {
    match who {
        Who::End => Sys { writer: Writer::StatusStored, ..s },
        Who::Unlock => Sys { writer: Writer::Ended, ..add(s, 10) },
        Who::Arrive(r) => set(s, r, Reader::Start),
        Who::Run(r) => if s.readers[r] is Woken {
            set(s, r, Reader::Passing)
        } else if s.free > 0 {
            Sys { free: (s.free - 1) as nat, ..set(s, r, Reader::Passing) }
        } else {
            Sys { line: s.line.push(r), ..set(s, r, Reader::InLine) }
        },
        Who::WalkIn(r) => set(s, r, Reader::Passed),
        Who::GiveBack(r) => add_one(set(s, r, Reader::Passed)),
        Who::Leave(r) => if s.readers[r] is Woken {
            // `Acquire::drop` gives back the permit that this request never used
            add_one(set(s, r, Reader::Left))
        } else {
            Sys { line: s.line.filter(|x: int| x != r), ..set(s, r, Reader::Left) }
        },
    }
}

pub open spec fn step(who: Who, a: Sys, b: Sys) -> bool {
    can(who, a) && b == next(who, a)
}

/// A run: an endless sequence of steps, or of standing still.
pub open spec fn is_run(run: spec_fn(nat) -> Sys) -> bool {
    start(run(0)) && forall|i: nat| #[trigger] moves(run, i)
}

pub open spec fn moves(run: spec_fn(nat) -> Sys, i: nat) -> bool {
    run(i + 1) == run(i) || exists|who: Who| #[trigger] step(who, run(i), run(i + 1))
}

/// Whose work the assumption below is about.
pub open spec fn has_to(who: Who) -> bool {
    who is Unlock || who is Run || who is GiveBack
}

/// The assumption. Who has work that needs nobody else does it some day:
/// - the runtime runs every request that has arrived or was woken
/// - a function that has started goes on
/// Nothing is assumed of the others: no clock has to run, and nobody has to leave.
pub open spec fn nobody_is_stopped(run: spec_fn(nat) -> Sys) -> bool {
    forall|who: Who, i: nat|
        has_to(who) && #[trigger] can(who, run(i)) ==>
            exists|j: nat| #[trigger] acts(who, run, i, j)
}

/// `who` cannot act any more or acts, at `j`.
pub open spec fn acts(who: Who, run: spec_fn(nat) -> Sys, i: nat, j: nat) -> bool {
    j >= i && (step(who, run(j), run(j + 1)) || !can(who, run(j)))
}

/// The request does not wait any more.
pub open spec fn over(s: Sys, r: int) -> bool {
    stands(s, r, Reader::Passed) || stands(s, r, Reader::Left)
}

// ---- what always holds ----

/// This request has one of the permits.
pub open spec fn holds(s: Sys, r: int) -> bool {
    stands(s, r, Reader::Woken) || stands(s, r, Reader::Passing)
}

pub open spec fn holders(s: Sys) -> Set<int> {
    s.readers.dom().filter(|r: int| holds(s, r))
}

/// All but the number of permits.
pub open spec fn shape(s: Sys) -> bool {
    // the line holds exactly those who sleep in it, each once
    &&& s.line.no_duplicates()
    &&& forall|r: int| #[trigger] s.line.contains(r) <==> stands(s, r, Reader::InLine)
    // nobody sleeps while a permit is free
    &&& s.line.len() > 0 ==> s.free == 0
}

/// No permit is lost: all are free or with somebody who is awake.
pub open spec fn count(s: Sys) -> nat {
    s.free + holders(s).len()
}

pub open spec fn inv(s: Sys) -> bool {
    &&& shape(s)
    &&& count(s) == if s.writer is Ended { 10nat } else { 0nat }
    // nobody got through a closed gate
    &&& !(s.writer is Ended) ==> forall|r: int| !#[trigger] stands(s, r, Reader::Passed)
}

proof fn set_changes_holders(s: Sys, r: int, at: Reader)
    ensures
        holders(set(s, r, at)) == if at is Woken || at is Passing { holders(s).insert(r) } else { holders(s).remove(r) },
{
    assert(holders(set(s, r, at)) =~= if at is Woken || at is Passing { holders(s).insert(r) } else { holders(s).remove(r) });
}

proof fn add_one_is_fine(s: Sys)
    requires shape(s),
    ensures
        shape(add_one(s)),
        count(add_one(s)) == count(s) + 1,
        add_one(s).writer == s.writer,
{
    let t = add_one(s);
    if s.line.len() > 0 {
        let f = s.line[0];
        assert(s.line.contains(f));
        set_changes_holders(s, f, Reader::Woken);
        assert(holders(t) == holders(set(s, f, Reader::Woken)));
        assert(!holders(s).contains(f));
        assert forall|r: int| #[trigger] t.line.contains(r) <==> stands(t, r, Reader::InLine) by {
            assert(s.line.contains(r) <==> stands(s, r, Reader::InLine));
            if t.line.contains(r) {
                let k = choose|k: int| 0 <= k < t.line.len() && t.line[k] == r;
                assert(s.line[k + 1] == r);
            }
            if s.line.contains(r) && r != f {
                let k = choose|k: int| 0 <= k < s.line.len() && s.line[k] == r;
                assert(t.line[k - 1] == r);
            }
        }
    } else {
        assert(holders(t) == holders(s));
    }
}

proof fn add_is_fine(s: Sys, n: nat)
    requires shape(s),
    ensures
        shape(add(s, n)),
        count(add(s, n)) == count(s) + n,
        add(s, n).writer == s.writer,
    decreases n,
{
    if n > 0 {
        add_is_fine(s, (n - 1) as nat);
        add_one_is_fine(add(s, (n - 1) as nat));
    }
}

proof fn step_keeps_inv(who: Who, a: Sys, b: Sys)
    requires inv(a), step(who, a, b),
    ensures inv(b),
{
    if who is GiveBack {
        assert(holders(a).contains(who->GiveBack_0));
    }
    assert forall|r: int| !(b.writer is Ended) implies !#[trigger] stands(b, r, Reader::Passed) by {
        assert(!stands(a, r, Reader::Passed) || a.writer is Ended);
        add_is_fine(a, 10);
    }
    broadcast use vstd::seq_lib::group_seq_properties;
    match who {
        Who::End => { assert(holders(b) == holders(a)); },
        Who::Unlock => {
            add_is_fine(a, 10);
            assert(holders(b) == holders(add(a, 10)));
        },
        Who::Arrive(r) => {
            set_changes_holders(a, r, Reader::Start);
            assert(!a.line.contains(r)) by { assert(a.line.contains(r) <==> stands(a, r, Reader::InLine)); }
            assert forall|q: int| #[trigger] b.line.contains(q) <==> stands(b, q, Reader::InLine) by {
                assert(a.line.contains(q) <==> stands(a, q, Reader::InLine));
            }
        },
        Who::Run(r) => {
            assert(!a.line.contains(r)) by { assert(a.line.contains(r) <==> stands(a, r, Reader::InLine)); }
            set_changes_holders(a, r, b.readers[r]);
            assert(holders(b) == holders(set(a, r, b.readers[r])));
            assert forall|q: int| #[trigger] b.line.contains(q) <==> stands(b, q, Reader::InLine) by {
                assert(a.line.contains(q) <==> stands(a, q, Reader::InLine));
                if b.line != a.line {
                    assert(b.line[a.line.len() as int] == r);
                    if a.line.contains(q) {
                        let k = choose|k: int| 0 <= k < a.line.len() && a.line[k] == q;
                        assert(b.line[k] == q);
                    }
                }
            }
        },
        Who::WalkIn(r) => {
            set_changes_holders(a, r, Reader::Passed);
            assert forall|q: int| #[trigger] b.line.contains(q) <==> stands(b, q, Reader::InLine) by {
                assert(a.line.contains(q) <==> stands(a, q, Reader::InLine));
            }
        },
        Who::GiveBack(r) => { gives_up(a, r, Reader::Passed); },
        Who::Leave(r) => {
            if a.readers[r] is Woken {
                gives_up(a, r, Reader::Left);
            } else {
                set_changes_holders(a, r, Reader::Left);
                assert(holders(b) == holders(set(a, r, Reader::Left)));
                assert forall|q: int| #[trigger] b.line.contains(q) <==> stands(b, q, Reader::InLine) by {
                    assert(a.line.contains(q) <==> stands(a, q, Reader::InLine));
                    filter_has(a.line, r, q);
                }
                filter_keeps_order(a.line, r);
            }
        },
    }
}

/// `r` hands its permit on.
proof fn gives_up(a: Sys, r: int, at: Reader)
    requires inv(a), holds(a, r), at is Passed || at is Left,
    ensures inv(add_one(set(a, r, at))),
{
    let m = set(a, r, at);
    set_changes_holders(a, r, at);
    assert(holders(a).contains(r));
    assert forall|q: int| #[trigger] m.line.contains(q) <==> stands(m, q, Reader::InLine) by {
        assert(a.line.contains(q) <==> stands(a, q, Reader::InLine));
    }
    add_one_is_fine(m);
}

// ---- taking `r` out of a line ----

proof fn filter_has(s: Seq<int>, r: int, q: int)
    ensures s.filter(|x: int| x != r).contains(q) <==> s.contains(q) && q != r,
    decreases s.len(),
{
    reveal(Seq::filter);
    let f = |x: int| x != r;
    if s.len() > 0 {
        let p = s.drop_last();
        filter_has(p, r, q);
        assert(s =~= p.push(s.last()));
        assert(s.contains(q) <==> p.contains(q) || s.last() == q) by {
            if p.contains(q) { let k = choose|k: int| 0 <= k < p.len() && p[k] == q; assert(s[k] == q); }
            if s.contains(q) && s.last() != q { let k = choose|k: int| 0 <= k < s.len() && s[k] == q; assert(p[k] == q); }
        }
        let t = p.filter(f);
        if f(s.last()) {
            assert(s.filter(f) == t.push(s.last()));
            assert(t.push(s.last())[t.len() as int] == s.last());
            if t.contains(q) { let k = choose|k: int| 0 <= k < t.len() && t[k] == q; assert(t.push(s.last())[k] == q); }
            if t.push(s.last()).contains(q) && q != s.last() {
                let k = choose|k: int| 0 <= k < t.len() + 1 && t.push(s.last())[k] == q;
                assert(t[k] == q);
            }
        }
    }
}

/// Nobody moves back when `r` leaves the line.
proof fn filter_keeps_order(s: Seq<int>, r: int)
    requires s.no_duplicates(),
    ensures
        s.filter(|x: int| x != r).no_duplicates(),
        s.filter(|x: int| x != r).len() <= s.len(),
        forall|q: int| q != r && #[trigger] s.contains(q) ==> s.filter(|x: int| x != r).index_of(q) <= s.index_of(q),
    decreases s.len(),
{
    reveal(Seq::filter);
    let f = |x: int| x != r;
    if s.len() > 0 {
        let p = s.drop_last();
        let l = s.last();
        filter_keeps_order(p, r);
        let t = p.filter(f);
        filter_has(p, r, l);
        assert(!p.contains(l));
        let u = s.filter(f);
        assert(u.no_duplicates());
        assert forall|q: int| q != r && #[trigger] s.contains(q) implies u.index_of(q) <= s.index_of(q) by {
            let k = s.index_of(q);
            assert(s[k] == q);
            filter_has(s, r, q);
            let j = u.index_of(q);
            assert(0 <= j < u.len() && u[j] == q);
            if k < p.len() {
                assert(p[k] == q);
                assert(p.contains(q));
                assert(p.index_of(q) == k);
                filter_has(p, r, q);
                let i = t.index_of(q);
                assert(t[i] == q);
                assert(u[i] == q);
                assert(i == j);
            }
        }
    }
}

proof fn always_inv(run: spec_fn(nat) -> Sys, i: nat)
    requires is_run(run),
    ensures inv(run(i)),
    decreases i,
{
    if i > 0 {
        let p = (i - 1) as nat;
        always_inv(run, p);
        assert(moves(run, p));
        assert(run(p + 1) == run(i));
        if run(i) != run(p) {
            let who = choose|who: Who| #[trigger] step(who, run(p), run(p + 1));
            step_keeps_inv(who, run(p), run(i));
        }
    } else {
        assert(holders(run(0)) =~= Set::empty());
    }
}

// ---- moving up ----

pub open spec fn place(s: Sys, r: int) -> nat {
    s.line.index_of(r) as nat
}

/// The gate is open and `r` sleeps in the line.
pub open spec fn sleeps(s: Sys, r: int) -> bool {
    s.writer is Ended && stands(s, r, Reader::InLine)
}

/// `r` left the line or moved up in it.
pub open spec fn closer(a: Sys, b: Sys, r: int) -> bool {
    b.writer is Ended && (!sleeps(b, r) || place(b, r) < place(a, r))
}

/// `r` sleeps where it did or further up, and `h` has its permit still, at the same stage.
pub open spec fn waits_for(a: Sys, b: Sys, r: int, h: int) -> bool {
    &&& sleeps(b, r)
    &&& place(b, r) <= place(a, r)
    &&& holds(b, h)
    &&& b.readers[h] == a.readers[h]
}

/// `h` was woken in `a` and is passing in `b`.
pub open spec fn h_runs(a: Sys, b: Sys, r: int, h: int) -> bool {
    &&& sleeps(b, r)
    &&& place(b, r) <= place(a, r)
    &&& stands(a, h, Reader::Woken)
    &&& stands(b, h, Reader::Passing)
}

proof fn first_moves_up(s: Sys, r: int)
    requires shape(s), s.writer is Ended, stands(s, r, Reader::InLine),
    ensures closer(s, add_one(s), r),
{
    assert(s.line.contains(r));
    let t = add_one(s);
    add_one_is_fine(s);
    let k = s.line.index_of(r);
    assert(s.line[k] == r);
    if k > 0 {
        assert(t.line[k - 1] == r);
        assert(t.line.contains(r));
        let j = t.line.index_of(r);
        assert(t.line[j] == r);
        assert(j == k - 1);
    } else {
        assert(stands(t, r, Reader::Woken));
    }
}

/// While `r` sleeps and `h` has a permit, each step is one of 3 kinds: it does not matter to them,
/// it lets `h` run, or it moves `r` up.
proof fn one_step(who: Who, a: Sys, b: Sys, r: int, h: int)
    requires inv(a), step(who, a, b), sleeps(a, r), holds(a, h),
    ensures
        closer(a, b, r) || waits_for(a, b, r, h) || h_runs(a, b, r, h),
        who == Who::GiveBack(h) ==> closer(a, b, r),
{
    step_keeps_inv(who, a, b);
    assert(a.line.contains(r));
    match who {
        Who::GiveBack(q) => {
            gives_up_shape(a, q, Reader::Passed);
            first_moves_up(set(a, q, Reader::Passed), r);
            assert(closer(a, b, r));
        },
        Who::Leave(q) => {
            if a.readers[q] is Woken {
                gives_up_shape(a, q, Reader::Left);
                first_moves_up(set(a, q, Reader::Left), r);
                assert(closer(a, b, r));
            } else {
                filter_keeps_order(a.line, q);
                filter_has(a.line, q, r);
                assert(q != r ==> b.line.contains(r) && b.line[b.line.index_of(r)] == r);
                assert(closer(a, b, r) || waits_for(a, b, r, h));
            }
        },
        Who::Run(q) => {
            let k = a.line.index_of(r);
            assert(a.line[k] == r);
            assert(b.line[k] == r);
            assert(b.line.contains(r));
            let j = b.line.index_of(r);
            assert(b.line[j] == r);
            assert(j == k);
            assert(waits_for(a, b, r, h) || h_runs(a, b, r, h));
        },
        Who::Arrive(q) => { assert(waits_for(a, b, r, h)); },
        _ => {},
    }
}

proof fn gives_up_shape(a: Sys, q: int, at: Reader)
    requires shape(a), holds(a, q), at is Passed || at is Left,
    ensures shape(set(a, q, at)),
{
    let m = set(a, q, at);
    assert forall|x: int| #[trigger] m.line.contains(x) <==> stands(m, x, Reader::InLine) by {
        assert(a.line.contains(x) <==> stands(a, x, Reader::InLine));
    }
}

/// `r` moves up, or `h` runs, some time from `t` to `j`; or both are at `j` as they were at `t`.
proof fn walk(run: spec_fn(nat) -> Sys, t: nat, j: nat, r: int, h: int)
    requires is_run(run), t <= j, sleeps(run(t), r), holds(run(t), h),
    ensures
        waits_for(run(t), run(j), r, h)
        || (exists|k: nat| t <= k <= j && #[trigger] closer(run(t), run(k), r))
        || (exists|k: nat| t <= k <= j && #[trigger] h_runs(run(t), run(k), r, h)),
    decreases j - t,
{
    if t < j {
        let p = (j - 1) as nat;
        walk(run, t, p, r, h);
        if waits_for(run(t), run(p), r, h) {
            always_inv(run, p);
            assert(moves(run, p));
            assert(run(p + 1) == run(j));
            if run(j) != run(p) {
                let who = choose|who: Who| #[trigger] step(who, run(p), run(p + 1));
                one_step(who, run(p), run(j), r, h);
                if closer(run(p), run(j), r) {
                    assert(closer(run(t), run(j), r));
                } else if h_runs(run(p), run(j), r, h) {
                    assert(h_runs(run(t), run(j), r, h));
                }
            }
        }
    }
}

/// Whoever sleeps in the line moves up some day.
proof fn moves_up(run: spec_fn(nat) -> Sys, t: nat, r: int)
    requires is_run(run), nobody_is_stopped(run), sleeps(run(t), r),
    ensures exists|k: nat| k >= t && #[trigger] closer(run(t), run(k), r),
{
    let s = run(t);
    always_inv(run, t);
    assert(s.line.contains(r));
    // all 10 permits are with somebody who is awake
    assert(holders(s).len() == 10);
    let h = holders(s).choose();
    assert(holders(s).contains(h)) by { if !holders(s).contains(h) { assert(holders(s) =~= Set::empty()); } }
    if stands(s, h, Reader::Woken) {
        assert(can(Who::Run(h), run(t)));
        let j = choose|j: nat| #[trigger] acts(Who::Run(h), run, t, j);
        walk(run, t, j, r, h);
        if exists|k: nat| t <= k <= j && #[trigger] closer(s, run(k), r) {
        } else {
            let u = if waits_for(s, run(j), r, h) {
                always_inv(run, j);
                one_step(Who::Run(h), run(j), run(j + 1), r, h);
                assert(!closer(run(j), run(j + 1), r) || closer(s, run(j + 1), r));
                j + 1
            } else {
                choose|k: nat| t <= k <= j && #[trigger] h_runs(s, run(k), r, h)
            };
            if !closer(s, run(u), r) {
                assert(stands(run(u), h, Reader::Passing));
                passes_on(run, u, r, h);
                let k = choose|k: nat| k >= u && #[trigger] closer(run(u), run(k), r);
                assert(closer(s, run(k), r));
            }
        }
    } else {
        passes_on(run, t, r, h);
    }
}

proof fn passes_on(run: spec_fn(nat) -> Sys, t: nat, r: int, h: int)
    requires is_run(run), nobody_is_stopped(run), sleeps(run(t), r), stands(run(t), h, Reader::Passing),
    ensures exists|k: nat| k >= t && #[trigger] closer(run(t), run(k), r),
{
    assert(can(Who::GiveBack(h), run(t)));
    let j = choose|j: nat| #[trigger] acts(Who::GiveBack(h), run, t, j);
    walk(run, t, j, r, h);
    if waits_for(run(t), run(j), r, h) {
        always_inv(run, j);
        one_step(Who::GiveBack(h), run(j), run(j + 1), r, h);
        assert(closer(run(t), run(j + 1), r));
    }
}

// ---- the way of one request ----

/// How far `r` still has to go, at most, without its place in the line.
pub open spec fn stage(s: Sys, r: int) -> nat {
    match s.readers[r] {
        Reader::Start => 4,
        Reader::InLine => 3,
        Reader::Woken => 2,
        Reader::Passing => 1,
        _ => 0,
    }
}

/// The gate is open or about to be, and stays so; `r` never goes back a stage.
proof fn never_back(run: spec_fn(nat) -> Sys, t: nat, j: nat, r: int)
    requires is_run(run), t <= j, !(run(t).writer is Fetching), run(t).readers.dom().contains(r),
    ensures
        !(run(j).writer is Fetching),
        run(t).writer is Ended ==> run(j).writer is Ended,
        run(j).readers.dom().contains(r),
        stage(run(j), r) <= stage(run(t), r),
    decreases j - t,
{
    if t < j {
        let p = (j - 1) as nat;
        never_back(run, t, p, r);
        always_inv(run, p);
        assert(moves(run, p));
        assert(run(p + 1) == run(j));
        if run(j) != run(p) {
            let who = choose|who: Who| #[trigger] step(who, run(p), run(p + 1));
            add_only_wakes(run(p), 10, r);
            match who {
                Who::GiveBack(q) => { gives_up_shape(run(p), q, Reader::Passed); add_only_wakes(set(run(p), q, Reader::Passed), 1, r); add_1(set(run(p), q, Reader::Passed)); },
                Who::Leave(q) => if run(p).readers[q] is Woken { gives_up_shape(run(p), q, Reader::Left); add_only_wakes(set(run(p), q, Reader::Left), 1, r); add_1(set(run(p), q, Reader::Left)); },
                _ => {},
            }
        }
    }
}

proof fn add_1(s: Sys)
    ensures add(s, 1) == add_one(s),
{
    reveal_with_fuel(add, 2);
}

proof fn add_only_wakes(s: Sys, n: nat, r: int)
    requires shape(s), s.readers.dom().contains(r),
    ensures
        add(s, n).readers.dom().contains(r),
        stage(add(s, n), r) <= stage(s, r),
        add(s, n).writer == s.writer,
    decreases n,
{
    if n > 0 {
        let m = add(s, (n - 1) as nat);
        add_only_wakes(s, (n - 1) as nat, r);
        add_is_fine(s, (n - 1) as nat);
        if m.line.len() > 0 {
            assert(m.line.contains(m.line[0]));
        }
    }
}

proof fn goes_on_once_open(run: spec_fn(nat) -> Sys, t: nat, r: int)
    requires is_run(run), nobody_is_stopped(run), run(t).writer is Ended, run(t).readers.dom().contains(r),
    ensures exists|k: nat| k >= t && #[trigger] over(run(k), r),
    decreases stage(run(t), r), place(run(t), r),
{
    let s = run(t);
    let k = if sleeps(s, r) {
        moves_up(run, t, r);
        let k = choose|k: nat| k >= t && #[trigger] closer(s, run(k), r);
        never_back(run, t, k, r);
        k
    } else if over(s, r) {
        t
    } else {
        let who = if s.readers[r] is Passing { Who::GiveBack(r) } else { Who::Run(r) };
        assert(can(who, run(t)));
        let j = choose|j: nat| #[trigger] acts(who, run, t, j);
        never_back(run, t, j, r);
        if step(who, run(j), run(j + 1)) {
            never_back(run, t, j + 1, r);
            always_inv(run, j);
            if who is GiveBack {
                let m = set(run(j), r, Reader::Passed);
                gives_up_shape(run(j), r, Reader::Passed);
                add_only_wakes(m, 1, r);
                add_1(m);
            }
            j + 1
        } else {
            j
        }
    };
    if !over(run(k), r) {
        goes_on_once_open(run, k, r);
        let e = choose|e: nat| e >= k && #[trigger] over(run(e), r);
        assert(e >= t);
    } else {
        assert(k >= t);
    }
}

/// The theorem. Once the writer has ended, everybody who waits then, or comes later, goes on some day.
pub proof fn everybody_goes_on(run: spec_fn(nat) -> Sys, t: nat, r: int)
    requires
        is_run(run),
        nobody_is_stopped(run),
        !(run(t).writer is Fetching),
        run(t).readers.dom().contains(r),
    ensures exists|k: nat| k >= t && #[trigger] over(run(k), r),
{
    let u = if run(t).writer is Ended {
        t
    } else {
        assert(can(Who::Unlock, run(t)));
        let j = choose|j: nat| #[trigger] acts(Who::Unlock, run, t, j);
        never_back(run, t, j, r);
        never_back(run, t, j + 1, r);
        if step(Who::Unlock, run(j), run(j + 1)) { j + 1 } else { j }
    };
    never_back(run, t, u, r);
    goes_on_once_open(run, u, r);
    let e = choose|e: nat| e >= u && #[trigger] over(run(e), r);
    assert(e >= t);
}

/// So whoever is never cancelled gets through.
pub proof fn who_stays_passes(run: spec_fn(nat) -> Sys, t: nat, r: int)
    requires
        is_run(run),
        nobody_is_stopped(run),
        !(run(t).writer is Fetching),
        run(t).readers.dom().contains(r),
        never_leaves(run, r),
    ensures exists|k: nat| k >= t && stands(#[trigger] run(k), r, Reader::Passed),
{
    everybody_goes_on(run, t, r);
    let k = choose|k: nat| k >= t && #[trigger] over(run(k), r);
    not_thrown_out(run, k, r);
    assert(stands(run(k), r, Reader::Passed));
}

/// `r` is never cancelled, and its clock never runs out.
pub open spec fn never_leaves(run: spec_fn(nat) -> Sys, r: int) -> bool {
    forall|k: nat| !step(Who::Leave(r), #[trigger] run(k), run(k + 1))
}

/// Nobody else's step makes `r` leave.
proof fn not_thrown_out(run: spec_fn(nat) -> Sys, i: nat, r: int)
    requires is_run(run), never_leaves(run, r),
    ensures !stands(run(i), r, Reader::Left),
    decreases i,
{
    hide(step);
    if i > 0 {
        let p = (i - 1) as nat;
        not_thrown_out(run, p, r);
        assert(moves(run, p));
        assert(run(p + 1) == run(i));
        if run(i) != run(p) {
            let who = choose|who: Who| #[trigger] step(who, run(p), run(p + 1));
            assert(!step(Who::Leave(r), run(p), run(p + 1)));
            step_throws_nobody_out(who, run(p), run(p + 1), r);
        }
    }
}

proof fn step_throws_nobody_out(who: Who, a: Sys, b: Sys, r: int)
    requires step(who, a, b), who != Who::Leave(r), !stands(a, r, Reader::Left),
    ensures !stands(b, r, Reader::Left),
{
    hide(add);
    if who is Unlock {
        add_throws_nobody_out(a, 10, r);
    }
}

proof fn add_throws_nobody_out(s: Sys, n: nat, r: int)
    requires !stands(s, r, Reader::Left),
    ensures !stands(add(s, n), r, Reader::Left),
    decreases n,
{
    if n > 0 { add_throws_nobody_out(s, (n - 1) as nat, r); }
}

/// Safety: nobody gets a permit or passes before the writer has added the permits.
pub proof fn nobody_passes_early(run: spec_fn(nat) -> Sys, i: nat, r: int)
    requires is_run(run), !(run(i).writer is Ended),
    ensures !holds(run(i), r) && !stands(run(i), r, Reader::Passed),
{
    always_inv(run, i);
    if holds(run(i), r) {
        assert(holders(run(i)).contains(r));
    }
}

// ---- an example: the assumptions can hold, with somebody asleep when the writer ends ----

pub open spec fn example_step(i: nat) -> Who {
    if i == 0 { Who::Arrive(1) } else if i == 1 { Who::Run(1) } else if i == 2 { Who::End }
    else if i == 3 { Who::Unlock } else if i == 4 { Who::Run(1) } else { Who::GiveBack(1) }
}

pub open spec fn example(i: nat) -> Sys
    decreases i,
{
    if i == 0 {
        Sys { writer: Writer::Fetching, readers: Map::empty(), free: 0, line: Seq::empty() }
    } else if i <= 6 {
        next(example_step((i - 1) as nat), example((i - 1) as nat))
    } else {
        example((i - 1) as nat)
    }
}

pub proof fn example_is_a_run()
    ensures
        is_run(|i: nat| example(i)),
        nobody_is_stopped(|i: nat| example(i)),
        stands(example(3), 1, Reader::InLine) && example(3).writer is StatusStored,
        stands(example(6), 1, Reader::Passed),
{
    let run = |i: nat| example(i);
    let line = seq![1int];
    reveal_with_fuel(example, 8);
    let s2 = example(2);
    assert(s2.line =~= line);
    assert(s2.line.drop_first() =~= Seq::<int>::empty());
    let s3 = example(3);
    let woken = add_one(s3);
    assert(woken.readers[1] is Woken && woken.line.len() == 0 && woken.free == 0);
    example_adds(s3, 10);
    let s4 = example(4);
    assert(s4 == Sys { writer: Writer::Ended, ..add(s3, 10) });
    assert(can(Who::Run(1), s4));
    assert(can(Who::GiveBack(1), example(5)));
    assert forall|i: nat| #[trigger] moves(run, i) by {
        if i < 6 { assert(step(example_step(i), run(i), run(i + 1))); }
    }
    assert forall|who: Who, i: nat|
        has_to(who) && #[trigger] can(who, run(i)) implies
            exists|j: nat| #[trigger] acts(who, run, i, j) by {
        let j = if i < 6 { 6nat } else { i };
        example_ends(j);
        assert(acts(who, run, i, j));
    }
}

/// From step 6 on nobody has work.
proof fn example_ends(j: nat)
    requires j >= 6, stands(example(6), 1, Reader::Passed), example(6).writer is Ended,
        forall|r: int| example(6).readers.dom().contains(r) ==> r == 1,
    ensures example(j) == example(6),
    decreases j,
{
    if j > 6 { example_ends((j - 1) as nat); }
}

/// 1 sleeper: the first permit wakes it, the others stay free.
proof fn example_adds(s: Sys, n: nat)
    requires s.line =~= seq![1int], n >= 1, s.free == 0,
    ensures
        add(s, n) == (Sys { readers: s.readers.insert(1, Reader::Woken), line: Seq::empty(), free: (n - 1) as nat, ..s }),
    decreases n,
{
    reveal_with_fuel(add, 2);
    if n > 1 {
        example_adds(s, (n - 1) as nat);
    } else {
        assert(add_one(s).line =~= Seq::empty());
    }
}

} // verus!
