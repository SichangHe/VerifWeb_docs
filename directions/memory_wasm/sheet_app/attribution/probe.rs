//! Attribution build only: a counting global allocator (as measure_code/countalloc_lib.rs) and checkpoints.
use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};
use wasm_bindgen::prelude::wasm_bindgen;

struct Counting;
static LIVE: AtomicUsize = AtomicUsize::new(0);
static PEAK: AtomicUsize = AtomicUsize::new(0);
static N_LIVE: AtomicUsize = AtomicUsize::new(0);

#[global_allocator]
static ALLOCATOR: Counting = Counting;

fn add(n: usize) {
    PEAK.fetch_max(LIVE.fetch_add(n, Relaxed) + n, Relaxed);
}

unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        let p = System.alloc(l);
        if !p.is_null() {
            add(l.size());
            N_LIVE.fetch_add(1, Relaxed);
        }
        p
    }
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
        System.dealloc(p, l);
        LIVE.fetch_sub(l.size(), Relaxed);
        N_LIVE.fetch_sub(1, Relaxed);
    }
    unsafe fn realloc(&self, p: *mut u8, l: Layout, new_size: usize) -> *mut u8 {
        let q = System.realloc(p, l, new_size);
        if !q.is_null() {
            LIVE.fetch_sub(l.size(), Relaxed);
            add(new_size);
        }
        q
    }
}

#[wasm_bindgen]
pub fn heap_live() -> usize {
    LIVE.load(Relaxed)
}
#[wasm_bindgen]
pub fn heap_peak() -> usize {
    PEAK.load(Relaxed)
}
#[wasm_bindgen]
pub fn heap_allocs() -> usize {
    N_LIVE.load(Relaxed)
}

pub fn checkpoint(label: &'static str) {
    crate::web_sys_log(&format!("CHECK {label}: {} {}", heap_live(), size_of_memory()));
}

fn size_of_memory() -> usize {
    core::arch::wasm32::memory_size(0) * 65536
}
