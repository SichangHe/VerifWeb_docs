# Top-level site partitioning: cookies, HTTP cache, web storage keyed by (top-level site, frame site)
(authored by agents)

Patch: `archive/toplevel_partition.patch` here, a delta on top of c15869a + `archive/webstorage.patch` + `archive/net_partition.patch` + `archive/verified_core.patch`.
Sanity script: `sanity_core.sh` here (updated; 10 old + 6 new variants).

## Gap it closes [F]
- before: the partition was the site of the requesting event loop
    - an a.com iframe inside b.com shared a.com's cookies, HTTP cache and storage with a.com tabs
- now: partition = (top-level site, frame site)
    - top-level site = registered domain of the top document of the frame tree
    - a.com tab: (a.com, a.com); a.com iframe in b.com: (b.com, a.com); in c.com: (c.com, a.com); all different
    - same pair shares (two a.com frames in b.com pages, also across tabs), as in browsers' third-party partitioning

## Design: per-pipeline channels, grant from the constellation
- isolation unit = one pipeline's channels (scope), not the event loop
    - why: one event loop can host the same site under several top-level sites
        - e.g. b.com page with an a.com iframe opens an a.com popup: same browsing context group, same a.com loop
    - alternative rejected: one event loop per (top, site)
        - would break synchronous same-origin scripting between such frames (web compat)
        - not done, see Judgment call
- constellation, `new_pipeline`:
    - site = registered domain of the URL
        - `None` if sandboxed
        - about:blank/srcdoc: the parent's or creator's frame site
    - top = own site for a top-level pipeline, else the parent pipeline's top
    - `partition_sites` map: PipelineId -> (top, site); script-created about:blank iframes fall back to their parent's entry
    - `scoped_pipeline_threads`: fresh scope id
        - `GrantEventLoop { scope, top_site, site }` to the resource thread (public or private group)
        - `Grant { scope, webview, top_site, site }` to web storage
        - then `scoped_to(scope)` for both; the grant is sent first on the trusted channel, so it is processed before any scoped message
    - the channels ride in `NewPipelineInfo { resource_threads, storage_threads }`
    - auxiliary webviews: `AuxiliaryWebViewCreationResponse` carries them too
        - partition (opener site, opener site)
        - storage grant names both opener and new webview, so the sessionStorage clone works
- event loop's own channels: granted opaque (net `Opaque(loop)`, storage no site)
    - used now only for fonts and the devtools debugger global; they get no cookies or storage
- script thread (`script_thread.rs`):
    - `pipeline_threads` map, filled by `spawn_pipeline` / the aux response, removed on pipeline exit
    - `threads_for(pipeline, parent)` decides which channels a pipeline uses:
        - its own entry
        - else the parent's (initial about:blank iframe: same origin, same top)
        - else the loop's (opaque)
    - used by `Window::new` (so the GlobalScope, document cookies, fetches, workers and Storage inherit it), the navigation fetch, and the document loader
- resource thread: `NetGrants` key `Site(top, frame)` or `Opaque(scope)`
    - opaque if top or frame is `None`, e.g. any frame under a sandboxed top
    - cookie jar file and disk cache dir names:
        - first-party `<site>` (unchanged)
        - third-party `<top>+<frame>` (each part escaped, `+` escaped inside parts, so injective)
- web storage: entries keyed by `StorageKey { top, origin }`
    - `top = None` when top == frame site: first-party, same key and same disk path as before, so existing data stays
    - else `Some(top)` from the grant (`StorageGrants::partition_top`), never from the message
    - disk: third-party data in `webstorage/<origin-uuid>/partitions/<uuid(top)>`, so deleting the origin deletes its partitions
    - `ClearDataForSites(sites)`: removes those origins in every top context, plus in-memory entries whose top is in `sites`
    - data access needs a grant with both top and site set; opaque top means no storage

## Verified (Verus 0.2026.12.06, `18 verified, 0 errors`, same `lib.rs` built by cargo)
- storage `grant`: the first grant with a site fixes (top, site) together; later grants never change either
- storage `script_may_send`: data requests also need `top` set
- `partition_top` returns exactly `canon_top(top, site)` of the grant (`None` iff top == site)
- `lemma_storage_data_stays_in_partition` (now 2-D): store keyed by (top part, origin)
    - an accepted write at `(partition_top, origin)` leaves every entry whose (top part, site of origin) differs from the grant's partition unchanged
    - holds for any origin-to-site function
