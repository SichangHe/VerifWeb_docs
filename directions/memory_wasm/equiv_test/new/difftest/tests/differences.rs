//! Differences 1, 2 and 3 of STATEMENT.md, each as the same calls on upstream
//! (`old`) and on the patched engine (`new`). All three fail on patches 1-6 and
//! pass with `change.patch`. Run in a debug build (difference 3 is a debug panic).

use new::sheet_data::SheetData as New;
use new::types::Cell as NCell;
use old::sheet_data::SheetData as Old;
use old::types::Cell as OCell;

const OB: OCell = OCell::BooleanCell { v: true, s: 0 };
const NB: NCell = NCell::BooleanCell { v: true, s: 0 };
const ON: OCell = OCell::NumberCell { v: 1.0, s: 0 };
const NN: NCell = NCell::NumberCell { v: 1.0, s: 0 };

fn state_old(s: &Old) -> (Vec<i32>, Vec<u8>) {
    (s.rows(), bitcode::encode(s))
}
fn state_new(s: &New) -> (Vec<i32>, Vec<u8>) {
    (s.rows(), bitcode::encode(s))
}

#[test]
fn difference_1_a_far_cell_is_dropped() {
    let (mut a, mut b) = (Old::new(), New::new());
    a.set_cell(1, 20000, OB);
    b.set_cell(1, 20000, NB);
    a.displace_columns(30000, 1);
    b.displace_columns(30000, 1);
    assert_eq!(a.rows(), Vec::<i32>::new());
    assert_eq!(state_new(&b), state_old(&a));
    assert!(b.cell(1, 20000).is_none());
}

#[test]
fn difference_2_a_cell_row_never_becomes_numbers_by_moving() {
    let (mut a, mut b) = (Old::new(), New::new());
    a.set_cell(1, 1, ON);
    a.set_cell(1, 2, OB);
    b.set_cell(1, 1, NN);
    b.set_cell(1, 2, NB);
    a.displace_columns(3, -1);
    b.displace_columns(3, -1);
    assert_eq!(a.numbers_in_row_between(1, 1, 1), None);
    assert_eq!(b.numbers_in_row_between(1, 1, 1), None);
    assert_eq!(state_new(&b), state_old(&a));
}

#[test]
fn difference_3_no_new_panic_at_the_last_i32_column() {
    let (mut a, mut b) = (Old::new(), New::new());
    a.set_cell(1, i32::MAX, OB);
    b.set_cell(1, i32::MAX, NB);
    a.displace_columns(1, -1);
    b.displace_columns(1, -1);
    assert_eq!(state_new(&b), state_old(&a));
}
