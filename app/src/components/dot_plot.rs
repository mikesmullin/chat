use rustex1_kit::h::{lit, m, Node};
use rustex1_kit::js;
use wasm_bindgen::JsValue;

use crate::css;

pub const CSS: &str = r#"
:is(#sb, #home) .dp { display: flex; flex-direction: column; gap: 6px; }
:is(#sb, #home) .dp-head { display: flex; align-items: baseline; gap: 10px; }
:is(#sb, #home) .dp-title { font-size: 12px; font-weight: 700; color: var(--fg); }
:is(#sb, #home) .dp-axis { margin-left: auto; font-size: 10.5px; color: var(--gray-dim); }
:is(#sb, #home) .dp-plot { width: 100%; height: auto; display: block; overflow: visible; }
:is(#sb, #home) .dp-grid line { stroke: var(--border); stroke-width: 1; }
:is(#sb, #home) .dp-tick { fill: var(--gray-dim); font-size: 9px; }
:is(#sb, #home) .dp-dot { fill: var(--accent); }
:is(#sb, #home) .dp-label { fill: var(--fg); font-size: 10px; font-weight: 600; }
:is(#sb, #home) .dp-val { fill: var(--gray-dim); font-size: 9px; }
:is(#sb, #home) .dp-empty { font-size: 12px; color: var(--gray-dim); }
"#;

const W: f64 = 640.0;
const H: f64 = 220.0;
const PAD_L: f64 = 34.0;
const PAD_R: f64 = 16.0;
const PAD_T: f64 = 16.0;
const PAD_B: f64 = 34.0;

/// One point per configuration: y is correctness (0..1), x is cost per trial
/// when any config reports a cost, otherwise an even spread so the labelled
/// configs stay readable.
pub fn layout(results: JsValue) -> JsValue {
    let rows = js_sys::Array::try_from(results).unwrap_or_default();
    let n = rows.length() as usize;
    let plot_w = W - PAD_L - PAD_R;
    let plot_h = H - PAD_T - PAD_B;
    let y_at = |v: f64| PAD_T + plot_h * (1.0 - v.clamp(0.0, 1.0));
    let mut peak = 0.0f64;
    for r in rows.iter() {
        peak = peak.max(js::get_num(&r, "cost"));
    }
    let by_cost = peak > 0.0;
    let x_at = |i: usize| -> f64 {
        if by_cost {
            PAD_L + plot_w / 2.0
        } else if n <= 1 {
            PAD_L + plot_w / 2.0
        } else {
            PAD_L + plot_w * (i as f64 + 0.5) / n as f64
        }
    };

    let points = js_sys::Array::new();
    let mut dot_style = String::new();
    let cost_scale = if peak > 0.0 { peak } else { 1.0 };
    for (i, r) in rows.iter().enumerate() {
        let cost = js::get_num(&r, "cost");
        let x = if by_cost {
            PAD_L + plot_w * (cost / cost_scale).clamp(0.0, 1.0)
        } else {
            x_at(i)
        };
        let y = y_at(js::get_num(&r, "correctness"));
        let p = js::obj();
        js::set_num(&p, "cx", x);
        js::set_num(&p, "cy", y);
        js::set_str(&p, "key", &format!("p{i}"));
        let label = js::get_str(&r, "config");
        let short = label.rsplit(':').next().unwrap_or(&label).to_string();
        js::set_str(&p, "label", &short);
        js::set_num(&p, "labelX", x);
        js::set_num(&p, "labelY", (y - 8.0).max(10.0));
        js::set_str(
            &p,
            "value",
            &format!(
                "{:.0}% · {} trials{}",
                js::get_num(&r, "correctness") * 100.0,
                js::get_num(&r, "trials"),
                if cost > 0.0 {
                    format!(" · ${cost:.3}")
                } else {
                    String::new()
                }
            ),
        );
        js::set_num(&p, "valueY", y + 14.0);
        points.push(&p.into());
        dot_style.push_str(&format!("p{i}"));
    }

    let grid = js_sys::Array::new();
    for step in 0..=4 {
        let v = step as f64 / 4.0;
        let g = js::obj();
        js::set_num(&g, "y", y_at(v));
        js::set_num(&g, "x1", PAD_L);
        js::set_num(&g, "x2", W - PAD_R);
        js::set_str(&g, "label", &format!("{:.0}%", v * 100.0));
        js::set_str(&g, "key", &format!("g{step}"));
        grid.push(&g.into());
    }

    let out = js::obj();
    js::set(&out, "points", &points.into());
    js::set(&out, "grid", &grid.into());
    js::set_num(&out, "width", W);
    js::set_num(&out, "height", H);
    js::set_num(&out, "padL", PAD_L);
    js::set_num(&out, "padB", PAD_B);
    js::set_num(&out, "empty", if n == 0 { 1.0 } else { 0.0 });
    js::set_str(&out, "axis", if by_cost { "cost per trial →" } else { "one point per configuration" });
    out.into()
}

pub fn parts(st: &str, field: &str, title: &str) -> Vec<Node> {
    let c = format!("{st}.{field}Chart()");
    vec![m("div").class("dp").kids(vec![
        m("div").class("dp-head").kids(vec![
            m("span").class("dp-title").child(lit(title)),
            m("span").class("dp-axis").text(&format!("{c}.axis")),
        ]),
        m("p").class("dp-empty").show(&format!("{c}.empty > 0")).child(lit("no results yet")),
        m("svg")
            .class("dp-plot")
            .bind("viewBox", &format!("'0 0 ' + {c}.width + ' ' + {c}.height"))
            .kids(vec![
                m("g")
                    .class("dp-grid")
                    .for_each(&format!("g in {c}.grid"))
                    .key("g.key")
                    .kids(vec![
                        m("line")
                            .bind("x1", "g.x1")
                            .bind("x2", "g.x2")
                            .bind("y1", "g.y")
                            .bind("y2", "g.y"),
                        m("text")
                            .class("dp-tick")
                            .bind("x", &format!("{c}.padL - 6"))
                            .bind("y", "g.y + 3")
                            .attr("text-anchor", "end")
                            .text("g.label"),
                    ]),
                m("g")
                    .for_each(&format!("p in {c}.points"))
                    .key("p.key")
                    .kids(vec![
                        m("circle").class("dp-dot").attr("r", "5").bind("cx", "p.cx").bind("cy", "p.cy"),
                        m("text")
                            .class("dp-label")
                            .attr("text-anchor", "middle")
                            .bind("x", "p.labelX")
                            .bind("y", "p.labelY")
                            .text("p.label"),
                        m("text")
                            .class("dp-val")
                            .attr("text-anchor", "middle")
                            .bind("x", "p.labelX")
                            .bind("y", "p.valueY")
                            .text("p.value"),
                    ]),
            ]),
    ])]
}

pub fn demo() -> Node {
    m("div").kids(parts(crate::components::samples::EXPR, "suiteSample", "Correctness vs cost"))
}

pub fn register() {
    css::inject("dot-plot", CSS);
}
