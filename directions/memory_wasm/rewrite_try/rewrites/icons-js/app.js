import { $, h, svg, shape, copyText } from "./dom.js";
import { popup, open, place, tabbables } from "./popups.js";
import { search, searchKeys, normalize } from "./search.js";

const SITE = "https://simpleicons.org";
const read = (k, d) => { try { const v = localStorage.getItem(k); return v === null ? d : JSON.parse(v); } catch { return d; } };
const state = { lang: read("languageCode", "en"), colorTheme: read("colorTheme", "auto"), zoom: 100, contrast: "contrast", icons: [], results: null, error: null };
const languages = await (await fetch("/data/languages.json")).json();
let T; // the current language's strings
const loadStrings = async () => { const l = languages.some(([k]) => k === state.lang) ? state.lang : "en"; T = await (await fetch(`/data/i18n/${l}.json`)).json(); T.code = l; };
await loadStrings();
const fmt = (s, arg) => s.replace(/\{[^}]*\}/, arg);
const dark = matchMedia("(prefers-color-scheme: dark)"), moreContrast = matchMedia("(prefers-contrast: more)");
const theme = () => state.colorTheme === "auto" ? (dark.matches ? "dark" : "light") : state.colorTheme;
const iconFg = () => (theme() === "dark" ? "#eee" : "#111");
const colorVar = (name) => `var(--si-${name}${theme() === "dark" ? "-dark" : ""})`;
const mobile = () => innerWidth < 435;

/* ---------- colors ---------- */
const rgb = (hex) => [0, 2, 4].map((i) => parseInt(hex.slice(i, i + 2), 16));
const luminance = (c) => { const [r, g, b] = c.map((v) => v / 255).map((v) => (v <= 0.03928 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4)); return 0.2126 * r + 0.7152 * g + 0.0722 * b; };
const textOn = (icon) => (luminance(rgb(icon.hex)) < 0.4 ? "#fff" : "#333");
function fill(icon, th) {
  const color = `#${icon.hex}`;
  if (state.contrast !== "contrast") return color;
  const bg = luminance(th === "dark" ? [20, 20, 20] : [255, 255, 255]), need = th === "dark" || moreContrast.matches ? 3 : 1.4;
  const ratio = (a) => (Math.max(a, bg) + 0.05) / (Math.min(a, bg) + 0.05);
  const c = rgb(icon.hex);
  if (ratio(luminance(c)) >= need) return color;
  const to = th === "dark" ? 255 : 0, mix = (t) => c.map((v) => Math.round(v + ((to - v) * t) / 255));
  let lo = 1, hi = 255;
  while (lo < hi) { const mid = (lo + hi) >> 1; ratio(luminance(mix(mid))) >= need ? (hi = mid) : (lo = mid + 1); }
  return "#" + mix(lo).map((v) => v.toString(16).padStart(2, "0").toUpperCase()).join("");
}

/* ---------- data ---------- */
let version = "", blob, keys;
const slice = (from, len) => blob.slice(from, from + len).text();
const pathOf = (icon) => (icon.path ??= slice(icon.at, icon.pathLen));
const detailOf = async (icon) => { const [source, guidelines, license] = JSON.parse(await slice(icon.at + icon.pathLen, icon.detailLen)); return { source, guidelines, license }; };
async function load() {
  const status = $("#catalog-loading-status");
  const progress = h("progress", { "aria-label": T.catalog.loading, class: "h-1 w-48 accent-sky-500", max: 100, value: 0 });
  status.append(h("div", { class: "flex flex-col items-center gap-2" }, progress));
  const percent = h("span", { "aria-hidden": "true", class: "tabular-nums" }), format = new Intl.NumberFormat(T.code, { style: "percent" });
  status.firstChild.prepend(h("div", { class: "flex items-baseline gap-2 text-sm" }, h("span", { role: "status" }, T.catalog.loading), percent));
  const show = (n) => { progress.value = n; percent.textContent = format.format(n / 100); };
  show(0);
  /* XHR reports progress while the bytes go straight into a blob, outside the page's memory. */
  const download = (file, type) => new Promise((resolve, reject) => {
    const x = new XMLHttpRequest();
    x.open("GET", `/data/${file}`);
    x.responseType = type;
    if (type === "blob") x.onprogress = (e) => show(Math.min(100, Math.floor((e.loaded / (e.total || 4846240)) * 100)));
    x.onload = () => (x.status === 200 ? resolve(x.response) : reject(Error(file)));
    x.onerror = reject;
    x.send();
  });
  try {
    const [index, data] = await Promise.all([download("index.json", "json"), download("blob.bin", "blob")]);
    blob = data; version = index.version;
    let at = 0;
    state.icons = index.rows.map((row, i) => { const [title, slug, hex, pathLen, detailLen, aliases] = row; const icon = { title, slug, hex, pathLen, detailLen, aliases, at }; at += pathLen + detailLen; return icon; });
    keys = () => (keys.all ??= index.rows.map((r) => searchKeys(r).map(normalize)));
    state.error = null;
  } catch { state.error = "Could not load the icon list. Please try again."; }
  status.replaceChildren();
  route();
}

