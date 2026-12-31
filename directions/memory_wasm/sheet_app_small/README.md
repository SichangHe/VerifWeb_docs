# sheet_app with a smaller memory: four data representation changes to IronCalc
(authored by agents unless marked 🧑)

Follows [sheet_app](../sheet_app/README.md). Dec 23. MB = 10^6 bytes; N rows × 10 columns pasted into an empty sheet.

The patches contain code of [IronCalc](https://github.com/ironcalc/IronCalc), commit 58279a3b, MIT or Apache-2.0; see [THIRD_PARTY.md](../../../THIRD_PARTY.md).

## What is here
- [patches/](patches): engine changes against IronCalc `58279a3b`, applied in order. The sixth adds the [proofs](PROOF.md) and changes no behavior. [app.patch](app.patch): one added line in the UI.
- `./build.sh OUT [N]` builds into `OUT/app` with the first N patches (default: all 6 and the [corrected cell store](../equiv_test/new/PROOF_NEW.md)) (`COUNT=1` adds a heap counter, [count.rs](count.rs)).
- `APP=OUT/app node memory.mjs N REPEATS`; behavior: `APP=OUT/app node replay.mjs check traces` in `../sheet_app`.
- `difftest/run.sh OUT 0 1000 80` (original against patched engine); then `python3 -I difftest/mutants.py OUT`.
- Set `CARGO_TARGET_DIR` and `CARGO_HOME` to scratch.

## The steps (cumulative)
- **B, send queue off, no saving credited.** The app has no peers, so it does not need the send queue. New `disable_send_queue()`, called once by the app; the default is unchanged, so the engine's sync still works.
- **1. Smaller paste temporaries.** Parse the text twice instead of holding all records; keep only old cells that exist, in target order ([old_cells.rs](patches/2-paste.patch)), not a map with a slot per target cell.
- **2. Compact undo diffs.** The undo and redo stacks hold a `PackedList`: a small slot per cell edit, one shared text buffer, other diffs boxed. Paste builds it directly; undo and redo unpack one diff at a time.
- **3. Denser cell rows.** A third row form for plain cells in consecutive columns: 16 bytes each, no stored column (before: 48).
- **4. Each string stored once.** The `HashMap<String, usize>` becomes a table of positions into the string list.

## Memory at N = 100k (measured)
Chrome headless, shared host; medians of 3 (live bytes: 1 run of the counting build). "after" and "peak" are the renderer's `anon` after and during paste.

| step | after | peak | Wasm | live | live peak |
|---|---|---|---|---|---|
| sheet_app | 656 | 726 | 616 | 420 | 559 |
| B | 510 | 580 | 470 | 273 | 415 |
| +1 paste | 372 | 442 | 332 | 273 | 288 |
| +2 diffs | 241 | 311 | 200 | 156 | 179 |
| +3 rows | 190 | 260 | 149 | 105 | 128 |
| +4 strings | 154 | 224 | 113 | 83 | 99 |

- **With the corrected cell store** ([why](../equiv_test/README.md); built by default since Dec 24): unchanged, 154 after and 224 peak, paste 1.34 s. 3 runs each, alternating with the version before it, no swap. All 10 recorded sessions behave as in the original app.
- Against B: `anon` after paste −70%, peak −61%, Wasm −76%, live −70%, live peak −76%.
- N = 10k, after / peak / Wasm / live / live peak: sheet_app 103/112/61/44/54; B 91/99/49/30/40; +1 81/89/39/30/31; +2 66/74/23/15/18; +3 61/70/18/10/13; final 59/67/15/9/12.
- Before paste all builds are at 43-44 `anon`, 2.1 Wasm. The `.wasm` file grew from 2.770 to 2.784 MB.
- Peak exceeds "after" by about 70 in every build from B on, while Wasm does not move then. Inference: browser-side copies of the clipboard text.

## Undo and redo of the paste (measured, 100k)
`anon` after undo / after redo / Wasm after two undo-redo rounds:
- sheet_app: 836 / 999 / 1309 (send queue on)
- B: 510 / 512 / 470
- final: 154 / 155 / 113
No step made a new peak: undo and redo peaks stay within 5 of the level after.

## Speed (measured; B to final, medians)
- Paste: 100k 2.1 to 1.34 s (most of it step 1: 1.45 s); 10k 167 to 136 ms.
- Undo: 100k 275 to 174 ms; 10k 30 to 20 ms.
- Redo: 100k 725 to 719 ms; 10k 68 to 70 ms.
- 100 scroll jumps with redraw: 1.66 s in every build. Frame-bound, so it only shows that no redraw exceeds a frame.

## Behavior checks
- Replay of sheet_app's traces: 10/10 identical for B and the builds with steps 1, 1-2, 1-3 and 1-4.
- Engine tests, all patches: 3403 passed, 1 failed, 7 ignored, plus 27 doc tests; the unpatched engine gives the same, same failure (`test_to_from_bytes::errors`, an error message).
- [Differential test](difftest/main.rs): random operations on both engines, comparing the whole workbook (as the original decodes each one's saved bytes), selection, undo/redo availability and results after every step, then undoing and redoing everything. Even seeds keep the send queue and replay both queues into two more models.
  - All patches, seeds 0-3999, 80 steps: 957,621 operations, no difference, no panic. Seeds 0-499 with 1, 1-2, 1-3 and 1-4 applied: 120,000 operations each, no difference.
- Planted bugs, each caught: old cells read in the wrong order; old value dropped from a packed edit; any cell popped from a packed row; string table growth losing a slot.
  - A fifth one survived and cannot be seen: not skipping old cells that are never asked for. The CSV reader drops rows of another length, so paste never skips.
- **Missed by this test:** small differences from the original in the cell store, found later by writing down exactly what must be equal ([list](PROOF.md)).
- **Order of copied cells:** the test fixes the order of the copied cells in both engines, so that runs can be compared ([sorted_paste.py](difftest/sorted_paste.py)); the app's patches leave it as it is.

## Which changes matter (judgment from the numbers)
Saving in peak `anon` / live peak at 100k: paste 138 / 127, diffs 131 / 109, rows 51 / 51, strings 36 / 29. **The first three are the ones to prove.**
- Tried and dropped: shrinking each pasted row's capacity saved 10 live but left Wasm and `anon` unchanged.
- All four look like things a tool could do elsewhere (stream instead of collect, box rare variants, small storage form of an enum, index instead of owned key). None drops data, limits undo or moves data out.

## What a proof must show
Written before the proofs. The four modules below are now verified with Verus ([PROOF.md](PROOF.md): theorems, trusted parts, what is not proven; [patches/6-verus.patch](patches/6-verus.patch)). What is listed as "Outside" remains unproven, except that the paste's push order is now proven.

**Paste, `user_model/old_cells.rs`.** If positions are pushed in strictly increasing (row, column) order, then `start_reading`, then `take` asked in strictly increasing order: `take(r, c)` returns the cell pushed at (r, c), or `None` if none was.
- Outside: the two CSV parses give the same records (the `csv` crate); the loop in `paste_csv_string` pushes exactly the existing target cells, and its order of queries increases.

**Diffs, `user_model/packed_list.rs`.** With the view a sequence of changes: `push` appends (given `fits`), `get(i)` returns element i up to `clone`, `len` is the length, `finish` changes nothing. Needs `ends` monotone and equal in length to `slots`, and the UTF-8 round trip, so that `unwrap_or_default` is unreachable.
- Outside: `PackedDiffs` in `history.rs` maps `Diff::SetCellValue` to and from `Change::Edit` (two short matches, worth proving too); `undo`/`redo` move the list between stacks; the apply functions now take an iterator; queued diffs are unpacked before encoding.

**Rows, `sheet_data/packed_row.rs`.** With the view a map from column to `Cell`, over `first_column .. first_column + len`: `single` and `from_cells` build that map (`from_cells` is `Some` exactly when nonempty, consecutive and all of packable kinds); `get`, `to_cells`, `cell_at`, `n_before` read it; `try_insert` inserts or returns the cell with nothing changed; `pop_at` removes only the last; `slide` shifts all keys. Core lemma: `unpack(pack(c)) == c`, numbers bit for bit.
- Precondition to state: column arithmetic stays within `i32` (sheet columns are at most 16384).
- To trust or specify: `f64::to_bits`/`from_bits`.
- Outside: `row.rs` chooses among the three row forms, converts between them (also for `&mut Cell`), iterates and displaces; `saved.rs` writes the same bytes through `to_cells`.

**Strings (fourth), `string_index.rs`.** If strings are only appended and each is inserted in order, `get(strings, t)` is the largest position holding `t`, else `None`. Trusted: the hasher is a function. Needs the load bound for `probe` to end.

For all: memory exhaustion and timing are outside "same behavior".

## Not measured or tested
- Memory of pasting over existing data, of formulas, styles, several sheets or large copies; other browsers, phones.
- The differential test uses small ranges, so large tables and very long diff lists are covered only by the measurements' visible-cell checks.
- Only the engine's `base` crate tests ran, not the importers' or bindings'.
