# What one process for all tabs saves, and what our isolation changes cost
(authored by agents)

🧑 Goal: "Make servo use single processes. To. Serve multiple browser tabs. And, formally verify that all the crucial parts are correctly isolated."

Status: done, except load times and sandboxed multi-process. The plan below (from "Questions" on) was committed before any result; changes to it are under "Deviations".

Which commit each number belongs to
- memory: ours is `b83728e43` in the first results; `11764c3f4` under "Memory again on the final code", on a second lab machine
- compatibility: ours is `b83728e43`, and `11764c3f4` (branch `oak-1proc-iso-sandbox-fixes`) under "After the fixes"
- stock is `c15869a26` everywhere

## Results: memory
Total memory of all Servo processes (PSS + swap) in MB: median (minimum-maximum) of 5 runs; +/- is against stock with one process.

| 20 tabs | stock, one process | stock, multi-process | ours, split off | ours, split on |
|---|---|---|---|---|
| light pages, 20 sites | 322 (320-325) | 502 (499-504), **+56%** | 323 (319-326) | 325 (320-331) |
| light pages, one site | 324 (321-326) | 499 (497-508), **+54%** | 322 (318-324) | 321 (317-328) |
| heavy pages, 20 sites | 1244 (1238-1247) | 1786 (1778-1796), **+44%** | 1252 (1239-1255) | 1252 (1237-1264) |
| heavy pages, one site | 1249 (1238-1255) | 1784 (1776-1793), **+43%** | 1252 (1243-1258) | 1250 (1244-1258) |
| linked pages with a shared third-party frame | 1454 (1449-1454) | 1647 (1645-1650), **+13%** | 1455 (1450-1456) | 1506 (1500-1507), +4% |

| MB per extra tab, (20 tabs - 1 tab) / 19 | stock, one process | stock, multi-process | ours, split off | ours, split on |
|---|---|---|---|---|
| light, 20 sites | 5.1 | 14.3 | 5.0 | 5.3 |
| heavy, 20 sites | 49.6 | 77.2 | 49.9 | 50.0 |
| linked | 64.5 | 73.7 | 64.4 | 67.1 |

- [F] one process saves memory, and more with more tabs
    - 20 separate tabs: 180 MB less with light pages, 543 MB less with heavy ones; put the other way, 30 to 36% below multi-process
    - 1 tab: 7 MB (light), below the threshold; 16 MB (heavy), 5%, just above it
- [F] our changes with the split off: no difference shown in any set or count (at most 9 MB, 2%)
- [F] our changes with the split on, separate tabs: no difference shown (at most 9 MB, 1%)
- [F] our changes with the split on, linked tabs: 52 MB more at 20 tabs, for 19 more script threads, so 2.7 MB per extra event loop
    - ranges do not overlap, but 4% is below the 5% threshold set in advance, so it does not count as meaningful by that rule
    - the percentage is understated: see the caveat on linked tabs
- [F] processes and threads at 20 tabs

| | stock, one process | stock, multi-process | ours, split off | ours, split on |
|---|---|---|---|---|
| separate tabs | 1 process, 132 threads | 21, 481 | 1, 132 | 1, 132 |
| linked tabs | 1, 266 | 22, 633 | 1, 266 | 1, 285 |

- [F] multi-process: private 446 and shared 56 MB (light), 1726 and 58 MB (heavy); one process: all private but about 1 MB
- [F] the counts confirm the code reading: one process per separate tab, also for 20 tabs of one site; in the linked set the third-party frames of all 20 tabs share one process
- [F] each content process holds about 16 MB with a light page, 67 MB with a heavy one; the main process also grows, by about 13 MB per heavy tab over a light one
    - [I] probably images and display data held on both sides; not checked
- [F] the compile-time feature `multiprocess` alone changes nothing measurable in single-process mode: 323 (318-327) without it against 322 (light), 1238 (1233-1240) against 1244 (heavy)
- [F] multi-process was reliable: every tab loaded and stayed alive in all 25 runs, up to 20 tabs
    - its sandbox was off. With `--sandbox` Servo does not start on this machine: its coordinating thread panics with "Permission denied" in the `gaol` library while creating a user namespace; Ubuntu's AppArmor setting that restricts these is on
    - so a sandboxed multi-process Servo, the fair security comparison, is not measured

