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
        // Skip hidden nodes (e.g. the inactive half of an x-show pair): they
        // are not visible, and writing them fights m-js's own redraws.
        let rects = js::call(&node, "getClientRects", &[]);
        if js::get_num(&rects, "length") == 0.0 {
            continue;
        }
        let start = js::call(&node, "getAttribute", &[JsValue::from_str("data-tick-start")])
            .as_string()
            .and_then(|v| v.parse::<f64>().ok())
            .unwrap_or(0.0);
        let attr = |name: &str| {
            js::call(&node, "getAttribute", &[JsValue::from_str(name)]).as_string()
        };
        let text = if start <= 0.0 {
            attr("data-tick-text").unwrap_or_default()
        } else {
            let fine = attr("data-tick-fine").is_some();
            let short = attr("data-tick-short").is_some();
            let prefix = attr("data-tick-prefix").unwrap_or_default();
            let ms = now - start;
            if short {
                format!("{prefix}{}", format_short(ms))
            } else if fine {
                format_secs(ms)
            } else {
                format_ms(ms)
            }
        };
        if js::get_str(&node, "textContent") != text {
            js::set_str(&node, "textContent", &text);
        }
    }
}

/// Compact duration matching the pipeline's `fmt_duration_short`: one decimal
/// under 10s, whole seconds above (`17s`, `4m 12s`, `1h 02m 03s`).
fn format_short(ms: f64) -> String {
    let s = ms.max(0.0) / 1000.0;
    if s < 10.0 {
        return format!("{s:.1}s");
    }
    let total = s.round() as i64;
    let h = total / 3600;
    let m = (total % 3600) / 60;
    let sec = total % 60;
    if h > 0 {
        format!("{h}h {m:02}m {sec:02}s")
    } else if m > 0 {
        format!("{m}m {sec:02}s")
    } else {
        format!("{total}s")
    }
}

/// Fill freshly rendered live durations that don't have text yet, without
/// rewriting ones the 1s ticker already owns (avoids a second write after a
/// redraw).
pub fn fill_empty() {
    let Some(nodes) = js::query_all("[data-tick-start]") else { return };
    let now = js_sys::Date::now();
    let count = js::get_num(&nodes, "length") as u32;
    for i in 0..count {
        let node = js_sys::Reflect::get(&nodes, &JsValue::from(i)).unwrap_or(JsValue::UNDEFINED);
        if js::is_missing(&node) {
            continue;
        }
        if !js::get_str(&node, "textContent").trim().is_empty() {
            continue;
        }
        let rects = js::call(&node, "getClientRects", &[]);
        if js::get_num(&rects, "length") == 0.0 {
            continue;
        }
        let start = js::call(&node, "getAttribute", &[JsValue::from_str("data-tick-start")])
            .as_string()
            .and_then(|v| v.parse::<f64>().ok())
            .unwrap_or(0.0);
        let attr = |name: &str| {
            js::call(&node, "getAttribute", &[JsValue::from_str(name)]).as_string()
        };
        let text = if start <= 0.0 {
            attr("data-tick-text").unwrap_or_default()
        } else {
            let short = attr("data-tick-short").is_some();
            let prefix = attr("data-tick-prefix").unwrap_or_default();
            let ms = now - start;
            if short {
                format!("{prefix}{}", format_short(ms))
            } else if attr("data-tick-fine").is_some() {
                format_secs(ms)
            } else {
                format_ms(ms)
            }
        };
        if !text.is_empty() {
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
    let fill = Closure::<dyn FnMut()>::new(fill_empty);
    js::set(&g, "__durationFill", fill.as_ref());
    fill.forget();
}

/// Live duration in the pipeline/compact format, prefixed with `+` and updated
/// once a second by the shared ticker (direct textContent write only). The
/// x-text expression is a constant so m-js redraws never rewrite the ticking
/// text (the ticker is the sole writer).
pub fn live_short(start_expr: &str) -> Node {
    m("span")
        .class("ui-duration")
        .bind("data-tick-start", &format!("({start_expr} || '')"))
        .attr("data-tick-short", "")
        .attr("data-tick-prefix", "+")
        .text("''")
        .init("window.__durationFill && window.__durationFill()")
}

pub fn live(start_expr: &str, text_expr: &str, fine: bool) -> Node {
    let mut node = m("span")
        .class("ui-duration")
        .bind("data-tick-start", &format!("({start_expr} || '')"))
        .bind("data-tick-text", &format!("({text_expr} || '')"))
        .text("''")
        .init("window.__durationFill && window.__durationFill()");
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
