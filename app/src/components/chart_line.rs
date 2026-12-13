use rustex1_kit::h::{lit, m, Node};
use rustex1_kit::js;
use wasm_bindgen::JsValue;

use crate::css;

pub const CSS: &str = r#"
:is(#sb, #home) .cl-chart { display: flex; flex-direction: column; gap: 6px; }
:is(#sb, #home) .cl-head { display: flex; align-items: center; gap: 10px; }
:is(#sb, #home) .cl-title { font-size: 12px; font-weight: 700; color: var(--fg); }
:is(#sb, #home) .cl-legend { margin-left: auto; display: flex; gap: 10px; font-size: 10.5px; color: var(--gray-dim); }
:is(#sb, #home) .cl-key { display: inline-flex; align-items: center; gap: 4px; }
:is(#sb, #home) .cl-swatch { width: 8px; height: 8px; border-radius: 2px; }
:is(#sb, #home) .cl-swatch.a { background: var(--accent); }
:is(#sb, #home) .cl-swatch.b { background: color-mix(in srgb, var(--warn, #d9a441) 80%, transparent); }
:is(#sb, #home) .cl-plot { width: 100%; height: auto; display: block; overflow: visible; }
:is(#sb, #home) .cl-grid line { stroke: var(--border); stroke-width: 1; }
:is(#sb, #home) .cl-line-a { stroke: var(--accent); stroke-width: 1.6; fill: none; }
:is(#sb, #home) .cl-line-b { stroke: var(--warn, #d9a441); stroke-width: 1.2; stroke-dasharray: 4 3; fill: none; }
:is(#sb, #home) .cl-dot { fill: var(--accent); }
:is(#sb, #home) .cl-tick { fill: var(--gray-dim); font-size: 9px; }
:is(#sb, #home) .cl-empty { font-size: 12px; color: var(--gray-dim); }
"#;

const W: f64 = 640.0;
const H: f64 = 180.0;
const PAD_L: f64 = 30.0;
const PAD_R: f64 = 8.0;
const PAD_T: f64 = 10.0;
const PAD_B: f64 = 20.0;

/// Lay a series of `{label, passRate, cost}` points out as two polylines:
/// `a` is the 0..1 rate on the left axis, `b` is cost scaled to its own peak.
pub fn layout(series: JsValue) -> JsValue {
    let points = js_sys::Array::try_from(series).unwrap_or_default();
    let n = points.length() as usize;
    let plot_w = W - PAD_L - PAD_R;
    let plot_h = H - PAD_T - PAD_B;
    let x_at = |i: usize| -> f64 {
        if n <= 1 {
            PAD_L + plot_w / 2.0
        } else {
            PAD_L + plot_w * i as f64 / (n - 1) as f64
        }
    };
    let y_rate = |v: f64| -> f64 { PAD_T + plot_h * (1.0 - v.clamp(0.0, 1.0)) };

    let mut peak = 0.0f64;
    for p in points.iter() {
        peak = peak.max(js::get_num(&p, "cost"));
    }
    let y_cost = |v: f64| -> f64 {
        if peak <= 0.0 {
            PAD_T + plot_h
        } else {
            PAD_T + plot_h * (1.0 - (v / peak).clamp(0.0, 1.0))
        }
    };

    let mut path_a = String::new();
    let mut path_b = String::new();
    let dots = js_sys::Array::new();
    let ticks = js_sys::Array::new();
    for (i, p) in points.iter().enumerate() {
        let x = x_at(i);
        let ya = y_rate(js::get_num(&p, "passRate"));
        let yb = y_cost(js::get_num(&p, "cost"));
        path_a.push_str(if i == 0 { "M" } else { " L" });
        path_a.push_str(&format!(" {x:.1} {ya:.1}"));
        path_b.push_str(if i == 0 { "M" } else { " L" });
        path_b.push_str(&format!(" {x:.1} {yb:.1}"));
        let dot = js::obj();
        js::set_num(&dot, "cx", x);
        js::set_num(&dot, "cy", ya);
        js::set_str(&dot, "key", &format!("dot{i}"));
        let title = js::obj();
        js::set_str(
            &title,
            "text",
            &format!(
                "{}: {:.0}% pass · ${:.2}",
                js::get_str(&p, "label"),
                js::get_num(&p, "passRate") * 100.0,
                js::get_num(&p, "cost")
            ),
        );
        js::set(&dot, "title", &title.into());
        dots.push(&dot.into());
        if n <= 8 || i % ((n / 8).max(1)) == 0 || i + 1 == n {
            let tick = js::obj();
            js::set_num(&tick, "x", x);
            js::set_num(&tick, "y", H - 6.0);
            js::set_str(
                &tick,
                "label",
                &js::get_str(&p, "label").chars().skip(5).collect::<String>(),
            );
            js::set_str(&tick, "key", &format!("t{i}"));
            ticks.push(&tick.into());
        }
    }

    let grid = js_sys::Array::new();
    for step in 0..=4 {
        let v = step as f64 / 4.0;
        let g = js::obj();
        js::set_num(&g, "y", y_rate(v));
        js::set_num(&g, "x1", PAD_L);
        js::set_num(&g, "x2", W - PAD_R);
        js::set_str(&g, "key", &format!("g{step}"));
        js::set_str(&g, "label", &format!("{:.0}%", v * 100.0));
        grid.push(&g.into());
    }

    let out = js::obj();
    js::set_str(&out, "pathA", &path_a);
    js::set_str(&out, "pathB", &path_b);
    js::set(&out, "dots", &dots.into());
    js::set(&out, "ticks", &ticks.into());
    js::set(&out, "grid", &grid.into());
    js::set_num(&out, "width", W);
    js::set_num(&out, "height", H);
    js::set_num(&out, "padL", PAD_L);
    js::set_num(&out, "empty", if n == 0 { 1.0 } else { 0.0 });
    js::set_num(&out, "peakCost", peak);
    out.into()
}

pub fn chart(st: &str, field: &str, title: &str) -> Node {
    let c = format!("{st}.{field}Chart()");
    m("div").class("cl-chart").kids(vec![
        m("div").class("cl-head").kids(vec![
            m("span").class("cl-title").child(lit(title)),
            m("span").class("cl-empty").show(&format!("{c}.empty > 0")).child(lit("no verdicts yet")),
            m("span").class("cl-legend").kids(vec![
                m("span").class("cl-key").kids(vec![
                    m("span").class("cl-swatch a"),
                    m("span").child(lit("pass rate")),
                ]),
                m("span").class("cl-key").kids(vec![
                    m("span").class("cl-swatch b"),
                    m("span").child(lit("cost")),
                ]),
            ]),
        ]),
        m("svg")
            .class("cl-plot")
            .bind("viewBox", &format!("'0 0 ' + {c}.width + ' ' + {c}.height"))
            .kids(vec![
                m("g")
                    .class("cl-grid")
                    .for_each(&format!("g in {c}.grid"))
                    .key("g.key")
                    .kids(vec![m("line").bind("x1", "g.x1").bind("x2", "g.x2").bind("y1", "g.y").bind("y2", "g.y")]),
                m("path").class("cl-line-b").bind("d", &format!("{c}.pathB")),
                m("path").class("cl-line-a").bind("d", &format!("{c}.pathA")),
                m("g")
                    .for_each(&format!("d in {c}.dots"))
                    .key("d.key")
                    .kids(vec![m("circle").class("cl-dot").attr("r", "2.6").bind("cx", "d.cx").bind("cy", "d.cy")]),
                m("g")
                    .for_each(&format!("t in {c}.ticks"))
                    .key("t.key")
                    .kids(vec![m("text").class("cl-tick").bind("x", "t.x").bind("y", "t.y").attr("text-anchor", "middle").text("t.label")]),
            ]),
    ])
}

pub fn demo() -> Node {
    chart(crate::components::samples::EXPR, "scorerSample", "Pass rate and cost")
}

pub fn register() {
    css::inject("chart-line", CSS);
}
