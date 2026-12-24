//! Upstream `SheetData` against the edited one: the same random calls on both,
//! comparing return values, panics, `Debug` text and encoded bytes after each.
//! Also runs what the proof takes on trust about std and derived code.
//! Usage: difftest [seeds] [calls per seed]

use std::borrow::Cow;
use std::panic::{catch_unwind, AssertUnwindSafe};

use edited::sheet_data::SheetData as New;
use edited::types::Cell as NewCell;
use upstream::expressions::token::Error;
use upstream::sheet_data::SheetData as Old;
use upstream::types::{ArrayKind, Cell, FormulaValue, SpillValue};

static LAST: std::sync::Mutex<String> = std::sync::Mutex::new(String::new());

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    fn below(&mut self, n: u64) -> u64 {
        self.next() % n
    }
    fn pick(&mut self, v: &[i32]) -> i32 {
        v[self.below(v.len() as u64) as usize]
    }
}

const ROWS: &[i32] = &[
    1, 1, 1, 1, 2, 2, 3, 4, 1023, 1023, 1024, 1024, 1025, 2047, 2048, 1048575, 1048576, 1048576,
    1048577, 0, -1, -1500, i32::MAX, i32::MIN,
];
const COLUMNS: &[i32] = &[
    1, 1, 2, 2, 3, 3, 4, 4, 5, 5, 6, 7, 8, 9, 10, 11, 12, 13, 0, -1, 16383, 16384, 16385, 20000,
    i32::MAX - 1, i32::MAX, i32::MIN,
];
const DELTAS: &[i32] = &[
    -30000, -16384, -1048576, -1024, -5, -2, -1, -1, 0, 1, 1, 2, 5, 1024, 16383, 30000, 1048576,
    i32::MAX, i32::MIN,
];

fn number(rng: &mut Rng) -> f64 {
    match rng.below(10) {
        0 => f64::NAN,
        1 => f64::from_bits(rng.next()),
        2 => -0.0,
        3 => 0.0,
        _ => rng.below(4) as f64,
    }
}

fn cell(rng: &mut Rng, mostly_numbers: bool) -> Cell {
    let s = if rng.below(4) == 0 { rng.below(3) as i32 } else { 0 };
    let kind = if rng.below(if mostly_numbers { 20 } else { 3 }) == 0 { rng.below(7) } else { 7 };
    match kind {
        0 => Cell::EmptyCell { s },
        1 => Cell::BooleanCell { v: rng.below(2) == 0, s },
        2 => Cell::ErrorCell { ei: Error::REF, s },
        3 => Cell::SharedString { si: rng.below(3) as i32, s },
        4 => Cell::CellFormula { f: 1, s, v: FormulaValue::Number(number(rng)) },
        5 => Cell::ArrayFormula {
            f: 1,
            s,
            r: (1, 2),
            kind: ArrayKind::Cse,
            v: FormulaValue::Text("t".into()),
        },
        6 => Cell::SpillCell { s, a: (1, 1), v: SpillValue::Number(number(rng)) },
        _ => Cell::NumberCell { v: number(rng), s },
    }
}

fn convert(c: &Cell) -> NewCell {
    bitcode::decode(&bitcode::encode(c)).unwrap()
}

/// A column, near the others of the row more often than not.
fn column(rng: &mut Rng) -> i32 {
    if rng.below(8) == 0 {
        rng.pick(COLUMNS)
    } else {
        1 + rng.below(14) as i32
    }
}

fn row(rng: &mut Rng) -> i32 {
    if rng.below(3) == 0 {
        rng.pick(ROWS)
    } else {
        1 + rng.below(4) as i32
    }
}

fn row_cells(rng: &mut Rng) -> Vec<(i32, Cell)> {
    let len = rng.below(22) as i32;
    let numbers = rng.below(3) > 0;
    let start = match rng.below(12) {
        0 => i32::MAX - (len - 1).max(0),
        1 => 16384 - len / 2,
        2 => i32::MIN,
        _ => 1 + rng.below(6) as i32,
    };
    let mut cells: Vec<(i32, Cell)> = (0..len)
        .map(|i| (start.wrapping_add(i), cell(rng, numbers)))
        .collect();
    match rng.below(5) {
        0 => {
            // unsorted, with columns given twice
            for _ in 0..4 {
                let c = column(rng);
                let v = cell(rng, numbers);
                let at = rng.below(cells.len() as u64 + 1) as usize;
                cells.insert(at, (c, v));
            }
        }
        1 => cells.reverse(),
        _ => {}
    }
    cells
}