### What this means
One process for all tabs saves roughly a third of Servo's memory at 20 separate tabs (27 to 36% over both measurements; 12% in the linked set), compared with Servo's own multi-process mode. Our isolation changes cost no measurable memory for separate tabs, with the split on or off; the split costs a few MB for each extra event loop when tabs that opened each other embed the same third party. The saving is not one against Chrome, and it gives up the operating system's separation between tabs.

### Caveats
- synthetic pages, headless, software rendering, no media support: absolute numbers do not transfer
- about 125 to 130 MB of every total is file-backed, mostly the binary and the software renderer
- linked tabs: under WebDriver servoshell opens every popup in its own window with its own renderer, about 60 MB each. All configurations carry this, so differences in MB hold, but percentages are too small
- background tabs were loaded once and then left alone; no long browsing sessions
- other jobs ran on the machine (load 2 to 35); PSS does not depend on it, but caches filled by timing could

## Memory again on the final code
Why: the memory results above are for `b83728e43`, before the coordinator's permission ledger and the sandbox fixes.

### Plan, committed before any result
- question: does ours at `11764c3f4` use more memory than stock with one process at 20 tabs, split off or on; second, how much one process saves against stock's multi-process mode there
- stock `c15869a26`, ours `11764c3f4`, both built on a second lab machine with the same compiler, profile and features as before
- configurations: stock-1p, stock-mp, ours-off, ours-on; same flags as below
- sets: light-diff, heavy-diff, linked; 20 tabs only, 5 repeats, configurations interleaved with the order rotated each repeat
- same scripts, metric, settling rule and three-part threshold for a meaningful difference as below
- different from before: tabs go straight to 20, without stops at 1, 5 and 10; memory cap 6 GB without swap
- absolute numbers are not compared with the first machine's; only differences between configurations on the same machine count

### Result
[F] Final code (`11764c3f4`), second lab machine. MB, median (minimum-maximum) of 5 runs; +/- is against stock with one process.

| 20 tabs | stock, one process | stock, multi-process | ours, split off | ours, split on |
|---|---|---|---|---|
| light pages, 20 sites | 328 (327-328) | 508 (503-508), **+55%** | 329 (329-337) | 329 (325-335) |
| heavy pages, 20 sites | 1317 (1311-1320) | 1813 (1802-1826), **+38%** | 1316 (1313-1318) | 1308 (1300-1325) |
| linked pages with a shared third-party frame | 1470 (1469-1474) | 1668 (1664-1674), **+13%** | 1471 (1468-1473) | 1517 (1513-1519), +3% |

- same answer as for the older commit
    - split off: no difference shown, medians within 1 MB
        - light pages: the ranges do not overlap, but the difference is 1 MB
    - split on, separate tabs: no difference shown (at most 9 MB less, 1%)
    - split on, linked tabs: 47 MB more, for 19 more script threads, about 2.5 MB per extra event loop; below the 5% threshold
- one process against stock's multi-process mode: 180, 496 and 197 MB less, so 35, 27 and 12% below it
- process and thread counts are the same as in the older measurement
- 60 of 60 runs loaded all 20 tabs and settled; no swap, no process killed, highest use 1.7 of 6 GB
- load was 11 to 30 from other jobs during the runs

## Results: compatibility
Ours at `b83728e43`, before the fixes; for the state after them, see "After the fixes" below.

[F] unless marked. 918 web platform test pages (5520 subtests), stock against ours, both in one process.
- 19 pages gave a different result somewhere; rerun 5 times per configuration: 18 stable changes, 1 flaky (`window-open-multi-global.html`, never passes)

| stable changes, pages | split off | split on |
|---|---|---|
| better than stock | 5 | 5 |
| passed in stock, fails or hangs with ours | **4** | **11** (the same 4, and 7 more) |
| fails in stock, hangs with ours | 2 | 2 |

