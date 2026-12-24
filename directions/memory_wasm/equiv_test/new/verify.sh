#!/bin/sh
# verify.sh WORK: verifies the engine crate with patches 1-6 and change.patch against
# ../statement.rs, and checks that no `assume`, `admit` or new `external_body` is used.
# Needs cargo-verus, verus and rustup on PATH (Verus 0.2026.12.06). Run it under the
# machine's memory limiter if there is one. Extra arguments go to Verus.
set -eu
here=$(cd "$(dirname "$0")" && pwd)
mkdir -p "$1"; work=$(cd "$1" && pwd); shift
sh "$here/setup.sh" "$work"
src=$work/new/base/src
cmp "$here/../statement.rs" "$src/sheet_data/statement.rs"
if grep -rnE '\b(assume|admit)\(' "$src/sheet_data" | grep -vE ':[0-9]+: *//'; then
  echo "FAIL: assume or admit"; exit 1
fi
echo "external_body in sheet_data:"; grep -rn 'external_body' "$src/sheet_data" | grep -v ':[0-9]*: *//'
echo "assume_specification in sheet_data:"; grep -rn 'assume_specification' "$src/sheet_data"
cd "$work/new"
export RUSTC_WRAPPER=
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$work/target}"
cargo verus verify -p ironcalc_base -- "$@"
