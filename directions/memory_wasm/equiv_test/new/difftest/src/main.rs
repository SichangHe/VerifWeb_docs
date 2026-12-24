//! Random calls on the public functions of SheetData, upstream (`old`) against patched (`new`).
//! Compares every return value and, after each call, the state: rows, cells, saved bytes and
//! `numbers_in_row_between` over probed ranges, and panic or not.
//! Usage: sheetdiff FIRST_SEED SEEDS STEPS

use std::panic::{catch_unwind, AssertUnwindSafe};

use new::sheet_data::SheetData as New;
use new::types::Cell as NCell;
use old::sheet_data::SheetData as Old;
use old::types::Cell as OCell;

const LAST_ROW: i32 = 1_048_576;
const LAST_COLUMN: i32 = 16_384;

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    fn n(&mut self, n: u64) -> u64 {
        self.next() % n
    }
    fn pick(&mut self, l: &[i32]) -> i32 {
        l[self.n(l.len() as u64) as usize]
    }
}

/// The places of one run: a few, so that calls meet each other.
struct Places {
    rows: Vec<i32>,
    columns: Vec<i32>,
}

fn places(r: &mut Rng) -> Places {
    let rows = [1, 2, 3, 1023, 1024, 1025, 2048, LAST_ROW - 1, LAST_ROW];
    let odd_rows = [0, -1, LAST_ROW + 1, i32::MIN, i32::MAX];
    let bases = [1, 1, 1, 5, -3, LAST_COLUMN - 3, LAST_COLUMN, LAST_COLUMN + 1, 20000, i32::MAX - 4, i32::MIN];
    let mut p = Places { rows: Vec::new(), columns: Vec::new() };
    for _ in 0..3 {
        let x = r.pick(&rows);
        p.rows.push(x);
    }
    if r.n(4) == 0 {
        let x = r.pick(&odd_rows);
        p.rows.push(x);
    }
    for _ in 0..1 + r.n(3) {
        let base = r.pick(&bases);
        for i in 0..5 {
            p.columns.push(base.saturating_add(i));
        }
    }
    p
}

fn row(r: &mut Rng, p: &Places) -> i32 {
    r.pick(&p.rows)
}
fn column(r: &mut Rng, p: &Places) -> i32 {
    r.pick(&p.columns)
}

fn cell(r: &mut Rng) -> OCell {
    let s = if r.n(4) == 0 { 1 + r.n(2) as i32 } else { 0 };
    match r.n(10) {
        0..=4 => {
            let v = match r.n(5) {
                0 => f64::NAN,
                1 => -0.0,
                2 => 0.0,
                3 => f64::from_bits(r.next()),
                _ => r.n(5) as f64,
            };
            OCell::NumberCell { v, s }
        }
        5 => OCell::BooleanCell { v: r.n(2) == 0, s },
        6 => OCell::EmptyCell { s },
        7 => OCell::SharedString { si: r.n(3) as i32, s },
        8 => OCell::ErrorCell { ei: old::expressions::token::Error::DIV, s },
        _ => OCell::CellFormula { f: r.n(3) as i32, s, v: old::types::FormulaValue::Number(r.n(3) as f64) },
    }
}

/// The same cell in the other crate, through its saved bytes.
fn conv(c: &OCell) -> NCell {
    bitcode::decode(&bitcode::encode(c)).expect("cell")
}
fn ob(c: &OCell) -> Vec<u8> {
    bitcode::encode(c)
}
fn nb(c: &NCell) -> Vec<u8> {
    bitcode::encode(c)
}

fn delta(r: &mut Rng) -> i32 {
    match r.n(12) {
        0 => r.pick(&[30000, -30000, LAST_COLUMN, -LAST_COLUMN, LAST_ROW, -LAST_ROW]),
        1 => r.pick(&[i32::MAX, i32::MIN, i32::MAX - 3, i32::MIN + 3]),
        2 => 0,
        3 => r.pick(&[1023, -1023, 1024, -1024]),
        _ => r.n(11) as i32 - 5,
    }
}

