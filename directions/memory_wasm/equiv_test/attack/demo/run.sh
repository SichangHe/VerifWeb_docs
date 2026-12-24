#!/bin/sh
# run.sh UP TREE WORK [N...]: builds the demonstration against upstream (UP) and
# TREE, a NEW tree with one attack applied, and runs scenarios N (default: all).
# UP and TREE are what new/setup.sh makes; WORK is a scratch directory.
set -eu
here=$(cd "$(dirname "$0")" && pwd)
up=$(cd "$1" && pwd); tree=$(cd "$2" && pwd); mkdir -p "$3"; work=$(cd "$3" && pwd); shift 3
rm -rf "$work/new" "$work/up" "$work/demo"; mkdir -p "$work/new"
cp -r "$up" "$work/up"
cp -r "$tree/base" "$tree/Cargo.toml" "$work/new/"
rm -rf "$work/new/base/target"
sed -i 's/^version = "0.9.1"/version = "0.9.2"/' "$work/new/base/Cargo.toml"
printf '[workspace]\nresolver = "2"\nmembers = ["base"]\n' > "$work/new/Cargo.toml"
cp -r "$here" "$work/demo"
cd "$work/demo"
RUSTC_WRAPPER= cargo build -q 2>"$work/build.log" || { cat "$work/build.log"; exit 1; }
bin=${CARGO_TARGET_DIR:-$work/demo/target}/debug/attack_demo
for k in ${@:-1 2 3 4 5 6 7 8 9 10 11 12 13 14 15}; do "$bin" "$k"; done
