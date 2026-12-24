// Resident memory of the prebuilt Surfer web app: blank page, empty app, app after loading FILE.ftr through ?load_url=.
// "used" also adds streams to the view by typing COMMANDS into Surfer's command prompt, then zooms and pans.
// COMMANDS e.g. "scope_add tr.addr_stream;scope_add tr.data_stream". (?startup_commands= never runs after ?load_url= of an FTR file.)
// node browser.mjs WEB_DIR FILE.ftr repeats COMMANDS [screenshot.png]
// WEB_DIR: index.html, surfer.js, surfer_bg.wasm, integration.js, manifest.json from https://app.surfer-project.org/
import fs from "fs";
import http from "http";
import path from "path";
// mem.mjs's own puppeteer-core
import puppeteer from "../rewrite_try/node_modules/puppeteer-core/lib/esm/puppeteer/puppeteer-core.js";
import { measure, sleep } from "../rewrite_try/mem.mjs";
const [web, file, repeats = "3", commands = "", shot] = process.argv.slice(2);
/** mem.mjs's `launch` flags plus software WebGL: Surfer will not start without it. Its buffers live in the GPU process, not the renderer. */
const launch = () => puppeteer.launch({
  executablePath: process.env.CHROME ?? "google-chrome", headless: true, protocolTimeout: 600000, defaultViewport: { width: 1280, height: 900 },
  args: ["--renderer-process-limit=1", "--disable-site-isolation-trials", "--disable-features=SpareRendererForSitePerProcess,IsolateOrigins,site-per-process",
    "--disable-extensions", "--disable-smooth-scrolling", "--disk-cache-size=50000000", "--enable-unsafe-swiftshader", "--use-angle=swiftshader", "--ignore-gpu-blocklist"],
});
const TYPES = { ".html": "text/html", ".js": "text/javascript", ".wasm": "application/wasm", ".json": "application/json" };
const server = http.createServer((q, r) => {
  const name = new URL(q.url, "http://x").pathname.slice(1) || "index.html";
  const p = name === "data.ftr" ? file : path.join(web, path.basename(name));
  if (!fs.existsSync(p)) return r.writeHead(404).end();
  r.writeHead(200, { "content-type": TYPES[path.extname(p)] ?? "application/octet-stream", "content-length": fs.statSync(p).size });
  fs.createReadStream(p).pipe(r);
});
await new Promise((r) => server.listen(0, "127.0.0.1", r));
const origin = `http://127.0.0.1:${server.address().port}`;
const status = (pid, k) => +(new RegExp(`^${k}:\\s+(\\d+)`, "m").exec(fs.readFileSync(`/proc/${pid}/status`, "utf8"))?.[1] ?? 0) * 1024;

/** Keep hold of the instance's memory to read its size; never leave the machine. */
const prepare = async (page) => {
  await page.evaluateOnNewDocument(() => {
    for (const k of ["instantiate", "instantiateStreaming"]) {
      const real = WebAssembly[k].bind(WebAssembly);
      WebAssembly[k] = async (...a) => { const r = await real(...a); window.__mem = (r.instance ?? r).exports.memory; return r; };
    }
  });
  await page.setRequestInterception(true);
  page.on("request", (q) => (q.url().startsWith(origin) || q.url().startsWith("data:") ? q.continue() : q.abort()));
};
// a swapped-out page leaves RssAnon: a run that swaps reads too low, so record both (added Dec 24, workload unchanged)
const cgroup = "/sys/fs/cgroup" + fs.readFileSync("/proc/self/cgroup", "utf8").trim().split("::")[1];
const jobSwap = () => +fs.readFileSync(`${cgroup}/memory.swap.current`, "utf8");
const runs = [];
for (let i = 0; i < +repeats; i++) {
  const out = {};
  for (const state of ["blank", "empty", "loaded", "used"]) {
    const browser = await launch();
    try {
      const page = await browser.newPage();
      await prepare(page);
      const errors = [];
      let done;
      const loaded = new Promise((r) => (done = r));
      page.on("console", (m) => { if (m.text().includes("Done with loading ftr")) done(); if (m.type() === "error") errors.push(m.text().slice(0, 300)); });
      page.on("pageerror", (e) => errors.push(String(e).slice(0, 300)));
      let peak = 0, timer, renderer_swap = 0, job_swap = 0;
      const start = Date.now();
      if (state !== "blank") {
        const b = await browser.target().createCDPSession();
        timer = setInterval(async () => {
          try {
            const { processInfo } = await b.send("SystemInfo.getProcessInfo");
            for (const p of processInfo) if (p.type === "renderer") {
              peak = Math.max(peak, status(p.id, "RssAnon"));
              renderer_swap = Math.max(renderer_swap, status(p.id, "VmSwap"));
              job_swap = Math.max(job_swap, jobSwap());
            }
          } catch {}
        }, 20);
        const load = `?load_url=${encodeURIComponent(origin + "/data.ftr")}`;
        const query = state === "empty" ? "" : load;
        await page.goto(`${origin}/index.html${query}#dev`, { timeout: 60000 });
        if (state !== "empty") await Promise.race([loaded, sleep(300000).then(() => { throw new Error("load timeout " + errors); })]);
        else await sleep(5000);
      }
      const load_s = (Date.now() - start) / 1000;
      if (state === "used") {
        await sleep(2000);
        for (const c of commands.split(";")) {
          await page.keyboard.press("Space");
          await sleep(500);
          await page.keyboard.type(c, { delay: 20 });
          await page.keyboard.press("Enter");
          await sleep(1500);
        }
        await page.mouse.move(700, 450);
        for (const dy of [-300, -300, 600]) {
          await page.keyboard.down("Control");
          await page.mouse.wheel({ deltaY: dy });
          await page.keyboard.up("Control");
          await sleep(1500);
          await page.mouse.wheel({ deltaX: 300 });
          await sleep(1500);
        }
      }
      await sleep(5000);
      const m = await measure(browser, page);
      clearInterval(timer);
      const wasm = await page.evaluate(() => window.__mem?.buffer.byteLength ?? 0);
      out[state] = { anon: m.anon, anon_peak: peak, renderer_swap, job_swap, anon_all: m.anon_all, wasm, load_s, errors };
      if (shot && state === "used" && i === 0) await page.screenshot({ path: shot });
    } finally {
      await browser.close();
    }
  }
  runs.push(out);
  console.log(JSON.stringify(out));
}
server.close();
process.exit(0); // open connections kept node alive
