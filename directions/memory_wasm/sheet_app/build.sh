#!/bin/sh
# Builds pkg/ next to index.html. Set CARGO_TARGET_DIR (and CARGO_HOME) to keep the build in a scratch directory.
set -eu
here=$(cd "$(dirname "$0")" && pwd)
. "$here/../rewrite_try/env.sh"
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$(mktemp -d /tmp/sheet-app-XXXXXX)}"
(cd "$here" && cargo build --release --target wasm32-unknown-unknown)
wasm-bindgen --target web --no-typescript --out-dir "$here/pkg" "$CARGO_TARGET_DIR/wasm32-unknown-unknown/release/sheet_app.wasm"
