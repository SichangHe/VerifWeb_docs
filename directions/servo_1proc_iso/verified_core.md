# Verified isolation core inside Servo: one source for code and proof
(authored by agents)

First version, as of `net_partition_patch.md`. Since then the core grew (100 verified): see `loop_split.md`, `redirects.md`, `constellation_messages.md`, `review_fixes.md`. The decision functions mostly return exactly their spec, so the proofs are only as good as the specs and the unverified code that builds their inputs.

Closes the "hand-written mirror" gap of `archive/storage_exec.rs` / `archive/net_exec.rs`.
Patch: `archive/verified_core.patch` here, a delta on top of c15869a + `archive/webstorage.patch` + `archive/net_partition.patch`.
Sanity script: `sanity_core.sh` here.

## What changed
- new crate `components/shared/isolation_core` (`servo-isolation-core`, one file `lib.rs`, 320 lines)
  - holds the decision logic for both services: web storage grant registry + `script_may_send`, net grant registry + partition routing
  - Servo calls it; Verus checks the same file: `verus --crate-type=lib components/shared/isolation_core/lib.rs`
- how one file serves both
  - code is written inside `verus! { ... }`
  - cargo build: `verus!` comes from crate `verus_builtin_macros` (crates.io, `=0.0.0-2026-12-13-1030`), which erases specs, proofs and `spec`/`proof` fns when `cfg(verus_keep_ghost)` is unset; only dependency added to Servo (plus its `verus_syn`, `verus_prettyplease`); no `vstd` in the Servo build
  - Verus run: `cfg(verus_keep_ghost)` is set, `use vstd::prelude::*` and the hash-table specs come in
  - `cfg(verus_keep_ghost)` added to the workspace `unexpected_cfgs` list
- generic over the id and site types: `StorageGrants<L, W, S>`, `NetGrants<L, S>`, `PartitionKey<S, L>`; Servo instantiates `L = ScriptEventLoopId`, `W = WebViewId`, `S = servo_url::Host`; maps are `std::collections::HashMap/HashSet` (were `FxHashMap/FxHashSet`)
- callers
  - `storage/webstorage/mod.rs`: `Grant` struct removed; `Grant` message → `StorageGrants::grant`; `script_may_send` now only builds a `StorageRequest` (exhaustive match, no `_` arm) and calls `StorageGrants::script_may_send`
  - `net/partition.rs`: `PartitionKey` is now `isolation_core::PartitionKey<Host, ScriptEventLoopId>` (was `Site(String)`; file names still use `host.to_string()`, `file_stem` is a free fn); `classify(msg) -> NetRequest` (exhaustive match); `route` calls `NetGrants::route` and only then `state_for(key)`; `script_may_send(msg)` = `classify(msg)` is not `Forbidden`

## Verified (Verus 0.2026.12.06, `15 verified, 0 errors`)
Proved for the code Servo runs, under the `lawful` assumption (below):
- storage `script_may_send` returns exactly the spec: loop has a grant, and
  - data requests: webview in the grant's webviews, grant site set, claimed site == grant site
  - Clone: src and dest in the grant's webviews, dest has no session data
  - everything else (ListOrigins, ClearDataForSites, Exit, CollectMemoryReport, Grant, nested FromScript): false
- `lemma_storage_data_stays_in_partition`: an accepted data request's claimed site is the loop's grant site; a write at the claimed site leaves every other site's entry unchanged (lifecycle.rs Send step, `pipes[p] == threads[th]`)
- `lemma_storage_clone_only_own_empty_dest`
- storage `grant`: first site wins; webviews = old ∪ {webview}; other loops' grants unchanged
- net `grant`: first grant fixes the key (`Site(s)`, or `Opaque(loop)` when site is None); invariant kept: an `Opaque` key belongs only to its own loop
- net `route` returns exactly the spec: no grant or `Forbidden` → Drop; History → Base; InPartition → the loop's own key; Mediator → own key only if key is `Site(s)` and the origin's registered domain is `s`, else Drop
- `lemma_net_route_own_partition`: a routed partition is the loop's own grant, an opaque one is the loop itself
- `sanity_core.sh`: 10 weakened copies (site check dropped, webview check dropped, Clone session check dropped, `Other` accepted, storage grant overwrites site, net grant overwrites, Forbidden routed, Mediator unchecked, InPartition sent to Base, eq assumption dropped), each fails Verus

## Build and tests (host cargo 1.100.1 + nix pkg-config paths, scratch target dir, deleted after)
- `cargo test -p servo-storage`: 15 + 19 pass, incl. `webstorage::scoped_channel_rejects_other_sites`
- `cargo test -p servo-net --test main partition`: 5/5 pass (cookies/HTTP cache partitioned, first grant fixed, script global ops refused, file stem)
- `cargo check -p servo`: passes, no new warnings in net/storage/isolation_core
- full `cargo test -p servo-net` not re-run (see `net_partition_patch.md` for the earlier run)

## Relation to the earlier mirrors
- kept: every property of `archive/storage_exec.rs` / `archive/net_exec.rs` that is about the decision (accept/reject, which key, first-grant-wins, opaque ownership)
- changed form: the mirrors' `serve`/`from_script` effects on an abstract `i64` store are now spec-level lemmas over any `Map<S, V>` (`lemma_storage_data_stays_in_partition`) and over the route result; they no longer pretend to be the handlers
- dropped: the mirrors' abstract per-partition cells (cookie/cache/auth/...); in Servo the state is `state_for(key)` (unverified get-or-insert)
- no more drift: the mirrors stay in `model/` as history; the in-tree file is the source

## Trusted gaps that remain [I]
- `lawful::<L, W, S>()`: `obeys_key_model` + `obeys_concrete_eq` for `ScriptEventLoopId`, `WebViewId`, `Host` (derived `Eq`/`Hash`; `Host`'s `PartialEq` is url's derive); assumed, not proved; Verus has axioms for primitives only
- reduction of messages (`StorageRequest` / `NetRequest` construction in Servo): exhaustive matches, compiler-checked total, but which variant goes to which class is not verified; the claimed site is `origin_registered_domain_name(origin)` of the message's own origin (public-suffix code unverified)
- erasure: that `verus_builtin_macros`' erased output is the same exec code Verus checked (Verus' standard trust base); std `HashMap`/`HashSet` specs in vstd are axioms
- after the decision: storage handlers key by the claimed origin (proof shows it maps to the grant site, same-site origins share); net handlers use the returned `HttpState` and the message's own fields (Fetch origin/client, cookie URL): not verified
- messages from script to the constellation: sender and claims now checked by the same crate, see `constellation_messages.md`
- not covered: `scoped_to` (sender identity from the channel), constellation sending correct grants, trusted-sender handlers (clear/list-all, persistence, `new_state`), no trace-level noninterference re-run on this code (lifecycle.rs induction is linked by matching postconditions)
- unchanged from `net_partition_patch.md` Not done: site-of-event-loop key (no third-party partitioning), other trusted fields (both done later, as are partitions for IndexedDB and Cache API)
