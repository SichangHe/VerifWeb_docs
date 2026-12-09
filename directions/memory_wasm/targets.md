# Target apps for automatic memory shrinking (code reading)
(authored by agents unless marked 🧑)

🧑 Human, Dec 8 (verbatim, speech transcript): "The first one was to automatically. Convert a web app written in Rust. And some sort of. Rust. UI framework. And, automatically compress that. Memory usage. The app needs to be somewhat complicated. So maybe we also. Target electron or Tauri, or something like that. And then we formally verify that. The memory optimized app. Does the same as the original app."

Method: subagents shallow-cloned each repo (main branch, 2026-12-08) and read the code. Nothing was built or run, because of the CPU freeze.
- byte sizes are estimates from type layouts (wasm32: 4-byte pointers), not measurements; `size_of` checks need a build
- pointers are repo-relative paths plus type or function names
- clones: `/hdd1/sichangheagent/vl_memory_targets/` (not committed)

## Takeaways

1. Across the five apps, most of the waste we found is in a few recurring patterns, not in exotic data (inference):
   - the same data stored twice: an undo-history copy plus an outgoing-queue copy (IronCalc), a string list plus a hash-map copy of every string (IronCalc), a path→id map plus an id→path map (Spacedrive), a second clone of the whole node graph (Graphite)
   - every value padded to the size of its largest enum variant (IronCalc `Cell`, Graphite `TaggedValue`)
   - integers wider than needed (`i64` where `u32` suffices; 16-byte row IDs that are consecutive)
   - caches and histories with no byte budget (IronCalc undo, Graphite rendered layers, Rerun query cache)
   - memory never returned after a temporary peak, because Wasm linear memory cannot shrink
2. Most fixes are behavior-preserving changes of data representation, the kind a verified rewrite could do (inference). Fixes that drop data (cap undo, evict caches) change behavior and are worse first targets.
3. Recommended order (opinion):
   - IronCalc first: measured 46× overhead, small engine, about half the waste traced to specific code
   - Rerun second: large Rust/Wasm data viewer, already measured, clear time-column and row-ID compression
   - Graphite third: a complex editor, but its model changed recently and key parts are unread
   - Spacedrive and Halloy as optional: Spacedrive's UI is React (only the Rust core could be verified), Halloy keeps its data bounded
4. Open question for the human: must the UI itself be a Rust framework (Dioxus/Leptos/Yew), or is a Rust core with a JS UI (IronCalc, Graphite, Spacedrive) acceptable? We found no large, data-heavy app whose UI is Dioxus, Leptos, or Yew. That search used the agent's recall only.

## 1. IronCalc: spreadsheet engine in Rust/Wasm, React UI

https://github.com/ironcalc/IronCalc. Measured earlier (measure_data.md): pasting 100k rows × 10 cells → 522 MB Wasm, about 550 bytes per cell versus about 12 as text.

Where memory goes (fact from code unless marked):
- sheet: `SheetData` (`base/src/sheet_data/chunks.rs`) is chunks of 1024 rows; `enum Row` (`sheet_data/row.rs`) is either `Cells(Vec<(i32, Cell)>)` or a compact `Numbers` form (8 bytes per number)
  - `Row::insert` uses the compact form only when the row is all numbers of one style, so our mixed rows use `Cells` (inference)
- `enum Cell` (`base/src/types.rs`) has 8 variants; a test asserts `size_of::<Cell>() <= 48`, so a simple number or string cell pays for the largest variant (`ArrayFormula`)
- strings: `set_cell_with_string` stores each unique string twice, in `Workbook.shared_strings: Vec<String>` and as a key of `Model.shared_strings: HashMap<String, usize>`
- paste (`base/src/user_model/clipboard.rs` `paste_csv_string`) makes one `Diff::SetCellValue` per cell, holding a new `String` and a `Box<Option<Cell>>` (about 48 bytes even when empty)
- `push_diff_list` (`user_model/common.rs`) deep-clones that list: one copy into `History.undo_stack` (no depth limit), one into `send_queue`
  - `send_queue` is drained only by `flush_send_queue`, which the web app never calls (searched `webapp/`), so it grows forever (inference)

Estimated split of about 550 bytes per cell (inference): two diff copies about 260, cell storage about 77 (including `Vec` slack), strings about 50, paste temporaries (`records`, `old_values`) about 100.

Shrinking opportunities, behavior-preserving unless noted:
- share one diff list between history and queue (`Rc`): about −130 bytes per cell
- one compact block diff per paste instead of a boxed diff per cell: about −60 to −100
- stream the paste instead of building whole-paste temporaries: about −100 at peak
- store each string once (index-keyed hash table): about −40 per unique string
- shrink `Cell` by boxing rare variants: about −25 to −30
- typed per-column rows for mixed data, extending the existing `Numbers` idea: cell storage from about 77 to about 12 bytes
- cap or compress undo history: compressing preserves behavior; capping does not

