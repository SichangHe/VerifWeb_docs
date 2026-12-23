//! Menus, the settings popover, tooltips and toasts.
use crate::{browser, data, state::*, widgets::*};
use dioxus::prelude::*;

#[derive(Clone, Copy, PartialEq)]
pub enum Side {
    Top,
    Bottom,
    Left,
    Right,
}

#[derive(Clone, Copy, PartialEq)]
pub enum Align {
    Center,
    End,
}

/// Puts the positioner `id` next to `anchor`, flipping when there is no room.
fn place(id: &str, anchor: &str, side: Side, align: Align, offset: f64) {
    let (Some(element), Some(anchor)) = (browser::by_id(id), browser::by_id(anchor)) else { return };
    let a = anchor.get_bounding_client_rect();
    let (width, height) = browser::viewport();
    let style = element.style();
    let below = height - a.bottom() - offset - 5.0;
    let above = a.top() - offset - 5.0;
    let _ = style.set_property("--available-width", &format!("{}px", width - 10.0));
    let _ = style.set_property("--anchor-width", &format!("{}px", a.width()));
    let _ = style.set_property("--available-height", &format!("{}px", if side == Side::Top { above } else { below }));
    let (w, mut h) = (element.offset_width() as f64, element.offset_height() as f64);
    let side = match side {
        Side::Bottom if h > below && above > below => Side::Top,
        Side::Top if h > above && below > above => Side::Bottom,
        other => other,
    };
    let available = match side {
        Side::Top => above,
        Side::Bottom => below,
        _ => height - 10.0,
    };
    let _ = style.set_property("--available-height", &format!("{available}px"));
    h = element.offset_height() as f64;
    let along = |start: f64, length: f64, own: f64, room: f64| {
        let v = if align == Align::End { start + length - own } else { start + (length - own) / 2.0 };
        v.min(room - 5.0 - own).max(5.0)
    };
    let (x, y) = match side {
        Side::Bottom => (along(a.left(), a.width(), w, width), a.bottom() + offset),
        Side::Top => (along(a.left(), a.width(), w, width), a.top() - offset - h),
        Side::Left => (a.left() - offset - w, along(a.top(), a.height(), h, height)),
        Side::Right => (a.right() + offset, along(a.top(), a.height(), h, height)),
    };
    let _ = style.set_property("transform", &format!("translate({}px, {}px)", x.round(), y.round()));
}

#[component]
pub fn Positioner(id: &'static str, anchor: String, side: Side, align: Align, offset: f64, children: Element) -> Element {
    let target = anchor.clone();
    use_effect(move || place(id, &target, side, align, offset));
    rsx! {
        div { id, class: "ui-positioner", "data-open": "", role: "presentation",
            style: "position: absolute; top: 0; left: 0;",
            {children}
        }
    }
}

