// The statement: what upstream SheetData (IronCalc 58279a3b) does, call by call. See STATEMENT.md.
// Nothing here is about the code yet. No assume, admit or external_body.
use vstd::prelude::*;

verus! {

pub const LAST_ROW: i32 = 1_048_576;
pub const LAST_COLUMN: i32 = 16_384;
pub const CHUNK_ROWS: i32 = 1024;

// A `Cell`, exactly (numbers bit for bit). `Other` stands for every non-number cell value.
pub enum Cell { Num { bits: u64, s: i32 }, Other { id: int } }
// `numbers`: Some(base style) iff upstream holds the row as `Row::Numbers`.
pub struct Row { pub cells: Map<int, Cell>, pub numbers: Option<i32> }
// `chunks`: the length of the chunk vector (visible in saved bytes).
pub struct Sheet { pub rows: Map<int, Row>, pub chunks: int }

pub open spec fn in_sheet(r: int) -> bool { 1 <= r <= LAST_ROW }
pub open spec fn is_i32(x: int) -> bool { i32::MIN <= x <= i32::MAX }
// release-build i32 addition; for sums of two i32
pub open spec fn wrap(x: int) -> int {
    if x > i32::MAX { x - 0x1_0000_0000 } else if x < i32::MIN { x + 0x1_0000_0000 } else { x }
}
pub open spec fn min0(d: int) -> int { if d < 0 { d } else { 0 } }

// the keys of `m` in [lo, hi), ascending, with their values
pub open spec fn list<V>(m: Map<int, V>, lo: int, hi: int) -> Seq<(int, V)>
    decreases hi - lo
{
    if lo >= hi { Seq::empty() }
    else if m.contains_key(lo) { seq![(lo, m[lo])] + list(m, lo + 1, hi) }
    else { list(m, lo + 1, hi) }
}
pub open spec fn cols(m: Map<int, Cell>) -> Seq<(int, Cell)> { list(m, i32::MIN as int, i32::MAX + 1) }
pub open spec fn row_list(s: Sheet) -> Seq<(int, Row)> { list(s.rows, 1, LAST_ROW + 1) }

// ---- the form of a row: Row::from_cells, insert, remove, get_mut ----
// the majority vote of from_cells: (style, lead) after the first n cells
pub open spec fn vote(l: Seq<(int, Cell)>, n: int) -> (i32, int)
    decreases n
{
    if n <= 0 { (0i32, 0int) } else {
        let (style, lead) = vote(l, n - 1);
        let s = l[n - 1].1->s;
        let style2 = if lead == 0 { s } else { style };
        (style2, lead + if s == style2 { 1int } else { -1int })
    }
}
pub open spec fn form_of(m: Map<int, Cell>) -> Option<i32> {
    let l = cols(m);
    if l.len() > 0 && (forall|i: int| 0 <= i < l.len() ==> (#[trigger] l[i]).1 is Num && l[i].0 == l[0].0 + i)
    { Some(vote(l, l.len() as int).0) } else { None }
}
pub open spec fn empty_row() -> Row { Row { cells: Map::empty(), numbers: None } }

pub open spec fn row_insert(row: Row, c: int, v: Cell) -> Row {
    let cells = row.cells.insert(c, v);
    let numbers = match (row.numbers, v) {
        (Some(base), Cell::Num { bits, s }) =>
            if row.cells.contains_key(c) {
                if s == row.cells[c]->s { Some(base) } else { None }
            } else if s == base && c == cols(row.cells).last().0 + 1 { Some(base) } else { None },
        (None, Cell::Num { bits, s }) => if cols(row.cells).len() == 0 { Some(s) } else { None },
        _ => None,
    };
    Row { cells, numbers }
}
// for a column that has a cell
pub open spec fn row_remove(row: Row, c: int) -> Row {
    let numbers = match row.numbers {
        Some(base) => if c == cols(row.cells).last().0 && row.cells[c]->s == base { Some(base) } else { None },
        None => None,
    };
    Row { cells: row.cells.remove(c), numbers }
}

// ---- SheetData ----
pub open spec fn empty_sheet() -> Sheet { Sheet { rows: Map::empty(), chunks: 0 } }
pub open spec fn grown(n: int, r: int) -> int {
    if n > r / (CHUNK_ROWS as int) { n } else { r / (CHUNK_ROWS as int) + 1 }
}
pub open spec fn has_cell(s: Sheet, r: int, c: int) -> bool {
    s.rows.contains_key(r) && s.rows[r].cells.contains_key(c)
}
pub open spec fn get(s: Sheet, r: int, c: int) -> Option<Cell> {
    if has_cell(s, r, c) { Some(s.rows[r].cells[c]) } else { None }
}
pub open spec fn set_cell(s: Sheet, r: int, c: int, v: Cell) -> Sheet {
    if !in_sheet(r) { s } else {
        let row = if s.rows.contains_key(r) { s.rows[r] } else { empty_row() };
        Sheet { rows: s.rows.insert(r, row_insert(row, c, v)), chunks: grown(s.chunks, r) }
    }
}
pub open spec fn remove_cell(s: Sheet, r: int, c: int) -> Sheet {
    if !has_cell(s, r, c) { s } else {
        let row = row_remove(s.rows[r], c);
        Sheet { rows: if cols(row.cells).len() == 0 { s.rows.remove(r) } else { s.rows.insert(r, row) }, ..s }
    }
}
// cell_mut: `w` is what the caller leaves behind in the reference
pub open spec fn write_mut(s: Sheet, r: int, c: int, w: Cell) -> Sheet {
    if !has_cell(s, r, c) { s } else {
        Sheet { rows: s.rows.insert(r, Row { cells: s.rows[r].cells.insert(c, w), numbers: None }), ..s }
    }
}
// set_row: later entries win
pub open spec fn last_wins(l: Seq<(int, Cell)>) -> Map<int, Cell>
    decreases l.len()
{
    if l.len() == 0 { Map::empty() } else { last_wins(l.drop_last()).insert(l.last().0, l.last().1) }
}
pub open spec fn set_row(s: Sheet, r: int, l: Seq<(int, Cell)>) -> Sheet {
    if !in_sheet(r) { s } else {
        let m = last_wins(l);
        Sheet { rows: s.rows.insert(r, Row { cells: m, numbers: form_of(m) }), chunks: grown(s.chunks, r) }
    }
}
pub open spec fn cells_between(s: Sheet, r: int, a: int, b: int) -> Seq<(int, Cell)> {
    if s.rows.contains_key(r) { list(s.rows[r].cells, a, b + 1) } else { Seq::empty() }
}
pub open spec fn numbers_between(s: Sheet, r: int, a: int, b: int) -> Option<Seq<u64>> {
    if s.rows.contains_key(r) && s.rows[r].numbers is Some && has_cell(s, r, a) && has_cell(s, r, b) && a <= b + 1 {
        Some(cells_between(s, r, a, b).map_values(|p: (int, Cell)| p.1->bits))
    } else { None }
}

// permute_rows, first pass: take the cells of each source row, in `order`
pub open spec fn remove_all(s: Sheet, r: int, l: Seq<(int, Cell)>) -> Sheet
    decreases l.len()
{
    if l.len() == 0 { s } else { remove_all(remove_cell(s, r, l[0].0), r, l.drop_first()) }
}
pub open spec fn take_all(s: Sheet, first_row: int, a: int, b: int, order: Seq<i32>, got: Seq<Seq<(int, Cell)>>)
    -> (Sheet, Seq<Seq<(int, Cell)>>)
    decreases order.len()
{
    if order.len() == 0 { (s, got) } else {
        let r = wrap(first_row + order[0]);
        let l = cells_between(s, r, a, b);
        take_all(remove_all(s, r, l), first_row, a, b, order.drop_first(), got.push(l))
    }
}
// second pass: put them at first_row, first_row + 1, ...
pub open spec fn put_cells(s: Sheet, r: int, l: Seq<(int, Cell)>) -> Sheet
    decreases l.len()
{
    if l.len() == 0 { s } else { put_cells(set_cell(s, r, l[0].0, l[0].1), r, l.drop_first()) }
}
pub open spec fn put_all(s: Sheet, first_row: int, i: int, got: Seq<Seq<(int, Cell)>>) -> Sheet
    decreases got.len()
{
    if got.len() == 0 { s } else {
        put_all(put_cells(s, wrap(first_row + i), got[0]), first_row, i + 1, got.drop_first())
    }
}
pub open spec fn permute(s: Sheet, first_row: int, a: int, b: int, order: Seq<i32>) -> Sheet {
    let (t, got) = take_all(s, first_row, a, b, order, Seq::empty());
    put_all(t, first_row, 0, got)
}

pub open spec fn move_rows(s: Sheet, l: Seq<(int, Row)>, first: int, d: int) -> Sheet
    decreases l.len()
{
    if l.len() == 0 { Sheet { rows: Map::empty(), chunks: s.chunks } } else {
        let out = move_rows(s, l.drop_last(), first, d);
        let (r, row) = l.last();
        if r < wrap(first + min0(d)) { Sheet { rows: out.rows.insert(r, row), ..out } }
        else if (d < 0 && r < first) || !in_sheet(r + d) { out }
        else { Sheet { rows: out.rows.insert(r + d, row), chunks: grown(out.chunks, r + d) } }
    }
}
pub open spec fn displace_rows(s: Sheet, first: int, d: int) -> Sheet {
    if d == 0 { s } else { move_rows(s, row_list(s), first, d) }
}

// displace_cells of row.rs, on a list of cells
pub open spec fn moved(l: Seq<(int, Cell)>, first: int, d: int) -> Map<int, Cell>
    decreases l.len()
{
    if l.len() == 0 { Map::empty() } else {
        let out = moved(l.drop_last(), first, d);
        let (c, v) = l.last();
        let c2 = if c >= first { c + d } else { c };
        if (wrap(first + min0(d)) <= c < first) || c2 > LAST_COLUMN { out } else { out.insert(c2, v) }
    }
}
pub open spec fn displace_row(row: Row, first: int, d: int) -> Row {
    let l = cols(row.cells);
    let rebuilt = moved(l, first, d);
    match row.numbers {
        None => Row { cells: rebuilt, numbers: None },
        Some(base) =>
            if l.last().0 < wrap(first + min0(d)) { row }  // even beyond LAST_COLUMN
            else if l[0].0 >= first && l.last().0 + d <= LAST_COLUMN { Row { cells: rebuilt, numbers: Some(base) } }
            else { Row { cells: rebuilt, numbers: form_of(rebuilt) } },
    }
}
pub open spec fn displace_each(s: Sheet, l: Seq<(int, Row)>, first: int, d: int) -> Map<int, Row>
    decreases l.len()
{
    if l.len() == 0 { Map::empty() } else {
        let out = displace_each(s, l.drop_last(), first, d);
        let (r, row) = l.last();
        let new = displace_row(row, first, d);
        if cols(row.cells).len() > 0 && cols(new.cells).len() == 0 { out } else { out.insert(r, new) }
    }
}
pub open spec fn displace_columns(s: Sheet, first: int, d: int) -> Sheet {
    if d == 0 { s } else { Sheet { rows: displace_each(s, row_list(s), first, d), ..s } }
}
// no column arithmetic leaves i32 (otherwise: debug panic; release may unsort a row)
pub open spec fn columns_fit(s: Sheet, first: int, d: int) -> bool {
    d == 0 || (is_i32(first + min0(d))
        && forall|r: int, c: int| #[trigger] has_cell(s, r, c) && c >= first ==> is_i32(c + d))
}

// ---- equality, saving ----
pub uninterp spec fn other_eq(a: int, b: int) -> bool;  // derived PartialEq on non-number cells
pub open spec fn is_nan(b: u64) -> bool { (b & 0x7fff_ffff_ffff_ffffu64) > 0x7ff0_0000_0000_0000u64 }
pub open spec fn cell_eq(a: Cell, b: Cell) -> bool {
    match (a, b) {
        (Cell::Num { bits: x, s }, Cell::Num { bits: y, s: t }) => s == t && !is_nan(x) && !is_nan(y)
            && (x == y || ((x & 0x7fff_ffff_ffff_ffffu64) == 0 && (y & 0x7fff_ffff_ffff_ffffu64) == 0)),
        (Cell::Other { id: x }, Cell::Other { id: y }) => other_eq(x, y),
        _ => false,
    }
}
pub open spec fn sheet_eq(a: Sheet, b: Sheet) -> bool {
    &&& a.rows.dom() =~= b.rows.dom()
    &&& forall|r: int| #[trigger] a.rows.contains_key(r) ==> a.rows[r].cells.dom() =~= b.rows[r].cells.dom()
    &&& forall|r: int, c: int| #[trigger] has_cell(a, r, c) ==> cell_eq(a.rows[r].cells[c], b.rows[r].cells[c])
}
// decode(encode(s)): rows are rebuilt with from_cells, so forms are recomputed
pub open spec fn reloaded(s: Sheet) -> Sheet {
    Sheet { rows: s.rows.map_values(|row: Row| Row { numbers: form_of(row.cells), ..row }), ..s }
}

// ---- one call, one result ----
pub enum Call {
    New, Default,
    Cell { r: i32, c: i32 }, CellMut { r: i32, c: i32, w: Cell },
    SetCell { r: i32, c: i32, v: Cell }, RemoveCell { r: i32, c: i32 },
    IsEmpty, Cells, Rows, ColumnsInRow { r: i32 }, CellsInRow { r: i32 },
    CellsInRowBetween { r: i32, a: i32, b: i32 }, NumbersInRowBetween { r: i32, a: i32, b: i32 },
    RemoveRow { r: i32 }, PermuteRows { first: i32, a: i32, b: i32, order: Seq<i32> },
    DisplaceRows { first: i32, d: i32 }, DisplaceColumns { first: i32, d: i32 },
    SetRow { r: i32, l: Seq<(int, self::Cell)> },
    Clone, Eq { other: Sheet }, Saved, Reload,
}
pub enum Ret {
    Unit,
    Sheet(self::Sheet),
    Cell(Option<self::Cell>),
    Bool(bool),
    All(Seq<(int, int, self::Cell)>),
    Ints(Seq<int>),
    InRow(Seq<(int, self::Cell)>),
    Numbers(Option<Seq<u64>>),
    // what the saved bytes are a function of
    Saved { chunks: int, rows: Map<int, Seq<(int, self::Cell)>> },
}

pub open spec fn all_cells(l: Seq<(int, Row)>) -> Seq<(int, int, Cell)>
    decreases l.len()
{
    if l.len() == 0 { Seq::empty() } else {
        let (r, row) = l.last();
        all_cells(l.drop_last()) + cols(row.cells).map_values(|p: (int, Cell)| (r, p.0, p.1))
    }
}

// Inputs covered. Every argument value is allowed except as said here.
pub open spec fn allowed(s: Sheet, call: Call) -> bool {
    match call {
        Call::DisplaceColumns { first, d } => columns_fit(s, first as int, d as int),
        Call::SetRow { r, l } => forall|i: int| 0 <= i < l.len() ==> is_i32(#[trigger] l[i].0),
        _ => true,
    }
}

pub open spec fn step(s: Sheet, call: Call) -> (Sheet, Ret) {
    match call {
        Call::New | Call::Default => (s, Ret::Sheet(empty_sheet())),
        Call::Cell { r, c } => (s, Ret::Cell(get(s, r as int, c as int))),
        Call::CellMut { r, c, w } => (write_mut(s, r as int, c as int, w), Ret::Cell(get(s, r as int, c as int))),
        Call::SetCell { r, c, v } =>
            (set_cell(s, r as int, c as int, v), Ret::Cell(get(s, r as int, c as int))),
        Call::RemoveCell { r, c } => (remove_cell(s, r as int, c as int), Ret::Cell(get(s, r as int, c as int))),
        Call::IsEmpty => (s, Ret::Bool(row_list(s).len() == 0)),
        Call::Cells => (s, Ret::All(all_cells(row_list(s)))),
        Call::Rows => (s, Ret::Ints(row_list(s).map_values(|p: (int, Row)| p.0))),
        Call::ColumnsInRow { r } => (s, Ret::Ints(
            cells_between(s, r as int, i32::MIN as int, i32::MAX as int).map_values(|p: (int, self::Cell)| p.0))),
        Call::CellsInRow { r } =>
            (s, Ret::InRow(cells_between(s, r as int, i32::MIN as int, i32::MAX as int))),
        Call::CellsInRowBetween { r, a, b } => (s, Ret::InRow(cells_between(s, r as int, a as int, b as int))),
        Call::NumbersInRowBetween { r, a, b } =>
            (s, Ret::Numbers(numbers_between(s, r as int, a as int, b as int))),
        Call::RemoveRow { r } => (Sheet { rows: s.rows.remove(r as int), ..s }, Ret::Unit),
        Call::PermuteRows { first, a, b, order } =>
            (permute(s, first as int, a as int, b as int, order), Ret::Unit),
        Call::DisplaceRows { first, d } => (displace_rows(s, first as int, d as int), Ret::Unit),
        Call::DisplaceColumns { first, d } => (displace_columns(s, first as int, d as int), Ret::Unit),
        Call::SetRow { r, l } => (set_row(s, r as int, l), Ret::Unit),
        Call::Clone => (s, Ret::Sheet(s)),
        Call::Eq { other } => (s, Ret::Bool(sheet_eq(s, other))),
        Call::Saved => (s, Ret::Saved { chunks: s.chunks, rows: s.rows.map_values(|row: Row| cols(row.cells)) }),
        Call::Reload => (s, Ret::Sheet(reloaded(s))),
    }
}

// THE STATEMENT: from state `s`, `call` may end in state `t` returning `ret`.
pub open spec fn ok(s: Sheet, call: Call, t: Sheet, ret: Ret) -> bool {
    (t, ret) == step(s, call)
}

proof fn results_are_unique(s: Sheet, call: Call, t1: Sheet, r1: Ret, t2: Sheet, r2: Ret)
    requires allowed(s, call), ok(s, call, t1, r1), ok(s, call, t2, r2),
    ensures t1 == t2, r1 == r2,
{
}

proof fn a_result_exists(s: Sheet, call: Call)
    requires allowed(s, call),
    ensures exists|t: Sheet, ret: Ret| #[trigger] ok(s, call, t, ret),
{
    assert(ok(s, call, step(s, call).0, step(s, call).1));
}

// The only inputs left out are those in `allowed`: guard against narrowing it.
proof fn nothing_else_is_excluded(s: Sheet, call: Call)
    requires !(call is DisplaceColumns), !(call is SetRow),
    ensures allowed(s, call),
{
}

fn main() {}

} // verus!
