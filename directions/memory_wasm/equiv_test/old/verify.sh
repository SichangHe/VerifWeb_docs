#!/bin/sh
# Builds the edited original from upstream and old.patch, verifies it with Verus
# against ../statement.rs, and tests it against upstream (debug and release).
# Usage: verify.sh [all|verify|test]
# Needs git, rustup (cargo on PATH) and Verus (verus on PATH, cargo-verus beside it).
#   IRONCALC=dir  a clone that has the commit (else it is cloned from GitHub)
#   WORK=dir      where to build; kept if given, else a temporary directory
# Builds go through `heavy-run` (the machine's memory limiter) if there is one.
set -eu
here=$(cd "$(dirname "$0")" && pwd)
what=${1:-all}
rev=58279a3b
export RUSTC_WRAPPER=
verus_dir=$(dirname "$(readlink -f "$(command -v verus)")")
PATH=$verus_dir:$PATH

if [ -n "${WORK:-}" ]; then
  mkdir -p "$WORK"; work=$(cd "$WORK" && pwd)
else
  work=$(mktemp -d); trap 'rm -rf "$work"' EXIT
fi
limit() {
  if command -v heavy-run >/dev/null; then heavy-run "${MEM:-2}" 4 -- timeout "${LIMIT:-1500}" "$@"
  else "$@"; fi
}

src=${IRONCALC:-}
if [ -z "$src" ]; then
  [ -d "$work/clone" ] || git clone -q https://github.com/ironcalc/IronCalc "$work/clone"
  src=$work/clone
fi
for tree in upstream edited; do
  rm -rf "${work:?}/$tree"; mkdir -p "$work/$tree"
  git -C "$src" archive "$rev" | tar -x -C "$work/$tree"
done
(cd "$work/edited" && git apply "$here/old.patch")
cp "$here/../statement.rs" "$work/edited/base/src/sheet_data/statement.rs"

if [ "$what" = all ] || [ "$what" = verify ]; then
  s=$work/edited/base/src/sheet_data
  if grep -v '^ *//' "$s"/*.rs | grep -nE '\b(assume|admit)\('; then
    echo "FAIL: assume or admit"; exit 1
  fi
  echo "trusted items (external_body and assume_specification):"
  grep -rhE -A2 'external_body|assume_specification' "$work/edited/base/src/sheet_data" |
    grep -oE '(struct|fn) [A-Za-z_0-9]+|assume_specification.*\[[^]]*\]' | sort | sed 's/^/  /'
  (cd "$work/edited" && CARGO_TARGET_DIR="$work/target-verus" limit cargo verus verify -p ironcalc_base)
fi

if [ "$what" = all ] || [ "$what" = test ]; then
  # two packages cannot share a name
  sed -i 's/^name = "ironcalc_base"$/name = "ironcalc_base_edited"/' "$work/edited/base/Cargo.toml"
  cp -r "$here/difftest" "$work/"
  [ -f "$work/difftest/Cargo.lock" ] || cp "$work/edited/Cargo.lock" "$work/difftest/"
  export CARGO_TARGET_DIR="$work/target-test"
  (cd "$work/difftest" && echo "== debug" && limit cargo run -q -- "${SEEDS:-2000}" 150 &&
    echo "== release" && limit cargo run -q --release -- "${RELEASE_SEEDS:-20000}" 150)
fi
