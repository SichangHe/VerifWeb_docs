/* Brings the server-rendered page to life without a framework. build.mjs writes the page: it marks the parts that need script
 * with data-i (the former "islands"), video settings with data-v and markup that only the client renders in <template id="t-*">. */
"use strict";
const $ = (s, r = document) => r.querySelector(s), $$ = (s, r = document) => [...r.querySelectorAll(s)];
const on = (t, e, f, o) => t.addEventListener(e, f, o);
const C = JSON.parse($("#data").textContent); $("#data").remove();
const tpl = (id) => $(`#t-${id}`)?.content.firstElementChild?.cloneNode(true);
const cookie = (name) => document.cookie.split("; ").find((c) => c.startsWith(name + "="))?.slice(name.length + 1) ?? null;
const attr = (el, o) => { for (const [k, v] of Object.entries(o)) v === null ? el.removeAttribute(k) : el.getAttribute(k) !== String(v) && el.setAttribute(k, v); };
/** Watches elements with one observer per set of options. */
const watcher = (options) => {
  const fns = new WeakMap(), io = new IntersectionObserver((es) => { for (const e of es) fns.get(e.target)?.(e); }, options);
  return { add: (el, f) => { fns.set(el, f); io.observe(el); }, remove: (el) => io.unobserve(el) };
};
/* ---- page view id and the links that carry it ---- */
const pageViewId = new Date().getTime().toString(36) + "xxxxxxxxxxxx".replace(/x/g, () => Math.floor(Math.random() * 36).toString(36));
const subscriptionLinks = () => {
  for (const a of $$('a[href*="PrintSubscriptionsHeaderLink"]')) {
    const href = a.getAttribute("href"), d = JSON.parse(decodeURIComponent(href.split("acquisitionData=")[1].split("&")[0]));
    const data = { source: d.source, componentId: d.componentId, componentType: d.componentType, referrerPageviewId: pageViewId, referrerUrl: location.origin + location.pathname };
    a.setAttribute("href", `${href.split("?")[0]}?REFPVID=${pageViewId}&INTCMP=undefined&acquisitionData=${encodeURIComponent(JSON.stringify(data))}`);
  }
};
/* ---- "Hide"/"Show" on sections: the original offers it to signed-in readers only and remembers the choice ---- */
const stored = (key) => { try { return JSON.parse(localStorage.getItem(key)).value; } catch { return undefined; } };
const signedIn = () => {
  try { return !!stored("gu.id_token").idToken && JSON.parse(atob(stored("gu.access_token").accessToken.split(".")[1].replace(/-/g, "+").replace(/_/g, "/"))).exp * 1000 > Date.now(); } catch { return false; }
};
const showHide = () => {
  if (!signedIn()) return;
  let prefs = stored("gu.prefs.container-states");
  if (!prefs || typeof prefs !== "object" || !Object.values(prefs).every((v) => typeof v === "string")) prefs = {};
  const toggle = (id, button) => {
    const close = button.getAttribute("aria-expanded") === "true", label = close ? "Show" : "Hide";
    prefs[id] = close ? "closed" : "opened";
    for (const el of [document.getElementById(id), document.getElementById(`${id}-carousel-navigation`)]) el?.classList.toggle("hidden", close);
    button.textContent = label; button.setAttribute("aria-expanded", String(!close));
    localStorage.setItem("gu.prefs.container-states", JSON.stringify({ value: prefs }));
  };
  for (const button of $$("[data-show-hide-button]")) {
    const id = button.getAttribute("data-show-hide-button");
    button.classList.remove("hidden"); button.onclick = () => toggle(id, button);
    if (prefs[id] === "closed") toggle(id, button);
  }
};
/* ---- sign-in link: the original waits for a support message that never comes without consent, then gives up after 2 s ---- */
const topBar = () => {
  const link = $("#t-signin")?.content, slot = $("[data-signin]");
  if (!link || !slot) return;
  slot.className = slot.dataset.signin; slot.removeAttribute("data-signin");
  setTimeout(() => slot.append(link.cloneNode(true)), 2000);
};
/* ---- menu ---- */
const menu = () => {
  const box = $("#header-nav-input-checkbox"), burger = $("#header-veggie-burger"), root = $("#header-expanded-menu-root"), news = $("#News-button");
  const items = $$(".selectableMenuItem"), second = $("#newsLinks > li:nth-of-type(2) > a");
  for (const column of ["News", "Opinion", "Sport", "Culture", "Lifestyle"]) {
    const b = $(`#${column}-button`);
    if (b) on(b, "keydown", (e) => { if (e.keyCode === 13 || e.keyCode === 32) { e.preventDefault(); $(`#${column}-checkbox-input`).click(); } });
  }
  if (!box) return;
  const toggle = () => box.click();
  on(box, "click", (e) => {
    if (box !== e.target) return;
    const open = box.checked;
    document.body.classList.toggle("nav-is-open");
    news.setAttribute("aria-expanded", String(open));
    items.forEach((i) => i.setAttribute("tabindex", open ? "0" : "-1"));
    if (open) (getComputedStyle(news).display === "none" ? second : news).focus();
  });
  on(burger, "keydown", (e) => { if (e.key === "Enter" || e.key === " ") { e.preventDefault(); toggle(); } });
  on(document, "keydown", (e) => { if (e.key === "Escape" && box.checked) { toggle(); burger.focus(); } });
  on(document, "mousedown", (e) => { if (box.checked && !root.contains(e.target) && !burger.contains(e.target)) toggle(); });
};
/* ---- edition dropdown ---- */
const edition = () => {
  const old = $("#checkbox-id-masthead-edition")?.parentElement, t = $("#t-edition")?.content;
  if (!old || !t) return;
  const nodes = [...t.cloneNode(true).children], [button, panel] = nodes;
  old.replaceWith(...nodes);
  const { openButton, openPanel } = C.edition, closedButton = button.className, closedPanel = panel.className;
  let open = false;
  const outside = (e) => { if (!button.contains(e.target)) { e.stopPropagation(); set(false); } };
  const escape = (e) => { if (e.code === "Escape") set(false); };
  const set = (v) => {
    open = v;
    button.className = v ? openButton : closedButton; panel.className = v ? openPanel : closedPanel; button.setAttribute("aria-expanded", String(v));
    for (const [type, f] of [["click", outside], ["keydown", escape]]) document[v ? "addEventListener" : "removeEventListener"](type, f);
  };
  on(button, "click", () => set(!open));
};
/* ---- focus rings are hidden after a mouse press until Tab ---- */
const focusStyles = () => {
  const root = document.documentElement, cls = "src-focus-disabled";
  const reset = () => { root.classList.remove(cls); root.removeEventListener("keydown", key); root.removeEventListener("mousedown", mouse); };
  const key = (e) => { if (e.which === 9) { reset(); on(root, "mousedown", mouse); } };
  const mouse = () => { reset(); root.classList.add(cls); on(root, "keydown", key); };
  on(root, "mousedown", mouse);
};
const editionBanner = () => {
  const banner = $('aside[data-component="edition-switcher-banner"]');
  if (!banner) return;
  const q = new URLSearchParams(location.search).get("edition-switcher-banner"), name = "gu_hide_edition_switcher_banner";
  if (q === "hide") document.cookie = `${name}=true; path=/; domain=.theguardian.com`;
  if (q === "unhide") document.cookie = `${name}=; path=/; domain=.theguardian.com; expires=Thu, 01 Jan 1970 00:00:01 GMT`;
  if (q === "hide" || (cookie(name) === "true" && q !== "unhide")) return banner.remove();
  on($('button[aria-label="Close banner"]', banner), "click", () => banner.remove());
};
const country = () => {
  const ok = (v) => /^[A-Z]{2}$/.test(v ?? "");
  let override = null;
  try { override = JSON.parse(localStorage.getItem("gu.geo.override"))?.value; } catch {}
  if (ok(override) || ok(cookie("GU_geo_country"))) return;
  fetch("https://api.nextgen.guardianapps.co.uk/geolocation").then((r) => r.json()).then(({ country: c }) => { if (ok(c)) document.cookie = `GU_geo_country=${c}; path=/; domain=.theguardian.com`; }).catch(() => {});
};
/* ---- ages of articles ---- */
const age = (then, now) => {
  const ms = now - then, [n, unit] = ms < 6e4 ? [ms / 1e3, "s"] : ms < 36e5 ? [ms / 6e4, "m"] : ms < 864e5 ? [ms / 36e5, "h"] : [ms / 864e5, "d"];
  const s = Math.round(n);
  if (s < 0) return "now";
  if (unit === "s") return s > 55 ? "1m ago" : s < 15 ? "now" : `${s}s ago`;
  if (unit === "m" && s > 55) return "1h ago";
  if (unit === "d" && n >= 7) return new Date(then).toLocaleString("en-GB", { day: "numeric", month: "short", year: "numeric" });
  return `${s}${unit} ago`;
};
const clocks = watcher(), timers = new WeakMap(), ticking = new WeakSet();
const showAge = (el) => {
  const then = Date.parse(el.getAttribute("datetime")), text = age(then, then + Math.floor((Date.now() - then) / 6e4) * 6e4);
  if (el.textContent !== text) el.textContent = text;
};
const tick = (el) => {
  if (ticking.has(el)) return;
  ticking.add(el); showAge(el);
  clocks.add(el, (e) => {
    clearInterval(timers.get(el));
    if (e.isIntersecting) { showAge(el); timers.set(el, setInterval(showAge, 6e4, el)); }
  });
};
/* ---- comment counts ---- */
let counts;
const fillCounts = (island) => {
  const slots = $$("[data-n]", island);
  if (!slots.length) return;
  counts ??= fetch(`${C.discussion}/getCommentCounts?${new URLSearchParams({ "short-urls": [...new Set($$("[data-discussion-id]").map((e) => e.dataset.discussionId))].sort().join(",") })}`).then((r) => (r.ok ? r.json() : {})).catch(() => ({}));
  counts.then((all) => {
    for (const el of slots) {
      const n = all[el.closest("[data-discussion-id]")?.dataset.discussionId];
      if (typeof n !== "number") continue;
      const whole = Math.floor(n), long = new Intl.NumberFormat("en-GB").format(whole);
      el.textContent = el.dataset.n === "long" ? long : whole > 1e4 ? `${Math.round(whole / 1e3)}k` : String(whole);
    }
  });
};
/* ---- carousels ---- */
const slide = (ul, dir) => ul.scrollBy({ left: dir * ($("li", ul)?.offsetWidth ?? 0), behavior: "smooth" });
const highlights = (island) => {
  const ul = $("ul", island), next = $('button[aria-label="Move highlight stories forwards"]', island)?.parentElement, prev = tpl("hl-prev");
  if (!ul || !next) return;
  const bar = next.parentElement;
  if (prev) on($("button", prev), "click", () => slide(ul, -1));
  on($("button", next), "click", () => slide(ul, 1));
  on(ul, "scroll", () => {
    const x = ul.scrollLeft, max = ul.scrollWidth - ul.clientWidth;
    if (prev) x > 0 ? !prev.isConnected && bar.prepend(prev) : prev.remove();
    x < max ? !next.isConnected && bar.append(next) : next.remove();
  });
};
const slideshow = (island) => {
  const ul = $("ul", island), lis = $$(":scope > li", ul), footer = $(".slideshow-carousel-footer", island);
  if (!footer) return;
  const [back, forth] = ["Previous slide", "Next slide"].map((l) => $(`button[aria-label="${l}"]`, footer));
  const enabled = forth.className, disabled = back.className, grid = $("span", footer).parentElement, dots = [...grid.children];
  const [plain, active, small, gone] = C.dots, n = dots.length, half = 2;
  const button = (b, yes) => { b.className = yes ? enabled : disabled; b.disabled = !yes; };
  const update = () => {
    const x = ul.scrollLeft, max = ul.scrollWidth - ul.clientWidth, w = $("li", ul)?.offsetWidth ?? 0, t = Math.round(x / w);
    button(back, x > w / 2); button(forth, x < max - w / 2);
    lis.forEach((li, i) => attr(li, { "aria-hidden": i !== t, inert: i === t ? null : "" }));
    dots.forEach((dot, e) => {
      let cls = t === e ? active : plain;
      if (n > 5 && t !== e) {
        if ((e === 4 && t < half) || (e === n - 5 && t >= n - half - 1) || (e === t + half && t >= half && t < n - half - 1) || (e === t - half && t > half && t <= n - half - 1)) cls = small;
        else if ((e === t + half + 1 && t >= half && t < n - half - 1) || (e === t - half - 1 && t > half && t <= n - half - 1)) cls = gone;
      }
      dot.className = cls;
    });
    if (n > 5) grid.style.transform = `translateX(${t < half ? 0 : t >= n - half ? `${-11 * (n - 5)}px` : `${-11 * (t - half)}px`})`;
  };
  on(back, "click", () => slide(ul, -1)); on(forth, "click", () => slide(ul, 1));
  let frame;
  on(ul, "scroll", () => { cancelAnimationFrame(frame); frame = requestAnimationFrame(update); });
};
/** Card rows: keyboard focus scrolls them; below tablet width they are announced as carousels. */
const cardRow = (island, kind) => {
  const ul = $("ul", island);
  if (!ul) return;
  const stacked = kind === "small";
  on(ul, "focusin", () => {
    const i = [...ul.children].findIndex((c) => c.contains(document.activeElement));
    if (i < 0) return;
    const w = $("li", ul)?.offsetWidth ?? 0, at = Math.round((ul.scrollLeft + w) / w), target = stacked ? Math.ceil((i + 1) / 2) : i + 1;
    if (target === at + 1) slide(ul, 1); else if (target === at - 1) slide(ul, -1);
  });
  const narrow = matchMedia("(max-width: 739.9px)"), section = island.closest('[id^="container-"]')?.id.slice(10);
  const roles = () => {
    const m = narrow.matches;
    attr(ul, { role: m ? "region" : null, "aria-roledescription": m ? "carousel" : null, "aria-labelledby": m && section ? `${section}-title` : null, "aria-live": m ? "polite" : null });
    for (const li of ul.children) attr(li, { role: m ? "group" : null, "aria-roledescription": m ? "slide" : null });
  };
  roles(); on(narrow, "change", roles);
};
/* ---- self-hosted videos, in the two styles on this page: "Loop" (click to pause, sound button) and "Cinemagraph" (no controls) ---- */
const halfSeen = watcher({ threshold: 0.5 });
const PLAY_WITH_AUDIO = "self-hosted-video:play-with-audio";
const video = (island) => {
  const p = JSON.parse(island.dataset.v), el = $("video", island), box = $(".controls-container", island), frame = el.closest("figure").firstElementChild;
  const loop = p.style === "Loop";
  let state = "NOT_STARTED", canPlay = false, inView = null, muted = true, restored = false, allow = false, sound = null, playIcon = $(".play-pause-icon", box);
  const set = (s) => { if (state !== s) { state = s; update(); } };
  const mute = (v) => { if (muted !== v) { muted = v; update(); } };
  const pause = (s) => { if (s === "PAUSED_BY_INTERSECTION_OBSERVER") muted = true; state = s; el.pause(); update(); };
  const play = () => el.play()?.then(() => set("PLAYING")).catch(() => { state = "PAUSED_BY_BROWSER"; update(); });
  const toggle = () => { if (state === "PLAYING") { if (inView === true) pause("PAUSED_BY_USER"); } else play(); };
  const posterUrl = () => {
    const wide = matchMedia("(min-width: 740px)").matches, width = wide ? frame.closest("figure")?.offsetWidth ?? 940 : 465;
    const u = new URL(p.poster), source = u.hostname.split(".")[0];
    const path = source === "uploads" ? "uploads" : source.startsWith("static") ? "static" : source === "sport" ? "sport" : "media";
    return `https://i.guim.co.uk/img/${path}${u.pathname}?${new URLSearchParams({ width, dpr: devicePixelRatio >= 2 ? 2 : 1, s: "none", crop: p.posterRatio })}`;
  };
  const icons = () => {
    const wantPlay = loop && (state === "PAUSED_BY_USER" || state === "PAUSED_BY_BROWSER" || state === "ENDED" || (state === "NOT_STARTED" && !allow));
    if (wantPlay && !playIcon) {
      playIcon = tpl("play");
      if (playIcon) { on(playIcon, "click", toggle); box.prepend(playIcon); }
    } else if (!wantPlay && playIcon) { playIcon.remove(); playIcon = null; }
    const wantSound = loop && p.audio && state !== "NOT_STARTED", kind = muted ? "unmute" : "mute";
    if (!wantSound) { sound?.remove(); sound = null; return; }
    if (!sound) sound = soundButton(kind);
    else if (sound.dataset.kind !== kind) { // the same button stays, so that it keeps the focus without scrolling to it
      const fresh = tpl(kind);
      if (fresh) { sound.firstElementChild.replaceChildren(...fresh.firstElementChild.childNodes); sound.dataset.kind = kind; }
    }
  };
  const soundButton = (kind) => {
    const d = tpl(kind);
    if (!d) return null;
    d.dataset.kind = kind;
    on(d.firstElementChild, "click", (e) => {
      e.stopPropagation();
      if (muted) { document.dispatchEvent(new CustomEvent(PLAY_WITH_AUDIO, { detail: { uniqueId: p.id } })); mute(false); } else mute(true);
    });
    box.append(d);
    return d;
  };
  const update = () => {
    if (canPlay && allow && inView === true && (state === "NOT_STARTED" || state === "PAUSED_BY_INTERSECTION_OBSERVER" || (restored && state === "PAUSED_BY_BROWSER"))) { restored = false; play(); }
    else if (state === "PLAYING" && inView === false) return pause("PAUSED_BY_INTERSECTION_OBSERVER");
    if (el.muted !== muted) el.muted = muted;
    icons();
  };
  if (playIcon) on(playIcon, "click", toggle);
  halfSeen.add(frame,(e) => { if (inView !== e.isIntersecting) { inView = e.isIntersecting; update(); } });
  for (const e of ["canplay", "canplaythrough"]) on(el, e, () => { if (!canPlay) { canPlay = true; update(); } });
  on(el, "ended", () => { if (state === "PLAYING") set("ENDED"); });
  if (loop) {
    on(el, "pause", () => { if (state !== "PAUSED_BY_USER" && state !== "PAUSED_BY_INTERSECTION_OBSERVER") pause("PAUSED_BY_BROWSER"); });
    on(el, "click", (e) => { e.preventDefault(); toggle(); });
    on(el, "keydown", (e) => {
      if (e.key === "Enter" || e.key === " ") { e.preventDefault(); toggle(); }
      else if (e.key === "Escape") pause("PAUSED_BY_USER");
      else if (e.key === "ArrowRight") el.currentTime = Math.min(el.currentTime + 1, el.duration);
      else if (e.key === "ArrowLeft") el.currentTime = Math.max(el.currentTime - 1, 0);
      else if (e.key === "m") mute(!muted);
    });
  }
  on(document, PLAY_WITH_AUDIO, (e) => { if (e.detail.uniqueId !== p.id) mute(true); });
  on(document, "youtube-video:play", () => mute(true));
  on(window, "pageshow", (e) => { if (e.persisted) { restored = true; muted = true; update(); } else restored = false; });
  on(document, "visibilitychange", () => { if (document.visibilityState === "visible") { restored = true; update(); } });
  // start: choose one file of each type by window width, then let the browser load it
  let pref;
  try { pref = JSON.parse(localStorage.getItem("gu.prefs.accessibility.autoplay-video"))?.value; } catch {}
  allow = !matchMedia("(prefers-reduced-motion: reduce)").matches && pref !== false;
  el.preload = allow ? "metadata" : "none";
  const chosen = [...new Set(p.sources.map((s) => s[1]))].map((type) => p.sources.filter((s) => s[1] === type).reduce((a, b) => (a[2] < innerWidth || b[2] < innerWidth ? (a[2] > b[2] ? a : b) : a[2] < b[2] ? a : b)));
  el.prepend(...chosen.map(([src, type]) => { const s = document.createElement("source"); attr(s, { src: src + "#t=0.001", type }); return s; }));
  el.muted = true;
  el.poster = posterUrl();
  update();
};
/* ---- YouTube: without consent the original shows the poster, and after a click a waiting placeholder; no player is loaded ---- */
const youtube = (island) => {
  const button = $("button", island), waiting = $("#t-yt-wait")?.content;
  if (button && waiting) on(button, "click", () => button.closest("gu-island > div > div").replaceChildren(waiting.cloneNode(true)));
};
const footerSupport = (island) => {
  if (cookie("gu_hide_support_messaging") || Date.now() - cookie("gu.contributions.contrib-timestamp") <= 90 * 864e5) return;
  const t = tpl("footer-support");
  if (t) island.append(t);
};
/* ---- the documentary promo ---- */
const promo = () => {
  const atom = $("#gv-atom-naza-launch-premiere"), v = atom && $("video", atom);
  if (!v) return;
  const reduce = matchMedia("(prefers-reduced-motion: reduce)"), still = reduce.matches || !!localStorage.getItem("gu.prefs.accessibility.flashing-elements");
  const run = () => (still ? v.pause() : v.play().catch(() => {}));
  v.muted = true;
  on(v, "playing", () => { v.dataset.playing = "true"; });
  on(v, "emptied", () => { delete v.dataset.playing; });
  on(reduce, "change", run);
  for (const width of new Set($$("source", v).map((s) => +/\d+/.exec(s.media)?.[0] || 0))) if (width) on(matchMedia(`(min-width: ${width}px)`), "change", () => { v.load(); run(); });
  run();
  for (const el of $$(".atom__laurels-wrapper, .atom__naza-lockup-wrapper", atom)) {
    const io = new IntersectionObserver(([e]) => { if (e && !e.isIntersecting && e.boundingClientRect.bottom > 0) return; el.dataset.focused = "true"; io.disconnect(); }, { rootMargin: "0px 0px -33% 0px" });
    el.dataset.focusReady = "true"; io.observe(el);
  }
  const cta = $(".atom__play-cta", atom), ring = cta?.firstElementChild;
  if (!ring) return;
  const burst = () => { ring.dataset.bursting = "true"; };
  const calm = () => {
    const spin = ring.getAnimations().find((a) => a instanceof CSSAnimation && a.animationName.endsWith("spin"));
    if (spin) {
      const m = new DOMMatrix(getComputedStyle(ring).transform), turn = (Math.atan2(m.b, m.a) / (2 * Math.PI) + 1) % 1;
      spin.currentTime = Number(spin.currentTime) + turn * Number(spin.effect.getComputedTiming().duration);
    }
    delete ring.dataset.bursting;
  };
  on(cta, "pointerenter", burst); on(cta, "pointerleave", calm);
  on(cta, "focus", () => { if (cta.matches(":focus-visible")) burst(); }); on(cta, "blur", calm);
};
/* ---- start: parts "when visible" come to life 100 px before they enter the viewport ---- */
const parts = { highlights, slideshow, small: (i) => cardRow(i, "small"), medium: (i) => cardRow(i, "medium"), video, youtube, support: footerSupport };
const near = watcher({ rootMargin: "100px" });
const revive = (island) => {
  parts[island.dataset.i]?.(island);
  $$("time[data-locale]", island).forEach(tick);
  fillCounts(island);
};
subscriptionLinks(); edition(); menu(); showHide(); topBar(); editionBanner(); promo(); country();
for (const island of $$("[data-i]")) near.add(island, (e) => { if (e.isIntersecting) { near.remove(island); revive(island); } });
(window.requestIdleCallback ?? setTimeout)(focusStyles, { timeout: 500 });
