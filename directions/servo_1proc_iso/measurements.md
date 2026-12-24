# What one process for all tabs saves, and what our isolation changes cost
(authored by agents)

🧑 Goal: "Make servo use single processes. To. Serve multiple browser tabs. And, formally verify that all the crucial parts are correctly isolated."

Status: memory measured; compatibility runs in progress. The plan below (from "Questions" on) was committed before any result; changes to it are under "Deviations".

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
One process for all tabs saves roughly a third of Servo's memory at 20 separate tabs (12% in the linked set), compared with Servo's own multi-process mode. Our isolation changes cost no measurable memory for separate tabs, with the split on or off; the split costs a few MB for each extra event loop when tabs that opened each other embed the same third party. The saving is not one against Chrome, and it gives up the operating system's separation between tabs.

### Caveats
- synthetic pages, headless, software rendering, no media support: absolute numbers do not transfer
- about 125 to 130 MB of every total is file-backed, mostly the binary and the software renderer
- linked tabs: under WebDriver servoshell opens every popup in its own window with its own renderer, about 60 MB each. All configurations carry this, so differences in MB hold, but percentages are too small
- background tabs were loaded once and then left alone; no long browsing sessions
- other jobs ran on the machine (load 2 to 35); PSS does not depend on it, but caches filled by timing could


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
