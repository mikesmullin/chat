use rustex1_kit::h::{m, Node};
use wasm_bindgen::JsValue;

use crate::components::{chart_panel, list, samples};
use crate::css;

pub const CSS: &str = r#"
:is(#sb, #home) .spark { display: block; width: 100%; height: 26px; overflow: visible; }
:is(#sb, #home) .spark path {
  fill: none; stroke: var(--c); stroke-width: 1.6; stroke-linecap: round; stroke-linejoin: round;
  vector-effect: non-scaling-stroke;
}
:is(#sb, #home) .spark-card .spark { height: 44px; }
"#;

pub fn path(values: &JsValue, fixed_max: Option<f64>) -> String {
    let points: Vec<(u32, f64)> = list(values)
        .iter()
        .enumerate()
        .filter_map(|(i, v)| v.as_f64().map(|v| (i as u32, v)))
        .collect();
    let first = points.first().map(|p| p.0).unwrap_or(0);
    let span = points.last().map(|p| p.0 - first).unwrap_or(0);
    let lo = fixed_max.map(|_| 0.0).unwrap_or_else(|| points.iter().map(|p| p.1).fold(f64::INFINITY, f64::min));
    let hi = fixed_max.unwrap_or_else(|| points.iter().map(|p| p.1).fold(f64::NEG_INFINITY, f64::max));
    let mut d = String::new();
    for (at, (i, v)) in points.iter().enumerate() {
        let x = if span == 0 { 50.0 } else { (*i - first) as f64 / span as f64 * 100.0 };
        let y = if hi > lo { 28.0 - (v - lo) / (hi - lo) * 26.0 } else { 15.0 };
        d.push_str(&format!("{}{x:.2} {y:.2} ", if at == 0 { "M" } else { "L" }));
        if points.len() == 1 {
            d.push_str(&format!("L{:.2} {y:.2}", x + 0.5));
        }
    }
    d
}

pub fn line(d: &str, slot: &str) -> Node {
    m("svg")
        .bind("class", &format!("'spark viz-c' + {slot}"))
        .attr("viewBox", "0 0 100 30")
        .attr("preserveAspectRatio", "none")
        .kids(vec![m("path").bind("d", d)])
}

pub fn card(v: &str) -> Node {
    m("div").class("vp spark-card").kids(vec![
        chart_panel::head(v, Vec::new()),
        line(&format!("{v}.path"), &format!("{v}.slot")),
        m("span").class("vp-sub").text(&format!("{v}.footer")),
    ])
}

pub fn demo() -> Node {
    m("div").class("mx mx-demo").kids(vec![m("div")
        .for_each(&format!("b in {}.metricsView.blocks.filter(x => x.type === 'spark')", samples::EXPR))
        .key("b.key")
        .kids(vec![card("b")])])
}

pub fn register() {
    css::inject("sparkline", CSS);
}
