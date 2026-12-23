/** node memory.mjs SITE VERSION N_REPEATS -> median memory of VERSION right after loading and after use (repeat i replays trace FROM + i; env FROM is 0 if unset).
 * VERSION "blank" loads an empty page: the browser's own cost, which no rewrite can remove. */
import { launch, measure } from "./mem.mjs";
import { openSite, settle } from "./replay.mjs";
import { replayActions } from "./monkey.mjs";
const [site, version, n] = process.argv.slice(2), runs = [];
const median = (a) => a.sort((x, y) => x - y)[Math.floor(a.length / 2)];
for (let i = 0; i < +n; i++) {
  const browser = await launch();
  try {
    const [page] = await browser.pages();
    const r = {};
    if (version === "blank") r.load = await measure(browser, page);
    else {
      const st = await openSite(page, site, version); await settle(page, st); r.load = await measure(browser, page);
      await replayActions(page, st, site, +(process.env.FROM ?? 0) + i); r.used = await measure(browser, page);
    }
    runs.push(r);
  } finally { await browser.close(); }
}
for (const phase of Object.keys(runs[0])) console.log(JSON.stringify({ site, version, phase, n: runs.length, ...Object.fromEntries(Object.keys(runs[0][phase]).map((k) => [k, median(runs.map((r) => r[phase][k]))])), anon_min: Math.min(...runs.map((r) => r[phase].anon)), anon_max: Math.max(...runs.map((r) => r[phase].anon)) }));
