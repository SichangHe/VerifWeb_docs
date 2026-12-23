/** Usage: node survey.mjs URL... -> one JSON line per site, 5 sites at a time: renderer memory after load, and bytes of JavaScript fetched. */
import { launch, measure, sleep } from "./mem.mjs";
const urls = process.argv.slice(2);
const worker = async () => { for (let url; (url = urls.shift()); ) {
  const browser = await launch();
  try {
    const [page] = await browser.pages();
    let js_bytes = 0, n_req = 0;
    page.on("response", async (r) => { n_req++; if (r.request().resourceType() === "script") js_bytes += (await r.buffer().catch(() => "")).length; });
    await page.goto(url, { waitUntil: "load", timeout: 45000 });
    await sleep(8000);
    const title = await page.title();
    console.log(JSON.stringify({ url, title: title.slice(0, 50), n_req, js_bytes, ...(await measure(browser, page)) }));
  } catch (e) { console.log(JSON.stringify({ url, error: String(e).slice(0, 150) })); }
  await browser.close();
} };
await Promise.all(Array.from({ length: 5 }, worker));
