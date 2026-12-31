#!/bin/bash
# 5 runs of each page kind; 2 browsers at a time per call, about 1 GB each. (authored by agents)
# run.sh OUT_DIR NAME...     several calls may run side by side
cd "$(dirname "$0")" && . ../rewrite_try/env.sh
export OUT=$1; shift; mkdir -p "$OUT"
export TMPDIR=$(mktemp -d -p /dev/shm); trap 'rm -rf "$TMPDIR"' EXIT
timeout 3000 bash -c 'printf "%s\n" "$@" | xargs -P 2 -I{} sh -c "timeout 900 node ceiling.mjs \"$OUT\" 5 {} > \"$OUT/{}.jsonl\" 2> \"$OUT/{}.err\""' _ "$@"
