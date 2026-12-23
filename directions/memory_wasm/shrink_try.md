# How far can the Rust/Wasm app's memory shrink without changing behavior?
(authored by agents unless marked 🧑)

Test app: [rewrite_try/rewrites/icons-rust](rewrite_try/rewrites/icons-rust) (Dioxus, 3,478 icons, 5.15 MB of JSON). Result: [icons-rust-small](rewrite_try/rewrites/icons-rust-small) (only the changed sources; its `build.sh` lays them over the original). Measured Dec 23, Chrome headless, shared host. MB = 10^6 bytes.

## Short answer
- Wasm memory: **22.5 to 7.4 MB** after load (7.9 after searches).
- Renderer `anon` (resident, private): only **50.1 to 44.4 MB**; an empty page is 35.8. So the app's own share fell by 40%, from 14.3 to 8.6 MB.
- For scale: the hand-tuned JavaScript rewrite is at 36.6 plus 4.8 MB it keeps outside the page's process.
- Most of the Wasm saving is one load-time artifact. Resident savings come mostly from packing data.

## Where the 22.5 MB went (measured with a counting allocator in a scratch copy)
- static data 0.41, stack reservation 1.05
- live heap after load 9.35:
  - catalog 5.50 (SVG path text 4.61, `Vec<Icon>` 0.59, source URLs 0.16)
  - search trie 2.56 (24,088 nodes, about 48,000 allocations; spare `Vec` capacity is large)
  - translations 0.33, other startup state 0.11, rendering and framework state after that 0.84
- allocator headers and rounding about 0.67 (computed from dlmalloc's chunk formula, not measured)
- free space about 11 (the remainder; Wasm memory never shrinks)

Cause of the free space: wasm-bindgen's glue copies the JS string into Wasm and, at the first non-ASCII character, reallocates 5.15 MB to 15.3 MB (3 bytes per remaining character). Old and new buffer exist together. This corrects the earlier guess that parsing made the peak.

Inference: `anon` moves much less than Wasm size because most of that 15 MB reservation was never written, so never resident.

## Steps, applied one after another
Wasm after load / after 8 searches; `anon` after load. The `anon` column was measured before a harness fix and is about 12.5 MB too high in every row (a debugging copy of the JSON); first and last row re-measured: 50.1 and 44.4.

| step | Wasm | `anon` |
|---|---|---|
| original | 22.5 / 22.5 | 62.6 |
| 1a. receive bytes, not a `String` | 12.8 / 12.8 | 62.4 |
| 1b. parse from the JS-held bytes in 64 KB chunks | 11.7 / 12.7 | 61.0 |
| 2. read-only strings packed in an arena | 11.4 / 12.6 | 60.8 |
| 3. box rare fields, shrink the icon `Vec` | 11.2 / 12.3 | 60.9 |
| 4. trie frozen into three flat arrays | 10.9 / 10.9 | 60.6 |
| 5. SVG paths in a 4-bit code, decoded on use | 8.7 / 8.7 | 58.4 |
| 6. temporary trie: shared strings, exact lists | 7.4 / 7.9 | 56.9 |

- Live data fell from 9.35 to 4.89 MB: paths saved 2.2, trie 1.96, strings and boxing about 0.3.
- Step 6 matters because Wasm size follows the load-time peak, not the final live data: after step 4, the temporary trie was the peak.
- Steps 2 and 3 are small here. Path strings are long, so per-string overhead is little.
- Final 7.4 MB: static and stack 1.46, live 4.89 (catalog 3.00, trie 0.60, the rest 1.29), overhead and free about 1.1.
- After replaying a random trace (`memory.mjs`, 5 runs): `anon` median 58.3 (54.1 to 61.4) before, 53.1 (49.0 to 57.0) after (re-measured with the fix).

## Tried or considered, not kept
- Allocators on top of step 6 (default 7.4): talc 7.1, lol_alloc 7.3, rlsf 9.4. On the original none helped.
- Stack 1 MiB to 128 KiB: saves 0.9 MB. A build setting, not a data change, and it needs a stack depth bound.
- Parsing translations only for the current language: at most 0.3 MB; not tried.
- Deflate per path instead of the 4-bit code: about 0.3 MB smaller (estimated from zlib on the host), with more code and CPU.

## Behavior and speed
- `monkey.mjs check`, STRICT=1: seeds 0-9 9/10 and seeds 100-119 17/20, for both original Rust app and the small one. Same failing seeds (0, 105, 106, 112), same step, same first differences.
- Native differential test (scratch, not kept): old and new search gave identical lists on 3,486 queries (459,738 results); decode(encode(x)) = x for every path, title and source URL.
- Load to first card: 364 and 388 ms before, 396 and 386 after (two medians of 5). Sum of 8 searches: 57-60 ms before, 54-56 after. Network is served locally; a slow phone was not tested.
- The monkey test does not compare icon shapes or downloaded or copied file bytes beyond the logged effects.

## What a proof must show, per transformation
1. **Chunked parsing (1a, 1b).** For every response body, the new loader yields the same value or the same failure as `from_str(response.text())`. Hard: it rests on `serde_json` (`from_reader` = `from_str`), derived code and JS glue. It is not true for invalid UTF-8: `text()` substitutes characters, the new code fails. Assume valid input or decode the same way. A byte order mark is handled.
2. **String arena (2).** Every read of a field returns the same characters, and no code mutates the string or needs it freed. Hard: a whole-program argument through `Rc`, `Signal` (a `RefCell`) and closures that clone fields; the hand-written deserializers must treat missing and null like the derived ones. The arena leaks, so the catalog must load once.
3. **Boxing and shrinking (3).** Same values; only layout differs. Easy: the borrow checker already excludes references held across the move.
4. **Flat trie (4).** `search(q)` returns the same list for every `q`. Relation to prove: each node's edge and candidate ranges equal the old lists, in order. Hard: induction over freezing and traversal, no `u32` truncation, and the result not depending on `HashMap` iteration order (the sort breaks all ties by icon index).
5. **Packed paths (5).** `decode(encode(s)) = s` for all `s` and any code table. Self-contained. Also every former read must decode (the type change forces this), with length below 2^32.
6. **Leaner builder (6).** It builds the same trie: interned strings compare by value, and capacity is not observable except as memory.

For all six: memory exhaustion and timing are outside "same behavior" and should be said so.

## Which transformations are general (judgment)
- Likely automatic on other apps: avoid the string copy at the JS boundary; stream deserialization; `String` to shared or arena `str` for load-once data; nested `Vec` to flat arrays (freeze); per-field compression with a round-trip proof.
- Needs a profile to choose: which field to compress and the code table (correctness does not depend on the table).
- Order matters: a tool must pack **while** loading. Converting after loading raises the peak, which Wasm keeps.
- For the research claim, report live bytes and `anon` along with Wasm size. The headline 3x includes 10 MB that was mostly not resident.
- One app only; nothing here says how other apps compare.