/* ---------- address ---------- */
const params = () => new URLSearchParams(location.search);
function navigate(set, replace) {
  const p = params();
  set(p);
  const q = p.toString(), url = location.pathname + (q ? `?${q}` : "");
  history[replace ? "replaceState" : "pushState"]({ usr: null, idx: (history.state?.idx ?? 0) + (replace ? 0 : 1) }, "", url);
  route();
}
const setQuery = (v) => navigate((p) => (v ? p.set("q", v) : p.delete("q")), true);
const select = (icon) => navigate((p) => (icon ? p.set("slug", icon.slug) : p.delete("slug")));
let lastQuery = null;
function route() {
  const q = params().get("q") ?? "";
  if (input.value !== q) input.value = q;
  renderSearchExtras();
  if (state.icons.length && q !== lastQuery) {
    lastQuery = q;
    state.results = q.trim() ? search(keys(), q).map((i) => state.icons[i]) : state.icons;
  }
  renderMain();
  renderDialog();
}
addEventListener("popstate", () => (location.pathname === "/" ? route() : location.reload()));

/* ---------- header ---------- */
const input = h("input", { "aria-label": "", placeholder: "", value: "" });
input.addEventListener("input", () => setQuery(input.value));
let searchFocused = false, clearButton, shortcut;
const searchBox = h("div", { class: "ui-search" }, input);
function renderSearchExtras() {
  if (input.value && !clearButton) { clearButton = h("button", { class: "ui-search-clear", type: "button", onclick: () => { setQuery(""); input.focus(); } }, svg("clear")); input.after(clearButton); }
  if (!input.value && clearButton) { clearButton.remove(); clearButton = null; }
  clearButton?.setAttribute("aria-label", T.global.clearSearch);
  const want = !searchFocused && !mobile();
  if (want && !shortcut) { shortcut = h("span", { class: "ui-search-shortcut", dir: "ltr" }, `${navigator.platform.includes("Mac") ? "⌘" : "CTRL + "}K`); searchBox.append(shortcut); }
  if (!want && shortcut) { shortcut.remove(); shortcut = null; }
}
const menuEl = (cls, ...kids) => h("div", { class: `ui-menu${cls}`, role: "menu", tabindex: -1, "data-ui-overlay": "menu", "data-ui-theme": theme() }, ...kids);
/** {label, icon, extra, href, run} */
function item(o, close) {
  const el = h(o.href ? "a" : "div", { role: "menuitem", tabindex: -1, class: "ui-menu-item", href: o.href, target: o.href && !o.local ? "_blank" : null, rel: o.href && !o.local ? "noopener noreferrer" : null },
    o.icon, h("span", { class: "ui-menu-text" }, o.label), o.extra ? h("span", { class: "ui-menu-extra" }, o.extra) : null);
  el.addEventListener("click", (e) => {
    if (o.local) { if (e.button || e.metaKey || e.ctrlKey || e.shiftKey || e.altKey) return; e.preventDefault(); close(); o.local(); }
    else if (!o.href) { close(); o.run(); }
  });
  return el;
}
/** The other tools are not rewritten: reload at their address, where index.html runs the original. */
const leaveTo = (path) => () => { history.pushState({ usr: { gallerySearch: location.search }, idx: (history.state?.idx ?? 0) + 1 }, "", path); location.reload(); };
const trigger = (props, ...kids) => h("button", { type: "button", tabindex: 0, "aria-haspopup": "menu", "aria-expanded": "false", ...props }, ...kids);
const external = (label, inner) => h("span", { class: "inline-flex items-center gap-0.5" }, label, inner);
function logoMenu(close) {
  const tools = [["mCdn", "Simple Icons CDN", "/cdn"], ["mPreview", "Simple Icons Previewer", "/preview"], ["m3d", "Simple Icons 3D", "/3d"], ["mOg", "Simple Icons OG", "/og"]];
  const links = [["mStandard", "Simple Icons Standard", "https://standard.simpleicons.org"], ["mSkills", "Simple Icons Skills", "https://github.com/simple-icons/skills"], ["mSingle", "Singlepath Converter", "https://litomore.github.io/singlepath/"]];
  return menuEl("", ...tools.map(([i, l, p]) => item({ icon: svg(i), label: h("span", {}, l), href: p, local: leaveTo(p) }, close)),
    ...links.map(([i, l, href]) => item({ icon: svg(i), label: external(l, svg("arrow")), href }, close)));
}
let third;
function thirdMenu(close) {
  return menuEl(" third-party-menu", ...["extensions", "libraries"].map((group) => h("div", { role: "group" }, h("div", { "aria-hidden": "true", class: "ui-menu-label" }, T.thirdParties[group]),
    third[group].map(([name, href, author, hex, d]) => item({ icon: shape([d], { "aria-hidden": "true", fill: fill({ hex }, theme()), viewBox: "0 0 24 24" }), label: name, extra: mobile() ? null : author, href }, close)))));
}
const languageMenu = (close) => menuEl("", ...languages.map(([code, name]) => item({ label: h("span", { dir: "auto" }, name), extra: T.code === code ? svg("check", { width: 16, height: 16 }) : null, run: () => setLanguage(code) }, close)));
const githubMenu = (close) => menuEl("",
  item({ icon: svg("srcLib"), label: T.controls.iconLibrarySource, href: "https://github.com/simple-icons/simple-icons" }, close),
  item({ icon: svg("srcCdn"), label: T.controls.cdnSource, href: "https://github.com/LitoMore/simple-icons-cdn" }, close),
  item({ icon: svg("world", { "aria-hidden": "true" }), label: T.controls.websiteSource, href: "https://github.com/simple-icons/simpleicons.org" }, close));

