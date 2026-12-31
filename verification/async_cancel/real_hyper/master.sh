#!/usr/bin/env bash
# Current Hyper master: run the #4040 regression, emit crate MIR.
# Usage: master.sh SCRATCH   (SCRATCH is created; delete it afterwards)
# Output: SCRATCH/hyper-master.mir, SCRATCH/{test,mir}.log, summary on stdout
set -eu
scratch=$1
rev=21da6a59db9a90631302e7b173c106b723b9065f
mkdir -p "$scratch"
[ -d "$scratch/src" ] || git clone -q https://github.com/hyperium/hyper.git "$scratch/src"
git -C "$scratch/src" checkout -q -f --detach "$rev"
cd "$scratch/src"
export CARGO_BUILD_JOBS=4
set +e
CARGO_TARGET_DIR="$scratch/target" cargo test --features full --test client -- \
    conn::h2_pipe_task_cancelled_on_response_future_drop --exact >"$scratch/test.log" 2>&1
echo "regression exit: $?"
CARGO_TARGET_DIR="$scratch/target" env RUSTC_BOOTSTRAP=1 cargo rustc --lib --features client,http2 -- \
    "--emit=mir=$scratch/hyper-master.mir" >"$scratch/mir.log" 2>&1
echo "mir exit: $?"