### Worse even with the split off: new regressions, most of them fixed since
All concern sandboxed frames. A small local page reproduces each (`topnav.py`).
- popup opened empty, then sent to an address by the sandboxed frame that opened it (`w = window.open(); w.location.href = ...`): the popup stays blank
    - pages: `iframe_sandbox_popups_escaping-3`, `iframe_sandbox_popups_nonescaping-3`
    - the constellation refuses the navigation (log: "Refused ScriptMsg::LoadUrl")
    - [I] the message counts as coming from the blank popup, which has no site, but names the opener's address as referrer, so the referrer check fails; `window.open(url)` sends no referrer and works
- link with `target=_blank rel=opener` in a sandboxed frame whose popups may escape the sandbox: the popup opens, but with an opaque origin, as if still sandboxed
    - page: `iframe_sandbox_popups_escaping-2`
    - [I] we add the flags of the document that starts a navigation to those of its target
- frame inside a sandboxed frame navigates the top page, with permission to: `SecurityError`
    - page: `sandbox-top-navigation-grandchild-unsandboxed-inherit`
    - only if the inner frame's address is of the top page's site; for other sites stock throws the same error
    - [I] stock overlooks the inherited sandbox and keeps such a frame in the event loop of its site; we give it its own, and Servo cannot set `top.location` across event loops
- fails in stock, hangs with ours: `regression-1399759` (2 variants), sending another site's frame to `about:srcdoc`; refused by the constellation. It should not work, but the page never hears of it

### Worse only with the split on
- 7 pages in which a sandboxed frame opens a popup: `iframe_sandbox_popups_escaping-1`, `iframe_sandbox_popups_nonescaping-1` and `-2`, `sandbox-inherit-to-blank-document-unsandboxed-frame`, `about-blank-popup-navigated-by-non-opener` (3 variants)
- one known cause: such popups are blocked and `window.open` returns null (`loop_split.md`)

### Better than stock, split off or on
- `partitioned-cookies.tentative`: a partitioned cookie is no longer visible under another top-level site
- `clear-window-name-csp-sandbox`: [I] a document that its server sandboxed moves to a new pipeline, so it no longer keeps the window name
- `about-blank-iframe-navigated-by-itself` (2 variants): [I] an `about:blank` frame gets the origin of whoever sent it there
- `document-domain` (web storage): [I] `storage` events go by partition, so they reach a blank frame

### What this means
With the split off, our changes broke three rare patterns, all in sandboxed frames. Two were bugs and are fixed; the third is a cost of the design (next section). With the split on, sandboxed frames cannot open popups at all, which embedded ads, payment and login frames may need.

### After the fixes: `11764c3f4`
Tested as `1d9e37ab1`, the same code before a rebase onto two commits that only add proofs.

[F] unless marked. Same 918 pages and 16 parts, once with the split off and once on; the 19 pages above 5 more times. Compared with the saved stock runs.

| passed in stock, fails or hangs with ours, pages | split off | split on |
|---|---|---|
| before, `b83728e43` | 4 | 11 |
| after, `11764c3f4` | **1** | 11 |

| page, split off | stock | before | after |
|---|---|---|---|
| `iframe_sandbox_popups_escaping-3`, `..._nonescaping-3` | pass | hang | **pass** |
| `iframe_sandbox_popups_escaping-2` | pass | fail | **pass** |
| `sandbox-top-navigation-grandchild-unsandboxed-inherit` | pass | fail | fail |
| `regression-1399759`, 2 variants | fail | hang | **pass** |
| `about-srcdoc-navigation-blocked`, 2 of 3 subtests | fail | fail | **pass** |

