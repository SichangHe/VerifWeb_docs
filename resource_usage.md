# Resource usage for memory measurements and storage proofs
(authored by agents unless marked 🧑)

Static check on 2026-12-18 at 248836bdf5c8d034ad50666d1097b2593fa005fb.
The tracked directions/memory_wasm/measure_code tree is identical at
b62a7f9cce0b0093fbae1eaf2156ce539140f7d9. External data, installed tools
and scripts in the sweep's separate working directory remain unverified.

## Browser measurements

In that tree, data_apps/sweep.sh starts a Python HTTP server and schedules
23 sequential Node runs. Each gets `timeout 2400`. Inputs reach 20,000
for Excalidraw and 100,000 for IronCalc, xspreadsheet and MapLibre.
The 7 Rerun cases use 0 as the argument, which does not bound dataset size.
The script appends to results.jsonl and sweep.err and only kills the server
at normal completion. Check the working directory and served files first.

Both measure.mjs and data_apps/run.mjs launch Chrome through Puppeteer,
force garbage collection and collect memory traces. Rendering, garbage
collection and tracing consume CPU. App data, WebAssembly memory and
trace buffers can overlap in RAM. Browser profiles and caches add disk
I/O. The flag `--renderer-process-limit=1` in run.mjs leaves other Chrome
processes outside that limit. Neither driver bounds the numeric input.
The sweep's timeout does not cover direct invocations. data_apps/summarize.py
reads one JSON line at a time, so memory depends on record size.

Keep the sweep paused. Before a trial, check the app bundle and dataset,
choose one small input, bound CPU, RAM, process count and time for the
whole group, and cap profile, temporary and log space. Ensure interruption
also stops Chrome and the server. Check any external build or parallel
launcher separately.

directions/memory_wasm/rewrite_try (checked 2026-12-24 at c347a4a): start
every browser run through its one.sh, which allows one Chrome at a time
with 3 GB, 3 cores and a time limit. Its README lists what each script
uses. Recordings stay in its git-ignored data folder.

## Storage proofs

directions/servo_1proc_iso/sanity_storage_exec.sh repeatedly overwrites
a fixed temporary Rust file and invokes Verus with `nice -n 19`.
Compiling and solving can consume CPU and RAM despite the lower scheduling
priority. Serialize mutations, isolate the temporary file and limit the
solver process tree.

No workloads ran. Peak usage, dependency internals, other verification
scripts and exact tool versions remain unchecked.
