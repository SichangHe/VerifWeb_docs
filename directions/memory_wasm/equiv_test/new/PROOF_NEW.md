# NEW against statement.rs

NEW = IronCalc 58279a3b + patches 1-6 + `change.patch`. Proved with Verus 0.2026.12.06.

## Read this first
- Every theorem needs `wf()`, the invariant. `new` and `default` give it, and every verified `&mut` function keeps it.
- It is written as `requires`/`ensures`, not as a Verus `type_invariant`. Verus refused that for these `&mut` methods (it asks for `no_unwind`).
- So under a strict reading of "no `requires` beyond `allowed`", nothing counts. A person must accept `wf` as the type invariant.
- Nothing proves that decoded (loaded) sheets satisfy `wf`.

## Functions (theorems are `theorem_<name>` in `sheet_data/theorems.rs`)
| function | proven | note |
|---|---|---|
| state view (`model`), new, default | yes | |
| cell, set_cell, remove_cell, remove_row, is_empty | yes | |
| cell_mut | yes | any value written through the reference |
| numbers_in_row_between | yes | |
| displace_columns, displace_rows, permute_rows | yes | `allowed` only |
| rows, columns_in_row, cells_in_row | yes | |
| set_row | partly | proven for the collected list; the `into_iter().collect()` wrapper is not |
| clone, eq | partly | `duplicate` and `equals` proven; the one-line trait methods cannot state `wf` |
| cells | no | closure chain returning `impl Iterator`; tested |
| cells_in_row_between | partly | `between`, `iter_from`, `RowIter::advance` proven; the public iterator wrapper is tested |
| Saved, Reload (bitcode) | partly | one row: `to_cells`, `from_cells` proven; chunk and sheet bytes tested only |
| debug, size_of, drop | no | out of scope |

## Fixed (each test fails on patches 1-6 and passes now; `difftest/tests/differences.rs`)
1. The "wholly left" shortcut for packed rows applies only if the last column is at most 16384.
2. A rebuilt packed row never becomes a row of numbers. So "upstream holds numbers" is exactly `Row::Numbers`, and tracking it costs no memory.
3. `first + (len - 1)`, which cannot overflow.

## Further differences
- Random calls on the unfixed code found only 1 and 2 (3 came from the statement). After the fix: none in 1,200,000 calls.
- Where upstream panics in a debug build on overflow, NEW debug does not (statement asks for the release result).
- `set_row` with unsorted input now sorts by insertion, O(n^2) at worst. `eq` allocates a list of row numbers.
- Differences 4 (copies, not references) and 5 (debug text) remain, as accepted.

## Changed besides the fixes
- Loops and iterator chains rewritten so Verus reads them.
- `SheetData` and `Chunk` have a hand-written bitcode impl (`chunks.rs`, end). bitcode's derive cannot read Verus attributes. Bytes matched upstream in the random test. This code is unverified.

## Trusted
- No `assume`, no `admit`.
- `external_body`: only `axiom_other_id_injective` (different non-number cells have different names; no operation proof uses it).
- `assume_specification`: `Cell::clone` (derived), `Cell::eq` (derived), `Vec::into_boxed_slice` (std has no vstd spec).
- Those of patches 1-6 that the code uses (for example `Cell` bit conversions, `shrink_to_fit`), vstd, Verus, Z3.
- Unverified glue: the wrappers in the table, `Row` trait impls, the bitcode code.
- The statement itself. It says it has not been run against upstream.

## Planted bugs (`bugs.py`): Verus rejected all 5
- Difference 1 put back: assertion fails in `row.rs`.
- Difference 2 put back: postcondition fails in `row.rs`.
- Difference 3 put back: possible overflow.
- `remove_cell` keeps an empty row: postcondition fails in `chunks.rs`.
- A number of another style appended to a numbers row: assertion fails in `row.rs`.

## Memory (100,000 rows of 10 cells, heap bytes, before fix -> after)
- `Row` 48, `SheetData` 32, `Cell` 48: unchanged.
- Numbers, text, mixed, built by `set_row` or `set_cell`, and after deleting column 1: unchanged.
  - numbers 12,821,056 / 17,621,056 / 12,021,056. Text and mixed 20,821,056 / 30,421,056 / 19,221,056.
- One case grew, because of fix 2. A label column then 9 numbers, label column deleted: 12,021,056 -> 19,221,056 (8 bytes more per cell).
  - Before, these rows turned into numbers, which upstream never does. Now they stay packed cells.

## Size of the proof
- 1,699 lines of code, 4,559 of proof and spec in the five verified files: 2.7 per line (statement not counted).

## Commands (from this directory; W = an empty directory; `IRONCALC` may name a local clone)
- `sh verify.sh W` (2 GB, 4 cores): vstd 2368 verified; ironcalc_base 264 verified, 0 errors.
- `sh run_tests.sh W` (3 GB, 4 cores, about 35 minutes):
  - on patches 1-6: 0 passed, 3 failed. With the change: 3 passed.
  - random calls: debug 600,000 and release 600,000, 0 seeds with a difference.
  - `sheet_data` engine tests: 13 passed, plus the appended size test. Sizes and bytes as above.
  - this run was before the last edit (`default` moved into the proof); `verify.sh` and the engine tests were rerun after it.
- `python3 -I bugs.py W/new` after `verify.sh W`: 5 REJECTED, exit 0.