/// Runs both and requires both to panic or both to give the same text.
/// `Ok(false)` if both panicked.
fn both(
    old: impl FnOnce() -> String,
    new: impl FnOnce() -> String,
    what: &str,
) -> bool {
    let a = catch_unwind(AssertUnwindSafe(old));
    let b = catch_unwind(AssertUnwindSafe(new));
    match (a, b) {
        (Ok(a), Ok(b)) => {
            assert_eq!(a, b, "return values differ: {what}");
            true
        }
        (Err(_), Err(_)) => false,
        (a, b) => panic!("panic differs: {what}: upstream {}, edited {}", a.is_err(), b.is_err()),
    }
}

macro_rules! text {
    ($cow:expr) => {
        $cow.map(|c| (matches!(c, Cow::Borrowed(_)), format!("{:?}", c), bitcode::encode(&*c)))
    };
}

macro_rules! listed {
    ($it:expr) => {
        $it.into_iter()
            .map(|(c, v)| (c, matches!(v, Cow::Borrowed(_)), format!("{:?}", v), bitcode::encode(&*v)))
            .collect::<Vec<_>>()
    };
}

fn bits(v: Option<&[f64]>) -> String {
    format!("{:?}", v.map(|v| v.iter().map(|x| x.to_bits()).collect::<Vec<_>>()))
}

/// `cell_eq` of the statement, written out; non-number cells by derived `==`.
fn cell_eq(a: &Cell, b: &Cell) -> bool {
    match (a, b) {
        (Cell::NumberCell { v: x, s }, Cell::NumberCell { v: y, s: t }) => {
            let (x, y) = (x.to_bits(), y.to_bits());
            let nan = |b: u64| (b & 0x7fff_ffff_ffff_ffff) > 0x7ff0_0000_0000_0000;
            let zero = |b: u64| b & 0x7fff_ffff_ffff_ffff == 0;
            s == t && !nan(x) && !nan(y) && (x == y || (zero(x) && zero(y)))
        }
        (Cell::NumberCell { .. }, _) | (_, Cell::NumberCell { .. }) => false,
        _ => std::mem::discriminant(a) == std::mem::discriminant(b) && a == b,
    }
}

#[derive(Default)]
struct Counts {
    calls: u64,
    panics: u64,
    equal: u64,
    unequal: u64,
    numbers_some: u64,
    permutes: u64,
    unsorted: u64,
}

