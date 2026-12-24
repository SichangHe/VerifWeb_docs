# Proof of the original cell store (IronCalc 58279a3b, `base/src/sheet_data`)

## Result
- Verus accepts the edited original: `ironcalc_base`, 255 verified, 0 errors.
- Every public function except those marked "no" below matches `step` of `../statement.rs`.
- The proof is of the edited code. The edits are tested against upstream, not proven.
- Invariant `wf` (sorted rows, no empty chunk, right counts): set by `new`/`default`, kept by all.

| function | proven | note (theorems are in `theorems.rs`) |
|---|---|---|
| new, cell, cell_mut, set_cell, remove_cell, remove_row, is_empty | yes | |
| default | yes | rests on one assumption about the derived `Default` |
| rows, columns_in_row, cells_in_row, numbers_in_row_between | yes | |
| displace_rows, set_row | yes | set_row: for whatever the iterator yields (`yielded`) |
| displace_columns | yes | under `allowed`, as the statement says |
| permute_rows | yes | against a corrected step; the frozen one for `order.len() <= 2^32` |
| eq | yes | through `same_sheet`; the trait method is that one call |
| cells, cells_in_row_between | no | return `impl Iterator` over closures; left as upstream, tested. `RowIter::next`, `iter_from` are proven |
| clone | no | derived; tested |
| encode, decode | partly | `to_cells`, `from_cells` proven; the `bitcode` derives are only tested |
| Debug, size_of | no | out of scope; tested |
| Drop, memory use | no | out of scope; not tested |

## Error in the statement
- `permute_rows` writes row `first_row + index as i32`. The statement wraps `first_row + index` once.
- They differ only from `index` near 2^32, so for `order.len() > 2^32` (a slice of 16 GiB or more).
- Found by reading; not run. `statement_fix.rs` has the corrected step and a lemma: equal up to 2^32.

## Edits to upstream (all in `old.patch`)
Listed as allowed in the statement:
- `for`, iterator chains, closures, `retain`, `collect`, `get_or_insert_with`, `resize_with` -> loops.
- `?`, `let-else`, `is_none_or`, `Range::contains`, `into_owned`, `clamp`, `.map` -> `match` and comparisons.
- `binary_search_by_key` (3 places), `partition_point` -> loops.
- `set_row`: `is_sorted_by`/`sort_by_key`/`dedup_by` -> stable insert loop, later wins.

NOT on that list (please judge):
- `+`, `-` that may overflow -> `add_i32`, `sub_i32`, `add_u32`, which only do that operation. Verus forbids possible overflow.
- `SheetData`/`Chunk` fields made `pub`: the structs must stay outside `verus!` (`bitcode` derives fail inside), and Verus then needs public fields. `Chunk` is `pub`; compiler warns `private_interfaces`.
- `position` made `pub(super)`. New helpers `same_cells`, `same_sheet` (bodies of `eq`), `collect_cells`.
- `displace_cells`: two `retain`s and a loop -> one pass. Vector capacity may differ.
- `cells_in_row` used inside `columns_in_row`; `permute_rows` walks `iter_from` instead of calling `cells_in_row_between`.
- `Some(x) == y`, `s == style` style comparisons written through `*`. Slicing -> `slice_subrange` behind the same bounds check. `Box::default()` -> empty boxed `Vec`.
- Constants `LAST_ROW`, `LAST_COLUMN` wrapped in `verus!`; `Cargo.toml` gains `vstd`, so `Cargo.lock` changes. `mod.rs` adds the proof modules.

One behaviour difference, outside the statement:
- A left-out `displace_columns` (release, column past `i32`) leaves a row unsorted.
- On such a row the hand-written binary search and std's can answer differently (seen: `cell` gave `Some` upstream, `None` edited).
- The test compares that call, then starts a new sheet.

## Trusted
- `external_body`: `cell_is_equal` (derived `==` of `Cell`), `add_i32`, `sub_i32`, `add_u32`, `collect_cells`.
- Opaque types: `FormulaValue`, `ArrayKind`, `SpillValue`, `Error`.
- `assume_specification`: `Cell::clone`, `SheetData::default`, `mem::replace`, `Vec::into_boxed_slice`, `Vec::shrink_to_fit`.
- Uninterpreted names: `other_id` (non-number cell), `yielded` (what an iterable gives).
- Native test (`trusted()` in the difftest): wrapping arithmetic, `Cell` clone, derived default, shrink and boxing. `cell_is_equal` is tested through `eq`. `mem::replace` and `collect` are not tested on their own.
- vstd's specs of std, Verus, Z3, rustc. No `assume` or `admit`.
- Unmodelled debug panics the statement does not list: `from_cells` `lead +=` past 2^31 cells, `RowIter` `offset` at 2^32 cells. Theoretical.

## Size and time
- Original code: 589 lines. Edited, with specs and inline proof: 2131. Proof files: 3261. Statement not counted.
- About 8 added lines per original line.
- About 2.3 hours of one agent, including queueing.

## Commands (from this directory; needs Verus 0.2026.12.06, rustup)
    MEM=2 IRONCALC=<clone> WORK=<dir> ./verify.sh all
- Verify: `ironcalc_base` 255 verified, 0 errors (vstd 2368, 0).
- Debug test, 2000 seeds, 300000 calls: no difference (1927 calls panicked in both; 27 restarts for unsorted rows).
- Release test, 20000 seeds, 3000000 calls: no difference (5685 restarts for unsorted rows).
- Planted bugs, by hand (empty rows kept, earlier duplicate wins, `assert(false)` in a theorem): all rejected, 251 verified, 4 errors.