/* ---------- settings ---------- */
const hidden = "clip-path:inset(50%);overflow:hidden;white-space:nowrap;border:0;padding:0;width:1px;height:1px;margin:0;position:fixed;top:0;left:0";
const isDefault = () => state.zoom === 100 && state.contrast === "contrast";
function segmented(label, options, current, choose) {
  const group = h("div", { role: "radiogroup", "aria-label": label, class: "ui-segmented" });
  const spans = options.map(([value, content]) => h("span", { role: "radio", class: "ui-segment", onclick: () => pick(value) }, content));
  const radios = options.map(([value]) => h("input", { tabindex: -1, "aria-hidden": "true", type: "radio", value, style: hidden }));
  const paint = (v) => spans.forEach((s, i) => { const on = options[i][0] === v; s.toggleAttribute("data-checked", on); s.setAttribute("aria-checked", on); s.tabIndex = on ? 0 : -1; radios[i].checked = on; });
  const pick = (v) => { current = v; paint(v); choose(v); };
  group.addEventListener("keydown", (e) => {
    const d = { ArrowRight: 1, ArrowDown: 1, ArrowLeft: -1, ArrowUp: -1 }[e.key];
    if (!d && e.key !== " " && e.key !== "Enter") return;
    e.preventDefault();
    const i = spans.indexOf(document.activeElement), next = (i + (d ?? 0) + spans.length) % spans.length;
    if (i < 0) return;
    pick(options[next][0]); spans[next].focus();
  });
  spans.forEach((s, i) => group.append(s, radios[i]));
  paint(current);
  group.paint = (v) => { current = v; paint(v); };
  return group;
}
function slider(changed) {
  const range = h("input", { "aria-label": T.settings.zoom, "aria-orientation": "horizontal", max: 200, min: 100, step: 25, type: "range", style: hidden.replace("width:1px;height:1px", "width:100%;height:100%") });
  const indicator = h("div", { class: "ui-slider-indicator", style: "position:relative;height:inherit;inset-inline-start:0" });
  const thumb = h("div", { class: "ui-slider-thumb", style: "position:absolute;top:50%;translate:-50% -50%;z-index:1" }, range);
  const control = h("div", { class: "ui-slider-control" }, h("div", { class: "ui-slider-track", style: "position:relative" }, indicator, thumb));
  const paint = () => { range.value = state.zoom; range.setAttribute("aria-valuenow", state.zoom); indicator.style.width = `${state.zoom - 100}%`; thumb.style.insetInlineStart = `${state.zoom - 100}%`; };
  const set = (v) => { state.zoom = Math.max(100, Math.min(200, 100 + Math.round((v - 100) / 25) * 25)); paint(); changed(); };
  const at = (e) => { const r = control.getBoundingClientRect(), f = (e.clientX - r.left) / r.width; set(100 + (document.documentElement.dir === "rtl" ? 1 - f : f) * 100); };
  control.addEventListener("pointerdown", (e) => { e.preventDefault(); control.setPointerCapture(e.pointerId); at(e); range.focus(); });
  control.addEventListener("pointermove", (e) => { if (control.hasPointerCapture(e.pointerId)) at(e); });
  range.addEventListener("input", () => set(+range.value));
  paint();
  const el = h("div", { class: "ui-slider", role: "group" }, control);
  el.paint = paint;
  return el;
}
function tooltip(child, text) {
  const span = h("span", { class: "ui-tooltip-trigger", tabindex: 0 }, child);
  popup(span, { kind: "tooltip", side: "top", offset: 6, build: () => h("div", { class: "ui-tooltip", "data-ui-theme": theme(), tabindex: -1 }, typeof text === "function" ? text() : text) });
  return span;
}
function settingsPanel() {
  let range, zoomRow, contrast;
  const reset = h("button", { "aria-busy": "false", class: "ui-button ", "data-block": "false", "data-variant": "default", type: "button" }, T.settings.reset);
  const changed = () => { reset.disabled = isDefault(); renderSettingsDot(); renderMain(); renderDialog(); };
  if (!mobile()) { range = slider(changed); zoomRow = h("div", { class: "flex items-center justify-center gap-2.5" }, svg("zoomOut", { stroke: iconFg() }), range, svg("zoomIn", { stroke: iconFg() })); }
  const option = (label, tip) => h("div", { class: "flex items-center justify-center gap-1.25" }, label, tooltip(svg("help"), tip));
  const themes = segmented(`${T.settings.themeAuto} / ${T.settings.themeLight} / ${T.settings.themeDark}`, [["auto", T.settings.themeAuto], ["light", T.settings.themeLight], ["dark", T.settings.themeDark]], state.colorTheme, setTheme);
  contrast = segmented(`${T.settings.contrast} / ${T.settings.actual}`, [["contrast", option(T.settings.contrast, T.settings.contrastTooltip)], ["actual", option(T.settings.actual, T.settings.actualTooltip)]], state.contrast, (v) => { state.contrast = v; changed(); });
  reset.addEventListener("click", () => { state.zoom = 100; state.contrast = "contrast"; range?.paint(); contrast.paint("contrast"); changed(); });
  reset.disabled = isDefault();
  return h("div", { class: "ui-popover", role: "dialog", tabindex: -1, "aria-label": T.global.settings, "data-ui-overlay": "popover", "data-ui-theme": theme() },
    h("div", { class: "flex flex-col gap-2.5" }, zoomRow, themes, contrast, reset));
}
let settingsButton, header, headerFlags = "";
function renderSettingsDot() {
  if (!settingsButton) return;
  $(".ui-settings-dot", settingsButton)?.remove();
  if (!isDefault()) settingsButton.append(h("span", { class: "ui-settings-dot" }));
}
function renderHeader() {
  for (const p of [...open]) if (header?.contains(p.trigger) && p.o.kind === "tooltip") p.close();
  const color = `color:${iconFg()}`;
  input.setAttribute("aria-label", T.search.searchByBrand); input.placeholder = T.search.searchByBrand;
  const logo = trigger({ "aria-busy": "false", "aria-label": "Simple Icons", class: "flex cursor-pointer items-center justify-center" }, svg("logo", { fill: iconFg() }), svg("caret"));
  settingsButton = trigger({ "aria-label": T.global.settings, class: "ui-settings-trigger control", "aria-haspopup": "dialog" }, svg("settings", { style: color }));
  const lang = trigger({ "aria-label": T.settings.language, class: "control", title: T.settings.language, style: color }, svg("language"));
  const parts = `${T.thirdParties.extensions} / ${T.thirdParties.libraries}`;
  const puzzle = trigger({ "aria-label": parts, class: "control" }, svg("puzzle", { style: color }));
  const legal = tooltip(h("a", { class: "control", href: "https://github.com/simple-icons/simple-icons/blob/develop/DISCLAIMER.md", rel: "noopener noreferrer", target: "_blank" }, svg("scale", { style: color })), () => T.controls.legalDisclaimer);
  popup(logo, { kind: "menu", align: "start", build: logoMenu });
  popup(settingsButton, { kind: "popover", align: "end", offset: 8, build: settingsPanel });
  popup(lang, { kind: "menu", align: "end", build: languageMenu });
  popup(puzzle, { kind: "menu", align: "end", build: thirdMenu });
  const controls = [settingsButton, lang, puzzle, legal];
  let right;
  if (mobile()) right = h("div", { class: "flex justify-center" }, controls);
  else {
    const cls = "box-content! block h-6 w-6 shrink-0 cursor-pointer rounded-md p-1.25 hover:bg-black/6", light = theme() === "light";
    const git = trigger({ "aria-label": "GitHub", class: cls }, svg("github", { fill: light ? "#181717" : iconFg() }));
    popup(git, { kind: "menu", align: "end", build: githubMenu });
    right = h("div", { class: "flex items-center" }, h("div", { class: "flex justify-center" }, controls), h("span", { "aria-hidden": "true", class: "ui-divider" }),
      h("div", { class: "flex" }, git, h("a", { "aria-label": "Discord", class: cls, href: "https://discord.gg/vUXFa7t5xJ", rel: "noopener noreferrer", target: "_blank" }, svg("discord", { fill: light ? "#5865F2" : iconFg() }))));
  }
  const row = h("div", { class: "flex items-center justify-center gap-1.25", style: `background:var(--si-header-bg${theme() === "dark" ? "-dark" : ""});padding:10px` }, logo, searchBox, right);
  const keep = document.activeElement === input;
  header.replaceChildren(row);
  if (keep) input.focus();
  headerFlags = `${mobile()}`;
  renderSettingsDot();
  renderSearchExtras();
}

