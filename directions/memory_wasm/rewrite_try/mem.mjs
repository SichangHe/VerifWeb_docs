import puppeteer from "puppeteer-core";
import fs from "fs";
export const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
/** Fresh-profile Chrome; one renderer for the page and its iframes, so that renderer's memory is the page's. */
export const launch = () => puppeteer.launch({
  executablePath: process.env.CHROME ?? "google-chrome", headless: true, protocolTimeout: 120000,
  defaultViewport: { width: 1280, height: 900 },
  args: ["--renderer-process-limit=1", "--disable-site-isolation-trials", "--disable-features=SpareRendererForSitePerProcess,IsolateOrigins,site-per-process", "--disable-extensions", "--disable-smooth-scrolling", "--disk-cache-size=50000000"],
});
/** Resident memory of one kind. RssAnon: the process's own data, without Chrome's shared code pages; RssShmem: memory shared between
 * processes. Readable for sandboxed renderers, unlike smaps. */
const rssBytes = (pid, kind) => +new RegExp(`^${kind}:\\s+(\\d+)`, "m").exec(fs.readFileSync(`/proc/${pid}/status`, "utf8"))[1] * 1024;
/** Memory of the page's renderer after forced GC (the largest: Chrome also keeps a spare blank one), of all Chrome processes
 * (`_all`: also counts data a page keeps outside its renderer, e.g. Blobs), plus JS heap and DOM size of the main frame. */
export const measure = async (browser, page) => {
  const cdp = await page.createCDPSession();
  for (let i = 0; i < 3; i++) await cdp.send("HeapProfiler.collectGarbage");
  await sleep(1500);
  const heap = await cdp.send("Runtime.getHeapUsage");
  const { nodes } = await cdp.send("Memory.getDOMCounters");
  const b = await browser.target().createCDPSession();
  const procs = (await b.send("SystemInfo.getProcessInfo")).processInfo, pids = procs.filter((p) => p.type === "renderer").map((p) => p.id);
  const anon = Math.max(...pids.map((p) => rssBytes(p, "RssAnon"))), all = (kind) => procs.reduce((s, p) => s + rssBytes(p.id, kind), 0);
  const anon_all = all("RssAnon"), shmem_all = all("RssShmem");
  await cdp.detach(); await b.detach();
  return { n_renderers: pids.length, anon, anon_all, shmem_all, js_heap: heap.usedSize, dom_nodes: nodes };
};
/** Processor time used so far by the busiest renderer (Chrome also keeps a spare blank one). */
export const cpuMs = async (browser) => {
  const b = await browser.target().createCDPSession(), { processInfo } = await b.send("SystemInfo.getProcessInfo"); await b.detach();
  return Math.max(...processInfo.filter((p) => p.type === "renderer").map((p) => { const f = fs.readFileSync(`/proc/${p.id}/stat`, "utf8").split(") ").pop().split(" "); return (+f[11] + +f[12]) * 10; }));
};
