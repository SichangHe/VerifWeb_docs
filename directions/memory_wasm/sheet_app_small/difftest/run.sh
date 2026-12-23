#!/bin/sh
# run.sh OUT [FIRST N_SEEDS STEPS]: builds OUT/orig (IronCalc at the pinned commit) and OUT/new (with patches/),
# then compares them. Set CARGO_TARGET_DIR and CARGO_HOME to keep the build in a scratch directory.
set -eu
here=$(cd "$(dirname "$0")" && pwd); top=$(dirname "$here")
mkdir -p "$1"; out=$(cd "$1" && pwd); shift
. "$top/../rewrite_try/env.sh"
rev=$(sed -n 's/.*rev = "\([0-9a-f]*\)".*/\1/p' "$top/../sheet_app/Cargo.toml")
for side in orig new; do
  [ -d "$out/$side" ] || git clone -q https://github.com/ironcalc/IronCalc "$out/$side"
  git -C "$out/$side" checkout -qf "$rev"
  git -C "$out/$side" clean -qfd
done
# NPATCH=N compares with only the first N patches (N >= 1).
i=0
for p in "$top"/patches/*.patch; do
  i=$((i + 1)); [ $i -le "${NPATCH:-99}" ] || break
  git -C "$out/new" apply "$p"
done
# The original engine is not deterministic in one place; see sorted_paste.py.
for side in orig new; do python3 -I "$here/sorted_paste.py" "$out/$side"; done
# Cargo wants the two packages of one name to differ in version.
sed -i '0,/^version = .*/s//version = "0.9.1-orig"/' "$out/orig/base/Cargo.toml"
mkdir -p "$out/diff/src"; cp "$here/main.rs" "$out/diff/src/"
cat > "$out/diff/Cargo.toml" <<T
[package]
name = "difftest"
version = "0.1.0"
edition = "2021"

[dependencies]
orig = { package = "ironcalc_base", path = "$out/orig/base" }
new = { package = "ironcalc_base", path = "$out/new/base" }
bitcode = "0.6.9"
serde_json = "1"

[profile.release]
debug-assertions = true
overflow-checks = true

[workspace]
T
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$out/target}"
(cd "$out/diff" && cargo build -q --release)
[ $# -eq 0 ] || "$CARGO_TARGET_DIR/release/difftest" "$@"
