//! Runs Verus on the app's verified files, exactly as the app compiles them.
#![allow(unused)]

/// Declaration only, so the path `crate::arena::bytes` exists; the app uses `../app/src/arena.rs`.
mod arena {
    pub fn bytes(_: &[u8]) -> &'static [u8] {
        unimplemented!()
    }
}

#[path = "../app/src/packed_core.rs"]
mod packed_core;

#[path = "../app/src/trie_core.rs"]
mod trie_core;
