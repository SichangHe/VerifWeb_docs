//! The icon catalog, translations, link lists and colour arithmetic.
use crate::arena::{self, Str};
use serde::Deserialize;
use std::collections::HashMap;

#[derive(Deserialize, Debug)]
pub struct Catalog {
    pub version: String,
    pub icons: Vec<Icon>,
}

#[derive(Deserialize, Debug)]
pub struct Icon {
    #[serde(deserialize_with = "arena::string")]
    pub title: Str,
    #[serde(deserialize_with = "arena::string")]
    pub slug: Str,
    #[serde(deserialize_with = "arena::string")]
    pub hex: Str,
    #[serde(deserialize_with = "arena::string")]
    pub source: Str,
    pub aliases: Option<Box<Aliases>>,
    pub path: crate::packed::Packed,
    #[serde(default, deserialize_with = "arena::option")]
    pub guidelines: Option<Str>,
    pub license: Option<Box<License>>,
}

#[derive(Deserialize, Debug, Default)]
#[serde(default)]
pub struct Aliases {
    #[serde(deserialize_with = "arena::list")]
    pub aka: Box<[Str]>,
    #[serde(deserialize_with = "arena::list")]
    pub old: Box<[Str]>,
    pub dup: Vec<Duplicate>,
    pub loc: serde_json::Map<String, serde_json::Value>,
}

#[derive(Deserialize, Debug)]
pub struct Duplicate {
    #[serde(deserialize_with = "arena::string")]
    pub title: Str,
    #[serde(default)]
    pub loc: serde_json::Map<String, serde_json::Value>,
}

#[derive(Deserialize, Debug)]
pub struct License {
    #[serde(rename = "type")]
    #[serde(deserialize_with = "arena::string")]
    pub kind: Str,
    #[serde(default, deserialize_with = "arena::option")]
    pub url: Option<Str>,
}

fn strings(map: &serde_json::Map<String, serde_json::Value>) -> impl Iterator<Item = String> + '_ {
    map.values().filter_map(|v| v.as_str().map(String::from))
}

impl Icon {
    /// White text on the brand colour (dark colour), else dark text.
    pub fn is_dark(&self) -> bool {
        luminance(rgb(&self.hex)) < 0.4
    }

    pub fn text_on_brand(&self) -> &'static str {
        if self.is_dark() { "#fff" } else { "#333" }
    }

    pub fn all_aliases(&self) -> Vec<String> {
        let Some(a) = &self.aliases else { return Vec::new() };
        let mut list: Vec<String> = a.aka.iter().chain(a.old.iter()).map(|s| s.to_string()).collect();
        for d in &a.dup {
            list.push(d.title.to_string());
            list.extend(strings(&d.loc));
        }
        list.extend(strings(&a.loc));
        let mut seen = std::collections::HashSet::new();
        list.retain(|s| seen.insert(s.clone()));
        list
    }

    /// The strings the fuzzy search looks at, in the original's order.
    pub fn search_terms(&self) -> Vec<String> {
        let mut terms = vec![self.title.to_string(), self.slug.to_string()];
        if let Some(a) = &self.aliases {
            terms.extend(a.aka.iter().map(|s| s.to_string()));
            terms.extend(a.old.iter().map(|s| s.to_string()));
            terms.extend(a.dup.iter().map(|d| d.title.to_string()));
            terms.extend(strings(&a.loc));
        }
        if let Some(l) = &self.license {
            if l.kind != "custom" {
                terms.push(l.kind.to_string());
            }
        }
        terms.retain(|t| !t.is_empty());
        terms
    }

    pub fn svg(&self) -> String {
        let title = self.title.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;");
        format!("<svg role=\"img\" viewBox=\"0 0 24 24\" xmlns=\"http://www.w3.org/2000/svg\"><title>{title}</title><path d=\"{}\"/></svg>", self.path.decode())
    }

    pub fn colored_svg(&self) -> String {
        self.svg().replacen("<svg ", &format!("<svg fill=\"#{}\" ", self.hex), 1)
    }
}

