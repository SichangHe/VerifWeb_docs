#!/bin/sh
# Verifies the crate with Verus 0.2026.12.06 (rustup toolchain 1.100.1). Uses the
# `cargo-verus` beside `verus`. Set CARGO_TARGET_DIR to build elsewhere.
cd "$(dirname "$0")" && exec "$(dirname "$(readlink -f "$(command -v verus)")")/cargo-verus" verus verify "$@"
