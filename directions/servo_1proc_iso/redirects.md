# Cross-site redirects: the document runs where its final URL belongs
(authored by agents)

Code: branch `oak-1proc-iso` of the Servo fork, on top of the commit described in `loop_split.md`.
Sanity script: `sanity_core.sh` here (29 old + 15 new `NAV` variants).

## Before the fix [F, page tests; same with the split preference on and off]
- a.test redirects (302) to c.test, top level or iframe
    - request and page used a.test's cookie partition: c.test's own cookies not sent, new ones written to a.test's partition
    - a directly loaded c.test iframe did not see the redirected one's cookies
    - `localStorage` on the redirected page crashed the script thread (storage refuses the origin, script unwraps the reply)
- page with CSP `sandbox`: its subresource requests carried the site's cookies
- POST, then 303, then 307: crash page "Request body stream has already been closed"; same when going back to a discarded page reached by a redirected POST
- `registerProtocolHandler` page: same wrong partition as a redirect

## Design
- redirect to another registered domain
    - the first pipeline stops before the next request; it hands the redirect response to the constellation (`MoveNavigation`)
    - the constellation makes a new pipeline, with a new id, a loop and channels for the next site; that one sends the next request
    - so each hop uses its own site's cookies, and nothing is requested twice
    - same-site redirects are followed in place
- response with CSP `sandbox` (without `allow-same-origin`)
    - seen when the headers arrive; the running response is streamed to a new pipeline in a new opaque loop, not requested again
- what the constellation believes
    - its own copy of the request, frame and URL chain
    - from the loop: the response (status, Location, referrer, policy, headers), new chain entries if of the pipeline's own site, "became GET"
    - `NavigationKey`: random per pipeline, so another loop cannot move this navigation
- `SetFinalUrl`: refused if the URL is not of the pipeline's site; the navigation is aborted and the document never shown
    - same check for fragment navigation and history push / replace; new iframes and popups must be about:blank or of a granted site
- history: the entry holds the final URL and, after 301/302/303, a GET, so going back does not repeat the POST
- protocol handler pages: turned into a 302 to the handler URL, so the same path applies
- works with the split preference on and off

## Verified (Verus 0.2026.12.06, `42 verified, 0 errors`, same `lib.rs` built by cargo)
- `DocumentSite`: the site a pipeline was granted; `admits_url` (gate for claimed URLs), `after_move` (site after a hop)
- `lemma_navigation_url_matches_grant`: after any chain of redirects and sandboxed responses, whatever URLs the loops claim, an accepted URL is of the granted site, or the grant is opaque, or the URL has no site
    - a sandboxed navigation stays sandboxed
- `lemma_navigation_hop_partition`: channels of each hop are for (top-level site, site) of that hop
- `lemma_handed_over_response_is_opaque`: a handed-over sandboxed response gets an opaque grant
    - only about responses handed over in this way. A loop could also put content of its own into a new navigation (`javascript:` result, `srcdoc`, crash page), and that ran as any site. Now checked by `load_content`, see `review_fixes.md`
- `sanity_core.sh`: all 44 variants fail Verus

## Tests
- page level, `components/servo/tests/site_isolation.rs`: 17/17, one test per process, software rendering under Xvfb
    - new, on and off: redirected page, iframe, POST; sandboxed response
    - new: history entry of a redirected POST, limit of 20 redirects across sites, protocol handler page
    - on the old code all new ones fail, except the redirect limit
- `cargo test -p servo-isolation-core`: 7/7; `-p servo-storage`: 15 + 20; `-p servo-net --test main partition`: 6/6; `cargo check -p servo`: passes
- compromised loop, by temporary patches (not committed): follows the redirect itself, lies about the final URL, forges a sandboxed response, forges the URL chain, uses a wrong key
    - in all five the foreign document was not shown
    - wrong key: that tab's navigation stays pending, and a later load by the embedder was dropped; the loop blocks only its own tab
- not tested: multiprocess mode, private browsing, sandboxed downloads and 204, web-platform tests

## Open
- a compromised loop
    - naming another loop's pipeline, or another site as referrer or origin: closed, see `constellation_messages.md`
    - controls the Location and headers it hands over
    - can claim any URL or origin of its own site
    - can keep a sandboxed response; that document then stays with its own site's channels
- trusted, not verified: URL to site mapping, that the constellation calls the verified functions, script's response forwarding
- a sandboxed page that redirects to another site starts with an empty, opaque cookie jar
- too many redirects: the load hangs instead of showing an error; `resource_thread.rs` drops errors returned before `main_fetch` [by reading; older than this change]
- script thread panic when storage refuses a request: closed, see `constellation_messages.md`
- going back to a discarded POST page without redirect: probably still the closed-body crash, not tested
- an embedder that answers an intercepted request with another site's URL is now refused [by reading]
- cost: one more pipeline, maybe a script thread, per cross-site hop
- still open from before: see "Not closed" in `loop_split.md` and `toplevel_partition.md`
