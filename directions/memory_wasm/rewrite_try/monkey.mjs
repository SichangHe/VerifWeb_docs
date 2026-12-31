/** Random clicking, typing and scrolling with a seed.
 * node monkey.mjs trace SITE FROM TO           run seeds on the original; saves actions and the visible state after each
 * node monkey.mjs check SITE VERSION FROM TO   repeat the saved actions on VERSION; reports every difference in visible state
 *   (VERSION "original" gives the noise floor). Env: N_STEPS (25), JOBS (6), STRICT=1 (also compare text positions and scroll),
 * One-page sites scroll more, and every fifth seed ends with a sweep from top to bottom, since most of a long page is out of view.
 * EXPLORE=1 (when tracing, prefer controls not clicked yet), SHOTS=1 (save a screenshot and both states at the first difference). */
import fs from "fs";
import path from "path";
import { launch, sleep } from "./mem.mjs";
import { backIfLeft, openSite, settle } from "./replay.mjs";
import { sites } from "./sites.mjs";
const hoverMs = sites[process.argv[3]]?.hoverMs ?? 0; // rest of the pointer on a control before the press
const nSteps = +(process.env.N_STEPS ?? 25), jobs = +(process.env.JOBS ?? 6);
const dirOf = (site) => path.join(import.meta.dirname, "data", site);
// mulberry32, a small seeded random generator
const rng = (seed) => () => { seed = (seed + 0x6d2b79f5) | 0; let t = Math.imul(seed ^ (seed >>> 15), 1 | seed); t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t; return ((t ^ (t >>> 14)) >>> 0) / 4294967296; };
/** What a user can see and act on in the viewport: texts, clickable things (named by label), input values, URL, title, log, saved settings. */
export const observe = (page) => page.evaluate(() => {
  const W = innerWidth, H = innerHeight, norm = (s) => { s = (s ?? "").replace(/\s+/g, " ").trim(); return (window.__varies ? s.replace(window.__varies, "<varies>") : s).slice(0, 120); };
  const inView = (r) => r.width > 1 && r.height > 1 && r.x + r.width / 2 >= 0 && r.x + r.width / 2 < W && r.y + r.height / 2 >= 0 && r.y + r.height / 2 < H;
  const margin = (r) => Math.round(Math.min(r.y + r.height / 2, H - r.y - r.height / 2));
  const hit = (el, r) => { const t = document.elementFromPoint(r.x + r.width / 2, r.y + r.height / 2); return t && (el.contains(t) || t.contains(el)); };
  /** Whether text of `el` shows through what lies on top of it, e.g. a transparent link that covers a whole article card.
   * Only for one-page sites: the traces of the first two sites were recorded without this rule. */
  const paints = (e) => { const s = getComputedStyle(e); return +s.opacity > 0 && (/^(IMG|VIDEO|CANVAS|IFRAME|PICTURE|svg)$/.test(e.tagName) || s.backgroundImage !== "none" || !/^(transparent|rgba\(.*, 0\))$/.test(s.backgroundColor)); };
  const shows = (el, r) => {
    if (hit(el, r)) return true;
    if (!window.__seeThrough) return false;
    for (const t of document.elementsFromPoint(r.x + r.width / 2, r.y + r.height / 2)) { if (el.contains(t) || t.contains(el)) return true; if (paints(t)) return false; }
    return false;
  };
  /** Text inside an endlessly repeating animation depends on the moment of looking, so it is not compared; the same for the parts a site moves by its own clock (`clockDriven` in sites.mjs). */
  const looping = window.__seeThrough ? document.getAnimations().filter((a) => a.effect?.getTiming().iterations === Infinity).map((a) => a.effect.target).filter(Boolean) : [];
  const inLoop = (el) => (window.__clockDriven && !!el.closest(window.__clockDriven)) || looping.some((e) => (e.closest("svg") ?? e).contains(el));
  const targets = [], texts = [], count = {};
  const isInput = (e) => /^(INPUT|SELECT|TEXTAREA)$/.test(e.tagName);
  for (const el of document.body.querySelectorAll("*")) {
    if (el.closest("svg") && el.tagName !== "svg") continue;
    const inp = isInput(el);
    if (!inp && (getComputedStyle(el).cursor !== "pointer" || (el.parentElement && getComputedStyle(el.parentElement).cursor === "pointer"))) continue;
    const r = el.getBoundingClientRect(); if (!inView(r) || getComputedStyle(el).visibility === "hidden" || !hit(el, r)) continue;
    const name = norm(el.getAttribute("aria-label") || el.innerText || el.title || el.placeholder || ""), nth = (count[name] = (count[name] ?? -1) + 1);
    targets.push({ id: `${name}#${nth}`, kind: inp && !/^(checkbox|radio|button|submit|range|color)$/.test(el.type) ? (el.tagName === "SELECT" ? "select" : "text") : el.closest("a[href]") ? "link" : "button", x: Math.round(r.x + r.width / 2), y: Math.round(r.y + r.height / 2), margin: margin(r), value: inp ? (/checkbox|radio/.test(el.type) ? String(el.checked) : el.value) : undefined });
  }
  const w = document.createTreeWalker(document.body, NodeFilter.SHOW_TEXT), rg = document.createRange();
  for (let n; (n = w.nextNode()); ) {
    const t = norm(n.data).replace(/^\d\.\d{3}$/, "<search time>"); if (!t || /^(SCRIPT|STYLE|NOSCRIPT)$/.test(n.parentElement.tagName) || inLoop(n.parentElement)) continue;
    rg.selectNodeContents(n); const r = rg.getBoundingClientRect();
    if (inView(r) && n.parentElement.checkVisibility({ opacityProperty: true, visibilityProperty: true }) && shows(n.parentElement, r)) texts.push({ t, margin: margin(r), x: Math.round(r.x), y: Math.round(r.y) });
  }
  return { url: location.href, title: document.title, targets, texts, scroll: Math.round(scrollY), stored: Object.fromEntries(Object.entries(localStorage).filter(([k]) => !window.__privateKeys?.test(k)).sort()), log: window.__log.splice(0).map((l) => (window.__varies ? l.replace(window.__varies, "<varies>") : l)) };
});
/** Waits for the page, then observes it. After a copy, also waits for its "copied" notice to expire, since that runs on a timer. */
const settledState = async (page, st, site) => {
  await settle(page, st); let s = await observe(page);
  if (s.log.some((l) => /copy/.test(l))) { await sleep(4500); await settle(page, st); s = { ...(await observe(page)), log: s.log }; }
  if (await backIfLeft(page, site, s.log)) { await sleep(1500); await settle(page, st); s = { ...(await observe(page)), log: s.log }; }
  return s;
};
const choose = (state, rand, { words, onePage }, used) => {
  const pick = (a) => a[Math.floor(rand() * a.length)], x = rand();
  if (onePage && rand() < 0.15) return { do: "scroll", dy: pick([900, 2700, 6000, -6000]) };
  if (process.env.EXPLORE && x > 0.3) { const fresh = state.targets.filter((t) => t.kind !== "text" && !used.has(t.id)), rare = fresh.filter((t) => t.kind === "button"); if (fresh.length) { const id = pick(rare.length ? rare : fresh).id; used.add(id); return { do: "click", id }; } }
  const of = (k) => state.targets.filter((t) => t.kind === k);
  if (x < 0.15) return { do: "scroll", dy: pick([300, 900, 2700, -900]) };
  if (x < 0.22) return { do: "key", key: pick(["Escape", "Enter", "ArrowDown", "Tab"]) };
  if (x < 0.42 && of("text").length) return { do: "type", id: pick(of("text")).id, text: pick(words), clear: rand() < 0.7 };
  const group = x < 0.85 && of("button").length ? of("button") : state.targets;
  return group.length ? { do: "click", id: pick(group).id } : { do: "scroll", dy: 300 };
};
export const act = async (page, a, state) => {
  if (a.do === "scroll") { await page.mouse.move(640, 600); await page.mouse.wheel({ deltaY: a.dy }); return true; }
  if (a.do === "key") { await page.keyboard.press(a.key); return true; }
  const t = state.targets.find((t) => t.id === a.id); if (!t) return false;
  await page.mouse.move(t.x, t.y); if (hoverMs) await sleep(hoverMs);
  await page.mouse.click(t.x, t.y);
  if (a.do === "type") {
    if (a.clear) { await page.keyboard.down("Control"); await page.keyboard.press("a"); await page.keyboard.up("Control"); await page.keyboard.press("Backspace"); await sleep(500); }
    await page.keyboard.type(a.text, { delay: 70 });
  }
  return true;
};
/** Differences between two states. Items within 24 px of the viewport's top or bottom may be missing: a one-pixel shift hides them. */
export const diff = (a, b) => {
  const out = [];
  for (const k of ["url", "title"]) if (a[k] !== b[k]) out.push(`${k}: ${a[k]} | ${b[k]}`);
  if (JSON.stringify(a.log) !== JSON.stringify(b.log)) out.push(`effects: ${JSON.stringify(a.log).slice(0, 300)} | ${JSON.stringify(b.log).slice(0, 300)}`);
  if (a.stored && JSON.stringify(a.stored) !== JSON.stringify(b.stored)) out.push(`localStorage: ${JSON.stringify(a.stored).slice(0, 300)} | ${JSON.stringify(b.stored).slice(0, 300)}`);
  const bag = (items, id) => { const m = new Map(); for (const i of items) m.set(id(i), [...(m.get(id(i)) ?? []), i]); return m; };
  for (const [what, xs, ys, id] of [["text", a.texts, b.texts, (i) => i.t], ["target", a.targets, b.targets, (i) => i.id.replace(/#\d+$/, "") + (i.value === undefined ? "" : ` = ${i.value}`)]]) {
    const X = bag(xs, id), Y = bag(ys, id);
    for (const [P, Q, sign] of [[X, Y, "missing"], [Y, X, "extra"]]) for (const [k, v] of P) { const n = v.length - (Q.get(k)?.length ?? 0); if (n > 0 && v.filter((i) => i.margin > 24).length >= n && v.length - v.filter((i) => i.margin <= 24).length > (Q.get(k)?.length ?? 0)) out.push(`${sign} ${what}: ${k}`); }
  }
  if (process.env.STRICT && !out.length) {
    const X = bag(a.texts, (i) => i.t), Y = bag(b.texts, (i) => i.t);
    for (const [k, v] of X) v.forEach((i, n) => { const j = Y.get(k)?.[n]; if (j && Y.get(k).length === v.length && Math.hypot(i.x - j.x, i.y - j.y) > 5) out.push(`moved text: ${k} (${i.x},${i.y}) | (${j.x},${j.y})`); });
    if (Math.abs(a.scroll - b.scroll) > 5) out.push(`scroll: ${a.scroll} | ${b.scroll}`);
  }
  return out;
};
const runTrace = async (site, seed) => {
  const browser = await launch(), rand = rng(seed), used = new Set();
  try {
    const [page] = await browser.pages(), st = await openSite(page, site, "original");
    await sleep(2500);
    const steps = [{ action: null, state: await settledState(page, st, site) }];
    const step = async (action) => { const prev = steps.at(-1).state; await act(page, action, prev); steps.push({ action, state: await settledState(page, st, site) }); };
    while (steps.length <= nSteps) await step(choose(steps.at(-1).state, rand, sites[site], used));
    if (sites[site].onePage && seed % 5 === 0) {
      await step({ do: "scroll", dy: -100000 });
      for (let y = -1; steps.at(-1).state.scroll > y; ) { y = steps.at(-1).state.scroll; await step({ do: "scroll", dy: 800 }); }
    }
    fs.mkdirSync(path.join(dirOf(site), "traces"), { recursive: true });
    fs.writeFileSync(path.join(dirOf(site), "traces", `${seed}.json`), JSON.stringify({ site, seed, steps }));
    return { seed, n_steps: steps.length - 1, errors: [...st.errors] };
  } finally { await browser.close(); }
};
const runCheck = async (site, version, seed) => {
  const { steps } = JSON.parse(fs.readFileSync(path.join(dirOf(site), "traces", `${seed}.json`)));
  const browser = await launch();
  try {
    const [page] = await browser.pages(), st = await openSite(page, site, version);
    let prev = null, n_same = 0;
    for (const [i, s] of steps.entries()) {
      const acted = s.action ? await act(page, s.action, prev) : true;
      if (!s.action) await sleep(2500);
      prev = await settledState(page, st, site);
      let d = acted ? diff(s.state, prev) : [`cannot do: ${s.action.id}`];
      for (let k = 0; k < 4 && d.length && acted; k++) { await sleep(400); const log = prev.log; prev = await observe(page); prev.log = [...log, ...prev.log]; d = diff(s.state, prev); }
      if (d.length) {
        if (process.env.SHOTS) { const out = path.join(dirOf(site), `${version}-${seed}`); await page.screenshot({ path: out + ".png" }); fs.writeFileSync(out + ".json", JSON.stringify({ step: i, want: s.state, got: prev })); }
        return { seed, n_same, n_steps: steps.length, actions: steps.slice(1, i + 1).map((x) => x.action), diff: d.slice(0, 12), live: st.live.map((k) => k.slice(0, 200)), errors: [...st.errors] };
      }
      n_same++;
    }
    return { seed, n_same, n_steps: steps.length, live: st.live.map((k) => k.slice(0, 200)), errors: [...st.errors] };
  } finally { await browser.close(); }
};
export const replayActions = async (page, st, site, seed) => {
  for (const s of JSON.parse(fs.readFileSync(path.join(dirOf(site), "traces", `${seed}.json`))).steps.slice(1)) { await act(page, s.action, await observe(page)); await settle(page, st); if (await backIfLeft(page, site, s.state.log)) await settle(page, st); }
};
if (process.argv[1] === import.meta.filename) {
  const [cmd, site, ...rest] = process.argv.slice(2), [from, to] = rest.slice(-2).map(Number);
  const seeds = Array.from({ length: to - from + 1 }, (_, i) => from + i), res = [];
  await Promise.all(Array.from({ length: jobs }, async () => { for (let s; (s = seeds.shift()) !== undefined; ) { const r = await (cmd === "trace" ? runTrace(site, s) : runCheck(site, rest[0], s)).catch((e) => ({ seed: s, n_same: 0, n_steps: 1, crash: String(e.stack).slice(0, 400) })); res.push(r); if (r.diff || r.crash || r.errors.length || r.live?.length) console.log(JSON.stringify(r)); } }));
  if (cmd === "check") console.log(`runs fully the same: ${res.filter((r) => !r.diff && !r.crash).length}/${res.length}; steps the same before the first difference: ${res.reduce((s, r) => s + r.n_same, 0)}/${res.reduce((s, r) => s + r.n_steps, 0)}`);
}
