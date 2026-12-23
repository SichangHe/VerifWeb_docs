/* The floating, draggable share button. */
import { h, svg } from "./dom.js";
import { popup, open, place } from "./popups.js";
const SITE = "https://simpleicons.org";
const url = (base, params) => { const u = new URL(base); for (const [k, v] of Object.entries(params)) u.searchParams.set(k, v); return u.href; };
let tlds;
export default function share(app) {
  let x = 0, y = 0, dragged = false, panel = null;
  const wrap = h("div", { class: "react-draggable", style: "position:fixed;margin:64px 10px 10px;bottom:0;right:0;z-index:1001;transform:translate(0px,0px)" });
  const toggle = h("button", { type: "button", tabindex: 0, "aria-haspopup": "dialog", "aria-expanded": "false", class: "ui-share-toggle" });
  wrap.append(toggle);
  const label = () => {
    const opened = toggle.getAttribute("aria-expanded") === "true";
    toggle.setAttribute("aria-label", opened ? app.T().global.close : app.T().share.share);
    toggle.replaceChildren(opened ? svg("x", { "aria-hidden": "true" }) : svg("share"));
  };
  const entry = (name, icon, props, width = 18) => h(props.href ? "a" : "button", { "aria-label": name, class: "ui-share-item", type: props.href ? null : "button", rel: props.href ? "noopener nofollow noreferrer" : null, target: props.href ? "_blank" : null, ...props },
    h("span", { class: "ui-share-icon", style: width && `width:${width}px` }, icon));
  const tipped = (el) => { const span = h("span", { class: "ui-tooltip-trigger", tabindex: 0 }, el); popup(span, { kind: "tooltip", side: "top", offset: 6, build: () => h("div", { class: "ui-tooltip", "data-ui-theme": app.theme(), tabindex: -1 }, svg("qr")) }); return span; };
  const glyph = (name, color) => svg(name, app.theme() === "dark" ? { fill: app.iconFg() } : {});
  function mastodon() {
    const T = app.T();
    const field = h("input", { "aria-label": T.share.yourMastodonInstance, placeholder: T.share.yourMastodonInstance, value: "" });
    const go = h("a", { rel: "noopener nofollow noreferrer", target: "_blank", "aria-disabled": "true", class: "ui-button", "data-variant": "primary" }, T.share.share);
    go.addEventListener("click", (e) => { if (!go.hasAttribute("href")) e.preventDefault(); });
    field.addEventListener("input", async () => {
      tlds ??= new Set(await (await fetch("/data/tlds.json")).json());
      let href = "";
      try {
        const u = new URL("https://" + field.value.trim().replace(/^https?:\/\//, "")), parts = u.hostname.split("."), last = parts.pop();
        if (last && parts.length && tlds.has(last)) href = url(`https://${u.host}/share`, { text: fmtCount(), url: SITE });
      } catch {}
      go.setAttribute("aria-disabled", !href);
      href ? go.setAttribute("href", href) : go.removeAttribute("href");
    });
    return h("div", { class: "ui-mastodon-popup", role: "dialog", tabindex: -1, "aria-label": "Mastodon", "data-ui-overlay": "mastodon", "data-ui-theme": app.theme() }, field, go);
  }
  const fmtCount = () => app.T().share.actionIntentText.replace(/\{[^}]*\}/, String(Math.floor(app.count() / 100) * 100));
  function build() {
    const T = app.T(), text = fmtCount(), query = { title: text, url: SITE };
    let entries;
    if (T.code === "zh") entries = [
      tipped(entry("WeChat", glyph("wechat"), {}, 20)),
      entry("QQ", glyph("qq"), { href: url("https://connect.qq.com/widget/shareqq/index.html", query) }),
      entry("Weibo", glyph("weibo"), { href: url("https://share.weibo.com/share/share.php", query) }, 22),
      entry("Douban", glyph("douban"), { href: url("https://www.douban.com/recommend/", query) }),
      tipped(entry("Xiaohongshu", glyph("xhs"), {}, 30))];
    else {
      const masto = entry("Mastodon", glyph("mastodon"), { tabindex: 0, "aria-haspopup": "dialog", "aria-expanded": "false" }, 0);
      popup(masto, { kind: "popover", hover: false, side: x + (innerWidth - 30) / 2 > 0 ? "left" : "right", offset: 25, build: mastodon });
      entries = [
        entry("X", glyph("shX"), { href: url("https://x.com/intent/tweet", { text, url: SITE }) }),
        entry("Bluesky", glyph("bluesky"), { href: url("https://bsky.app/intent/compose", { text: `${text}\n${SITE}` }) }),
        entry("Threads", glyph("threads"), { href: url("https://www.threads.net/intent/post", { text, url: SITE }) }),
        masto];
    }
    const copy = entry(T.modal.copy.replace(/\{[^}]*\}/, "URL"), svg("link"), {});
    copy.addEventListener("click", () => navigator.clipboard.writeText(location.href).then(() => {
      copy.firstChild.replaceChildren(svg("check", { width: 20, height: 20, style: "color:green" }));
      setTimeout(() => copy.firstChild.replaceChildren(svg("link")), 1000);
    }));
    return h("div", { class: "ui-share-popup", role: "dialog", tabindex: -1, "aria-label": T.share.share, "data-ui-overlay": "share", "data-ui-theme": app.theme() }, entries, copy);
  }
  panel = popup(toggle, { kind: "popover", hover: false, align: "end", offset: 16, build: (close) => build(close), get side() { return y + (innerHeight - 54 - 30) / 2 > 0 ? "top" : "bottom"; } });
  new MutationObserver(label).observe(toggle, { attributes: true, attributeFilter: ["aria-expanded"] });
  wrap.addEventListener("pointerdown", (e) => {
    if (e.button !== 0 || e.target.closest("input")) return;
    const r = wrap.getBoundingClientRect(), from = { x: e.clientX, y: e.clientY }, start = { x, y };
    wrap.classList.add("react-draggable-dragged");
    const move = (m) => {
      const clamp = (v, lo, hi) => Math.max(lo, Math.min(hi, v));
      x = clamp(start.x + m.clientX - from.x, start.x - r.left + 10, start.x + innerWidth - r.right - 10);
      y = clamp(start.y + m.clientY - from.y, start.y - r.top + 64, start.y + innerHeight - r.bottom - 10);
      wrap.style.transform = `translate(${x}px,${y}px)`;
      dragged = true;
      if (panel.box) place(panel.box.firstChild, toggle, panel.o);
    };
    const up = () => { removeEventListener("pointermove", move); removeEventListener("pointerup", up); setTimeout(() => (dragged = false)); };
    addEventListener("pointermove", move);
    addEventListener("pointerup", up);
  });
  wrap.addEventListener("click", (e) => { if (dragged) { e.preventDefault(); e.stopPropagation(); dragged = false; } }, true);
  const render = () => {
    label();
    app.mobile() ? wrap.remove() : wrap.isConnected || document.body.append(wrap);
  };
  render();
  return { render };
}
