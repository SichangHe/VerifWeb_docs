#!/bin/sh
# Verifies packed_core.rs and trie_core.rs in ../app/src. --no-lifetime skips rustc's host-side passes, which would
# reject `global size_of usize == 4`; the wasm32 build of the app (../build.sh) does the borrow check and that assertion.
cd "$(dirname "$0")" && exec verus --crate-type=lib verify.rs --no-lifetime "$@"
