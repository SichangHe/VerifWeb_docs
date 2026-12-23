//! The details dialog of the selected icon.
use crate::{data, state::*, widgets::*};
use crate::header::Trigger;
use dioxus::prelude::*;

#[component]
fn Field(title: String, children: Element) -> Element {
    rsx! {
        div { class: "flex flex-col",
            div { class: "modal-title", "{title}" }
            {children}
        }
    }
}

#[component]
fn UrlField(url: String, #[props(default)] label: Option<String>) -> Element {
    let label = label.unwrap_or_else(|| {
        let bare = url.strip_prefix("https://").or_else(|| url.strip_prefix("http://")).unwrap_or(&url);
        bare.strip_prefix("www.").unwrap_or(bare).to_string()
    });
    rsx! {
        CopyText { text: url.clone(),
            ExtLink { nofollow: true, ltr: true, href: url.clone(), title: url.clone(), "{label}" }
        }
    }
}

#[component]
pub fn IconDialog() -> Element {
    let app = use_app();
    let store = app.store.read();
    let slug = app.slug.read().clone();
    let Some(icon) = store.as_ref().and_then(|s| s.by_slug(&slug)) else { return rsx! {} };
    let dark = app.is_dark();
    let actual = *app.actual_colors.read();
    let brand = format!("#{}", icon.hex);
    let fill = if actual { brand.clone() } else { data::contrast_color(&icon.hex, dark, *app.more_contrast.read()) };
    let theme = if !actual {
        app.color_scheme()
    } else if icon.is_dark() {
        "light"
    } else {
        "dark"
    };
    let aliases = icon.all_aliases();
    let source_title = if icon.guidelines.as_deref() == Some(icon.source.as_str()) { "modal.sourceAndGuidelines" } else { "modal.source" };
    let guidelines = icon.guidelines.clone().filter(|g| *g != icon.source);
    let copy_svg = app.fill("modal.copy", "SVG");
    let copy_cdn = app.fill("modal.copy", "CDN");
    let button = "ui-button ";

    rsx! {
        div { class: "ui-dialog-backdrop", "data-open": "", role: "presentation", "aria-hidden": "true" }
        div { class: "ui-dialog-viewport", "data-open": "", role: "presentation", id: "dialog-viewport",
            div { class: "ui-dialog", id: "dialog", role: "dialog", tabindex: "-1", "data-open": "",
                "data-ui-overlay": "dialog", "data-ui-theme": theme, style: "--nested-dialogs: 0;",
                h2 { class: "sr-only", "{icon.title}" }
                if app.layout().is_mobile {
                    button { class: "ui-dialog-close", r#type: "button", "aria-label": app.text("global.close"),
                        onclick: move |_| app.close_dialog(),
                        Tabler { name: "x", size: 18 }
                    }
                }
                div { class: "ui-dialog-details",
                    div {
                        div { class: "flex h-full items-center justify-center",
                            svg { "aria-hidden": "true", class: "ui-dialog-icon", fill: "{fill}", view_box: "0 0 24 24", path { d: "{icon.path}" } }
                        }
                    }
                    div {
                        Field { key: "title-{slug}", title: app.text("modal.title"),
                            CopyText { key: "{slug}", text: icon.title.clone(), bdi { "{icon.title}" } }
                        }
                        if !aliases.is_empty() {
                            Field { title: app.text("modal.aliases"),
                                div { class: "flex gap-2",
                                    for alias in aliases {
                                        div { key: "{alias}", class: "modal-text", bdi { "{alias}" } }
                                    }
                                }
                            }
                        }
                        Field { title: app.text("modal.color"),
                            div {
                                CopyText { key: "{brand}", text: brand.clone(),
                                    span { class: "ui-brand-color", dir: "ltr", style: "color: {icon.text_on_brand()}; background-color: {brand};", "{brand}" }
                                }
                            }
                        }
                        Field { title: app.text(source_title), UrlField { key: "{icon.source}", url: icon.source.clone() } }
                        if let Some(url) = guidelines {
                            Field { title: app.text("modal.guidelines"), UrlField { key: "{url}", url: url.clone() } }
                        }
                        if let Some(license) = &icon.license {
                            Field { title: app.text("modal.license"),
                                if let Some(url) = &license.url {
                                    UrlField { key: "{url}", url: url.clone() }
                                } else {
                                    UrlField { key: "{license.kind}", url: format!("https://spdx.org/licenses/{}", license.kind), label: license.kind.clone() }
                                }
                            }
                        }
                    }
                }
                div { class: "ui-dialog-footer",
                    div { class: "flex flex-col items-center justify-center gap-1.25",
                        div { class: "flex flex-wrap justify-center gap-1.25",
                            button { class: button, r#type: "button", "data-variant": "default",
                                onclick: {
                                    let slug = slug.clone();
                                    move |_| app.copy_named("slug", &slug)
                                },
                                {app.fill("modal.copy", "Slug")}
                            }
                            Trigger { kind: Kind::CopySvg, class: button, "{copy_svg}" }
                            Trigger { kind: Kind::CopyCdn, class: button, "{copy_cdn}" }
                            Trigger { kind: Kind::Download, class: button, {app.text("modal.download")} }
                        }
                    }
                }
            }
        }
    }
}
