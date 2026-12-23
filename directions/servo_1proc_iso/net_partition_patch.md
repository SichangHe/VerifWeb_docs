# Net partition patch: cookies and HTTP cache per site, derived by the service
(authored by agents)

Patch: `archive/net_partition.patch` here, a delta on top of servo/servo c15869a + `archive/webstorage.patch`.
Status: `cargo check -p servo-net --tests` and `cargo check -p servo` pass; `cargo test -p servo-net`: 5 new tests pass (partition::*), 399 of 400 others pass (see Test). Not run in a real browser. Verus exec port: see Verified.

## Problem it fixes [F]
- every script thread held the shared resource-thread sender; any message was accepted
  - cookie jar, HTTP cache, auth cache, HSTS list and connection pool were keyed by URL, not by who asks (TODO in http_loader.rs)
  - a compromised script could read or write another site's cookies, list or clear all cookies/cache, exit the thread
- now the partition is chosen by the service, from the constellation's grant, not from any request field

## Design (same as web storage)
- `ResourceThreads::scoped_to(event_loop)` (shared/net/lib.rs): fresh channel, forwarder thread wraps each message as `FromScript(event_loop, msg)`; script threads hold only this sender
  - applied to: each script event loop (event_loop.rs), shared workers (own id, granted their origin's site), service worker manager (own id, granted its origin's site)
- constellation sends `GrantEventLoop { event_loop, site }` on the unscoped sender, next to the web storage grant
  - site = registered domain of the pipeline URL (None if sandboxed or auxiliary-popup creation); first grant wins
  - `None` becomes `Opaque(event_loop)`: a partition of its own, memory only
- `PartitionGroup` (net/partition.rs), one for public and one for private (private flag = which receiver the message came in on)
  - `route`: message type must pass `script_may_send`, loop must have a grant, else dropped (reply senders dropped)
  - state for key = a full `HttpState`: own cookie jar, HTTP cache (memory + disk), auth cache, CORS cache, HSTS list (seeded from the base list, then independent), connection pool/TLS client, cert-error overrides
  - history states, too, are per partition (at first they stayed in the base state); removing them covers all partitions
  - `NetworkMediator(origin)` from a script: accepted only if the origin's registered domain is the loop's granted site
- denied from scripts: Exit, ListCookies, GetCacheEntries, ClearCache, DeleteCookiesForSites, DeleteSessionCookies, Embedder*, StoreCacheToDisk, CollectMemoryReport, token revoke/refresh, GrantEventLoop, nested FromScript
- unscoped sender (constellation, embedder, tests): base state as before, but cookies are set in the first-party partition of their URL; clear/delete/list/embedder-get messages also cover all partitions
  - at first only those loaded in this session; now also those on disk (review finding 9)
- persistence: public Site partitions write `cookie_jar_site_<escaped>.json` on Exit and read it lazily; disk cache in `<cache>/partitions/<escaped>/`; private partitions are memory only
  - a `cookie_jar.json` from before partitioning is moved to the first-party partitions at the first start, then deleted, so logins stay. A partition's own version of a cookie wins. Test `old_cookies_move_to_first_party_partitions`
  - not migrated: HTTP logins (`auth_cache.json`)
  - cookies of URLs without a site: `cookie_jar_base.json`

## Test (`net/tests/partition.rs`)
- `cookies_are_partitioned_by_granted_site`: a.test's loops share cookies; b.test's loop, an ungranted loop and the unscoped sender see none, and cannot write/clear a's
- `http_cache_is_partitioned_by_granted_site`: local server hit count 1, 1 (same site), 2 (other site), 3 (unscoped)
- `grant_is_fixed_by_first_grant_and_unscoped_clear_covers_partitions`, `script_cannot_send_global_operations`, `file_stem_is_injective_and_safe`
- full `cargo test -p servo-net`: `filemanager_thread::test_filemanager` fails in the full run ("Runtime handle should be initialized once") but passes alone; it also fails with `--skip partition`. Looks like an existing test-order issue; not checked against an unpatched tree.

