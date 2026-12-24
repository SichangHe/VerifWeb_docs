//! Live heap bytes of a `SheetData` of 100,000 rows of 10 cells, built with
//! `set_row` (as the xlsx importer does) and with `set_cell`, for some mixes.

use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicUsize, Ordering::SeqCst};

use ironcalc_base::sheet_data::SheetData;
use ironcalc_base::types::Cell;

static LIVE: AtomicUsize = AtomicUsize::new(0);

struct Counting;

unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        LIVE.fetch_add(l.size(), SeqCst);
        System.alloc(l)
    }
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
        LIVE.fetch_sub(l.size(), SeqCst);
        System.dealloc(p, l)
    }
}

#[global_allocator]
static A: Counting = Counting;

fn cell(kind: &str, row: i32, column: i32) -> Cell {
    let number = Cell::NumberCell { v: (row + column) as f64, s: 0 };
    let text = Cell::SharedString { si: row, s: 0 };
    match kind {
        "numbers" => number,
        "text" => text,
        // a label in column 1, then numbers
        "label" => {
            if column == 1 {
                text
            } else {
                number
            }
        }
        _ => {
            if column % 2 == 0 {
                number
            } else {
                text
            }
        }
    }
}

fn main() {
    println!("size_of::<SheetData>() = {}", std::mem::size_of::<SheetData>());
    println!("size_of::<Cell>() = {}", std::mem::size_of::<Cell>());
    for kind in ["numbers", "text", "mixed", "label"] {
        for how in ["set_row", "set_cell", "set_row, then delete column 1"] {
            let before = LIVE.load(SeqCst);
            let mut data = SheetData::new();
            for r in 1..=100_000 {
                if how == "set_cell" {
                    for c in 1..=10 {
                        data.set_cell(r, c, cell(kind, r, c));
                    }
                } else {
                    let row: Vec<(i32, Cell)> = (1..=10).map(|c| (c, cell(kind, r, c))).collect();
                    data.set_row(r, row);
                }
            }
            if how == "set_row, then delete column 1" {
                data.displace_columns(2, -1);
            }
            println!("{kind:8} {how:30} {} bytes", LIVE.load(SeqCst) - before);
            drop(data);
        }
    }
}
