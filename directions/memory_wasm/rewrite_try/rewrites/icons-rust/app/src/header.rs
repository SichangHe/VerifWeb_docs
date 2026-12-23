//! The sticky header: logo menu, search box and the controls.
use crate::{browser, state::*, widgets::*};
use dioxus::prelude::*;

/// A button that opens a menu or popover on click or hover.
#[component]
pub fn Trigger(kind: Kind, class: String, #[props(default)] label: Option<String>, #[props(default)] title: Option<String>, #[props(default)] style: String, children: Element) -> Element {
    let app = use_app();
    let open = app.overlay.read().is_some_and(|o| o.kind == kind);
    rsx! {
        button {
            id: kind.trigger(), class: "{class}", r#type: "button", tabindex: "0", style: "{style}",
            "aria-label": label, title,
            "aria-haspopup": if kind.is_menu() { "menu" } else { "dialog" },
            "aria-expanded": "{open}",
            "data-popup-open": open.then_some(""),
            onclick: move |e| {
                let by_keyboard = e.client_coordinates().x == 0.0 && e.client_coordinates().y == 0.0;
                app.click_trigger(kind, by_keyboard);
            },
            onmouseenter: move |_| if kind != Kind::Share { app.hover_enter(kind) },
            onmouseleave: move |_| app.hover_leave(),
            {children}
        }
    }
}

#[component]
fn Search() -> Element {
    let mut app = use_app();
    let mut focused = use_signal(|| false);
    use_effect(|| browser::later(0, || browser::focus_id("search")));
    let query = app.query.read().clone();
    let placeholder = app.text("search.searchByBrand");
    let mac = browser::window().navigator().platform().unwrap_or_default().contains("Mac");
    rsx! {
        div { class: "ui-search",
            input {
                id: "search", "aria-label": "{placeholder}", placeholder: "{placeholder}", value: "{query}",
                onfocusin: move |_| focused.set(true),
                onfocusout: move |_| focused.set(false),
                oninput: move |e| app.set_query(e.value()),
            }
            if !query.is_empty() {
                button {
                    "aria-label": app.text("global.clearSearch"), class: "ui-search-clear", r#type: "button",
                    onclick: move |_| {
                        app.set_query(String::new());
                        browser::focus_id("search");
                    },
                    Tabler { name: "x", size: 10 }
                }
            }
            if !focused() && !app.layout().is_mobile {
                span { class: "ui-search-shortcut", dir: "ltr", if mac { "⌘K" } else { "CTRL + K" } }
            }
        }
    }
}

const GITHUB_CLASS: &str = "box-content! block h-6 w-6 shrink-0 cursor-pointer rounded-md p-1.25 hover:bg-black/6";

#[component]
pub fn Header() -> Element {
    let mut app = use_app();
    let dark = app.is_dark();
    let icon_fg = if dark { "#eee" } else { "#111" };
    let background = if dark { "var(--si-header-bg-dark)" } else { "var(--si-header-bg)" };
    let mobile = app.layout().is_mobile;
    let changed = *app.zoom.read() != 100 || *app.actual_colors.read();
    let language = app.text("settings.language");
    let third = format!("{} / {}", app.text("thirdParties.extensions"), app.text("thirdParties.libraries"));
    let color = format!("color: {icon_fg}");
    let brand_color = dark.then(|| icon_fg.to_string());
    let disclaimer = app.text("controls.legalDisclaimer");

    let controls = rsx! {
        Trigger { kind: Kind::Settings, class: "ui-settings-trigger control", label: app.text("global.settings"),
            Tabler { name: "settings", style: color.clone() }
            if changed { span { class: "ui-settings-dot" } }
        }
        Trigger { kind: Kind::Language, class: "control", label: language.clone(), title: language.clone(), style: color.clone(),
            Tabler { name: "language" }
        }
        Trigger { kind: Kind::Extensions, class: "control", label: third,
            Tabler { name: "puzzle", style: color.clone() }
        }
        TipTrigger { id: "disclaimer", content: TipContent::Text(disclaimer),
            ExtLink { class: "control", href: "https://github.com/simple-icons/simple-icons/blob/develop/DISCLAIMER.md",
                Tabler { name: "scale", style: color.clone() }
            }
        }
    };
    let socials = rsx! {
        div { class: "flex",
            Trigger { kind: Kind::GitHub, class: GITHUB_CLASS, label: "GitHub".to_string(),
                Brand { slug: "github", color: brand_color.clone() }
            }
            ExtLink { class: GITHUB_CLASS, href: "https://discord.gg/vUXFa7t5xJ", label: "Discord".to_string(),
                Brand { slug: "discord", color: brand_color.clone() }
            }
        }
    };

    rsx! {
        header { class: "text-6 sticky top-0 z-1 h-auto! w-full p-0! leading-none shadow-[0px_0px_10px_0px_rgba(0,0,0,0.25)]",
            div { class: "flex items-center justify-center gap-1.25", style: "background: {background}; padding: 10px;",
                Trigger { kind: Kind::Logo, class: "flex cursor-pointer items-center justify-center", label: "Simple Icons".to_string(),
                    Brand { slug: "simpleicons", color: Some(icon_fg.to_string()), class: "h-6 w-6" }
                    Tabler { name: "caret-down-filled", class: "size-4" }
                }
                Search {}
                if mobile {
                    div { class: "flex justify-center", {controls} }
                } else {
                    div { class: "flex items-center",
                        div { class: "flex justify-center", {controls} }
                        span { "aria-hidden": "true", class: "ui-divider" }
                        {socials}
                    }
                }
            }
        }
    }
}
