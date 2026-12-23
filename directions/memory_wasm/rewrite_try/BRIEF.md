# Brief for an agent that rewrites a site
(authored by agents unless marked 🧑)

🧑 "Maybe we can let agents rewrite websites. Based on the JavaScript we fetch, and we can stress. Test the behavior and see if they are the same by. Doing monkey testing or something. And comparing the original and new behaviors." "that rewrite idea would show how wasteful the web currently is. Basically, um, how much memory websites could otherwise be using."

Goal: a rewrite of the site that a user cannot tell from the original and that uses as little renderer memory, download and processor time as possible.

- input: the code the site serves, in `data/SITE/served/`. Do not look up the site's source repository; the experiment is about rewriting from what is served.
- output: `rewrites/NAME/` with `index.html` and the files it needs. The harness serves these at the site's own address and serves everything else (images, API answers, the original's assets) from the recording.
- sites with `onePage` in `sites.mjs`: only that page is rewritten. The harness logs where a click on a link to another page leads and stops it, in both versions. So links need the right address, but the pages behind them are out of scope.
- requests that only prepare for another page (prefetch) may be dropped; list them in `OMITTED.md`.
- same behavior: every feature, text, address-bar change, title, copy, download, link, keyboard shortcut, language and saved setting, including odd behavior. Same look: reuse the original's CSS where that helps.
- features no test covers count too. List anything you knowingly left out in `rewrites/NAME/OMITTED.md`; an honest list matters more than a short one.
- ads, trackers and Cloudflare scripts are blocked in both versions; leave them out.
- large libraries that the original loads only on demand (e.g. PDF export) may stay as they are, still loaded on demand.
- no special-casing for the tests. The final check uses random seeds you have not seen.

Commands (run from `rewrite_try/`). Start every browser run through `./one.sh`, never otherwise: the machine is shared, and it lets one browser run at a time. It may wait for its turn, so run it in the background and read code meanwhile. Check few seeds at a time.
- `./one.sh node monkey.mjs check SITE NAME 0 3` replays saved random actions on your rewrite and prints the first visible difference of each run. `SHOTS=1` also saves a screenshot in `data/SITE/`.
- `./one.sh node memory.mjs SITE NAME 2` prints memory after load and after use. `anon` is the renderer's own memory in bytes; compare with VERSION `original` and `blank` (an empty page).
- `./one.sh node cost.mjs SITE 2 original NAME` prints download size and processor time.
- you may record more seeds from 10 to 39 with `node monkey.mjs trace SITE FROM TO`; do not use seeds from 100 up.
- do not change the shared harness files; report harness bugs instead.