## Not done / not verified [I]
- closed by `toplevel_partition.md`: key was the site of the event loop, not also the top-level site of the embedding page
- the Verus port (see Verified) covers the script path only, on an abstract copy of the code
  - `route`, `script_may_send` and the grant handling are plain Rust; the channel/forwarder semantics and constellation grant correctness are trusted
- `Cancel` and `SetResponseBackpressure` name a request by its id only. Not guessable: ids are random UUIDs
- the origins in `Fetch` and `ToFileManager` messages are checked against the grant since the first review; other fields of a request are not (listed in `fetch_claims`)
- not partitioned: DNS/hosts, in-flight keep-alive records. IndexedDB and Cache API have their own partitions, see `toplevel_partition.md`; the image cache is per document
- service worker manager runs for the public side only, granted its origin's site; a worker for a private page would use public state (existing behavior)
- closed: cookies set by the embedder went to the base state, which pages do not read. Setting now uses the first-party partition, reading by URL all partitions. Test `cookies_of_the_embedder_reach_pages`
    - `DeleteCookie` and `GetCookieStringForUrl` on the unscoped sender still use the base state; nobody sends them there
- memory reports cover base states only
- webdriver/cookie-store messages from scripts act on that loop's partition
- memory/threads cost: one HttpState and client per partition, never freed, except that of an opaque document, freed with it. No forwarder threads any more
- the build used host cargo + nix pkg-config paths (nix-shell failed on a stale `.rustup`); scratch target dir `1proc_iso/scratch/target`

## Verified (authored by agents)
`archive/net_exec.rs` (Verus, 27 verified, 0 errors; `archive/sanity_net_exec.sh`: 10 weakened variants, all fail) is an exec port of `from_grant`, `PartitionGroup::grant`, `script_may_send`, `route` and the per-partition effect, same style as `archive/storage_exec.rs`.
Proved, for any sequence-step of the script path (`from_script`):
- the partition is computed from the grant only: every state other than the loop's granted key is unchanged (including existence); the base state changes only for history messages (in this model; Servo now keeps them per partition)
- first grant fixes the key (a later grant never changes it, other loops untouched); `None` site gives `Opaque(loop)`, and an Opaque key belongs only to its own loop (invariant)
- no grant, or a message kind outside `script_may_send` (Exit, List/Clear/Delete*, Embedder*, StoreCacheToDisk, CollectMemoryReport, token, Grant, nested FromScript): dropped, nothing changes, no reply
- accepted store/load acts as exactly `apply` / reads exactly the cell of the granted partition's state, for all six abstract stores (cookie, cache, auth, cors, hsts, pool)
- `NetworkMediator` accepted only if the origin's registered domain equals the granted site (never for Opaque)
Not proved / gaps between this and Servo:
- abstraction: ids/hosts u64 (`Host::to_string` equality becomes u64 equality), `origin_registered_domain_name` trusted, each `HttpState` is 7 i64 cells; real fields are cookie jar, cache with disk dir, etc. Real code operates on `Arc<HttpState>` after `route` returns; that the handler uses only the returned state (and the message's own fields, e.g. Fetch origin/client, cookie URL) is not verified
- the Rust file was not compiled or linked to Verus: it is a hand-written mirror (not extracted), so drift is possible; `route` there is `&mut` with lazy `state_for`, modeled as get-or-empty plus put
- each message kind is collapsed to Store/Load/History/Mediator; which fields a real message touches (e.g. does Fetch only touch own-partition stores) is by classification, not checked. Fetch redirect/CORS across origins inside one partition is not modeled
- unscoped (trusted) sender is out of scope except `GrantEventLoop`; its clear/list-all handlers, persistence (file naming injectivity is only tested), `new_state` seeding of HSTS, disk cache dirs, private/public group separation are not modeled
- channels: that script threads hold only the scoped sender, forwarder wrapping, and constellation grant correctness are trusted
- no liveness, no information flow through timing/resource use/shared non-partitioned stores (listed above under Not done)
