//! Drives the original engine (`orig`) and the patched one (`new`) with the same random operations and compares
//! the whole model after each step. `difftest FIRST_SEED N_SEEDS N_STEPS`.
use std::panic::{catch_unwind, AssertUnwindSafe};

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e3779b97f4a7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d049bb133111eb);
        z ^ (z >> 31)
    }
    fn below(&mut self, n: i32) -> i32 {
        (self.next() % n as u64) as i32
    }
    fn pick<'a>(&mut self, of: &[&'a str]) -> &'a str {
        of[self.below(of.len() as i32) as usize]
    }
}

#[derive(Debug, Clone, Copy)]
struct Rect {
    sheet: u32,
    row: i32,
    column: i32,
    width: i32,
    height: i32,
}

#[derive(Debug, Clone)]
enum Op {
    Input(u32, i32, i32, String),
    Array(u32, i32, i32, i32, i32, String),
    Paste(Rect, String),
    ClearContents(Rect),
    ClearAll(Rect),
    ClearFormatting(Rect),
    Style(Rect, &'static str, &'static str),
    Undo,
    Redo,
    InsertRows(u32, i32, i32),
    InsertColumns(u32, i32, i32),
    DeleteRows(u32, i32, i32),
    DeleteColumns(u32, i32, i32),
    MoveRows(u32, i32, i32, i32),
    MoveColumns(u32, i32, i32, i32),
    NewSheet,
    DeleteSheet(u32),
    RenameSheet(u32, String),
    DuplicateSheet(u32),
    MoveSheet(u32, u32),
    ColumnWidth(u32, i32, f64),
    RowHeight(u32, i32, f64),
    Merge(Rect),
    Unmerge(Rect),
    FillRows(Rect, i32),
    FillColumns(Rect, i32),
    CopyPaste(Rect, i32, i32, bool),
    Frozen(u32, i32),
    Reload,
}

fn value(r: &mut Rng) -> String {
    let cell = |r: &mut Rng| format!("{}{}", r.pick(&["A", "B", "C", "D", "E"]), 1 + r.below(12));
    match r.below(10) {
        0 => r.below(1000).to_string(),
        1 => format!("{}.{}", r.below(100), r.below(100)),
        2 | 3 => r.pick(&["apple", "pear pie", "x", "héllo ü", "'123", "'=A1", " ", "a\"b", "item"]).into(),
        4 => r.pick(&["TRUE", "false", "#N/A", "#DIV/0!", "12%", "$5", "2026-12-23", "-0", "1e308", "1,234"]).into(),
        5 => r.pick(&["", "www.example.com", "https://a.example/b", "a@b.example"]).into(),
        6 => format!("={}+{}", cell(r), cell(r)),
        7 => format!("=SUM({}:{})", cell(r), cell(r)),
        8 => r.pick(&["=1/0", "=SEQUENCE(3,2)", "={1,2;3,4}", "=A1:B2", "=Sheet1!A1", "=COUNTA(A1:E20)", "=CONCATENATE(B1,C2)"]).into(),
        _ => format!("item {}-{} text", r.below(50), r.below(10)),
    }
}

fn row(r: &mut Rng) -> i32 {
    match r.below(20) {
        0 => 1022 + r.below(6),
        1 => 1_048_570 + r.below(7),
        _ => 1 + r.below(20),
    }
}

fn column(r: &mut Rng) -> i32 {
    if r.below(30) == 0 {
        16380 + r.below(5)
    } else {
        1 + r.below(10)
    }
}

fn rect(r: &mut Rng, sheets: u32) -> Rect {
    Rect { sheet: r.below(sheets as i32) as u32, row: row(r), column: column(r), width: 1 + r.below(5), height: 1 + r.below(6) }
}

