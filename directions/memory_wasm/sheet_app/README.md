# sheet_app: a spreadsheet on the unmodified IronCalc engine, and where its memory goes
(authored by agents unless marked 🧑)

Second test app for automatic memory shrinking plus proof (first: [shrink_try.md](../shrink_try.md)). Dec 23.

The patches contain code of [IronCalc](https://github.com/ironcalc/IronCalc), commit 58279a3b, MIT or Apache-2.0; see [THIRD_PARTY.md](../../../THIRD_PARTY.md).

## The app
- All Rust: IronCalc `base/` at commit `58279a3b` (git dependency, public `UserModel` API), Dioxus 0.7 web UI, [src/main.rs](src/main.rs). No JavaScript beyond wasm-bindgen's glue and a 2-line loader.
- Virtualized grid (A-Z, 1,048,576 rows, visible cells only), mouse and arrow selection, formula bar, recalculation, TSV paste, copy, undo/redo, sheets, column widths.
- The app has no peers, so it does not need the send queue, and it does not call `flushSendQueue`. Step B of [sheet_app_small](../sheet_app_small/README.md) turns the queue off.
- Left out: styles and number-format colors, saving, row resizing, cut, rich clipboard, columns past Z (pasted data is stored, not shown).

## Run
`timeout` and a scratch `CARGO_TARGET_DIR` advised; `. ../rewrite_try/env.sh` first.
- `./build.sh` writes `pkg/`
- `node replay.mjs record traces`, later `APP=other_dir node replay.mjs check traces` (dir with `index.html`, `pkg/`)
- `node memory.mjs N REPEATS`
- `attribution/run.sh EMPTY_DIR`, then `APP=EMPTY_DIR/app node memory.mjs N`: counting allocator plus [engine.patch](attribution/engine.patch), which frees one structure at a time and logs the live heap at points inside paste

## Behavior (measured)
- 10 seeds of 60 random actions, recorded then repeated: 10/10 identical at every step. No console warnings, errors or panics in the recorded runs.
- Compared after each step: visible cells (address, text, selection marks, position, width), name box, formula bar, tabs, undo/redo enabled, scroll, copied text.
- Not compared: pixels, the engine state off screen, `flush_send_queue` bytes, timing. "Same" means same on these runs, not proven.
- The baseline traces are in the git-ignored `traces/`.

## Memory (measured)
Chrome headless, shared host, MB = 10^6 bytes. N rows × 10 columns, half strings, half numbers, all strings distinct. `anon` = renderer's private resident memory after forced GC; medians of 3.

Each line: N = 0 / 10k / 100k.
- `anon` after load: 43.5 / 43.4 / 43.3
- `anon` after paste: - / 103.5 / 655.9
- `anon` peak during paste: - / 112.3 / 725.9
- Wasm size after paste: 2.1 (at load) / 61.4 / 615.6
- live heap after paste: 0.48 (at load) / 44.2 / 419.5
- live heap peak: 0.52 (at load) / 54.2 / 558.7

- Before paste, Wasm size is 2.1 in every run. Live heap is from one run of the attribution build (its `anon` and Wasm size agree with the normal build).
- Paste takes 0.25 s (10k) and 2.6-3.0 s (100k). `anon` peak is polled every 10 ms.
- `anon` after paste is Wasm size plus about 40: freed pages stay resident and Wasm memory never shrinks. **So resident memory follows the peak during paste, not what stays live.**

## Live heap after paste, by structure (measured; 10k / 100k)
- send queue: 14.6 / 146.9
- undo history: 17.6 / 151.6
- cells: 8.0 / 79.6
- strings: 3.5 / 41.0 (`Vec<String>` 1.6 / 14.7, lookup `HashMap` 1.9 / 26.3)
- everything else (UI, Dioxus, empty engine): 0.48 / 0.48
- paste temporaries: 0 after paste. At the 100k peak: `old_values` map 102.8, `records` 24.5, the text's Rust copy 11.9

At 100k, per cell: a diff list is a 96-byte slot, a 40-byte box holding `None`, and 11 bytes of text. A cell is a 48-byte entry, in a `Vec` of capacity 16 for 10 cells.

## Waste by kind (100k; classification is judgment)
**Send queue (not needed without peers; no credit for a representation change)**
- send queue: 146.9 of 419.5 live, and of the 558.7 peak. Nothing reads it in this app.
- Undo and redo also add to it. Measured at 10k: live 44 → 129 MB over 3 undo+redo pairs, Wasm 61 → 162. At 100k that would be about +147 per step (extrapolated).
- The undo history has no depth limit. It is reachable through Undo.

**Representation**
- spare capacity: cell rows 28.8; undo list 4.7 (the queue's clone is exact)
- padding: diff slots 96 per list; 48-byte cell entries
- duplicates and empties: every string twice (8.4); boxes of `None` 40 per list; `old_values` holds a million `None`

## Top 3 representation changes (estimates; none implemented)
Savings are live bytes at the 100k peak; resident saving is about 1.1 times that (Wasm size / live peak now). They ignore fragmentation and a possible new peak elsewhere.

**1. Compact undo diffs.** About 210 MB with the queue as is, 105 with the queue turned off.
- Estimate: box rare `Diff` variants and use `Option<Box<Cell>>`, so about 43 bytes per cell instead of 147. A block diff per paste (about 15) would save about 260 / 130.
- Code: `history.rs`, `undo_redo.rs` (1,279 lines), and the 9 other `user_model/` files that build a `Diff`.
- Interface: `Diff` is crate-private, but `flush_send_queue` encodes it with `bitcode`; those bytes go to peers.
- Proof: undo and redo of the compact form give the same model state as the old list, and the encoded queue is byte-identical.

**2. Smaller paste temporaries.** About 127 MB, peak only.
- Keep only existing old cells in target order (none for an empty target; up to about 48 MB if full), and parse the text twice instead of holding `records`.
- Code: `paste_csv_string` alone (about 110 lines). Interface: none; same model and diff list.
- Proof: at each target cell, the old value used equals the one before clearing; both parses yield the same records.

**3. Denser cell rows.** About 29 MB (exact capacity) to 65 MB (packed typed rows, 12-16 bytes per cell).
- Code: `sheet_data/` (about 900 lines). Interface: `SheetData`'s methods, except `cell_mut`, which hands out `&mut Cell` (6 call sites outside must become write-back).
- Proof: rows still behave as a map from column to `Cell`, with the same iteration order and the same saved bytes. Exact capacity alone needs almost nothing.

Fourth: store each string once, with an index-keyed table: about 21 MB.

Together, 1-3 might take the 559 MB peak to about 160 (210 + 127 + 65 removed; estimate). Turning the queue off alone removes 147.

## Corrections to targets.md section 1
- About 550 bytes per cell: here 616 of Wasm, 559 live at peak, 420 live after. Their 522 MB was MiB (547 MB), on the hosted app, another version.
- Two diff copies, about 260: 298.
- "`Box<Option<Cell>>` about 48 bytes": 40 on wasm32; `Cell` is 40 and a row entry 48. The test's bound of 48 is not the wasm32 size.
- Paste temporaries about 100: 127, mostly `old_values`, plus 12 of text.
- Strings about 50: 41 per cell (82 per distinct string). Cell storage about 77: 80, as estimated.
- The compact `Numbers` row is not used after paste even for all-number data (measured at 10k): paste first fills the target with empty cells.
- Sharing one list between history and queue: 147, not 130. Turning the queue off saves the same, so we count no saving for it.
- targets.md does not mention that undo and redo also add to the queue.

## Not tested
- Memory with formulas, styles, several sheets, edits, or repeated pastes; undo memory at 100k; copy of a large range
- Attribution is one run per N; the 0.48 MB of UI and framework is not split
- Allocator headers and free space (615.6 Wasm - 558.7 live peak - static and stack) are not split
- Real GPUs, other browsers, phones; typing faster than the replay's one key per rerender
