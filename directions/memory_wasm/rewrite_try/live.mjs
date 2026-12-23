/** node live.mjs SITE N_REPEATS -> the live page as a first-time visitor gets it, adverts, trackers and consent window included:
 * memory, processor time and bytes really sent, 15 s after loading. Nothing is recorded, blocked or clicked. */
import { cpuMs, launch, measure, sleep } from "./mem.mjs";
import { dropBodies } from "./replay.mjs";
import { sites } from "./sites.mjs";
const [site, n] = process.argv.slice(2);
for (let i = 0; i < +n; i++) {
  const browser = await launch();
  try {
    const [page] = await browser.pages(); await dropBodies(page);
    let sent = 0, sent_blocked = 0, n_files = 0; const urls = new Map();
    page._client().on("Network.requestWillBeSent", (e) => urls.set(e.requestId, e.request.url));
    page._client().on("Network.loadingFinished", (e) => { sent += e.encodedDataLength; n_files++; if (sites[site].blocked.test(urls.get(e.requestId))) sent_blocked += e.encodedDataLength; });
    await page.goto(sites[site].url, { waitUntil: "load", timeout: 60000 }); await sleep(15000);
    const cpu_ms = await cpuMs(browser);
    console.log(JSON.stringify({ site, version: "live", i, title: await page.title(), n_files, sent, sent_blocked, cpu_ms, ...(await measure(browser, page)) }));
  } finally { await browser.close(); }
}