fn op(r: &mut Rng, sheets: u32) -> Op {
    let s = r.below(sheets as i32) as u32;
    match r.below(48) {
        0..=8 => Op::Input(s, row(r), column(r), value(r)),
        9..=15 => {
            let (h, w) = (1 + r.below(8), 1 + r.below(6));
            let mut lines = Vec::new();
            for _ in 0..h {
                // Sometimes a ragged record, which the engine's CSV reader skips.
                let w = if r.below(12) == 0 { 1 + r.below(6) } else { w };
                lines.push((0..w).map(|_| value(r)).collect::<Vec<_>>().join("\t"));
            }
            Op::Paste(rect(r, sheets), lines.join("\n"))
        }
        16..=20 => Op::Undo,
        21..=23 => Op::Redo,
        24 => Op::InsertRows(s, row(r), 1 + r.below(3)),
        25 => Op::InsertColumns(s, column(r), 1 + r.below(3)),
        26 => Op::DeleteRows(s, row(r), 1 + r.below(3)),
        27 => Op::DeleteColumns(s, column(r), 1 + r.below(3)),
        28 => Op::MoveRows(s, row(r), 1 + r.below(3), r.below(7) - 3),
        29 => Op::MoveColumns(s, column(r), 1 + r.below(3), r.below(7) - 3),
        30 => Op::NewSheet,
        31 => Op::DeleteSheet(s),
        32 => Op::RenameSheet(s, r.pick(&["Data", "Other", "Sheet1", "Sheet2", "a b"]).into()),
        33 => Op::DuplicateSheet(s),
        34 => Op::MoveSheet(s, r.below(sheets as i32) as u32),
        35 => Op::ColumnWidth(s, column(r), 30.0 + r.below(200) as f64),
        36 => Op::RowHeight(s, row(r), 20.0 + r.below(60) as f64),
        37 => Op::ClearContents(rect(r, sheets)),
        38 => Op::ClearAll(rect(r, sheets)),
        39 => Op::ClearFormatting(rect(r, sheets)),
        40 => {
            let (path, v) = [("font.b", "true"), ("num_fmt", "0.00"), ("fill.color", "#FF0000"), ("alignment.wrap_text", "true")][r.below(4) as usize];
            Op::Style(rect(r, sheets), path, v)
        }
        41 => Op::Merge(rect(r, sheets)),
        42 => Op::Unmerge(rect(r, sheets)),
        // Fill targets stay near the source: a fill to a far row writes a million cells.
        43 => {
            let a = rect(r, sheets);
            Op::FillRows(a, a.row + r.below(20) - 6)
        }
        44 => {
            let a = rect(r, sheets);
            Op::FillColumns(a, a.column + r.below(14) - 4)
        }
        45 => Op::CopyPaste(rect(r, sheets), row(r), column(r), r.below(3) == 0),
        46 => Op::Array(s, row(r), column(r), 1 + r.below(3), 1 + r.below(3), r.pick(&["=A1:B2*2", "=SEQUENCE(2,2)", "={1,2}"]).into()),
        _ => {
            if r.below(3) == 0 {
                Op::Reload
            } else {
                Op::Frozen(s, r.below(4))
            }
        }
    }
}

