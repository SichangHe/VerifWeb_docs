# Space-saving containers, proven once with Verus
(authored by agents unless marked 🧑)

Step 2 of [auto_design.md](../auto_design.md). Rust crate, no dependency but `vstd` (specifications and proofs are erased). Dec 24. About 310 lines of code and 520 of specification and proof (rough count, no blanks or comments).

- Verify: `./verify.sh` (Verus 0.2026.12.06, toolchain 1.100.1). Dec 24: 41 verified, 0 errors (vstd: 2368).
- Test: `cargo test --release`; sizes: add `--test memory -- --nocapture`. Also builds for `wasm32-unknown-unknown`.
- Planted bugs: `python3 -I planted_bugs.py` (set `CARGO_TARGET_DIR`). All 9 rejected (3 per container): `get` starting every text or row at 0, wrong end offset, limit off by one (twice), repeated key accepted, broken binary search, wrong value returned, row left open.

## What each replaces
All three: `new`, `with_capacity` (a hint), `len`, `is_empty`, `shrink_to_fit`, `iter`, `clone`, `Debug`. Load item by item; nothing needs a temporary copy.

| Container | Replaces | Use | Guarantee |
|---|---|---|---|
| `TextList` | append-only `Vec<String>` | `push(&str)`, `get(i) -> Option<&str>` | holds the pushed texts in order; `get` borrows, no copy |
| `SparseStore<T>` | map with `u32` keys, or mostly-`None` `Vec<Option<T>>` | `push(key, value)` rising, `get`, `get_mut`, `entry(i)` | is the map of the pushed entries; `get_mut` changes only that key |
| `Rows<T>` | `Vec<Vec<T>>` built row by row | `push(item)`, `end_row()`, or `push_row(&mut vec)`; `get(i) -> Option<&[T]>` | rows are the closed rows, in order, as slices |

## Rules on callers
No preconditions: every verified function can be called with any argument. What does not fit is refused and nothing changes.

| Case | Result |
|---|---|
| text would take the total past `u32::MAX` bytes | `push` returns `Err(Full)`; a total of exactly `u32::MAX` fits |
| item would be number `u32::MAX + 1`, over all rows | `push` returns `Err(item)`, `push_row` returns `false` |
| key not above the last key (also a repeat) | `push` returns `Err(NotRising(value))`. A map would overwrite |
| index past the end, absent key | `None` |

- Number of texts, rows: limited by memory only. Keys: all of `u32`. A `usize` or `u64` key must be checked by the caller before casting.
- Items pushed since the last `end_row` are not yet a row: `get` and `len` do not show them.
- Not offered: removing, inserting in the middle, changing a text or a row's length, any key order but rising, `serde`, `Index` (`list[i]`), `==`.
- Limits of the machine are as for `Vec` and `String`: out of memory, or a buffer past `isize::MAX` bytes (2 GiB on 32-bit, below the text limit), panics or aborts. If such a panic is caught, the container is left empty.

## Trusted
- Verus, Z3, rustc, erasure of `verus!`, and vstd's specifications of what is used: `Vec` (new, with_capacity, push, append, len, index), `String`/`str` (new, as_str, as_bytes, push_str, split_at), `mem::swap`, `slice_subrange` (a vstd function Verus does not check), UTF-8 encoding.
- Assumed by us, in [std_specs.rs](src/std_specs.rs): `Vec::shrink_to_fit` and `String::shrink_to_fit` keep the contents; `String::with_capacity` is empty.
- No `assume`, `admit`, `external_body` or `unsafe` of ours. [tests/assumptions.rs](tests/assumptions.rs) runs ours and the vstd ones natively (20,000 random rounds each; UTF-8 encoding only through these and the differential tests).
- `&str` without copy needed neither `unsafe` nor a trusted function: the buffer is a `String`, cut with the checked `split_at`. The other safe choice, `Vec<u8>` with `from_utf8`, would re-check the bytes at every `get` and need one more assumption; `from_utf8_unchecked` would save only the O(1) boundary checks.

## Bytes per entry
32-bit is calculated (wasm32 layouts; Rust's dlmalloc: a block of n bytes takes `max(16, round_up(n+4, 8))`). 64-bit is counted by an allocator: bytes asked for, without block headers. 100,000 entries.

| Data | Ordinary, 32 / 64 | Ours, 32 / 64 |
|---|---|---|
| strings of 3-17 bytes (mean 10), `Vec<String>` | 30.7 / 34 | 14 / 14 |
| rows of 10 `u32`, `Vec<Vec<u32>>` exact rows | 60 / 64 | 44 / 44 |
| same, rows grown by `push` | 84 / 88 | 44 / 44 |
| `u64` at 1 key in 100, `Vec<Option<u64>>` | 1600 / 1600 | 12 / 12 |
| `u64` at 1 key in 3, `Vec<Option<u64>>` | 48 / 48 | 12 / 12 |
| `u64`, `HashMap<u32, u64>` (19 to 39 by fill) | 22.3 / 22.3 | 12 / 12 |
| `u64`, `BTreeMap<u32, u64>` | not calculated / 26.3 | 12 / 12 |

- With smaller values the saving over a map is smaller: `u32` in a `HashMap` is 11.8 here against 8.
- While loading: with `with_capacity` the peak equals what is held. Without, buffers double and the old block lives during the copy: peak per entry 32 (text), 87 (rows), 22.5 (sparse), against 65.5, 120, 33 for the ordinary ones.
- Speed is not measured. `SparseStore::get` is a binary search, slower than a `Vec` or `HashMap`.

## Not proven
- `iter`, `Default`, `Clone`, `Debug` (a few lines each, outside `verus!`; differential tests run all but `Default`).
- That an app using these behaves as before: its loading code, its casts, its handling of `Err`.
- Memory use, speed, memory exhaustion.
- The text byte limit is proven but its native test (4.3 GB) was not run. The item limit is tested with zero-size items.
