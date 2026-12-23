/** node breakdown.mjs SITE VERSION -> after load and GC, what Chrome's allocators hold in the page's renderer (MB), from a memory-infra dump. */
import { launch, measure, sleep } from "./mem.mjs";
import { openSite, settle } from "./replay.mjs";
const [site, version] = process.argv.slice(2), browser = await launch();
try {
  const [page] = await browser.pages(), st = await openSite(page, site, version);
  await sleep(2500); await settle(page, st);
  const m = await measure(browser, page), b = await browser.target().createCDPSession(), chunks = [];
  b.on("Tracing.dataCollected", (e) => chunks.push(...e.value));
  const done = new Promise((r) => b.once("Tracing.tracingComplete", r));
  await b.send("Tracing.start", { traceConfig: { includedCategories: ["disabled-by-default-memory-infra"], memoryDumpConfig: { triggers: [] } } });
  await b.send("Tracing.requestMemoryDump", { levelOfDetail: "detailed" });
  await b.send("Tracing.end"); await done;
  const wasm = await page.evaluate(() => window.__wasm?.memory?.buffer.byteLength ?? 0);
  const sizes = {};
  for (const e of chunks.filter((e) => e.ph === "v" && e.args?.dumps?.allocators)) {
    const a = e.args.dumps.allocators, of = (k, f = "size") => (a[k]?.attrs?.[f] ? parseInt(a[k].attrs[f].value, 16) / 1e6 : 0);
    if (!Object.keys(a).some((k) => k.startsWith("blink_gc"))) continue;
    const s = Object.fromEntries(Object.keys(a).filter((k) => /^[^/]+$|^v8\/main\/[^/]+$|^v8\/main\/heap\/[^/]+$|^partition_alloc\/partitions\/[^/]+$/.test(k) && of(k) > 0.3).map((k) => [k, +of(k).toFixed(1)]));
    if (Object.values(s).reduce((x, y) => x + y, 0) > Object.values(sizes).reduce((x, y) => x + y, 0)) { for (const k in sizes) delete sizes[k]; Object.assign(sizes, s); }
  }
  console.log(JSON.stringify({ version, anon: m.anon / 1e6, wasm: wasm / 1e6, js_heap: m.js_heap / 1e6, sizes }));
} finally { await browser.close(); }
