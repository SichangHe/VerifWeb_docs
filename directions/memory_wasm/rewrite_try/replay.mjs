import fs from "fs";
import path from "path";
import crypto from "crypto";
import { sites } from "./sites.mjs";
import { sleep } from "./mem.mjs";
const here = import.meta.dirname;
const types = { html: "text/html; charset=utf-8", js: "text/javascript", mjs: "text/javascript", css: "text/css", wasm: "application/wasm", json: "application/json", svg: "image/svg+xml", png: "image/png", bin: "application/octet-stream" };
/** Recorded network of a site: answers are fetched live once, then always served from disk. */
export const recording = (site) => {
  const dir = path.join(here, "data", site, "net"); fs.mkdirSync(dir, { recursive: true });
  const file = (key) => path.join(dir, crypto.createHash("sha1").update(key).digest("hex"));
  return {
    get: (key) => { const f = file(key); return fs.existsSync(f + ".json") ? { ...JSON.parse(fs.readFileSync(f + ".json")), body: fs.readFileSync(f) } : null; },
    put: (key, r) => { const f = file(key); fs.writeFileSync(f, r.body); fs.writeFileSync(f + ".json", JSON.stringify({ key, status: r.status, headers: r.headers })); },
  };
};
/** Fixes the clock's start and the random seed; logs copies, opened links and downloads instead of doing them. */
const pageSetup = (origin) => {
  const t0 = 1798000000000, real0 = performance.timeOrigin, D = Date;
  const now = () => t0 + (D.now() - real0);
  window.Date = class extends D { constructor(...a) { a.length ? super(...a) : super(now()); } static now() { return now(); } };
  let s = 42; Math.random = () => ((s = (s * 1103515245 + 12345) & 0x7fffffff) / 0x7fffffff);
  const log = (window.__log = []);
  if (navigator.clipboard) { navigator.clipboard.writeText = async (t) => { log.push("copy " + t); }; navigator.clipboard.write = async (i) => { log.push("copy item " + i.map((x) => x.types)); }; }
  document.execCommand = (c) => { log.push(`exec ${c} ${document.getSelection()}`); return true; };
  window.open = (u) => { log.push("open " + new URL(u, location)); return null; };
  const click = HTMLAnchorElement.prototype.click;
  HTMLAnchorElement.prototype.click = function () { this.hasAttribute("download") ? log.push("download " + this.download) : click.call(this); };
  const dispatch = EventTarget.prototype.dispatchEvent;
  HTMLAnchorElement.prototype.dispatchEvent = function (e) { return e.type === "click" && this.hasAttribute("download") ? !!log.push("download " + this.download) : dispatch.call(this, e); };
  window.addEventListener("click", (e) => {
    const a = e.composedPath().find((n) => n.tagName === "A" && n.href);
    if (!a || e.defaultPrevented) return;
    if (a.hasAttribute("download")) { e.preventDefault(); log.push("download " + a.download); }
    else if (a.target === "_blank" || !a.href.startsWith(origin)) { e.preventDefault(); log.push("open " + a.href); }
  });
  let last = performance.now();
  new MutationObserver(() => { last = performance.now(); }).observe(document, { subtree: true, childList: true, attributes: true, characterData: true });
  window.__quietMs = () => performance.now() - last;
};
/** Stops DevTools from keeping a copy of every downloaded file in the page's own process, where it would count as the site's memory.
 * Patches the session class, so it also covers the sessions Puppeteer opens for workers. */
const dropBodies = async (page) => {
  const limits = { maxTotalBufferSize: 1, maxResourceBufferSize: 1 }, proto = Object.getPrototypeOf(page._client()), send = proto.send;
  if (!proto.dropsBodies) { proto.dropsBodies = true; proto.send = function (method, params, options) { return send.call(this, method, method === "Network.enable" ? { ...params, ...limits } : params, options); }; }
  await page._client().send("Network.enable");
};
/** Opens `site` in `page`. version "original" serves the recorded site; any other name serves files of rewrites/NAME first.
 * Returns the API requests made, and those that the recording lacked (fetched live and then kept). */
export const openSite = async (page, site, version) => {
  const S = sites[site], origin = new URL(S.url).origin, rec = recording(site), own = version === "original" ? null : path.join(here, "rewrites", version);
  const st = { api: [], live: [], errors: new Set(), n_inflight: 0 };
  page.on("pageerror", (e) => st.errors.add(String(e).slice(0, 300)));
  await page.evaluateOnNewDocument(pageSetup, origin);
  await page.setRequestInterception(true);
  if (!process.env.KEEP_BODIES) await dropBodies(page);
  page.on("request", async (r) => {
    const url = r.url();
    if (/^(data|blob):/.test(url)) return r.continue();
    if (S.blocked.test(url)) return r.respond({ status: 200, headers: { "access-control-allow-origin": "*" }, contentType: "text/javascript", body: "" });
    if (r.isNavigationRequest() && r.frame() === page.mainFrame() && !url.startsWith(origin)) return r.abort();
    if (own && url.startsWith(origin)) {
      const p = r.isNavigationRequest() ? "index.html" : decodeURIComponent(new URL(url).pathname).slice(1), f = path.join(own, p);
      if (f.startsWith(own) && fs.existsSync(f) && fs.statSync(f).isFile()) return r.respond({ status: 200, contentType: types[p.split(".").pop()] ?? types.bin, body: fs.readFileSync(f) });
    }
    const key = S.key(r); if (S.api.test(url)) st.api.push(key);
    st.n_inflight++;
    try {
      let a = rec.get(key);
      if (!a) {
        st.live.push(key);
        const { host, "content-length": _, ...h } = r.headers();
        const l = await fetch(url, { method: r.method(), headers: h, body: r.postData(), signal: AbortSignal.timeout(20000) });
        a = { status: l.status, headers: Object.fromEntries([...l.headers].filter(([k]) => /^(content-type|access-control-.*)$/.test(k))), body: Buffer.from(await l.arrayBuffer()) };
        if (l.status < 500 && l.status !== 429) rec.put(key, a);
      }
      await r.respond({ status: a.status, headers: a.headers, body: a.body });
    } catch (e) { st.errors.add(`${key.slice(0, 200)}: ${e}`); await r.abort().catch(() => {}); }
    st.n_inflight--;
  });
  await page.goto(S.url, { waitUntil: "load" });
  return st;
};
/** Waits until nothing is loading and the DOM has not changed for 700 ms (at most 8 s). */
export const settle = async (page, st) => {
  await sleep(150);
  for (const t0 = Date.now(); Date.now() - t0 < 8000; await sleep(50)) if (!st.n_inflight && (await page.evaluate("window.__quietMs?.() ?? 0").catch(() => 0)) > 700) return;
};