fn run(seed: u64, calls: u64, n: &mut Counts) {
    let mut rng = Rng(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
    let rng = &mut rng;
    let (mut a, mut b) = (Old::new(), New::new());
    let (mut saved_a, mut saved_b) = (Old::default(), New::default());
    let mut log: Vec<String> = Vec::new();
    for step in 0..calls {
        n.calls += 1;
        let (r, c) = (row(rng), column(rng));
        let op = rng.below(27);
        let what = format!("seed {seed} step {step} op {op} row {r} column {c}");
        log.push(what.clone());
        let ok = match op {
            0..=4 => {
                let v = cell(rng, rng.0 % 2 == 0);
                let w = convert(&v);
                both(
                    || format!("{:?}", a.set_cell(r, c, v)),
                    || format!("{:?}", b.set_cell(r, c, w)),
                    &what,
                )
            }
            5 => both(|| format!("{:?}", text!(a.cell(r, c))), || format!("{:?}", text!(b.cell(r, c))), &what),
            6 => {
                let v = cell(rng, rng.0 % 2 == 0);
                let w = convert(&v);
                both(
                    || format!("{:?}", a.cell_mut(r, c).map(|p| std::mem::replace(p, v))),
                    || format!("{:?}", b.cell_mut(r, c).map(|p| std::mem::replace(p, w))),
                    &what,
                )
            }
            7 => both(|| format!("{:?}", a.remove_cell(r, c)), || format!("{:?}", b.remove_cell(r, c)), &what),
            8 => {
                if rng.below(3) == 0 {
                    both(|| format!("{:?}", a.remove_row(r)), || format!("{:?}", b.remove_row(r)), &what)
                } else {
                    true
                }
            }
            9 => both(|| format!("{:?}", a.is_empty()), || format!("{:?}", b.is_empty()), &what),
            10 => both(|| format!("{:?}", listed!(a.cells().map(|(r, c, v)| ((r, c), v)))),
                || format!("{:?}", listed!(b.cells().map(|(r, c, v)| ((r, c), v)))), &what),
            11 => both(|| format!("{:?}", a.rows()), || format!("{:?}", b.rows()), &what),
            12 => both(|| format!("{:?}", a.columns_in_row(r)), || format!("{:?}", b.columns_in_row(r)), &what),
            13 => both(|| format!("{:?}", listed!(a.cells_in_row(r))), || format!("{:?}", listed!(b.cells_in_row(r))), &what),
            14 => {
                let (x, y) = (column(rng), column(rng));
                both(
                    || format!("{:?}", listed!(a.cells_in_row_between(r, x, y))),
                    || format!("{:?}", listed!(b.cells_in_row_between(r, x, y))),
                    &what,
                )
            }
            15 | 16 => {
                let (x, y) = if rng.below(2) == 0 {
                    (column(rng), column(rng))
                } else {
                    // inside the row, or just past its ends
                    let columns = catch_unwind(AssertUnwindSafe(|| a.columns_in_row(r))).unwrap_or_default();
                    if columns.is_empty() {
                        (c, c)
                    } else {
                        let i = columns[rng.below(columns.len() as u64) as usize];
                        let j = columns[rng.below(columns.len() as u64) as usize];
                        let (i, j) = (i.min(j), i.max(j));
                        match rng.below(4) {
                            0 => (i, i.saturating_sub(1)),
                            _ => (i, j),
                        }
                    }
                };
                if matches!(catch_unwind(AssertUnwindSafe(|| a.numbers_in_row_between(r, x, y).is_some())), Ok(true)) {
                    n.numbers_some += 1;
                }
                both(|| bits(a.numbers_in_row_between(r, x, y)), || bits(b.numbers_in_row_between(r, x, y)), &what)
            }
            17 => {
                n.permutes += 1;
                let len = rng.below(6) as i32;
                let mut order: Vec<i32> = (0..len).collect();
                for i in (1..order.len()).rev() {
                    order.swap(i, rng.below(i as u64 + 1) as usize);
                }
                if rng.below(8) == 0 {
                    order.push(rng.pick(DELTAS) / 4);
                }
                let (x, y) = if rng.below(3) == 0 {
                    (column(rng), column(rng))
                } else {
                    (1 + rng.below(4) as i32, 3 + rng.below(12) as i32)
                };
                let first = row(rng);
                both(
                    || format!("{:?}", a.permute_rows(first, x, y, &order)),
                    || format!("{:?}", b.permute_rows(first, x, y, &order)),
                    &what,
                )
            }
            18 => {
                let d = if rng.below(2) == 0 { rng.pick(DELTAS) } else { rng.below(5) as i32 - 2 };
                let first = if rng.below(10) == 0 { rng.pick(ROWS) } else { row(rng) };
                both(
                    || format!("{:?}", a.displace_rows(first, d)),
                    || format!("{:?}", b.displace_rows(first, d)),
                    &what,
                )
            }
            19 => {
                let d = if rng.below(3) == 0 { rng.pick(DELTAS) } else { rng.below(7) as i32 - 3 };
                both(
                    || format!("{:?}", a.displace_columns(c, d)),
                    || format!("{:?}", b.displace_columns(c, d)),
                    &what,
                )
            }
            20..=23 => {
                let cells = row_cells(rng);
                let other: Vec<(i32, NewCell)> = cells.iter().map(|(c, v)| (*c, convert(v))).collect();
                // also how many items each takes from the iterator
                let (mut taken, mut taken_b) = (0, 0);
                let cells = cells.into_iter().inspect(|_| taken += 1);
                let other = other.into_iter().inspect(|_| taken_b += 1);
                let ok = both(|| format!("{:?}", a.set_row(r, cells)), || format!("{:?}", b.set_row(r, other)), &what);
                assert_eq!(taken, taken_b, "items taken differ: {what}");
                ok
            }
            24 => {
                if rng.below(2) == 0 {
                    saved_a = a.clone();
                    saved_b = b.clone();
                }
                let same = a.clone();
                let same_b = b.clone();
                for (x, y, x2, y2) in [(&a, &saved_a, &b, &saved_b), (&a, &same, &b, &same_b)] {
                    let got = catch_unwind(AssertUnwindSafe(|| x == y));
                    let got2 = catch_unwind(AssertUnwindSafe(|| x2 == y2));
                    match (got, got2) {
                        (Ok(p), Ok(q)) => {
                            assert_eq!(p, q, "eq differs: {what}");
                            // the statement's `sheet_eq`, from the public reads; a
                            // debug build panics reading past column `i32::MAX`
                            let model = catch_unwind(AssertUnwindSafe(|| {
                                x.rows() == y.rows()
                                    && x.rows().iter().all(|&r| x.columns_in_row(r) == y.columns_in_row(r))
                                    && x.cells().all(|(r, c, v)| cell_eq(&v, &y.cell(r, c).unwrap()))
                            }));
                            if let Ok(model) = model {
                                assert_eq!(p, model, "sheet_eq differs: {what}");
                            }
                            if p { n.equal += 1 } else { n.unequal += 1 }
                        }
                        (Err(_), Err(_)) => {}
                        _ => panic!("eq panic differs: {what}"),
                    }
                }
                true
            }
            25 => {
                // save and load
                let bytes = catch_unwind(AssertUnwindSafe(|| bitcode::encode(&a)));
                if let Ok(bytes) = bytes {
                    a = bitcode::decode(&bytes).unwrap();
                    b = bitcode::decode(&bytes).unwrap();
                }
                true
            }
            _ => {
                if rng.below(20) == 0 {
                    a = Old::new();
                    b = New::new();
                }
                true
            }
        };
        if !ok {
            // a half-done state is not covered: start again
            n.panics += 1;
            a = Old::new();
            b = New::new();
            continue;
        }
        let dump = format!("{:?}", a);
        assert_eq!(dump, format!("{:?}", b), "Debug differs after {what}\n{log:#?}");
        both(
            || format!("{:?}", bitcode::encode(&a)),
            || format!("{:?}", bitcode::encode(&b)),
            &what,
        );
        // The statement leaves out a `displace_columns` that moves a column past
        // the ends of `i32`: release wraps and leaves the row unsorted, where
        // the two binary searches may answer differently. Such a call is compared
        // above; then start again.
        let unsorted = op == 19
            && catch_unwind(AssertUnwindSafe(|| {
                a.rows().iter().any(|&r| a.columns_in_row(r).windows(2).any(|w| w[0] >= w[1]))
            }))
            .unwrap_or(true);
        if unsorted {
            n.unsorted += 1;
            a = Old::new();
            b = New::new();
        }
    }
}

fn trusted() {
    // `add_i32`, `sub_i32`, `add_u32` are `+` and `-` themselves: check the wrap
    // the specification states, against release arithmetic
    let wrap = |x: i64| {
        if x > i32::MAX as i64 { x - (1 << 32) } else if x < i32::MIN as i64 { x + (1 << 32) } else { x }
    };
    let mut rng = Rng(7);
    for _ in 0..100_000 {
        let (x, y) = (rng.next() as i32, rng.next() as i32);
        assert_eq!(x.wrapping_add(y) as i64, wrap(x as i64 + y as i64));
        assert_eq!(x.wrapping_sub(y) as i64, wrap(x as i64 - y as i64));
        let (x, y) = (x as u32, y as u32);
        assert_eq!(x.wrapping_add(y) as u64, (x as u64 + y as u64) % (1 << 32));
    }
    // derived `Clone` of `Cell` keeps it bit for bit
    for _ in 0..100_000 {
        let c = convert(&cell(&mut rng, false));
        assert_eq!(bitcode::encode(&c.clone()), bitcode::encode(&c));
        assert_eq!(format!("{:?}", c.clone()), format!("{c:?}"));
    }
    // derived `Default`: no chunks, no rows
    assert_eq!(format!("{:?}", New::default()), "SheetData { chunks: [], row_count: 0 }");
    // `into_boxed_slice` and `shrink_to_fit` keep the elements
    for len in 0..100 {
        let mut v: Vec<u64> = Vec::with_capacity(200);
        v.extend((0..len).map(|_| rng.next()));
        let w = v.clone();
        v.shrink_to_fit();
        assert_eq!(v, w);
        assert_eq!(&*v.into_boxed_slice(), &w[..]);
    }
    assert_eq!(std::mem::size_of::<Old>(), std::mem::size_of::<New>());
    println!("trusted std behaviour: ok");
}

fn main() {
    let mut args = std::env::args().skip(1).map(|a| a.parse::<u64>().unwrap());
    let seeds = args.next().unwrap_or(2000);
    let calls = args.next().unwrap_or(150);
    // most panics are wanted and caught: keep quiet, but keep the last one
    std::panic::set_hook(Box::new(|info| *LAST.lock().unwrap() = info.to_string()));
    trusted();
    let mut n = Counts::default();
    for seed in 0..seeds {
        if catch_unwind(AssertUnwindSafe(|| run(seed, calls, &mut n))).is_err() {
            eprintln!("seed {seed}: {}", LAST.lock().unwrap());
            std::process::exit(1);
        }
    }
    println!(
        "{seeds} seeds, {} calls, {} panicked in both, eq {} true {} false, {} numbers slices, {} permutes, {} rows left unsorted: no difference",
        n.calls, n.panics, n.equal, n.unequal, n.numbers_some, n.permutes, n.unsorted
    );
}
