//! Small shared components: icons, links, buttons, tooltips' triggers.
use crate::{browser, data, state::*};
use dioxus::prelude::*;

#[component]
pub fn Tabler(name: &'static str, #[props(default = 24)] size: u32, #[props(default)] class: String, #[props(default)] style: String) -> Element {
    let filled = name == "caret-down-filled";
    rsx! {
        svg {
            width: "{size}", height: "{size}", view_box: "0 0 24 24",
            fill: if filled { "currentColor" } else { "none" },
            stroke: if filled { "none" } else { "currentColor" },
            stroke_width: "2", stroke_linecap: "round", stroke_linejoin: "round",
            class: "tabler-icon tabler-icon-{name} {class}",
            "aria-hidden": "true", style: "{style}",
            for d in data::tabler_paths(name) { path { key: "{d}", d: "{d}" } }
        }
    }
}

/// A catalog icon drawn in its brand colour (or `color`).
#[component]
pub fn Brand(slug: &'static str, #[props(default)] color: Option<String>, #[props(default = "h-full w-full".to_string())] class: String) -> Element {
    let app = use_app();
    let store = app.store.read();
    let Some(icon) = store.as_ref().and_then(|s| s.by_slug(slug)) else {
        return rsx! { svg { class: "{class}", view_box: "0 0 24 24" } };
    };
    let fill = color.unwrap_or_else(|| format!("#{}", icon.hex));
    rsx! {
        svg { class: "{class}", "aria-hidden": "true", fill: "{fill}", view_box: "0 0 24 24", path { d: "{icon.path.decode()}" } }
    }
}

#[component]
pub fn ExtLink(href: String, #[props(default = "ui-link".to_string())] class: String, #[props(default)] nofollow: bool, #[props(default)] ltr: bool, #[props(default)] title: Option<String>, #[props(default)] label: Option<String>, children: Element) -> Element {
    rsx! {
        a {
            class: "{class}", href: "{href}", title, "aria-label": label,
            dir: if ltr { Some("ltr") } else { None },
            rel: if nofollow { "noopener nofollow noreferrer" } else { "noopener noreferrer" },
            target: "_blank",
            {children}
        }
    }
}

#[component]
pub fn CopyText(text: String, children: Element) -> Element {
    let app = use_app();
    let mut copied = use_signal(|| 0u32);
    let mut shown = use_signal(|| false);
    let label = app.fill(if shown() { "modal.copied" } else { "modal.copy" }, &text);
    let value = text.clone();
    let glyph: &'static str = if shown() { "check" } else { "copy" };
    rsx! {
        span { class: "ui-copy-text",
            {children}
            button {
                class: "ui-copy-button", r#type: "button", "aria-label": "{label}",
                onclick: move |_| {
                    if browser::copy(&value) {
                        shown.set(true);
                        *copied.write() += 1;
                        let ticket = *copied.peek();
                        browser::later_here(3000, move || if *copied.peek() == ticket { shown.set(false) });
                    }
                },
                Tabler { name: glyph, size: 16 }
            }
        }
    }
}

#[component]
pub fn TipTrigger(id: String, content: TipContent, children: Element) -> Element {
    let app = use_app();
    let (enter, focus) = (content.clone(), content);
    let (a, b) = (id.clone(), id.clone());
    rsx! {
        span {
            id: "{id}", class: "ui-tooltip-trigger", tabindex: "0",
            onmouseenter: move |_| app.show_tip(&a, enter.clone()),
            onmouseleave: move |_| app.hide_tip(),
            onfocusin: move |_| {
                if browser::query(&format!("#{b}:focus-visible, #{b} :focus-visible")).is_some() {
                    app.show_tip(&b, focus.clone())
                }
            },
            onfocusout: move |_| app.hide_tip(),
            onclick: move |_| app.hide_tip(),
            {children}
        }
    }
}
