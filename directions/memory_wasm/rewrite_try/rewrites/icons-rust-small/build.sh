#!/bin/sh
# Builds icons-rust with the files in app/src here laid over its sources, and writes the files the server hands out next to this script.
# Needs the generated inputs of ../icons-rust (run its build.sh once).
set -eu
here=$(cd "$(dirname "$0")" && pwd)
orig="$here/../icons-rust"
. "$here/../../env.sh"
tmp=$(mktemp -d /tmp/icons-rust-small-XXXXXX)
trap 'rm -rf "$tmp"' EXIT
cp -r "$orig/app" "$tmp/app"
cp "$here"/app/src/*.rs "$tmp/app/src/"
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$tmp/target}"
(cd "$tmp/app" && cargo build --release --target wasm32-unknown-unknown)
rm -rf "$here/pkg" "$here/assets"
wasm-bindgen --target web --no-typescript --out-dir "$here/pkg" "$CARGO_TARGET_DIR/wasm32-unknown-unknown/release/icons-rust.wasm"
cp -r "$orig/assets" "$here/assets"
cp "$orig/index.html" "$orig/catalog.json" "$here/"
