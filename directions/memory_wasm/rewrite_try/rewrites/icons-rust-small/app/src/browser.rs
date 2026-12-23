//! Thin wrappers over browser APIs.
use dioxus::prelude::*;
use gloo_timers::future::TimeoutFuture;
use wasm_bindgen::prelude::*;
use wasm_bindgen::JsCast;
use web_sys::{Element, HtmlElement};

pub fn window() -> web_sys::Window {
    web_sys::window().expect("window")
}

pub fn document() -> web_sys::Document {
    window().document().expect("document")
}

pub fn by_id(id: &str) -> Option<HtmlElement> {
    document().get_element_by_id(id).and_then(|e| e.dyn_into().ok())
}

pub fn query(selector: &str) -> Option<HtmlElement> {
    document().query_selector(selector).ok().flatten().and_then(|e| e.dyn_into().ok())
}

pub fn active() -> Option<Element> {
    document().active_element()
}

pub fn focus(element: &HtmlElement) {
    let _ = element.focus();
}

pub fn focus_id(id: &str) {
    if let Some(e) = by_id(id) {
        focus(&e);
    }
}

/// Runs after the next render has reached the DOM.
/// Like `later`, but dropped together with the calling component (and its signals).
pub fn later_here(ms: u32, f: impl FnOnce() + 'static) {
    spawn(async move {
        TimeoutFuture::new(ms).await;
        f();
    });
}

/// The task outlives the component that asked for it.
pub fn later(ms: u32, f: impl FnOnce() + 'static) {
    dioxus::core::spawn_forever(async move {
        TimeoutFuture::new(ms).await;
        f();
    });
}

pub fn media(query: &str) -> bool {
    window().match_media(query).ok().flatten().is_some_and(|m| m.matches())
}

pub fn viewport() -> (f64, f64) {
    let size = |v: Result<JsValue, JsValue>| v.ok().and_then(|v| v.as_f64()).unwrap_or(0.0);
    (size(window().inner_width()), size(window().inner_height()))
}

pub fn load_setting(key: &str) -> Option<String> {
    let raw = window().local_storage().ok().flatten()?.get_item(key).ok().flatten()?;
    serde_json::from_str(&raw).ok()
}

pub fn save_setting(key: &str, value: &str) {
    if let Ok(Some(storage)) = window().local_storage() {
        let _ = storage.set_item(key, &serde_json::to_string(value).unwrap_or_default());
    }
}

pub fn url_param(name: &str) -> String {
    let search = window().location().search().unwrap_or_default();
    web_sys::UrlSearchParams::new_with_str(&search).ok().and_then(|p| p.get(name)).unwrap_or_default()
}

/// Sets or removes a query parameter of the current address.
pub fn set_url_param(name: &str, value: &str, replace: bool) {
    let location = window().location();
    let Ok(params) = web_sys::UrlSearchParams::new_with_str(&location.search().unwrap_or_default()) else { return };
    if value.is_empty() { params.delete(name) } else { params.set(name, value) }
    let search = String::from(params.to_string());
    let path = location.pathname().unwrap_or_default();
    let url = if search.is_empty() { path } else { format!("{path}?{search}") };
    let Ok(history) = window().history() else { return };
    let _ = if replace {
        history.replace_state_with_url(&JsValue::NULL, "", Some(&url))
    } else {
        history.push_state_with_url(&JsValue::NULL, "", Some(&url))
    };
}

pub fn url_with_params(base: &str, params: &[(&str, &str)]) -> String {
    let url = web_sys::Url::new(base).expect("url");
    for (k, v) in params {
        url.search_params().set(k, v);
    }
    url.href()
}

/// Copies through a hidden text area, as the original does.
pub fn copy(text: &str) -> bool {
    let document = document();
    let Ok(area) = document.create_element("textarea") else { return false };
    let area: web_sys::HtmlTextAreaElement = area.unchecked_into();
    area.set_value(text);
    let _ = area.set_attribute("readonly", "");
    let _ = area.set_attribute("style", "all:unset;contain:strict;position:absolute;left:-9999px;width:2em;height:2em;white-space:pre;font-size:12pt");
    let previous = active().and_then(|e| e.dyn_into::<HtmlElement>().ok());
    let Some(body) = document.body() else { return false };
    let _ = body.append_child(&area);
    area.select();
    let ok = document.unchecked_ref::<web_sys::HtmlDocument>().exec_command("copy").unwrap_or(false);
    area.remove();
    if let Some(e) = previous {
        focus(&e);
    }
    ok
}

pub fn download(href: &str, name: &str) {
    let Ok(a) = document().create_element("a") else { return };
    let a: web_sys::HtmlAnchorElement = a.unchecked_into();
    a.set_class_name("hidden");
    a.set_href(href);
    a.set_download(name);
    let Some(body) = document().body() else { return };
    let _ = body.append_child(&a);
    a.click();
    a.remove();
}

pub fn svg_data_url(svg: &str) -> String {
    format!("data:image/svg+xml;charset=utf-8,{}", String::from(js_sys::encode_uri_component(svg)))
}

