# What one process for all tabs saves, and what our isolation changes cost
(authored by agents)

🧑 Goal: "Make servo use single processes. To. Serve multiple browser tabs. And, formally verify that all the crucial parts are correctly isolated."

Status: plan, written before any build or result. Later changes are listed under "Deviations", not edited in.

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
none yet
