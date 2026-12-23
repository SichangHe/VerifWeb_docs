//! Application state shared by all components, and the actions that change it.
use crate::{browser, data, search::Searcher};
use dioxus::prelude::*;
use std::rc::Rc;

pub struct Catalogue {
    pub version: String,
    pub icons: Vec<data::Icon>,
    searcher: Searcher,
}

impl Catalogue {
    pub fn new(catalog: data::Catalog) -> Self {
        let searcher = Searcher::new(catalog.icons.iter().map(data::Icon::search_terms));
        let mut icons = catalog.icons;
        icons.shrink_to_fit();
        Catalogue { version: catalog.version, icons, searcher }
    }

    pub fn filter(&self, query: &str) -> Vec<usize> {
        if query.trim().is_empty() { (0..self.icons.len()).collect() } else { self.searcher.search(query) }
    }

    pub fn by_slug(&self, slug: &str) -> Option<&data::Icon> {
        self.icons.iter().find(|i| i.slug == slug)
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Kind {
    Logo,
    Settings,
    Language,
    Extensions,
    GitHub,
    CopySvg,
    CopyCdn,
    Download,
    Share,
}

impl Kind {
    pub fn trigger(self) -> &'static str {
        match self {
            Kind::Logo => "t-logo",
            Kind::Settings => "t-settings",
            Kind::Language => "t-lang",
            Kind::Extensions => "t-ext",
            Kind::GitHub => "t-github",
            Kind::CopySvg => "t-svg",
            Kind::CopyCdn => "t-cdn",
            Kind::Download => "t-download",
            Kind::Share => "t-share",
        }
    }

    pub fn is_menu(self) -> bool {
        !matches!(self, Kind::Settings | Kind::Share)
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Overlay {
    pub kind: Kind,
    pub by_hover: bool,
    pub by_keyboard: bool,
    pub opened_at: f64,
}

#[derive(Clone, PartialEq, Debug)]
pub enum TipContent {
    Text(String),
    Qr(String),
}

#[derive(Clone, PartialEq, Debug)]
pub struct Tip {
    pub anchor: String,
    pub content: TipContent,
}

#[derive(Clone, PartialEq, Debug)]
pub struct Toast {
    pub id: u32,
    pub message: String,
}

#[derive(Clone, Copy)]
pub struct App {
    pub translations: Signal<Rc<data::Translations>>,
    pub store: Signal<Option<Rc<Catalogue>>>,
    pub load_failed: Signal<bool>,
    pub language: Signal<String>,
    pub theme: Signal<String>,
    pub system_dark: Signal<bool>,
    pub more_contrast: Signal<bool>,
    pub zoom: Signal<u32>,
    pub actual_colors: Signal<bool>,
    pub query: Signal<String>,
    pub slug: Signal<String>,
    /// Whether the dialog was opened from its card, which then gets the focus back.
    pub from_card: Signal<bool>,
    pub size: Signal<(f64, f64)>,
    pub overlay: Signal<Option<Overlay>>,
    pub mastodon: Signal<bool>,
    pub highlighted: Signal<Option<usize>>,
    pub tip: Signal<Option<Tip>>,
    pub toasts: Signal<Vec<Toast>>,
    pub next_toast: Signal<u32>,
    pub hover_timer: Signal<u32>,
    pub tip_timer: Signal<u32>,
}

#[derive(Clone, Copy, PartialEq)]
pub struct Layout {
    pub is_mobile: bool,
    pub per_row: usize,
    pub card: f64,
    pub margin: f64,
    pub width: f64,
    pub height: f64,
}

pub fn use_app_provider() -> App {
    let app = App {
        translations: use_signal(|| Rc::new(data::translations())),
        store: use_signal(|| None),
        load_failed: use_signal(|| false),
        language: use_signal(|| browser::load_setting("languageCode").unwrap_or_else(|| "en".into())),
        theme: use_signal(|| browser::load_setting("colorTheme").unwrap_or_else(|| "auto".into())),
        system_dark: use_signal(|| browser::media("(prefers-color-scheme: dark)")),
        more_contrast: use_signal(|| browser::media("(prefers-contrast: more)")),
        zoom: use_signal(|| 100),
        actual_colors: use_signal(|| false),
        query: use_signal(|| browser::url_param("q")),
        slug: use_signal(|| browser::url_param("slug")),
        from_card: use_signal(|| false),
        size: use_signal(browser::viewport),
        overlay: use_signal(|| None),
        mastodon: use_signal(|| false),
        highlighted: use_signal(|| None),
        tip: use_signal(|| None),
        toasts: use_signal(Vec::new),
        next_toast: use_signal(|| 0),
        hover_timer: use_signal(|| 0),
        tip_timer: use_signal(|| 0),
    };
    use_context_provider(|| app)
}

pub fn use_app() -> App {
    use_context::<App>()
}

impl App {
    pub fn language_code(&self) -> &'static str {
        let chosen = self.language.read();
        data::LANGUAGES.iter().copied().find(|c| *c == *chosen).unwrap_or("en")
    }

    /// Text of the current language, "section.name".
    pub fn text(&self, key: &str) -> String {
        self.translations.read()[self.language_code()].get(key)
    }

    pub fn fill(&self, key: &str, value: &str) -> String {
        self.translations.read()[self.language_code()].fill(key, value)
    }

    pub fn is_dark(&self) -> bool {
        match self.theme.read().as_str() {
            "dark" => true,
            "light" => false,
            _ => *self.system_dark.read(),
        }
    }

    pub fn color_scheme(&self) -> &'static str {
        if self.is_dark() { "dark" } else { "light" }
    }

    pub fn layout(&self) -> Layout {
        let (inner, height) = *self.size.read();
        let is_mobile = inner < 435.0;
        let width = inner - 20.0 + 5.0;
        let card = if is_mobile { width * 33.3 / 100.0 - 5.0 } else { *self.zoom.read() as f64 };
        Layout {
            is_mobile,
            per_row: (width / (card + 5.0)).floor().max(1.0) as usize,
            card,
            margin: ((width % (card + 5.0)) / 2.0).floor() + 10.0,
            width: inner,
            height,
        }
    }

    pub fn set_query(mut self, value: String) {
        browser::set_url_param("q", &value, true);
        self.query.set(value);
    }

    pub fn select_icon(mut self, slug: String) {
        browser::set_url_param("slug", &slug, false);
        self.slug.set(slug);
    }

    pub fn close_dialog(mut self) {
        let slug = self.slug.peek().clone();
        self.select_icon(String::new());
        self.overlay.set(None);
        let back = if *self.from_card.peek() { format!("icon-{slug}") } else { "search".to_string() };
        self.from_card.set(false);
        browser::later(0, move || browser::focus_id(&back));
    }

    pub fn open_overlay(mut self, kind: Kind, by_hover: bool, by_keyboard: bool) {
        self.highlighted.set(by_keyboard.then_some(0).filter(|_| kind.is_menu()));
        self.mastodon.set(false);
        self.tip.set(None);
        self.overlay.set(Some(Overlay { kind, by_hover, by_keyboard, opened_at: js_sys::Date::now() }));
    }

    pub fn close_overlay(mut self, return_focus: bool) {
        let Some(open) = *self.overlay.peek() else { return };
        if return_focus {
            browser::focus_id(open.kind.trigger());
        }
        self.overlay.set(None);
        self.mastodon.set(false);
        self.highlighted.set(None);
    }

    pub fn click_trigger(mut self, kind: Kind, by_keyboard: bool) {
        self.cancel_hover();
        let current = *self.overlay.peek();
        match current {
            Some(open) if open.kind == kind => {
                if open.by_hover && js_sys::Date::now() - open.opened_at < 500.0 {
                    self.overlay.set(Some(Overlay { by_hover: false, ..open }));
                } else {
                    self.close_overlay(false);
                }
            }
            _ => self.open_overlay(kind, false, by_keyboard),
        }
    }

    pub fn cancel_hover(mut self) {
        *self.hover_timer.write() += 1;
    }

    /// Opens a menu or popover after the pointer rests on its trigger.
    pub fn hover_enter(mut self, kind: Kind) {
        self.cancel_hover();
        let ticket = *self.hover_timer.peek();
        browser::later(100, move || {
            let free = self.overlay.peek().is_none_or(|o| o.kind != kind);
            if *self.hover_timer.peek() == ticket && free {
                self.open_overlay(kind, true, false);
            }
        });
    }

    pub fn hover_leave(mut self) {
        self.cancel_hover();
        let ticket = *self.hover_timer.peek();
        browser::later(100, move || {
            if *self.hover_timer.peek() == ticket && self.overlay.peek().is_some_and(|o| o.by_hover) {
                self.close_overlay(false);
            }
        });
    }

    pub fn show_tip(mut self, anchor: &str, content: TipContent) {
        *self.tip_timer.write() += 1;
        let ticket = *self.tip_timer.peek();
        let tip = Tip { anchor: anchor.to_string(), content };
        browser::later(100, move || {
            if *self.tip_timer.peek() == ticket {
                self.tip.set(Some(tip));
            }
        });
    }

    pub fn hide_tip(mut self) {
        *self.tip_timer.write() += 1;
        if self.tip.peek().is_some() {
            self.tip.set(None);
        }
    }

    pub fn toast(mut self, message: String) {
        let id = *self.next_toast.peek();
        self.next_toast.set(id + 1);
        self.toasts.write().insert(0, Toast { id, message });
        self.toasts.write().truncate(3);
        browser::later(3000, move || self.toasts.write().retain(|t| t.id != id));
    }

    pub fn copy_named(self, name: &str, value: &str) {
        if browser::copy(value) {
            self.toast(self.fill("modal.copied", name));
        }
    }
}
