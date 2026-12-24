// Load peak of Surfer under variations of the measuring setup, with a timeline.   (authored by agents)
// node peak.mjs WEB_DIR FILE.ftr repeats MODE [timeline.json]
// QUERY=&pregrow=150|&exact|&nocopy reaches the probe build (patches/probe.patch).
// MODE: orig (browser.mjs's setup) | drop (+ replay.mjs's dropBodies) | nointercept | drop-nointercept |
//       bare (no DevTools at all: Chrome opens the address, only /proc is read)
import fs from "fs";
import http from "http";
import os from "os";
import path from "path";
import { spawn } from "child_process";
import puppeteer from "../rewrite_try/node_modules/puppeteer-core/lib/esm/puppeteer/puppeteer-core.js";
import { measure, sleep } from "../rewrite_try/mem.mjs";
import { dropBodies } from "../rewrite_try/replay.mjs";
const [web, file, repeats, mode, timeline] = process.argv.slice(2);
/** Swapped-out pages leave RssAnon, so a run that swaps reads too low. Both must stay near 0 for a run to count. */
const swap = (pid) => { try { return +(/^VmSwap:\s+(\d+)/m.exec(fs.readFileSync(`/proc/${pid}/status`, "utf8"))?.[1] ?? 0) * 1024; } catch { return 0; } };
const cgroup = "/sys/fs/cgroup" + fs.readFileSync("/proc/self/cgroup", "utf8").trim().split("::")[1];
const jobSwap = () => +fs.readFileSync(`${cgroup}/memory.swap.current`, "utf8");
const flags = ["--renderer-process-limit=1", "--disable-site-isolation-trials", "--disable-features=SpareRendererForSitePerProcess,IsolateOrigins,site-per-process",
  "--disable-extensions", "--disable-smooth-scrolling", "--disk-cache-size=50000000", "--enable-unsafe-swiftshader", "--use-angle=swiftshader", "--ignore-gpu-blocklist",
  ...(process.env.JS_FLAGS ? [`--js-flags=${process.env.JS_FLAGS}`] : [])];
