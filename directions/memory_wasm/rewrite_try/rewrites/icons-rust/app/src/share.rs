//! The draggable share button, its popup, the Mastodon form and QR codes.
use crate::popups::{Align, Positioner, Side};
use crate::{browser, header::Trigger, state::*, widgets::*};
use dioxus::prelude::*;

const SITE: &str = "https://simpleicons.org";

/// Where the button was dragged to, relative to its corner.
#[derive(Clone, Copy, Default, PartialEq)]
pub struct Drag {
    pub offset: (f64, f64),
    start: Option<(f64, f64)>,
    moved: bool,
}

fn title(app: App) -> String {
    let count = app.store.read().as_ref().map_or(0, |s| s.icons.len()) / 100 * 100;
    app.fill("share.actionIntentText", &count.to_string())
}

#[component]
pub fn QrCode(value: String) -> Element {
    let Ok(code) = qrcode::QrCode::with_error_correction_level(&value, qrcode::EcLevel::L) else { return rsx! {} };
    let n = code.width();
    let dark: String = code
        .to_colors()
        .iter()
        .enumerate()
        .filter(|(_, c)| **c == qrcode::Color::Dark)
        .map(|(i, _)| format!("M{} {}h1v1h-1z", i % n + 1, i / n + 1))
        .collect();
    let size = n + 2;
    rsx! {
        svg { width: "100", height: "100", view_box: "0 0 {size} {size}", role: "img", path { fill: "#fff", d: "{dark}" } }
    }
}

#[component]
pub fn ShareButton() -> Element {
    let app = use_app();
    let mut drag = use_context::<Signal<Drag>>();
    let open = app.overlay.read().is_some_and(|o| o.kind == Kind::Share);
    let label = app.text(if open { "global.close" } else { "share.share" });
    let glyph: &'static str = if open { "x" } else { "share" };
    let (x, y) = drag().offset;
    rsx! {
        div { class: "react-draggable", style: "position: fixed; margin: 64px 10px 10px; bottom: 0; right: 0; z-index: 1001; transform: translate({x}px, {y}px);",
            onpointerdown: move |e| {
                let p = e.client_coordinates();
                let mut d = drag.write();
                d.start = Some((p.x - d.offset.0, p.y - d.offset.1));
                d.moved = false;
            },
            onpointermove: move |e| {
                let Some((sx, sy)) = drag.peek().start else { return };
                if e.held_buttons().is_empty() {
                    drag.write().start = None;
                    return;
                }
                let p = e.client_coordinates();
                let (width, height) = browser::viewport();
                let next = ((p.x - sx).clamp(60.0 - width, 0.0), (p.y - sy).clamp(124.0 - height, 0.0));
                if next != drag.peek().offset {
                    let mut d = drag.write();
                    d.offset = next;
                    d.moved = true;
                }
            },
            onpointerup: move |_| drag.write().start = None,
            Trigger { kind: Kind::Share, class: "ui-share-toggle", label,
                Tabler { name: glyph, size: 18 }
            }
        }
    }
}

#[component]
fn ShareLink(href: String, label: &'static str, slug: &'static str, #[props(default = 18)] width: u32) -> Element {
    rsx! {
        ExtLink { class: "ui-share-item", nofollow: true, href, label: label.to_string(),
            span { class: "ui-share-icon", style: "width: {width}px;", Brand { slug } }
        }
    }
}

fn top_level_domain_exists(host: &str) -> bool {
    let list: Vec<String> = serde_json::from_str(include_str!("../data/tlds.json")).unwrap_or_default();
    host.rsplit_once('.').is_some_and(|(name, tld)| !name.is_empty() && (list.iter().any(|t| t == tld) || tld.starts_with("xn--")))
}

#[component]
fn Mastodon(title: String, left: bool) -> Element {
    let mut app = use_app();
    let mut instance = use_signal(String::new);
    let href = use_memo(use_reactive!(|title| {
        let text = instance.read().trim().to_string();
        let host = text.strip_prefix("https://").or_else(|| text.strip_prefix("http://")).unwrap_or(&text).to_string();
        let url = web_sys::Url::new(&format!("https://{host}")).ok()?;
        top_level_domain_exists(&url.hostname())
            .then(|| browser::url_with_params(&format!("https://{}/share", url.host()), &[("text", &title), ("url", SITE)]))
    }));
    use_effect(move || browser::focus_id("mastodon-instance"));
    let label = app.text("share.yourMastodonInstance");
    let link = href();
    rsx! {
        Positioner { id: "positioner-mastodon", anchor: "t-mastodon".to_string(), side: if left { Side::Left } else { Side::Right }, align: Align::Center, offset: 25.0,
            div { id: "popup-mastodon", class: "ui-mastodon-popup", role: "dialog", "aria-label": "Mastodon", "data-open": "",
                "data-ui-overlay": "mastodon", "data-ui-theme": app.color_scheme(),
                input { id: "mastodon-instance", "aria-label": "{label}", placeholder: "{label}", value: "{instance}", oninput: move |e| instance.set(e.value()) }
                a { class: "ui-button", "data-variant": "primary", rel: "noopener nofollow noreferrer", target: "_blank",
                    "aria-disabled": "{link.is_none()}", href: link.clone(),
                    onclick: move |e| if link.is_none() { e.prevent_default() } else { app.mastodon.set(false) },
                    {app.text("share.share")}
                }
            }
        }
    }
}

