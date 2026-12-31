# Proofs that the smaller data representations keep behavior
(authored by agents unless marked 🧑)

Verus 0.2026.12.06 on the engine crate itself, through [patches/6-verus.patch](patches/6-verus.patch). Dec 23.
The app is built from the same files Verus checks; `verus!` erases specifications and proofs.

**Known differences from the original (found Dec 24, after this proof).** The proof below says that a row acts like a map of cells. It does not say that the new module equals the original, and it does not:
- a non-number cell beyond column 16384 can survive an insertion or deletion of columns that would have dropped it; the app's own checks should prevent such cells
- `numbers_in_row_between` can return numbers where the original returns `None`; by reading, its one caller computes the same result either way
- cells come back as copies instead of references, and debug text differs

The random tests missed all of these. Details: [equiv_test/STATEMENT.md](../equiv_test/STATEMENT.md). A corrected version, proven against the same statement as the original, is in [equiv_test/new](../equiv_test/README.md); `build.sh` now builds the app with it. This file describes the version before the correction (`N=6`).

## Run it
- `./build.sh OUT`, then in `OUT/ic`: `cargo verus verify -p ironcalc_base` (use the `cargo-verus` beside `verus`).
- Result: 76 verified, 0 errors (plus vstd's 2368), about 70 s. No `assume`, no `admit`.
- The verified code is in `base/src/`: `user_model/{old_cells,packed_list,history}.rs`, `sheet_data/packed_row.rs`, `string_index.rs`.

## Theorems
Preconditions are marked **proven** (a verified caller meets it), **type** (only verified functions build or change the private state, and each keeps it), or **read** (unverified caller, checked by reading it).

### Old cells of a paste (`old_cells.rs`)
- `push` appends in order; `start_reading` keeps what is held at every position.
- `take(r, c)` returns exactly the cell held at (r, c), else `None`, and leaves every later position as it was. So strictly increasing queries each get what was pushed there.
- `collect(row, column, height, width, cell_at)` asks `cell_at` once per position of the rectangle, pushes in increasing order, and holds exactly those answers. The paste calls this.
- Preconditions:
  - pushes strictly increasing: **proven** (`collect`); `start_reading` once, after them: **proven** (`collect`).
  - queries strictly increasing: **read**. The paste loop counts columns up within a row and rows up; it stays inside the rectangle if the second CSV parse gives what the first gave.
  - `collect`: sizes not negative and `row + height`, `column + width` fit `i32`: **read** (the original loop computed the same sums).

### Undo diffs (`packed_list.rs`, `PackedDiffs` in `history.rs`)
- `PackedList` is a sequence: `push` appends one item and changes no other; `get(i)` gives item i back; `len` is the length; `finish` changes nothing.
- `PackedDiffs::push` then `get` gives the **same diff** (`same_diff`, `lemma_round_trip`). `to_diff_list` gives all of them, in order.
- "Same" means:
  - a `SetCellValue` kept compactly has equal sheet, row and column, a new value with the same characters (so the same bytes; capacity may differ), and no old cell, or a `clone` of the old cell;
  - every other diff, and an edit whose text would take the buffer past `u32::MAX` bytes, comes back as a `clone` of the diff.
- A `clone` is whatever the derived `Clone` of `Diff` or `Cell` returns. That it equals the original is not proven and not assumed.
- Preconditions:
  - `get(i)` needs `i < len()`: **proven** in `to_diff_list`, **read** in `undo` and `redo`.
  - a text that fits, for `PackedList::push`: **proven** (`PackedDiffs::push`).
  - well-formed list: **type**.

### Cell rows (`packed_row.rs`)
The row is a map from column to what a cell says: its kind, value and style, a number as its 64 bits.
- `unpack(pack(c))` is `c` for every packable kind, numbers bit for bit; `pack` is `None` exactly for the other kinds (`theorem_unpack_pack`).
- `single` and `from_cells` build the map of their arguments; `from_cells` is `Some` exactly when nonempty, consecutive and all packable.
- `get`, `cell_at`, `to_cells`, `column_at`, `len`, `first_column` read the map; `n_before(c)` counts the cells left of `c`.
- `try_insert` succeeds exactly when the cell is packable and the column is in the row or right after it, changing only that column and returning what was there. Otherwise it returns the cell and changes nothing.
- `pop_at` removes the cell only if it is the last; `slide(d)` shifts every column by `d`.
- The map's columns are exactly `first_column .. first_column + len` (`lemma_domain`).
- Preconditions:
  - `index < len()` for `column_at`, `cell_at`: **read** (`RowIter` checks it).
  - at most `i32::MAX` cells for `from_cells`, fewer for `try_insert`: **read** (a sheet has 16384 columns).
  - `slide` keeps columns in `i32`: **read** (`displace_columns` checks the last column against `LAST_COLUMN`).
  - every column is an `i32`: **type** (derived `Clone` copies it).

### String index (`string_index.rs`)
- `new`, `from_strings` and `insert` keep "the index is that of the first n strings".
- `get(strings, t)` then returns the largest position holding `t`, else `None`. `probe` and `grow` terminate.
- Preconditions:
  - at most 2^28 strings: **not proven**, nothing in the app checks it (memory would run out around there).
  - strings only appended, each inserted once in order, and the same list passed back: **read** (`model.rs`: `set_cell_with_string`, `from_workbook`, `new_empty`).

## Trusted
- Verus, Z3, rustc, erasure of `verus!`, and vstd's specifications of `Vec`, slices, `str` and integer types (not tested here).
- [verus_specs.rs](patches/6-verus.patch) and one function; `base/tests/verus_assumptions.rs` runs them natively (6 tests pass):
  - `Error::clone` returns the same variant (all 12 tried).
  - `f64::from_bits(b).to_bits() == b` (5 million patterns and every exponent's edges, x86-64 only, not Wasm).
  - `String::from_utf8` of a string's bytes is that string (every `char`, 100k random strings).
  - `to_vec` copies, `Vec::shrink_to_fit` keeps contents, `mem::replace` swaps.
  - `RandomState::new`: nothing is assumed of its result.
- `external_body` function, one: `hash_text`, because Verus has no specification for `hash_one`. Assumed: one hasher gives equal texts equal hashes (tested, 100k).
- `external_body` types, 24, opaque because the proofs never look inside: `FormulaValue`, `ArrayKind`, `SpillValue`, `Error`, `FromUtf8Error`, and what other `Diff` variants hold (`RowData`, `ColumnData`, `Row`, `Col`, `Style`, `Color`, `DateSystem`, `FocusOnOpen`, `Link`, `MergedCell`, `NamedFunction`, `SheetState`, `StyleIncludes`, `Theme`, `Worksheet`, `DisplacedFormula`, `AutoFilter`, `CfRule`, `NamedFunctionEntry`).
- `Cell` and `Diff` are not opaque: Verus reads their real variants.

## Engine code changed for Verus (same behavior)
- The paste's collection loop moved into `OldCells::collect`.
- `match` in place of `?`, `map` and `unwrap_or_default` on `Option`/`Result`; `as_str()` before `as_bytes`, `len` and `==`; a few `let`s.
- `hash_one` moved into `hash_text`; `vstd` added as a dependency of `base`.

## Not proven about the app
- **Row forms** (`row.rs`): choosing and converting between the three forms, iteration, `&mut Cell`, displacement. `saved.rs` writing the same bytes.
- **Paste** (`paste_csv_string`): the two CSV parses agreeing, which cells get pushed to the diff list and in what order, clearing, links, merges.
- **Undo and redo**: moving lists between stacks, the apply functions, the queue (and the switch that disables it).
- **Callers** marked **read** above, the rest of the engine, the UI.
- That the whole app behaves as before. Evidence for that is testing only: replay, engine tests, differential test.
- Memory use, speed, memory exhaustion, panics in unverified code.

## Size
Non-blank, non-comment lines: code as it was / lines added (specifications, proofs, `collect`).
- old cells 28 / 263; packed list 91 / 173; packed diffs 56 / 121; packed row 149 / 290; string index 74 / 555.
- shared trusted specifications: 122.
- Total: 398 lines of code, about 1,520 added.

## Planted bugs: all 12 rejected by Verus
- old cells: `take` misses the exact position; `start_reading` does not reverse; `collect` skips the first column.
- packed list: an edit's text starts at the wrong place; a boxed diff gets two end offsets.
- packed diffs: row and column swapped on the way out; the old cell dropped.
- packed row: number's high half shifted by 31; any cell popped; insert past the end accepted.
- string index: table grows only when empty; `get` returns position plus one.

## App unaffected
Run with all six patches.
- `build.sh` builds it, with `vstd` compiled into the Wasm build.
- `replay.mjs check` on sheet_app's traces: 10/10 the same.
- Memory at 100k rows, 3 runs: `anon` 154-155 MB after paste, 224 peak; Wasm 113. Paste 1.30-1.36 s. As before the proofs.
- Engine tests, `--release`: 3403 pass, 1 known failure (`test_to_from_bytes::errors`), 7 ignored; 27 doc tests and the 6 new tests pass. In a debug build that one test passes too: the error message it checks depends on debug assertions.
- Differential test, seeds 0-3999, 80 steps: 957,622 operations, no difference, no panic.
