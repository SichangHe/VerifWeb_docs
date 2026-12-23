//! The virtualised grid of icon cards and the "no results" page.
use crate::{browser, data, state::*, widgets::*};
use dioxus::prelude::*;

const AD_COLUMNS: usize = 2;
const AD_ROWS: usize = 2;
const OVERSCAN: usize = 2;

#[component]
fn Card(index: usize) -> Element {
    let mut app = use_app();
    let store = app.store.read();
    let icon = &store.as_ref().expect("catalog").icons[index];
    let layout = app.layout();
    let dark = app.is_dark();
    let brand = format!("#{}", icon.hex);
    let fill = if *app.actual_colors.read() { brand.clone() } else { data::contrast_color(&icon.hex, dark, *app.more_contrast.read()) };
    let border_color = if dark { "var(--si-gallery-fg-dark)".to_string() } else { brand.clone() };
    let width = if dark { 1 } else { 2 };
    let border = format!("{width}px solid {border_color}");
    let bottom = if dark { border.clone() } else { "0".to_string() };
    let lift = if *app.slug.read() == icon.slug { "translateY(-2px)" } else { "" };
    let on_brand = icon.text_on_brand();
    let dashed = if dark { format!("1px dashed {border_color}") } else { String::new() };
    let slug = icon.slug.clone();
    rsx! {
        button {
            id: "icon-{icon.slug}", "aria-label": "{icon.title}", class: "icon", r#type: "button",
            // Single properties: Dioxus keeps the ones a new `style` string leaves out.
            width: "{layout.card}px", height: "{layout.card}px", border_top: "{border}", border_left: "{border}",
            border_right: "{border}", border_bottom: "{bottom}", transform: "{lift}",
            onclick: move |_| {
                browser::focus_id(&format!("icon-{slug}"));
                app.from_card.set(true);
                app.select_icon(slug.to_string());
            },
            svg { "aria-hidden": "true", class: "icon-image", fill: "{fill}", view_box: "0 0 24 24", path { d: "{icon.path.decode()}" } }
            span { class: "icon-title", dir: "auto", "{icon.title}" }
            span { class: "icon-color", dir: "ltr", background_color: "{brand}", color: "{on_brand}", border_top: "{dashed}", "{brand}" }
        }
    }
}

/// The space where the original shows an advertisement (ads are blocked, so it only ever waits).
#[component]
fn Sponsor(column: usize, hidden: bool) -> Element {
    let app = use_app();
    let mut unavailable = use_signal(|| false);
    // Like the original, the wait starts over each time the grid comes back.
    let mut run = use_signal(|| 0u32);
    use_effect(use_reactive!(|hidden| {
        *run.write() += 1;
        let ticket = *run.peek();
        if !hidden {
            browser::later_here(5000, move || {
                if *run.peek() == ticket {
                    unavailable.set(true)
                }
            });
        }
    }));
    let dark = app.is_dark();
    let bg = if dark { "var(--si-card-bg-dark)" } else { "var(--si-card-bg)" };
    let fg = if dark { "var(--si-card-fg-dark)" } else { "var(--si-card-fg)" };
    rsx! {
        aside {
            "aria-label": app.text("advertisement.label"),
            class: "relative flex items-center justify-center overflow-hidden rounded text-center",
            style: "grid-column: {column} / span {AD_COLUMNS}; grid-row: 1 / span {AD_ROWS}; background-color: {bg}; color: {fg};",
            div { class: "sponsor-content w-full", dir: "auto" }
            div { class: "absolute inset-0 flex flex-col items-center justify-center gap-2 rounded border border-dashed border-current/20 p-3",
                role: "status", style: "background-color: {bg};",
                span { class: "text-sm font-medium", {app.text(if unavailable() { "advertisement.unavailable" } else { "advertisement.loading" })} }
                if unavailable() {
                    span { class: "text-xs leading-4 opacity-70", {app.text("advertisement.description")} }
                }
                span { class: "text-xs leading-4 opacity-60", {app.text("advertisement.support")} }
            }
        }
    }
}