- the first four rows: 5 of 5 reruns agree; also for `about-srcdoc-navigation-blocked` with ours after the fixes, but its stock and before values are from one run each
- no other page got worse, and none newly hangs or crashes, with the split off or on
- 2 more pages differed in the full runs, but not in all of 5 reruns, so flaky: `008.html`, `cross-origin-top-navigation-with-user-activation-in-parent` (stock fails or hangs in both)
- fixed: popup opened empty, then navigated (`dbe9502a7`)
    - the message comes from the script thread for the popup's blank page, but speaks for the document that starts the navigation, named in it as creator
    - its referrer may now belong to either; the sender must host both, as before, so the referrer or origin of another thread's document is still refused (tested)
- fixed: link to a popup that may escape the sandbox (`62dd0d59c`)
    - links and `location` sent the flags of the document that starts the navigation; now those of what is navigated, as the HTML standard says
    - popups that may not escape get the flags when opened, and stay sandboxed also after a further navigation (tested)
- fixed: another document sends a frame to `about:srcdoc` (`11764c3f4`): it now gets a blank page with an opaque origin and a load event, instead of nothing
- left: a frame inside a sandboxed frame navigates the top page. The choice of event loop is right, but the standard allows this navigation, so it stays a compatibility gap
    - by the standard the inner frame inherits the sandbox, so its origin is opaque and it should not share the event loop of the top page's site; stock lets it, only because it overlooks the inherited flags
    - the missing part is setting `top.location` across event loops, which Servo refuses for every pair of sites, in stock too
    - sharing the loop again would undo the separation; the right fix is a cross-loop navigation in Servo, with the check for `allow-top-navigation` in the constellation
- with the split on, the popup pages still hang or fail: the split blocks such popups before any of this matters
- all 62 page tests in `site_isolation.rs` pass, 4 of them new; `cargo check -p servo` passes

### Not covered
- only the chosen folders: no service workers, IndexedDB, shared workers or fetch tests
- embedded frames of other sites opening popups are blocked by the split, too; few of these tests exercise that
- stock multi-process was not run on these tests

## Questions
1. How much memory does Servo save with all tabs in one process, against its own multi-process mode?
2. How much memory do our isolation changes add, with the split preference off and on?
3. Which web platform tests change result because of our changes?

An unfavourable or negligible answer is a result and is reported as such.

## What "saving" is measured against
- Baseline: the same Servo build run with `--multiprocess`, on the same pages. Not Chrome.
- What Servo puts in a process then, read in the code at `c15869a26`; process counts in the runs will check it
    - one main process: user interface, network, storage, painting, and the constellation (the thread that coordinates tabs)
    - one content process per script event loop (`event_loop.rs`: `EventLoop::spawn` calls `spawn_in_process`)
    - one event loop per (group of tabs that opened each other, registered domain) (`constellation.rs`: `BrowsingContextGroup::event_loops`)
        - two separately opened tabs of one site: two processes
        - a page and its frame from another site: two processes
        - each frame or page with a sandboxed origin: its own process
    - so it is neither one per site nor one per tab
- Chrome on desktop, from its document "Process Model and Site Isolation", not measured here
    - a process is locked to one site, but one site can have several: separately opened tabs of one site usually get their own until a soft limit, then share
    - frames reuse a process of their site from any tab, even below the limit; Servo never does this across tab groups
    - so Servo's multi-process mode can start more processes than Chrome for the same tabs, and a saving here is not a saving against Chrome

## Configurations
| name | commit | flags |
|---|---|---|
| stock-1p | `c15869a26` | none (single process is the default) |
| stock-mp | `c15869a26` | `--multiprocess` |
| ours-off | `b83728e43` | none |
| ours-on | `b83728e43` | `--pref site_isolation_split_event_loops_by_top_level=true` |

- same optimised profile, no debug info, same features for both commits; headless, software rendering
- stock-mp runs without its sandbox, which is a separate flag (`--sandbox`) and off by default; one attempt with it on, reported only as works or not
- `multiprocess` is a compile-time feature, on by default in servoshell, so all four have it
    - with it but without the flag, Servo still uses in-memory channels (`generic_channel/mod.rs`: `use_ipc`), so little effect is expected
    - check: stock built without the feature against stock-1p, light and heavy different-site sets, same counts and repeats

