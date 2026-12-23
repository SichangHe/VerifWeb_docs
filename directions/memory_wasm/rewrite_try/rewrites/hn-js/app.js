"use strict";
(() => {
// ---------- tiny DOM renderer: elements are reused by position/key, like React ----------
const SVGNS = "http://www.w3.org/2000/svg";
const h = (t, p, ...c) => ({ t, p: p || {}, c });
function flat(list, prefix, out) {
  list.forEach((v, i) => {
    if (Array.isArray(v)) return flat(v, prefix + i + ".", out);
    if (v === null || v === undefined || v === false || v === true || v === "") return;
    out.push([v.p && v.p.key !== undefined ? prefix + "k" + v.p.key : prefix + i + (v.t || "#"), v]);
  });
  return out;
}
function setProps(el, props) {
  const old = el._p || {};
  for (const k in old) if (!(k in props) && k !== "key") {
    if (k.startsWith("on")) el[k] = null; else el.removeAttribute(k);
  }
  for (const k in props) {
    const v = props[k];
    if (k === "key" || (k === "value" && el.tagName !== "OPTION")) continue;
    if (k.startsWith("on")) el[k] = v;
    else if (k === "html") { if (old.html !== v) el.innerHTML = v || ""; }
    else if (k === "checked") { el.checked = v; }
    else if (v === undefined || v === null || v === false) el.removeAttribute(k);
    else if (old[k] !== v) el.setAttribute(k, v === true ? "" : v);
  }
  el._p = props;
}
function patch(parent, children) {
  const have = new Map();
  for (const n of parent.childNodes) have.set(n._k, n);
  const next = flat(children, "", []).map(([key, v]) => {
    let n = have.get(key);
    have.delete(key);
    if (typeof v !== "object") {
      if (!n) n = document.createTextNode(v);
      else if (n.data !== String(v)) n.data = v;
    } else {
      const svg = v.t === "svg" || parent.namespaceURI === SVGNS;
      if (!n) n = svg ? document.createElementNS(SVGNS, v.t) : document.createElement(v.t);
      setProps(n, v.p);
      if (!("html" in v.p)) patch(n, v.c);
      if ("value" in v.p && n.value !== String(v.p.value)) n.value = v.p.value;
    }
    n._k = key;
    return n;
  });
  for (const n of have.values()) n.remove();
  let at = parent.firstChild;
  for (const n of next) {
    if (n === at) at = at.nextSibling;
    else parent.insertBefore(n, at);
  }
}

// ---------- icons (feather) ----------
const I = {
  search: "c11,11,8|l21,21,16.65,16.65",
  settings: "c12,12,3|pM19.4 15a1.65 1.65 0 0 0 .33 1.82l.06.06a2 2 0 0 1 0 2.83 2 2 0 0 1-2.83 0l-.06-.06a1.65 1.65 0 0 0-1.82-.33 1.65 1.65 0 0 0-1 1.51V21a2 2 0 0 1-2 2 2 2 0 0 1-2-2v-.09A1.65 1.65 0 0 0 9 19.4a1.65 1.65 0 0 0-1.82.33l-.06.06a2 2 0 0 1-2.83 0 2 2 0 0 1 0-2.83l.06-.06a1.65 1.65 0 0 0 .33-1.82 1.65 1.65 0 0 0-1.51-1H3a2 2 0 0 1-2-2 2 2 0 0 1 2-2h.09A1.65 1.65 0 0 0 4.6 9a1.65 1.65 0 0 0-.33-1.82l-.06-.06a2 2 0 0 1 0-2.83 2 2 0 0 1 2.83 0l.06.06a1.65 1.65 0 0 0 1.82.33H9a1.65 1.65 0 0 0 1-1.51V3a2 2 0 0 1 2-2 2 2 0 0 1 2 2v.09a1.65 1.65 0 0 0 1 1.51 1.65 1.65 0 0 0 1.82-.33l.06-.06a2 2 0 0 1 2.83 0 2 2 0 0 1 0 2.83l-.06.06a1.65 1.65 0 0 0-.33 1.82V9a1.65 1.65 0 0 0 1.51 1H21a2 2 0 0 1 2 2 2 2 0 0 1-2 2h-.09a1.65 1.65 0 0 0-1.51 1z",
  menu: "l3,12,21,12|l3,6,21,6|l3,18,21,18",
  down: "y6 9 12 15 18 9", up: "y18 15 12 9 6 15", left: "y15 18 9 12 15 6", right: "y9 18 15 12 9 6",
  share: "c18,5,3|c6,12,3|c18,19,3|l8.59,13.51,15.42,17.49|l15.41,6.51,8.59,10.49",
  calendar: "r|l16,2,16,6|l8,2,8,6|l3,10,21,10",
  xcircle: "c12,12,10|l15,9,9,15|l9,9,15,15",
  chevL: "y11 17 6 12 11 7|y18 17 13 12 18 7", chevR: "y13 17 18 12 13 7|y6 17 11 12 6 7",
  heart: "pM20.84 4.61a5.5 5.5 0 0 0-7.78 0L12 5.67l-1.06-1.06a5.5 5.5 0 0 0-7.78 7.78l1.06 1.06L12 21.23l7.78-7.78 1.06-1.06a5.5 5.5 0 0 0 0-7.78z",
  user: "pM20 21v-2a4 4 0 0 0-4-4H8a4 4 0 0 0-4 4v2|c12,7,4",
  clock: "c12,12,10|y12 6 12 12 16 14",
  star: "g12 2 15.09 8.26 22 9.27 17 14.14 18.18 21.02 12 17.77 5.82 21.02 7 14.14 2 9.27 8.91 8.26 12 2",
  home: "pM3 9l9-7 9 7v11a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2z|y9 22 9 12 15 12 15 22",
  trending: "y23 6 13.5 15.5 8.5 10.5 1 18|y17 6 23 6 23 12",
  volume: "g11 5 6 9 2 9 2 15 6 15 11 19 11 5|pM19.07 4.93a10 10 0 0 1 0 14.14M15.54 8.46a5 5 0 0 1 0 7.07",
  message: "pM21 11.5a8.38 8.38 0 0 1-.9 3.8 8.5 8.5 0 0 1-7.6 4.7 8.38 8.38 0 0 1-3.8-.9L3 21l1.9-5.7a8.38 8.38 0 0 1-.9-3.8 8.5 8.5 0 0 1 4.7-7.6 8.38 8.38 0 0 1 3.8-.9h.5a8.48 8.48 0 0 1 8 8v.5z",
  help: "c12,12,10|pM9.09 9a3 3 0 0 1 5.83 1c0 2-3 3-3 3|l12,17,12,17",
  eye: "pM1 12s4-8 11-8 11 8 11 8-4 8-11 8-11-8-11-8z|c12,12,3",
  twitter: "pM23 3a10.9 10.9 0 0 1-3.14 1.53 4.48 4.48 0 0 0-7.86 3v1A10.66 10.66 0 0 1 3 4s-4 9 5 13a11.64 11.64 0 0 1-7 2c9 5 20 0 20-11.5a4.5 4.5 0 0 0-.08-.83A7.72 7.72 0 0 0 23 3z",
  facebook: "pM18 2h-3a5 5 0 0 0-5 5v3H7v4h3v8h4v-8h3l1-4h-4V7a1 1 0 0 1 1-1h3z",
  mail: "pM4 4h16c1.1 0 2 .9 2 2v12c0 1.1-.9 2-2 2H4c-1.1 0-2-.9-2-2V6c0-1.1.9-2 2-2z|y22,6 12,13 2,6",
};
const icon = (name, extra) => {
  const size = name === "menu" ? "14" : (extra && extra.size) || "24";
  return h("svg", { xmlns: SVGNS, width: size, height: size, viewBox: "0 0 24 24", fill: "none", stroke: "currentColor", "stroke-width": "2", "stroke-linecap": "round", "stroke-linejoin": "round", style: extra && extra.style },
    I[name].split("|").map((s) => {
      const d = s.slice(1), a = d.split(",");
      switch (s[0]) {
        case "c": return h("circle", { cx: a[0], cy: a[1], r: a[2] });
        case "l": return h("line", { x1: a[0], y1: a[1], x2: a[2], y2: a[3] });
        case "p": return h("path", { d });
        case "y": return h("polyline", { points: d });
        case "g": return h("polygon", { points: d });
        default: return h("rect", { x: "3", y: "4", width: "18", height: "18", rx: "2", ry: "2" });
      }
    }));
};

// ---------- dates ----------
const tzOffset = (d) => { const u = new Date(Date.UTC(d.getFullYear(), d.getMonth(), d.getDate(), d.getHours(), d.getMinutes(), d.getSeconds(), d.getMilliseconds())); u.setUTCFullYear(d.getFullYear()); return d.getTime() - u.getTime(); };
const plural = (n, unit) => n + " " + unit + (n === 1 ? "" : "s");
function distanceStrict(a, b) {
  const [l, r] = a > b ? [new Date(b), new Date(a)] : [new Date(a), new Date(b)];
  const ms = r - l, min = ms / 60000, dmin = (ms - (tzOffset(r) - tzOffset(l))) / 60000;
  if (min < 1) return plural(Math.round(ms / 1000), "second");
  if (min < 60) return plural(Math.round(min), "minute");
  if (min < 1440) return plural(Math.round(min / 60), "hour");
  if (dmin < 43200) return plural(Math.round(dmin / 1440), "day");
  if (dmin < 525600) { const m = Math.round(dmin / 43200); return m === 12 ? "1 year" : plural(m, "month"); }
  return plural(Math.round(dmin / 525600), "year");
}
function diffMonths(a, b) { // a >= b
  const l = new Date(a), r = new Date(b), sign = Math.sign(l - r);
  const diff = Math.abs((l.getFullYear() - r.getFullYear()) * 12 + l.getMonth() - r.getMonth());
  if (diff < 1) return 0;
  if (l.getMonth() === 1 && l.getDate() > 27) l.setDate(30);
  l.setMonth(l.getMonth() - sign * diff);
  let notFull = Math.sign(l - r) === -sign;
  const end = new Date(a); end.setHours(23, 59, 59, 999);
  const eom = new Date(a); eom.setMonth(eom.getMonth() + 1, 0); eom.setHours(23, 59, 59, 999);
  if (+end === +eom && diff === 1 && Math.sign(a - r) === 1) notFull = false;
  return sign * (diff - notFull) || 0;
}
function distanceToNow(t) {
  const now = Date.now(), [l, r] = t > now ? [new Date(now), new Date(t)] : [new Date(t), new Date(now)];
  const min = Math.round((Math.trunc((r - l) / 1000) - (tzOffset(r) - tzOffset(l)) / 1000) / 60);
  const about = (n, u) => "about " + plural(n, u);
  if (min < 2) return min === 0 ? "less than a minute" : plural(min, "minute");
  if (min < 45) return plural(min, "minute");
  if (min < 90) return about(1, "hour");
  if (min < 1440) return about(Math.round(min / 60), "hour");
  if (min < 2520) return "1 day";
  if (min < 43200) return plural(Math.round(min / 1440), "day");
  if (min < 86400) return about(Math.round(min / 43200), "month");
  const months = diffMonths(r, l);
  if (months < 12) return plural(Math.round(min / 43200), "month");
  const rest = months % 12, years = Math.floor(months / 12);
  return rest < 3 ? about(years, "year") : rest < 9 ? "over " + plural(years, "year") : "almost " + plural(years + 1, "year");
}
const MONTHS = ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"];
const ordinal = (n) => n + (n % 100 >= 11 && n % 100 <= 13 ? "th" : ["th", "st", "nd", "rd"][n % 10] || "th");
const formatDay = (unix) => { const d = new Date(parseInt(unix) * 1000); if (isNaN(d)) return "Invalid Date"; return MONTHS[d.getMonth()].slice(0, 3) + " " + ordinal(d.getDate()) + " " + d.getFullYear(); };
const isoDay = (d) => isNaN(d) ? "" : String(d.getFullYear()).padStart(4, "0") + "-" + String(d.getMonth() + 1).padStart(2, "0") + "-" + String(d.getDate()).padStart(2, "0");

// ---------- settings, starred ----------
const parseQuery = (search) => {
  const out = {};
  for (const [k, v] of new URLSearchParams(search)) out[k] = v;
  return out;
};
const encode = (v) => encodeURIComponent(v).replace(/[!'()*]/g, (c) => "%" + c.charCodeAt(0).toString(16).toUpperCase());
const asQueryString = (s) => ["dateEnd", "dateRange", "dateStart", "page", "prefix", "query", "sort", "type"]
  .filter((k) => s[k] !== undefined).map((k) => s[k] === null ? encode(k) : encode(k) + "=" + encode(s[k])).join("&");
const DEFAULTS = {
  showThumbnails: true, type: "story", sort: "byPopularity", dateRange: "all", defaultType: "story", defaultSort: "byPopularity", defaultDateRange: "all", style: "default",
  typoTolerance: true, storyText: true, authorText: true, hitsPerPage: 30,
  theme: typeof matchMedia === "function" && matchMedia("(prefers-color-scheme: dark)").matches ? "dark" : "light", page: 0, prefix: false,
};
function initialSettings() {
  let data = JSON.parse(localStorage.getItem("ALGOLIA_SETTINGS") || "{}");
  if (Object.keys(data).length === 0) {
    data = {};
    for (const key of Object.keys(localStorage)) {
      if (!key.startsWith("ngStorage-")) continue;
      const v = localStorage.getItem(key).replace(/^"(.*)"$/, "$1"), k = key.replace("ngStorage-", "");
      data[k] = typeof DEFAULTS[k] === "boolean" ? v === "true" : typeof DEFAULTS[k] === "number" ? parseInt(v) : v;
    }
  }
  const d = { ...DEFAULTS, ...data }, p = parseQuery(location.search), q = !!p.q;
  return {
    query: String(p.q || p.query || ""),
    dateRange: p.dateRange || (q ? "all" : undefined) || d.defaultDateRange,
    type: p.type || (q ? "story" : undefined) || d.defaultType,
    sort: p.sort || (q ? "byPopularity" : undefined) || d.defaultSort,
    defaultType: d.defaultType, defaultSort: d.defaultSort, defaultDateRange: d.defaultDateRange,
    prefix: p.prefix === "true", page: parseInt(p.page) || 0,
    showThumbnails: d.showThumbnails, login: d.login, style: d.style, theme: d.theme,
    dateEnd: p.dateEnd, dateStart: p.dateStart, typoTolerance: d.typoTolerance,
    storyText: d.storyText || p.storyText === "true", authorText: d.authorText || p.authorText === "true",
    hitsPerPage: d.hitsPerPage,
  };
}
const readStore = (key) => { try { return JSON.parse(localStorage.getItem(key)) || []; } catch (e) { return []; } };
function initialStarred() {
  let set = new Set(readStore("ALGOLIA_STARRED"));
  if (!set.size) set = new Set(Object.keys(readStore("ngStorage-starred")).map((n) => parseInt(n)));
  if (set.size) saveStarred(set);
  return set;
}
const saveStarred = (set) => localStorage.setItem("ALGOLIA_STARRED", JSON.stringify([...set]));

// ---------- state ----------
let settings = initialSettings();
const starred = initialStarred();
let results = { hits: null, query: "", nbHits: 0, processingTimeMS: 0, page: 0, nbPages: 0 };
let loading = true, popular = [];
let view = null; // state local to the mounted view; dropped when the view changes

// ---------- search ----------
function searchParams() {
  let query = settings.query;
  const tags = [], numeric = [];
  const extract = (re, use) => {
    const m = query.match(re);
    if (!m || !query) return;
    for (const x of m) { query = query.replace(x, ""); use(x); }
    query = query.trim();
  };
  extract(/(author|by):\s?(\w+)/gm, (x) => tags.push("author_" + x.split(":")[1].trim()));
  extract(/points(!=|=|<|>|<=|>=)([0-9]+)/gm, (x) => numeric.push(x));
  extract(/comments(!=|=|<|>|<=|>=)([0-9]+)/gm, (x) => numeric.push("num_comments" + x.replace("comments", "")));
  extract(/date(!=|=|<|>|<=|>=)([0-9]+)/gm, (x) => numeric.push("created_at_i" + x.replace("date", "")));
  extract(/story:([0-9]+)/gm, (x) => tags.push("story_" + x.split(":")[1].trim()));
  const since = { last24h: 1, pastWeek: 7, pastMonth: 31, pastYear: 365 }[settings.dateRange];
  let dates = [];
  if (since) dates = ["created_at_i>" + new Date().setDate(new Date().getDate() - since) / 1000];
  else if (settings.dateRange === "custom" && settings.dateStart && settings.dateEnd) dates = ["created_at_i>" + settings.dateStart, "created_at_i<" + settings.dateEnd];
  const path = location.pathname;
  const own = { "/hot": ["front_page"], "/ask-hn": ["ask_hn"], "/show-hn": ["show_hn"], "/jobs": ["job"], "/polls": ["poll"], "/user": ["author_" + settings.login], "/": settings.type === "all" ? ["story", "comment", "poll", "job"] : [settings.type] }[path] || [];
  const attrs = new Set(["title", "comment_text", "url"]);
  if (settings.storyText) attrs.add("story_text");
  if (settings.authorText) attrs.add("author");
  const p = parseQuery(location.search);
  if (p.storyText === "none" || p.storyText === "show") { attrs.delete("story_text"); attrs.delete("comment_text"); }
  return {
    query, analyticsTags: ["web"], page: settings.page, hitsPerPage: innerWidth > 768 ? settings.hitsPerPage : 10,
    minWordSizefor1Typo: 4, minWordSizefor2Typos: 8, advancedSyntax: true, ignorePlurals: false, clickAnalytics: true,
    minProximity: settings.type === "story" ? 7 : 1, numericFilters: dates.concat(numeric), tagFilters: [own, tags],
    typoTolerance: settings.sort === "byDate" ? "min" : settings.typoTolerance, queryType: settings.prefix ? "prefixLast" : "prefixNone",
    restrictSearchableAttributes: [...attrs], getRankingInfo: true,
  };
}
const API = "https://UJ5WYC0L7X-dsn.algolia.net/1/indexes/";
const AUTH = "?x-algolia-api-key=28f0e1ec37a5e792e6845e67da5f20dd&x-algolia-application-id=UJ5WYC0L7X";
// The original's Algolia client remembers answers, so a repeated search resolves at once and can be overtaken
// by an older, slower one. Same here, keeping the last 30 answers as text.
const answers = new Map();
function query(index, body) {
  const key = index + body;
  let a = answers.get(key);
  if (!a) {
    a = fetch(API + index + "/query" + AUTH, { method: "POST", body }).then((r) => { if (!r.ok) throw new Error("search " + r.status); return r.text(); });
    answers.set(key, a);
    a.catch(() => answers.delete(key));
    if (answers.size > 30) answers.delete(answers.keys().next().value);
  }
  return a.then(JSON.parse);
}
async function search() {
  const params = searchParams(), index = settings.sort === "byDate" ? "Item_dev_sort_date" : "Item_dev";
  loading = true;
  render();
  const r = await query(index, JSON.stringify(params));
  if (r.query !== params.query) return;
  if (!r.hits.length) fetch("/popular.json").then((x) => x.json()).then((s) => { popular = s; render(); }).catch(() => {});
  results = { hits: r.hits, query: r.query, nbHits: r.nbHits, processingTimeMS: r.processingTimeMS, page: r.page, nbPages: r.nbPages };
  loading = false;
  render();
}
const fetchComments = (id) => fetch("/api/v1/items/" + id).then((r) => r.json()).then((comments) => {
  if (results.hits) results = { ...results, hits: results.hits.map((hit) => hit.objectID === id ? { ...hit, comments } : hit) };
  render();
});

let urlTimer;
function setSettings(change) {
  settings = { ...settings, ...change };
  render();
  const { query, ...rest } = settings;
  localStorage.setItem("ALGOLIA_SETTINGS", JSON.stringify(rest));
  const s = settings;
  clearTimeout(urlTimer);
  urlTimer = setTimeout(() => {
    const push = () => history.pushState(null, "", location.pathname + "?" + asQueryString(s));
    window.requestIdleCallback ? requestIdleCallback(push) : push();
  }, 500);
}
const toggleTheme = (e) => setSettings({ theme: e.currentTarget.checked ? "dark" : "light" });

// ---------- links ----------
const follow = (to, then) => function (e) {
  if (e.defaultPrevented || e.button !== 0 || e.metaKey || e.altKey || e.ctrlKey || e.shiftKey) return;
  e.preventDefault();
  const same = to === location.pathname + location.search + location.hash;
  history[same ? "replaceState" : "pushState"](null, "", to);
  if (then) then();
  render();
};
const link = (to, props, ...c) => h("a", { ...props, href: to, onclick: follow(to, props && props.then), then: undefined }, ...c);

// ---------- dropdown ----------
// screen reader announcements, as the original's dropdown library makes them after every update
let statusClear;
function announce(d, open, count, selected) {
  let el = document.getElementById("a11y-status-message");
  if (!el) {
    el = document.body.appendChild(document.createElement("div"));
    for (const [k, v] of [["id", "a11y-status-message"], ["role", "status"], ["aria-live", "polite"], ["aria-relevant", "additions text"]]) el.setAttribute(k, v);
    Object.assign(el.style, { border: "0", clip: "rect(0 0 0 0)", height: "1px", margin: "-1px", overflow: "hidden", padding: "0", position: "absolute", width: "1px" });
  }
  const status = !open ? selected || "" : !count ? "No results are available." : count !== d.count ? count + " result" + (count === 1 ? " is" : "s are") + " available, use up and down arrow keys to navigate. Press Enter key to select." : "";
  d.count = count;
  if (!status) return;
  el.textContent = status;
  clearTimeout(statusClear);
  statusClear = setTimeout(() => { el.textContent = ""; }, 500);
}
let nextId = 0;
function dropdown(name, { items, selected, value, fixed, onChange, children }) {
  const mounted = !!view.dd[name];
  const d = view.dd[name] || (view.dd[name] = { id: "downshift-" + nextId++, open: false, hl: null, last: null, anim: "" });
  if (mounted) {
    clearTimeout(d.timer);
    const inView = view;
    d.timer = setTimeout(() => { if (view === inView && view.dd[name] === d) announce(d, d.open, d.open ? items.length : 0, value !== undefined ? value : d.last); }, 200);
  }
  const set = (open) => { d.anim = open ? "enter-done" : "exit-done"; d.open = open; d.hl = null; render(); };
  d.close = () => set(false);
  let style = "position: absolute;";
  const label = document.getElementById(d.id + "-label");
  if (fixed && label) {
    const r = label.getBoundingClientRect();
    style = `position: fixed; left: ${r.left + r.width}px; top: ${r.top + r.height}px; z-index: 50;`;
  }
  const anim = d.anim && "DropdownAnimation" + (fixed ? "Fixed" : "") + "-" + d.anim;
  return h("div", { class: "Dropdown", id: d.id, role: "combobox", "aria-expanded": String(d.open), "aria-haspopup": "listbox", "aria-owns": d.open && d.id + "-menu", "aria-labelledby": d.id + "-label" },
    h("label", { class: "Dropdown_label", id: d.id + "-label", for: d.id + "-input", tabindex: "0", onclick: () => set(!d.open) },
      selected !== undefined ? selected : children, " ", icon(d.open ? "up" : "down")),
    h("ul", { class: ["Dropdown_list", d.open && "Dropdown_list--open", anim].filter(Boolean).join(" "), id: d.id + "-menu", role: "listbox", "aria-labelledby": d.id + "-label", style },
      d.open && items.map(([value, text], i) => h("li", {
        key: value, id: d.id + "-item-" + i, role: "option", "aria-selected": String(d.hl === i), tabindex: "1",
        onmousemove: () => { if (d.hl !== i) { d.hl = i; render(); } },
        onmousedown: (e) => e.preventDefault(),
        onclick: () => {
          const fire = fixed ? d.last !== value : true;
          d.last = value;
          set(false);
          if (fire) onChange(value);
        },
      }, h("button", null, text)))));
}
document.addEventListener("mouseup", (e) => {
  if (!view) return;
  for (const d of Object.values(view.dd)) {
    const root = d.open && document.getElementById(d.id);
    if (root && !root.contains(e.target)) d.close();
  }
});

const SHARE = [["twitter", "Share on Twitter"], ["facebook", "Share on Facebook"], ["email", "Share via Email"]];
function share(name, hit) {
  const query = settings.query;
  return h("div", { class: "SocialShare" }, dropdown(name, {
    fixed: true, children: icon("share"),
    items: SHARE.map(([v, text]) => [v, [text, icon(v === "email" ? "mail" : v)]]),
    onChange: (to) => {
      const url = hit ? location.origin + "/story/" + hit.objectID + "/" + hit.title.toLowerCase().replace(/ /g, "-").replace(/[^\w-]+/g, "") : location.href;
      const title = (hit ? hit.title + " - " : query ? 'I just searched for "' + query + '" on Hacker News - ' : "") + "Hacker News Search";
      const opts = "menubar=no,toolbar=no,resizable=yes,scrollbars=yes,height=300,width=600";
      if (to === "twitter") window.open("https://twitter.com/share?url=" + escape(url) + "&text=" + title, "", opts);
      else if (to === "facebook") window.open("https://www.facebook.com/sharer/sharer.php?u=" + escape(location.href) + "&t=" + title, "", opts);
      else location.href = "mailto:?subject=" + title + "&body=" + url;
    },
  }));
}

// ---------- shared pieces ----------
const themeSwitch = () => h("div", { class: "ThemeSwitch ThemeSwitch-" + settings.theme },
  h("label", { for: "ThemeSwitch" }),
  h("input", { id: "ThemeSwitch", type: "checkbox", checked: settings.theme === "dark", onchange: toggleTheme }),
  h("div", { class: "ThemeSwitch_icon" }, settings.theme === "dark"
    ? h("img", { src: "/public/363b7b8d5f834fcb8ba265737a63bd2b.svg", alt: "Switch to light theme" })
    : h("img", { src: "/public/35fd3d0b335eaa8a98c0df6ca3440e1b.svg", alt: "Switch to dark theme" })));
const header = (...children) => h("header", { class: "SearchHeader container" },
  h("div", { class: "SearchHeader_search" },
    h("span", { class: "SearchHeader_logo" },
      h("a", { href: "https://news.ycombinator.com" }, h("img", { src: "/public/899d76bbc312122ee66aaaff7f933d13.png" })),
      link("/", null, h("div", { class: "SearchHeader_label" }, "Search", h("br"), "Hacker News"))),
    children));
const FOOTER = [["About", "/about"], ["Setting", "/settings"], ["Help", "/help"], ["API Documentation", "/api"], ["Hacker News", "https://news.ycombinator.com"], ["Fork/Contribute", "https://github.com/algolia/hn-search"], ["Cool Apps", "/cool_apps"]];
const footer = () => h("footer", { class: "Footer" }, h("ul", { class: "Footer_list" }, FOOTER.map(([label, to]) => [
  h("li", null, to.startsWith("https") ? h("a", { href: to, target: "_blank", rel: "noopener" }, label) : link(to, null, label)),
  h("li", null, "\u2022"),
])));
const NAV = [["home", "All", "/"], ["trending", "Hot", "/hot"], ["volume", "Show HN", "/show-hn"], ["message", "Ask HN", "/ask-hn"], ["help", "Polls", "/polls"], ["eye", "Jobs", "/jobs"]];
const navItem = (to, then, ...c) => {
  const path = location.pathname.toLowerCase(), active = path === to || path === to + "/";
  return h("li", null, link(to + location.search, { class: active ? "active" : "", then }, ...c));
};
const navList = (then) => h("ul", null, NAV.map(([i, label, to]) => navItem(to, then, icon(i), label)));
const starredList = (then) => h("ul", null,
  settings.login ? navItem("/user", then, icon("user"), " ", settings.login) : null,
  navItem("/starred", then, icon("star"), " Starred"));
const sidebar = () => h("aside", { class: "Sidebar" }, navList(), starredList(),
  h("ul", null, h("li", { class: "Sidebar_theme" }, themeSwitch(), " Theme")));

// ---------- story ----------
function cleanup(input) {
  if (!input) return input;
  let s = input.replace(/(\\r)?\\n/g, "<br />");
  s = s.replace(/<em>(a|an|s|is|and|are|as|at|be|but|by|for|if|in|into|is|it|no|not|of|on|or|such|the|that|their|then|there|these|they|this|to|was|will|with)<\/em>/gi, "$1");
  s = s.replace(/=\\"/g, '="');
  const div = document.createElement("div");
  div.innerText = s;
  return div.innerHTML
    .replace(/&lt;(\/?)(p|pre|code|em|strong|i)&gt;/g, "<$1$2>")
    .replace(/&quot;/g, '"').replace(/&apos;/g, "'").replace(/&amp;/g, "&")
    .replace(/&lt;a href="([^"]+?)" rel="nofollow"&gt;(.+?)&lt;\/a&gt;/g, '<a href="$1" rel="nofollow">$2</a>')
    .replace(/&lt;a href="([^"]+?)" rel="nofollow noreferrer"&gt;(.+?)&lt;\/a&gt;/g, '<a href="$1" rel="nofollow noreferrer">$2</a>')
    .replace(/&lt;a href="([^"]+?)"&gt;(.+?)&lt;\/a&gt;/g, '<a href="$1">$2</a>');
}
// cleanup() is not cheap and its input rarely changes between renders
const cleaned = new Map();
const rich = (text) => {
  let v = cleaned.get(text);
  if (v === undefined) { if (cleaned.size > 300) cleaned.clear(); cleaned.set(text, v = cleanup(text) || ""); }
  return h("span", { html: v });
};
const itemLink = (id, onclick, ...c) => h("a", { href: "https://news.ycombinator.com/item?id=" + id, onclick }, ...c);
const titleOf = (hit) => {
  const r = hit._highlightResult;
  for (const k of ["title", "story_title", "story_text"]) if (r[k] && r[k].value) return r[k].value;
  return hit.title || hit.story_title || hit.story_text;
};
const sep = () => h("span", { class: "Story_separator" }, "|");
const loader = () => h("div", { class: "Loader Loader-small" });
function avatarColor(s) {
  let hash = 0, c = "#";
  for (let i = 0; i < s.length; i++) hash = s.charCodeAt(i) + ((hash << 5) - hash);
  for (let i = 0; i < 3; i++) c += ("00" + ((hash >> (i * 8)) & 0xff).toString(16)).slice(-2);
  return c;
}
function commentList(comment) {
  if (!comment.children || !comment.children.length) return null;
  return h("ul", { class: "Comments" }, comment.children.map((c) => {
    const ago = distanceToNow(c.created_at_i * 1000);
    return h("li", { class: "Comment", key: c.id },
      h("span", { class: "Comment_author" },
        h("div", { class: "Avatar", style: c.author && "background-color: " + avatarColor(c.author) + ";" }, c.author ? c.author[0] : icon("xcircle")),
        h("a", { href: "https://news.ycombinator.com/user?id=" + c.author, title: "See " + c.author + "\u00a0profile\"" }, c.author || "deleted"),
        c.created_at && h("span", { class: "Comment_createdAt" }, "-", h("a", { href: "https://news.ycombinator.com/item?id=" + c.story_id + "#" + c.id, title: ago }, ago))),
      h("div", { class: "Comment_text" }, rich(c.text)),
      commentList(c));
  }));
}
function story(hit, params) {
  const id = hit.objectID, exp = settings.style === "experimental";
  const st = view.stories.get(id) || { starred: starred.has(parseInt(id)), show: location.pathname.startsWith("/story"), loading: false };
  view.nextStories.set(id, st);
  const { points, author, num_comments: n, url, comments } = hit;
  const hr = hit._highlightResult, noComments = n === null, isComment = hit._tags && hit._tags[0] === "comment";
  const domain = () => { const a = document.createElement("a"); a.href = url; return a.hostname; };
  let text = null;
  const type = hit._tags[0];
  if (params.storyText !== "none" && (type === "comment" || type === "story")) {
    const t = params.storyText !== "show"
      ? (hr.comment_text ? hr.comment_text.value : hr.story_text && hr.story_text.value)
      : hit.comment_text || hit.story_text;
    if (t) text = h("div", { class: "Story_comment" }, rich(t));
  }
  return h("article", { class: "Story", key: id },
    h("div", { class: "Story_container" },
      h("div", { class: "Story_data" },
        !isComment && h("div", { class: "Story_title" },
          itemLink(id, null, rich(titleOf(hit))),
          !exp && url && h("a", { href: url, target: "_blank", class: "Story_link", html: "(" + (hr.url ? hr.url.value : url) + ")" })),
        h("div", { class: "Story_meta" },
          points > 0 && [h("span", null, itemLink(id, null, exp && icon("heart"), points, " points")), sep()],
          h("span", null, h("a", { href: "https://news.ycombinator.com/user?id=" + author }, exp && icon("user"), rich(hr.author.value))),
          sep(),
          h("span", null, itemLink(id, null, exp && icon("clock"), distanceStrict(hit.created_at_i * 1000, Date.now()), " ago")),
          !exp && !noComments && [sep(), h("span", null, itemLink(id, null, st.loading ? loader() : [n || 0, " comments"]))],
          exp && url && [sep(), h("a", { href: url, target: "_blank", class: "Story_link" }, "(", domain(), ")")],
          isComment && [
            hit.parent_id ? [sep(), h("span", { class: "Story_link" }, itemLink(String(hit.parent_id), null, "parent"))] : null,
            sep(),
            h("span", { class: "Story_link" }, "on:", " ", itemLink(String(hit.story_id), null, rich(titleOf(hit)))),
          ],
          text)),
      exp && h("div", { class: "Story_share" },
        !noComments && h("button", {
          class: "Story_commentsButton", disabled: n === 0,
          onclick: () => {
            if (!hit.comments) { st.loading = true; fetchComments(id).then(() => { st.loading = false; render(); }); }
            st.show = !st.show;
            render();
          },
        }, st.loading ? loader() : n || 0),
        share("share:" + id, hit),
        h("button", {
          class: "Story_starred" + (st.starred ? " Story_starred-active" : ""),
          onclick: () => {
            st.starred = !st.starred;
            const num = parseInt(id);
            starred.has(num) ? starred.delete(num) : starred.add(num);
            saveStarred(starred);
            render();
          },
        }, icon("star")))),
    comments && st.show && commentList(comments));
}

// ---------- no results, pagination ----------
function noResults() {
  if (location.pathname === "/starred") {
    return h("div", { class: "NoResults" }, starred.size
      ? h("p", null, "We could not find your starred items with ID's", " ", h("b", null, " ", [...starred].join(", ")), ".")
      : h("p", null, "You have no starred items. To star items, click the", " ", icon("star", { size: "16", style: "transform: translate(0px, 2px); fill: currentcolor;" }), " ", "icon on the right side of each story"));
  }
  const { type, dateRange } = settings, period = dateRange !== "all";
  const act = (change) => (e) => { e.preventDefault(); setSettings(change); };
  const change = (to, label) => h("div", null, h("a", { class: "NoResults_changeSettings", href: "#", onclick: act(to) }, label));
  return h("div", { class: "NoResults" }, h("div", null,
    location.pathname === "/user"
      ? ["We found no results from profile ", h("b", null, settings.login)]
      : ["We found no ", h("b", null, type === "story" ? "stories" : type === "comment" ? "comments" : "items"), " matching", " ", h("b", null, settings.query || "your query"), " ", period && "for this period."],
    period && h("p", { class: "NoResults_suggestions" }, "Suggestions:"),
    period && change({ dateRange: "all" }, "Search with a wider date range"),
    type === "story" && change({ type: "comment" }, "Search for comments"),
    type === "comment" && change({ type: "story" }, "Search for stories"),
    popular.length ? h("div", { class: "NoResults_popular" }, h("p", null, "Or try popular queries:"),
      popular.map((p) => h("a", { href: "#", key: p.search, onclick: act({ query: p.search }) }, p.search))) : null));
}
function pagination() {
  const { nbPages } = results, page = settings.page;
  if (!nbPages) return null;
  const pages = Array.from({ length: Math.abs(nbPages - 1) }, (_, i) => i + 1);
  const item = (key, cls, to, label) => h("li", { key, class: cls }, h("button", { onclick: to === null ? null : () => setSettings({ page: to }) }, label));
  return h("ul", { class: "Pagination" },
    page !== 0 && item("first", "Pagination_item Pagination_previous", 0, icon("chevL")),
    (page > 0 ? pages.slice(0, page).slice(-5) : []).map((p) => item("p" + p, "Pagination_item", p - 1, p)),
    item("cur", "Pagination_item Pagination_item-current", null, page + 1),
    pages.slice(page, page + 5).map((p) => item("p" + p, "Pagination_item", p, p + 1)),
    page !== nbPages - 1 && nbPages > 5 && item("last", "Pagination_item Pagination_next", pages.length, icon("chevR")));
}

// ---------- date picker ----------
let DEFAULT_FROM, DEFAULT_TO; // fixed when the picker is first opened, as the original's lazy module does
const utcShift = (d) => new Date(d.getTime() + d.getTimezoneOffset() * 60000);
const dayStart = (d) => new Date(d).setHours(0, 0, 0, 0);
const sameDay = (a, b) => !!a && !!b && a.toDateString() === b.toDateString();
function datePicker() {
  if (!DEFAULT_TO) { DEFAULT_TO = new Date(); DEFAULT_FROM = new Date(new Date().setDate(new Date().getDate() - 7)); }
  const parse = (v, def) => v ? new Date(parseInt(v) * 1000) : def;
  const p = view.picker || (view.picker = {
    from: parse(settings.dateStart, DEFAULT_FROM), to: parse(settings.dateEnd, DEFAULT_TO), entered: parse(settings.dateEnd, DEFAULT_TO),
    month: new Date(new Date().getFullYear(), new Date().getMonth(), 1, 12), focusDay: null,
  });
  const first = (from, to, day) => !from || dayStart(day) < dayStart(from) || (from && to);
  const update = (o) => { Object.assign(p, o); render(); };
  const onDay = (day) => {
    if (p.from && p.to && day >= p.from && day <= p.to) return update({ from: null, to: null, entered: null });
    const d = utcShift(day);
    update(first(p.from, p.to, day) ? { from: d, to: null, entered: d } : { to: d, entered: d });
  };
  const close = () => { view.pickerOpen = false; view.picker = null; render(); };
  view.closePicker = close;
  const apply = (from, to) => setSettings({ dateStart: String(Math.round(from.getTime() / 1000)), dateEnd: String(Math.round(to.getTime() / 1000)) });
  const move = (months) => { p.month = new Date(p.month.getFullYear(), p.month.getMonth() + months, 1, 12); render(); };
  const y = p.month.getFullYear(), m = p.month.getMonth(), count = new Date(y, m + 1, 0).getDate(), lead = new Date(y, m, 1).getDay();
  const today = new Date();
  const focusDay = (n) => { const d = new Date(y, m, n, 12); if (d.getMonth() !== m) move(d < p.month ? -1 : 1); const el = document.querySelector(`.DayPicker-Day[aria-label="${d.toDateString()}"]`); if (el) el.focus(); };
  const cell = (n) => {
    if (n < 1 || n > count) return h("div", { class: "DayPicker-Day" + (dayStart(new Date(y, m, n, 12)) > dayStart(today) ? " DayPicker-Day--disabled" : "") + " DayPicker-Day--outside", "aria-disabled": "true" });
    const d = new Date(y, m, n, 12), mods = [];
    const inRange = p.from && p.entered && dayStart(d) > dayStart(p.from) && dayStart(d) < dayStart(p.entered);
    const selected = sameDay(d, p.from) || inRange || sameDay(d, p.entered);
    const disabled = dayStart(d) > dayStart(today);
    if (sameDay(d, p.from)) mods.push("start");
    if (sameDay(d, p.entered)) mods.push("end");
    if (selected) mods.push("selected");
    if (sameDay(d, today)) mods.push("today");
    if (disabled) mods.push("disabled");
    const click = () => onDay(d);
    return h("div", {
      class: ["DayPicker-Day", ...mods.map((x) => "DayPicker-Day--" + x)].join(" "), tabindex: n === 1 ? "0" : "-1", role: "gridcell",
      "aria-label": d.toDateString(), "aria-disabled": String(disabled), "aria-selected": String(selected), onclick: click,
      onmouseenter: () => { if (!first(p.from, p.to, d)) update({ entered: d }); },
      onkeydown: (e) => {
        const step = { ArrowLeft: -1, ArrowRight: 1, ArrowUp: -7, ArrowDown: 7 }[e.key];
        if (step) { e.preventDefault(); e.stopPropagation(); focusDay(n + step); }
        else if (e.key === "Enter" || e.key === " ") { e.preventDefault(); e.stopPropagation(); click(); }
      },
    }, n);
  };
  const weeks = Math.ceil((lead + count) / 7);
  const nav = (cls, label, by) => h("span", { tabindex: "0", role: "button", "aria-label": label, class: "DayPicker-NavButton DayPicker-NavButton--" + cls, onclick: () => move(by), onkeydown: (e) => { if (e.key === "Enter" || e.key === " ") { e.preventDefault(); move(by); } } });
  const field = (id, label, key, def) => h("div", null, h("label", { for: id }, label),
    h("input", { id, type: "date", placeholder: label + " date", value: isoDay(p[key] || def), oninput: (e) => update({ [key]: e.currentTarget.value ? new Date(e.currentTarget.value) : null }) }));
  return h("div", { class: "DatePicker DatepickerAnimation-appear-done DatepickerAnimation-enter-done", id: "datepicker" },
    h("div", { class: "DatePicker-container" },
      h("div", { class: "DayPicker Range", lang: "en" },
        h("div", { class: "DayPicker-wrapper", tabindex: "0", onkeydown: (e) => { if (e.target === e.currentTarget && (e.key === "ArrowLeft" || e.key === "ArrowRight")) { e.preventDefault(); move(e.key === "ArrowLeft" ? -1 : 1); } } },
          h("div", { class: "DayPicker-NavBar" }, nav("prev", "Previous Month", -1), nav("next", "Next Month", 1)),
          h("div", { class: "DayPicker-Months" }, h("div", { class: "DayPicker-Month", role: "grid" },
            h("div", { class: "DayPicker-Caption", role: "heading", "aria-live": "polite" }, h("div", null, MONTHS[m] + " " + y)),
            h("div", { class: "DayPicker-Weekdays", role: "rowgroup" }, h("div", { class: "DayPicker-WeekdaysRow", role: "row" },
              ["Sunday", "Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday"].map((d) => h("div", { class: "DayPicker-Weekday", role: "columnheader" }, h("abbr", { title: d }, d.slice(0, 2)))))),
            h("div", { class: "DayPicker-Body", role: "rowgroup" }, Array.from({ length: weeks }, (_, w) =>
              h("div", { class: "DayPicker-Week", role: "row" }, Array.from({ length: 7 }, (_, i) => cell(w * 7 + i - lead + 1)))))))) ),
      h("form", { class: "DatePicker_form", action: "", onsubmit: (e) => { e.preventDefault(); apply(p.from, p.to); } },
        h("fieldset", null,
          h("h3", null, icon("calendar"), "Custom Date Range"),
          field("from", "From", "from", DEFAULT_FROM), field("to", "To", "to", DEFAULT_TO),
          h("div", { class: "DatePicker_actions" },
            h("button", { type: "button", onclick: close }, icon("xcircle"), " Cancel"),
            h("button", { type: "submit", disabled: !p.from, onclick: (e) => { e.preventDefault(); const from = p.from || DEFAULT_FROM, to = p.to || DEFAULT_TO; close(); apply(from, to); } }, "Apply"))))));
}
document.addEventListener("mousedown", (e) => {
  const el = document.getElementById("datepicker");
  if (el && !el.contains(e.target)) view.closePicker();
});

// ---------- filters ----------
const TYPES = [["all", "All"], ["story", "Stories"], ["comment", "Comments"], ["ask_hn", "Ask HN"], ["show_hn", "Show HN"], ["launch_hn", "Launch HN"], ["job", "Jobs"], ["poll", "Polls"]];
const SORTS = [["byPopularity", "Popularity"], ["byDate", "Date"]];
const TIMES = [["all", "All time"], ["last24h", "Last 24h"], ["pastWeek", "Past Week"], ["pastMonth", "Past Month"], ["pastYear", "Past Year"], ["custom", "Custom range"]];
const labelOf = (list, v) => (list.find((x) => x[0] === v) || [])[1] || null;
function filters() {
  const { type, sort, dateRange, dateStart, dateEnd } = settings, byDateOnly = type === "comment" || type === "job";
  const box = (text, ...c) => h("span", { class: "SearchFilters_filterContainer" }, h("span", { class: "SearchFilters_text" }, text), ...c);
  const closeMenu = () => { view.menu = false; };
  return [h("div", { class: "SearchFilters container" },
    h("button", { class: "SearchFilters_menuButton", onclick: () => { view.menu = !view.menu; render(); } }, icon("menu")),
    h("div", { class: "SearchFilters_filters" },
      box("Search", dropdown("type", { value: type, items: TYPES, selected: labelOf(TYPES, type), onChange: (v) => setSettings(v === "comment" || v === "job" ? { type: v, sort: "byDate" } : { type: v }) })),
      box("by", dropdown("sort", { value: sort, items: byDateOnly ? SORTS.slice(1) : SORTS, selected: labelOf(SORTS, sort), onChange: (v) => setSettings({ sort: v }) })),
      box("for", dropdown("date", {
        value: dateRange,
        items: TIMES,
        selected: dateRange === "custom" && dateEnd && dateStart ? [formatDay(dateStart), icon("right"), formatDay(dateEnd)] : labelOf(TIMES, dateRange),
        onChange: (v) => { if (v === "custom") view.pickerOpen = true; setSettings({ dateRange: v }); },
      }), view.pickerOpen ? datePicker() : null)),
    h("div", { class: "SearchFilters_meta" },
      h("p", { class: "SearchFilters_engineProcessingTime" }, Number(results.nbHits).toLocaleString(), " ", Math.abs(results.nbHits) === 1 ? "result" : "results", " (", results.processingTimeMS / 1000, " seconds)"),
      share("share", null))),
  view.menu && h("div", { class: "SearchFilters_menu SearchMenuAnimation-appear-done SearchMenuAnimation-enter-done" },
    navList(closeMenu), starredList(closeMenu),
    h("ul", null, h("li", { class: "SearchFilters_theme" }, themeSwitch(), " Theme")))];
}

// ---------- views ----------
function searchView() {
  const nav = NAV.find((x) => x[2] === location.pathname);
  const logo = "/public/" + (settings.style !== "default" && settings.theme === "dark" ? "0d4ff4e4ca7b40b36412053440c91fcb.svg" : "38a9c67b12016b52267071c530ff2e78.svg");
  const params = parseQuery(location.search);
  view.nextStories = new Map();
  const list = results.hits && results.hits.map((hit) => story(hit, params));
  view.stories = view.nextStories;
  for (const k of Object.keys(view.dd)) if (k.startsWith("share:") && !view.stories.has(k.slice(6))) delete view.dd[k];
  return [nav ? nav[1] + " | Search powered by Algolia" : "HN Search powered by Algolia", h("div", { class: "container" },
    header(
      h("div", { class: "SearchHeader_container" },
        h("span", { class: "SearchIcon" }, icon("search")),
        h("input", {
          type: "search", value: settings.query, placeholder: "Search stories by title, url or author", class: "SearchInput",
          oninput: (e) => setSettings({ query: e.currentTarget.value, prefix: true, page: 0 }),
          onkeyup: (e) => { if (e.keyCode === 13) setSettings({ prefix: false }); },
        }),
        h("div", { class: "PoweredBy" }, h("span", null, "Search by"),
          h("a", { href: "https://www.algolia.com/developers/?utm_source=hackernews&utm_medium=referral", title: "Realtime Search Engine", target: "_blank" }, h("img", { src: logo, alt: "Algolia Logo" })))),
      h("div", { class: "SearchHeader_settings" }, link("/settings", null, icon("settings")))),
    filters(),
    h("section", { class: "SearchResults" },
      results.hits !== null && !results.hits.length && !loading ? noResults() : null,
      h("div", { class: "SearchResults_container" }, list)),
    settings.style === "experimental" && sidebar(),
    pagination(),
    footer())];
}

const FIELDS = ["login", "hitsPerPage", "style", "defaultType", "defaultSort", "defaultDateRange", "storyText", "authorText", "typoTolerance", "showThumbnails"];
const fromSettings = () => Object.fromEntries(FIELDS.map((k) => [k, settings[k]]));
function settingsView() {
  if (!view.form) view.form = { dirty: false, ...fromSettings() };
  else if (view.formOf !== settings) view.form = { dirty: view.form.dirty, ...fromSettings() };
  view.formOf = settings;
  const f = view.form;
  const set = (o) => { view.form = { ...view.form, ...o, dirty: true }; render(); };
  const row = (id, label, control) => h("div", { class: "Settings_row" }, h("label", { for: id }, label), h("div", { class: "Settings_inputContainer" }, control));
  const select = (id, key, options, conv) => h("select", { id, value: String(f[key]), onchange: (e) => set({ [key]: conv ? conv(e.currentTarget.value) : e.currentTarget.value }) },
    options.map(([value, text]) => h("option", { value }, text)));
  const check = (id, key) => h("input", { type: "checkbox", id, checked: !!f[key], onchange: (e) => set({ [key]: e.currentTarget.checked }) });
  const group = (title, ...rows) => h("fieldset", { class: "Settings_fieldset" }, h("h2", { class: "Settings_display" }, title), ...rows);
  return ["HN Search | Settings", h("div", { class: "container" },
    header(h("div", { class: "SearchHeader_settings" }, link("/", { class: "SearchHeader_back" }, icon("left"), "Back"))),
    h("div", { class: "SearchFilters container SearchFilters-settings" }, h("p", { class: "SearchFilters_settings" }, "Settings")),
    settings.style === "experimental" && sidebar(),
    h("section", { class: "Settings" },
      h("form", {
        onsubmit: (e) => {
          e.preventDefault();
          const { dirty, ...other } = view.form;
          view.form = { ...other, dirty: false };
          setSettings(other);
        },
      },
        group("Display options",
          f.style === "experimental" && row("login", "Show thumbnails", check("showThumbnails", "showThumbnails")),
          row("style", "Style", select("style", "style", [["default", "Default"], ["experimental", "Experimental"]])),
          row("hits-per-page", "Hits per page", select("hits-per-page", "hitsPerPage", [10, 20, 30, 50].map((n) => [n, n]), (v) => parseInt(v)))),
        group("Ranking options",
          row("style", "Default Type", select("default-type", "defaultType", TYPES)),
          row("default-sort", "Default Sort", select("default-sort", "defaultSort", [["byDate", "Date"], ["byPopularity", "Popular"]])),
          row("default-date-range", "Default date range", select("default-date-range", "defaultDateRange", [["last24h", "Last 24h"], ["pastWeek", "Last week"], ["pastMonth", "Last month"], ["pastYear", "Last year"], ["all", "Forever"]])),
          row("story-text", "Use the story text for search", check("story-text", "storyText")),
          row("use-author-name", "Use the author's username for search", check("use-author-name", "authorText")),
          row("typo-tolerance", "Typo-tolerance", check("typo-tolerance", "typoTolerance"))),
        f.style === "experimental" && group("Your options",
          row("login", "Your HN login", h("input", { id: "login", type: "text", value: f.login === undefined ? "" : f.login, oninput: (e) => set({ login: e.currentTarget.value }) }))),
        h("div", { class: "Settings_actions" }, h("button", { disabled: !f.dirty }, "Apply")))),
    footer())];
}

// static text pages, loaded only when visited
let pages = null, pagesAsked = false;
const fromJson = (n) => {
  if (typeof n === "string") return n;
  const [t, a, ...c] = n;
  const p = { ...a };
  if (t === "a" && p.href === "/") p.onclick = follow("/");
  return h(t, p, ...c.map(fromJson));
};
function textView(key, title) {
  if (!pages && !pagesAsked) { pagesAsked = true; fetch("/pages.json").then((r) => r.json()).then((p) => { pages = p; render(); }); }
  return [title + " | HN Search powered by Algolia", pages && h("div", { class: "container" },
    header(),
    h("div", { class: "SearchFilters container SearchFilters-" + title }, h("p", { class: "SearchFilters_settings" }, title)),
    h("section", { class: "Layout Layout-" + title }, pages[key].map(fromJson)),
    footer())];
}

function route() {
  const path = location.pathname.toLowerCase();
  if (path === "/settings" || path === "/settings/") return "settings";
  for (const [prefix, key] of [["/about", "about"], ["/api", "api"], ["/cool_apps", "cool"], ["/help", "help"]])
    if (path === prefix || path.startsWith(prefix + "/")) return key;
  return "search";
}

const root = document.getElementById("root");
const wrapper = root.appendChild(document.createElement("div"));
let searched = null, scrolledFor, titleFrame;
const visited = new Set();
function render() {
  const name = route();
  if (!view || view.name !== name) {
    // the original loads each page's code on first use; coming from another text page this leaves the scroll at the top
    const text = (n) => n && n !== "search" && n !== "settings";
    if (view && text(view.name) && text(name) && !visited.has(name)) scrollTo(0, 0);
    visited.add(name);
    view = { name, dd: {}, stories: new Map(), menu: false, pickerOpen: name === "search" && settings.dateRange === "custom" && !settings.dateEnd && !settings.dateStart, picker: null };
    searched = null; scrolledFor = undefined;
    wrapper.textContent = "";
  }
  const [title, tree] = name === "search" ? searchView() : name === "settings" ? settingsView()
    : textView(name, { about: "About", api: "HN Search API", cool: "Cool Apps", help: "Help" }[name]);
  const cls = [settings.style, settings.theme].filter(Boolean).join(" ");
  if (wrapper.className !== cls) wrapper.className = cls;
  patch(wrapper, [tree]);
  // like the original's head manager: the title follows on the next frame
  cancelAnimationFrame(titleFrame);
  titleFrame = requestAnimationFrame(() => { if (document.title !== title) document.title = title; });
  if (name !== "search") return;
  if (scrolledFor !== results) { scrolledFor = results; document.scrollingElement.scrollTop = 0; }
  if (!searched || searched[0] !== settings || searched[1] !== location.pathname) {
    searched = [settings, location.pathname];
    const story = /^\/story\/([^/]+)/i.exec(location.pathname);
    const done = search();
    if (story) done.then(() => fetchComments(story[1]));
  }
}
addEventListener("popstate", render);
render();
})();
