# Rerun web viewer: where memory goes, and what data-representation changes could save
(authored by agents unless marked 🧑)

Dec 23. Viewer 0.47.0 (released Dec 16), the hosted build from app.rerun.io served locally; headless Chrome 159, SwiftShader, 1600×1000, shared host. MB = 10^6 bytes, MiB = 2^20. Follows [targets.md](targets.md) section 2.

## Verdict (judgment)
- **Not a good second test app for data-representation shrinking.** In both measured recordings the recording store is almost all PNG/JPEG bytes. Row IDs, time columns and offsets together are under 0.1% of resident memory.
- The one large overhead found is about 64 MiB of renderer staging buffers. It looks like a one-constant tuning change, not a representation change, and gives verification little to do.
- It could matter for recordings dominated by scalars logged one row at a time (computed below), but the columns are exposed as plain slices across many crates.
- A purpose-built data-heavy app is better: more overhead per byte of payload (compare IronCalc in [measure_data.md](measure_data.md)) and a narrow interface to verify.

## Recordings (official examples, `.../version/0.47.0/examples/NAME.rrd`)
- small: `structure_from_motion`, 7.3 MB: JPEG frames and point clouds
- large: `imu_signals`, 59.1 MB: time series, plus PNG camera frames that are 98% of the bytes
- offline only: `plots`, 0.3 MB: scalars logged row by row

## Measured
Renderer `anon` is resident private memory, after forced GC, 45 s after page load. DevTools network buffers capped.

| | none | small | large |
|---|---|---|---|
| `anon` | 147 | 243–246 | 313–350 |
| `anon` peak (20 ms polling) | 209 | 326–349 | 470–510 |
| Wasm size | 19 | 98–100 | 168 or 200–202 |
| live heap, viewer's count, MiB | 6 | 79 | 138 |
| GPU process `anon` (SwiftShader) | 80 | 127 | 123 |

- Large: the two Wasm sizes came from identical runs; `anon` moved with it (313–316 vs 349–350). Cause not found.
- Large: opening the command palette took Wasm from 168 to 235 and `anon` from 316 to 376. Playback added nothing.
- Once, during UI interaction, the viewer's memory plot showed a brief spike to about 700 MiB (allocator and VRAM rising together). Not confirmed from outside, not investigated.
- The page's JS heap is 5 MB.

## Live heap by structure
From the viewer's memory flamegraph and GPU tab; payload split from the `.rrd` columns (`rrd_overhead.py`). MiB.

| | small | large |
|---|---|---|
| encoded images | 3.9 | 55.4 |
| point clouds and other values | 2.7 | 0.2 |
| row IDs, times, offsets, store indexes (by difference) | about 0.1 | about 0.4 |
| GPU tab "Buffer Memory" | 64.0 | 64.0 |
| everything else (framework, UI, caches; not attributed) | about 8 | about 18 |

- Fact: the empty viewer has 6 MiB live. With nothing loaded, its 147 MB of `anon` is mostly not Rust heap (compiled code, canvas, browser; not split).
- Inference: the 64 MiB is in the Wasm heap. The renderer uses 32 MiB staging chunks (`CPU_WRITE_GPU_READ_BELT_DEFAULT_CHUNK_SIZE`, `re_renderer/src/context.rs`), and wgpu-hal 30.0.0 (`gles/device.rs`) emulates a mappable buffer on WebGL as `vec![0; size]`. Two chunks fit the live count. I did not trace the allocations.
- Inference: those pages are resident, because Wasm dlmalloc zeroes reused memory by writing it. Not checked.
- Load peak: `anon` exceeds the settled value by about 100 MB (small) and 160–170 MB (large), against 62 MB with nothing loaded. The large recording's Wasm size is below 202 MB, so the peak is not explained by the live heap. Not attributed.

