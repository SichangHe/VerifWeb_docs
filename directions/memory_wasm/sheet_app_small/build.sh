#!/bin/sh
# build.sh OUT [N]: clones IronCalc at sheet_app's pinned commit into OUT/ic, applies the first N patches of
# patches/ (default: all 6, then the corrected cell store; N=6 leaves that out), and builds sheet_app's sources plus app.patch into OUT/app (index.html + pkg/).
# Reuses OUT/ic if present. N=0 gives sheet_app itself. COUNT=1 adds the counting allocator (count.rs).
# Set CARGO_TARGET_DIR and CARGO_HOME to keep the build in a scratch directory.
set -eu
here=$(cd "$(dirname "$0")" && pwd); app=$here/../sheet_app
mkdir -p "$1"; out=$(cd "$1" && pwd)
n=${2:-99}
. "$here/../rewrite_try/env.sh"
rev=$(sed -n 's/.*rev = "\([0-9a-f]*\)".*/\1/p' "$app/Cargo.toml")
[ -d "$out/ic" ] || git clone -q https://github.com/ironcalc/IronCalc "$out/ic"
git -C "$out/ic" checkout -qf "$rev"
git -C "$out/ic" clean -qfd
i=0
for p in "$here"/patches/*.patch; do
  i=$((i + 1)); [ $i -le "$n" ] || break
  git -C "$out/ic" apply "$p"
done
if [ "$n" -gt 6 ]; then # the cell store corrected to act like the original, see ../equiv_test
  git -C "$out/ic" apply "$here/../equiv_test/new/change.patch"
  cp "$here/../equiv_test/statement.rs" "$out/ic/base/src/sheet_data/"
fi
rm -rf "$out/app"; mkdir -p "$out/app"
cp -r "$app/src" "$app/index.html" "$app/Cargo.toml" "$app/Cargo.lock" "$out/app/"
[ "$n" -eq 0 ] || (cd "$out/app" && patch -s -p1 < "$here/app.patch")
if [ -n "${COUNT:-}" ]; then
  cp "$here/count.rs" "$out/app/src/"
  sed -i 's/^use std::collections::HashMap;/mod count;\n&/' "$out/app/src/main.rs"
fi
sed -i "s|^ironcalc_base = .*|ironcalc_base = { path = \"$out/ic/base\" }|" "$out/app/Cargo.toml"
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$out/target}"
(cd "$out/app" && cargo build -q --release --target wasm32-unknown-unknown)
wasm-bindgen --target web --no-typescript --out-dir "$out/app/pkg" "$CARGO_TARGET_DIR/wasm32-unknown-unknown/release/sheet_app.wasm"