const TYPES = { ".html": "text/html", ".js": "text/javascript", ".wasm": "application/wasm", ".json": "application/json" };
let served = 0;
const server = http.createServer((q, r) => {
  const name = new URL(q.url, "http://x").pathname.slice(1) || "index.html";
  const p = name === "data.ftr" ? file : path.join(web, path.basename(name));
  if (!fs.existsSync(p)) return r.writeHead(404).end();
  if (name === "data.ftr") served = Date.now();
  r.writeHead(200, { "content-type": TYPES[path.extname(p)] ?? "application/octet-stream", "content-length": fs.statSync(p).size });
  fs.createReadStream(p).pipe(r);
});
await new Promise((r) => server.listen(0, "127.0.0.1", r));
const origin = `http://127.0.0.1:${server.address().port}`;
const url = `${origin}/index.html?load_url=${encodeURIComponent(origin + "/data.ftr")}${process.env.QUERY ?? ""}#dev`;
const rss = (pid) => { try { return +(/^RssAnon:\s+(\d+)/m.exec(fs.readFileSync(`/proc/${pid}/status`, "utf8"))?.[1] ?? 0) * 1024; } catch { return 0; } };
/** All processes below `root`, with Chrome's process type. */
const tree = (root) => {
  const kids = new Map();
  for (const d of fs.readdirSync("/proc")) if (/^\d+$/.test(d)) {
    try { const pp = +fs.readFileSync(`/proc/${d}/stat`, "utf8").split(") ").pop().split(" ")[1]; kids.set(pp, [...(kids.get(pp) ?? []), +d]); } catch {}
  }
  const all = [], walk = (p) => { for (const c of kids.get(p) ?? []) { all.push(c); walk(c); } };
  walk(root);
  return all.map((pid) => { try { return { pid, type: /--type=([a-z-]+)/.exec(fs.readFileSync(`/proc/${pid}/cmdline`, "utf8"))?.[1] }; } catch { return { pid }; } });
};
const bare = async () => {
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), "bare-"));
  const chrome = spawn(process.env.CHROME ?? "google-chrome", ["--headless=new", `--user-data-dir=${dir}`, "--window-size=1280,900", "--no-first-run",
    "--host-resolver-rules=MAP * ~NOTFOUND, EXCLUDE 127.0.0.1", ...flags, url], { stdio: "ignore", detached: true });
  let peak = 0, last = 0, procs = [], renderer_swap = 0, job_swap = 0;
  const points = [], t0 = Date.now();
  try {
    for (let i = 0; Date.now() - t0 < +(process.env.BARE_MS ?? 30000); i++) {
      if (i % 20 === 0) procs = tree(chrome.pid);
      last = Math.max(0, ...procs.filter((p) => p.type === "renderer").map((p) => rss(p.pid)));
      peak = Math.max(peak, last);
      renderer_swap = Math.max(renderer_swap, ...procs.filter((p) => p.type === "renderer").map((p) => swap(p.pid)));
      job_swap = Math.max(job_swap, jobSwap());
      points.push([Date.now() - t0, last]);
      await sleep(20);
    }
  } finally {
    try { process.kill(-chrome.pid, "SIGKILL"); } catch {}
    await sleep(1000);
    fs.rmSync(dir, { recursive: true, force: true });
  }
  return { peak, renderer_swap, job_swap, unforced_end: last, served_ms: served - t0, points };
};
const devtools = async () => {
  const browser = await puppeteer.launch({ executablePath: process.env.CHROME ?? "google-chrome", headless: true, protocolTimeout: 600000, defaultViewport: { width: 1280, height: 900 },
    args: [...flags, "--host-resolver-rules=MAP * ~NOTFOUND, EXCLUDE 127.0.0.1"] });
  try {
    const page = await browser.newPage();
    await page.evaluateOnNewDocument(() => {
      for (const k of ["instantiate", "instantiateStreaming"]) {
        const real = WebAssembly[k].bind(WebAssembly);
        WebAssembly[k] = async (...a) => { const r = await real(...a); window.__mem = (r.instance ?? r).exports.memory; return r; };
      }
    });
    if (mode.startsWith("drop")) await dropBodies(page);
    if (!mode.endsWith("nointercept")) {
      await page.setRequestInterception(true);
      page.on("request", (q) => (q.url().startsWith(origin) || q.url().startsWith("data:") ? q.continue() : q.abort()));
    }
    const logs = [], points = [], errors = [];
    let done, peak = 0, gpu_peak = 0, pids = [], n = 0, renderer_swap = 0, job_swap = 0;
    const loaded = new Promise((r) => (done = r));
    const t0 = Date.now();
    page.on("console", (m) => { const s = m.text(); if (/PROBE|Done with|Loading wave/.test(s)) logs.push([Date.now() - t0, s.slice(0, 300)]); if (s.includes("Done with loading ftr")) done(); if (m.type() === "error") errors.push(s.slice(0, 300)); });
    page.on("pageerror", (e) => errors.push(String(e).slice(0, 300)));
    const b = await browser.target().createCDPSession();
    const timer = setInterval(async () => {
      try {
        if (n++ % 20 === 0) pids = (await b.send("SystemInfo.getProcessInfo")).processInfo;
        const r = Math.max(0, ...pids.filter((p) => p.type === "renderer").map((p) => rss(p.id)));
        peak = Math.max(peak, r);
        gpu_peak = Math.max(gpu_peak, ...pids.filter((p) => p.type === "GPU").map((p) => rss(p.id)));
        points.push([Date.now() - t0, r]);
        renderer_swap = Math.max(renderer_swap, ...pids.filter((p) => p.type === "renderer").map((p) => swap(p.id)));
        job_swap = Math.max(job_swap, jobSwap());
      } catch {}
    }, 20);
    await page.goto(url, { timeout: 60000 });
    await Promise.race([loaded, sleep(300000).then(() => { throw new Error("load timeout " + errors); })]);
    await sleep(5000);
    const m = await measure(browser, page);
    clearInterval(timer);
    const wasm = await page.evaluate(() => window.__mem?.buffer.byteLength ?? 0);
    return { peak, renderer_swap, job_swap, settled: m.anon, wasm, js_heap: m.js_heap, gpu_peak, logs, errors, points };
  } finally {
    await browser.close();
  }
};
for (let i = 0; i < +repeats; i++) {
  const { points, ...out } = await (mode === "bare" ? bare() : devtools());
  if (timeline) fs.writeFileSync(`${timeline}.${i}`, JSON.stringify({ points, logs: out.logs }));
  console.log(JSON.stringify({ mode, ...out }));
}
server.close();
process.exit(0);