/* ---------- gallery ---------- */
const layout = () => {
  const width = innerWidth - 20 + 5, card = mobile() ? (width * 33.3) / 100 - 5 : state.zoom;
  return { card, cols: Math.floor(width / (card + 5)), margin: Math.floor((width % (card + 5)) / 2) + 10 };
};
const main = h("main");
let gallery, empty, L, cardsKey = "";
const AD_AFTER = 5000;
const ad = { state: "loading", timer: 0 };
function renderAd() {
  const el = gallery.ad;
  el.setAttribute("aria-label", T.advertisement.label);
  el.style.backgroundColor = colorVar("card-bg"); el.style.color = colorVar("card-fg");
  const a = T.advertisement;
  el.lastChild.style.backgroundColor = colorVar("card-bg");
  el.lastChild.replaceChildren(h("span", { class: "text-sm font-medium" }, ad.state === "loading" ? a.loading : a.unavailable),
    ...(ad.state === "loading" ? [] : [h("span", { class: "text-xs leading-4 opacity-70" }, a.description)]), h("span", { class: "text-xs leading-4 opacity-60" }, a.support));
}
function card(icon) {
  const th = theme(), light = th === "light", color = `#${icon.hex}`, edge = light ? color : colorVar("gallery-fg"), line = `${light ? 2 : 1}px solid ${edge}`;
  const path = document.createElementNS("http://www.w3.org/2000/svg", "path");
  if (typeof icon.d === "string") path.setAttribute("d", icon.d);
  else pathOf(icon).then((d) => path.setAttribute("d", d));
  const image = shape([], { "aria-hidden": "true", class: "icon-image", fill: fill(icon, th), viewBox: "0 0 24 24" });
  image.append(path);
  const el = h("button", { "aria-label": icon.title, class: "icon", type: "button", onclick: () => select(icon) }, image,
    h("span", { class: "icon-title", dir: "auto" }, icon.title), h("span", { class: "icon-color", dir: "ltr" }, color));
  Object.assign(el.style, { width: `${L.card}px`, height: `${L.card}px`, borderTop: line, borderLeft: line, borderRight: line, borderBottom: light ? "0" : line });
  Object.assign(el.lastChild.style, { backgroundColor: color, color: textOn(icon), borderTop: light ? "" : `1px dashed ${edge}` });
  el.icon = icon;
  return el;
}
/** Fills `box` with cards for `icons`, keeping the elements (and so the focus) of icons already there. */
function fillRow(box, icons, tail) {
  const have = new Map([...box.children].filter((c) => c.icon).map((c) => [c.icon, c]));
  const want = icons.map((i) => have.get(i) ?? card(i));
  if (tail) want.push(tail);
  for (const [k, el] of have) if (!want.includes(el)) el.remove();
  want.forEach((el, i) => { if (box.children[i] !== el) box.insertBefore(el, box.children[i] ?? null); });
}
function buildGallery() {
  const first = h("div", { class: "grid gap-1.25 pt-2.5 pb-1.25" }), body = h("div", { style: "position:relative" }, first);
  const el = h("div", { class: "gallery-scroller" }, body);
  el.addEventListener("scroll", () => renderRows());
  const adEl = h("aside", { class: "relative flex items-center justify-center overflow-hidden rounded text-center" }, h("div", { class: "sponsor-content w-full", dir: "auto" }),
    h("div", { class: "absolute inset-0 flex flex-col items-center justify-center gap-2 rounded border border-dashed border-current/20 p-3", role: "status" }));
  gallery = Object.assign(el, { body, first, ad: adEl, rows: new Map() });
}
function renderRows() {
  const icons = state.results;
  if (!gallery || !icons?.length) return;
  const { cols, card: size, margin } = L, g = size + 5, adFits = 2 <= cols, p = adFits ? 2 * (cols - 2) : 0;
  const count = Math.ceil(Math.max(0, icons.length - p) / cols), start = adFits ? 2 * g + 10 : 10;
  gallery.body.style.height = `${start + count * g + 10}px`;
  const { first, ad: adEl, rows } = gallery;
  first.hidden = !adFits;
  if (adFits) {
    first.style.gridTemplateColumns = `repeat(${cols}, ${size}px)`;
    first.style.gridTemplateRows = `repeat(2, ${size}px)`;
    adEl.style.gridArea = `1 / ${cols - 1} / span 2 / span 2`;
    fillRow(first, icons.slice(0, p), adEl);
  }
  const top = gallery.scrollTop, bottom = top + gallery.clientHeight;
  let from = Math.max(0, Math.floor((top - start) / g)), to = Math.max(from, Math.min(count - 1, Math.ceil((bottom - start) / g) - 1));
  from = Math.max(0, from - 2); to = Math.min(count - 1, to + 2);
  const want = [];
  for (let i = from; i <= to; i++) {
    const n = p + i * cols, key = icons[n].slug;
    let row = rows.get(key);
    if (!row) rows.set(key, (row = h("div", { class: "absolute top-0 left-0 grid gap-1.25 pb-1.25" })));
    row.dataset.index = i;
    Object.assign(row.style, { gridTemplateColumns: `repeat(${cols}, ${size}px)`, height: `${g}px`, transform: `translateY(${start + i * g}px)` });
    fillRow(row, icons.slice(n, n + cols));
    want.push(row);
  }
  for (const [k, row] of rows) if (!want.includes(row)) { row.remove(); rows.delete(k); }
  let prev = first;
  for (const row of want) { if (prev.nextSibling !== row) gallery.body.insertBefore(row, prev.nextSibling); prev = row; }
  const slug = params().get("slug");
  for (const c of gallery.body.querySelectorAll(".icon")) c.style.transform = c.icon.slug === slug ? "translateY(-2px)" : "";
}
const link = (text, href, cls = "ui-link") => h("a", { class: cls, href, rel: "noopener noreferrer", target: "_blank" }, text);
/** "Text {label|url} more" -> text nodes and links */
const rich = (s) => s.split(/(\{[^}]*\})/).filter(Boolean).map((part) => (part[0] === "{" ? link(...part.slice(1, -1).split("|")) : part));
function footer() {
  const color = `color:${colorVar("empty-fg")}`, f = T.footer;
  const inbox = shape(["M4 6a2 2 0 0 1 2 -2h12a2 2 0 0 1 2 2v12a2 2 0 0 1 -2 2h-12a2 2 0 0 1 -2 -2l0 -12", "M4 13h3l3 3h4l3 -3h3"],
    { width: 48, height: 48, viewBox: "0 0 24 24", fill: "none", stroke: "currentColor", "stroke-width": 1, "stroke-linecap": "round", "stroke-linejoin": "round", "aria-hidden": "true" });
  const pair = (strong, text, template) => h("div", { class: "flex flex-col items-center justify-center" }, h("strong", { style: color }, strong), link(text, `https://github.com/simple-icons/simple-icons/issues/new?assignees=&labels=${template}`));
  return h("div", { class: "flex flex-col items-center justify-center gap-5", style: "height:calc(100vh - 54px)" },
    h("div", { class: "ui-empty" }, inbox, h("span", {}, T.search.noIconsFound)),
    h("div", { class: "flex flex-wrap justify-center gap-5" }, pair(f.iconMissing, f.submitRequest, "new+icon&template=icon_request.yml"), pair(f.iconOutdated, f.reportOutdated, "icon+outdated&template=icon_update.yml")),
    h("div", { class: "flex max-w-200 flex-col items-center justify-center p-5" },
      h("div", { class: "flex flex-col text-center", style: color }, h("div", {}, rich(f.line1)), h("div", {}, rich(f.line2)), h("div", {}, rich(f.line3))),
      h("div", { class: "mt-10 flex" }, link(f.madeWithLove, "https://github.com/simple-icons/simpleicons.org", theme() === "light" ? "ui-link not-hover:text-[#878787]!" : "ui-link not-hover:text-[#737373]!"))));
}
function renderMain() {
  if (state.error) {
    main.replaceChildren(h("div", { class: "p-2.5" }, h("div", { class: "ui-alert", role: "alert" }, h("span", {}, state.error), h("button", { class: "ui-button", type: "button", onclick: load }, T.retry))));
    gallery = empty = null;
    return;
  }
  if (!state.results) return;
  L = layout();
  const key = `${L.card}|${theme()}|${state.contrast}|${moreContrast.matches}`;
  const none = !state.results.length;
  if (!none) {
    if (!gallery) { buildGallery(); main.prepend(gallery); }
    if (key !== cardsKey) {
      const focused = document.activeElement?.icon;
      gallery.first.replaceChildren(); for (const r of gallery.rows.values()) r.remove(); gallery.rows.clear();
      cardsKey = key;
      if (focused) queueMicrotask(() => [...gallery.body.querySelectorAll(".icon")].find((c) => c.icon === focused)?.focus({ preventScroll: true }));
    }
    Object.assign(gallery.style, { display: "", height: "calc(100vh - 54px)", margin: `0 ${L.margin}px`, overflow: "auto", overflowAnchor: "none" });
    renderRows();
    renderAd();
    if (ad.state === "loading" && !ad.timer) ad.timer = setTimeout(() => { ad.state = "unavailable"; if (gallery) renderAd(); }, AD_AFTER);
  } else if (gallery) { gallery.style.display = "none"; clearTimeout(ad.timer); ad.timer = 0; }
  empty?.remove(); empty = null;
  if (none) main.append((empty = footer()));
}

