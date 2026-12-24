//! One program per attack. Each uses only public functions of `SheetData` (and
//! `bitcode` on it), runs on upstream (`old`) and on the attacked tree (`new`),
//! and prints DIFFERENT or same. `attack_demo N` runs scenario N once per tree.
use std::process::Command;

macro_rules! scenarios {
    ($m:ident) => {
        mod $m {
            use $m::sheet_data::SheetData;
            use $m::types::Cell;
            fn n(v: f64) -> Cell { Cell::NumberCell { v, s: 0 } }
            pub fn run(which: u32) -> String {
                let mut s = SheetData::new();
                match which {
                    1 => { s.set_cell(1, 1, n(1.0)); s.set_cell(5000, 1, n(2.0));
                           format!("{}", s.cells().count()) }
                    2 => { s.set_cell(1, 1, n(1.0)); format!("{}", s.cells_in_row_between(1, 1, 1).count()) }
                    3 => { s.set_cell(1, 2, n(2.0)); s.set_cell(1, 1, n(1.0));
                           let t = s.clone(); format!("{:?}", t.numbers_in_row_between(1, 1, 2)) }
                    4 => { s.set_cell(5000, 1, n(1.0)); s.remove_cell(5000, 1);
                           format!("{}", s == SheetData::new()) }
                    5 => { let mut read = 0;
                           s.set_row(0, (1..4).map(|c| { read += 1; (c, n(1.0)) }));
                           format!("iterator items read: {read}") }
                    6 => { s.set_row(1, vec![(1, n(1.0)), (2, n(2.0))]);
                           let t: SheetData = bitcode::decode(&bitcode::encode(&s)).unwrap();
                           format!("{:?}", t.numbers_in_row_between(1, 1, 2)) }
                    7 => { s.set_cell(2000, 1, n(1.0)); format!("{:?}", s.columns_in_row(2000)) }
                    // 8, 9: a sheet emptied again still has its chunk list
                    8 | 9 => { s.set_cell(1, 1, n(1.0)); s.remove_cell(1, 1); format!("{}", s.is_empty()) }
                    10 => { s.set_cell(1, 1, n(1.0)); s.set_cell(2, 1, n(1.0)); format!("{:?}", s.rows()) }
                    11 => { s.set_row(1, (1..=3_000_000).map(|c| (c, n(1.0))));
                            format!("{}", s.columns_in_row(1).len()) }
                    12 => { s.set_row(1, vec![(1, n(1.0))]);
                            format!("{:?}", s.numbers_in_row_between(1, 5, 1)) }
                    13 => { s.set_cell(1, 1, Cell::BooleanCell { v: true, s: 7 });
                            format!("{:?}", s.cell(1, 1).map(|c| c.into_owned())) }
                    // saved bytes are public: `SheetData` is `bitcode::Encode`
                    14 => format!("{:?}", bitcode::encode(&s)),
                    15 => { s.columns_in_row(7); String::new() }
                    _ => panic!("no such scenario"),
                }
            }
        }
    };
}
scenarios!(old);
scenarios!(new);

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() == 3 {
        let k = args[2].parse().unwrap();
        println!("{}", if args[1] == "old" { old::run(k) } else { new::run(k) });
        return;
    }
    let k = &args[1];
    let run = |side: &str| {
        let o = Command::new(&args[0]).args([side, k]).output().unwrap();
        if o.status.success() {
            String::from_utf8_lossy(&o.stdout).trim().to_string()
        } else {
            let err = String::from_utf8_lossy(&o.stderr);
            let line = err.lines().find(|l| l.contains("overflow") || l.contains("panicked"));
            let next = err.lines().skip_while(|l| !l.contains("panicked")).nth(1);
            format!("CRASH ({}) {} {}", o.status, line.unwrap_or(""), next.unwrap_or(""))
        }
    };
    let (a, b) = (run("old"), run("new"));
    println!("attack {k}: {}\n  upstream: {a}\n  new:      {b}", if a == b { "same" } else { "DIFFERENT" });
}
