// Peak memory of the hosted Graphite editor with a demo artwork, a blank document, or an empty page.   (authored by agents)
// node ceiling.mjs OUT_DIR REPEATS NAME...     NAME: empty | blank | an artwork such as red-dress. One JSON line per run.
// Load: Chrome with software GPU, a few cores for about 1 min per run, under 3 GB of memory.
import fs from "fs";
import puppeteer from "../rewrite_try/node_modules/puppeteer-core/lib/esm/puppeteer/puppeteer-core.js";
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
const [out, repeats, ...names] = process.argv.slice(2);
const field = (pid, k) => { try { return +(new RegExp(`^${k}:\\s+(\\d+)`, "m").exec(fs.readFileSync(`/proc/${pid}/status`, "utf8"))?.[1] ?? 0) / 1024; } catch { return 0; } };
const soft = ["--enable-unsafe-swiftshader", "--use-angle=swiftshader", "--ignore-gpu-blocklist"];
const GPU = { none: soft, soft: [...soft, "--enable-unsafe-webgpu", "--use-webgpu-adapter=swiftshader", "--enable-features=Vulkan"],
  vulkan: ["--ignore-gpu-blocklist", "--enable-unsafe-webgpu", "--enable-features=Vulkan", "--use-vulkan=swiftshader", "--use-webgpu-adapter=swiftshader", "--disable-vulkan-surface"] };
const SITE = "https://editor.graphite.art/";
const run = async (name, i) => {
  const browser = await puppeteer.launch({ executablePath: process.env.CHROME, headless: true, protocolTimeout: 120000, defaultViewport: { width: 1280, height: 900 },
    args: ["--renderer-process-limit=1", "--disable-site-isolation-trials", "--disable-features=SpareRendererForSitePerProcess,IsolateOrigins,site-per-process", "--disable-extensions",
      ...GPU[process.env.GPU ?? "none"],
      "--host-resolver-rules=MAP graphite.art ~NOTFOUND"] });
  const errors = [];
  let peak = 0, now = 0, swap = 0, stage = "load", timer;
  const stages = {};
  try {
    const page = await browser.newPage(), b = await browser.target().createCDPSession();
    page.on("pageerror", (e) => errors.push(String(e).slice(0, 200)));
    page.on("console", (m) => m.type() === "error" && errors.push(m.text().slice(0, 200)));
    await page.evaluateOnNewDocument(() => {
      window.__mem = [];
      for (const k of ["instantiate", "instantiateStreaming"]) {
        const f = WebAssembly[k];
        WebAssembly[k] = async (...a) => { const r = await f.apply(WebAssembly, a); for (const v of Object.values((r.instance ?? r).exports)) if (v instanceof WebAssembly.Memory) window.__mem.push(v); return r; };
      }
    });
    const pids = (await b.send("SystemInfo.getProcessInfo")).processInfo.filter((p) => p.type === "renderer").map((p) => p.id);
    timer = setInterval(() => { now = Math.max(...pids.map((p) => field(p, "RssAnon"))); swap = Math.max(swap, ...pids.map((p) => field(p, "VmSwap")));
      peak = Math.max(peak, now); stages[stage] = Math.max(stages[stage] ?? 0, now); }, 20);
    const wasm = () => page.evaluate(() => (window.__mem ?? []).reduce((s, m) => s + m.buffer.byteLength, 0) / 2 ** 20);
    /** The renderer used under 0.3 s of processor time in each of 2 periods of 1.5 s, or 40 s passed. */
    const cpu = () => Math.max(...pids.map((p) => { const f = fs.readFileSync(`/proc/${p}/stat`, "utf8").split(") ").pop().split(" "); return (+f[11] + +f[12]) / 100; }));
    const settled = async () => { for (let k = 0, calm = 0, c = cpu(); k < 27 && calm < 2; k++) { await sleep(1500); const d = cpu(); calm = d - c < 0.3 ? calm + 1 : 0; c = d; } };
    if (name === "empty") await sleep(3000);
    else {
      await page.goto(SITE + (name === "blank" ? "" : `#demo/${name}`), { waitUntil: "load", timeout: 60000 });
      await sleep(4000);
      if (name === "blank") {
        await page.waitForFunction(() => document.body.innerText.includes("New Document"), { timeout: 40000 });
        await page.evaluate(() => [...document.querySelectorAll("button")].find((e) => e.innerText.includes("New Document")).click());
        await sleep(1500);
        await page.evaluate(() => [...document.querySelectorAll("button")].find((e) => e.innerText.trim() === "OK").click());
        await page.waitForFunction(() => document.body.innerText.includes("Untitled Document") && ![...document.querySelectorAll("button")].some((e) => e.innerText.trim() === "OK"), { timeout: 20000 });
      } else await page.waitForFunction((n) => document.title.includes(n) || document.body.innerText.includes(n), { timeout: 40000 }, name);
      await settled();
      await page.screenshot({ path: `${out}/${name}-${i}-open.png` });
      stages.wasm_open = await wasm(); stage = "use";
      await page.mouse.move(600, 450);
      await page.keyboard.down("Control");
      for (const d of [-1, -1, -1, 1, 1, 1]) { await page.mouse.wheel({ deltaY: d * 100 }); await sleep(700); }
      await page.keyboard.press("KeyA"); await page.keyboard.up("Control"); await sleep(1500);
      for (let k = 0; k < 10; k++) { await page.keyboard.press("ArrowRight"); await sleep(400); }
      await settled();
      await page.screenshot({ path: `${out}/${name}-${i}-used.png` });
    }
    const w = await wasm(), gpu = await page.evaluate(async () => !!(await navigator.gpu?.requestAdapter()));
    return { name, i, peak, end: now, swap, wasm: w, stages, webgpu: gpu, errors: [...new Set(errors)].slice(0, 4) };
  } finally { clearInterval(timer); await browser.close(); }
};
for (let i = 0; i < +repeats; i++) for (const name of names) {
  try { console.log(JSON.stringify(await run(name, i))); } catch (e) { console.log(JSON.stringify({ name, i, failed: String(e).slice(0, 300) })); }
}
process.exit(0);
