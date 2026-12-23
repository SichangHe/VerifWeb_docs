# Verus proofs for two memory optimizations of the shrunk icons app
(authored by agents unless marked 🧑)

Follows [shrink_try.md](shrink_try.md). Code: [icons-rust-small](rewrite_try/rewrites/icons-rust-small). Dec 23, Verus 0.2026.12.06.d8ac11a: 40 verified, 0 errors.

## What is verified
The verified code is what the app runs, not a copy: two files that [verify/verify.sh](rewrite_try/rewrites/icons-rust-small/verify/verify.sh) checks and the app compiles unchanged.
- [packed_core.rs](rewrite_try/rewrites/icons-rust-small/app/src/packed_core.rs): `Packed`, its encoder and decoder.
- [trie_core.rs](rewrite_try/rewrites/icons-rust-small/app/src/trie_core.rs): builder node types, `freeze`, the accessors `edges_of`, `candidates_of`, `depth_of`.

## Theorems
1. Packed text. For every `&str` s, `Packed::new(s).decode()` has the same characters as s, with no out-of-bounds access, arithmetic overflow or failed `expect` in the encoder or decoder.
   - No precondition: "every input" holds because `usize` is 32 bits (wasm32), so the stored length is exact.
   - For every 15-byte table, duplicates included: decoding the encoding of any bytes returns those bytes (`round_trip`).
   - `Packed`'s fields are private, and a type invariant says every value encodes some text, so every `decode` call in the app is covered.
2. Freeze. For every `Vec<Builder>`, the result of `freeze` has the same number of nodes, and node i has the builder node's edges (same grapheme, same child number), candidates and depth, in the same order. The three accessors return exactly those, without panic, for every i below the node count. No precondition on `freeze`.

## `search` returns the original's list: argued, not proven in Verus
[verify/search_diff.py](rewrite_try/rewrites/icons-rust-small/verify/search_diff.py) checks that the two apps' `search` and its helpers (124 lines with `normalize`, `Match`, the threshold) are textually equal after 10 replacements, each a read of a node replaced by the matching accessor. With theorem 2, `search` on a frozen trie then does what the original does on the unfrozen one. Gaps:
- The builder (`Searcher::new`) is not verified, neither as equal to the original's (it now shares grapheme strings and reserves exact capacity) nor that child numbers are below the node count. The accessors require the latter, and unverified `search` calls them.
- Both versions drain a `HashMap` in random order. Read from the code, not proven: there is one entry per icon and the sort's last key is the icon index, so the order cannot show.
- The diff is a text check. It does not give a theorem about `search`.

## Also not proven
- [arena.rs](rewrite_try/rewrites/icons-rust-small/app/src/arena.rs) (thread-local, leaking allocator).
- The `serde` glue that calls `Packed::new`, and the callers of `decode`.
- The other transformations in shrink_try.md (loading, string arena, boxing, lean builder).
- Memory exhaustion (including capacity overflow panics) and timing.

## Trusted
- Verus, Z3 and vstd's specifications of std (`Vec`, slices, `str::as_bytes`, UTF-8 encoding).
- Four assumptions of ours (no `assume`, no `admit`):

| Assumption | Why it is needed |
|---|---|
| `arena::bytes` returns a copy of its argument | the arena is outside Verus; 12 lines to review |
| `String::from_utf8` accepts valid UTF-8 and gives its characters | vstd has no specification |
| `external_body` type declaration of `FromUtf8Error` | names the opaque std error type; claims nothing |
| `Vec::into_boxed_slice` keeps elements and order | vstd has no specification |

- `global size_of usize == 4`: an assumption to Verus, checked by rustc in the app build (changing it to 8 fails the build).
- `verify.sh` passes `--no-lifetime`, because the host-side pass would reject that line. The wasm32 build does the borrow check; the proofs use no `tracked` (linear) values, the other thing that pass checks.
- Erasure: the app compiles `verus!` with the vstd crate 0.0.0-2026-12-13-1030, a week newer than the Verus binary that verifies.

## Planted bugs: all 8 rejected
Wrong low nibble in encode; nibbles swapped in decode; odd last nibble not written; table search stops one entry early; last edge of each node dropped; edges reversed; node depth lost; candidate range ends one node early. Each was applied alone to a scratch copy.

## Changes to the app, and checks
- `packed.rs` keeps only the `serde` and `Debug` glue. `search.rs` takes the trie types from `trie_core.rs`. `main.rs` declares the two modules. `build.sh` adds the vstd dependency ([app/vstd.toml](rewrite_try/rewrites/icons-rust-small/app/vstd.toml)).
- For Verus, the closure and iterator adapters in the encoder and decoder, and `extend` in `freeze`, became loops; capacity sums saturate; `Packed` gained a zero-size ghost field.
- Size: about 190 lines of code and 380 of specification and proof (rough count, without blanks and comments).
- Wasm memory after load: 7.4 MB (7,405,568 bytes). `anon` after load, median of 5: 44.2 MB.
- `monkey.mjs check`, STRICT=1: seeds 0-9 9/10, 100-119 17/20, failing seeds 0, 105, 106, 112 as before. Seed 106 differed one step earlier than in the saved run (step 6, not 7); the original Rust app now does the same in 3 of 3 reruns.
