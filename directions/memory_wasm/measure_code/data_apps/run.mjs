// Usage: PORT=... node run.mjs APP N -> one JSON line: renderer memory breakdown + app-data estimate after loading N data units.
import puppeteer from "puppeteer-core";
import fs from "fs";
const [app, nStr] = process.argv.slice(2), n = +nStr;
const local = `http://127.0.0.1:${process.env.PORT}`;
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
const browser = await puppeteer.launch({
  executablePath: "/usr/bin/google-chrome", headless: true, protocolTimeout: 2700000,
  args: ["--no-sandbox", "--renderer-process-limit=1", "--js-flags=--expose-gc", "--window-size=1600,1000", "--enable-unsafe-swiftshader"],
  defaultViewport: { width: 1600, height: 1000 },
});
const page = await browser.newPage();
const cdp = await page.createCDPSession();
await cdp.send("Performance.enable");
/** Collects every Wasm linear memory the page creates or instantiates, so we can size them later. */
await page.evaluateOnNewDocument(() => {
  const mems = (window.__mems = new Set());
  const grab = (inst) => { for (const v of Object.values(inst?.exports ?? {})) if (v instanceof WebAssembly.Memory) mems.add(v); };
  const M = WebAssembly.Memory;
  WebAssembly.Memory = function (d) { const m = new M(d); mems.add(m); return m; };
  WebAssembly.Memory.prototype = M.prototype;
  for (const k of ["instantiate", "instantiateStreaming"]) {
    const f = WebAssembly[k];
    WebAssembly[k] = async (...a) => { const r = await f(...a); grab(r.instance ?? r); return r; };
  }
  const I = WebAssembly.Instance;
  WebAssembly.Instance = function (m, i) { const r = new I(m, i); grab(r); return r; };
});
const gc = async () => { for (let i = 0; i < 3; i++) await cdp.send("HeapProfiler.collectGarbage"); await sleep(1000); };
const jsHeap = async () => (await cdp.send("Runtime.getHeapUsage")).usedSize;
/** Size of a JS value in V8's representation: heap growth when a deep copy of it is kept alive. */
const cloneBytes = async (expr) => {
  await gc(); const before = await jsHeap();
  await page.evaluate(`window.__copy = structuredClone(${expr}); 0`);
  await gc(); const after = await jsHeap();
  await page.evaluate("window.__copy = null; 0");
  return after - before;
};
const csv = (rows, cols) => Array.from({ length: rows }, (_, r) => Array.from({ length: cols }, (_, c) => (c % 2 ? `${(r * 7919 + c) % 100000}` : `item ${r}-${c} text`)).join("\t")).join("\n");
const drivers = {
  /** Excalidraw whiteboard: N rectangles + N bound text labels seeded into its localStorage scene. */
  excalidraw: async () => {
    const els = [];
    for (let i = 0; i < n; i++) {
      const base = { angle: 0, strokeColor: "#1e1e1e", backgroundColor: "transparent", fillStyle: "solid", strokeWidth: 2, strokeStyle: "solid", roughness: 1, opacity: 100, groupIds: [], frameId: null, roundness: null, seed: i + 1, version: 1, versionNonce: i + 7, isDeleted: false, updated: 1, link: null, locked: false };
      const x = (i % 100) * 220, y = Math.floor(i / 100) * 140;
      els.push({ ...base, id: `r${i}`, type: "rectangle", x, y, width: 200, height: 120, boundElements: [{ type: "text", id: `t${i}` }] });
      els.push({ ...base, id: `t${i}`, type: "text", x: x + 10, y: y + 45, width: 180, height: 25, boundElements: null, text: `node ${i} label`, originalText: `node ${i} label`, fontSize: 20, fontFamily: 5, textAlign: "center", verticalAlign: "middle", containerId: `r${i}`, autoResize: true, lineHeight: 1.25 });
    }
    const json = JSON.stringify(els);
    await page.goto("https://excalidraw.com", { waitUntil: "networkidle2" });
    await page.evaluate((j) => localStorage.setItem("excalidraw", j), json);
    await page.reload({ waitUntil: "networkidle2" });
    await sleep(5000);
    return { serialized_bytes: json.length, app_data_js_bytes: await cloneBytes("JSON.parse(localStorage.excalidraw)") };
  },
  /** IronCalc spreadsheet (Rust/Wasm engine, React UI): paste an N-row x 10-column table. */
  ironcalc: async () => {
    await page.goto("https://app.ironcalc.com", { waitUntil: "networkidle2" });
    await sleep(3000);
    const canvas = await page.$("canvas"); const box = await canvas.boundingBox();
    await page.mouse.click(box.x + 60, box.y + 40);
    const text = csv(n, 10);
    const ok = await page.evaluate((t) => { const dt = new DataTransfer(); dt.setData("text/plain", t); return document.querySelector(".ic-workbook-container").dispatchEvent(new ClipboardEvent("paste", { clipboardData: dt, bubbles: true, cancelable: true })); }, text);
    await sleep(5000);
    return { paste_target_ok: ok, serialized_bytes: text.length };
  },
  /** Rerun viewer (Rust/Wasm, egui on canvas): open the example recording named by env RRD. */
  rerun: async () => {
    const url = `https://app.rerun.io/version/0.44.0/examples/${process.env.RRD}.rrd`;
    await page.goto(process.env.RRD ? `https://app.rerun.io/version/0.44.0/?url=${encodeURIComponent(url)}` : "https://app.rerun.io/version/0.44.0/", { waitUntil: "networkidle2", timeout: 300000 });
    await sleep(20000);
    const rrd = await page.evaluate((u) => performance.getEntriesByType("resource").filter((e) => e.name === u).map((e) => e.decodedBodySize)[0] ?? null, url);
    return { rrd: process.env.RRD, serialized_bytes: rrd };
  },
  /** x-spreadsheet (canvas spreadsheet in JS): load N rows x 10 columns via its API. */
  xspreadsheet: async () => {
    await page.goto(`${local}/xspreadsheet.html`, { waitUntil: "networkidle2" });
    await page.evaluate((n) => {
      const rows = { len: n + 10 };
      for (let r = 0; r < n; r++) { const cells = {}; for (let c = 0; c < 10; c++) cells[c] = { text: c % 2 ? `${(r * 7919 + c) % 100000}` : `item ${r}-${c} text` }; rows[r] = { cells }; }
      window.__xs = x_spreadsheet("#x").loadData([{ rows }]);
      window.__rows = rows;
    }, n);
    await sleep(3000);
    const r = { serialized_bytes: await page.evaluate("JSON.stringify(window.__rows).length"), app_data_js_bytes: await cloneBytes("window.__rows") };
    await page.evaluate("window.__rows = null; 0");
    return r;
  },
  /** MapLibre GL map (OSM-based demo tiles) with an N-feature GeoJSON polygon layer. */
  maplibre: async () => {
    await page.goto(`${local}/maplibre.html?n=${n}`, { waitUntil: "networkidle2" });
    await page.waitForFunction("window.__ready === true", { timeout: 300000 });
    await sleep(5000);
    const r = { serialized_bytes: await page.evaluate("JSON.stringify(window.__geo).length"), app_data_js_bytes: await cloneBytes("window.__geo") };
    await page.evaluate("window.__geo = null; 0");
    return r;
  },
};
const t0 = Date.now();
const extra = await drivers[app]();
const loadMs = Date.now() - t0;
await gc();
if (process.env.SHOT) await page.screenshot({ path: process.env.SHOT });
const pageInfo = await page.evaluate(() => ({
  wasm_mem: [...window.__mems].reduce((s, m) => s + m.buffer.byteLength, 0), n_wasm_mems: window.__mems.size,
  dom_nodes: document.getElementsByTagName("*").length,
}));
const perf = Object.fromEntries((await cdp.send("Performance.getMetrics")).metrics.map((m) => [m.name, m.value]));
// Chrome memory-infra dump: per-process allocator totals (V8, Blink GC, PartitionAlloc, malloc, ...).
const bcdp = await browser.target().createCDPSession();
const chunks = [];
bcdp.on("Tracing.dataCollected", (e) => chunks.push(...e.value));
const done = new Promise((r) => bcdp.once("Tracing.tracingComplete", r));
await bcdp.send("Tracing.start", { traceConfig: { includedCategories: ["disabled-by-default-memory-infra"], memoryDumpConfig: { triggers: [] } } });
await bcdp.send("Tracing.requestMemoryDump", { levelOfDetail: "detailed" });
await bcdp.send("Tracing.end");
await done;
const procInfo = (await bcdp.send("SystemInfo.getProcessInfo")).processInfo;
const pidType = Object.fromEntries(procInfo.map((p) => [p.id, p.type]));
const pss = (pid) => { try { return +/Pss:\s+(\d+)/.exec(fs.readFileSync(`/proc/${pid}/smaps_rollup`, "utf8"))[1] * 1024; } catch { return null; } };
const procs = {};
for (const ev of chunks.filter((e) => e.ph === "v" && e.args?.dumps)) {
  const alloc = ev.args.dumps.allocators || {};
  const size = (k) => (alloc[k]?.attrs?.size ? parseInt(alloc[k].attrs.size.value, 16) : undefined);
  const top = Object.fromEntries(Object.keys(alloc).filter((k) => !k.includes("/") && size(k)).map((k) => [k, size(k)]));
  const v8 = Object.fromEntries(Object.keys(alloc).filter((k) => /^v8\/[^/]+$/.test(k) && size(k)).map((k) => [k, size(k)]));
  procs[`${pidType[ev.pid] ?? "browser"}:${ev.pid}`] = { pss: pss(ev.pid), top, v8 };
}
console.log(JSON.stringify({ app, n, loadMs, ...extra, ...pageInfo, JSHeapUsedSize: perf.JSHeapUsedSize, Nodes: perf.Nodes, procs }));
await browser.close();
