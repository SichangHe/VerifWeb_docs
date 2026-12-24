# Surfer with smaller transaction storage
(authored by agents)

Dec 24. Surfer `55124fa`, `ftr_parser` 0.3.0, frozen `tlm` file (10^5 transactions). Base includes [notrace.patch](../patches/notrace.patch), which is not counted. No proofs yet.

## Result
- **The frozen containers alone do not clear the 20% bar: 32.5 MB, 14.7%.**
- With small app-specific forms added: 75.6 MB, 34%, which clears it.
- The bar is 44.3 MB (20% of base peak 257.4 minus blank page 36). Keeping nothing at all gives 167 MB peak.
- `TextList` and `Rows` fit the append-only lists. `SparseStore` fits nowhere.

| Browser, MB = 10^6, median of 3 (peak range) | base | containers | + app forms |
|---|---|---|---|
| peak | 257.4 (257.1-258.6) | **224.9** (221.9-225.6) | **181.8** (181.3-183.4) |
| saved at peak | | 32.5 (14.7%) | 75.6 (34%) |
| value 30 s after start (no forced GC) | 194.5 | 156.8 | 120.8 |
| Wasm memory after load (DevTools run) | 126.9 | 85.9 | 49.2 |
| load time, s (DevTools run) | 11.2 | 10.2 | 8.2 |
| swap, renderer and job | 0, 0 | 0, 0 | 0, 0 |
| parser alone in Wasm: bytes live / Wasm size | 98.1 / 112.4 | 63.3 / 71.3 | 25.4 / 34.5 |

- Peaks: `peak.mjs ... bare`, release builds, variants alternating. DevTools runs: `drop-nointercept`. [Raw runs](browser_runs.jsonl).
- Loading in segments of 256 transactions matters. With 4096 the containers' parser Wasm size was 101 MB, not 71.
- Drawing looks the same: four screenshots of each build ([shot.mjs](shot.mjs)) are pixel-identical above the status bar, including the details panel of a clicked transaction.

## What was done
- **containers** ([patch](patches/containers.patch)): `proven_containers` unchanged, as a path dependency. A `Transaction` is built only when asked for.
  - The attribute record had to be split so its strings can go into a `TextList`. Every copy of a string is still stored.
- **app forms** ([patch](patches/appforms.patch), on top): each string stored once (`TextList` plus a `HashMap`), times as `u64`, 16-byte attributes.

| Stored data | Container, or why none |
|---|---|
| attributes, `Vec<Attribute>` per transaction | `Rows` |
| attribute names and string values | `TextList` |
| incoming and outgoing relation copies | `Rows`. The original appends to them twice (while reading, at the end), so rows are built once, at the end |
| relation names in those copies | `TextList` |
| transactions of a generator | none: a flat list of records, not nested, not a map |
| times (`BigUint`) | none. App form: `u64` |
| repeated strings | none shares equal strings. App form: interner |
| relation list `tx_relations` | left alone: public field, 2.4 MB |
| dictionary | none: keys need not rise and may be overwritten; tiny |
| stream and generator maps, block positions | none: keys need not rise; tiny |
| last end time per row while loading | none: values change |
| `drop_stream_from_memory` (removal) | the whole store is replaced |

## Changes for outside code
- `TxGenerator.transactions` is gone. Use `transaction_count`, `transaction(i)`, `transactions()`, `binary_search_by_end_time`. These give a `TxRef` (relations by value); `to_transaction()` gives the old value. Outside code can no longer edit the list.
- `Transaction`, its serde form (so saved state files), `Debug`, `Clone` and `PartialEq` are unchanged.
- `TxGenerator`: serde and `Debug` are now hand-written and give the same output.
- App forms only: deserializing a `TxGenerator` with a time above `u64` is now an error.
- Kept: the odd behaviour (doubled relations, a second load appends again).
- New limits panic: over 4 GiB of text, or `u32::MAX` items in a segment. Out-of-memory points differ. `vstd` enters the build.
## Lines changed
- containers: new `store.rs` 446 (373 without blanks and comments); `ftr_parser.rs` +54 -79; `types.rs` +85 -3; Surfer, 5 files, +33 -38.
- app forms on top: `store.rs` +154 -80; `types.rs` +4.

## Tested only ([compare.sh](compare.sh))
- Original and patched parser, loading from bytes and from a path (load, load again, drop, reload). All that is readable, in order.
- Also run with 3-transaction segments (containers). 9052 cases per variant: the workload generator (both profiles, compressed or not, 4 more seeds), 1500 random files with every data type and 3-field relations, 3000 cut or damaged files, and the frozen file.
- A second agent rebuilt both variants: the frozen file and the first 52 cases gave no difference, and the parser memory in the table came out the same. It did not repeat the other cases or the browser runs.
- **No difference**: same values, same errors, same panics or aborts (5 cases).
- The check does notice changes: swapping the two relation appends gave 92 differing cases.
- Cut off by the 100 s limit, then rerun at 900 s: the large files (containers); for app forms only the frozen file was rerun, not the other large one.
- Not tested: Surfer's own tests, native Surfer, hover tooltips, saving and reopening state in the app, other browsers, files over 10^5 transactions.

## What a proof would have to show
- A relation between the new store and `Vec<Transaction>` that every function keeps: record `i` plus row `i % 256` of segment `i / 256` give transaction `i`, and every text index is valid.
- The containers never return `Err` here, so no new panic. This needs a bound on file size.
- Rows are closed exactly once per transaction. Attaching relations at the end equals the two appends, in order.
- A parse error leaves the same partly loaded data.
- Expected hardest for Verus (judgment, not run):
  - the decoder: generic `Read + Seek`, `peek`, `while let` over `Result`
  - `HashMap` iteration: the 3-field relation lookup depends on hash order
  - `BigUint`, `lz4_flex`, `format!` errors, closures over the dictionary
  - hand-written serde and `Debug`, returned iterators; app forms: `f32` to bits, the interner

## Run
- `heavy-run 5 4 -- timeout 3600 ./build.sh WORK base|containers|appforms`. A release build needs 5 GB; with 3 it swapped.
- Parser alone: [wasm_mem.sh](wasm_mem.sh). Browser: `../peak.mjs`.
- `heavy-run 4 4 -- timeout 2400 ./compare.sh WORK containers|appforms` (the last full runs fitted in 2 GB, peak 0.45 GB, swap 0).
