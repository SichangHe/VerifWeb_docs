//! Heap bytes per entry, counted by the allocator, on this (64-bit) host.
//! `cargo test --release --test memory -- --nocapture`
//! Bytes asked for: the allocator's own headers and rounding are not counted.
mod common;
use common::Rng;
use proven_containers::{Rows, SparseStore, TextList};
use std::alloc::{GlobalAlloc, Layout, System};
use std::collections::{BTreeMap, HashMap};
use std::sync::atomic::{AtomicUsize, Ordering::SeqCst};

struct Counting;
static LIVE: AtomicUsize = AtomicUsize::new(0);
static PEAK: AtomicUsize = AtomicUsize::new(0);

// `realloc` is left to the default (allocate, copy, free), so the peak counts both blocks.
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let live = LIVE.fetch_add(layout.size(), SeqCst) + layout.size();
        PEAK.fetch_max(live, SeqCst);
        unsafe { System.alloc(layout) }
    }
    unsafe fn dealloc(&self, pointer: *mut u8, layout: Layout) {
        LIVE.fetch_sub(layout.size(), SeqCst);
        unsafe { System.dealloc(pointer, layout) }
    }
}

#[global_allocator]
static ALLOCATOR: Counting = Counting;

/// Prints bytes per entry held after loading, and the peak while loading.
fn measure<C>(name: &str, entries: usize, build: impl FnOnce() -> C) {
    let before = LIVE.load(SeqCst);
    PEAK.store(before, SeqCst);
    let held = build();
    let after = LIVE.load(SeqCst);
    let peak = PEAK.load(SeqCst);
    let per = |bytes: usize| (bytes - before) as f64 / entries as f64;
    println!("{name:44} {:7.1} held {:7.1} peak", per(after), per(peak));
    std::hint::black_box(held);
}

#[test]
fn bytes_per_entry() {
    const N: usize = 100_000;
    // Words and names of 3 to 17 ASCII bytes, 10 on average.
    let mut rng = Rng::new(9);
    let words: Vec<String> = (0..N).map(|_| "x".repeat(3 + rng.below(15) as usize)).collect();
    let mean = words.iter().map(String::len).sum::<usize>() as f64 / N as f64;
    println!("strings: {N}, mean {mean:.1} bytes");
    measure("Vec<String>", N, || {
        let mut v = Vec::new();
        for w in &words {
            v.push(w.clone());
        }
        v.shrink_to_fit();
        v
    });
    measure("TextList", N, || {
        let mut v = TextList::new();
        for w in &words {
            v.push(w).unwrap();
        }
        v.shrink_to_fit();
        v
    });

    let bytes = words.iter().map(String::len).sum::<usize>();
    measure("TextList, capacity known", N, || {
        let mut v = TextList::with_capacity(N, bytes);
        for w in &words {
            v.push(w).unwrap();
        }
        v
    });

    println!("rows of 10 u32: {N} (per row)");
    measure("Vec<Vec<u32>>, rows pushed item by item", N, || {
        let mut v = Vec::new();
        for r in 0..N as u32 {
            let mut row = Vec::new();
            for i in 0..10u32 {
                row.push(r + i);
            }
            v.push(row);
        }
        v.shrink_to_fit();
        v
    });
    measure("Vec<Vec<u32>>, each row shrunk", N, || {
        let mut v = Vec::new();
        for r in 0..N as u32 {
            v.push((r..r + 10).collect::<Vec<u32>>());
        }
        v.shrink_to_fit();
        v
    });
    measure("Rows<u32>", N, || {
        let mut v = Rows::new();
        for r in 0..N as u32 {
            for i in 0..10u32 {
                v.push(r + i).unwrap();
            }
            v.end_row();
        }
        v.shrink_to_fit();
        v
    });

    measure("Rows<u32>, capacity known", N, || {
        let mut v = Rows::with_capacity(N, 10 * N);
        for r in 0..N as u32 {
            for i in 0..10u32 {
                v.push(r + i).unwrap();
            }
            v.end_row();
        }
        v
    });

    // u64 values at 1 key in 100 and in 3; per entry present.
    for step in [100u32, 3] {
        println!("u64 values at 1 key in {step}: {N} entries");
        let keys = || (0..N as u32).map(move |i| i * step);
        measure("Vec<Option<u64>>", N, || {
            let mut v: Vec<Option<u64>> = Vec::new();
            v.resize((N - 1) * step as usize + 1, None);
            for k in keys() {
                v[k as usize] = Some(k as u64);
            }
            v
        });
        measure("HashMap<u32, u64>", N, || {
            let mut m = HashMap::new();
            for k in keys() {
                m.insert(k, k as u64);
            }
            m.shrink_to_fit();
            m
        });
        measure("BTreeMap<u32, u64>", N, || {
            let mut m = BTreeMap::new();
            for k in keys() {
                m.insert(k, k as u64);
            }
            m
        });
        measure("SparseStore<u64>", N, || {
            let mut s = SparseStore::new();
            for k in keys() {
                s.push(k, k as u64).unwrap();
            }
            s.shrink_to_fit();
            s
        });
        measure("SparseStore<u64>, capacity known", N, || {
            let mut s = SparseStore::with_capacity(N);
            for k in keys() {
                s.push(k, k as u64).unwrap();
            }
            s
        });
    }
}
