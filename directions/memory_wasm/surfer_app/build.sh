#!/bin/bash
# Build Surfer's web app at 55124fa with ftr_parser 0.3.0 as a local path copy.   (authored by agents)
# Usage: heavy-run 5 4 -- timeout 3600 ./build.sh WORKDIR [PATCH...]
# WORKDIR keeps sources, tools, CARGO_HOME and target; the web app lands in WORKDIR/src/surfer/surfer/dist.
# PATCH: files applied with `git apply` inside WORKDIR/src (paths start with ftr_parser/ or surfer/).
# Patches stay applied: before another set, delete WORKDIR/src/ftr_parser and `git checkout libsurfer` in src/surfer.
# Needs rustup's wasm32-unknown-unknown target, git, curl, and the network on the first run.
set -euo pipefail
work=$(realpath "$1"); shift
here=$(cd "$(dirname "$0")" && pwd)
patches=(); for p in "$@"; do patches+=("$(realpath "$p")"); done
mkdir -p "$work/src" "$work/dl" "$work/tools"
export CARGO_HOME=$work/cargo_home CARGO_TARGET_DIR=$work/target XDG_CACHE_HOME=$work/cache
export CARGO_BUILD_JOBS=${CARGO_BUILD_JOBS:-6}
export RUSTC_WRAPPER= # a compile cache would leave a daemon in the job, holding its memory reservation
if [ ! -d "$work/src/surfer" ]; then
  git clone -q https://gitlab.com/surfer-project/surfer.git "$work/src/surfer"
fi
git -C "$work/src/surfer" checkout -q 55124fa
git -C "$work/src/surfer" submodule update --init --recursive -q
if [ ! -d "$work/src/ftr_parser" ]; then
  curl -sSfL -o "$work/dl/ftr_parser.crate" https://static.crates.io/crates/ftr_parser/ftr_parser-0.3.0.crate
  want=$(grep -A3 '^name = "ftr_parser"' "$work/src/surfer/Cargo.lock" | sed -n 's/^checksum = "\(.*\)"/\1/p')
  if [ -n "$want" ]; then echo "$want  $work/dl/ftr_parser.crate" | sha256sum -c -; fi
  tar -xzmf "$work/dl/ftr_parser.crate" -C "$work/src"
  mv "$work/src/ftr_parser-0.3.0" "$work/src/ftr_parser"
fi
if ! grep -q '^\[patch.crates-io\]' "$work/src/surfer/Cargo.toml"; then
  printf '\n[patch.crates-io]\nftr_parser = { path = "../ftr_parser" }\n' >> "$work/src/surfer/Cargo.toml"
fi
for p in "${patches[@]}"; do (cd "$work/src" && git apply "$p"); done
if [ ! -x "$work/tools/trunk" ]; then
  curl -sSfL -o "$work/dl/trunk.tgz" https://github.com/trunk-rs/trunk/releases/download/v0.21.14/trunk-x86_64-unknown-linux-gnu.tar.gz
  tar -xzf "$work/dl/trunk.tgz" -C "$work/tools"
fi
# as in Surfer's CI job pages_build; trunk fetches wasm-bindgen and wasm-opt into XDG_CACHE_HOME
cd "$work/src/surfer"
RUSTFLAGS="--cfg=web_sys_unstable_apis" "$work/tools/trunk" build --config=surfer/Trunk.toml index.html --release --public-url /dist --features accesskit
sed -i "s|/dist/|./|g" surfer/dist/index.html
