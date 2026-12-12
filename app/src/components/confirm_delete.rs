use wasm_bindgen::closure::Closure;
use wasm_bindgen::{JsCast, JsValue};

use rustex1_kit::h::{lit, m, Node};
use rustex1_kit::mjs::Def;
use rustex1_kit::{js, lifecycle, mjs};

use crate::css;

const STORE: &str = "confirmDelete";

pub const CSS: &str = r#"
.cdel-overlay {
  position: fixed; inset: 0; z-index: 210;
  display: flex; align-items: center; justify-content: center;
  background: rgba(0, 0, 0, .62);
}
.cdel-card {
  width: min(392px, calc(100vw - 32px));
  display: flex; flex-direction: column; gap: 9px;
  padding: 16px;
  border: 1px solid var(--border);
  border-radius: 12px;
  background: var(--panel);
  box-shadow: 0 18px 50px rgba(0, 0, 0, .55);
}
.cdel-head { display: flex; align-items: center; gap: 8px; }
.cdel-head .ph { font-size: 16px; color: var(--err, #ef4444); }
.cdel-title { font: 600 13px/1.4 var(--sans); color: var(--text); }
.cdel-body { margin: 0; font: 400 12.5px/1.55 var(--sans); color: var(--muted); }
.cdel-actions { display: flex; gap: 8px; justify-content: flex-end; padding-top: 5px; }
.cdel-btn {
  display: inline-flex; align-items: center; gap: 6px;
  padding: 6px 12px;
  border: 1px solid var(--border); border-radius: 8px;
  background: var(--panel-2); color: var(--text);
  font: 500 12px/1.4 var(--sans); cursor: pointer;
}
.cdel-btn:hover { border-color: var(--accent); }
.cdel-btn.danger {
  background: color-mix(in srgb, var(--err, #ef4444) 16%, var(--panel-2));
  border-color: color-mix(in srgb, var(--err, #ef4444) 52%, transparent);
}
.cdel-btn.danger:hover {
  background: color-mix(in srgb, var(--err, #ef4444) 28%, var(--panel-2));
}
.cdel-btn:focus-visible { outline: 2px solid var(--accent); outline-offset: 1px; }
"#;

pub fn dialog() -> Node {
    m("div")
        .class("cdel-overlay")
        .show("$store.confirmDelete.open")
        .attr("role", "dialog")
        .attr("aria-modal", "true")
        .on(
            "click",
            "$event.target === $event.currentTarget && $store.confirmDelete.cancel()",
        )
        .kids(vec![m("div").class("cdel-card").kids(vec![
            m("div").class("cdel-head").kids(vec![
                Node::icon("trash"),
                m("span").class("cdel-title").text("$store.confirmDelete.title"),
            ]),
            m("p")
                .class("cdel-body")
                .child(lit(
                    "These conversations and their turns are removed for good. This can't be undone.",
                )),
            m("div").class("cdel-actions").kids(vec![
                m("button")
                    .class("cdel-btn")
                    .attr("type", "button")
                    .attr("data-cdel", "cancel")
                    .on("click", "$store.confirmDelete.cancel()")
                    .child(m("span").child(lit("Cancel"))),
                m("button")
                    .class("cdel-btn danger")
                    .attr("type", "button")
                    .on("click", "$store.confirmDelete.confirm()")
                    .kids(vec![
                        Node::icon("trash"),
                        m("span").text("$store.confirmDelete.confirmLabel"),
                    ]),
            ]),
        ])])
}

pub fn demo() -> Node {
    m("div").class("cdel-demo").kids(vec![
        m("button")
            .class("cdel-btn")
            .attr("type", "button")
            .on("click", "$store.samples.askDelete()")
            .kids(vec![
                Node::icon("trash"),
                m("span").child(lit("Preview the prompt")),
            ]),
        dialog(),
    ])
}

fn on_app_page() -> bool {
    let path = js::get_str(&js::get(&js::global(), "location"), "pathname");
    !path.starts_with("/login") && !path.starts_with("/storybook") && !path.starts_with("/test")
}

fn is_text_entry(el: &JsValue) -> bool {
    if el.is_null() || el.is_undefined() || js::is_missing(el) {
        return false;
    }
    let tag = js::get_str(el, "tagName").to_ascii_lowercase();
    if tag == "input" || tag == "textarea" || tag == "select" {
        return true;
    }
    js::get_bool(el, "isContentEditable")
}

fn to_js(ids: &[String]) -> JsValue {
    let arr = js_sys::Array::new();
    for id in ids {
        arr.push(&JsValue::from_str(id));
    }
    arr.into()
}

fn ids_in(store: &JsValue, field: &str) -> Vec<String> {
    js::get(store, field)
        .dyn_into::<js_sys::Array>()
        .map(|a| {
            a.iter()
                .filter_map(|v| v.as_string())
                .filter(|s| !s.is_empty())
                .collect()
        })
        .unwrap_or_default()
}

pub fn selected_ids() -> Vec<String> {
    ids_in(&mjs::store_ref("ptree"), "selected")
}

fn plural(n: usize) -> &'static str {
    if n == 1 {
        "session"
    } else {
        "sessions"
    }
}

fn prompt(_this: JsValue, args: js_sys::Array) -> JsValue {
    let store = mjs::store_ref(STORE);
    let ids: Vec<String> = js::arg(&args, 0)
        .dyn_into::<js_sys::Array>()
        .map(|a| {
            a.iter()
                .filter_map(|v| v.as_string())
                .filter(|s| !s.is_empty())
                .collect()
        })
        .unwrap_or_default();
    if ids.is_empty() {
        return JsValue::UNDEFINED;
    }
    let n = ids.len();
    js::set(&store, "ids", &to_js(&ids));
    js::set_num(&store, "count", n as f64);
    js::set_str(&store, "title", &format!("Delete {} {}?", n, plural(n)));
    js::set_str(&store, "confirmLabel", &format!("Delete {}", n));
    js::set_bool(&store, "open", true);
    mjs::redraw();
    focus_cancel();
    JsValue::UNDEFINED
}

fn focus_cancel() {
    let token = lifecycle::token();
    let cb = Closure::wrap(Box::new(move |_v: JsValue| {
        if !lifecycle::am_current_token(&token) {
            return;
        }
        let Some(btn) = js::query(".cdel-overlay [data-cdel='cancel']") else {
            return;
        };
        if !js::is_missing(&btn) {
            js::call(&btn, "focus", &[]);
        }
    }) as Box<dyn FnMut(JsValue)>);
    js::call(
        &js::global(),
        "requestAnimationFrame",
        &[cb.into_js_value()],
    );
}

fn cancel(_this: JsValue, _args: js_sys::Array) -> JsValue {
    let store = mjs::store_ref(STORE);
    js::set_bool(&store, "open", false);
    js::set(&store, "ids", &js_sys::Array::new().into());
    mjs::redraw();
    JsValue::UNDEFINED
}

fn confirm(_this: JsValue, _args: js_sys::Array) -> JsValue {
    let ids = ids_in(&mjs::store_ref(STORE), "ids");
    cancel(JsValue::UNDEFINED, js_sys::Array::new());
    if ids.is_empty() || !on_app_page() {
        return JsValue::UNDEFINED;
    }
    drop_from_selection(&ids);
    let live = mjs::store_ref("live");
    js::call(&live, "deleteSessions", &[to_js(&ids)]);
    JsValue::UNDEFINED
}

fn drop_from_selection(ids: &[String]) {
    let store = mjs::store_ref("ptree");
    let keep = js_sys::Array::new();
    for row in js_sys::Array::from(&js::get(&store, "selected")).iter() {
        if let Some(id) = row.as_string() {
            if !ids.iter().any(|gone| gone == &id) {
                keep.push(&row);
            }
        }
    }
    js::set(&store, "selected", &keep.into());
    if let Some(anchor) = js::get(&store, "anchor").as_string() {
        if ids.iter().any(|gone| gone == &anchor) {
            js::set_str(&store, "anchor", "");
        }
    }
}

fn on_keydown(_this: JsValue, args: js_sys::Array) {
    let event = js::arg(&args, 0);
    if js::get_bool(&event, "repeat") || js::get_bool(&event, "isComposing") {
        return;
    }
    let key = js::get_str(&event, "key");
    let store = mjs::store_ref(STORE);
    let open_now = js::get_bool(&store, "open");

    if open_now {
        match key.as_str() {
            "Escape" => {
                js::call(&event, "preventDefault", &[]);
                cancel(JsValue::UNDEFINED, js_sys::Array::new());
            }
            "Enter" if !is_text_entry(&js::get(&event, "target"))
                && js::get_str(&js::get(&event, "target"), "tagName").to_ascii_lowercase() != "button" =>
            {
                js::call(&event, "preventDefault", &[]);
                confirm(JsValue::UNDEFINED, js_sys::Array::new());
            }
            _ => {}
        }
        return;
    }

    if key != "Delete" || !on_app_page() {
        return;
    }
    let target = js::get(&event, "target");
    if is_text_entry(&target) {
        return;
    }
    let ids = selected_ids();
    if ids.is_empty() {
        return;
    }
    js::call(&event, "preventDefault", &[]);
    prompt(JsValue::UNDEFINED, {
        let a = js_sys::Array::new();
        a.push(&to_js(&ids));
        a
    });
}

pub fn register() {
    css::inject("confirm-delete", CSS);
    let mut d = Def::new().named("store confirmDelete");
    d.val("ids", &js_sys::Array::new().into())
        .bool("open", false)
        .num("count", 0.0)
        .str("title", "Delete sessions?")
        .str("confirmLabel", "Delete")
        .method("prompt", prompt)
        .method("cancel", cancel)
        .method("confirm", confirm);
    mjs::store(STORE, &d.finish());

    let token = lifecycle::token();
    let cb = Closure::wrap(Box::new(move |event: JsValue| {
        if lifecycle::am_current_token(&token) {
            on_keydown(JsValue::UNDEFINED, {
                let a = js_sys::Array::new();
                a.push(&event);
                a
            });
        }
    }) as Box<dyn FnMut(JsValue)>);
    let document = js::get(&js::global(), "document");
    js::call(
        &document,
        "addEventListener",
        &[JsValue::from_str("keydown"), cb.into_js_value(), JsValue::TRUE],
    );
}