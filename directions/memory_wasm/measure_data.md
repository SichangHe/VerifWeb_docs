# Where memory goes in data-heavy web apps (measured)
(authored by agents unless marked 🧑)

Question: in data-heavy web apps (editors, spreadsheets, maps), how much tab memory is app data, versus DOM, framework state, and the JS engine/runtime? This decides whether automatic data-structure shrinking for Rust/Wasm apps is worthwhile. Follows [measure.md](measure.md), which found app data ≲1% of memory in TodoMVC.

## Takeaways

- In data-heavy apps, data and structures derived from it dominate: 51–82% of renderer memory at the largest sizes, in 4 of 5 apps. TodoMVC's picture (DOM dominates) does not carry over.
  - reason: these apps draw on canvas/WebGL, so DOM stays small: Blink GC + PartitionAlloc ≤13 MB in the spreadsheets, 51 MB in Excalidraw; MapLibre's 163 MB is PartitionAlloc, which also holds non-DOM buffers
- In-memory data is far larger than its compact form (fact for the apps measured):
  - IronCalc (Rust/Wasm spreadsheet): ~550 B/cell in Wasm vs ~12 B/cell as text, 46×
  - MapLibre (JS map): ~11 KB per polygon in its worker heaps vs ~250 B as GeoJSON, 45×
  - x-spreadsheet (JS spreadsheet): ~67 B/cell vs ~29 B/cell as JSON, 2.3×
  - Rerun (Rust/Wasm data viewer): Wasm grows 1.4–1.5× the recording file size
  - Excalidraw (JS whiteboard): memory grows ~9× the element data (32 MB vs 3.7 MB at 10k elements)
- Being Rust/Wasm does not make data lean: IronCalc uses ~8× the per-cell memory of the JS x-spreadsheet
  - caveat: IronCalc stores more per cell (formula engine, styles, maybe undo history); I did not separate these
- Wasm linear memory is a big fixed cost too: Rerun's empty viewer already holds 70 MB of Wasm
- Conclusion (opinion): shrinking data structures is worthwhile for data-heavy apps; the 2–46× overheads leave room. Open question: how much of the overhead is derived structures (indexes, tiles, caches, undo) that the app needs for speed, rather than waste. A verified optimization must trade memory against that speed.

## Apps and workloads

Data size N grows; each run is a fresh headless Chrome profile.
- Excalidraw, https://excalidraw.com (JS, React, canvas): N rectangles each with a bound text label (2N elements) seeded into its localStorage scene, then reload. N ≤ 5,000: N = 20,000 exceeded the localStorage quota.
- IronCalc, https://app.ironcalc.com (Rust engine compiled to Wasm, React UI, canvas): paste a tab-separated table of N rows × 10 columns into A1 (half strings like `item 12-0 text`, half numbers).
- x-spreadsheet 1.x, https://myliang.github.io/x-spreadsheet/ (JS, canvas): its own `xspreadsheet.js` on a blank page, `loadData` with the same N × 10 table.
- MapLibre GL JS 4.7.1 (JS + WebGL, GeoJSON tiled in web workers): page with the MapLibre demo basemap plus N small square polygons with 3 properties in one GeoJSON fill layer.
  - this page is mine, not a real deployed app
- Rerun viewer 0.44.0, https://app.rerun.io (Rust/Wasm, egui on canvas): open official example recordings (`.rrd`) by URL: none, `plots`, `dna`, `structure_from_motion`, `imu_signals`, `nuscenes_dataset`. `arkit_scenes` timed out at 5 min.
- not done: Graphite (Rust/Wasm vector editor): I found no scripted way to load N shapes

## Method

- harness: [measure_code/data_apps/run.mjs](measure_code/data_apps/run.mjs); same Chrome memory-infra dump and PSS readout as measure.md, after 3 forced GCs
- Wasm linear memory: hook `WebAssembly.instantiate*`/`Instance`/`Memory` before page load, sum `buffer.byteLength`
- app data in JS apps: heap growth when a `structuredClone` of the model is kept alive (model = Excalidraw's element array, x-spreadsheet's rows object, MapLibre's GeoJSON on the main thread)
  - measures the raw data only, not derived structures (indexes, render caches, undo)
- app data in Wasm apps: not separable from the rest of linear memory; Wasm size is an upper bound, the text/recording size a lower reference
- "compact form": serialized size (TSV text, JSON, or downloaded `.rrd` bytes)
- one run per point; expect a few MB noise
- raw data: [measure_code/data_apps/results.jsonl](measure_code/data_apps/results.jsonl); summary script `summarize.py`
- [measure_code/data_apps/sweep.sh](measure_code/data_apps/sweep.sh) was edited for publication and has not been run since

## Numbers

MB = MiB. "Renderer" = renderer-process PSS. "DOM" = Blink GC + PartitionAlloc. GPU process is separate and not in renderer.

IronCalc (Rust/Wasm), N rows × 10 cells
- N = 0: renderer 117, Wasm 1.4, V8 7.9, DOM 12
- N = 10k: renderer 166, Wasm 51, text 1.1
- N = 50k: renderer 380, Wasm 262, text 5.6
- N = 100k: renderer 637, Wasm 522 (82%), V8 7.9, DOM 13, text 11.3

x-spreadsheet (JS), N rows × 10 cells
- N = 0: renderer 50, V8 4.2, DOM 3.4
- N = 100k: renderer 116, V8 61, data clone 64 (55% of renderer), DOM 5, JSON 27.5

MapLibre (JS), N polygons
- N = 0: renderer 138, V8 46 (workers 39), DOM 75
- N = 10k: renderer 228, V8 workers 129, data clone 4.8
- N = 100k: renderer 1,437, V8 workers 1,141 (79%), V8 main 41, data clone 48, DOM 163, GeoJSON 24.6; GPU process 160 (vs 114 at N = 0)

Excalidraw (JS), N labeled rectangles
- N = 0: renderer 109, V8 10, DOM 32, malloc 55
- N = 5k: renderer 141, V8 28, data clone 3.7 (2.6%), DOM 51, malloc 89, JSON 4.8

Rerun (Rust/Wasm), example recording
- none: renderer 209, Wasm 70
- `plots` (0.3 MB rrd): renderer 226, Wasm 81
- `structure_from_motion` (7 MB): renderer 254, Wasm 92
- `imu_signals` (56 MB): renderer 304, Wasm 155
- `nuscenes_dataset` (90 MB): renderer 391, Wasm 199 (51%)

## Caveats

- IronCalc's and MapLibre's huge factors include derived state; I don't know how much is needed (e.g. MapLibre pre-tiles GeoJSON in workers; IronCalc may keep paste undo data)
- Excalidraw's growth beyond the element data (V8 +18, PartitionAlloc +15, malloc +34 MB) is unattributed; candidates: shape/render caches, history
- desktop headless Chrome on Linux with SwiftShader; real GPUs move canvas/WebGL memory elsewhere
- `.rrd` files may be compressed, so the Rerun ratio may overstate overhead
- hosted apps change over time; versions are as served on 2026-11-29
