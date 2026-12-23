// (authored by agents) Renderer memory of the Rerun web viewer for one recording (or none).
// Usage: node rerun_mem.mjs WEB_DIR RRD_DIR [NAME] [SHOT.png]   -> one JSON line. Needs puppeteer-core; CHROME set.
import puppeteer from "puppeteer-core";
import fs from "fs";
import http from "http";
import path from "path";
const [web, rrds, name, shot] = process.argv.slice(2), sleep = (ms) => new Promise((r) => setTimeout(r, ms));
const types = { html: "text/html", js: "text/javascript", wasm: "application/wasm", ico: "image/x-icon" };
const server = http.createServer((q, s) => {
  const p = path.basename(new URL(q.url, "http://x").pathname) || "index.html";
  const f = path.join(p.endsWith(".rrd") ? rrds : web, p);
  if (!fs.existsSync(f)) { s.writeHead(404); return s.end(); }
  s.writeHead(200, { "content-type": types[p.split(".").pop()] ?? "application/octet-stream", "content-length": fs.statSync(f).size });
  fs.createReadStream(f).pipe(s);
});
await new Promise((r) => server.listen(0, "127.0.0.1", r));
const origin = `http://127.0.0.1:${server.address().port}`;
const browser = await puppeteer.launch({
  executablePath: process.env.CHROME ?? "google-chrome", headless: true, protocolTimeout: 600000,
  defaultViewport: { width: 1600, height: 1000 },
  args: ["--renderer-process-limit=1", "--disable-site-isolation-trials", "--disable-features=SpareRendererForSitePerProcess,IsolateOrigins,site-per-process", "--disable-extensions", "--enable-unsafe-swiftshader", "--disk-cache-size=50000000",
    "--host-resolver-rules=MAP * ~NOTFOUND , EXCLUDE 127.0.0.1"],
});
const page = await browser.newPage();
// DevTools otherwise keeps a copy of every download inside the page's process (as in replay.mjs).
const limits = { maxTotalBufferSize: 1, maxResourceBufferSize: 1 }, proto = Object.getPrototypeOf(page._client()), send = proto.send;
proto.send = function (m, p, o) { return send.call(this, m, m === "Network.enable" ? { ...p, ...limits } : p, o); };
await page._client().send("Network.enable");
await page.evaluateOnNewDocument(() => {
  const mems = (window.__mems = new Set());
  const grab = (i) => { for (const v of Object.values(i?.exports ?? {})) if (v instanceof WebAssembly.Memory) mems.add(v); };
  for (const k of ["instantiate", "instantiateStreaming"]) { const f = WebAssembly[k]; WebAssembly[k] = async (...a) => { const r = await f(...a); grab(r.instance ?? r); return r; }; }
});
const bs = await browser.target().createCDPSession();
const procs = async () => (await bs.send("SystemInfo.getProcessInfo")).processInfo;
const status = (pid, k) => { try { return +new RegExp(`^${k}:\\s+(\\d+)`, "m").exec(fs.readFileSync(`/proc/${pid}/status`, "utf8"))[1] * 1024; } catch { return 0; } };
let peak_anon = 0, pids = [];
const poll = setInterval(() => { for (const p of pids) peak_anon = Math.max(peak_anon, status(p, "RssAnon")); }, 20);
const t = setInterval(async () => { try { pids = (await procs()).filter((p) => p.type === "renderer").map((p) => p.id); } catch {} }, 100);
await page.goto(`${origin}/index.html?persist=false${name ? `&url=${origin}/${name}.rrd` : ""}`, { waitUntil: "load", timeout: 300000 });
await sleep(45000);
const sample = async () => {
  const cdp = await page.createCDPSession();
  for (let i = 0; i < 3; i++) await cdp.send("HeapProfiler.collectGarbage");
  await sleep(1500);
  const list = await procs(), r = list.filter((p) => p.type === "renderer").map((p) => p.id), gpu = list.filter((p) => p.type === "GPU").map((p) => p.id);
  const main = r.sort((a, b) => status(b, "RssAnon") - status(a, "RssAnon"))[0];
  const wasm = await page.evaluate(() => [...window.__mems].reduce((s, m) => s + m.buffer.byteLength, 0));
  const js = (await cdp.send("Runtime.getHeapUsage")).usedSize;
  await cdp.detach();
  return { anon: status(main, "RssAnon"), gpu_anon: gpu.reduce((s, p) => s + status(p, "RssAnon"), 0), gpu_shmem: gpu.reduce((s, p) => s + status(p, "RssShmem"), 0), renderer_shmem: status(main, "RssShmem"), wasm, js };
};
const loaded = await sample();
clearInterval(poll); clearInterval(t);
if (shot) await page.screenshot({ path: shot });
console.log(JSON.stringify({ name: name ?? "(none)", peak_anon, ...loaded }));
if (process.env.HOLD) { // interactive: run the snippet file's default export for UI exploration
  await (await import(process.env.HOLD)).default(page, sample);
}
await browser.close(); server.close();
