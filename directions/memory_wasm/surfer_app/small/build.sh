#!/bin/bash
# Build Surfer with the smaller transaction storage.   (authored by agents)
# Usage: heavy-run 5 4 -- timeout 3600 ./build.sh WORKDIR base|containers|appforms
# Give a release build 5 GB: with 3 or 4 GB it swaps. (Or set CARGO_BUILD_JOBS=2 and check that it stays under the limit.)
# Every variant includes ../patches/notrace.patch. The web app lands in WORKDIR/src/surfer/surfer/dist.
# Before another variant: delete WORKDIR/src/ftr_parser and `git checkout libsurfer Cargo.toml Cargo.lock` in src/surfer.
set -euo pipefail
work=$1; variant=$2
here=$(cd "$(dirname "$0")" && pwd)
patches=("$here/../patches/notrace.patch")
case $variant in
  base) ;;
  containers) patches+=("$here/patches/containers.patch") ;;
  appforms) patches+=("$here/patches/containers.patch" "$here/patches/appforms.patch") ;;
  *) echo "unknown variant $variant" >&2; exit 1 ;;
esac
mkdir -p "$work/src"
rm -rf "$work/src/proven_containers"
cp -r "$here/../../proven_containers" "$work/src/"
rm -rf "$work/src/proven_containers/target"
"$here/../build.sh" "$work" "${patches[@]}"
