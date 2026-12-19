use wasm_bindgen::JsValue;

use rustex1_kit::h::{m, Node};
use rustex1_kit::mjs::Def;
use rustex1_kit::{js, mjs};

use crate::css;

const STORE: &str = "autoTa";

pub const CSS: &str = r#"
textarea.auto-ta {
  width: 100%; box-sizing: border-box;
  background: var(--panel-2); color: var(--fg);
  border: 1px solid transparent; border-radius: 8px;
  padding: 7px 9px; font-size: 12px; font-family: var(--sans); line-height: 1.5;
  resize: none; overflow-y: hidden; min-height: 0; display: block;
}
textarea.auto-ta:focus { outline: none; border-color: var(--gray-dim); }
:is(#sb, #home) .ae-field textarea.auto-ta {
  width: 100%; box-sizing: border-box;
  background: var(--panel-2); color: var(--fg);
  border: 1px solid transparent; border-radius: 8px;
  padding: 7px 9px; font-size: 12px; font-family: var(--sans); line-height: 1.5;
  resize: none; overflow-y: hidden; min-height: 0; display: block;
}
:is(#sb, #home) .ae-field textarea.auto-ta:focus { outline: none; border-color: var(--gray-dim); }
.auto-ta-demo { width: min(420px, 100%); }
"#;

fn px(s: &str) -> f64 {
    s.trim().trim_end_matches("px").parse::<f64>().unwrap_or(0.0)
}

fn size(el: &JsValue, max_rows: f64) {
    if el.is_null() || el.is_undefined() {
        return;
    }
    let cs = js::call_global("getComputedStyle", &[el.clone()]);
    let line_h = {
        let lh = px(&js::get_str(&cs, "lineHeight"));
        if lh > 0.0 { lh } else { 18.0 }
    };
    let pad = px(&js::get_str(&cs, "paddingTop")) + px(&js::get_str(&cs, "paddingBottom"));
    let border =
        px(&js::get_str(&cs, "borderTopWidth")) + px(&js::get_str(&cs, "borderBottomWidth"));
    let style = js::get(el, "style");
    js::set_str(&style, "height", "auto");
    let mut sh = js::get_num(el, "scrollHeight");
    if sh <= 0.0 {
        let v = js::get_str(el, "value");
        let lines = v.split('\n').count().max(1) as f64;
        sh = line_h * lines + pad;
    }
    let max_h = line_h * max_rows.max(1.0) + pad;
    let h = sh.min(max_h);
    js::set_str(&style, "height", &format!("{:.0}px", h + border));
    js::set_str(
        &style,
        "overflowY",
        if sh > max_h + 0.5 { "auto" } else { "hidden" },
    );
}

fn grow(_this: JsValue, args: js_sys::Array) -> JsValue {
    let el = js::arg(&args, 0);
    let max_rows = js::arg_num(&args, 1, 4.0);
    size(&el, max_rows);
    JsValue::UNDEFINED
}

/// A textarea that starts one line tall, grows a line at a time as newlines
/// are added (up to `max_rows`), then scrolls vertically.
pub fn auto_textarea(model: &str, placeholder: &str, max_rows: u32) -> Node {
    m("textarea")
        .class("auto-ta")
        .attr("rows", "1")
        .attr("placeholder", placeholder)
        .model(model)
        .init(&format!(
            "$store.{STORE}.grow($el, {max_rows}); setTimeout(() => $store.{STORE}.grow($el, {max_rows}), 0)"
        ))
        .on(
            "input",
            &format!(
                "{model} = $event.target.value; $store.{STORE}.grow($event.target, {max_rows})"
            ),
        )
}

pub fn demo() -> Node {
    m("div")
        .class("auto-ta-demo")
        .child(auto_textarea("$store.autoTa.demo", "Type and hit Enter…", 4))
}

pub fn register() {
    css::inject("auto-textarea", CSS);
    let mut d = Def::new().named("store autoTa");
    d.str("demo", "").method("grow", grow);
    mjs::store(STORE, &d.finish());
}
