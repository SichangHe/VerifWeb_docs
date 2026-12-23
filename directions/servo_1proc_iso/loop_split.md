# One partition per script event loop: loops keyed by (top-level site, site)
(authored by agents)

Code: branch `oak-1proc-iso` of the Servo fork, on top of the commit described in `toplevel_partition.md`.
Sanity script: `sanity_core.sh` here (16 old + 13 new variants).

## Gap it closes [F]
- before: a loop is picked by registered domain within a browsing context group
    - b.com page with an a.com iframe opens an a.com popup: one a.com loop holds the channels of (b.com, a.com) and (a.com, a.com)
    - a compromised script thread could use both partitions
- now, with preference `site_isolation_split_event_loops_by_top_level` (default off, read once at startup)
    - every pipeline channel a loop is handed has the same (private browsing, top-level site, site)

## Design
- `isolation_core`
    - `loop_key(split, top, site)`: lookup key in the group's loop map
        - off: the site alone, as before
        - on: (top, site); `None` (always a new loop) if either is opaque
    - `LoopBinding`: one per `EventLoop`, private fields, lives as long as the loop
        - `admits(private, top, site)`: may this loop host the document
        - `bind(...)`: records the first key, refuses any other afterwards; with the setting off always true
- constellation
    - (top, site) is computed before the loop is picked
    - `scoped_pipeline_threads` is the only place that makes pipeline channels; it calls `bind` first and makes nothing if refused
    - about:blank / srcdoc: parent's or creator's loop only if it admits the key, else lookup by key, else a new loop
        - e.g. a creator under another top-level site; the origin then comes from the load data
    - popup (`window.open`, `target=_blank`): its initial about:blank document lives in the opener's loop, in partition (site, site)
        - opener is first-party: same key, allowed; the popup reuses the opener's channels, and the constellation sends none
            - reason: the reply goes to whoever claimed to be the opener, and that claim is not checked
        - opener under another top-level site, or a sandboxed iframe: refused before the embedder is asked; `window.open` returns null
- also partitioned with the setting on
    - shared workers: manager and network grant per partition of the connecting document (was: per origin)
    - `storage` events: only sent within the partition (was: to every same-origin document)

## Verified (Verus 0.2026.12.06, `33 verified, 0 errors`, same `lib.rs` built by cargo)
- `admits`, `bind`, `loop_key` return exactly their spec
- `lemma_split_loop_one_key`: for any sequence of grant attempts on a loop, any two accepted ones are equal
- `lemma_split_loop_one_partition`: for any two scopes a loop holds, whatever it sends
    - network: both routed to one partition, or each to an opaque partition of that very scope
    - web storage: accepted data requests are for one partition
- `lemma_split_loop_key_injective`: same lookup key implies same non-opaque (top, site)
- `lemma_unsplit_unchanged`: with the setting off nothing is refused and the lookup depends on the site alone
- `sanity_core.sh`: all 29 variants fail Verus

## Tests
- `cargo test -p servo-isolation-core`: 4/4 (binding, lookup key, setting off)
- `cargo test -p servo-storage`: 15 + 20 pass; `cargo test -p servo-net --test main partition`: 6/6; `cargo check -p servo`: passes
- page level, new `components/servo/tests/site_isolation.rs`: 6/6, real pages in one Servo process, one test per process, software rendering under Xvfb
    - b.test with an a.test iframe and an a.test popup
        - off (control, shows the gap): the popup reads the iframe's DOM, the iframe finds the popup by name and reads its DOM, and gets its `storage` event
        - on: `SecurityError`, not found, no event; localStorage separate in both
    - popup from the a.test iframe: opens when off; null when on, also with `noopener`, embedder not asked
    - first-party popup, on and off: opener DOM access both ways, cloned sessionStorage, shared cookies; `document.domain` between two frames of a page
- `cargo test -p servo --test user_content_manager` (has an existing popup test, setting off): 4/4
- a script thread panic ends the test process, so these runs also show no panic on the paths they take
- not tested
    - that each loop has one key in a running Servo: shown only through behavior; no fault injection of a compromised thread
    - third-party frame navigating the top document to about:blank: Servo does not let script navigate a cross-loop window, so a page cannot reach it
    - shared worker partition, private browsing, sandboxed popups, history traversal, multiprocess mode, `postMessage` between two split same-site documents
    - web-platform tests with the setting on

## What breaks for web pages with the setting on
- a document in an iframe of another site cannot open popups at all
    - `window.open` returns null, also with `noopener`; `target=_blank` links do nothing
    - affects login and payment buttons, ads, "open in new tab" links of embeds
- same for sandboxed iframes, even with `allow-popups`
- same-site documents under different top-level sites in one group see each other as cross-origin
    - no DOM access, no lookup by window name, `document.domain` does not help
    - `opener[0]` to a frame in another loop throws, as Servo already does for cross-site frames
        - so such documents often cannot even get a reference to `postMessage` to; a relay through the common page works
- a shared worker or `storage` event no longer connects an iframe with a tab of its site
- unchanged: frames of one page (same top-level site), first-party popups and their opener, `document.domain` between those
- cost: more script threads

## Code that assumed a shared loop [F, by reading and the tests above]
- frames of one page share the top-level site, so same-site frames of a page still share a loop; only popup and opener relations change
- window proxies: `find_window_proxy` misses, so the existing cross-site path is taken (`new_dissimilar_origin`): access throws; nothing asserts that the origins differ
- `window.opener`, `parent`, `postMessage` source: same path
- about:blank origin: `preserved_origin` misses the creator document and falls back to the origin snapshot in the load data
    - later `document.domain` changes of the creator are then not reflected
- popup refused: `creating_a_new_top_level_traversable` already handled a `None` reply

## Not closed: need a larger change [F]
- cross-site redirects
    - a navigation to a.com that redirects to c.com loads c.com's document in the loop, and with the channels, that were picked for a.com
    - the loop still has one key, but the key is not the document's site
    - consequence: with an open redirect on a.com, code of c.com runs in a loop that holds a.com's channels
    - exists with the setting off too; fix: pick the loop after the response arrives, i.e. navigation fetch outside the script thread
- script messages to the constellation carry a pipeline id that the sender chooses
    - a compromised loop can speak for another loop's pipeline (navigate it, post messages, start a shared worker in its partition)
    - it does not get another partition's channels that way: pipelines go to a loop bound to their key, popup replies carry no channels
    - fix: one constellation channel per loop, stamped like the network and storage ones
- service workers: one manager per origin with a first-party grant, also when registered from a third-party iframe (feature is off by default)
- `BroadcastChannel`: routed by origin, not by partition
- popups from third-party iframes: blocked; opening them without opener would need the constellation to create the first document in another loop

## Scope of the claim [I]
- proved: the rule and the lookup key; trusted: that the constellation calls `bind` for the loop it then sends to, and computes (top, site) correctly
- the loop's own channels (fonts, debugger) are a second, opaque grant with no site: no cookies or storage
- "one key" covers network and web storage channels only
    - IndexedDB, Cache API, image cache, history state are not partitioned by top-level site (see `toplevel_partition.md`)
- all loops share one address space: a compromise that reads or writes arbitrary memory is not contained by any of this
