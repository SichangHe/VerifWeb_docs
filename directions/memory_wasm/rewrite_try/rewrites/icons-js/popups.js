/* Menus, popovers and tooltips: hover and click opening, keyboard use, placement. */
import { h } from "./dom.js";
export const open = []; // open popups, oldest first
const TABBABLE = 'a[href],button:not([disabled]),input:not([tabindex="-1"]),[tabindex="0"]';
export const tabbables = (el) => [...el.querySelectorAll(TABBABLE)].filter((e) => e.checkVisibility() && e.tabIndex >= 0);
export function place(box, anchor, { side = "bottom", align = "center", offset = 4 }) {
  const a = anchor.getBoundingClientRect(), vw = document.documentElement.clientWidth, vh = innerHeight, rtl = document.documentElement.dir === "rtl";
  box.style.cssText = `position:fixed;top:0;left:0;--anchor-width:${a.width}px;--anchor-height:${a.height}px;--available-width:${vw - 10}px`;
  const room = { bottom: vh - a.bottom - offset - 5, top: a.top - offset - 5, left: a.left - offset - 5, right: vw - a.right - offset - 5 };
  const pop = box.firstElementChild, vertical = side === "bottom" || side === "top";
  box.style.setProperty("--available-height", `${vertical ? room[side] : vh - 10}px`);
  const opposite = { bottom: "top", top: "bottom", left: "right", right: "left" }[side];
  let size = box.getBoundingClientRect();
  const natural = vertical ? pop.scrollHeight : box.offsetWidth;
  if (natural > room[side] && room[opposite] > room[side]) { side = opposite; if (vertical) box.style.setProperty("--available-height", `${room[side]}px`); }
  size = box.getBoundingClientRect();
  const w = size.width, hh = size.height;
  if (rtl && align !== "center") align = align === "end" ? "start" : "end";
  let x, y;
  if (side === "bottom" || side === "top") {
    x = align === "start" ? a.left : align === "end" ? a.right - w : a.left + (a.width - w) / 2;
    y = side === "bottom" ? a.bottom + offset : a.top - offset - hh;
    x = Math.max(5, Math.min(x, vw - 5 - w));
  } else {
    x = side === "left" ? a.left - offset - w : a.right + offset;
    y = a.top + (a.height - hh) / 2;
    y = Math.max(5, Math.min(y, vh - 5 - hh));
  }
  box.style.transform = `translate(${Math.round(x)}px,${Math.round(y)}px)`;
  pop.style.setProperty("--transform-origin", side === "top" ? "bottom" : "top");
  pop.setAttribute("data-side", side);
}
const DELAYS = { menu: 100, popover: 100, tooltip: 600 };
/** Makes `trigger` open a popup. o: {kind, build(close) -> element, side, align, offset, hover, delay} */
export function popup(trigger, o) {
  const self = { trigger, o, box: null, el: null, by: null, at: 0, timer: 0, parent: null };
  const hover = o.hover ?? o.kind !== "dialog";
  const stop = () => clearTimeout(self.timer);
  self.show = (by) => {
    stop();
    if (self.box) return;
    self.parent = [...open].reverse().find((p) => p.el.contains(trigger)) ?? null;
    self.by = by; self.at = Date.now();
    self.el = o.build(() => self.close(true));
    self.box = h("div", {}, h("div", { class: "ui-positioner" }, self.el));
    const positioner = self.box.firstChild;
    self.el.setAttribute("data-open", "");
    document.body.append(self.box);
    place(positioner, o.anchor?.() ?? trigger, o);
    open.push(self);
    if (o.kind !== "tooltip") {
      trigger.setAttribute("aria-expanded", "true"); trigger.setAttribute("data-popup-open", "");
      self.el.addEventListener("keydown", (e) => keys(e, self));
      if (o.kind === "menu") self.el.addEventListener("pointermove", (e) => highlight(self, e.target.closest(".ui-menu-item"), self.el.contains(document.activeElement)));
      if (by !== "hover") focusIn(self, by);
    }
    positioner.addEventListener("pointerenter", stop);
    positioner.addEventListener("pointerleave", leave);
  };
  self.close = (refocus) => {
    stop();
    if (!self.box) return;
    for (const child of open.filter((p) => p.parent === self)) child.close(false);
    open.splice(open.indexOf(self), 1);
    self.box.remove(); self.box = self.el = null;
    if (o.kind !== "tooltip") {
      trigger.setAttribute("aria-expanded", "false"); trigger.removeAttribute("data-popup-open");
      if (refocus) trigger.focus();
    }
  };
  const leave = () => {
    stop();
    if (self.box && (self.by === "hover" || o.kind === "tooltip") && !open.some((p) => p.parent === self && p.by !== "hover")) self.timer = setTimeout(() => self.close(false), o.kind === "tooltip" ? 0 : 100);
  };
  if (hover) {
    trigger.addEventListener("pointerenter", (e) => { if (e.pointerType !== "touch") { stop(); if (!self.box) self.timer = setTimeout(() => self.show("hover"), o.delay ?? DELAYS[o.kind]); } });
    trigger.addEventListener("pointerleave", leave);
  }
  const press = (e) => {
    stop();
    if (!self.box) return self.show(e.detail === 0 ? "key" : "click");
    if (self.by === "hover" && Date.now() - self.at < 500) { self.by = "click"; focusIn(self, "click"); }
    else self.close(e.detail === 0);
  };
  if (o.kind === "tooltip") {
    trigger.addEventListener("pointerdown", () => self.close(false));
    trigger.addEventListener("pointerdown", stop);
    trigger.addEventListener("keydown", (e) => { if (e.key === "Enter") self.close(false); });
    trigger.addEventListener("focusin", () => { if (trigger.matches(":focus-visible")) self.show("key"); });
    trigger.addEventListener("focusout", (e) => { if (!trigger.contains(e.relatedTarget)) self.close(false); });
  } else if (o.kind === "menu") {
    trigger.addEventListener("mousedown", (e) => { if (e.button === 0) { e.preventDefault(); press(e); } });
    trigger.addEventListener("click", (e) => { if (e.detail === 0) press(e); });
    trigger.addEventListener("keydown", (e) => { if (e.key === "ArrowDown" || e.key === "ArrowUp") { e.preventDefault(); self.show("key"); } });
  } else trigger.addEventListener("click", press);
  return self;
}
const items = (self) => [...self.el.querySelectorAll(".ui-menu-item")];
function highlight(self, item, focus) {
  if (!item) return;
  for (const i of items(self)) i.toggleAttribute("data-highlighted", i === item);
  if (focus && document.activeElement !== item) item.focus();
}
function focusIn(self, by) {
  if (self.o.kind === "menu") {
    if (by === "key") highlight(self, items(self)[0], true);
    else self.el.focus({ preventScroll: true });
  } else (tabbables(self.el)[0] ?? self.el).focus({ preventScroll: true });
}
function keys(e, self) {
  const menu = self.o.kind === "menu";
  if (menu && (e.key === "ArrowDown" || e.key === "ArrowUp")) {
    e.preventDefault(); e.stopPropagation();
    const all = items(self), i = all.indexOf(document.activeElement), d = e.key === "ArrowDown" ? 1 : -1;
    highlight(self, all[i < 0 ? (d > 0 ? 0 : all.length - 1) : (i + d + all.length) % all.length], true);
  } else if (menu && (e.key === "Enter" || e.key === " ") && document.activeElement.matches(".ui-menu-item")) {
    e.preventDefault(); e.stopPropagation(); document.activeElement.click();
  } else if (e.key === "Tab") {
    const all = menu ? [] : tabbables(self.el), at = all.indexOf(document.activeElement);
    if (!menu && (e.shiftKey ? at > 0 : at < all.length - 1)) return;
    e.stopPropagation();
    if (!menu && e.shiftKey) e.preventDefault();
    self.close(true); // the default action then moves on from the trigger
  }
}
document.addEventListener("pointerdown", (e) => {
  for (const p of [...open].reverse()) {
    const inside = (q) => q.el?.contains(e.target) || q.trigger.contains(e.target) || open.some((c) => c.parent === q && inside(c));
    if (p.box && p.o.kind !== "tooltip" && !inside(p)) p.close(false);
  }
}, true);
document.addEventListener("keydown", (e) => {
  if (e.key !== "Escape" || !open.length) return;
  e.preventDefault(); e.stopImmediatePropagation();
  const p = open.at(-1);
  p.close(p.el.contains(document.activeElement));
}, true);
