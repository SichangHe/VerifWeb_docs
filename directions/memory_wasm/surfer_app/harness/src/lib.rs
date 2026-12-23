pub mod gen;
pub mod measure;

// wasm32 build, driven by ../wasm_mem.mjs
#[cfg(target_arch = "wasm32")]
mod wasm {
    #[global_allocator]
    static A: crate::measure::Counting = crate::measure::Counting;
    #[no_mangle]
    pub extern "C" fn input(len: usize) -> *mut u8 {
        Box::leak(vec![0u8; len].into_boxed_slice()).as_mut_ptr()
    }
    static mut OUT: [u64; 16] = [0; 16];
    /// # Safety
    /// `p`, `len` must come from one call of `input`.
    #[no_mangle]
    pub unsafe extern "C" fn run(p: *mut u8, len: usize) -> *const u64 {
        let out = &mut *std::ptr::addr_of_mut!(OUT);
        *out = crate::measure::measure(Vec::from_raw_parts(p, len, len));
        out.as_ptr()
    }
}
