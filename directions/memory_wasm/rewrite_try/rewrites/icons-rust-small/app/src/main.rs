mod arena;
mod browser;
mod data;
mod dialog;
mod gallery;
mod header;
mod packed;
mod packed_core;
mod popups;
mod search;
mod share;
mod state;
mod trie_core;
mod widgets;

use dioxus::prelude::*;
use state::*;
use std::rc::Rc;
use wasm_bindgen::JsCast;
use web_sys::{Element as DomElement, HtmlElement, HtmlInputElement, KeyboardEvent};

fn main() {
    dioxus::LaunchBuilder::new()
        .with_cfg(dioxus::web::Config::new().rootname("root"))
        .launch(Root);
}

fn inside(target: &DomElement, id: &str) -> bool {
    browser::by_id(id).is_some_and(|e| e.contains(Some(target)))
}

/// Whether `target` belongs to the open menu or popover (or its trigger).
fn inside_overlay(target: &DomElement, open: Overlay) -> bool {
    [open.kind.trigger(), "popup", "popup-mastodon", "tooltip"].iter().any(|id| inside(target, id))
}

fn menu_items() -> Vec<HtmlElement> {
    let Some(popup) = browser::by_id("popup") else { return Vec::new() };
    let Ok(list) = popup.query_selector_all("[role=menuitem]") else { return Vec::new() };
    (0..list.length()).filter_map(|i| list.item(i)?.dyn_into().ok()).collect()
}

/// Keys handled by an open menu; returns whether the key was used.
fn menu_key(mut app: App, event: &KeyboardEvent) -> bool {
    let items = menu_items();
    let count = items.len();
    let current = *app.highlighted.peek();
    let mut go = |i: usize| {
        app.highlighted.set(Some(i));
        browser::focus(&items[i]);
    };
    if count == 0 {
        return false;
    }
    match event.key().as_str() {
        "ArrowDown" => go(current.map_or(0, |i| (i + 1) % count)),
        "ArrowUp" => go(current.map_or(count - 1, |i| (i + count - 1) % count)),
        "Home" => go(0),
        "End" => go(count - 1),
        "Enter" | " " => match current {
            Some(i) => items[i].click(),
            None => {}
        },
        "Tab" => {
            // Focus returns to the trigger, then the browser moves on from there.
            app.close_overlay(true);
            return true;
        }
        _ => return false,
    }
    event.prevent_default();
    true
}

/// Keeps Tab inside the dialog.
fn trap_focus(event: &KeyboardEvent) {
    let Some(dialog) = browser::by_id("dialog") else { return };
    let list = browser::tabbables(&dialog);
    if list.is_empty() {
        return;
    }
    let at = browser::active().and_then(|a| list.iter().position(|e| **e == a));
    let next = match (at, event.shift_key()) {
        (None, false) => 0,
        (None, true) => list.len() - 1,
        (Some(i), false) => (i + 1) % list.len(),
        (Some(i), true) => (i + list.len() - 1) % list.len(),
    };
    event.prevent_default();
    browser::focus(&list[next]);
}

fn key_down(mut app: App, event: KeyboardEvent) {
    if event.default_prevented() || event.is_composing() {
        return;
    }
    let key = event.key();
    let overlay = *app.overlay.peek();
    if key == "Escape" && app.tip.peek().is_some() {
        app.hide_tip();
        if overlay.is_none() {
            return;
        }
    }
    if let Some(open) = overlay {
        if key == "Escape" {
            event.prevent_default();
            if *app.mastodon.peek() {
                app.mastodon.set(false);
                browser::focus_id("t-mastodon");
            } else {
                app.close_overlay(true);
            }
            return;
        }
        if open.kind.is_menu() && menu_key(app, &event) {
            return;
        }
    }
    let dialog_open = browser::by_id("dialog").is_some();
    if dialog_open {
        if key == "Escape" {
            event.prevent_default();
            app.close_dialog();
        } else if key == "Tab" && overlay.is_none() {
            trap_focus(&event);
        }
        return;
    }
    if overlay.is_some() {
        return;
    }
    let search = browser::by_id("search").and_then(|e| e.dyn_into::<HtmlInputElement>().ok());
    let Some(search) = search else { return };
    let focused = browser::active().is_some_and(|a| a == **search);
    if !focused && key == "k" && (event.meta_key() || event.ctrl_key()) {
        event.prevent_default();
        browser::focus(&search);
        search.select();
    }
    if key == "Escape" {
        event.prevent_default();
        if search.value().is_empty() {
            let _ = search.blur();
        } else {
            app.set_query(String::new());
        }
    }
}