pub fn rgb(hex: &str) -> [u8; 3] {
    let h = hex.trim_start_matches('#');
    let part = |i: usize| h.get(i..i + 2).and_then(|s| u8::from_str_radix(s, 16).ok()).unwrap_or(0);
    [part(0), part(2), part(4)]
}

pub fn luminance(c: [u8; 3]) -> f64 {
    let f = |v: u8| {
        let v = v as f64 / 255.0;
        if v <= 0.03928 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) }
    };
    0.2126 * f(c[0]) + 0.7152 * f(c[1]) + 0.0722 * f(c[2])
}

/// The brand colour, moved towards black or white until it is visible on the card background.
pub fn contrast_color(hex: &str, dark_theme: bool, more_contrast: bool) -> String {
    let original = format!("#{hex}");
    let background = luminance(if dark_theme { [0x14; 3] } else { [255; 3] });
    let wanted = if dark_theme || more_contrast { 3.0 } else { 1.4 };
    let ratio = |c: [u8; 3]| {
        let l = luminance(c);
        (l.max(background) + 0.05) / (l.min(background) + 0.05)
    };
    let color = rgb(hex);
    if ratio(color) >= wanted {
        return original;
    }
    let target = if dark_theme { 255.0 } else { 0.0 };
    let mix = |t: u32| color.map(|v| (v as f64 + (target - v as f64) * t as f64 / 255.0 + 0.5).floor() as u8);
    let (mut low, mut high) = (1, 255);
    while low < high {
        let mid = (low + high) / 2;
        if ratio(mix(mid)) >= wanted { high = mid } else { low = mid + 1 }
    }
    let [r, g, b] = mix(low);
    format!("#{r:02X}{g:02X}{b:02X}")
}

pub type Section = HashMap<String, String>;

#[derive(Deserialize, Clone, PartialEq, Debug)]
pub struct Texts {
    #[serde(rename = "languageName")]
    pub language_name: String,
    #[serde(flatten)]
    pub sections: HashMap<String, serde_json::Value>,
}

pub const LANGUAGES: [&str; 25] = [
    "en", "zh", "zh-Hant", "ar", "nl-NL", "fi-FI", "fr-FR", "de-DE", "de-CH", "el-GR", "hi-IN", "it-IT", "ja-JP",
    "ko-KR", "nb-NO", "pl-PL", "pt-PT", "ro-RO", "ru-RU", "sr-Cyrl-RS", "sr-Latn-RS", "es-ES", "sv-SE", "tr-TR", "uk-UA",
];

pub type Translations = HashMap<String, Texts>;

pub fn translations() -> Translations {
    serde_json::from_str(include_str!("../data/i18n.json")).expect("translations")
}

impl Texts {
    pub fn get(&self, key: &str) -> String {
        let (section, name) = key.split_once('.').expect("section.name");
        self.sections.get(section).and_then(|s| s.get(name)).and_then(|v| v.as_str()).unwrap_or_default().to_string()
    }

    pub fn fill(&self, key: &str, value: &str) -> String {
        self.get(key).replacen("{}", value, 1)
    }
}

#[derive(Deserialize, PartialEq, Debug)]
pub struct Link {
    pub name: String,
    pub url: String,
    pub author: String,
    pub hex: String,
    pub path: String,
}

#[derive(Deserialize, PartialEq, Debug)]
pub struct Links {
    pub extensions: Vec<Link>,
    pub libraries: Vec<Link>,
}

#[derive(Deserialize)]
struct Tabler(HashMap<String, Vec<String>>);

thread_local! {
    static TABLER: Tabler = serde_json::from_str(include_str!("../data/tabler.json")).expect("icons");
    pub static LINKS: std::rc::Rc<Links> = std::rc::Rc::new(serde_json::from_str(include_str!("../data/links.json")).expect("links"));
}

pub fn tabler_paths(name: &str) -> Vec<String> {
    TABLER.with(|t| t.0.get(name).cloned().unwrap_or_default())
}
