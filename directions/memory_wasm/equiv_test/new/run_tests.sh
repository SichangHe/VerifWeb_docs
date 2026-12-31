#!/bin/sh
# run_tests.sh WORK [SEEDS]: the three difference tests (on patches 1-6, where they must
# fail, and with change.patch), the random differential test against upstream (debug and
# release), the engine's sheet_data tests, sizes and heap bytes before and after.
# Run under the machine's memory limiter if there is one, with 3 GB: building the two
# engines (old and new) side by side does not fit in 2 GB. Builds use 2 jobs.
set -eu
here=$(cd "$(dirname "$0")" && pwd)
mkdir -p "$1"; work=$(cd "$1" && pwd)
seeds=${2:-3000}
export RUSTC_WRAPPER=
export CARGO_BUILD_JOBS="${CARGO_BUILD_JOBS:-2}"
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$work/target}"
sh "$here/setup.sh" "$work"
sed -i '0,/^version = "0.9.1"/s//version = "0.9.2"/' "$work/new/base/Cargo.toml" "$work/base6/base/Cargo.toml"
rm -rf "$work/difftest" "$work/memory"
cp -r "$here/difftest" "$here/memory" "$work/"
new=$work/new
mv "$new" "$work/fixed"

echo "== differences on patches 1-6 (all three must fail)"
cp -r "$work/base6" "$new"
(cd "$work/difftest" && cargo test -q --test differences 2>&1 | grep -E '^test |test result|panicked' ) || true
echo "== heap bytes on patches 1-6"
(cd "$work/memory" && cargo run -q --release)
cat "$here/memory/sizes.rs" >> "$new/base/src/sheet_data/test.rs"
(cd "$new" && cargo test -q -p ironcalc_base --lib row_type_sizes -- --nocapture | grep size_of)

rm -rf "$new"; mv "$work/fixed" "$new"
echo "== differences with change.patch"
(cd "$work/difftest" && cargo test -q --test differences)
echo "== random calls, debug"
(cd "$work/difftest" && cargo run -q -- 0 "$seeds" 200)
echo "== random calls, release"
(cd "$work/difftest" && cargo run -q --release -- 1000000 "$seeds" 200)
echo "== heap bytes with change.patch"
(cd "$work/memory" && cargo run -q --release)
cat "$here/memory/sizes.rs" >> "$new/base/src/sheet_data/test.rs"
(cd "$new" && cargo test -q -p ironcalc_base --lib row_type_sizes -- --nocapture | grep size_of)
echo "== engine tests of sheet_data"
(cd "$new" && cargo test -q -p ironcalc_base --lib sheet_data)
