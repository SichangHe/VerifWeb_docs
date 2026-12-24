# What must be proven: new `sheet_data` = upstream `sheet_data` (IronCalc 58279a3b)

- OLD = upstream. NEW = after patches 1-6. The formal version is `statement.rs`; run `./verify.sh`.
- Claim to prove: from states reached by the same calls, each call ends in the same state and returns the same value, as `ok` says.
- When this was written, NEW did not meet it (differences 1-3). Both versions have since been proven against it, with limits: [README.md](README.md).
- **Known error:** `permute_rows` with more than 2^32 entries in `order` is described wrongly. Kept as frozen; the corrected step is `statement_fix.rs` in `old/old.patch`.

## Boundary: the public functions of `SheetData`
- `sheet_data` and `Worksheet::sheet_data` are public, so outside crates can call all of these. `Row` and `RowIter` are private.
- State: row -> (column -> cell, is it held as numbers and with which style), plus the chunk count (saved bytes show it).
- The numbers form is in the state because OLD's answers depend on it (`numbers_in_row_between`, `displace_columns`).

| function | scope | how / why |
|---|---|---|
| new, default, cell, cell_mut, set_cell, remove_cell, remove_row, is_empty | in | proof |
| rows, columns_in_row, cells_in_row, numbers_in_row_between | in | proof |
| permute_rows, displace_rows, displace_columns, set_row | in | proof, after loop rewrites |
| cells, cells_in_row_between | in, weaker | return `impl Iterator` over closure chains. Spec given; prove `RowIter::next` and `iter_from`; test the wrapper (not tried in Verus) |
| clone, eq | in | state equality; `eq` as `sheet_eq` |
| encode, decode (bitcode traits) | partly | prove `to_cells` and `from_cells`; test bytes and the `bitcode` glue |
| debug | out | prints the private row form; differs |
| drop, size_of | out | no custom drop. `SheetData` has the same two fields: test `size_of` |
| `row`, `rows_in_order`, `row_mut`, `row_or_insert`, `take_row`, `put_row` | inside | private |

## Allowed inputs
- All argument values, including rows and columns outside the sheet, negatives, duplicate or unsorted `set_row` input, any `order`, any cell.
- **Left out:** `displace_columns` when `first+min(delta,0)` or a moved `column+delta` leaves i32 (`row.rs` `displace_cells`, `displace_columns`). Debug panics. Release wraps and can leave a row unsorted.
- **Left out:** decoding bytes that no `SheetData` produced. OLD accepts them, then may panic: chunk with fewer than 1024 rows (`chunks.rs` `row`, `row_mut`, `row_or_insert`, `take_row`: index), wrong `used` or `row_count` (`take_row`: underflow). Unsorted or repeated columns give odd answers.
- **Debug panics not modelled** (statement gives the release result):
  - `permute_rows`: `first_row + offset`, `first_row + index`.
  - `displace_rows`: `first_row + delta.min(0)`, `row + delta`.
  - a numbers row ending at column i32::MAX: `RowIter::next` `*column += 1` (any read that walks the row), `displace_columns` `first + len - 1`.
- A panic caught by the caller leaves a half-done state: not covered. Out of memory: not covered.
- Loops: none found that fail to end. `set_row` with an endless iterator does not end; it is not read at all if the row is outside the sheet.

## What callers can observe
| observable | status |
|---|---|
| return values, later results, numbers bit for bit | covered |
| `&mut Cell` from `cell_mut` (any value written, including another kind) | covered: `CellMut.w` |
| `Cow::Borrowed` or `Cow::Owned`, addresses of returned cells | **not covered; differs** |
| `&[f64]` contents, and `None` or `Some` | covered |
| `PartialEq` (NaN unequal to itself, 0.0 = -0.0) | covered; non-number cell equality left abstract |
| `Clone` | covered |
| encoded bytes, decode after encode (form is recomputed) | logical content covered; bytes tested only |
| `set_row` iterator: consumed only for rows in the sheet, order of `next` calls | tested only |
| `Debug` | not covered; differs |
| `Default` | covered |
| `size_of::<SheetData>` | tested only |
| Drop order, memory use, speed, capacity | not covered |

## Real differences, OLD vs NEW
All five were reproduced by the agent that wrote this, by running both versions (debug build). A second agent repeated 1, 2 and 4 with its own program; it did not repeat 3 and 5. Calls start from `new()`. B = `BooleanCell{v:true,s:0}`, N = `NumberCell{v:1.0,s:0}`.
1. **A cell beyond column 16384 survives.** `set_cell(1,20000,B); displace_columns(30000,1); cell(1,20000)`. OLD: `None`, `rows()=[]`. NEW: `Some(B)`, `rows()=[1]`. Cause: NEW's packed "wholly left" shortcut skips the drop of far columns.
2. **`numbers_in_row_between` differs.** `set_cell(1,1,N); set_cell(1,2,B); displace_columns(3,-1); numbers_in_row_between(1,1,1)`. OLD: `None`. NEW: `Some([1.0])`. Cause: NEW rebuilds a packed row with `from_cells`. The engine's one caller (`model.rs`) should compute the same either way (read, not tested).
3. **New debug panic.** `set_cell(1,i32::MAX,B); displace_columns(1,-1)`. OLD: fine, row dropped. NEW debug: overflow at `first + len - 1`. NEW release should wrap back to the right answer (not run).
4. `cell(1,2)` after `set_cell(1,1,N); set_cell(1,2,B)`: OLD `Cow::Borrowed`, NEW `Cow::Owned`. Also for `cells*`.
5. `format!("{:?}")` of that sheet: NEW shows `Packed(..)`, OLD `Cells([..])`.
- Reach: engine paths that write cells check columns are 1..16384 (read for `update_cell` and xlsx import, not all), so 1 and 3 need a direct `SheetData` call or crafted bytes. 2, 4 and 5 need none.
- 4 and 5 cannot be removed while rows are packed: a person must accept them.
- OLD oddity, kept by the spec: a numbers row beyond column 16384 and left of the cut survives; a cell row does not.

## Edits allowed to OLD so that Verus accepts it
Only these, each with the same signature and the same panics:
- iterator chains, closures, `for` over `iter_mut().enumerate()` -> index `while` loops (`rows_in_order`, `rows`, `columns_in_row`, `cells_in_row`, `permute_rows`, `displace_*`, `from_cells`, `to_cells`, `eq`).
- `?`, `let-else`, `is_none_or`, `Range::contains` -> `match` and comparisons.
- `retain`, `partition_point`, `binary_search_by_key`, `position`'s search -> loops.
- `is_sorted_by`, `sort_by_key`, `dedup_by`, `shrink_to_fit` -> a stable insert loop where later wins.
- returning `impl Iterator`: unchanged.
- How each edited function is compared with upstream: a differential test, upstream crate against edited crate, random calls, debug and release. Compare every return value, encoded bytes, `Debug` text and panic or not. Include columns at 0, 16384, 16385, i32::MAX, rows at 1, 1023, 1024, 1048576, and styles that differ. This is testing, not proof.

## Limits of this statement
- It was written by reading OLD. Nothing yet proves OLD meets it, and it has not been run against OLD.
- Uniqueness and existence are easy here because `ok` is `== step(..)`. They guard later edits; they do not show `step` is right.
- No proof that `step` keeps states well formed (sorted, finite i32 keys, no empty numbers row).
