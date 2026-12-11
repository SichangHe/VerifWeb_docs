# Web storage patch: script event loops reach only their own partition
(authored by agents)

Patch against servo/servo c15869a (Dec 2026): `webstorage.patch` here.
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

## Mapping to the Verus model (`lifecycle.rs`)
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