/// Draws the SVG on a canvas and saves it; like the original, the bytes are PNG whatever the name says.
pub fn download_raster(svg: &str, size: u32, name: String) {
    let Ok(image) = web_sys::HtmlImageElement::new() else { return };
    image.set_width(size);
    image.set_height(size);
    let loaded = image.clone();
    let onload = Closure::once_into_js(move || {
        let Ok(canvas) = document().create_element("canvas") else { return };
        let canvas: web_sys::HtmlCanvasElement = canvas.unchecked_into();
        let ratio = window().device_pixel_ratio();
        canvas.set_width((size as f64 * ratio) as u32);
        canvas.set_height((size as f64 * ratio) as u32);
        let Some(context) = canvas.get_context("2d").ok().flatten() else { return };
        let context: web_sys::CanvasRenderingContext2d = context.unchecked_into();
        let _ = context.scale(ratio, ratio);
        let _ = context.draw_image_with_html_image_element_and_dw_and_dh(&loaded, 0.0, 0.0, size as f64, size as f64);
        let save = Closure::once_into_js(move |blob: Option<web_sys::Blob>| {
            let Some(url) = blob.and_then(|b| web_sys::Url::create_object_url_with_blob(&b).ok()) else { return };
            download(&url, &name);
        });
        let _ = canvas.to_blob(save.unchecked_ref());
    });
    image.set_onload(Some(onload.unchecked_ref()));
    image.set_src(&svg_data_url(svg));
}

/// PDF export keeps the original's JavaScript libraries, loaded on first use.
#[wasm_bindgen(inline_js = "export async function save_pdf(d, slug) {
  const { jsPDF } = await import('/assets/jspdf.es.min-iAK00Asn.js');
  await import('/assets/svg2pdf.es.min-BKs1nO3H.js');
  const ns = 'http://www.w3.org/2000/svg', svg = document.createElementNS(ns, 'svg');
  svg.setAttributeNS(null, 'role', 'img'); svg.setAttributeNS(null, 'viewBox', '0 0 24 24');
  const title = document.createElementNS(ns, 'title'); title.textContent = slug;
  const path = document.createElementNS(ns, 'path'); path.setAttributeNS(null, 'd', d); svg.append(title, path);
  const pdf = new jsPDF(); await pdf.svg(svg, { x: 0, y: 0, width: 24, height: 24 }); pdf.save(slug + '.pdf');
}")]
extern "C" {
    pub fn save_pdf(path: &str, slug: &str) -> js_sys::Promise;
}

pub async fn fetch_text(url: &str, progress: impl Fn(u32)) -> Option<String> {
    use wasm_bindgen_futures::JsFuture;
    let response: web_sys::Response = JsFuture::from(window().fetch_with_str(url)).await.ok()?.dyn_into().ok()?;
    if !response.ok() {
        return None;
    }
    progress(0);
    JsFuture::from(response.text().ok()?).await.ok()?.as_string()
}

pub fn listen(target: &web_sys::EventTarget, event: &str, capture: bool, f: impl FnMut(web_sys::Event) + 'static) {
    let closure = Closure::<dyn FnMut(web_sys::Event)>::new(f);
    let _ = target.add_event_listener_with_callback_and_bool(event, closure.as_ref().unchecked_ref(), capture);
    closure.forget();
}

/// Elements that Tab visits inside `root`, in document order.
pub fn tabbables(root: &Element) -> Vec<HtmlElement> {
    let selector = "a[href], button:not([disabled]), input:not([tabindex='-1']), [tabindex]:not([tabindex='-1'])";
    let Ok(list) = root.query_selector_all(selector) else { return Vec::new() };
    (0..list.length()).filter_map(|i| list.item(i)?.dyn_into::<HtmlElement>().ok()).collect()
}

pub async fn fetch_bytes(url: &str) -> Option<js_sys::Uint8Array> {
    use wasm_bindgen_futures::JsFuture;
    let response: web_sys::Response = JsFuture::from(window().fetch_with_str(url)).await.ok()?.dyn_into().ok()?;
    if !response.ok() {
        return None;
    }
    let buffer = JsFuture::from(response.array_buffer().ok()?).await.ok()?;
    Some(js_sys::Uint8Array::new(&buffer))
}

/// Feeds a JS-owned byte array to a parser a chunk at a time, so Wasm memory never holds the whole text.
struct JsReader<'a> { bytes: &'a js_sys::Uint8Array, at: u32 }

impl std::io::Read for JsReader<'_> {
    fn read(&mut self, out: &mut [u8]) -> std::io::Result<usize> {
        let n = (out.len() as u32).min(self.bytes.length() - self.at);
        self.bytes.subarray(self.at, self.at + n).copy_to(&mut out[..n as usize]);
        self.at += n;
        Ok(n as usize)
    }
}

pub fn from_js_json<T: serde::de::DeserializeOwned>(bytes: &js_sys::Uint8Array) -> serde_json::Result<T> {
    // `Response.text()` drops a byte order mark, so skip one here too.
    let bom = bytes.length() >= 3 && (bytes.get_index(0), bytes.get_index(1), bytes.get_index(2)) == (0xEF, 0xBB, 0xBF);
    serde_json::from_reader(std::io::BufReader::with_capacity(1 << 16, JsReader { bytes, at: if bom { 3 } else { 0 } }))
}
