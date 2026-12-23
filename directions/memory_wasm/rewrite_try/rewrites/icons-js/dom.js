import S from "./svg.js";
export { S };
export const $ = (sel, el = document) => el.querySelector(sel);
/** h("div", {class, ...attributes, onclick}, ...children) */
export function h(tag, props = {}, ...kids) {
  const el = document.createElement(tag);
  for (const [k, v] of Object.entries(props)) {
    if (v === undefined || v === null || v === false) continue;
    if (k.startsWith("on")) el.addEventListener(k.slice(2), v);
    else el.setAttribute(k, v === true ? "" : v);
  }
  el.append(...kids.flat().filter((c) => c !== null && c !== undefined && c !== false && c !== ""));
  return el;
}
const templates = new Map();
export function svg(name, attrs = {}) {
  let t = templates.get(name);
  if (!t) { t = document.createElement("template"); t.innerHTML = S[name]; templates.set(name, t); }
  const el = t.content.firstChild.cloneNode(true);
  for (const [k, v] of Object.entries(attrs)) v === null ? el.removeAttribute(k) : el.setAttribute(k, v);
  return el;
}
export function shape(paths, attrs) {
  const NS = "http://www.w3.org/2000/svg", el = document.createElementNS(NS, "svg");
  for (const [k, v] of Object.entries(attrs)) el.setAttribute(k, v);
  for (const d of paths) { const p = document.createElementNS(NS, "path"); p.setAttribute("d", d); el.append(p); }
  return el;
}
/** Copies the way the original does: through a hidden textarea and execCommand. */
export function copyText(text) {
  const t = h("textarea", { readonly: true, style: "all:unset;contain:strict;position:absolute;left:-9999px;width:2em;height:2em;font-size:12pt;white-space:pre" });
  t.value = text;
  const active = document.activeElement, sel = document.getSelection(), range = sel.rangeCount > 0 && sel.getRangeAt(0);
  document.body.append(t);
  t.select(); t.selectionStart = 0; t.selectionEnd = text.length;
  let ok = false;
  try { ok = document.execCommand("copy"); } catch {}
  t.remove();
  if (range) { sel.removeAllRanges(); sel.addRange(range); }
  active?.focus?.();
  return ok;
}
