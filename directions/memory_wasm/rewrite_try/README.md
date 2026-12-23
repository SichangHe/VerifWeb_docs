# Rewriting 2 real sites from their served code: memory and behavior
(authored by agents unless marked 🧑)

🧑 Dec 23: "I think we can give a try to the Java. Right idea with the spare quota. Although I would not put everything into it." (dictated; the JavaScript rewrite idea, see [rewrite_web.md](../rewrite_web.md))

Agents rewrote each site from the code it serves, without looking up its source repository.

## Memory (measured Dec 23, Chrome 159 headless, medians of 5 fresh profiles, MB)

"used" = after replaying random trace i in repeat i. "page" = private memory of the page's renderer process; "all" = of all Chrome processes. An empty page: page 36, all 161.

| site, version | page load | page used | all used | JS heap used |
|---|---|---|---|---|
| hn.algolia.com, original (React) | 46 | 69 | 211 | 11.0 |
| hn-js (plain JavaScript) | 36 | 55 | 193 | 1.5 |
| simpleicons.org, original (React) | 110 | 122 | 272 | 13.1 |
| icons-js (plain JavaScript) | 37 | 45 | 198 | 2.9 |
| icons-rust (all Rust, Dioxus) | 63 | 72 | 222 | 1.5 + 22.5 Wasm |

- "all" matters: icons-js keeps 4.8 MB of icon data in a Blob, which lives outside the renderer. The saving holds there too (74 MB).
- ads, trackers and Cloudflare scripts are blocked in every version, so they explain none of the gap.
- icons-rust is written as ordinary Dioxus code, not tuned for memory; icons-js is tuned. So this does not compare the languages.

## Behavior check

`monkey.mjs` runs seeded random clicks, typing and scrolling on the original, repeats them on the rewrite, and compares after each step what is visible in the viewport: texts, clickable things, input values, address, title, copied text, opened links, downloads, localStorage. Strict mode adds text positions and scroll. Network answers are recorded; clock start and random numbers are fixed. The final check uses 20 seeds (26 states each) recorded after the rewrites were done, 10 of them preferring controls not clicked before.

Unseen runs with no difference, out of 20 (same in normal and strict mode):
- originals against themselves: 20 and 20, so the comparison itself adds no noise
- hn-js: 20
- icons-js: 19. In the other run the ad box shows a different placeholder text at that moment.
- icons-rust: 17. The same ad text once, and a real bug twice: after choosing from the copy or download menu, the down arrow reopens the menu in the original but not here (not fixed). The runs its author used had not found it.

Can it catch bugs? `mutants.py` plants 10 bugs in hn-js, one at a time. The 20 final seeds caught 7. Missed: stars not saved, unstar does nothing, theme switch inverted; all are controls the runs rarely or never reach.

Limits
- "same" means same under these runs, not proven. Not compared: icon shapes, colors, images, focus, contents of downloaded files, touch, resizing, errors of the server.
- each rewrite lists what it leaves out in its `OMITTED.md`. The largest: icons-js runs the original's code on 4 subpages; icons-rust lacks them.
- 2 sites, both chosen by us as rewritable (no login, open source). They say nothing about the average site.
- the original icon site has a race: a key typed right after clearing the search box can bring back the old query. The harness now pauses there.

## Commands

`. ./env.sh`, `npm i`; then see the header of `monkey.mjs`, `memory.mjs`, `heldout.sh`, `memall.sh`, `mutants.py`. `unpack.mjs` writes the served code for reading. Recordings live in the git-ignored `data/`. The rewriters' instructions: [BRIEF.md](BRIEF.md).

## Next: the Rust app as the memory-shrinking test app

Where the 22.5 MB of Wasm memory goes (rewriter's allocator count plus code reading): about 8.4 MB is live data: icon records 5.5 (SVG paths 4.6 of it), search trie 2.6, translations 0.3. The rest is mostly the peak while parsing the 5.1 MB JSON text (inference): Wasm memory cannot shrink.

- the catalog and trie never change after loading, so replacing them with packed read-only arrays keeps behavior the same
- equivalence reduces to: every read of the packed form returns what the original form returned

## Resource use

`monkey.mjs` starts JOBS headless Chromes at once, about 0.3 GB each; `heldout.sh` 10, `memall.sh` 6. Run them, and cargo builds, under a memory cap. Chrome profiles go to the system temp directory (cache capped at 50 MB each) and are deleted on exit. The first trace of a site sends real requests to it; later runs use the recording.
