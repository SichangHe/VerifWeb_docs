//! Loads a file with the unchanged ftr_parser (the path the browser uses) and frees one structure at a time.
use ftr_parser::types::{DataType, FTR};
use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};

/// Requested bytes only: no allocator headers or free space.
pub struct Counting;
pub static LIVE: AtomicUsize = AtomicUsize::new(0);
pub static PEAK: AtomicUsize = AtomicUsize::new(0);
pub static BLOCKS: AtomicUsize = AtomicUsize::new(0);
fn add(n: usize) {
    let v = LIVE.fetch_add(n, Relaxed) + n;
    PEAK.fetch_max(v, Relaxed);
}
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        add(l.size());
        BLOCKS.fetch_add(1, Relaxed);
        System.alloc(l)
    }
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
        LIVE.fetch_sub(l.size(), Relaxed);
        BLOCKS.fetch_sub(1, Relaxed);
        System.dealloc(p, l)
    }
    unsafe fn realloc(&self, p: *mut u8, l: Layout, n: usize) -> *mut u8 {
        add(n); // old and new both exist while copying
        LIVE.fetch_sub(l.size(), Relaxed);
        System.realloc(p, l, n)
    }
}

pub const NAMES: [&str; 16] = [
    "transactions", "attributes", "relations_in_file", "relation_copies_in_tx", "live", "peak_over_start", "live_blocks",
    "attr_names", "attr_string_values", "attr_vec_slots", "relation_copies", "relation_list", "times_biguint", "tx_vec_slots",
    "dictionary", "rest",
];

fn freed(f: impl FnOnce()) -> u64 {
    let a = LIVE.load(Relaxed);
    f();
    (a - LIVE.load(Relaxed)) as u64
}

pub fn measure(bytes: Vec<u8>) -> [u64; 16] {
    let base = LIVE.load(Relaxed) - bytes.len(); // the input is dropped inside the parser
    let blocks0 = BLOCKS.load(Relaxed) - 1;
    PEAK.store(LIVE.load(Relaxed), Relaxed);
    let mut ftr: FTR = ftr_parser::parse::parse_ftr_from_bytes(bytes).expect("parse");
    let live = (LIVE.load(Relaxed) - base) as u64;
    let peak = (PEAK.load(Relaxed) - base) as u64;
    let blocks = (BLOCKS.load(Relaxed) - blocks0) as u64;
    let (mut ntx, mut natt, mut ncopy) = (0, 0, 0);
    for g in ftr.tx_generators.values() {
        for t in &g.transactions {
            ntx += 1;
            natt += t.attributes.len() as u64;
            ncopy += (t.inc_relations.len() + t.out_relations.len()) as u64;
        }
    }
    let nrel = ftr.tx_relations.len() as u64;
    macro_rules! each_tx {
        (|$t:ident| $e:expr) => {
            freed(|| {
                for g in ftr.tx_generators.values_mut() {
                    for $t in &mut g.transactions {
                        $e;
                    }
                }
            })
        };
    }
    let names = each_tx!(|t| for a in &mut t.attributes {
        a.name = String::new()
    });
    let values = each_tx!(|t| for a in &mut t.attributes {
        if matches!(a.data_type, DataType::String(_) | DataType::Enumeration(_) | DataType::BitVector(_) | DataType::LogicVector(_)) {
            a.data_type = DataType::Error
        }
    });
    let slots = each_tx!(|t| t.attributes = Vec::new());
    let copies = each_tx!(|t| {
        t.inc_relations = Vec::new();
        t.out_relations = Vec::new()
    });
    let list = freed(|| ftr.tx_relations = Vec::new());
    let times = each_tx!(|t| {
        t.event.start_time = Default::default();
        t.event.end_time = Default::default()
    });
    let txs = freed(|| {
        for g in ftr.tx_generators.values_mut() {
            g.transactions = Vec::new()
        }
    });
    let dict = freed(|| ftr.str_dict = Default::default());
    let rest = freed(|| drop(ftr));
    [ntx, natt, nrel, ncopy, live, peak, blocks, names, values, slots, copies, list, times, txs, dict, rest]
}
