#!/bin/sh
# Builds the app and writes the files the server hands out next to this script.
set -eu
here=$(cd "$(dirname "$0")" && pwd)
. "$here/../../env.sh"
node "$here/gen.mjs"
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$(mktemp -d /tmp/icons-rust-XXXXXX)}"
(cd "$here/app" && cargo build --release --target wasm32-unknown-unknown)
wasm-bindgen --target web --no-typescript --out-dir "$here/pkg" "$CARGO_TARGET_DIR/wasm32-unknown-unknown/release/icons-rust.wasm"