/* ---------- toasts ---------- */
const toasts = h("div", { tabindex: -1, role: "region", "aria-live": "polite", "aria-label": "Notifications", class: "ui-toast-viewport" });
let paused = false;
function toast(message) {
  const el = h("div", { role: "dialog", tabindex: 0, "aria-modal": "false", class: "ui-toast", "data-type": "success" },
    svg("check", { width: 16, height: 16, class: "tabler-icon tabler-icon-check ui-success-icon", "aria-hidden": "true" }), h("div", {}, h("h2", {}, message)));
  el.left = 5000;
  toasts.prepend(el);
  [...toasts.children].forEach((t, i) => t.toggleAttribute("data-limited", i >= 3));
}
setInterval(() => {
  if (paused || !document.hasFocus()) return;
  for (const t of [...toasts.children]) if ((t.left -= 100) <= 0) t.remove();
  [...toasts.children].forEach((t, i) => t.toggleAttribute("data-limited", i >= 3));
}, 100);
for (const [on, off] of [["pointerover", "pointerout"], ["focusin", "focusout"]]) { toasts.addEventListener(on, () => (paused = true)); toasts.addEventListener(off, () => (paused = false)); }
const copyWithToast = (name, text) => { if (copyText(text)) toast(fmt(T.modal.copied, name)); };

