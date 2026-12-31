//! A small spreadsheet: the IronCalc engine (through its `UserModel`, as IronCalc's own web app) with a Dioxus UI.
//! It has no peers, so it does not need the send queue and never calls `flush_send_queue`.
use std::collections::HashMap;

use dioxus::prelude::*;
use dioxus::web::WebEventExt;
use ironcalc_base::expressions::types::Area;
use ironcalc_base::UserModel;
use wasm_bindgen::JsCast;

const N_ROWS: i32 = 1_048_576;
const N_COLUMNS: i32 = 26;
const ROW_HEIGHT: f64 = 28.0;
const HEADER_WIDTH: f64 = 60.0;
const VIEW_WIDTH: f64 = 1200.0;
const VIEW_HEIGHT: f64 = 700.0;

type Model = UserModel<'static>;

fn main() {
    dioxus::launch(app);
}

fn new_model() -> Model {
    let mut model = UserModel::new_empty("book", "en", "UTC", "en").expect("empty workbook");
    model.set_window_width(VIEW_WIDTH - HEADER_WIDTH);
    model.set_window_height(VIEW_HEIGHT - ROW_HEIGHT);
    model
}

fn column_name(column: i32) -> char {
    (b'A' + (column - 1) as u8) as char
}

/// Left edge of each column, and the right edge of the last one.
fn column_edges(model: &Model, sheet: u32) -> Vec<f64> {
    let mut x = HEADER_WIDTH;
    let mut edges = vec![x];
    for column in 1..=N_COLUMNS {
        x += model.get_column_width(sheet, column).unwrap_or(100.0);
        edges.push(x);
    }
    edges
}

fn report(result: Result<(), String>) {
    if let Err(message) = result {
        web_sys_log(&message);
    }
}

fn web_sys_log(message: &str) {
    #[wasm_bindgen::prelude::wasm_bindgen]
    extern "C" {
        #[wasm_bindgen(js_namespace = console)]
        fn warn(message: &str);
    }
    warn(message);
}

fn focus(element: Signal<Option<web_sys::HtmlElement>>) {
    if let Some(element) = element.peek().as_ref() {
        let _ = element.focus();
    }
}

fn html_element(event: &MountedEvent) -> web_sys::HtmlElement {
    event
        .downcast::<web_sys::Element>()
        .expect("a web element")
        .clone()
        .unchecked_into()
}

/// Writes the cell being edited, if any, to the engine.
fn commit(mut model: Signal<Model>, mut draft: Signal<Option<String>>) {
    let Some(text) = draft.take() else { return };
    let view = model.peek().get_selected_view();
    report(
        model
            .write()
            .set_user_input(view.sheet, view.row, view.column, &text),
    );
}

/// Scrolls the grid so that the selected cell is visible.
fn reveal(model: Signal<Model>, grid: Signal<Option<web_sys::HtmlElement>>) {
    let Some(grid) = grid.peek().clone() else {
        return;
    };
    let model = model.peek();
    let view = model.get_selected_view();
    let edges = column_edges(&model, view.sheet);
    let (left, right) = (edges[view.column as usize - 1], edges[view.column as usize]);
    let top = f64::from(view.row - 1) * ROW_HEIGHT;
    let (x, y) = (f64::from(grid.scroll_left()), f64::from(grid.scroll_top()));
    let new_x = if left - HEADER_WIDTH < x {
        left - HEADER_WIDTH
    } else {
        x.max(right - f64::from(grid.client_width()))
    };
    let new_y = if top < y {
        top
    } else {
        y.max(top + 2.0 * ROW_HEIGHT - f64::from(grid.client_height()))
    };
    grid.set_scroll_left(new_x as i32);
    grid.set_scroll_top(new_y as i32);
}

