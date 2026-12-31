#!/bin/bash
# Nothing bounds the memory, CPU or disk of the whole sweep.
# Usage: DATA=dir sweep.sh   dir holds site/ and a copy of run.mjs
cd "${DATA:?}" || exit 1
export PORT=18731
(cd site && exec python3 -m http.server $PORT >/dev/null 2>&1) & srv=$!
run() { timeout 2400 node run.mjs "$@" >> results.jsonl 2>> sweep.err || echo "FAIL $RRD $*" >> sweep.err; }
for n in 0 1000 5000 20000; do run excalidraw $n; done
for n in 0 10000 50000 100000; do run ironcalc $n; run xspreadsheet $n; run maplibre $n; done
RRD= run rerun 0
for r in plots imu_signals dna structure_from_motion arkit_scenes nuscenes_dataset; do RRD=$r run rerun 0; done
kill $srv