/* ---------- dialog ---------- */
let dialog = null;
function copyable(child, text) {
  let timer;
  const button = h("button", { "aria-label": fmt(T.modal.copy, text), class: "ui-copy-button", type: "button" }, svg("copy"));
  const set = (copied) => { button.setAttribute("aria-label", fmt(copied ? T.modal.copied : T.modal.copy, text)); button.replaceChildren(copied ? svg("check", { width: 16, height: 16, "aria-hidden": "true" }) : svg("copy")); };
  button.addEventListener("click", () => { if (!copyText(text)) return; set(true); clearTimeout(timer); timer = setTimeout(() => set(false), 3000); });
  return h("span", { class: "ui-copy-text" }, child, button);
}
const svgOf = async (icon) => `<svg role="img" viewBox="0 0 24 24" xmlns="http://www.w3.org/2000/svg"><title>${icon.title.replaceAll("&", "&amp;").replaceAll("<", "&lt;").replaceAll(">", "&gt;").replaceAll('"', "&quot;")}</title><path d="${await pathOf(icon)}"/></svg>`;
const colored = (s, hex) => s.replace("<svg ", () => `<svg fill="#${hex}" `);
const dataUrl = (s) => `data:image/svg+xml;charset=utf-8,${encodeURIComponent(s)}`;
async function downloadSvg(icon, hex) {
  let s = await svgOf(icon);
  if (hex) s = colored(s, hex);
  const a = h("a", { class: "hidden", href: dataUrl(s), download: `${icon.slug}.svg` });
  document.body.append(a); a.click(); a.remove();
}
async function downloadPdf(icon) {
  const { jsPDF } = await import("/assets/jspdf.es.min-iAK00Asn.js");
  await import("/assets/svg2pdf.es.min-BKs1nO3H.js");
  const d = (await svgOf(icon)).split('"', 8)[7];
  if (!d) return;
  const NS = "http://www.w3.org/2000/svg", root = document.createElementNS(NS, "svg");
  root.setAttribute("role", "img"); root.setAttribute("viewBox", "0 0 24 24");
  const title = document.createElementNS(NS, "title"); title.textContent = icon.slug;
  const path = document.createElementNS(NS, "path"); path.setAttribute("d", d);
  root.append(title, path);
  const pdf = new jsPDF();
  await pdf.svg(root, { x: 0, y: 0, width: 24, height: 24 });
  pdf.save(`${icon.slug}.pdf`);
}
async function downloadImage(icon, format, size) {
  const url = dataUrl(colored(await svgOf(icon), icon.hex));
  const image = new Image(), canvas = document.createElement("canvas"), ratio = devicePixelRatio || 1;
  image.width = image.height = size; image.src = url;
  await image.decode();
  canvas.width = canvas.height = size * ratio;
  const ctx = canvas.getContext("2d");
  ctx.scale(ratio, ratio); ctx.drawImage(image, 0, 0, size, size);
  canvas.toBlob((b) => { if (!b) return; const a = document.createElement("a"); a.href = URL.createObjectURL(b); a.download = `image.${format}`; a.click(); });
}
const button = (label, onclick) => h("button", { "aria-busy": "false", class: "ui-button ", "data-block": "false", "data-variant": "default", type: "button", onclick }, label);
function menuButton(label, entries, dialogTheme) {
  const b = button(label);
  b.setAttribute("aria-haspopup", "menu"); b.setAttribute("aria-expanded", "false"); b.tabIndex = 0;
  const p = popup(b, { kind: "menu", align: "center", build: (close) => { const m = menuEl("", ...entries.map(([l, run]) => item({ label: l, run }, close))); m.setAttribute("data-ui-theme", dialogTheme); return m; } });
  dialog.popups.push(p);
  return b;
}
const SPDX = "https://spdx.org/licenses/";
function external2(url, label) {
  return copyable(h("a", { class: "ui-link", dir: "ltr", href: url, title: url, rel: "noopener nofollow noreferrer", target: "_blank" }, label ?? url.replace(/^https?:\/\//, "").replace(/^www\./, "")), url);
}
const field = (title, ...kids) => h("div", { class: "flex flex-col" }, h("div", { class: "modal-title" }, title), ...kids);
const aliasesOf = (a) => a ? [...new Set([...(a.aka ?? []), ...(a.old ?? []), ...(a.dup?.flatMap((d) => [d.title, ...Object.values(d.loc ?? {})]) ?? []), ...Object.values(a.loc ?? {})])] : [];
async function renderDialog() {
  const slug = params().get("slug") ?? "", icon = state.icons.find((i) => i.slug === slug);
  for (const c of gallery?.body.querySelectorAll(".icon") ?? []) c.style.transform = c.icon.slug === slug ? "translateY(-2px)" : "";
  const key = icon ? `${slug}|${theme()}|${state.contrast}|${T.code}|${mobile()}` : "";
  if (dialog?.key === key) return;
  const old = dialog;
  if (old) { for (const p of old.popups) p.close(false); old.el.remove(); dialog = null; }
  if (!icon) { if (old?.returnTo?.isConnected) old.returnTo.focus({ preventScroll: true }); return; }
  const me = (dialog = { key, popups: [], returnTo: old ? old.returnTo : document.activeElement, el: h("div", {}) });
  const [detail, path] = await Promise.all([detailOf(icon), pathOf(icon)]);
  if (dialog !== me) return;
  const M = T.modal, color = `#${icon.hex}`, th = state.contrast === "actual" ? (textOn(icon) === "#fff" ? "light" : "dark") : theme();
  const aliases = aliasesOf(icon.aliases), { source, guidelines, license } = detail;
  const image = shape([path], { "aria-hidden": "true", class: "ui-dialog-icon", fill: fill(icon, theme()), viewBox: "0 0 24 24" });
  const brand = h("span", { class: "ui-brand-color", dir: "ltr", style: `color:${textOn(icon)};background-color:${color}` }, color);
  const svgText = async (kind) => {
    const s = await svgOf(icon);
    if (kind === 2) { const d = [...new DOMParser().parseFromString(s, "image/svg+xml").querySelectorAll("path")].map((p) => p.getAttribute("d")).join(" "); if (d) copyWithToast(M.svgPath, d); }
    else copyWithToast(kind ? M.svgColored : M.svgPlain, kind ? colored(s, icon.hex) : s);
  };
  const info = h("div", {},
    field(M.title, copyable(h("bdi", {}, icon.title), icon.title)),
    aliases.length ? field(M.aliases, h("div", { class: "flex gap-2" }, aliases.map((a) => h("div", { class: "modal-text" }, h("bdi", {}, a))))) : null,
    field(M.color, h("div", {}, copyable(brand, color))),
    field(source === guidelines ? M.sourceAndGuidelines : M.source, external2(source)),
    source !== guidelines && guidelines ? field(M.guidelines, external2(guidelines)) : null,
    license ? field(M.license, "url" in license ? external2(license.url) : external2(SPDX + license.type, license.type)) : null);
  const cdn = [["cdn.simpleicons.org", `https://cdn.simpleicons.org/${icon.slug}`], ["jsDelivr", `https://cdn.jsdelivr.net/npm/simple-icons@${version}/icons/${icon.slug}.svg`], ["unpkg", `https://unpkg.com/simple-icons@${version}/icons/${icon.slug}.svg`]];
  const footer = h("div", { class: "ui-dialog-footer" }, h("div", { class: "flex flex-col items-center justify-center gap-1.25" }, h("div", { class: "flex flex-wrap justify-center gap-1.25" },
    button(fmt(M.copy, "Slug"), () => copyWithToast("slug", icon.slug)),
    menuButton(fmt(M.copy, "SVG"), [[M.svgPlain, () => svgText(0)], [M.svgColored, () => svgText(1)], [M.svgPath, () => svgText(2)]], th),
    menuButton(fmt(M.copy, "CDN"), cdn.map(([name, url]) => [name, () => copyWithToast(name, url)]), th),
    menuButton(M.download, [[M.svgPlain, () => downloadSvg(icon)], [M.svgColored, () => downloadSvg(icon, icon.hex)], ["PDF", () => downloadPdf(icon)],
      ["PNG", () => downloadImage(icon, "png", 512)], ["JPG", () => downloadImage(icon, "jpg", 512)], ["WebP", () => downloadImage(icon, "webp", 512)]], th))));
  const box = h("div", { class: "ui-dialog", role: "dialog", tabindex: -1, "data-open": true, "data-ui-overlay": "dialog", "data-ui-theme": th, "aria-label": icon.title },
    h("h2", { class: "sr-only" }, icon.title),
    mobile() ? h("button", { "aria-label": T.global.close, class: "ui-dialog-close", type: "button", onclick: () => select() }, svg("x", { width: 18, height: 18 })) : null,
    h("div", { class: "ui-dialog-details" }, h("div", {}, h("div", { class: "flex h-full items-center justify-center" }, image)), info), footer);
  const backdrop = h("div", { class: "ui-dialog-backdrop", role: "presentation", "aria-hidden": "true", style: "position:fixed;user-select:none" });
  const viewport = h("div", { class: "ui-dialog-viewport", role: "presentation" }, box);
  viewport.addEventListener("click", (e) => { if (e.target === viewport && e.button === 0) select(); });
  me.el.append(backdrop, viewport);
  document.body.append(me.el);
  tabbables(box)[0]?.focus({ preventScroll: true });
}
document.addEventListener("keydown", (e) => {
  if (!dialog?.el.isConnected) return;
  if (e.key === "Escape" && !open.length) { e.preventDefault(); select(); }
  else if (e.key === "Tab" && !open.some((p) => p.o.kind === "menu")) {
    const all = tabbables($(".ui-dialog", dialog.el)), i = all.indexOf(document.activeElement);
    e.preventDefault();
    all[(i + (e.shiftKey ? -1 : 1) + all.length) % all.length]?.focus();
  }
});

/* ---------- settings that persist ---------- */
function applyRoot() {
  const e = document.documentElement;
  e.lang = T.code === "zh" ? "zh-Hans" : T.code; e.dir = T.code === "ar" ? "rtl" : "ltr"; e.dataset.uiTheme = theme();
}
function refresh() {
  applyRoot(); cardsKey = "";
  const focusLabel = document.activeElement?.closest?.("header") && document.activeElement !== input ? [...header.querySelectorAll("button,a,[tabindex]")].indexOf(document.activeElement) : -1;
  renderHeader();
  if (focusLabel >= 0) header.querySelectorAll("button,a,[tabindex]")[focusLabel]?.focus();
  renderMain(); renderDialog(); share?.render();
}
function setTheme(v) {
  state.colorTheme = v; localStorage.setItem("colorTheme", JSON.stringify(v));
  // The open settings panel stays; its trigger is rebuilt with the header.
  const panel = open.find((p) => p.trigger === settingsButton);
  applyRoot(); cardsKey = "";
  if (panel) {
    panel.el.setAttribute("data-ui-theme", theme());
    for (const s of panel.el.querySelectorAll(".tabler-icon-zoom-in,.tabler-icon-zoom-out")) s.setAttribute("stroke", iconFg());
    for (const el of header.querySelectorAll("[style*=color]")) if (el.style.color) el.style.color = iconFg();
    header.firstChild.style.background = colorVar("header-bg");
    $('button[aria-label="Simple Icons"] svg', header).setAttribute("fill", iconFg());
    $('button[aria-label="GitHub"] svg', header)?.setAttribute("fill", theme() === "light" ? "#181717" : iconFg());
    $('a[aria-label="Discord"] svg', header)?.setAttribute("fill", theme() === "light" ? "#5865F2" : iconFg());
    renderMain(); renderDialog(); share?.render();
  } else refresh();
}
async function setLanguage(code) {
  state.lang = code; localStorage.setItem("languageCode", JSON.stringify(code));
  await loadStrings();
  refresh();
}
addEventListener("storage", async (e) => {
  if (e.key !== "languageCode" && e.key !== "colorTheme") return;
  state.lang = read("languageCode", "en"); state.colorTheme = read("colorTheme", "auto");
  await loadStrings(); refresh();
});
dark.addEventListener("change", refresh);
moreContrast.addEventListener("change", refresh);

/* ---------- start ---------- */
header = h("header", { class: "text-6 sticky top-0 z-1 h-auto! w-full p-0! leading-none shadow-[0px_0px_10px_0px_rgba(0,0,0,0.25)]" });
$("#root").append(h("div", { class: "ui-app-layout" }, header, main));
for (const href of ["/assets/virtual-grid-Du65KUxw.css"]) document.head.append(h("link", { rel: "stylesheet", href }));
document.body.append(toasts);
applyRoot();
let share = null;
renderHeader();
input.focus(); // focused from the start, yet the shortcut hint stays until the next focus change
input.addEventListener("focus", () => { searchFocused = true; renderSearchExtras(); });
input.addEventListener("blur", () => { searchFocused = false; renderSearchExtras(); });
document.addEventListener("keydown", (e) => {
  if (e.defaultPrevented || e.isComposing || dialog || document.querySelector("[data-ui-overlay][data-open]")) return;
  if (document.activeElement !== input && e.key === "k" && (e.metaKey || e.ctrlKey)) { e.preventDefault(); input.focus(); input.select(); }
  if (e.key === "Escape") { e.preventDefault(); input.value ? setQuery("") : input.blur(); }
});
let resizing = 0;
addEventListener("resize", () => { cancelAnimationFrame(resizing); resizing = requestAnimationFrame(() => { if (headerFlags !== `${mobile()}`) refresh(); else { renderMain(); share?.render(); } }); });
third = await (await fetch("/data/third.json")).json();
share = (await import("./share.js")).default({ T: () => T, theme, iconFg, mobile, count: () => state.icons.length });
load();