fn app() -> Element {
    let mut model = use_signal(new_model);
    let mut draft = use_signal(|| None::<String>);
    let mut scroll = use_signal(|| (0.0_f64, 0.0_f64));
    let mut saved_scroll = use_signal(HashMap::<u32, (i32, i32)>::new);
    let mut resizing = use_signal(|| None::<(i32, f64, f64)>);
    let mut grid = use_signal(|| None::<web_sys::HtmlElement>);
    let mut formula = use_signal(|| None::<web_sys::HtmlElement>);

    let mut show_sheet = move |sheet: u32| {
        commit(model, draft);
        let old = model.peek().get_selected_sheet();
        if let Some(element) = grid.peek().as_ref() {
            saved_scroll
                .write()
                .insert(old, (element.scroll_left(), element.scroll_top()));
        }
        report(model.write().set_selected_sheet(sheet));
        let (x, y) = saved_scroll.peek().get(&sheet).copied().unwrap_or_default();
        if let Some(element) = grid.peek().as_ref() {
            element.set_scroll_left(x);
            element.set_scroll_top(y);
        }
        scroll.set((f64::from(x), f64::from(y)));
    };

    let grid_key = move |event: KeyboardEvent| {
        let modifiers = event.modifiers();
        let command = modifiers.ctrl() || modifiers.meta();
        let key = event.key();
        match key {
            Key::ArrowUp | Key::ArrowDown | Key::ArrowLeft | Key::ArrowRight => {
                event.prevent_default();
                let mut m = model.write();
                report(if modifiers.shift() {
                    m.on_expand_selected_range(&key.to_string())
                } else {
                    match key {
                        Key::ArrowUp => m.on_arrow_up(),
                        Key::ArrowDown => m.on_arrow_down(),
                        Key::ArrowLeft => m.on_arrow_left(),
                        _ => m.on_arrow_right(),
                    }
                });
                drop(m);
                if !modifiers.shift() {
                    reveal(model, grid);
                }
            }
            Key::Delete | Key::Backspace => {
                let view = model.peek().get_selected_view();
                let [top, left, bottom, right] = view.range;
                let area = Area {
                    sheet: view.sheet,
                    row: top.min(bottom),
                    column: left.min(right),
                    width: (right - left).abs() + 1,
                    height: (bottom - top).abs() + 1,
                };
                report(model.write().range_clear_contents(&area));
            }
            Key::Character(c) if command && c.eq_ignore_ascii_case("z") => {
                event.prevent_default();
                report(model.write().undo());
            }
            Key::Character(c) if command && c.eq_ignore_ascii_case("y") => {
                event.prevent_default();
                report(model.write().redo());
            }
            Key::Character(c) if !command => {
                event.prevent_default();
                draft.set(Some(c));
                focus(formula);
            }
            Key::F2 => focus(formula),
            _ => {}
        }
    };

    let paste = move |event: ClipboardEvent| {
        event.prevent_default();
        let Ok(web_event) = event.as_web_event().dyn_into::<web_sys::ClipboardEvent>() else {
            return;
        };
        let Some(Ok(text)) = web_event
            .clipboard_data()
            .map(|data| data.get_data("text/plain"))
        else {
            return;
        };
        let view = model.peek().get_selected_view();
        let area = Area {
            sheet: view.sheet,
            row: view.row,
            column: view.column,
            width: 1,
            height: 1,
        };
        report(model.write().paste_csv_string(&area, &text));
    };

    let copy = move |event: ClipboardEvent| {
        event.prevent_default();
        let Ok(web_event) = event.as_web_event().dyn_into::<web_sys::ClipboardEvent>() else {
            return;
        };
        let Some(data) = web_event.clipboard_data() else {
            return;
        };
        // The engine's clipboard type exposes its text only through serde, which is how the upstream bindings read it.
        let Ok(clipboard) = model.peek().copy_to_clipboard() else {
            return;
        };
        let Ok(value) = serde_wasm_bindgen::to_value(&clipboard) else {
            return;
        };
        let Ok(csv) = js_sys::Reflect::get(&value, &"csv".into()) else {
            return;
        };
        let _ = data.set_data("text/plain", &csv.as_string().unwrap_or_default());
    };

    let m = model.read();
    let view = m.get_selected_view();
    let sheet = view.sheet;
    let edges = column_edges(&m, sheet);
    let total_width = edges[N_COLUMNS as usize];
    let total_height = f64::from(N_ROWS + 1) * ROW_HEIGHT;
    let (scroll_x, scroll_y) = scroll();
    let first_row = (scroll_y / ROW_HEIGHT) as i32 + 1;
    let last_row = (first_row + (VIEW_HEIGHT / ROW_HEIGHT) as i32).min(N_ROWS);
    let columns: Vec<i32> = (1..=N_COLUMNS)
        .filter(|&c| edges[c as usize] > scroll_x && edges[c as usize - 1] < scroll_x + VIEW_WIDTH)
        .collect();
    let [r0, c0, r1, c1] = view.range;
    let cells: Vec<(i32, i32, String, &str)> = (first_row..=last_row)
        .flat_map(|row| columns.iter().map(move |&column| (row, column)))
        .map(|(row, column)| {
            let text = m
                .get_formatted_cell_value(sheet, row, column)
                .unwrap_or_default();
            let class = if (row, column) == (view.row, view.column) {
                "cell active"
            } else if (r0.min(r1)..=r0.max(r1)).contains(&row)
                && (c0.min(c1)..=c0.max(c1)).contains(&column)
            {
                "cell selected"
            } else {
                "cell"
            };
            (row, column, text, class)
        })
        .collect();
    let content = draft().unwrap_or_else(|| {
        m.get_cell_content(sheet, view.row, view.column)
            .unwrap_or_default()
    });
    let address = format!("{}{}", column_name(view.column), view.row);
    let sheets: Vec<String> = m
        .get_worksheets_properties()
        .into_iter()
        .map(|p| p.name)
        .collect();
    let (can_undo, can_redo) = (m.can_undo(), m.can_redo());
    drop(m);

    rsx! {
        div { class: "bar",
            button { class: "undo", disabled: !can_undo, onclick: move |_| report(model.write().undo()), "Undo" }
            button { class: "redo", disabled: !can_redo, onclick: move |_| report(model.write().redo()), "Redo" }
            span { class: "name", "{address}" }
            input {
                class: "formula",
                value: "{content}",
                onmounted: move |e| formula.set(Some(html_element(&e))),
                oninput: move |e| draft.set(Some(e.value())),
                onkeydown: move |e: KeyboardEvent| match e.key() {
                    Key::Enter => {
                        commit(model, draft);
                        report(model.write().on_arrow_down());
                        focus(grid);
                        reveal(model, grid);
                    }
                    Key::Escape => {
                        draft.set(None);
                        focus(grid);
                    }
                    _ => {}
                },
            }
        }
        div {
            class: "grid",
            tabindex: "0",
            onmounted: move |e| grid.set(Some(html_element(&e))),
            onscroll: move |_| {
                if let Some(element) = grid.peek().as_ref() {
                    scroll.set((f64::from(element.scroll_left()), f64::from(element.scroll_top())));
                }
            },
            onkeydown: grid_key,
            onpaste: paste,
            oncopy: copy,
            onmouseup: move |e: MouseEvent| {
                if let Some((column, start_x, width)) = resizing.take() {
                    let width = (width + e.client_coordinates().x - start_x).max(20.0);
                    let sheet = model.peek().get_selected_sheet();
                    report(model.write().set_columns_width(sheet, column, column, width));
                }
            },
            div { style: "position: relative; width: {total_width}px; height: {total_height}px;",
                div { class: "head corner", style: "left: {scroll_x}px; top: {scroll_y}px; width: {HEADER_WIDTH}px;" }
                for &column in &columns {
                    div {
                        key: "c{column}",
                        class: "head",
                        style: "left: {edges[column as usize - 1]}px; top: {scroll_y}px; width: {edges[column as usize] - edges[column as usize - 1]}px;",
                        "{column_name(column)}"
                        div {
                            class: "resize",
                            "data-column": "{column}",
                            onmousedown: {
                                let width = edges[column as usize] - edges[column as usize - 1];
                                move |e: MouseEvent| resizing.set(Some((column, e.client_coordinates().x, width)))
                            },
                        }
                    }
                }
                for row in first_row..=last_row {
                    div {
                        key: "r{row}",
                        class: "head row",
                        style: "left: {scroll_x}px; top: {f64::from(row) * ROW_HEIGHT}px; width: {HEADER_WIDTH}px;",
                        "{row}"
                    }
                }
                for (row, column, text, class) in cells {
                    div {
                        key: "{row}:{column}",
                        class,
                        "data-cell": "{column_name(column)}{row}",
                        style: "left: {edges[column as usize - 1]}px; top: {f64::from(row) * ROW_HEIGHT}px; width: {edges[column as usize] - edges[column as usize - 1]}px;",
                        onmousedown: move |_| {
                            commit(model, draft);
                            report(model.write().set_selected_cell(row, column));
                        },
                        onmouseenter: move |e: MouseEvent| {
                            if e.held_buttons().contains(dioxus::html::input_data::MouseButton::Primary) && resizing.peek().is_none() {
                                report(model.write().on_area_selecting(row, column));
                            }
                        },
                        ondoubleclick: move |_| focus(formula),
                        "{text}"
                    }
                }
            }
        }
        div { class: "tabs",
            for (i, name) in sheets.into_iter().enumerate() {
                button {
                    key: "{i}",
                    class: if i as u32 == sheet { "tab current" } else { "tab" },
                    onclick: move |_| show_sheet(i as u32),
                    "{name}"
                }
            }
            button {
                class: "add",
                onclick: move |_| {
                    commit(model, draft);
                    report(model.write().new_sheet());
                    let last = model.peek().get_worksheets_properties().len() as u32 - 1;
                    show_sheet(last);
                },
                "+"
            }
        }
    }
}
