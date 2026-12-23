# surfer_app: Surfer's FTR transaction viewer as a third test app
(authored by agents unless marked 🧑)

Dec 23. Baseline and frozen workload, written before any code change. Surfer `55124fa` (the hosted build of Dec 14), `ftr_parser` 0.3.0 from crates.io, unchanged. The git head of `ftr_parser` also says 0.3.0 but differs; cite the crate.

## Verdict
**Conditional (judgment): it clears the memory bar at 10^5 transactions, but the case for that workload is weak.** At 10^5 the parser's structures are 98 MB, 23% of app-controlled peak page memory (49% after settling). No user reports large FTR files; at 10^4 the share is 8%; and the web viewer cannot open the recorder's default (compressed) files. Take it as third app only if a workload nobody has reported is acceptable.
Sniffnet deserves the same check, starting with whether real captures hold enough connections; it has no browser build, so "page memory" would need another definition.

## Do people have large files? (read)
- **Producers:** MINRES [LWTR4SC](https://github.com/Minres/LWTR4SC) (the format's spec and writer), its [SystemC-Components](https://github.com/Minres/SystemC-Components) TLM recorders (default file type CFTR, compressed), and a few others ([ftr-io](https://github.com/kleverhq/ftr-io) lists a function-lifetime writer). Viewers: [SCViewer](https://github.com/Minres/SCViewer), impulse, Surfer.
- **One size report:** a [MINRES slide deck](https://workspace.accellera.org/document/dl/11993) compares 496.89 MB of SCV text, 60.06 MB of FTR, 8.02 MB compressed. I got the table only through a search tool's extract, not from the PDF text. No transaction or attribute counts.
- **Otherwise nobody reports large files.** No issue found in SCViewer's or Surfer's trackers (limited search). impulse's page says its FTR reader is "optimized for large, compressed datasets", without numbers. ftr-io benchmarks synthetic 1-1,000 MB files and claims 93.6% lower peak RSS than `ftr_parser`: someone cares, but it is not a user report.
- The real files found are tiny: `my_db.ftr` 1.9 KB, `test.ftr` 11 KB, `multicore.ftr` 18 KB ([Surfer issue 538](https://gitlab.com/surfer-project/surfer/-/work_items/538)).

## Frozen workload ([harness/src/gen.rs](harness/src/gen.rs); seed 20261223)
`harness gen tlm|lwtr N FILE`. Chunking, dictionary, block size (64 KiB) and relation flushing follow LWTR4SC `d02dcb2`.
- **Primary, `tlm`, N = 10^5** (10^4 for scaling): what SCC `d7ae92a`'s TLM socket recorder writes for blocking calls. 4 sockets, 8 streams, 24 generators (`ignore` unused). Each call gives 2 transactions (plain and timed), one `PARENT_CHILD` relation, and 9 `trans.*` attributes on both; the plain one adds `start_delay`, `end_delay`. So 10 attributes and 0.5 relations per transaction.
- **Values:** 7 integers or booleans, 3 enum names as strings (command, response, option); times in ps. Read/write 50/50, address random in 16 MiB, data random 32-bit, 0.1% errors.
- **Light check, `lwtr`, N = 10^5:** the calls of LWTR4SC's example: 1.67 attributes, 0.67 relations per transaction.
- **Why:** SCC records sockets without user code, so it is the likely source of large files. N makes an 8.8 MB file, well under the slide's 60 MB. 10^6 was not run: relation loading is quadratic (10^5 takes 13 s in Wasm).
- **Uncompressed, though SCC defaults to compressed:** `ftr_parser` does not decompress transaction blocks when loading from bytes (`ftr_parser.rs:200-204`), which is what the web app does. Every compressed file tried fails ("Incorrect major type!"), including the real `multicore.ftr`. So most default-SCC users cannot use the web viewer today (judgment). File sha256 prefixes: tlm `82432020` (10^4), `0b0dbe8a` (10^5); lwtr `064b1719`, `f76d795b`.

## Parser memory (measured; counting allocator, requested bytes)
MB = 10^6. `harness mem FILE` (64-bit) and [wasm_mem.mjs](wasm_mem.mjs) (wasm32, as in the browser). Live equals peak here.
| | tlm 10^4 | tlm 10^5 | lwtr 10^5 |
|---|---|---|---|
| file | 0.87 | 8.83 | 3.81 |
| live, 64-bit | 17.7 | 171.7 | 87.0 |
| **live, wasm32** | 10.06 | **98.06** | 45.85 |
| bytes per transaction | 1006 | 981 | 458 |
| attribute slots (32 B, capacity 16) | 5.12 | 51.2 | 12.8 |
| attribute names | 1.61 | 16.1 | 0.93 |
| attribute string values | 0.62 | 6.15 | 0 |
| relation copies in transactions | 1.24 | 12.73 | 12.96 |
| relation list | 0.29 | 2.44 | 4.34 |
| transaction slots | 1.18 | 9.44 | 14.16 |
| times (BigUint heap) | 0 | 0 | 0.66 |
The string dictionary, maps and the rest are under 0.02. The candidate report guessed 350 B per transaction with 4 attributes. Relations are partly attached twice: 127,366 copies for 50,000 relations instead of 100,000.

## Browser (measured)
Prebuilt app served locally, headless Chrome, software WebGL, shared host. Renderer `anon`, MB, medians of 3; settled (after forced GC) / peak (polled every 20 ms). Blank page: 35.8. *Loaded* = file parsed; *used* = every stream added, then zoom and pan.
| | tlm 10^4 | tlm 10^5 | lwtr 10^5 |
|---|---|---|---|
| empty app | 69 / 135 | 69 / 136 | 70 / 136 |
| loaded | 98 / 168 | 237 / **464** | 138 / 227 |
| used | 116 / 168 | 337 / 454 | 233 / 247 |
| Wasm size: empty, loaded, used | 9, 19, 33 | 9, 132, 252 | 9, 62, 185 |
- Loading takes 13 s (tlm 10^5) and freezes the page.
- At 10^5 the load peak is 227 MB above the settled value. **I did not attribute this.** It is larger with more data; Wasm memory growth copying is a guess.
- Drawing all streams adds 120 MB of Wasm at 10^5: not in the parser structures. Real files: `my_db.ftr` loads (73 / 152); `multicore.ftr` shows the parse error in the app's log.

## Verdict against the 20% bar
App-controlled = peak minus blank page = 464 - 36 = **428 MB** (tlm 10^5).
| measured share of parser structures | tlm 10^4 | tlm 10^5 | lwtr 10^5 |
|---|---|---|---|
| of app-controlled peak | 8% (10/132) | **23%** (98/428) | 22% (46/211) |
| of loaded, settled | 16% (10/62) | 49% (98/201) | 45% (46/102) |
**What shrinking could save at tlm 10^5 (estimates):**
- loose upper bound: the peak cannot fall below about the empty app's, so at most 464 - 136 = 328 MB (77%)
- removing all 98 MB of structures, counting nothing else: 23%
- a compact form of about 130 B per transaction frees about 85 MB live, about 107 MB of Wasm: **25%**, above the 20% bar by little. If the unexplained load peak shrinks with the data, much more. So the pass depends on the loader also avoiding temporary copies, and drawing memory is out of reach

## Who reads these fields, and the boundary (read)
About 50 lines in 5 files of `libsurfer/src` read the fields: `transactions.rs` 19, `drawing_canvas.rs` 12, `tooltips.rs` 10, `transaction_container.rs` 6, `wave_data.rs` 3 (regex count).
**Recommended module:** "bytes in, model out": `parse_ftr_from_bytes` plus read accessors, with old and new proven against one abstract value: time scale, last time, streams, generators, each a sequence of (ids, start, end, row, attributes, incoming, outgoing), and the relation list. Public fields must become accessors, so Surfer changes at those lines and the boundary is not literally unchanged.
**Observable besides function results** (`P/` = the crate's `src/`, `L/` = `libsurfer/src/`):
- public fields, all of them except `tx_block_ids` and `path`: `P/types.rs:686-886`; read at e.g. `L/transactions.rs:235-260`, `L/drawing_canvas.rs:584-653`, `L/tooltips.rs:111-145`, `L/transaction_container.rs:13` (`inner: FTR` is public)
- hand-written `PartialEq`, comparing ids only: `P/types.rs:696,710,725,743`; used at `L/drawing_canvas.rs:655`
- derived `Clone`, `Debug`, serde on every type: `P/types.rs:650-886`; `Default` on `FTR`
- **serde form is saved to disk:** `WaveData` is serialized and includes `focused_transaction: Option<Transaction>` (`L/wave_data.rs:55,86`; `L/state.rs:85`; `L/state_file_io.rs:263-265`); `Message::FocusTransaction` deserializes one (`L/message.rs:75,110`). Changing the fields changes state files. Batch commands also log `Debug` of `Message` (`L/batch_commands.rs:24`); no `Hash`/`Ord` on records, no `Drop`, no `size_of` or address use seen
**Original can panic, abort or loop** (lines in `P/`, read, not run):
- a huge or indefinite byte-string length: `vec![0; len as usize]` (`cbor_decoder.rs` `read_byte_string`)
- a huge or negative uncompressed size for dictionary, directory, relations: `ftr_parser.rs:108,125,225,542`; on file-path loading only, a negative block length makes `skip_byte_string` seek backwards, so parsing can loop for ever (`ftr_parser.rs:168,210`)
- Surfer unwraps a generator lookup per focused or drawn transaction (`L/transactions.rs:219`, `L/drawing_canvas.rs:550-569`)
- not a crash, but to preserve or fix: a definite-length directory drops its last entry (`ftr_parser.rs:263`); double-attached relations (`:442` and `:634`); drawing assumes end-time order (issue 538)
**Depends on hash map order:** `get_streams`, `get_generators`, `get_transaction` (duplicate ids) at `L/transaction_container.rs:19,34,39`; lookup by duplicate name `P/types.rs:911,932`; 3-field relations with a duplicated tx id (`ftr_parser.rs` `parse_rel`); the stream list on screen (`L/transactions.rs:332`).
**Will Verus take the code as it is? No (judgment, Verus not run).** `BigUint`/`BigInt`, `HashMap` keyed by newtypes, `lz4_flex`, a generic `Read + Seek` decoder, `while let` over `Result`, a closure that borrows the decoder mutably, `format!`/`String` errors, `f32` and serde derives each need edits or trusted stubs. The CBOR decoding itself is small and simple.

## Run
`heavy-run`, `timeout`, scratch `CARGO_HOME` and `CARGO_TARGET_DIR`; `. ../rewrite_try/env.sh`; in `harness/` run `cargo build --release`, and again with `--lib --target wasm32-unknown-unknown`. [browser.mjs](browser.mjs) needs the web app's `index.html`, `surfer.js`, `surfer_bg.wasm`, `integration.js`, `manifest.json` from app.surfer-project.org in one directory. It loads by `?load_url=` and types `scope_add STREAM` into the command prompt: `?startup_commands=` never runs after such a load (the "Downloading" status stays).

## Not tested
10^6 (memory would be near 1 GB of Wasm by scaling; loading about 100 times slower); the local file picker (same from-bytes path, by reading); native Surfer in a window; the 64 KiB relation flush against a real large file; clicking a transaction; other browsers; real GPU (software WebGL here, whose buffers are outside the renderer).
