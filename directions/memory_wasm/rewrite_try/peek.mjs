/** Usage: node peek.mjs URL OUT_PNG -> requests, interactive elements and a screenshot, to design the harness for a site. */
import { launch, sleep } from "./mem.mjs";
const [url, out] = process.argv.slice(2);
const b = await launch(); const [p] = await b.pages();
p.on("request", (r) => { if (!["image", "font"].includes(r.resourceType())) console.log(r.resourceType(), r.method(), r.url().slice(0, 160), (r.postData() ?? "").slice(0, 300)); });
await p.goto(url, { waitUntil: "load" }); await sleep(5000);
console.log(await p.evaluate(() => { const c = {}; for (const e of document.querySelectorAll("a[href],button,input,select,textarea,[role=button],[tabindex]")) { const k = e.tagName + ":" + (e.type ?? ""); (c[k] ??= []).push((e.ariaLabel || e.title || e.innerText || e.placeholder || "").trim().slice(0, 25)); } return JSON.stringify(Object.fromEntries(Object.entries(c).map(([k, v]) => [k, [v.length, v.slice(0, 40)]])), null, 0) + "\n" + document.body.innerText.slice(0, 500) + "\nheight " + document.documentElement.scrollHeight; }));
await p.screenshot({ path: out }); await b.close();