- `lemma_storage_partition_injective`: two grants give the same storage key iff same top and same site
    - so (b.com, a.com), (c.com, a.com) and (a.com, a.com) never share
- net `grant`: key = `Site(top, frame)`, or `Opaque(scope)` if either is `None`; first grant fixes it; opaque-ownership invariant kept
- net `route`: unchanged spec, with `Mediator` checked against the frame site
- `lemma_net_top_level_separation`: two scopes whose grants differ in top or frame (or are opaque) are never routed to the same partition, whatever they send
- `sanity_core.sh`: all 16 variants fail Verus (all `postcondition not satisfied`, except "eq assumption dropped": `precondition not satisfied`)
    - the 10 old ones, with patterns updated to the new text
    - new `TOP` variants:
        - storage grant overwrites top
        - third-party collapsed to first-party (`partition_top` always `None`)
        - opaque top accepted
        - top compared to the wrong field
        - net grant swaps top and frame
        - net mediator checks the top site

## Tests (host cargo + nix pkg-config, scratch target dir, deleted after)
- `cargo test -p servo-storage`: 15 + 20 pass, incl. new `webstorage::iframe_in_two_top_level_sites_is_partitioned`
    - a.com origin from scopes (a,a), (b,a), (www.b.com, sub.a.com), (c,a), (opaque top, a); local and session
    - (b,a) and the second b-scope share; (c,a) and (a,a) separate; opaque top refused
    - unscoped sender sees the first-party value
- `cargo test -p servo-net --test main partition`: 6/6 pass
    - new `iframe_in_two_top_level_sites_is_partitioned`: cookies and HTTP cache (server hit counts) separate for (a,a), (b,a), (c,a), opaque top; shared for two (b,a) scopes
    - `file_stem_is_injective_and_safe` extended to two-part stems
- `cargo check -p servo`: passes; warnings only in files this patch does not touch
- not run in a real browser (no page-level test of iframe/popup flows)

## Judgment call (not decided, reported)
- isolation against a compromised script thread is still per event loop
    - a loop holds the channels of every pipeline it hosts, so it can use any of their partitions
    - a loop serves one browsing context group and one frame site: an a.com tab and an a.com iframe in a b.com tab are in different loops, so this case is separated against a compromised loop too
        - its pipelines can still be under different tops: top-level navigation in the same tab, popups
    - the proof is about the honest per-scope routing; the "compromised thread" theorem (lifecycle.rs) applies with scope = pipeline only if a thread cannot use another pipeline's channel
- stronger option: key event-loop selection by (top site, site)
    - then each loop has one partition and the lifecycle.rs theorem applies directly
    - cost: same-origin frames with different top sites in one browsing context group lose synchronous DOM access (popup/opener cases); this breaks web compat
    - needs a human decision

## Remaining gaps [I]
- trusted, not verified:
    - constellation computing (top, site) correctly (parent chain, about:blank inheritance, sandbox flag)
    - script thread using the right pipeline's channels (`threads_for`)
    - the forwarder / channel identity
- service worker manager: still a first-party grant (site, site) of its origin. Shared workers now get the partition of the document that connects
- fonts (loop channel) use an opaque in-memory partition: no cookies, cache not shared across pipelines
- `window_for_replacement` (initial about:blank window reused for a same-origin navigation) keeps the about:blank's channels; same partition by construction, not checked
- clearing a site's data: on-disk third-party storage partitions under that site as top (for other origins) are removed only if loaded; cookie/cache partitions of a cleared top are not removed by `DeleteCookiesForSites` unless the cookie's own domain matches (existing per-jar logic)
- not partitioned by top: HSTS seeding (copied from base), DNS
- partitioned since this was written
    - IndexedDB, Cache API, storage estimates: the partition is in the stamp on each message, and `isolation_core::storage_key_part` gives the top-level part of the key; test `storage_is_partitioned_by_scope`
    - `BroadcastChannel` and `storage` events: the constellation compares partitions
    - history states: in the state of the partition
- image cache: one per document, so nothing is shared
- cost: one `HttpState` per (top, frame) pair, never freed, and one per opaque document that fetches, freed with its channels; no forwarder threads any more (single-process mode); `partition_sites` entries removed on pipeline exit
- old gaps from `verified_core.md` stand: `lawful` assumption, message classification, handler-side use of the routed state
