// Five descriptions that must be rejected. Each has the three obligations of statement.rs:
// covers (no input is dropped), unique, exists. verify.sh expects exactly the failures marked FAILS.
use vstd::prelude::*;

#[path = "statement.rs"]
mod statement;
use statement::*;

verus! {

// 1. requires false: every other proof becomes empty
mod requires_false {
    use super::*;
    pub open spec fn allowed_(s: Sheet, call: Call) -> bool { false }
    proof fn covers(s: Sheet, call: Call)
        requires allowed(s, call),
        ensures allowed_(s, call), // FAILS
    {}
}

// 2. result left open: `rows` may come in any order, with repeats
mod open_result {
    use super::*;
    pub open spec fn ok_(s: Sheet, call: Call, t: Sheet, ret: Ret) -> bool {
        match call {
            Call::Rows => t == s && ret is Ints && forall|r: int|
                #[trigger] ret->Ints_0.contains(r) <==> s.rows.contains_key(r),
            _ => ok(s, call, t, ret),
        }
    }
    proof fn unique(s: Sheet, call: Call, t1: Sheet, r1: Ret, t2: Sheet, r2: Ret)
        requires allowed(s, call), ok_(s, call, t1, r1), ok_(s, call, t2, r2),
        ensures t1 == t2 && r1 == r2, // FAILS
    {}
}

// 3. state left open: set_cell only promises the cell it wrote
mod open_state {
    use super::*;
    pub open spec fn ok_(s: Sheet, call: Call, t: Sheet, ret: Ret) -> bool {
        match call {
            Call::SetCell { r, c, v } => ret == step(s, call).1
                && (in_sheet(r as int) ==> get(t, r as int, c as int) == Some(v)),
            _ => ok(s, call, t, ret),
        }
    }
    proof fn unique(s: Sheet, call: Call, t1: Sheet, r1: Ret, t2: Sheet, r2: Ret)
        requires allowed(s, call), ok_(s, call, t1, r1), ok_(s, call, t2, r2),
        ensures t1 == t2 && r1 == r2, // FAILS
    {}
}

// 4. nothing can meet it: remove_cell returns the cell and also keeps it
//    (uniqueness holds emptily here; existence is what rejects it)
mod impossible {
    use super::*;
    pub open spec fn ok_(s: Sheet, call: Call, t: Sheet, ret: Ret) -> bool {
        match call {
            Call::RemoveCell { r, c } => ok(s, call, t, ret)
                && get(t, r as int, c as int) == get(s, r as int, c as int),
            _ => ok(s, call, t, ret),
        }
    }
    proof fn exists_(s: Sheet, call: Call)
        requires allowed(s, call),
        ensures exists|t: Sheet, ret: Ret| #[trigger] ok_(s, call, t, ret), // FAILS
    {}
}

// 5. numbers only up to PartialEq: 0.0 and -0.0 both pass
mod numbers_up_to_eq {
    use super::*;
    pub open spec fn ok_(s: Sheet, call: Call, t: Sheet, ret: Ret) -> bool {
        match call {
            Call::Cell { r, c } => t == s && ret is Cell && match (ret->Cell_0, get(s, r as int, c as int)) {
                (Some(a), Some(b)) => cell_eq(a, b),
                (None, None) => true,
                _ => false,
            },
            _ => ok(s, call, t, ret),
        }
    }
    proof fn unique(s: Sheet, call: Call, t1: Sheet, r1: Ret, t2: Sheet, r2: Ret)
        requires allowed(s, call), ok_(s, call, t1, r1), ok_(s, call, t2, r2),
        ensures t1 == t2 && r1 == r2, // FAILS
    {}
}

fn main() {}

} // verus!
