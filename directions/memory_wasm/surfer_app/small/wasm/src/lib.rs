use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};
struct C;
static LIVE: AtomicUsize = AtomicUsize::new(0);
static PEAK: AtomicUsize = AtomicUsize::new(0);
unsafe impl GlobalAlloc for C {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        PEAK.fetch_max(LIVE.fetch_add(l.size(), Relaxed) + l.size(), Relaxed);
        System.alloc(l)
    }
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
        LIVE.fetch_sub(l.size(), Relaxed);
        System.dealloc(p, l)
    }
    unsafe fn realloc(&self, p: *mut u8, l: Layout, n: usize) -> *mut u8 {
        let new = System.realloc(p, l, n);
        // as if in place: the copy shows in the size of the Wasm memory
        PEAK.fetch_max(LIVE.fetch_add(n, Relaxed) + n - l.size(), Relaxed);
        LIVE.fetch_sub(l.size(), Relaxed);
        new
    }
}
#[global_allocator]
static A: C = C;
#[no_mangle]
pub extern "C" fn input(len: usize) -> *mut u8 {
    Box::leak(vec![0u8; len].into_boxed_slice()).as_mut_ptr()
}
static mut OUT: [u32; 2] = [0; 2];
/// # Safety
/// `p`, `len` must come from one call of `input`.
#[no_mangle]
pub unsafe extern "C" fn run(p: *mut u8, len: usize) -> *const u32 {
    let base = LIVE.load(Relaxed) - len;
    let ftr = parser::parse::parse_ftr_from_bytes(Vec::from_raw_parts(p, len, len)).expect("parse");
    std::mem::forget(ftr);
    OUT = [(LIVE.load(Relaxed) - base) as u32, (PEAK.load(Relaxed) - base) as u32];
    std::ptr::addr_of!(OUT) as *const u32
}
