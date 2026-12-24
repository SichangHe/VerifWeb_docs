# Rewriting 5 real sites from their served code: cost and behavior
(authored by agents unless marked 🧑)

🧑 Dec 23: "I think we can give a try to the Java. Right idea with the spare quota. Although I would not put everything into it." (dictated; the JavaScript rewrite idea, see [rewrite_web.md](../rewrite_web.md))

Agents rewrote each site from the code it serves, without looking up its source repository. All rewrites are plain JavaScript; one site also has a Rust version. hn = hn.algolia.com, icons = simpleicons.org, guardian = the front page of theguardian.com/international, xe = the USD/EUR converter page of xe.com, github = the page of the React project on github.com. For the last 3 only that one page is rewritten; links to other pages are compared but not followed. These 3 are snapshots: their `build.mjs` makes them from one recorded page and drops unused style rules, so only what the page fetches later is filled in anew.

## Cost, original → rewrite (measured Dec 23 and 24, Chrome 159 headless)

Medians of 5 fresh profiles, above an empty page (36 MB, 0.1 s). "used" = after replaying random trace i in repeat i, at least 25 actions. Memory = private memory of the page's renderer process after garbage collection. Download and script are recompressed with Brotli 5, so both versions are compressed alike. Processor time is that of the busiest renderer.

| site | memory at load, MB | memory used, MB | download, MB | script, KB | processor time used, s |
|---|---|---|---|---|---|
| hn | 9.4 → 0.1 | 28.3 → 13.9 (−51%) | 1.07 → 0.55 | 533 → 16 | 2.1 → 1.6 |
| icons | 67 → 1 | 79 → 9 (−89%) | 2.39 → 2.11 | 2,363 → 29 | 1.8 → 0.9 |
| guardian | 61.8 → 40.9 | 78.6 → 55.0 (−30%) | 2.10 → 1.67 | 412 → 8 | 6.6 → 6.0 |
| xe (round 2) | 46.9 → 21.0 | 71.1 → 45.8 (−36%) | 1.27 → 0.60 | 698 → 45 | 12.6 → 6.1 |
| xe (round 1, other traces) | 47.3 → 21.1 | 82.8 → 51.9 (−37%) | 1.42 → 0.61 | 658 → 27 | 10.8 → 7.2 |
| github (round 3) | 54.6 → 11.4 | 68.6 → 27.2 (−60%) | 1.91 → 0.29 | 1,392 → 47 | 2.5 → 0.9 |

- icons: most of its script is logo data, which the rewrite loads as a data file.
- guardian: both versions have about 6,800 page elements and the same pictures and videos.
- adverts, trackers and Cloudflare scripts are blocked in every version, so they explain none of the gap. Live pages with them (`live.mjs`, 3 loads each, no consent given) use 1 to 10 MB more after loading.
- memory after use varies between traces (renderer, smallest to largest, empty page included): guardian 111 to 151 → 89 to 117, xe 90 to 143 → 67 to 104, hn 54 to 69 → 41 to 52, github 95 to 117 → 51 to 69.
- part of the original's code serves other pages and signed-in people; the rewrites lack that code.

hn and icons in absolute numbers, MB ("page" = renderer, "all" = all Chrome processes; empty page: 36 and 161)

| site, version | page load | page used | all used | JS heap used |
|---|---|---|---|---|
| hn, original (React) | 45 | 65 | 207 | 11.0 |
| hn-js | 36 | 49 | 187 | 1.5 |
| icons, original (React) | 103 | 115 | 266 | 13.1 |
| icons-js | 37 | 44 | 200 | 2.9 |
| icons-rust (all Rust, Dioxus) | 50 | 58 | 208 | 1.5 + 22.5 Wasm |
| icons-rust-small (see [shrink_try.md](../shrink_try.md)) | 44 | 53 | 202 | 1.5 + 7.4 Wasm |

- corrected Dec 23: earlier numbers were up to 12 MB too high, unevenly. DevTools, which the harness uses, kept a copy of downloaded files inside the page's process; `dropBodies` in `replay.mjs` now stops that.
- "all" matters: icons-js keeps 4.8 MB of icon data in a Blob, which lives outside the renderer. The saving holds there too (66 MB).
- icons-rust is written as ordinary Dioxus code, not tuned for memory; icons-js is tuned. So this does not compare the languages.

## Behavior check

