/** Memory and time of paste, scrolling, undo and redo of the paste, for N rows x 10 columns.
 *   APP=build_dir/app node memory.mjs N [REPEATS]     one JSON line per repeat.
 * With a COUNT=1 build each sample also has the live heap and its peak during the phase. */
import fs from "fs";
import { launch, measure, sleep } from "../rewrite_try/mem.mjs";
import { serve } from "../sheet_app/serve.mjs";
const n = +process.argv[2], repeats = +(process.argv[3] ?? 1);
const server = await serve(process.env.APP);
for (let run = 0; run < repeats; run++) {
  const browser = await launch();
  try {
    const [page] = await browser.pages(), logs = [];
    page.on("console", (m) => logs.push(m.text()));
    page.on("pageerror", (e) => logs.push(String(e)));
    await page.goto(server.url); await page.waitForSelector(".cell"); await sleep(500);
    await page.evaluate(async () => { window.__count = await import("./pkg/sheet_app.js"); });
    const cdp = await browser.target().createCDPSession();
    const pids = (await cdp.send("SystemInfo.getProcessInfo")).processInfo.filter((p) => p.type === "renderer").map((p) => p.id);
    const anon = () => Math.max(...pids.map((p) => +/^RssAnon:\s+(\d+)/m.exec(fs.readFileSync(`/proc/${p}/status`, "utf8"))[1] * 1024));
    let peak = 0;
    const timer = setInterval(() => { peak = Math.max(peak, anon()); }, 10);
    /** Runs `action` in the page, then samples. `ms` is the action's synchronous time. */
    const phase = async (action, arg) => {
      peak = 0;
      await page.evaluate(() => window.__count.heap_take_peak?.());
      const ms = await page.evaluate(action, arg);
      await page.evaluate(() => new Promise((r) => requestAnimationFrame(() => requestAnimationFrame(r))));
      await sleep(1000);
      const extra = await page.evaluate(() => ({ wasm: window.__wasm.memory.buffer.byteLength, live_peak: window.__count.heap_take_peak?.(), live: window.__count.heap_live?.() }));
      const s = await measure(browser, page);
      return { ms: Math.round(ms), anon: s.anon, anon_peak: Math.max(peak, s.anon), ...extra };
    };
    const out = { n, run, load: await phase(() => 0) };
    const cell = await (await page.$('[data-cell="A1"]')).boundingBox();
    await page.mouse.click(cell.x + 5, cell.y + 5);
    const b2 = () => page.$eval('[data-cell="B2"]', (e) => e.textContent), pasted = String((7919 + 1) % 100000);
    out.paste = await phase((rows) => {
      // The generator `csv` of measure_code/data_apps/run.mjs.
      const text = Array.from({ length: rows }, (_, r) => Array.from({ length: 10 }, (_, c) => (c % 2 ? `${(r * 7919 + c) % 100000}` : `item ${r}-${c} text`)).join("\t")).join("\n");
      const data = new DataTransfer(); data.setData("text/plain", text);
      const t = performance.now();
      document.querySelector(".grid").dispatchEvent(new ClipboardEvent("paste", { clipboardData: data, bubbles: true, cancelable: true }));
      return performance.now() - t;
    }, n);
    if ((await b2()) !== pasted) throw new Error(`paste failed: B2 = ${await b2()}`);
    const click = (kind) => { const t = performance.now(); document.querySelector(`.${kind}`).click(); return performance.now() - t; };
    for (const [name, kind, want] of [["undo", "undo", ""], ["redo", "redo", pasted], ["undo2", "undo", ""], ["redo2", "redo", pasted]]) {
      out[name] = await phase(click, kind);
      if ((await b2()) !== want) throw new Error(`${name} failed: B2 = ${await b2()}`);
    }
    // Last, because what it leaves behind in Chrome showed up in the peak of the next phase.
    // 100 jumps over the data, each waiting for the cells to be redrawn.
    const scroll = () => page.evaluate(async (rows) => {
      const grid = document.querySelector(".grid"), t = performance.now();
      for (let i = 0; i < 100; i++) {
        const drawn = new Promise((r) => new MutationObserver((_, o) => { o.disconnect(); r(); }).observe(grid, { subtree: true, childList: true, characterData: true, attributes: true }));
        grid.scrollTop = 28 * (((i * 7919) % rows) + 1);
        await drawn;
      }
      const ms = performance.now() - t;
      grid.scrollTop = 0;
      return ms;
    }, n);
    out.scroll_ms = Math.round(await scroll()); await sleep(300);
    clearInterval(timer);
    out.logs = logs;
    console.log(JSON.stringify(out));
  } finally { await browser.close(); }
}
server.close();