#[component]
pub fn SharePopup() -> Element {
    let mut app = use_app();
    let drag = use_context::<Signal<Drag>>();
    let mut copied = use_signal(|| false);
    let title = title(app);
    let (x, y) = drag().offset;
    let (width, height) = *app.size.read();
    let top = y + (height - 54.0 - 30.0) / 2.0 > 0.0;
    let expand_left = x + (width - 30.0) / 2.0 > 0.0;
    let with = |base: &str| browser::url_with_params(base, &[("title", &title), ("url", SITE)]);
    let chinese = app.language_code() == "zh";
    let link_glyph: &'static str = if copied() { "check" } else { "link" };
    use_effect(move || {
        if let Some(first) = browser::by_id("popup").and_then(|p| browser::tabbables(&p).into_iter().next()) {
            browser::focus(&first);
        }
    });
    rsx! {
        Positioner { id: "positioner", anchor: Kind::Share.trigger().to_string(), side: if top { Side::Top } else { Side::Bottom }, align: Align::End, offset: 16.0,
            div { id: "popup", class: "ui-share-popup", role: "dialog", tabindex: "-1", "data-open": "", "aria-label": app.text("share.share"),
                "data-ui-overlay": "share", "data-ui-theme": app.color_scheme(),
                if chinese {
                    TipTrigger { id: "qr-wechat", content: TipContent::Qr(SITE.to_string()),
                        button { class: "ui-share-item", r#type: "button", "aria-label": "WeChat",
                            span { class: "ui-share-icon", style: "width: 20px;", Brand { slug: "wechat" } }
                        }
                    }
                    ShareLink { href: with("https://connect.qq.com/widget/shareqq/index.html"), label: "QQ", slug: "qq" }
                    ShareLink { href: with("https://share.weibo.com/share/share.php"), label: "Weibo", slug: "sinaweibo", width: 22 }
                    ShareLink { href: with("https://www.douban.com/recommend/"), label: "Douban", slug: "douban" }
                    TipTrigger { id: "qr-xiaohongshu", content: TipContent::Qr(SITE.to_string()),
                        button { class: "ui-share-item", r#type: "button", "aria-label": "Xiaohongshu",
                            span { class: "ui-share-icon", style: "width: 30px;", Brand { slug: "xiaohongshu" } }
                        }
                    }
                } else {
                    ShareLink { href: browser::url_with_params("https://x.com/intent/tweet", &[("text", &title), ("url", SITE)]), label: "X", slug: "x" }
                    ShareLink { href: browser::url_with_params("https://bsky.app/intent/compose", &[("text", &format!("{title}\n{SITE}"))]), label: "Bluesky", slug: "bluesky" }
                    ShareLink { href: browser::url_with_params("https://www.threads.net/intent/post", &[("text", &title), ("url", SITE)]), label: "Threads", slug: "threads" }
                    button { id: "t-mastodon", class: "ui-share-item", r#type: "button", "aria-label": "Mastodon", "aria-haspopup": "dialog",
                        onclick: move |_| app.mastodon.toggle(),
                        span { class: "ui-share-icon", Brand { slug: "mastodon" } }
                    }
                }
                button { class: "ui-share-item", r#type: "button", "aria-label": app.fill("modal.copy", "URL"),
                    onclick: move |_| {
                        let href = browser::window().location().href().unwrap_or_default();
                        let promise = browser::window().navigator().clipboard().write_text(&href);
                        spawn(async move {
                            if wasm_bindgen_futures::JsFuture::from(promise).await.is_ok() {
                                copied.set(true);
                                browser::later_here(1000, move || copied.set(false));
                            }
                        });
                    },
                    span { class: "ui-share-icon", style: "width: 18px;", Tabler { name: link_glyph } }
                }
            }
        }
        if (app.mastodon)() {
            Mastodon { title: title.clone(), left: expand_left }
        }
    }
}