macro_rules! driver {
    ($module:ident, $krate:ident) => {
        mod $module {
            use super::{Op, Rect};
            use $krate::expressions::types::Area;
            use $krate::{ClipboardData, UserModel};

            pub type Model = UserModel<'static>;

            pub fn new_model() -> Model {
                UserModel::new_empty("book", "en", "UTC", "en").expect("empty workbook")
            }

            fn area(r: &Rect) -> Area {
                Area { sheet: r.sheet, row: r.row, column: r.column, width: r.width, height: r.height }
            }

            fn copy_paste(m: &mut Model, r: &Rect, row: i32, column: i32, cut: bool) -> Result<(), String> {
                m.set_selected_sheet(r.sheet)?;
                m.set_selected_cell(r.row, r.column)?;
                m.set_selected_range(r.row, r.column, r.row + r.height - 1, r.column + r.width - 1)?;
                let c = serde_json::to_value(m.copy_to_clipboard()?).map_err(|e| e.to_string())?;
                let data: ClipboardData = serde_json::from_value(c["data"].clone()).map_err(|e| e.to_string())?;
                let range: (i32, i32, i32, i32) = serde_json::from_value(c["range"].clone()).map_err(|e| e.to_string())?;
                m.set_selected_cell(row, column)?;
                m.paste_from_clipboard(r.sheet, range, &data, cut)
            }

            pub fn apply(m: &mut Model, op: &Op) -> Result<(), String> {
                match op {
                    Op::Input(s, r, c, v) => m.set_user_input(*s, *r, *c, v),
                    Op::Array(s, r, c, w, h, f) => m.set_user_array_formula(*s, *r, *c, *w, *h, f),
                    Op::Paste(r, text) => m.paste_csv_string(&area(r), text),
                    Op::ClearContents(r) => m.range_clear_contents(&area(r)),
                    Op::ClearAll(r) => m.range_clear_all(&area(r)),
                    Op::ClearFormatting(r) => m.range_clear_formatting(&area(r)),
                    Op::Style(r, p, v) => m.update_range_style(&area(r), p, v),
                    Op::Undo => m.undo(),
                    Op::Redo => m.redo(),
                    Op::InsertRows(s, r, n) => m.insert_rows(*s, *r, *n),
                    Op::InsertColumns(s, c, n) => m.insert_columns(*s, *c, *n),
                    Op::DeleteRows(s, r, n) => m.delete_rows(*s, *r, *n),
                    Op::DeleteColumns(s, c, n) => m.delete_columns(*s, *c, *n),
                    Op::MoveRows(s, r, n, d) => m.move_rows_action(*s, *r, *n, *d),
                    Op::MoveColumns(s, c, n, d) => m.move_columns_action(*s, *c, *n, *d),
                    Op::NewSheet => m.new_sheet(),
                    Op::DeleteSheet(s) => m.delete_sheet(*s),
                    Op::RenameSheet(s, n) => m.rename_sheet(*s, n),
                    Op::DuplicateSheet(s) => m.duplicate_sheet(*s),
                    Op::MoveSheet(a, b) => m.move_sheet(*a, *b),
                    Op::ColumnWidth(s, c, w) => m.set_columns_width(*s, *c, *c, *w),
                    Op::RowHeight(s, r, h) => m.set_rows_height(*s, *r, *r, *h),
                    Op::Merge(r) => m.merge_cells(&area(r)),
                    Op::Unmerge(r) => m.unmerge_cells(&area(r)),
                    Op::FillRows(r, to) => m.auto_fill_rows(&area(r), *to),
                    Op::FillColumns(r, to) => m.auto_fill_columns(&area(r), *to),
                    Op::CopyPaste(r, row, column, cut) => copy_paste(m, r, *row, *column, *cut),
                    Op::Frozen(s, n) => m.set_frozen_rows_count(*s, *n),
                    Op::Reload => {
                        *m = UserModel::from_bytes(Box::leak(m.to_bytes().into_boxed_slice()), "en")?;
                        Ok(())
                    }
                }
            }

            /// Everything a user of the model can tell besides the workbook.
            pub fn around(m: &Model) -> String {
                let v = m.get_selected_view();
                format!("{} {} {} {:?} {} {}", v.sheet, v.row, v.column, v.range, m.can_undo(), m.can_redo())
            }
        }
    };
}
driver!(a, orig);
driver!(b, new);

use orig::types::Workbook;

/// The workbook as the original engine reads what either engine saves.
fn workbook(bytes: &[u8]) -> Workbook {
    bitcode::decode(bytes).expect("a saved workbook")
}

struct Tally {
    ops: u64,
    errors: u64,
    panics: u64,
    queues: u64,
}