/// The inputs `allowed` leaves out for displace_columns.
fn columns_fit(old: &Old, first: i32, d: i32) -> bool {
    d == 0
        || (first.checked_add(d.min(0)).is_some()
            && old.rows().iter().all(|r| {
                old.columns_in_row(*r).iter().all(|c| *c < first || c.checked_add(d).is_some())
            }))
}

thread_local! {
    /// Where the latest panic was, if it was an arithmetic overflow.
    static OVERFLOW: std::cell::RefCell<Option<String>> = const { std::cell::RefCell::new(None) };
    static TALLY: std::cell::RefCell<std::collections::BTreeMap<String, u64>> = Default::default();
}

/// Upstream's debug build panics on overflow in places where STATEMENT.md asks
/// for the release result (rows of numbers ending at column i32::MAX,
/// `displace_rows`, `permute_rows`). The patched engine gives that result without
/// panicking. Counted by place, and printed at the end.
fn upstream_overflow() -> Option<String> {
    let place = OVERFLOW.with(|o| o.borrow().clone())?;
    if !(place.contains("up/base/src/sheet_data/")) {
        return None;
    }
    TALLY.with(|t| *t.borrow_mut().entry(place.clone()).or_insert(0) += 1);
    Some(place)
}

fn numbers(x: Option<&[f64]>) -> Option<Vec<u64>> {
    x.map(|v| v.iter().map(|f| f.to_bits()).collect())
}

fn compare(a: &Old, b: &New, p: &Places) -> Result<(), String> {
    macro_rules! eq {
        ($x:expr, $y:expr, $what:expr) => {
            let (x, y) = ($x, $y);
            if x != y {
                return Err(format!("{}: old {:?} new {:?}", $what, x, y));
            }
        };
    }
    eq!(a.is_empty(), b.is_empty(), "is_empty");
    eq!(a.rows(), b.rows(), "rows");
    eq!(
        a.cells().map(|(r, c, v)| (r, c, ob(&v))).collect::<Vec<_>>(),
        b.cells().map(|(r, c, v)| (r, c, nb(&v))).collect::<Vec<_>>(),
        "cells"
    );
    eq!(bitcode::encode(a), bitcode::encode(b), "saved bytes");
    for &r in &p.rows {
        eq!(a.columns_in_row(r), b.columns_in_row(r), format!("columns_in_row({r})"));
        eq!(
            a.cells_in_row(r).iter().map(|(c, v)| (*c, ob(v))).collect::<Vec<_>>(),
            b.cells_in_row(r).iter().map(|(c, v)| (*c, nb(v))).collect::<Vec<_>>(),
            format!("cells_in_row({r})")
        );
        let mut columns = a.columns_in_row(r);
        columns.extend(p.columns.iter().copied().take(4));
        columns.truncate(12);
        for &x in &columns {
            eq!(a.cell(r, x).map(|v| ob(&v)), b.cell(r, x).map(|v| nb(&v)), format!("cell({r},{x})"));
            for &y in &columns {
                eq!(
                    numbers(a.numbers_in_row_between(r, x, y)),
                    numbers(b.numbers_in_row_between(r, x, y)),
                    format!("numbers_in_row_between({r},{x},{y})")
                );
                eq!(
                    a.cells_in_row_between(r, x, y).map(|(c, v)| (c, ob(&v))).collect::<Vec<_>>(),
                    b.cells_in_row_between(r, x, y).map(|(c, v)| (c, nb(&v))).collect::<Vec<_>>(),
                    format!("cells_in_row_between({r},{x},{y})")
                );
            }
        }
    }
    Ok(())
}

