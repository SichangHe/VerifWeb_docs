// Screenshots of the drawn transactions, to compare two builds.   (authored by agents)
// node shot.mjs WEB_DIR FILE.ftr OUT_PREFIX    writes OUT_PREFIX-{streams,zoomed,hover,clicked}.png
import fs from "fs";
import http from "http";
import path from "path";
import puppeteer from "../../rewrite_try/node_modules/puppeteer-core/lib/esm/puppeteer/puppeteer-core.js";
import { sleep } from "../../rewrite_try/mem.mjs";
const [web, file, out] = process.argv.slice(2);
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
const browser = await puppeteer.launch({ executablePath: process.env.CHROME ?? "google-chrome", headless: true, protocolTimeout: 600000,
  defaultViewport: { width: 1280, height: 900 },
  args: ["--enable-unsafe-swiftshader", "--use-angle=swiftshader", "--ignore-gpu-blocklist", "--host-resolver-rules=MAP * ~NOTFOUND, EXCLUDE 127.0.0.1"] });
try {
  const page = await browser.newPage();
  const errors = [];
  let done;
  const loaded = new Promise((r) => (done = r));
  page.on("console", (m) => { if (m.text().includes("Done with loading ftr")) done(); if (m.type() === "error") errors.push(m.text().slice(0, 300)); });
  page.on("pageerror", (e) => errors.push(String(e).slice(0, 300)));
  await page.goto(`${origin}/index.html?load_url=${encodeURIComponent(origin + "/data.ftr")}#dev`, { timeout: 60000 });
  await Promise.race([loaded, sleep(300000).then(() => { throw new Error("load timeout " + errors); })]);
  await sleep(3000);
  const shot = async (name) => { await sleep(4000); await page.screenshot({ path: `${out}-${name}.png` }); };
  for (const c of ["scope_add top.initiator0.rec_bl", "scope_add top.initiator0.rec_bl_timed"]) {
    await page.keyboard.press("Space");
    await sleep(500);
    await page.keyboard.type(c, { delay: 20 });
    await page.keyboard.press("Enter");
    await sleep(2000);
  }
  await page.mouse.move(700, 120);
  await shot("streams");
  for (let i = 0; i < 14; i++) {
    await page.keyboard.down("Control");
    await page.mouse.wheel({ deltaY: -300 });
    await page.keyboard.up("Control");
    await sleep(300);
  }
  await page.mouse.move(5, 895);
  await shot("zoomed");
  // the leftmost transaction box of the first row that has one, found by trying positions
  const at = (process.env.CLICK ?? "600,95").split(",").map(Number);
  await page.mouse.move(...at);
  await shot("hover");
  await page.mouse.click(...at);
  await page.mouse.move(5, 895);
  await shot("clicked");
  console.log(JSON.stringify({ errors }));
} finally {
  await browser.close();
}
server.close();
process.exit(0);