## Pages
Generated files, one local server, `*.test` names mapped to 127.0.0.1 by `--host-file`. No outside traffic.
- light: about 30 paragraphs and a small script
- heavy: 3000 elements with styles, 200,000 live JavaScript objects, four 800x600 images
- synthetic, so absolute numbers do not transfer to real sites

| set | tabs |
|---|---|
| light-same, heavy-same | separate tabs, all on one site |
| light-diff, heavy-diff | separate tabs, each on its own site |
| linked | light pages on different sites, opened with `window.open` from the first; each embeds a frame of one common third site |

- in the first four sets the split preference should change nothing: separate tabs never share an event loop
- `linked` is where it should cost: off, all frames share one event loop; on, one each

## Memory procedure
- one fresh browser and profile per run; tabs added to 1, 5, 10, 20 and measured at each count, so counts within a run are not independent
- tabs driven by WebDriver. If a new tab's blank page keeps an extra event loop alive, replace that history entry instead of navigating, in all configurations
- settled: every page reports loaded, then at least 10 s, then total within 1% over three samples 3 s apart; give up after 60 s and mark the run
- metric: PSS + swapped PSS from `/proc/PID/smaps_rollup`, summed over all Servo processes (server and driver excluded)
    - split: private (`Private_*`), the rest shared; also anonymous and file-backed parts
    - also process count, thread count, load average
- 5 repeats; the four configurations interleaved, order rotated each repeat
- runs under a memory cap of 6 GB; a run counts only if peak stays under 80% of it and no process is killed
- reported: median, minimum to maximum; cost per tab = (20 tabs - 1 tab) / 19

## What counts as a meaningful difference
- all three: medians differ by at least 5%; by at least 10 MB; ranges of the 5 repeats do not overlap
- otherwise: "no difference shown", with the observed difference and spread
- reliability of stock-mp: a count is "reliable" if all 5 repeats load every tab and all processes stay alive; otherwise failures are listed and that count gets no memory figure

## Load time (secondary)
- navigation start to load event, light and heavy, 1 tab, at least 5 repeats, interleaved
- only while load average is below 8 on 64 cores and no other heavy job runs; if that never happens, none are reported

## Compatibility
Fixed subset of web platform tests at the pinned commits, testharness tests only:
- `webstorage`, `cookies`, `webmessaging`
- `html/browsers/windows`, `html/browsers/the-window-object`, `html/browsers/origin`
- `html/browsers/browsing-the-web/navigating-across-documents`
- `html/semantics/embedded-content/the-iframe-element`

Procedure
- three configurations: stock-1p, ours-off, ours-on; test files from `c15869a26` for all
- compare actual results per subtest, not against Servo's expectation files
- every test with a changed result is rerun 5 times in each configuration
    - change: all 5 agree within each configuration and differ between them
    - otherwise flaky, listed as a count
- each remaining change is explained from the test and the code

## If time runs short
Drop load times first, then the 20-tab runs.

## Deviations
- both commits built with servoshell's feature group `default_base`: like the default but without media playback, as the GStreamer development files are missing here
- profile: Servo's normal `release`, no debug info
- memory cap 3 GB instead of 6, to be admitted sooner; highest use was 1.8 GB (60%), no process killed
- the check without the `multiprocess` feature was interleaved with the other configurations
- load times: not measured. Load fell below 8 at times, but other heavy jobs were running whenever checked
- compatibility runs split into 16 fixed parts, the same for each configuration, as leftover popup windows filled the memory cap in a first attempt; that attempt was discarded before any comparison
- the last reruns had a 2 GB cap, with no process killed
- compatibility after the fixes: the 19 pages, and parts 1 to 7 (both settings) and 8 (split off), ran on the machine used before; part 8 (split on), parts 9 to 16 and the reruns of 3 more pages ran on a second lab machine with the same system version, libraries and binary, from part 10 on with 6 browsers at a time instead of 3
    - stock was not run on the second machine; no page got worse there, so there was nothing to check against it
    - part of the runs on the first machine swapped at their memory cap (516 MB), which can cause false timeouts; no page newly timed out, so none needed a rerun for that