/// One random call on both. Returns its description, and the two results as text.
fn call(r: &mut Rng, p: &Places, a: &mut Old, b: &mut New, log: &mut Vec<String>) -> Result<(), String> {
    macro_rules! both {
        ($what:expr, $x:expr, $y:expr) => {{
            log.push($what);
            let x = catch_unwind(AssertUnwindSafe(|| $x));
            let y = catch_unwind(AssertUnwindSafe(|| $y));
            match (x, y) {
                (Ok(x), Ok(y)) => {
                    if x != y {
                        return Err(format!("result: old {:?} new {:?}", x, y));
                    }
                }
                (Err(_), Err(_)) => return Err("both panic".to_string()),
                // A panic of upstream alone, in a debug build: see `upstream_overflow`.
                (Err(_), Ok(_)) if upstream_overflow().is_some() => return Err("upstream overflow".to_string()),
                (x, y) => return Err(format!("panic: old {} new {}", x.is_err(), y.is_err())),
            }
        }};
    }
    match r.n(24) {
        0..=7 => {
            let (i, j, v) = (row(r, p), column(r, p), cell(r));
            let w = conv(&v);
            both!(
                format!("set_cell({i},{j},{v:?})"),
                a.set_cell(i, j, v.clone()).map(|c| ob(&c)),
                b.set_cell(i, j, w.clone()).map(|c| nb(&c))
            );
        }
        8 => {
            // a run of numbers from left to right: a row of numbers
            let (i, j) = (row(r, p), column(r, p));
            for k in 0..1 + r.n(5) as i32 {
                let v = if r.n(6) == 0 { cell(r) } else { OCell::NumberCell { v: k as f64, s: (r.n(5) == 0) as i32 } };
                let w = conv(&v);
                let j = j.saturating_add(k);
                both!(
                    format!("set_cell({i},{j},{v:?})"),
                    a.set_cell(i, j, v.clone()).map(|c| ob(&c)),
                    b.set_cell(i, j, w.clone()).map(|c| nb(&c))
                );
            }
        }
        9..=10 => {
            let (i, j) = (row(r, p), column(r, p));
            both!(format!("remove_cell({i},{j})"), a.remove_cell(i, j).map(|c| ob(&c)), b.remove_cell(i, j).map(|c| nb(&c)));
        }
        11 => {
            let (i, j, v) = (row(r, p), column(r, p), cell(r));
            let w = conv(&v);
            let write = r.n(3) != 0;
            both!(
                format!("cell_mut({i},{j}) write={write} {v:?}"),
                a.cell_mut(i, j).map(|c| {
                    let before = ob(c);
                    if write {
                        *c = v.clone();
                    }
                    before
                }),
                b.cell_mut(i, j).map(|c| {
                    let before = nb(c);
                    if write {
                        *c = w.clone();
                    }
                    before
                })
            );
        }
        12 => {
            let i = row(r, p);
            both!(format!("remove_row({i})"), a.remove_row(i), b.remove_row(i));
        }
        13..=15 => {
            let i = row(r, p);
            let mut j = column(r, p);
            let mut l = Vec::new();
            let shuffled = r.n(3) == 0;
            for _ in 0..r.n(7) {
                let c = if shuffled { column(r, p) } else { j };
                let v = if r.n(3) == 0 { cell(r) } else { OCell::NumberCell { v: 1.0, s: (r.n(5) == 0) as i32 } };
                l.push((c, v));
                j = j.saturating_add(1 + (r.n(8) == 0) as i32);
            }
            // saturation can repeat a column: that is input too
            let m: Vec<(i32, NCell)> = l.iter().map(|(c, v)| (*c, conv(v))).collect();
            both!(format!("set_row({i},{l:?})"), a.set_row(i, l.clone()), b.set_row(i, m.clone()));
        }
        16..=18 => {
            let mut first = column(r, p).saturating_add(r.n(5) as i32 - 2);
            if r.n(10) == 0 {
                first = r.pick(&[i32::MIN, 0, LAST_COLUMN, LAST_COLUMN + 1, i32::MAX]);
            }
            let d = delta(r);
            if columns_fit(a, first, d) {
                both!(format!("displace_columns({first},{d})"), a.displace_columns(first, d), b.displace_columns(first, d));
            }
        }
        19 => {
            let first = row(r, p).saturating_add(r.n(5) as i32 - 2);
            let d = delta(r);
            both!(format!("displace_rows({first},{d})"), a.displace_rows(first, d), b.displace_rows(first, d));
        }
        20 => {
            let first = row(r, p);
            let n = r.n(4) as i32;
            let mut order: Vec<i32> = (0..n).collect();
            for i in (1..order.len()).rev() {
                order.swap(i, r.n(i as u64 + 1) as usize);
            }
            if n > 0 && r.n(5) == 0 {
                order[0] = r.pick(&[0, 1, -1, 1023, LAST_ROW]);
            }
            let (x, y) = (column(r, p), column(r, p));
            let (x, y) = if r.n(4) == 0 { (i32::MIN, i32::MAX) } else { (x.min(y), x.max(y)) };
            both!(
                format!("permute_rows({first},{x},{y},{order:?})"),
                a.permute_rows(first, x, y, &order),
                b.permute_rows(first, x, y, &order)
            );
        }
        21 => {
            both!("reload".to_string(), {
                *a = bitcode::decode(&bitcode::encode(a)).expect("old decodes");
            }, {
                *b = bitcode::decode(&bitcode::encode(b)).expect("new decodes");
            });
        }
        22 => {
            both!("clone".to_string(), {
                *a = a.clone();
            }, {
                *b = b.clone();
            });
        }
        _ => {
            let (ac, bc) = (a.clone(), b.clone());
            let i = row(r, p);
            let j = column(r, p);
            let v = cell(r);
            let w = conv(&v);
            both!(
                format!("eq after set_cell({i},{j},{v:?}) / self"),
                {
                    let mut c = ac.clone();
                    let same = c == *a;
                    c.set_cell(i, j, v.clone());
                    (same, c == *a, *a == c)
                },
                {
                    let mut c = bc.clone();
                    let same = c == *b;
                    c.set_cell(i, j, w.clone());
                    (same, c == *b, *b == c)
                }
            );
        }
    }
    Ok(())
}

