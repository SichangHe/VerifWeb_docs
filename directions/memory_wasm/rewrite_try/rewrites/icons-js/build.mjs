/** node build.mjs: turns the data inside the served wasm and bundles into data/ (run from this directory). */
import fs from "fs";
const S = new URL("../../data/icons/served/simpleicons.org/assets/", import.meta.url);
const out = new URL("data/", import.meta.url);
fs.mkdirSync(new URL("i18n/", out), { recursive: true });
const read = (f) => fs.readFileSync(new URL(fs.readdirSync(S).find((n) => f.test(n)), S), "utf8");
const cut = (src, from, to) => { const a = src.indexOf(from), b = src.indexOf(to, a); if (a < 0 || b < 0) throw Error("marker " + from); return src.slice(a, b); };

const { instance } = await WebAssembly.instantiate(fs.readFileSync(new URL(fs.readdirSync(S).find((n) => n.endsWith(".wasm")), S)));
const x = instance.exports;
const cat = JSON.parse(new TextDecoder().decode(new Uint8Array(x.memory.buffer, x.catalogOffset(), x.catalogLength())));
/* blob.bin: all paths and per-icon details; the page keeps it as a Blob (outside the renderer heap) and slices it. */
const parts = [], rows = cat.icons.map((i) => {
  const path = Buffer.from(i.path), detail = Buffer.from(JSON.stringify([i.source, i.guidelines ?? 0, i.license ?? 0]));
  parts.push(path, detail);
  const row = [i.title, i.slug, i.hex, path.length, detail.length];
  const lic = i.license?.type && i.license.type !== "custom" ? i.license.type : 0;
  if (i.aliases || lic) row.push(i.aliases ?? 0, lic);
  return row;
});
fs.writeFileSync(new URL("blob.bin", out), Buffer.concat(parts));
fs.writeFileSync(new URL("index.json", out), JSON.stringify({ version: cat.version, rows }));

const hooks = read(/^hooks-.*\.js$/);
const Pd = new Function(cut(hooks, "var cd={advertisement", "function Fd(") + ";return Pd")();
const ui = read(/^ui-.*\.js$/);
const enumSrc = cut(hooks, "Arabic=`ar`", "}(");
const i = Object.fromEntries([...enumSrc.matchAll(/(\w+)=`([\w-]+)`/g)].map((m) => [m[1], m[2]]));
const taStart = ui.indexOf("var Ta={[");
const taObj = (() => { let d = 0, k = ui.indexOf("{", taStart); for (let j = k; j < ui.length; j++) { if (ui[j] === "{") d++; else if (ui[j] === "}" && !--d) return ui.slice(k, j + 1); } })();
const globals = new Function("i", "return " + taObj)(i);
for (const [code, t] of Object.entries(Pd)) {
  const { preview, header, openGraph, ...rest } = t;
  fs.writeFileSync(new URL(`i18n/${code}.json`, out), JSON.stringify({ ...rest, retry: openGraph.retry, global: globals[code].global }));
}
const controls = read(/^controls-9.*\.js$/);
const z = cut(controls, "var Z=`<svg role", ",Aa=") ;
const icons = cut(controls, ",Aa=", "function ao(){");
const third = new Function(z + ";var Aa=" + icons.slice(4).replace(/;\s*$/, "") + ";return io")();
const menu = Object.fromEntries(Object.entries(third).map(([k, v]) => [k, v.map((e) => [e.name, e.url, e.authorName, e.icon.hex, e.icon.path])]));
fs.writeFileSync(new URL("third.json", out), JSON.stringify(menu));
fs.writeFileSync(new URL("languages.json", out), JSON.stringify(Object.entries(Pd).map(([k, v]) => [k, v.languageName])));
console.log(rows.length, Object.keys(Pd).length, third.extensions.length, third.libraries.length);
/* The domain endings that the Mastodon share box accepts. */
const floating = read(/^floatbuttons-.*\.js$/), from = floating.indexOf('`["aaa"');
fs.writeFileSync(new URL("tlds.json", out), floating.slice(from + 1, floating.indexOf("]`", from) + 1));