## 2. Rerun viewer: data viewer in Rust/Wasm, egui UI

https://github.com/rerun-io/rerun. Measured earlier: empty viewer 70 MB Wasm; a 56 MB recording → 155 MB, a 90 MB recording → 199 MB.

Where memory goes:
- data is stored once, as decoded Arrow arrays in `Chunk` (`crates/store/re_chunk/src/chunk.rs`): a 16-byte row ID per row, an `i64` time per row per timeline, and component `ListArray`s
- `ChunkStore` (`crates/store/re_chunk_store/src/store.rs`) indexes chunks by entity, timeline, and component; indexes hold chunk IDs, not data
- eviction does not happen on the web at our sizes: the wasm32 default limit is 2.5 GB (`crates/utils/re_memory/src/memory_limit.rs`), and settings forbid lowering it
- evicting a chunk loses it unless it can be reloaded from a server or manifest (store docs on `chunks_lineage`); this is likely the case for recordings opened by URL (inference)
- caches all implement `purge_memory`; the image decode cache is capped at 1 GB on wasm32; we found no byte budget on the query cache (`crates/store_app/re_query/src/cache.rs`)
- the 70 MB fixed cost is not attributed; fonts are only about 1 MB

Shrinking opportunities:
- time columns: delta or run-length encode sorted timestamps (up to −50–90% of time columns); exact, at some CPU cost
- row IDs: store base plus count when consecutive (`auto_row_ids` already generates them that way): −16 bytes per row
- merge many small chunks (`re_chunk_optimizer`, `ChunkStore::compacted` exist but may not run on load): −5–20% when chunks are small; "same query results" is a clean verification target
- stream-decode the recording file: lowers the peak by up to the file size
- intern component descriptors (a TODO in `component_batch.rs` asks for this): small

## 3. Graphite: vector and raster editor, Rust/Wasm core, Svelte UI

https://github.com/GraphiteEditor/Graphite. Its document model was rewritten recently; older names such as `VectorData` no longer exist.

Where memory goes:
- the document is a node graph: `NodeNetwork.nodes: FxHashMap<NodeId, DocumentNode>` (`node-graph/graph-craft/src/document.rs`); every input slot is a `NodeInput`, whose `TaggedValue` enum is marked `large_enum_variant`
- a parallel editor-side metadata tree: `NodeNetworkInterface` (`editor/.../utility_types/network_interface.rs`) with a `display_name: String` and more per node
- `NodeRuntime.old_graph` (`editor/src/node_graph_executor/runtime.rs`) keeps a full second copy of the last compiled graph
- `RenderedLayers` keeps five `HashMap<NodeId, _>` per rendered layer with no bound found
- vector data: a point pool `List<DVec2>` plus `Path(List<i64>)` point references that the code reads back as `u32`; `PointId` is 64-bit
- geometry caches (`vector-types/src/vector/geometry_cache.rs`) are bounded per entry, not globally
- undo stores deltas, capped at 100 steps; the storage crate behind it (`document_graph_storage`) is unread
- estimate (inference): 1–3 KB of graph and metadata per layer

Shrinking opportunities:
- share or drop `old_graph`: about −1× the graph size
- box large `TaggedValue` variants and dedupe repeated default values (hash keys already exist)
- path references `i64` → `u32`: halves them
- dense arrays instead of hash maps in `RenderedLayers`
- one global byte budget for recomputable geometry caches: exact behavior, since content is a pure function of the document

## 4. Optional: Spacedrive and Halloy

Spacedrive, https://github.com/spacedriveapp/spacedrive (Tauri, React UI, about 466k Rust lines): file manager that indexes drives.
- `Arena` (`core/src/ops/indexing/arena.rs`) stores each full path twice, in `path_index: HashMap<PathBuf, EntryId>` and in `id_to_path`; paths are also derivable from parent links
- estimate at 2M files: about 670 MB for those two maps versus about 128 MB for the file nodes themselves
- opportunity: rebuild paths from parent links and look up by name per directory: −300 to −650 MB; behavior-preserving but slower lookups
- the React UI keeps another copy of file data in its query cache, outside Rust

Halloy, https://github.com/squidowl/halloy (Iced, a native Rust UI; about 109k Rust lines): IRC chat client.
- the message history in memory is capped (`history/storage/cache.rs`) and the rest is in a database; model and view share messages through `Arc`
- opportunities are small: share `User` data across channels, store message fragments as slices of one string

Not read: GitButler (Tauri, Svelte UI), Zed (GPUI editor), Lapce.

## Gaps

- every byte estimate needs a build to check `size_of` and a run to attribute memory; blocked by the CPU freeze
- Rerun's 70 MB fixed cost; Graphite's history storage and memoization caches
- whether the bigger overheads are waste or speed-serving caches: only clearly measurable by experiment
