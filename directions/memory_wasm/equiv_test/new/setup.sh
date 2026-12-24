#!/bin/sh
# setup.sh WORK: makes WORK/up (IronCalc 58279a3b), WORK/base6 (patches 1-6) and
# WORK/new (patches 1-6, change.patch, the frozen statement.rs).
# IRONCALC may name a local clone to copy instead of fetching from GitHub.
set -eu
here=$(cd "$(dirname "$0")" && pwd)
patches=$here/../../sheet_app_small/patches
mkdir -p "$1"; work=$(cd "$1" && pwd)
[ -d "$work/up" ] || git clone -q "${IRONCALC:-https://github.com/ironcalc/IronCalc}" "$work/up"
git -C "$work/up" checkout -qf 58279a3b
for tree in base6 new; do
  rm -rf "$work/$tree"; cp -r "$work/up" "$work/$tree"
  for p in "$patches"/*.patch; do git -C "$work/$tree" apply "$p"; done
done
git -C "$work/new" apply "$here/change.patch"
cp "$here/../statement.rs" "$work/new/base/src/sheet_data/statement.rs"