fn main() {
    let args: Vec<u64> = std::env::args().skip(1).map(|a| a.parse().expect("number")).collect();
    let (first, seeds, steps) = (args[0], args[1], args[2]);
    std::panic::set_hook(Box::new(|info| {
        let overflow = info.to_string().contains("overflow");
        let place = info.location().map(|l| format!("{}:{}", l.file(), l.line()));
        OVERFLOW.with(|o| *o.borrow_mut() = if overflow { place } else { None });
    }));
    let mut calls = 0u64;
    let mut both_panic = 0u64;
    let mut failures = 0;
    for seed in first..first + seeds {
        let mut r = Rng(seed.wrapping_mul(0x9E3779B97F4A7C15) | 1);
        let p = places(&mut r);
        let (mut a, mut b) = (Old::new(), New::new());
        let mut log = Vec::new();
        for _ in 0..steps {
            calls += 1;
            let mut result = call(&mut r, &p, &mut a, &mut b, &mut log);
            if result.is_ok() {
                result = match catch_unwind(AssertUnwindSafe(|| compare(&a, &b, &p))) {
                    Ok(x) => x,
                    // A read panicked. It must panic in both.
                    Err(_) => {
                        let o = catch_unwind(AssertUnwindSafe(|| {
                            a.cells().count();
                        }));
                        let n = catch_unwind(AssertUnwindSafe(|| {
                            b.cells().count();
                        }));
                        if o.is_err() && n.is_err() {
                            Err("both panic".to_string())
                        } else if o.is_err() && upstream_overflow().is_some() {
                            Err("upstream overflow".to_string())
                        } else {
                            Err(format!("panic while reading: old {} new {}", o.is_err(), n.is_err()))
                        }
                    }
                };
            }
            match result {
                Ok(()) => {}
                Err(e) if e == "both panic" || e == "upstream overflow" => {
                    both_panic += (e == "both panic") as u64;
                    (a, b) = (Old::new(), New::new());
                    log.clear();
                }
                Err(e) => {
                    let e: String = e.chars().take(600).collect();
                    let tail = log.len().saturating_sub(8);
                    println!("seed {seed}: {e}\n  calls (last 8 of {}): {:#?}", log.len(), &log[tail..]);
                    failures += 1;
                    break;
                }
            }
        }
        if failures >= 3 {
            break;
        }
    }
    TALLY.with(|t| {
        for (place, n) in t.borrow().iter() {
            let place = place.rsplit("up/").next().unwrap_or(place);
            println!("upstream alone panicked {n} times at {place} (debug overflow)");
        }
    });
    println!("{calls} calls, {both_panic} panics in both, {failures} seeds with a difference");
    std::process::exit((failures > 0) as i32);
}