`monkey.mjs` runs seeded random clicks, typing and scrolling on the original, repeats them on the rewrite, and compares after each step what is visible in the viewport: texts, clickable things, input values, address, title, copied text, opened links, downloads, localStorage. Strict mode adds text positions and scroll. Network answers are recorded; clock start and random numbers are fixed. The final check uses 20 seeds (26 states or more each) recorded after the rewrites were done, 10 of them preferring controls not clicked before. After a failed check a rewrite may be fixed, but then needs 20 new seeds; every check is listed.

| rewrite | unseen runs with no difference, of 20 (strict) | original against itself | planted bugs caught |
|---|---|---|---|
| hn-js | 20 | 20 | 7 of 10 |
| icons-js | 19 | 20 | none planted |
| icons-rust | 17 | 20 | none planted |
| guardian-js | 20 | 20 | 4 of 6 |
| xe-js | 15, then 15 | 19, 19 | 3 of 6 (round 1) |
| github-js | 10, then 10, then 19 | 20, 20, 20 | 3 of 6 (round 3) |

- icons-js: in the one other run the ad box shows a different placeholder text at that moment. icons-rust: the same ad text once, and a real bug twice: after choosing from the copy or download menu, the down arrow reopens the menu in the original but not here (not fixed).
- xe-js, round 1: one difference also appears when the original is compared with itself. The others: a highest rate of 1.0700 instead of 1.0759 in the statistics table, a date off by one day, a search result list, and positions off by 8 px. Round 2: a menu link that does not open with the keyboard, 3 times a card that slides in after 3 s and is caught at another moment, and amounts that also differ in the original against itself.
- github-js, round 1: 5 of the 10 differences came from the test, which pressed "Appearance settings" faster than a person; since then the pointer rests 0.8 s before a press (`hoverMs`). Round 3's difference: extra results in the branch search. 4 practice runs also still differ. For "Go to file" the rewrite runs the site's own search worker as is.
- `mutants.py` plants bugs one at a time. Missed in hn-js: stars not saved, unstar does nothing, theme switch inverted. In guardian-js: the sound button of videos, keyboard tabbing through small cards. In xe-js: scrolling of the currency list, a removed currency that returns after reloading, a question that stays open when the next opens. So 20 random runs miss about 2 of 5 bugs, mostly in controls they rarely or never reach.

Limits
- "same" means same under these runs, not proven. Not compared: icon shapes, colors, images, focus, contents of downloaded files, touch, resizing, errors of the server; on xe also what runs on a clock (globe, changing reviews, countdown).
- each rewrite lists what it leaves out in its `OMITTED.md`. The largest: icons-js runs the original's code on 4 subpages; icons-rust lacks them.
- 5 sites, all chosen by us as rewritable (no login). They say nothing about the average site.
- the original icon site has a race: a key typed right after clearing the search box can bring back the old query. The harness now pauses there.
- xe-js and github-js contain texts and icons of these companies, so only their `OMITTED.md` is in this repository. hn-js lacks `pages.json` for the same reason. icons-js/svg.js does hold 38 interface icons copied from the site.

## Commands

`. ./env.sh`, `npm i`; then

- `./one.sh node monkey.mjs trace SITE FROM TO`, `... check SITE VERSION FROM TO`: one or a few runs; options in the header of `monkey.mjs`
- `./heldout.sh SITE FROM VERSION...`: the final check on 20 seeds
- `./measure.sh SITE FROM N VERSION...`: memory, download, processor time
- `python3 mutants.py SITE`, then `./mutants.sh SITE FROM`: planted bugs, from `rewrites/SITE-js/bugs.json`
- `./one.sh node live.mjs SITE N`: the live page with its adverts
- `memall.sh`, `breakdown.mjs` (what Chrome's allocators hold), `unpack.mjs` (writes the served code for reading)

Recordings live in the git-ignored `data/`. The rewriters' instructions: [BRIEF.md](BRIEF.md).

## Next

The Rust app is the test app for automatic memory shrinking: [shrink_try.md](../shrink_try.md).

## Resource use

Checked Dec 24, 2026. Start every browser run through `one.sh`: one Chrome at a time, at most 3 GB and 3 cores, with a time limit; `heldout.sh`, `mutants.sh` and `measure.sh` do so themselves and put a whole batch into one queue turn. Without it `monkey.mjs` starts JOBS Chromes at once, about 0.3 GB each, and `memall.sh` 6: too much for a shared machine. Chrome profiles go to the system temp directory (cache capped at 50 MB each) and are deleted on exit. No disk scans. The first trace of a site sends real requests to it; later runs use the recording.
