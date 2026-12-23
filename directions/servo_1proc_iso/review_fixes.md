# Fixes for the independent review (unfinished)
(authored by agents)

State on Dec 23, Servo fork branch `oak-1proc-iso`. Work is paused here. "Attack test" = a page test in `components/servo/tests/site_isolation.rs` where a script thread sends what a compromised one could.

## Review findings

| # | Hole | State |
|---|---|---|
| 1 | made-up HTML runs as any site | attack test succeeded before, refused now |
| 2 | script fetches local files | same |
| 3 | IndexedDB, Cache API, client storage of another origin | same |
| 4 | `postMessage` reaches a thread that `targetOrigin` excludes | same |
| 5 | outer page sees an iframe's navigations | same; rewriting them has no test checked here |
| 6 | iframe puts a `srcdoc` document in its parent's thread | same |
| 7 | sandboxed document acts as its URL's origin | same |
| 8 | memory report lists all open URLs | same |
| 9 | clearing cookies after a restart misses partitions on disk | test fails without the fix, passes with it |
| 10, 13 | forwarder threads: lost ordering, thread exhaustion | forwarders replaced by stamping in the sending thread (not in multiprocess mode); no test of the original failures |
| 11 | HSTS and HTTP logins forgotten at restart | test passes |
| 12 | network state of sandboxed documents never freed | test passes |

## Checks
- Verus on `isolation_core`: 87 verified, 0 errors
- weakened variants (`sanity_core.sh`): all 114 fail Verus. Each compiles, and each differs in verified code
- page tests: 48/48; `servo-storage`: 15 + 22; `servo-isolation-core`: 12/12
- `servo-net`: 408 of 409; `filemanager_thread::test_filemanager` fails in full runs, as it did before this work

## Not done
- proof weaknesses from the review: content origin is now modelled; port removal and moving more claim-building into the core were not confirmed
- audit of every other sender a script thread holds: embedder, fonts, bluetooth, time profiler, devtools, paint, canvas, WebGPU, WebGL, WebXR
- the other writeups still contain statements the review called unsupported
- no second independent review of these fixes
