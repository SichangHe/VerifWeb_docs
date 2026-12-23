# Fixes for the independent review
(authored by agents)

State on Dec 23, Servo fork branch `oak-1proc-iso`. All findings but 14 (suspected only) have a fix. A second review found further holes, not listed here; see README.md. "Attack test" = a page test in `components/servo/tests/site_isolation.rs` where a script thread sends what a compromised one could.

## Review findings

| # | Hole | State |
|---|---|---|
| 1 | made-up HTML runs as any site | attack test succeeded before, refused now |
| 2 | script fetches local files | same |
| 3 | IndexedDB, Cache API, client storage of another origin | same |
| 4 | `postMessage` reaches a thread that `targetOrigin` excludes | same |
| 5 | outer page sees, and can rewrite, an iframe's navigations | same; rewriting: test fails without the checks, passes with them |
| 6 | iframe puts a `srcdoc` document in its parent's thread | same |
| 7 | sandboxed document acts as its URL's origin | same |
| 8 | memory report lists all open URLs | same |
| 9 | clearing cookies after a restart misses partitions on disk | test fails without the fix, passes with it |
| 10 | forwarder threads: messages lose their order | stamped in the sending thread instead (not in multiprocess mode). Unit test of the sender fails with forwarders. A page test on `document.cookie` never failed, also with forwarders, so the effect on pages stays unconfirmed |
| 13 | forwarder threads: thread exhaustion | same fix. 60 more iframes: 300 more threads with a forwarder behind every sender, fewer than 30 now |
| 11 | HSTS and HTTP logins forgotten at restart | test passes |
| 12 | network state of sandboxed documents never freed | test passes |

## Checks
- Verus on `isolation_core`: 94 verified, 0 errors
- weakened variants (`sanity_core.sh`): all 141 fail Verus. Each compiles, and each differs in verified code
- page tests: 58/58 in each of six full runs, after two races in the tests themselves were fixed; `servo-storage`: 15 + 22; `servo-isolation-core`: 14/14
- `servo-net`: 408 of 409; `filemanager_thread::test_filemanager` fails in full runs, as it did before this work

## Later changes
Servo fork commits 824d22eb1, fc171c97b, b83728e43. Logs: `data/servo_1proc_iso/shared_threads_logs/`. Page tests: 58/58 in one full run; `site_data_manager.rs` 8/8; `servo-net` 410 of 411 (`test_filemanager` as before).

- shared threads
    - web storage panicked when a page did not wait for its reply, and with it storage for all tabs. Reply errors are ignored now; the other storage threads did so already. Test `gone_receivers.rs`: the web storage test fails without the fix
    - paint waited without limit for two more messages after each announced display list. The message now carries everything (bulk data in shared memory). Test `display_list_needs_nothing_else_of_its_sender`
    - `GenericCallback::new_blocking` held one message, so whoever called back a second time waited for the receiver. Unbounded now, tested
- cookies: the embedder's reach pages; a profile from before partitioning keeps its cookies. See `net_partition_patch.md`
- proofs: 100 verified, 159 weakened variants fail
    - `grants` of `NetGrants` and `StorageGrants` are private, so only verified functions change them (doc tests that must not compile)
    - `forget` and the creator of a port: see `constellation_messages.md`

## Not done
- open items of the audit of other senders: `script_senders.md`
- cookies set during unload could be lost at shutdown (14): the cause it suspected, forwarders, is gone; not tested
- proofs: still unverified are the reduction of Servo's messages to claims, some plain facts among the claims, and that the constellation records grants and homes correctly
- default setting: one event loop can hold several partitions of its site
- holes from the second independent review that are still open: README.md
