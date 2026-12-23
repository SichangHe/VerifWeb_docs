/** node cost.mjs SITE N_REPEATS VERSION... -> download size and processor time of each version, after loading and after use.
 * Repeat i replays trace i at the recorded mouse positions with fixed pauses and without looking at the page in between, so the harness
 * adds almost no work of its own; the end state must equal the trace's, else the run is reported as `wrong_end` and not counted.
 * Versions take turns within a repeat, so other load on the machine hits all alike. VERSION "blank" is an empty page. Env: JOBS (4) repeats at once.
 * cpu_ms: processor time of the page's renderer process. br: size after the same compression (Brotli 5) of text files for every version,
 * each address counted once; js_br: scripts only; raw: uncompressed. */
import fs from "fs";
import path from "path";
import zlib from "zlib";
import { launch, sleep } from "./mem.mjs";
import { backIfLeft, openSite } from "./replay.mjs";
import { act, diff, observe } from "./monkey.mjs";
const [site, n, ...versions] = process.argv.slice(2), loadMs = 8000, stepMs = 1500, tickMs = 10;
const median = (a) => a.sort((x, y) => x - y)[Math.floor(a.length / 2)];
const text = /text|javascript|json|xml|svg|wasm|font\/ttf|octet-stream/, sizes = new Map();
const compressed = (f) => { if (!text.test(f.contentType)) return f.body.length; const k = zlib.crc32(f.body) + ":" + f.body.length; if (!sizes.has(k)) sizes.set(k, zlib.brotliCompressSync(f.body, { params: { [zlib.constants.BROTLI_PARAM_QUALITY]: 5 } }).length); return sizes.get(k); };
const bytes = (files) => {
  const all = [...files.values()], js = all.filter((f) => /javascript|wasm/.test(f.contentType)), sum = (a, g) => a.reduce((s, f) => s + g(f), 0);
  return { n_files: all.length, raw: sum(all, (f) => f.body.length), br: sum(all, compressed), js_raw: sum(js, (f) => f.body.length), js_br: sum(js, compressed) };
};
/** Processor time used so far by the busiest renderer (Chrome also keeps a spare blank one). */
const cpuMs = async (browser) => {
  const b = await browser.target().createCDPSession(), { processInfo } = await b.send("SystemInfo.getProcessInfo"); await b.detach();
  return Math.max(...processInfo.filter((p) => p.type === "renderer").map((p) => { const f = fs.readFileSync(`/proc/${p.id}/stat`, "utf8").split(") ").pop().split(" "); return (+f[11] + +f[12]) * tickMs; }));
};
const run = async (version, i) => {
  const browser = await launch();
  try {
    const [page] = await browser.pages();
    if (version === "blank") { await sleep(loadMs); return { load: { cpu_ms: await cpuMs(browser) } }; }
    const st = await openSite(page, site, version); await sleep(loadMs);
    const load = { cpu_ms: await cpuMs(browser), ...bytes(st.files) };
    const { steps } = JSON.parse(fs.readFileSync(path.join(import.meta.dirname, "data", site, "traces", `${i}.json`)));
    for (const [k, s] of steps.slice(1).entries()) { await act(page, s.action, steps[k].state); await sleep(stepMs); if (await backIfLeft(page, site, s.state.log)) await sleep(stepMs); }
    const used = { cpu_ms: await cpuMs(browser), ...bytes(st.files) };
    const end = await observe(page), d = diff({ ...steps.at(-1).state, log: [] }, { ...end, log: [] });
    return d.length ? { load, wrong_end: d.slice(0, 3) } : { load, used };
  } finally { await browser.close(); }
};
const runs = Object.fromEntries(versions.map((v) => [v, []])), todo = Array.from({ length: +n }, (_, i) => i);
await Promise.all(Array.from({ length: +(process.env.JOBS ?? 4) }, async () => { for (let i; (i = todo.shift()) !== undefined; ) for (const v of i % 2 ? versions.toReversed() : versions) runs[v].push({ i, ...(await run(v, i).catch((e) => ({ crash: String(e).slice(0, 200) }))) }); }));
for (const v of versions) {
  for (const r of runs[v].filter((r) => r.wrong_end || r.crash)) console.log(JSON.stringify({ site, version: v, seed: r.i, wrong_end: r.wrong_end, crash: r.crash }));
  for (const phase of ["load", "used"]) { const ok = runs[v].map((r) => r[phase]).filter(Boolean); if (ok.length) console.log(JSON.stringify({ site, version: v, phase, n: ok.length, ...Object.fromEntries(Object.keys(ok[0]).map((k) => [k, median(ok.map((r) => r[k]))])), cpu_min: Math.min(...ok.map((r) => r.cpu_ms)), cpu_max: Math.max(...ok.map((r) => r.cpu_ms)) })); }
}
