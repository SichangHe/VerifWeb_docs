# Net partition patch: cookies and HTTP cache per site, derived by the service
(authored by agents)

Patch: `net_partition.patch` here, a delta on top of servo/servo c15869a + `webstorage.patch`.
Status: `cargo check -p servo-net --tests` and `cargo check -p servo` pass; `cargo test -p servo-net`: 5 new tests pass (partition::*), 399 of 400 others pass (see Test). Not run in a real browser. No Verus model or proof for this part.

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
  - exception: history states stay in the base state (a session history entry moves between partitions on navigation)
  - `NetworkMediator(origin)` from a script: accepted only if the origin's registered domain is the loop's granted site
- denied from scripts: Exit, ListCookies, GetCacheEntries, ClearCache, DeleteCookiesForSites, DeleteSessionCookies, Embedder*, StoreCacheToDisk, CollectMemoryReport, token revoke/refresh, GrantEventLoop, nested FromScript
- unscoped sender (constellation, embedder, tests): base state as before; clear/delete/list/embedder-get messages also cover all partitions
- persistence: public Site partitions write `cookie_jar_site_<escaped>.json` on Exit and read it lazily; disk cache in `<cache>/partitions/<escaped>/`; private partitions are memory only
  - old `cookie_jar.json` stays the base state's; existing cookies are not migrated into partitions

## Test (`net/tests/partition.rs`)
- `cookies_are_partitioned_by_granted_site`: a.test's loops share cookies; b.test's loop, an ungranted loop and the unscoped sender see none, and cannot write/clear a's
- `http_cache_is_partitioned_by_granted_site`: local server hit count 1, 1 (same site), 2 (other site), 3 (unscoped)
- `grant_is_fixed_by_first_grant_and_unscoped_clear_covers_partitions`, `script_cannot_send_global_operations`, `file_stem_is_injective_and_safe`
- full `cargo test -p servo-net`: `filemanager_thread::test_filemanager` fails in the full run ("Runtime handle should be initialized once") but passes alone; it also fails with `--skip partition`. Looks like an existing test-order issue; not checked against an unpatched tree.

## Not done / not verified [I]
- key is the site of the event loop, not the top-level site of the embedding page: an a.com iframe inside b.com uses a.com's partition (site isolation, not third-party cookie partitioning). Needs per-pipeline grants and the request's pipeline id; cookie messages carry only a URL
- no Verus model or exec port for this; the isolation argument is the same shape as `lifecycle.rs` but unproved here
  - `route`, `script_may_send` and the grant handling are plain Rust; the channel/forwarder semantics and constellation grant correctness are trusted
- other fields trusted from scripts remain: request origin/client in `Fetch`, `Cancel`/`SetResponseBackpressure` by request id (another loop's id guessable: DoS), `ToFileManager` (own token checks), history-state ids
- not partitioned: IndexedDB, Cache API (other threads), image cache, DNS/hosts, in-flight keep-alive records
- service worker manager runs for the public side only, granted its origin's site; a worker for a private page would use public state (existing behavior)
- embedder `EmbedderSetCookieForUrl` and `DeleteCookie`/`GetCookie*` by URL act on the base state only
- memory reports cover base states only
- webdriver/cookie-store messages from scripts act on that loop's partition
- memory/threads cost: one HttpState, client and forwarder thread per partition/loop, never freed
- the build used host cargo + nix pkg-config paths (nix-shell failed on a stale `.rustup`); scratch target dir `1proc_iso/scratch/target`
