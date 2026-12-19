use wasm_bindgen::JsValue;

use rustex1_kit::h::{m, Node};
use rustex1_kit::mjs::Def;
use rustex1_kit::{js, mjs};

use crate::css;

const STORE: &str = "iconPicker";
const DD: &str = "dropdown";
const COLS: usize = 4;
const ROW_H: f64 = 34.0;
const VIEW_ROWS: usize = 4;

pub const CSS: &str = r#"
:is(#sb, #home) .icon-picker { position: relative; flex: 0 0 auto; }
:is(#sb, #home) .icon-picker-trigger {
  display: flex; align-items: center; gap: 8px; width: auto;
  padding: 0; border: 0; border-radius: 8px; background: transparent; color: var(--fg);
  font: inherit; text-align: left; white-space: normal;
}
:is(#sb, #home) .icon-picker-trigger:hover,
:is(#sb, #home) .icon-picker.open .icon-picker-trigger { background: transparent; border-color: transparent; }
:is(#sb, #home) .icon-picker-preview {
  width: 38px; height: 30px; flex: 0 0 auto;
  display: inline-flex; align-items: center; justify-content: center;
  background: var(--panel-2); border-radius: 8px;
  color: var(--agent-accent, var(--accent));
  font-size: 17px; line-height: 1;
}
:is(#sb, #home) .icon-picker-name {
  flex: 1 1 auto; min-width: 0;
  background: var(--panel-2); color: var(--fg);
  border: 1px solid transparent; border-radius: 8px;
  padding: 7px 9px; font-size: 12px; font-family: var(--mono, monospace); line-height: 1.5;
  overflow: hidden; text-overflow: ellipsis; white-space: nowrap;
}
:is(#sb, #home) .icon-picker-menu {
  position: absolute; top: calc(100% + 6px); left: 0; z-index: 40;
  width: min(236px, calc(100vw - 24px));
  display: flex; flex-direction: column;
  background: var(--panel-2); border: 1px solid var(--border); border-radius: 12px;
  box-shadow: 0 16px 40px rgba(0, 0, 0, .6); overflow: hidden;
}
:is(#sb, #home) .icon-picker-search {
  display: flex; align-items: center; gap: 8px;
  padding: 8px 12px; border-bottom: 1px solid var(--border); flex: 0 0 auto;
}
:is(#sb, #home) .icon-picker-search .ph { font-size: 14px; color: var(--gray-dim); flex: 0 0 auto; }
:is(#sb, #home) .icon-picker-search input {
  flex: 1 1 auto; min-width: 0; border: 0; background: transparent;
  color: var(--fg); font: inherit; font-size: 12px; line-height: 18px; outline: none;
}
:is(#sb, #home) .icon-picker-search input::placeholder { color: var(--gray-dim); }
:is(#sb, #home) .icon-picker-scroll {
  height: 136px; overflow-y: auto; position: relative;
}
:is(#sb, #home) .icon-picker-inner { position: relative; width: 100%; }
:is(#sb, #home) .icon-cell {
  position: absolute; width: 25%; height: 34px;
  display: inline-flex; align-items: center; justify-content: center;
  border: 0; background: transparent; color: var(--gray);
  cursor: pointer; font-size: 16px; line-height: 1;
}
:is(#sb, #home) .icon-cell:hover { background: var(--panel); color: var(--fg); }
:is(#sb, #home) .icon-picker-empty {
  margin: 0; padding: 14px 0; text-align: center; color: var(--gray-dim); font-size: 11px;
}
.icon-picker-demo { padding: 24px; }
"#;

pub struct IconPicker<'a> {
    pub key: &'a str,
    pub model: &'a str,
    pub on_pick: &'a str,
}

fn recompute(s: &JsValue, q: &str) {
    let icons = js::get(s, "icons");
    if q.is_empty() {
        js::set(s, "filtered", &icons);
        return;
    }
    let out = js_sys::Array::new();
    for name in js_sys::Array::from(&icons).iter() {
        let n = name.as_string().unwrap_or_default();
        if n.to_lowercase().contains(q) {
            out.push(&name);
        }
    }
    js::set(s, "filtered", &out.into());
}

fn load() {
    let s = mjs::store_ref(STORE);
    if js_sys::Array::from(&js::get(&s, "icons")).length() > 0 {
        return;
    }
    rustex1_kit::api::get("/api/icons", None, move |v| {
        let s = mjs::store_ref(STORE);
        js::set(&s, "icons", &js::get(&v, "icons"));
        let q = js::get_str(&s, "query").trim().to_lowercase();
        recompute(&s, &q);
        mjs::redraw();
    });
}

fn open_at(_this: JsValue, args: js_sys::Array) -> JsValue {
    let key = js::arg_str(&args, 0);
    let dd = mjs::store_ref(DD);
    let now = js::get_str(&dd, "open");
    js::set_str(&dd, "open", if now == key { "" } else { key.as_str() });
    let s = mjs::store_ref(STORE);
    js::set_str(&s, "query", "");
    js::set_num(&s, "top", 0.0);
    recompute(&s, "");
    load();
    mjs::redraw();
    JsValue::UNDEFINED
}

fn close(_this: JsValue, _args: js_sys::Array) -> JsValue {
    js::set_str(&mjs::store_ref(DD), "open", "");
    mjs::redraw();
    JsValue::UNDEFINED
}

fn set_query(_this: JsValue, args: js_sys::Array) -> JsValue {
    let raw = js::arg_str(&args, 0);
    let s = mjs::store_ref(STORE);
    js::set_str(&s, "query", &raw);
    js::set_num(&s, "top", 0.0);
    recompute(&s, &raw.trim().to_lowercase());
    mjs::redraw();
    JsValue::UNDEFINED
}

fn on_scroll(_this: JsValue, args: js_sys::Array) -> JsValue {
    let ev = args.get(0);
    let target = js::get(&ev, "target");
    let st = js::get_num(&target, "scrollTop");
    let row = (st / ROW_H).floor() as i64;
    let s = mjs::store_ref(STORE);
    if js::get_num(&s, "top") as i64 != row {
        js::set_num(&s, "top", row as f64);
        mjs::redraw();
    }
    JsValue::UNDEFINED
}

fn window(_this: JsValue, _args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    let arr = js_sys::Array::from(&js::get(&s, "filtered"));
    let total = arr.length() as usize;
    let top = js::get_num(&s, "top") as usize;
    let out = js_sys::Array::new();
    let last_row = total.saturating_sub(1) / COLS;
    let end_row = (top + VIEW_ROWS - 1).min(last_row);
    for r in top..=end_row {
        for c in 0..COLS {
            let idx = r * COLS + c;
            if idx >= total {
                break;
            }
            let obj = js::obj();
            js::set_str(&obj, "name", &arr.get(idx as u32).as_string().unwrap_or_default());
            js::set_num(&obj, "row", r as f64);
            js::set_num(&obj, "col", c as f64);
            out.push(&obj);
        }
    }
    out.into()
}

fn pick_demo(_this: JsValue, args: js_sys::Array) -> JsValue {
    let name = js::arg_str(&args, 0);
    let s = mjs::store_ref(STORE);
    js::set_str(&s, "demoValue", &name);
    js::set_str(&mjs::store_ref(DD), "open", "");
    mjs::redraw();
    JsValue::UNDEFINED
}

pub fn icon_picker(p: &IconPicker) -> Node {
    let is_open = format!("$store.{DD}.open === '{}'", p.key);
    let inner_h = format!(
        "'height: ' + (Math.ceil($store.iconPicker.filtered.length / {COLS}) * {ROW_H}) + 'px'"
    );
    let cell_style = "'top: ' + (ic.row * 34) + 'px; left: ' + (ic.col * 25) + '%'";
    m("div")
        .class("dropdown icon-picker")
        .bind("class", &format!("({is_open} ? 'open' : '')"))
        .on("click.outside", &format!("$store.{DD}.closeIf('{}')", p.key))
        .kids(vec![
            m("button")
                .class("dropdown-btn icon-picker-trigger")
                .attr("type", "button")
                .on("click", &format!("$store.{STORE}.openAt('{}')", p.key))
                .kids(vec![
                    m("span")
                        .class("icon-picker-preview")
                        .child(Node::icon_dyn(&format!("({} || 'robot')", p.model))),
                ]),
            m("div").class("icon-picker-menu").show(&is_open).kids(vec![
                m("div").class("icon-picker-search").kids(vec![
                    Node::icon("magnifying-glass"),
                    m("input")
                        .attr("type", "text")
                        .attr("spellcheck", "false")
                        .attr("placeholder", "Search icons…")
                        .model(&format!("$store.{STORE}.query"))
                        .on("input", &format!("$store.{STORE}.setQuery($event.target.value)")),
                ]),
                m("div")
                    .class("icon-picker-scroll")
                    .on("scroll", &format!("$store.{STORE}.onScroll($event)"))
                    .kids(vec![
                        m("div")
                            .class("icon-picker-inner")
                            .bind("style", &inner_h)
                            .kids(vec![
                                m("button")
                                    .class("icon-cell")
                                    .attr("type", "button")
                                    .for_each("ic in $store.iconPicker.window()")
                                    .key("ic.name")
                                    .bind("style", cell_style)
                                    .on("click", &p.on_pick.replace("{}", "ic.name"))
                                    .child(Node::icon_dyn("ic.name")),
                            ]),
                        m("p")
                            .class("icon-picker-empty")
                            .show(&format!("$store.{STORE}.filtered.length === 0"))
                            .child(rustex1_kit::h::lit("No matching icons.")),
                    ]),
            ]),
        ])
}

pub fn demo() -> Node {
    m("div")
        .class("icon-picker-demo")
        .child(icon_picker(&IconPicker {
            key: "demo-icon",
            model: "$store.iconPicker.demoValue",
            on_pick: "$store.iconPicker.pickDemo({})",
        }))
}

pub fn register() {
    css::inject("icon-picker", CSS);
    let mut d = Def::new().named("store iconPicker");
    d.str("query", "")
        .val("icons", &js_sys::Array::new().into())
        .val("filtered", &js_sys::Array::new().into())
        .num("top", 0.0)
        .str("demoValue", "")
        .method("openAt", open_at)
        .method("close", close)
        .method("setQuery", set_query)
        .method("onScroll", on_scroll)
        .method("window", window)
        .method("pickDemo", pick_demo);
    mjs::store("iconPicker", &d.finish());
}