#[derive(Clone, PartialEq)]
enum Action {
    Link(String),
    Language(&'static str),
    CopySvg { colored: bool, path_only: bool },
    CopyValue { name: String, value: String },
    DownloadSvg { colored: bool },
    Pdf,
    Raster(&'static str),
}

#[derive(Clone, PartialEq)]
struct Item {
    label: String,
    action: Action,
    /// Icon path and colour drawn before the label.
    icon: Option<(String, String)>,
    author: Option<String>,
}

impl Item {
    fn new(label: impl Into<String>, action: Action) -> Self {
        Item { label: label.into(), action, icon: None, author: None }
    }
}

const PUZZLE: &str = "M7.5 2.031A6 6 0 0 0 12 12a6 6 0 0 1 5.196 9h1.678A7.5 7.5 0 0 0 12 10.5a4.5 4.5 0 0 1-3.375-7.477ZM7.5 15v1.5H9v6H4.5V24h15v-1.5H15v-6h1.5V15Zm3 1.5h3v6h-3ZM4.5 18a7.5 7.5 0 0 0 .7 3h1.5a6 6 0 0 1-.7-3Z";

fn logo_items() -> Vec<Item> {
    let entries = [
        ("Simple Icons CDN", "/cdn", "M17.75 1h4q1.25 0 1.25 1.25v4q0 1.25-1.25 1.25h-4q-1.25 0-1.25-1.25V5h-9"),
        ("Simple Icons Previewer", "/preview", "M9.5 4.5Q15.5-4 21.5 4.5Q15.5 13 9.5 4.5Z"),
        ("Simple Icons 3D", "/3d", "M15 0 19.5 2.25v5L15 9.5l-4.5-2.25v-5Z"),
        ("Simple Icons OG", "/og", "M10.5 .75H21v7.5H10.5ZM12 2.25v4.5l4.5-3.5 3 2.5v-3.5Z"),
        ("Simple Icons Standard", "https://standard.simpleicons.org", ""),
        ("Simple Icons Skills", "https://github.com/simple-icons/skills", ""),
        ("Singlepath Converter", "https://litomore.github.io/singlepath/", ""),
    ];
    entries
        .into_iter()
        .map(|(label, url, path)| Item {
            icon: Some((format!("{PUZZLE}{path}"), "currentColor".into())),
            ..Item::new(label, Action::Link(url.into()))
        })
        .collect()
}

/// Items of a menu, in groups with an optional heading.
fn menu_groups(app: App, kind: Kind) -> Vec<(Option<String>, Vec<Item>)> {
    let store = app.store.read();
    let icon = store.as_ref().and_then(|s| s.by_slug(&app.slug.read()));
    let version = store.as_ref().map(|s| s.version.clone()).unwrap_or_default();
    let brand_path = |slug: &str| store.as_ref().and_then(|s| s.by_slug(slug)).map(|i| i.path.decode()).unwrap_or_default();
    let items = match kind {
        Kind::Logo => logo_items(),
        Kind::Language => {
            let translations = app.translations.read();
            data::LANGUAGES.iter().map(|code| Item::new(translations[*code].language_name.clone(), Action::Language(code))).collect()
        }
        Kind::GitHub => [
            ("controls.iconLibrarySource", "https://github.com/simple-icons/simple-icons", "simpleicons"),
            ("controls.cdnSource", "https://github.com/LitoMore/simple-icons-cdn", "simpleicons"),
            ("controls.websiteSource", "https://github.com/simple-icons/simpleicons.org", ""),
        ]
        .into_iter()
        .map(|(key, url, slug)| Item {
            icon: Some((brand_path(slug), "currentColor".into())),
            ..Item::new(app.text(key), Action::Link(url.into()))
        })
        .collect(),
        Kind::Extensions => {
            let links = data::LINKS.with(|l| l.clone());
            let dark = app.is_dark();
            let more = *app.more_contrast.read();
            let mobile = app.layout().is_mobile;
            let group = |list: &[data::Link]| {
                list.iter()
                    .map(|l| Item {
                        icon: Some((l.path.clone(), data::contrast_color(&l.hex, dark, more))),
                        author: (!mobile).then(|| l.author.clone()),
                        ..Item::new(l.name.clone(), Action::Link(l.url.clone()))
                    })
                    .collect()
            };
            return vec![
                (Some(app.text("thirdParties.extensions")), group(&links.extensions)),
                (Some(app.text("thirdParties.libraries")), group(&links.libraries)),
            ];
        }
        Kind::CopySvg => vec![
            Item::new(app.text("modal.svgPlain"), Action::CopySvg { colored: false, path_only: false }),
            Item::new(app.text("modal.svgColored"), Action::CopySvg { colored: true, path_only: false }),
            Item::new(app.text("modal.svgPath"), Action::CopySvg { colored: false, path_only: true }),
        ],
        Kind::CopyCdn => {
            let slug = icon.map(|i| i.slug.clone()).unwrap_or_default();
            [
                ("cdn.simpleicons.org", format!("https://cdn.simpleicons.org/{slug}")),
                ("jsDelivr", format!("https://cdn.jsdelivr.net/npm/simple-icons@{version}/icons/{slug}.svg")),
                ("unpkg", format!("https://unpkg.com/simple-icons@{version}/icons/{slug}.svg")),
            ]
            .into_iter()
            .map(|(name, value)| Item::new(name, Action::CopyValue { name: name.into(), value }))
            .collect()
        }
        Kind::Download => vec![
            Item::new(app.text("modal.svgPlain"), Action::DownloadSvg { colored: false }),
            Item::new(app.text("modal.svgColored"), Action::DownloadSvg { colored: true }),
            Item::new("PDF", Action::Pdf),
            Item::new("PNG", Action::Raster("png")),
            Item::new("JPG", Action::Raster("jpg")),
            Item::new("WebP", Action::Raster("webp")),
        ],
        Kind::Settings | Kind::Share => Vec::new(),
    };
    vec![(None, items)]
}

fn perform(mut app: App, action: &Action) {
    let store = app.store.peek().clone();
    let slug = app.slug.peek().clone();
    let icon = store.as_ref().and_then(|s| s.by_slug(&slug));
    match action {
        Action::Link(_) => {}
        Action::Language(code) => {
            browser::save_setting("languageCode", code);
            app.language.set(code.to_string());
        }
        Action::CopyValue { name, value } => app.copy_named(name, value),
        Action::CopySvg { colored, path_only } => {
            let Some(icon) = icon else { return };
            if *path_only {
                app.copy_named(&app.text("modal.svgPath"), &icon.path.decode());
            } else if *colored {
                app.copy_named(&app.text("modal.svgColored"), &icon.colored_svg());
            } else {
                app.copy_named(&app.text("modal.svgPlain"), &icon.svg());
            }
        }
        Action::DownloadSvg { colored } => {
            let Some(icon) = icon else { return };
            let svg = if *colored { icon.colored_svg() } else { icon.svg() };
            browser::download(&browser::svg_data_url(&svg), &format!("{slug}.svg"));
        }
        Action::Pdf => {
            let Some(icon) = icon else { return };
            let _ = browser::save_pdf(&icon.path.decode(), &slug);
        }
        Action::Raster(format) => {
            let Some(icon) = icon else { return };
            browser::download_raster(&icon.colored_svg(), 512, format!("image.{format}"));
        }
    }
}

#[component]
fn MenuItem(item: Item, index: usize, kind: Kind) -> Element {
    let mut app = use_app();
    let highlighted = (app.highlighted)() == Some(index);
    let tab = if highlighted { "0" } else { "-1" };
    let id = format!("menu-item-{index}");
    let focus_id = id.clone();
    let external = matches!(&item.action, Action::Link(url) if url.starts_with("http"));
    let body = rsx! {
        if let Some((path, color)) = &item.icon {
            svg { "aria-hidden": "true", fill: "{color}", view_box: "0 0 24 24", path { d: "{path}" } }
        }
        span { class: "ui-menu-text",
            if let Action::Language(_) = item.action {
                span { dir: "auto", "{item.label}" }
            } else if kind == Kind::Logo {
                span { class: if external { "inline-flex items-center gap-0.5" } else { "" }, "{item.label}",
                    if external { Tabler { name: "arrow-up-right", size: 14, class: "translate-y-px" } }
                }
            } else {
                "{item.label}"
            }
        }
        if let Some(author) = &item.author {
            span { class: "ui-menu-extra", "{author}" }
        }
        if item.action == Action::Language(app.language_code()) {
            span { class: "ui-menu-extra", Tabler { name: "check", size: 16 } }
        }
    };
    let enter = move |_| {
        app.highlighted.set(Some(index));
        browser::focus_id(&focus_id);
    };
    let action = item.action.clone();
    let click = move |_| {
        app.close_overlay(true);
        perform(app, &action);
    };
    if let Action::Link(url) = &item.action {
        rsx! {
            a { id: "{id}", class: "ui-menu-item", role: "menuitem", tabindex: tab, href: "{url}",
                target: external.then_some("_blank"), rel: external.then_some("noopener noreferrer"),
                "data-highlighted": highlighted.then_some(""), onmouseenter: enter, onclick: click,
                {body}
            }
        }
    } else {
        rsx! {
            div { id: "{id}", class: "ui-menu-item", role: "menuitem", tabindex: tab,
                "data-highlighted": highlighted.then_some(""), onmouseenter: enter, onclick: click,
                {body}
            }
        }
    }
}

#[component]
fn Menu(open: Overlay) -> Element {
    let app = use_app();
    let groups = menu_groups(app, open.kind);
    let in_dialog = matches!(open.kind, Kind::CopySvg | Kind::CopyCdn | Kind::Download);
    let align = if in_dialog { Align::Center } else { Align::End };
    use_effect(move || {
        browser::focus_id(if open.by_keyboard { "menu-item-0" } else { "popup" });
    });
    let mut offset = 0;
    rsx! {
        Positioner { key: "{open.kind:?}", id: "positioner", anchor: open.kind.trigger().to_string(), side: Side::Bottom, align, offset: 4.0,
            div { id: "popup", class: if open.kind == Kind::Extensions { "ui-menu third-party-menu" } else { "ui-menu" },
                role: "menu", tabindex: "-1", "data-open": "", "data-ui-overlay": "menu", "data-ui-theme": app.color_scheme(),
                onmouseenter: move |_| app.cancel_hover(),
                onmouseleave: move |_| app.hover_leave(),
                for (heading, items) in groups {
                    {
                        let first = offset;
                        offset += items.len();
                        let list = rsx! {
                            for (i, item) in items.into_iter().enumerate() {
                                MenuItem { key: "{open.kind:?}-{i}", item, index: first + i, kind: open.kind }
                            }
                        };
                        match heading {
                            Some(heading) => rsx! {
                                div { role: "group", div { class: "ui-menu-label", "aria-hidden": "true", "{heading}" } {list} }
                            },
                            None => list,
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn Segmented(label: String, options: Vec<(String, String, Option<String>)>, selected: String, onchange: EventHandler<String>) -> Element {
    let count = options.len();
    let values: Vec<String> = options.iter().map(|o| o.0.clone()).collect();
    let group = label.clone();
    rsx! {
        div { class: "ui-segmented", role: "radiogroup", "aria-label": "{label}",
            for (i, (value, text, help)) in options.into_iter().enumerate() {
                {
                    let checked = value == selected;
                    let choose = value.clone();
                    let values = values.clone();
                    let group = group.clone();
                    rsx! {
                        span { key: "{value}", id: "{group}-{i}", class: "ui-segment", role: "radio", tabindex: if checked { "0" } else { "-1" },
                            "aria-checked": "{checked}", "data-checked": checked.then_some(""),
                            onclick: move |_| onchange.call(choose.clone()),
                            onkeydown: move |e| {
                                let step = match e.key() {
                                    Key::ArrowRight | Key::ArrowDown => 1,
                                    Key::ArrowLeft | Key::ArrowUp => count - 1,
                                    Key::Character(c) if c == " " => 0,
                                    Key::Enter => 0,
                                    _ => return,
                                };
                                e.prevent_default();
                                let next = (i + step) % count;
                                browser::focus_id(&format!("{group}-{next}"));
                                onchange.call(values[next].clone());
                            },
                            if let Some(help) = help {
                                div { class: "flex items-center justify-center gap-1.25", "{text}"
                                    TipTrigger { id: "help-{value}", content: TipContent::Text(help), Tabler { name: "help", size: 16 } }
                                }
                            } else {
                                "{text}"
                            }
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn ZoomSlider() -> Element {
    let mut app = use_app();
    let mut dragging = use_signal(|| false);
    let zoom = (app.zoom)();
    let percent = zoom - 100;
    let mut pick = move |x: f64| {
        let Some(track) = browser::query(".ui-slider-control") else { return };
        let r = track.get_bounding_client_rect();
        let fraction = ((x - r.left()) / r.width()).clamp(0.0, 1.0);
        app.zoom.set(100 + (fraction * 4.0).round() as u32 * 25);
    };
    rsx! {
        div { class: "flex items-center justify-center gap-2.5",
            Tabler { name: "zoom-out", size: 18 }
            div { class: "ui-slider", role: "group",
                div { class: "ui-slider-control",
                    onpointerdown: move |e| {
                        e.prevent_default();
                        browser::focus_id("zoom");
                        dragging.set(true);
                        pick(e.client_coordinates().x);
                    },
                    onpointermove: move |e| if dragging() { pick(e.client_coordinates().x) },
                    onpointerup: move |_| dragging.set(false),
                    onpointerleave: move |_| dragging.set(false),
                    div { class: "ui-slider-track", style: "position: relative;",
                        div { class: "ui-slider-indicator", style: "position: relative; height: inherit; inset-inline-start: 0; width: {percent}%;" }
                        div { class: "ui-slider-thumb", style: "position: absolute; inset-inline-start: {percent}%; top: 50%; translate: -50% -50%; z-index: 1;",
                            input { id: "zoom", r#type: "range", min: "100", max: "200", step: "25", value: "{zoom}", "aria-label": app.text("settings.zoom"),
                                style: "clip-path: inset(50%); overflow: hidden; white-space: nowrap; border: 0; padding: 0; width: 100%; height: 100%; margin: 0; position: fixed; top: 0; left: 0;",
                                oninput: move |e| if let Ok(v) = e.value().parse() { app.zoom.set(v) },
                            }
                        }
                    }
                }
            }
            Tabler { name: "zoom-in", size: 18 }
        }
    }
}

#[component]
fn Settings() -> Element {
    let mut app = use_app();
    let theme = app.theme.read().clone();
    let actual = (app.actual_colors)();
    let unchanged = (app.zoom)() == 100 && !actual;
    let chosen = if actual { "actual" } else { "contrast" }.to_string();
    let theme_label = format!("{} / {} / {}", app.text("settings.themeAuto"), app.text("settings.themeLight"), app.text("settings.themeDark"));
    let color_label = format!("{} / {}", app.text("settings.contrast"), app.text("settings.actual"));
    let themes = [("auto", "settings.themeAuto"), ("light", "settings.themeLight"), ("dark", "settings.themeDark")]
        .map(|(v, k)| (v.to_string(), app.text(k), None));
    let colors = [("contrast", "settings.contrast", "settings.contrastTooltip"), ("actual", "settings.actual", "settings.actualTooltip")]
        .map(|(v, k, help)| (v.to_string(), app.text(k), Some(app.text(help))));
    use_effect(move || {
        if app.overlay.peek().is_some_and(|o| !o.by_hover) {
            browser::focus_id(if app.layout().is_mobile { "popup" } else { "zoom" });
        }
    });
    rsx! {
        Positioner { id: "positioner", anchor: Kind::Settings.trigger().to_string(), side: Side::Bottom, align: Align::End, offset: 8.0,
            div { id: "popup", class: "ui-popover", role: "dialog", tabindex: "-1", "data-open": "", "aria-label": app.text("global.settings"),
                "data-ui-overlay": "popover", "data-ui-theme": app.color_scheme(),
                onmouseenter: move |_| app.cancel_hover(),
                onmouseleave: move |_| app.hover_leave(),
                div { class: "flex flex-col gap-2.5",
                    if !app.layout().is_mobile { ZoomSlider {} }
                    Segmented { label: theme_label, options: themes.to_vec(), selected: theme,
                        onchange: move |v: String| {
                            browser::save_setting("colorTheme", &v);
                            app.theme.set(v);
                        },
                    }
                    Segmented { label: color_label, options: colors.to_vec(), selected: chosen,
                        onchange: move |v: String| app.actual_colors.set(v == "actual"),
                    }
                    button { class: "ui-button ", r#type: "button", "data-variant": "default", disabled: unchanged,
                        onclick: move |_| {
                            app.zoom.set(100);
                            app.actual_colors.set(false);
                        },
                        {app.text("settings.reset")}
                    }
                }
            }
        }
    }
}

#[component]
fn Tooltip() -> Element {
    let app = use_app();
    let Some(tip) = app.tip.read().clone() else { return rsx! {} };
    rsx! {
        Positioner { key: "{tip.anchor}", id: "tooltip", anchor: tip.anchor.clone(), side: Side::Top, align: Align::Center, offset: 6.0,
            div { class: "ui-tooltip", "data-open": "", "data-ui-theme": app.color_scheme(),
                match tip.content {
                    TipContent::Text(text) => rsx! { "{text}" },
                    TipContent::Qr(url) => rsx! { crate::share::QrCode { value: url } },
                }
            }
        }
    }
}

#[component]
fn Toasts() -> Element {
    let app = use_app();
    let toasts = app.toasts.read().clone();
    rsx! {
        div { class: "ui-toast-viewport", role: "region", "aria-label": "Notifications", tabindex: "-1", style: "--toast-frontmost-height: 40px;",
            for (i, toast) in toasts.into_iter().enumerate() {
                div { key: "{toast.id}", class: "ui-toast", role: "dialog", tabindex: "0", "data-type": "success",
                    style: "--toast-swipe-movement-x: 0px; --toast-swipe-movement-y: 0px; --toast-index: {i}; --toast-offset-y: {i * 40}px; --toast-height: 40px;",
                    Tabler { name: "check", size: 16, class: "ui-success-icon" }
                    div { h2 { "data-type": "success", "{toast.message}" } }
                }
            }
        }
    }
}

#[component]
pub fn Popups() -> Element {
    let app = use_app();
    rsx! {
        match *app.overlay.read() {
            Some(open) if open.kind == Kind::Settings => rsx! { Settings {} },
            Some(open) if open.kind == Kind::Share => rsx! { crate::share::SharePopup {} },
            Some(open) => rsx! { Menu { key: "{open.kind:?}-{open.by_hover}", open } },
            None => rsx! {},
        }
        Tooltip {}
        Toasts {}
    }
}