#[component]
fn Grid(visible: Memo<Vec<usize>>) -> Element {
    let app = use_app();
    let mut scroll = use_signal(|| 0.0f64);
    let layout = app.layout();
    // The scroller keeps its last content while there are no results.
    let mut shown = use_signal(Vec::<usize>::new);
    use_effect(move || {
        let list = visible.read();
        if !list.is_empty() {
            shown.set(list.clone());
        }
    });
    let icons = shown.read();
    let hidden = visible.read().is_empty();
    let store = app.store.read();
    let store = store.as_ref().expect("catalog");

    let per_row = layout.per_row;
    let with_ad = AD_COLUMNS <= per_row;
    let first = if with_ad { AD_ROWS * (per_row - AD_COLUMNS) } else { 0 };
    let rows = icons.len().saturating_sub(first).div_ceil(per_row);
    let row_height = layout.card + 5.0;
    let start = if with_ad { AD_ROWS as f64 * row_height + 10.0 } else { 10.0 };
    let total = start + rows as f64 * row_height + 10.0;

    let view = layout.height - 54.0;
    let top = scroll().min((total - view).max(0.0));
    let from = (((top - start) / row_height).floor().max(0.0) as usize).saturating_sub(OVERSCAN);
    let to = ((((top + view - start) / row_height).ceil().max(0.0) as usize) + OVERSCAN).min(rows);
    let columns = format!("repeat({per_row}, {}px)", layout.card);
    let display = if hidden { "none" } else { "block" };

    rsx! {
        div {
            class: "gallery-scroller",
            style: "height: calc(-54px + 100vh); margin: 0 {layout.margin}px; overflow: auto; overflow-anchor: none;",
            display: "{display}",
            onscroll: move |e| scroll.set(e.scroll_top()),
            div { style: "height: {total}px; position: relative;",
                if with_ad {
                    div { class: "grid gap-1.25 pt-2.5 pb-1.25",
                        style: "grid-template-columns: {columns}; grid-template-rows: repeat({AD_ROWS}, {layout.card}px);",
                        for &index in icons.iter().take(first) {
                            Card { key: "{store.icons[index].slug}", index }
                        }
                        Sponsor { column: per_row - AD_COLUMNS + 1, hidden }
                    }
                }
                for row in from..to {
                    div {
                        key: "{store.icons[icons[first + row * per_row]].slug}",
                        class: "absolute top-0 left-0 grid gap-1.25 pb-1.25",
                        "data-index": "{row}",
                        style: "grid-template-columns: {columns}; height: {row_height}px; transform: translateY({start + row as f64 * row_height}px);",
                        for &index in icons.iter().skip(first + row * per_row).take(per_row) {
                            Card { key: "{store.icons[index].slug}", index }
                        }
                    }
                }
            }
        }
    }
}

/// Text with "{label|url}" placeholders turned into links.
#[component]
fn Linked(text: String) -> Element {
    let mut parts: Vec<(String, Option<String>)> = Vec::new();
    let mut rest = text.as_str();
    while let Some((before, after)) = rest.split_once('{') {
        let Some((inside, tail)) = after.split_once('}') else { break };
        parts.push((before.to_string(), None));
        match inside.split_once('|') {
            Some((label, url)) => parts.push((label.to_string(), Some(url.to_string()))),
            None => parts.push((inside.to_string(), None)),
        }
        rest = tail;
    }
    parts.push((rest.to_string(), None));
    parts.retain(|p| !p.0.is_empty());
    rsx! {
        div {
            for (i, (label, url)) in parts.into_iter().enumerate() {
                if let Some(url) = url {
                    ExtLink { key: "{i}", href: url, "{label}" }
                } else {
                    "{label}"
                }
            }
        }
    }
}

const REQUEST: &str = "https://github.com/simple-icons/simple-icons/issues/new?assignees=&labels=new+icon&template=icon_request.yml";
const OUTDATED: &str = "https://github.com/simple-icons/simple-icons/issues/new?assignees=&labels=icon+outdated&template=icon_update.yml";

#[component]
fn NoResults() -> Element {
    let app = use_app();
    let dark = app.is_dark();
    let empty = if dark { "var(--si-empty-fg-dark)" } else { "var(--si-empty-fg)" };
    let made = if dark { "ui-link not-hover:text-[#737373]!" } else { "ui-link not-hover:text-[#878787]!" };
    rsx! {
        div { class: "flex flex-col items-center justify-center gap-5", style: "height: calc(-54px + 100vh);",
            div { class: "ui-empty",
                Tabler { name: "inbox", size: 48 }
                span { {app.text("search.noIconsFound")} }
            }
            div { class: "flex flex-wrap justify-center gap-5",
                div { class: "flex flex-col items-center justify-center",
                    strong { style: "color: {empty}", {app.text("footer.iconMissing")} }
                    ExtLink { href: REQUEST, {app.text("footer.submitRequest")} }
                }
                div { class: "flex flex-col items-center justify-center",
                    strong { style: "color: {empty}", {app.text("footer.iconOutdated")} }
                    ExtLink { href: OUTDATED, {app.text("footer.reportOutdated")} }
                }
            }
            div { class: "flex max-w-200 flex-col items-center justify-center p-5",
                div { class: "flex flex-col text-center", style: "color: {empty}",
                    Linked { text: app.text("footer.line1") }
                    Linked { text: app.text("footer.line2") }
                    Linked { text: app.text("footer.line3") }
                }
                div { class: "mt-10 flex",
                    ExtLink { class: made, href: "https://github.com/simple-icons/simpleicons.org", {app.text("footer.madeWithLove")} }
                }
            }
        }
    }
}

#[component]
pub fn Gallery() -> Element {
    let app = use_app();
    let visible = use_memo(move || {
        let query = app.query.read();
        app.store.read().as_ref().map(|s| s.filter(&query)).unwrap_or_default()
    });
    if (app.load_failed)() {
        return rsx! {
            div { class: "p-2.5",
                div { class: "ui-alert", role: "alert",
                    span { "Could not load the icon list. Please try again." }
                    button { class: "ui-button", r#type: "button",
                        onclick: move |_| { let _ = browser::window().location().reload(); },
                        {app.text("openGraph.retry")}
                    }
                }
            }
        };
    }
    if app.store.read().is_none() {
        return rsx! {
            div { class: "flex flex-col items-center justify-center gap-5", role: "status",
                "aria-label": app.text("openGraph.loading"), style: "height: calc(-54px + 100vh);",
                Tabler { name: "loader-2", class: "animate-spin motion-reduce:animate-none", style: "color: #0cf" }
            }
        };
    }
    rsx! {
        Grid { visible }
        if visible.read().is_empty() {
            NoResults {}
        }
    }
}
