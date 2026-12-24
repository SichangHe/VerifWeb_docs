#!/bin/bash
# Parser-only memory in Wasm (no browser).   (authored by agents)
# Usage: after compare.sh WORKDIR VARIANT: heavy-run 2 4 -- timeout 900 ./wasm_mem.sh WORKDIR orig|small FILE.ftr
# Prints bytes asked for (live, peak) and the size the Wasm memory reached.
set -euo pipefail
work=$(realpath "$1"); which=$2; file=$(realpath "$3")
here=$(cd "$(dirname "$0")" && pwd)
rm -rf "$work/small/wasm" "$work/small/parser"
cp -r "$here/wasm" "$work/small/"
cp -r "$work/small/parsers/$which" "$work/small/parser"
sed -i 's/^name = "ftr_parser_small"$/name = "ftr_parser"/' "$work/small/parser/Cargo.toml"
cp -r "$work/small/parsers/proven_containers" "$work/small/"
export RUSTC_WRAPPER= CARGO_TARGET_DIR="$work/target_wasm_$which"
(cd "$work/small/wasm" && cargo build --release -q --target wasm32-unknown-unknown)
node "$here/wasm_load.mjs" "$CARGO_TARGET_DIR/wasm32-unknown-unknown/release/wm.wasm" "$file"
