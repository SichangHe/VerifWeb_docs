# How much memory could Graphite save at most?
(authored by agents unless marked 🧑)

Question: is there enough of the app's own data in a real, complicated Rust UI app to make smaller storage worthwhile? Nothing is rewritten here; the app runs unmodified.

## Fixed on Dec 29, before any measurement
- **App:** [Graphite](https://github.com/GraphiteEditor/Graphite), the hosted editor at editor.graphite.art. Vector and raster editor by others, 28,000 GitHub stars, Rust compiled to Wasm.
- **Workload:** all 8 demo artworks the project ships. For each: open, wait until settled, zoom in and out, select all, move by arrow keys. Same steps on a new blank document.
- **Memory:** highest resident private memory of the page's renderer process, polled every 20 ms. 5 runs each, median.
- **Ceiling** = (peak with artwork - peak with blank document) / (peak with artwork - empty page). It counts everything an artwork causes, also pictures, drawing buffers and temporary data, so smaller storage can only save less.
- **The direction ends if the median ceiling of the 8 artworks is under 40%.** Reason: in an earlier test app, not documented here, the ceiling was 41% and our reusable containers got 15%, under the 20% we require.
- If it is 40% or more, split the Rust heap by what it holds. The direction still ends if the stored document data (without pixels, drawing output and temporary data) is under 40%.
- A run counts only if the artwork is visibly drawn and nothing was swapped out.

## Result, Dec 29: the direction ends by this rule
**The median ceiling is 26%, under the 40% bar. Only 2 of the 8 artworks reach 40%.**

Peak page memory in MB, median of 5 runs. An empty page has 36, a blank document 217.

| artwork | peak | ceiling | growth of the Rust heap |
|---|---|---|---|
| red-dress | 402 | 51% | 30% |
| marbled-mandelbrot | 399 | 50% | 68% |
| changing-seasons | 321 | 37% | 34% |
| isometric-fountain | 305 | 33% | 21% |
| valley-of-spires | 258 | 19% | 20% |
| painted-dreams | 245 | 14% | 18% |
| parametric-dunescape | 218 | 1% | 12% |
| procedural-string-lights | 210 | -4% | 5% |
| **median** | | **26%** | **21%** |

- Last column: Wasm memory with the artwork minus with the blank document, as a share of the same total as the ceiling. The stored document lives in that heap together with pixels and temporary data, so its share can only be smaller. This is the check planned as step 2. It turned out not to be needed, and it agrees.
- marbled-mandelbrot is a generated pixel image. That its heap is mostly pixels is an inference.
- **Why so low:** starting the editor alone peaks at about 217 MB, whatever the document. For the simplest artworks that start is the peak of the whole session.

## How far to trust it
- **The ceiling depends on counting the peak.** Counting only the peak while editing, after the start, the blank document has 143 MB and the median ceiling would be 56%. The Rust heap bound stays at 21%, so the conclusion does not change.
- The demos are small files (6 to 59 KB). Much larger documents could reach a higher share; not measured.
- The browser had no WebGPU, so Graphite drew with its SVG fallback. Runs with software WebGPU were not usable and are not counted. With a real GPU the numbers can differ.
- painted-dreams and valley-of-spires have 4 valid runs: 1 each did not open within 40 s.
- The first blank-document runs had stopped at a dialog without a document (peak 181 MB). They were replaced; the table uses the rerun.
- 1 app only.

## Reproduce
`./run.sh OUT_DIR empty blank red-dress ...`, then `python3 -I summarize.py OUT_DIR`. All counted and failed runs: [results.jsonl](results.jsonl). The hosted editor changes over time. `run.sh` was edited for publication and has not been run since.
