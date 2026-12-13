use rustex1_kit::h::{m, Node};
use rustex1_kit::mjs::Def;
use rustex1_kit::{js, mjs};
use wasm_bindgen::prelude::*;
use wasm_bindgen::JsValue;

use crate::css;

pub const NAME: &str = "uiDuration";

pub const CSS: &str = r#"
.ui-duration {
  font-variant-numeric: tabular-nums;
  font-size: 11px; color: var(--gray-dim); white-space: nowrap;
}
.ui-duration-demo { display: flex; gap: 14px; }
"#;

pub fn format_ms(ms: f64) -> String {
    let total = (ms.max(0.0) / 1000.0).floor() as u64;
    match total {
        0..=59 => format!("{total}s"),
        60..=3599 => format!("{}m", total / 60),
        3600..=86399 => format!("{}h", total / 3600),
        _ => format!("{}d", total / 86400),
    }
}

fn format_full(ms: f64) -> String {
    let total = (ms.max(0.0) / 1000.0).floor() as u64;
    let (h, mi, sec) = (total / 3600, (total % 3600) / 60, total % 60);
    let mut out = String::new();
    if h > 0 {
        out.push_str(&format!("{h}h "));
    }
    if h > 0 || mi > 0 {
        out.push_str(&format!("{mi}m "));
    }
    out.push_str(&format!("{sec}s"));
    out
}

pub fn format_secs(ms: f64) -> String {
    if ms >= 60_000.0 {
        format_full(ms)
    } else {
        format!("{:.1}s", ms.max(0.0) / 1000.0)
    }
}

fn tick() {
    let Some(nodes) = js::query_all("[data-tick-start]") else { return };
    let now = js_sys::Date::now();
    let count = js::get_num(&nodes, "length") as u32;
    for i in 0..count {
        let node = js_sys::Reflect::get(&nodes, &JsValue::from(i)).unwrap_or(JsValue::UNDEFINED);
        if js::is_missing(&node) {
            continue;
        }
        let start = js::call(&node, "getAttribute", &[JsValue::from_str("data-tick-start")])
            .as_string()
            .and_then(|v| v.parse::<f64>().ok())
            .unwrap_or(0.0);
        if start <= 0.0 {
            continue;
        }
        let fine = js::call(&node, "getAttribute", &[JsValue::from_str("data-tick-fine")]).as_string().is_some();
        let text = if fine { format_secs(now - start) } else { format_ms(now - start) };
        if js::get_str(&node, "textContent") != text {
            js::set_str(&node, "textContent", &text);
        }
    }
}

pub fn start_ticker() {
    let g = js::global();
    let prev = js::get(&g, "__durationTicker");
    if !js::is_missing(&prev) {
        js::call(&g, "clearInterval", &[prev]);
    }
    let cb = Closure::<dyn FnMut()>::new(tick);
    let id = js::call(&g, "setInterval", &[cb.as_ref().clone(), JsValue::from_f64(1000.0)]);
    js::set(&g, "__durationTicker", &id);
    cb.forget();
}

pub fn live(start_expr: &str, text_expr: &str, fine: bool) -> Node {
    let mut node = m("span")
        .class("ui-duration")
        .bind("data-tick-start", &format!("({start_expr} || '')"))
        .text(text_expr);
    if fine {
        node = node.attr("data-tick-fine", "");
    }
    node
}

pub fn mount(ms: &str) -> Node {
    Node::host(NAME, &[("ms", ms)])
}

pub fn demo() -> Node {
    m("div").class("ui-duration-demo").kids(vec![
        mount("4200"),
        mount("83000"),
        mount("3723000"),
    ])
}

pub fn register() {
    css::inject(NAME, CSS);
    start_ticker();
    let mut d = Def::new().named(NAME);
    d.prop_num("ms", 0.0).tree(
        m("span")
            .class("ui-duration")
            .text("((ms || 0) >= 3600000 ? Math.floor((ms || 0) / 3600000) + 'h ' : '') + ((ms || 0) >= 60000 ? Math.floor(((ms || 0) % 3600000) / 60000) + 'm ' : '') + (Math.floor(((ms || 0) % 60000) / 1000)) + 's'"),
    );
    mjs::component(NAME, &d.finish());
}