fn pointer_down(app: App, target: DomElement) {
    let Some(open) = *app.overlay.peek() else { return };
    if !inside_overlay(&target, open) {
        app.close_overlay(false);
    }
}

fn click(app: App, target: DomElement) {
    if target.id() == "dialog-viewport" || target.matches(".ui-dialog-backdrop").unwrap_or(false) {
        if app.overlay.peek().is_none() {
            app.close_dialog();
        }
    }
}

fn focus_in(app: App, target: DomElement) {
    let Some(open) = *app.overlay.peek() else { return };
    let temporary = target.tag_name() == "TEXTAREA";
    if !temporary && !inside_overlay(&target, open) {
        app.close_overlay(false);
    }
}

fn target_of(event: &web_sys::Event) -> Option<DomElement> {
    event.target()?.dyn_into().ok()
}

/// Loads the catalog and listens to the document and window.
fn use_setup(app: App) {
    let keys = use_callback(move |e: KeyboardEvent| key_down(app, e));
    let pointer = use_callback(move |t: DomElement| pointer_down(app, t));
    let clicks = use_callback(move |t: DomElement| click(app, t));
    let focuses = use_callback(move |t: DomElement| focus_in(app, t));
    let popped = use_callback(move |_: ()| {
        let mut app = app;
        app.query.set(browser::url_param("q"));
        app.slug.set(browser::url_param("slug"));
    });
    let resized = use_callback(move |_: ()| {
        let mut app = app;
        let was_mobile = app.layout().is_mobile;
        app.size.set(browser::viewport());
        // Crossing the breakpoint replaces the header, and its open popup with it.
        if app.layout().is_mobile != was_mobile {
            app.close_overlay(false);
        }
    });
    use_hook(move || {
        let document = browser::document();
        browser::listen(&document, "keydown", false, move |e| keys.call(e.unchecked_into()));
        browser::listen(&document, "pointerdown", true, move |e| if let Some(t) = target_of(&e) { pointer.call(t) });
        browser::listen(&document, "click", false, move |e| if let Some(t) = target_of(&e) { clicks.call(t) });
        browser::listen(&document, "focusin", false, move |e| if let Some(t) = target_of(&e) { focuses.call(t) });
        browser::listen(&browser::window(), "popstate", false, move |_| popped.call(()));
        browser::listen(&browser::window(), "resize", false, move |_| resized.call(()));
        spawn(async move {
            let mut app = app;
            let catalog = browser::fetch_bytes("/catalog.json").await.and_then(|b| browser::from_js_json::<data::Catalog>(&b).ok());
            match catalog {
                Some(catalog) => app.store.set(Some(Rc::new(Catalogue::new(catalog)))),
                None => app.load_failed.set(true),
            }
        });
    });
}

#[component]
fn Root() -> Element {
    let app = use_app_provider();
    use_context_provider(|| Signal::new(share::Drag::default()));
    use_setup(app);
    use_effect(move || {
        let Some(html) = browser::document().document_element() else { return };
        let code = app.language_code();
        let _ = html.set_attribute("lang", if code == "zh" { "zh-Hans" } else { code });
        let _ = html.set_attribute("dir", if code == "ar" { "rtl" } else { "ltr" });
        let _ = html.set_attribute("data-ui-theme", app.color_scheme());
    });
    // The dialog takes the focus when it opens.
    let dialog = use_memo(move || {
        let slug = app.slug.read();
        app.store.read().as_ref().is_some_and(|s| s.by_slug(&slug).is_some())
    });
    use_effect(move || {
        if dialog() {
            browser::later(0, || {
                if let Some(first) = browser::by_id("dialog").and_then(|d| browser::tabbables(&d).into_iter().next()) {
                    browser::focus(&first);
                }
            });
        }
    });
    rsx! {
        div { class: "ui-app-layout",
            header::Header {}
            main { gallery::Gallery {} }
        }
        if !app.layout().is_mobile {
            share::ShareButton {}
        }
        dialog::IconDialog {}
        popups::Popups {}
    }
}
