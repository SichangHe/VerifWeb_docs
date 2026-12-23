/** Builds index.html and style.css (both git-ignored: they hold the site's content) from the served page in data/guardian/.
 * Run `node unpack.mjs guardian` first. The first build also needs a browser for capture.mjs, so: ./one.sh node rewrites/guardian-js/build.mjs
 * What it does: drops all scripts, the islands' JSON arguments, unused attributes and unused style rules; marks what app.js must bring
 * to life; adds as <template>s the markup that only the original's scripts create. */
import fs from "fs";
import path from "path";

const here = import.meta.dirname, data = path.join(here, "../../data/guardian");
const served = fs.readFileSync(path.join(data, "served/www.theguardian.com/international/index"), "utf8");
const clientFile = path.join(data, "client.json");
if (!fs.existsSync(clientFile) || process.argv.includes("--capture")) fs.writeFileSync(clientFile, JSON.stringify(await (await import("./capture.mjs")).capture()));
const client = JSON.parse(fs.readFileSync(clientFile));

/* ---- a small parser for well-formed served HTML; attribute values stay as written ---- */
const VOID = new Set("area base br col embed hr img input link meta source track wbr".split(" ")), RAW = new Set("script style textarea title noscript".split(" "));
const parse = (s) => {
  const root = { tag: "", children: [] }, stack = [root], token = /<!--[\s\S]*?-->|<![^>]*>|<\/([a-zA-Z][\w:-]*)\s*>|<([a-zA-Z][\w:-]*)((?:\s+[^\s"'>\/=]+(?:\s*=\s*(?:"[^"]*"|'[^']*'|[^\s"'>]+))?|\s*\/(?!>))*)\s*(\/?)>/g;
  let last = 0, m, unmatched = 0;
  const add = (n) => stack.at(-1).children.push(n);
  while ((m = token.exec(s))) {
    if (m.index > last) add({ raw: s.slice(last, m.index) });
    last = token.lastIndex;
    if (m[1]) {
      const i = stack.findLastIndex((n) => n.tag.toLowerCase() === m[1].toLowerCase());
      if (i > 0 && i === stack.length - 1) stack.pop(); else { unmatched++; add({ raw: m[0] }); }
    } else if (m[2]) {
      const attrs = new Map();
      for (const a of m[3].matchAll(/([^\s"'>\/=]+)(?:\s*=\s*("[^"]*"|'[^']*'|[^\s"'>]+))?/g)) attrs.set(a[1], a[2] === undefined ? null : /^["']/.test(a[2]) ? a[2].slice(1, -1) : a[2]);
      const node = { tag: m[2], attrs, children: [], selfClosed: !!m[4] };
      add(node);
      if (RAW.has(m[2].toLowerCase())) {
        const end = s.indexOf(`</${m[2]}>`, last);
        node.children.push({ raw: s.slice(last, end) }); last = token.lastIndex = end + m[2].length + 3;
      } else if (!VOID.has(m[2].toLowerCase()) && !m[4]) stack.push(node);
    } else add({ raw: m[0] });
  }
  add({ raw: s.slice(last) });
  if (unmatched || stack.length > 1) console.warn(`parser: ${unmatched} unmatched end tags, ${stack.length - 1} unclosed elements`);
  return root;
};
const write = (n) => {
  if (n.raw !== undefined) return n.raw;
  if (!n.tag) return n.children.map(write).join("");
  const attrs = [...n.attrs].map(([k, v]) => (v === null || v === "" ? ` ${k}` : ` ${k}="${v.replaceAll('"', "&quot;")}"`)).join("");
  if (n.selfClosed) return `<${n.tag}${attrs}/>`;
  return `<${n.tag}${attrs}>` + (VOID.has(n.tag.toLowerCase()) ? "" : n.children.map(write).join("") + `</${n.tag}>`);
};
const decode = (s) => s.replace(/&(quot|#x27|#39|lt|gt|amp);/g, (_, e) => ({ quot: '"', "#x27": "'", "#39": "'", lt: "<", gt: ">", amp: "&" })[e]);
const all = function* (n) { if (n.tag !== undefined) { yield n; for (const c of n.children) yield* all(c); } };
const text = (n) => (n.raw !== undefined ? (n.raw.startsWith("<!") ? "" : n.raw) : n.children.map(text).join(""));

const doc = parse(served);
const find = (f) => { for (const n of all(doc)) if (n.tag && f(n)) return n; throw new Error("build: not found: " + f); };
const cls = (n) => n.attrs?.get("class")?.split(/\s+/) ?? [];
const byName = {}, island = (name) => byName[name] ?? find(() => false);

/* ---- head, scripts and styles ---- */
const styles = [];
const strip = (node) => {
  node.children = node.children.filter((c) => {
    if (c.raw !== undefined) return true;
    const tag = c.tag.toLowerCase();
    if (tag === "style") { styles.push(text(c)); return false; }
    if (tag === "script" || tag === "noscript") return false;
    if (tag === "link" && /^(preconnect|dns-prefetch|prefetch|modulepreload)$/.test(c.attrs.get("rel"))) return false;
    if (tag === "link" && c.attrs.get("rel") === "preload" && c.attrs.get("as") !== "font") return false;
    strip(c); return true;
  });
};
strip(doc);

/* ---- islands: what app.js has to do for each ---- */
const kinds = { ScrollableHighlights: "highlights", SlideshowCarousel: "slideshow", ScrollableSmall: "small", ScrollableMedium: "medium", ScrollableFeature: "medium", SelfHostedVideo: "video", YoutubeBlockComponent: "youtube", FooterReaderRevenueLinks: "support", RelativeTime: "", CardCommentCount: "" };
const unknown = new Set();
let discussion = "";
for (const n of all(doc)) {
  if (n.tag !== "gu-island") continue;
  const name = n.attrs.get("name"), props = JSON.parse(decode(n.attrs.get("props") ?? "{}"));
  byName[name] = n;
  discussion ||= props.discussionApiUrl ?? "";
  for (const k of ["props", "name", "priority", "deferUntil", "rootMargin"]) n.attrs.delete(k);
  if (!(name in kinds)) continue;
  n.attrs.set("data-i", kinds[name]);
  if (name === "SelfHostedVideo") {
    if (!["Loop", "Cinemagraph"].includes(props.videoStyle)) unknown.add("video style " + props.videoStyle);
    n.attrs.set("data-v", JSON.stringify({ id: props.uniqueId, style: props.videoStyle, audio: props.sources.some((s) => s.hasAudio), poster: props.posterImage, posterRatio: props.posterImageAspectRatio, sources: props.sources.map((s) => [s.src, s.mimeType, s.width]) }).replaceAll("&", "&amp;").replaceAll('"', "&quot;"));
  }
}
if (unknown.size) console.warn("app.js does not handle:", [...unknown].join(", "));

/* ---- comment counts: a long and a short number per card ---- */
for (const n of all(doc)) if (n.tag === "div" && n.children.length === 1 && n.children[0].raw === "…") n.attrs.set("data-n", n.attrs.get("aria-hidden") === "true" ? "short" : "long");

/* ---- differences between the served and the hydrated page ---- */
const fragment = (html) => parse(html).children;
const template = (id, nodes) => ({ tag: "template", attrs: new Map([["id", "t-" + id]]), children: nodes });
// top bar: the wrapper of the sign-in link is hidden until hydration
const signin = fragment(client.signin.link)[0];
const topbar = [...all(island("TopBar"))].filter((n) => n.tag === "div" && n.attrs.get("style") === "padding-right:0").at(-1);
topbar.attrs.set("data-signin", client.signin.wrapper);
// the edition banner is re-rendered with a non-breaking space
const banner = [...all(island("EditionSwitcherBanner"))].find((n) => n.tag === "p");
for (const c of banner.children) if (c.raw === " homepage ") c.raw = " homepage&nbsp;";

/* ---- attributes nothing reads: analytics names and the like ---- */
for (const n of all(doc)) {
  if (!n.attrs) continue;
  for (const [k, v] of n.attrs) {
    if (k === "data-link-name" && !v?.startsWith("external")) n.attrs.delete(k);
    if (/^data-(format-.*|chromatic|testid|component-id|rendering-page|heatphan-type|ignore|size|atom-id|video-id|video-unique-id|is-sticky|print-layout|layout|src-focus-disabled|did-prerender|refresh|container-level|ad-slot|name)$/.test(k)) n.attrs.delete(k);
    if (k === "data-component" && v !== "edition-switcher-banner") n.attrs.delete(k);
  }
}
const templates = [
  template("signin", [signin]),
  template("edition", fragment(client.edition.html)),
  template("hl-prev", fragment(client.highlightsPrev)),
  template("mute", fragment(client.mute)),
  template("unmute", fragment(client.unmute)),
  template("play", fragment(client.playButton ?? "")),
  template("yt-wait", fragment(client.youtube.html)),
  template("footer-support", fragment(client.footerSupport)),
];
for (const t of templates) for (const n of all(t)) if (n.attrs) for (const k of [...n.attrs.keys()]) if (/^data-(link-name|testid|chromatic|component)$/.test(k)) n.attrs.delete(k);

/* ---- assemble ---- */
const body = find((n) => n.tag === "body"), head = find((n) => n.tag === "head");
const dataJson = { discussion, dots: client.dots, edition: { openButton: client.edition.openButton, openPanel: client.edition.openPanel } };
body.children.push(...templates,
  { tag: "script", attrs: new Map([["type", "application/json"], ["id", "data"]]), children: [{ raw: JSON.stringify(dataJson) }] },
  { tag: "script", attrs: new Map([["src", "/app.js"], ["defer", null]]), children: [] });
head.children.push({ tag: "link", attrs: new Map([["rel", "stylesheet"], ["href", "/style.css"]]), children: [] });

/* ---- style rules: keep what some element can match ---- */
const used = new Set(["src-focus-disabled", "nav-is-open", "hidden", ...client.dots, client.edition.openButton, client.edition.openPanel, client.signin.wrapper].flatMap((c) => c.split(/\s+/)));
for (const n of all(doc)) for (const c of cls(n)) used.add(c);
/** Splits CSS into [prelude, block] pairs; `block` is null for statements like @import. */
const rules = (css) => {
  const out = [];
  let depth = 0, paren = 0, start = 0, open = 0, quote = "";
  for (let i = 0; i < css.length; i++) {
    const c = css[i];
    if (quote) { if (c === "\\") i++; else if (c === quote) quote = ""; continue; }
    if (c === '"' || c === "'") quote = c;
    else if (c === "/" && css[i + 1] === "*") { const end = css.indexOf("*/", i + 2); css = css.slice(0, i) + css.slice(end + 2); i--; }
    else if (c === "\\") i++;
    else if (c === "(") paren++;
    else if (c === ")") paren--;
    else if (paren) continue; // e.g. the ";" in "@supports (display:flex;gap:1em)"
    else if (c === "{") { if (!depth++) open = i; }
    else if (c === "}") { if (!--depth) { out.push([css.slice(start, open).trim(), css.slice(open + 1, i)]); start = i + 1; } }
    else if (c === ";" && !depth) { out.push([css.slice(start, i).trim(), null]); start = i + 1; }
  }
  return out;
};
const selectors = (s) => {
  const out = [];
  let depth = 0, start = 0;
  for (let i = 0; i < s.length; i++) { if (s[i] === "(" || s[i] === "[") depth++; else if (s[i] === ")" || s[i] === "]") depth--; else if (s[i] === "," && !depth) { out.push(s.slice(start, i)); start = i + 1; } }
  return [...out, s.slice(start)];
};
/** Classes a selector cannot match without; those inside (...) or [...] are ignored. */
const needed = (sel) => {
  let bare = sel.replace(/\[[^\]]*\]/g, "");
  for (let prev; prev !== bare; ) { prev = bare; bare = bare.replace(/\([^()]*\)/g, ""); }
  return [...bare.matchAll(/\.((?:\\.|[\w-])+)/g)].map((m) => m[1].replaceAll("\\", ""));
};
const prune = (css, keep) => rules(css).map(([prelude, block]) => {
  if (block === null) return prelude + ";";
  if (/^@(media|supports)/.test(prelude)) { const inner = prune(block, keep); return inner && `${prelude}{${inner}}`; }
  if (prelude.startsWith("@")) return `${prelude}{${block}}`;
  return selectors(prelude).some((s) => keep(needed(s))) ? `${prelude}{${block.trim()}}` : "";
}).join("");
const own = styles.join("\n"), inServed = new Set();
for (const m of own.matchAll(/\.(dcr-[a-z0-9]+)/g)) inServed.add(m[1]);
const extra = new Set([...used].filter((c) => /^dcr-/.test(c) && !inServed.has(c)));
let style = prune(own, (need) => need.every((c) => used.has(c))) + prune(client.css.join("\n"), (need) => need.some((c) => extra.has(c)) && need.every((c) => used.has(c)));
/* ---- custom properties that no var() reads ---- */
const app = fs.readFileSync(path.join(here, "app.js"), "utf8");
for (;;) {
  const read = new Set([...(style + write(doc) + app).matchAll(/var\(\s*(--[\w-]+)/g)].map((m) => m[1]));
  const smaller = style.replace(/([{;])\s*(--[\w-]+)\s*:((?:[^;{}()"']|\([^()]*(?:\([^()]*\)[^()]*)*\)|"[^"]*"|'[^']*')*)(;|(?=\}))/g, (whole, before, name) => (read.has(name) ? whole : before));
  if (smaller.length === style.length) break;
  style = smaller;
}

fs.writeFileSync(path.join(here, "index.html"), write(doc));
fs.writeFileSync(path.join(here, "style.css"), style);
console.log(`index.html ${write(doc).length} style.css ${style.length} (served: page ${served.length}, styles ${own.length}); classes only the client uses: ${[...extra].join(" ")}`);