fn run(seed: u64, steps: usize, tally: &mut Tally) -> Result<(), String> {
    let mut r = Rng(seed);
    let (mut m, mut n) = (a::new_model(), b::new_model());
    // Even seeds keep the send queue and compare it; odd ones run as the app does.
    let queued = seed % 2 == 0;
    if !queued {
        n.disable_send_queue();
    }
    let (mut peer_m, mut peer_n) = (a::new_model(), a::new_model());
    let mut peers_live = queued;
    for step in 0..steps {
        let sheets = m.get_worksheets_properties().len() as u32;
        let o = op(&mut r, sheets);
        let fail = |what: &str| format!("seed {seed} step {step} {o:?}: {what}");
        let x = catch_unwind(AssertUnwindSafe(|| a::apply(&mut m, &o)));
        let y = catch_unwind(AssertUnwindSafe(|| b::apply(&mut n, &o)));
        tally.ops += 1;
        match (x, y) {
            (Ok(x), Ok(y)) => {
                if x != y {
                    return Err(fail(&format!("results {x:?} / {y:?}")));
                }
                tally.errors += x.is_err() as u64;
            }
            (Err(_), Err(_)) => {
                tally.panics += 1;
                eprintln!("both panic: {}", fail(""));
                return Ok(());
            }
            _ => return Err(fail("one panics")),
        }
        if a::around(&m) != b::around(&n) {
            return Err(fail(&format!("view {} / {}", a::around(&m), b::around(&n))));
        }
        if workbook(&m.to_bytes()) != workbook(&n.to_bytes()) {
            return Err(fail("workbooks differ"));
        }
        if matches!(o, Op::Reload) {
            // A reload starts a new history and queue; the peers no longer match.
            peers_live = false;
            if !queued {
                n.disable_send_queue();
            }
        }
        if queued && (r.below(8) == 0 || step + 1 == steps) {
            let (p, q) = (m.flush_send_queue(), n.flush_send_queue());
            // Saved rows and columns are in `HashMap`s, so equal queues need not have equal bytes.
            if p.len() != q.len() {
                return Err(fail(&format!("queue lengths {} / {}", p.len(), q.len())));
            }
            if peers_live {
                let x = catch_unwind(AssertUnwindSafe(|| peer_m.apply_external_diffs(&p)));
                let y = catch_unwind(AssertUnwindSafe(|| peer_n.apply_external_diffs(&q)));
                match (x, y) {
                    (Ok(x), Ok(y)) if x == y && workbook(&peer_m.to_bytes()) == workbook(&peer_n.to_bytes()) => tally.queues += 1,
                    (Err(_), Err(_)) => peers_live = false,
                    _ => return Err(fail("peers that applied the queues differ")),
                }
            }
        }
        if !queued && !n.flush_send_queue().iter().eq(bitcode::encode(&Vec::<u8>::new()).iter()) {
            return Err(fail("disabled queue is not empty"));
        }
    }
    // Unwind the whole history and redo it.
    for (label, o) in [("undo", Op::Undo), ("redo", Op::Redo)] {
        for i in 0..steps {
            let x = catch_unwind(AssertUnwindSafe(|| a::apply(&mut m, &o)));
            let y = catch_unwind(AssertUnwindSafe(|| b::apply(&mut n, &o)));
            tally.ops += 1;
            let same = match (&x, &y) {
                (Ok(x), Ok(y)) => x == y,
                (Err(_), Err(_)) => return Ok(()),
                _ => false,
            };
            if !same || a::around(&m) != b::around(&n) || workbook(&m.to_bytes()) != workbook(&n.to_bytes()) {
                return Err(format!("seed {seed} final {label} {i}: differ"));
            }
        }
    }
    Ok(())
}

fn main() {
    let args: Vec<u64> = std::env::args().skip(1).map(|a| a.parse().expect("a number")).collect();
    let (first, n_seeds, steps) = (args[0], args[1], args[2] as usize);
    std::panic::set_hook(Box::new(|_| {}));
    let mut tally = Tally { ops: 0, errors: 0, panics: 0, queues: 0 };
    let mut failed = 0;
    for seed in first..first + n_seeds {
        if let Err(message) = run(seed, steps, &mut tally) {
            println!("DIFF {message}");
            failed += 1;
            if failed == 3 {
                break;
            }
        }
    }
    println!("seeds {first}+{n_seeds}: {} ops, {} rejected by both, {} seeds ended in a panic of both, {} queue batches replayed, {failed} differing seeds", tally.ops, tally.errors, tally.panics, tally.queues);
    std::process::exit((failed > 0) as i32);
}
