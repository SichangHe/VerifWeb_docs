# Web storage patch: script event loops reach only their own partition
(authored by agents)

Patch against servo/servo c15869a (Dec 2026): `archive/webstorage.patch` here.
Status: storage tests pass (11/11, incl. new one); `cargo check -p servo` passes; not run in a real browser yet.
Scope: localStorage + sessionStorage only. Cookies, HTTP cache, IndexedDB, Cache API: not yet.

## Problem it fixes [F]
- every script thread held the shared web storage sender
  - any message accepted: forged origin, forged webview, `ListOrigins`, `ClearDataForSites`, `Exit`
- so one buggy or compromised script thread could read/write every site's storage, list all sites, or stop storage

## Design
- per event loop channel: `StorageThreads::scoped_to(event_loop)` (shared/storage/lib.rs)
  - fresh channel; forwarder thread wraps each message as `FromScript(event_loop, msg)`
  - script threads hold only this sender ⇒ sender identity comes from the channel, not the message
  - shared workers get a scoped channel with no grant ⇒ denied (workers have no Web Storage)
- grants: constellation sends `Grant { event_loop, webview, site }` on the trusted sender
  - in `new_pipeline`: site = registered domain of the URL, same key the constellation uses to pick event loops; `None` if sandboxed
  - in `handle_script_new_auxiliary`: popup webview granted to the opener's loop, before replying to script
  - first site wins; later grants only add webviews
- check: `script_may_send` in storage/webstorage/mod.rs
  - data requests: webview ∈ grant.webviews and registered domain of the claimed origin == grant.site
  - `Clone`: src and dest ∈ grant, dest has no session data yet (cannot overwrite another tab's)
  - all else from scripts: dropped (reply sender dropped ⇒ the sender's `recv` fails)

## Mapping to the Verus model (`archive/lifecycle.rs`)
- `ThreadId` = `ScriptEventLoopId`; `held` = scoped senders a loop ever got (never revoked)
- `threads[th]` key = (grant.site, private flag); private flag = which storage thread (public/private) the channel feeds
- `Spawn` once per key: grant.site set once; ids fresh via atomic counter
- service ignores `claimed_key` across partitions: claimed origin must map to grant.site, else drop
- [I] gaps between model and code
  - model has one value per key; code keys by origin inside a site, so same-site origins share a partition (Chrome's site isolation has the same granularity)
  - grants are per webview set inside a loop; model has no webview dimension
  - the code is not verified; only the model is
  - memory-safety attacker out of scope (see README)

## Test
- `storage/tests/webstorage.rs` `scoped_channel_rejects_other_sites`: a.com's loop writes; b.com's loop forging a.com's origin is refused; ungranted loop refused

## Verified exec port: `archive/storage_exec.rs` (authored by agents)
Verus 0.2026.12.06: 7 verified, 0 errors. `archive/sanity_storage_exec.sh`: 5 weakenings (site check dropped in `allows`, exec/spec mismatch, Clone's no-session-data check dropped, grant overwrites site, `Other` accepted) each fail verification.
- code mirrored (as exec Rust): `Grant`, `Grant::allows`, `script_may_send`, grant handling (`handle_grant`), the `FromScript` arm (`from_script`) plus a data effect (`serve`)
- proved, for any manager state with a well-formed registry:
  - `script_may_send` returns exactly the spec (no grant, `Other`, ListOrigins/Exit/etc. all rejected)
  - an accepted read/write acts on key = the loop's grant site, never the request's claim: the store changes by `insert(grant site, val)` / the reply is `get(grant site)` (this is lifecycle.rs's Send step with `pipes[p] == threads[th]`)
  - every other site's store entry is unchanged by any `from_script` call, accepted or not; rejected messages change nothing
  - first grant fixes the site (`handle_grant`); grants for other loops keep site and webview set
  - an accepted Clone only adds session data for `dest`, which is in the loop's webview set and had none; src also in the set
- not proved
  - trace-level noninterference over the exec code: `lemma_step_frame` is just the per-step frame; the induction in lifecycle.rs is not re-run on this code; link is by matching postconditions, not a Verus import
  - `registered_domain` is a trusted `external_body` fn (spec: uninterpreted pure fn); Servo's `origin_registered_domain_name` (public-suffix list) is unverified
  - the constellation's side: that it sends right grants (site = loop's key, popup granted to opener's loop, ids never reused); modelled only as "Grant calls arrive"
  - the forwarder thread / `scoped_to` (sender identity from the channel); channel semantics trusted
  - Clone reads all of `src`'s origins, which may include other sites' data when a webview hosts several loops; the check is only webview membership
  - same-site origins share a partition; webview dimension of Read/Write is only checked as membership, not as data keying
- gaps to Servo code
  - types: ids, `Host`, `ImmutableOrigin` are `u64`; `Msg` drops payloads/reply senders, and only Read/Write/Clone/Other exist; one `i64` per site stands in for SQLite environments and `session_data` (a set of webviews)
  - `HashMapWithView`/`HashSetWithView` (vstd) instead of `FxHashMap`/`FxHashSet`; `handle_grant` uses remove+insert instead of `entry().or_default()`; `Grant.site` match instead of `take().or()`
  - `from_script` is not the real `start` loop: no `recv`, `warn!`, `Exit`, or `handle` dispatch; `serve` is an abstract effect, not the real `set_item` etc. (so "the real handlers only touch the granted key" is unproved)
  - `Msg::Other` collapses Length/Key/Keys/RemoveItem/Clear/GetItem/SetItem variants too: real ones are all rejected-or-`allows`-checked by the same arms, but that match is not verified
  - to drop into Servo: build `verus` with `--cfg verus_keep_ghost`-style `verus!` macros via `vstd` as an optional dep, make the module generic over `Host`/`Origin` with `Eq`+`Hash`, add `external_body` specs for `origin_registered_domain_name`, then verify `script_may_send`/`Grant::allows`/grant handling in place; the real handlers need an `assume_specification` or proofs of their own
