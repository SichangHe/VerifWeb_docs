#!/bin/bash
# Compare the original ftr_parser 0.3.0 with a patched one on many files.   (authored by agents)
# Usage: heavy-run 4 4 -- timeout 2400 ./compare.sh WORKDIR containers|appforms [FILE.ftr]
# Without FILE: all the generated, random and damaged files. Needs git, curl and the network.
set -euo pipefail
mkdir -p "$1"; work=$(realpath "$1"); variant=$2
file=${3:+$(realpath "$3")}
here=$(cd "$(dirname "$0")" && pwd)
rm -rf "$work/small" "$work/harness"
mkdir -p "$work/small/parsers"
cp -r "$here/../harness" "$work/"
cp -r "$here/compare" "$work/small/"
cd "$work/small/parsers"
curl -sSfL -o "$work/ftr_parser.crate" https://static.crates.io/crates/ftr_parser/ftr_parser-0.3.0.crate
echo "e8573935d38ad4ead01c7e548996fc4e5ac29f0df19d4c07234b959c50742a81  $work/ftr_parser.crate" | sha256sum -c -
tar -xzmf "$work/ftr_parser.crate"
mv ftr_parser-0.3.0 orig
cp -r "$here/../../proven_containers" .
cp -r orig ftr_parser
patches=(containers); [ "$variant" = containers ] || patches+=(appforms)
for p in "${patches[@]}"; do git apply --include='ftr_parser/*' "$here/patches/$p.patch"; done
mv ftr_parser small
sed -i 's/^name = "ftr_parser"$/name = "ftr_parser_small"/' small/Cargo.toml
cd ../compare
export RUSTC_WRAPPER= CARGO_TARGET_DIR="$work/target_compare"
cargo build --release -q
if [ -n "$file" ]; then "$CARGO_TARGET_DIR/release/compare" file "$file"; else "$CARGO_TARGET_DIR/release/compare" run "$work/cases"; fi
