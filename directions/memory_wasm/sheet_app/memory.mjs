/** Memory of the app after load and after pasting N rows x 10 columns.
 *   node memory.mjs N [REPEATS]     one JSON line per repeat. APP=dir with index.html and pkg/ (default: this directory).
 * With the attribution build (attribution/run.sh) each line also has the live heap and what the probe found. */
import fs from "fs";
import { launch, measure, sleep } from "../rewrite_try/mem.mjs";
import { serve } from "./serve.mjs";
const n = +process.argv[2], repeats = +(process.argv[3] ?? 1);
const server = await serve(process.env.APP ?? import.meta.dirname);
for (let run = 0; run < repeats; run++) {
  const browser = await launch();
  try {
    const [page] = await browser.pages(), logs = [];
    page.on("console", (m) => logs.push(m.text()));
    page.on("pageerror", (e) => logs.push(String(e)));
    await page.goto(server.url); await page.waitForSelector(".cell"); await sleep(1000);
    const wasm = () => page.evaluate(() => {
      const w = window.__wasm, out = { wasm: w.memory.buffer.byteLength };
      if (w.heap_live) Object.assign(out, { live: w.heap_live(), live_peak: w.heap_peak(), allocs: w.heap_allocs() });
      return out;
    });
    const sample = async () => ({ ...(await measure(browser, page)), ...(await wasm()) });
    const load = await sample();
    const cdp = await browser.target().createCDPSession();
    const pid = (await cdp.send("SystemInfo.getProcessInfo")).processInfo.filter((p) => p.type === "renderer").map((p) => p.id);
    const anon = () => Math.max(...pid.map((p) => +/^RssAnon:\s+(\d+)/m.exec(fs.readFileSync(`/proc/${p}/status`, "utf8"))[1] * 1024));
    let paste = null;
    if (n) {
      const cell = await (await page.$('[data-cell="A1"]')).boundingBox();
      await page.mouse.click(cell.x + 5, cell.y + 5);
      let peak = 0; const timer = setInterval(() => { peak = Math.max(peak, anon()); }, 10);
      const info = await page.evaluate(async (rows) => {
        // The generator `csv` of measure_code/data_apps/run.mjs.
        const text = Array.from({ length: rows }, (_, r) => Array.from({ length: 10 }, (_, c) => (c % 2 ? `${(r * 7919 + c) % 100000}` : `item ${r}-${c} text`)).join("\t")).join("\n");
        const data = new DataTransfer(); data.setData("text/plain", text);
        const t = performance.now();
        document.querySelector(".grid").dispatchEvent(new ClipboardEvent("paste", { clipboardData: data, bubbles: true, cancelable: true }));
        const ms = performance.now() - t;
        await new Promise((r) => requestAnimationFrame(() => requestAnimationFrame(r)));
        return { text_bytes: text.length, paste_ms: Math.round(ms) };
      }, n);
      await sleep(2000); clearInterval(timer);
      const after = await sample();
      const shown = await page.$eval('[data-cell="B2"]', (e) => e.textContent);
      if (shown !== String((7919 + 1) % 100000)) throw new Error(`paste failed: B2 = ${shown}`);
      paste = { ...after, anon_peak: Math.max(peak, after.anon), ...info };
    }
    if (load.live !== undefined) { await page.focus(".grid"); await page.keyboard.press("F9"); await sleep(3000); }
    console.log(JSON.stringify({ n, run, load, paste, logs }));
  } finally { await browser.close(); }
}
server.close();
