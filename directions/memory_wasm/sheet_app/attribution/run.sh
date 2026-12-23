#!/bin/sh
# run.sh DIR: builds the attribution copy of the app in DIR (empty, on scratch); then
#   APP=DIR/app node ../memory.mjs 100000
# DIR/ic is IronCalc at the pinned commit plus engine.patch; the app and engine in the repository are not changed.
set -eu
here=$(cd "$(dirname "$0")" && pwd); app=$(dirname "$here")
dir=$(cd "$1" && pwd)
. "$app/../rewrite_try/env.sh"
rev=$(sed -n 's/.*rev = "\([0-9a-f]*\)".*/\1/p' "$app/Cargo.toml")
git clone -q https://github.com/ironcalc/IronCalc "$dir/ic"
git -C "$dir/ic" checkout -q "$rev"
git -C "$dir/ic" apply "$here/engine.patch"
mkdir -p "$dir/app"
cp -r "$app/src" "$app/index.html" "$app/Cargo.toml" "$app/Cargo.lock" "$dir/app/"
git -C "$dir/app" apply "$here/app.patch"
cp "$here/probe.rs" "$dir/app/src/"
sed -i "s|^ironcalc_base = .*|ironcalc_base = { path = \"$dir/ic/base\" }|" "$dir/app/Cargo.toml"
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$dir/target}"
(cd "$dir/app" && cargo build --release --target wasm32-unknown-unknown)
wasm-bindgen --target web --no-typescript --out-dir "$dir/app/pkg" "$CARGO_TARGET_DIR/wasm32-unknown-unknown/release/sheet_app.wasm"