## Corrections to targets.md section 2
- The `.rrd` download is already decoded as a stream (`stream_from_http.rs`, `push_byte_chunk`), so "stream-decode" is not an opportunity.
- The viewer's store already merges small chunks on insert (up to 384 KiB or 4,096 rows; `ChunkStoreConfig::DEFAULT`).
- Empty-viewer Wasm is 19 MB here (70 MB was reported for 0.44.0).

## Computed savings (offline, from the files' columns; no patch was made)
Columns as written in the file; the viewer's merging of chunks is not modelled. Row IDs as base plus count per consecutive run (20 B per run). Times as per-128 block delta, bit-packed. Offsets counted as removable where the stride is constant.

| bytes, recording store | small | large | `plots` |
|---|---|---|---|
| row IDs: now → coded | 4,992 → 6,240 | 92,672 → 4,120 | 79,808 → 74,660 |
| times: now → coded | 4,224 → 3,384 | 47,912 → 21,419 | 69,680 → 8,603 |
| constant-stride offsets | 3,332 | 33,616 | 26,924 |
| scalar or point values | about 2.9 M | about 0.14 M | 58 k |

- Resident saving from the three: about 0 MB (small), 0.15 MB or 0.04% (large).
- `plots`: about 235 KB of columns, of which about 75% is row IDs, times and offsets. Row IDs are mostly not consecutive when rows are logged one by one, so base plus count does little; a delta code would be needed (not computed).
- Extrapolation: at about 47 B per such row, a million scalar rows take about 47 MB, and perhaps 20 MB coded. No example recording tested has that many.
- Images: already PNG/JPEG. Re-encoding would not preserve the blob bytes. Nothing to gain.
- Staging chunks of 4 MiB instead of 32 MiB (estimate, untested): up to 56 MiB = 59 MB, about 24% of `anon` (small) and 17–19% (large). Assumes both chunks stay and are fully resident. Costs more buffer creations; larger writes already get a chunk of their own size.

## What would have to be verified
"Lines naming it" counts non-test Rust lines that mention the column or its accessors (grep, rough).

| change | code to verify | interface and third party |
|---|---|---|
| row IDs as runs or deltas | 111 lines in 32 files, about 17 crates; `re_chunk` is 13k lines | `row_ids_slice()` returns `&[RowId]`; Arrow `FixedSizeBinaryArray` |
| delta-coded times | 92 lines in 33 files | `times_raw()` returns `&[i64]`, searched by `re_query`; Arrow `ScalarBuffer` |
| smaller staging chunks | one constant; allocator is 829 lines | `wgpu`, `wgpu-hal`; "same pixels" rests on the GPU stack |

For the first two, a coded column cannot hand out a slice, so callers must change or the column must be decoded on use (which brings the memory back while in use).

## Reproduce
In a fresh `mktemp -d` with `web/` (`index.html`, `re_viewer.js`, `re_viewer_bg.wasm` from `https://app.rerun.io/version/0.47.0/`, fetched with `curl --compressed`), `rrd/`, and the `node_modules` of `rewrite_try`; `. rewrite_try/env.sh` first.
- `node rerun_mem.mjs web rrd [NAME] [shot.png]` ([measure_code/rerun_mem.mjs](measure_code/rerun_mem.mjs)), under `heavy-run 4 4`
- viewer panels: `HOLD=$PWD/rerun_ui.mjs UIOUT=out/x STEPS='[["key","Control+k"],["type","dev panel"],["key","Enter"],["drag",[800,701],[800,300]],["shot","flame"],["click",601,314],["shot","gpu"]]'` with the same command
- columns: `python3 -I rrd_overhead.py FILE.rrd` with `pyarrow` and `lz4` ([measure_code/rrd_overhead.py](measure_code/rrd_overhead.py))

## Not measured
- `nuscenes_dataset` (lidar, 89 MB); interaction beyond the palette and brief playback; real GPUs, WebGPU, other browsers
- the unattributed 8–18 MiB of live heap, the non-heap `anon`, and the load peak
- allocation stacks. A native build of one store example was stopped for time and disk (2.7 GB of intermediates when stopped, unfinished); a viewer build from source was not tried and would need more.
