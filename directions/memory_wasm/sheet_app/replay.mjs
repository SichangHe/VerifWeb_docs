/** Seeded random actions on the app; records what is visible after each step.
 *   node replay.mjs record DIR [FROM TO]   run seeds FROM..TO (default 0..9) and save DIR/SEED.json
 *   node replay.mjs check DIR              repeat the seeds saved in DIR and report the first difference of each
 * APP=dir with index.html and pkg/ (default: this directory), N_STEPS (default 60). */
import fs from "fs";
import path from "path";
import { launch, sleep } from "../rewrite_try/mem.mjs";
import { serve } from "./serve.mjs";
const nSteps = +(process.env.N_STEPS ?? 60), appDir = process.env.APP ?? import.meta.dirname;
const rng = (seed) => () => { seed = (seed + 0x6d2b79f5) | 0; let t = Math.imul(seed ^ (seed >>> 15), 1 | seed); t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t; return ((t ^ (t >>> 14)) >>> 0) / 4294967296; };
const settle = async (page) => { await page.evaluate(() => new Promise((r) => requestAnimationFrame(() => requestAnimationFrame(r)))); await sleep(60); };
/** Cells whose centre is in the grid's viewport and not under a header, plus everything outside the grid. */
const observe = (page) => page.evaluate(() => {
  const grid = document.querySelector(".grid"), g = grid.getBoundingClientRect();
  const cells = [];
  for (const el of grid.querySelectorAll(".cell")) {
    const r = el.getBoundingClientRect(), x = r.x + r.width / 2, y = r.y + r.height / 2;
    if (x > g.x + 60 && x < g.x + grid.clientWidth && y > g.y + 28 && y < g.y + grid.clientHeight)
      cells.push({ at: el.dataset.cell, text: el.textContent, mark: el.className.slice(5), x: Math.round(x), y: Math.round(y), width: Math.round(r.width) });
  }
  cells.sort((a, b) => a.y - b.y || a.x - b.x);
  return {
    cells, name: document.querySelector(".name").textContent, formula: document.querySelector(".formula").value,
    tabs: [...document.querySelectorAll(".tab")].map((t) => t.textContent + (t.classList.contains("current") ? "*" : "")),
    can: [!document.querySelector(".undo").disabled, !document.querySelector(".redo").disabled],
    scroll: [grid.scrollLeft, grid.scrollTop], handles: [...grid.querySelectorAll(".resize")].map((h) => { const r = h.getBoundingClientRect(); return [Math.round(r.x + r.width / 2), Math.round(r.y + r.height / 2)]; }).filter(([x]) => x < g.x + grid.clientWidth),
  };
});
const act = async (page, rand, state) => {
  const int = (n) => Math.floor(rand() * n), pick = (a) => a[int(a.length)];
  // Mostly the top left of the view, so that formulas, edits and pastes meet each other.
  const cell = () => pick(rand() < 0.7 ? state.cells.slice(0, 80).filter((c) => c.x < 700) : state.cells);
  const ref = () => `${pick("ABCDE")}${1 + int(12)}`;
  const value = () => pick([() => String(int(1000)), () => `${int(100)}.${int(100)}`, () => pick(["apple", "pear pie", "Total", "x", "héllo ü"]), () => "TRUE", () => "12%", () => "2026-12-23"])();
  const formula = () => pick([() => `=${ref()}+${ref()}`, () => `=SUM(${ref()}:${ref()})`, () => `=${ref()}*2`, () => `=CONCATENATE(${ref()},"-",${ref()})`, () => `=COUNTA(A1:E20)`, () => `=Sheet1!${ref()}`, () => `=1/0`])();
  const click = async (c) => { await page.mouse.click(c.x, c.y); await settle(page); };
  const type = async (text) => { for (const ch of text) { await page.keyboard.type(ch); await settle(page); } };
  const press = async (key, modifiers = []) => { for (const m of modifiers) await page.keyboard.down(m); await page.keyboard.press(key); for (const m of modifiers) await page.keyboard.up(m); await settle(page); };
  const kind = pick(["edit", "edit", "edit", "formula", "formula", "bar", "paste", "paste", "undo", "undo", "redo", "scroll", "scroll", "sheet", "arrows", "delete", "drag", "copy", "resize"]);
  if (kind === "edit" || kind === "formula") {
    const c = cell(), text = kind === "edit" ? value() : formula();
    await click(c); await type(text);
    const end = rand() < 0.9 ? "Enter" : "Escape";
    await press(end);
    return { kind, at: c.at, text, end };
  }
  if (kind === "bar") {
    const c = cell(), text = value();
    await click(c); await page.click(".formula", { count: 3 }); await settle(page); await type(text); await press("Enter");
    return { kind, at: c.at, text };
  }
  if (kind === "paste") {
    const c = cell(), n = int(40) + 1, m = int(5) + 1;
    const text = Array.from({ length: n }, () => Array.from({ length: m }, () => (rand() < 0.1 ? formula().replaceAll('"-",', "") : rand() < 0.1 ? "" : value())).join("\t")).join("\n");
    await click(c);
    await page.evaluate((t) => { const data = new DataTransfer(); data.setData("text/plain", t); document.querySelector(".grid").dispatchEvent(new ClipboardEvent("paste", { clipboardData: data, bubbles: true, cancelable: true })); }, text);
    await settle(page);
    return { kind, at: c.at, text };
  }
  if (kind === "undo" || kind === "redo") {
    const times = 1 + int(3);
    for (let i = 0; i < times; i++) { if (rand() < 0.5) await page.click(`.${kind}`); else { await click(cell()); await press(kind === "undo" ? "z" : "y", ["Control"]); } await settle(page); }
    return { kind, times };
  }
  if (kind === "scroll") {
    const dy = pick([60, 300, 900, 5000, -300, -900, -100000]), dx = rand() < 0.3 ? pick([250, 1500, -3000]) : 0;
    await page.mouse.move(600, 400); await page.mouse.wheel({ deltaX: dx, deltaY: dy }); await sleep(200); await settle(page);
    return { kind, dx, dy };
  }
  if (kind === "sheet") {
    const n = state.tabs.length, i = n < 4 && rand() < 0.3 ? -1 : int(n);
    if (i < 0) await page.click(".add"); else await (await page.$$(".tab"))[i].click();
    await sleep(150); await settle(page);
    return { kind, i };
  }
  if (kind === "arrows") {
    await click(cell());
    const keys = Array.from({ length: 1 + int(8) }, () => pick(["ArrowUp", "ArrowDown", "ArrowLeft", "ArrowRight"])), shift = rand() < 0.3;
    for (const k of keys) await press(k, shift ? ["Shift"] : []);
    await sleep(100);
    return { kind, keys, shift };
  }
  if (kind === "resize") {
    if (!state.handles.length) return { kind: "none" };
    const i = int(state.handles.length), [x, y] = state.handles[i], dx = pick([-60, -20, 40, 120]);
    await page.mouse.move(x, y); await page.mouse.down(); await page.mouse.move(x + dx, y, { steps: 3 }); await page.mouse.up(); await settle(page);
    return { kind, i, dx };
  }
  const a = cell(), b = cell();
  await page.mouse.move(a.x, a.y); await page.mouse.down(); await settle(page); await page.mouse.move(b.x, b.y, { steps: 5 }); await page.mouse.up(); await settle(page);
  if (kind === "delete") await press("Delete");
  let copied;
  if (kind === "copy") copied = await page.evaluate(() => { const data = new DataTransfer(); document.querySelector(".grid").dispatchEvent(new ClipboardEvent("copy", { clipboardData: data, bubbles: true, cancelable: true })); return data.getData("text/plain"); });
  return { kind, from: a.at, to: b.at, copied };
};
const run = async (url, seed) => {
  const browser = await launch(), rand = rng(seed), errors = [];
  try {
    const [page] = await browser.pages();
    page.on("pageerror", (e) => errors.push(String(e)));
    // The engine rejects some actions (e.g. nothing to redo); its message is part of the behaviour. A panic is not.
    page.on("console", (m) => (m.type() === "error" || m.type() === "warn") && errors.push(m.text().slice(0, 200)));
    await page.goto(url); await page.waitForSelector(".cell"); await settle(page);
    const steps = [{ action: null, state: await observe(page) }];
    for (let i = 0; i < nSteps; i++) {
      const action = await act(page, rand, steps.at(-1).state);
      steps.push({ action, state: await observe(page), errors: errors.splice(0) });
    }
    return { seed, steps };
  } finally { await browser.close(); }
};
const [cmd, dir, from = 0, to = 9] = process.argv.slice(2);
const server = await serve(appDir);
fs.mkdirSync(dir, { recursive: true });
const seeds = cmd === "record" ? Array.from({ length: to - from + 1 }, (_, i) => +from + i) : fs.readdirSync(dir).filter((f) => f.endsWith(".json")).map((f) => parseInt(f)).sort((a, b) => a - b);
let nSame = 0;
for (const seed of seeds) {
  const file = path.join(dir, `${seed}.json`), trace = await run(server.url, seed);
  if (cmd === "record") {
    fs.writeFileSync(file, JSON.stringify(trace));
    const kinds = {}; for (const s of trace.steps.slice(1)) kinds[s.action.kind] = (kinds[s.action.kind] ?? 0) + 1;
    console.log(seed, JSON.stringify(kinds), "messages:", JSON.stringify([...new Set(trace.steps.flatMap((s) => s.errors ?? []))]));
  } else {
    const old = JSON.parse(fs.readFileSync(file)).steps;
    const i = old.findIndex((s, i) => JSON.stringify(s) !== JSON.stringify(trace.steps[i]));
    if (i < 0 && old.length === trace.steps.length) nSame++;
    else console.log(seed, "differs at step", i, JSON.stringify(old[i]).slice(0, 600), "| now", JSON.stringify(trace.steps[i]).slice(0, 600));
  }
}
if (cmd === "check") console.log(`runs fully the same: ${nSame}/${seeds.length} (${nSteps} steps each)`);
server.close();
