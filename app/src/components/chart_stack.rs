use rustex1_kit::h::{lit, m, Node};
use rustex1_kit::js;
use wasm_bindgen::JsValue;

use crate::css;

pub const CSS: &str = r#"
:is(#sb, #home) .cs { display: flex; flex-direction: column; gap: 6px; }
:is(#sb, #home) .cs-head { display: flex; align-items: baseline; gap: 10px; }
:is(#sb, #home) .cs-title { font-size: 12px; font-weight: 700; color: var(--fg); }
:is(#sb, #home) .cs-total { margin-left: auto; font-size: 10.5px; color: var(--gray-dim); font-variant-numeric: tabular-nums; }
:is(#sb, #home) .cs-plot { width: 100%; height: auto; display: block; overflow: visible; }
:is(#sb, #home) .cs-bar { fill: var(--accent); opacity: .85; }
:is(#sb, #home) .cs-bar.alt { fill: color-mix(in srgb, var(--accent) 55%, transparent); }
:is(#sb, #home) .cs-bar.alt2 { fill: color-mix(in srgb, var(--accent) 30%, transparent); }
:is(#sb, #home) .cs-bar.alt3 { fill: color-mix(in srgb, var(--warn, #d9a441) 55%, transparent); }
:is(#sb, #home) .cs-tick { fill: var(--gray-dim); font-size: 9px; }
:is(#sb, #home) .cs-legend { display: flex; gap: 10px; font-size: 10.5px; color: var(--gray-dim); flex-wrap: wrap; }
:is(#sb, #home) .cs-key { display: inline-flex; align-items: center; gap: 4px; }
:is(#sb, #home) .cs-swatch { width: 8px; height: 8px; border-radius: 2px; background: var(--accent); opacity: .85; }
:is(#sb, #home) .cs-swatch.alt { background: color-mix(in srgb, var(--accent) 55%, transparent); }
:is(#sb, #home) .cs-swatch.alt2 { background: color-mix(in srgb, var(--accent) 30%, transparent); }
:is(#sb, #home) .cs-swatch.alt3 { background: color-mix(in srgb, var(--warn, #d9a441) 55%, transparent); }
:is(#sb, #home) .cs-empty { font-size: 12px; color: var(--gray-dim); }
"#;

const W: f64 = 640.0;
const H: f64 = 170.0;
const PAD_L: f64 = 34.0;
const PAD_R: f64 = 10.0;
const PAD_T: f64 = 10.0;
const PAD_B: f64 = 22.0;

/// Stacked bars: one bar per day, segments per model (top 3 + "other").
/// Input is `[{day, model, spend}]`.
pub fn layout(rows: JsValue) -> JsValue {
    let items = js_sys::Array::try_from(rows).unwrap_or_default();
    let mut days: Vec<String> = Vec::new();
    let mut models: Vec<String> = Vec::new();
    let mut cells: Vec<(String, String, f64)> = Vec::new();
    for row in items.iter() {
        let day = js::get_str(&row, "day");
        let model = {
            let full = js::get_str(&row, "model");
            full.rsplit(':').next().unwrap_or(&full).to_string()
        };
        let spend = js::get_num(&row, "spend");
        if !days.contains(&day) {
            days.push(day.clone());
        }
        if !models.contains(&model) {
            models.push(model.clone());
        }
        cells.push((day, model, spend));
    }
    models.sort();
    let mut totals: Vec<(String, f64)> = models
        .iter()
        .map(|model| {
            let sum: f64 = cells
                .iter()
                .filter(|(_, m, _)| m == model)
                .map(|(_, _, s)| *s)
                .sum();
            (model.clone(), sum)
        })
        .collect();
    totals.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));
    let keep: Vec<String> = totals.iter().take(3).map(|(m, _)| m.clone()).collect();
    let series = keep.len() + if models.len() > keep.len() { 1 } else { 0 };

    let peak = days
        .iter()
        .map(|day| {
            cells
                .iter()
                .filter(|(d, _, _)| d == day)
                .map(|(_, _, s)| *s)
                .sum::<f64>()
        })
        .fold(0.0f64, f64::max)
        .max(1e-9);

    let plot_w = W - PAD_L - PAD_R;
    let plot_h = H - PAD_T - PAD_B;
    let slot = if days.is_empty() {
        plot_w
    } else {
        plot_w / days.len() as f64
    };
    let bar_w = (slot * 0.62).clamp(2.0, 28.0);

    let bars = js_sys::Array::new();
    let ticks = js_sys::Array::new();
    for (i, day) in days.iter().enumerate() {
        let mut y = PAD_T + plot_h;
        let mut stack = 0.0f64;
        for (s, model) in keep.iter().enumerate() {
            let value: f64 = cells
                .iter()
                .filter(|(d, m, _)| d == day && m == model)
                .map(|(_, _, s)| *s)
                .sum();
            stack += value;
            if value <= 0.0 {
                continue;
            }
            let seg = plot_h * (value / peak);
            y -= seg;
            let bar = js::obj();
            js::set_num(&bar, "x", PAD_L + slot * (i as f64 + 0.5) - bar_w / 2.0);
            js::set_num(&bar, "y", y);
            js::set_num(&bar, "w", bar_w);
            js::set_num(&bar, "h", seg.max(0.5));
            js::set_str(&bar, "key", &format!("{day}-{model}"));
            js::set_str(&bar, "cls", &format!("cs-bar{}", if s == 0 { "" } else { " alt" }));
            bars.push(&bar.into());
        }
        let rest: f64 = cells
            .iter()
            .filter(|(d, m, _)| d == day && !keep.contains(m))
            .map(|(_, _, s)| *s)
            .sum();
        if rest > 0.0 {
            let seg = plot_h * (rest / peak);
            y -= seg;
            let bar = js::obj();
            js::set_num(&bar, "x", PAD_L + slot * (i as f64 + 0.5) - bar_w / 2.0);
            js::set_num(&bar, "y", y);
            js::set_num(&bar, "w", bar_w);
            js::set_num(&bar, "h", seg.max(0.5));
            js::set_str(&bar, "key", &format!("{day}-other"));
            js::set_str(&bar, "cls", "cs-bar alt3");
            bars.push(&bar.into());
        }
        let tick = js::obj();
        js::set_num(&tick, "x", PAD_L + slot * (i as f64 + 0.5));
        js::set_num(&tick, "y", H - 6.0);
        js::set_str(
            &tick,
            "label",
            &day.chars().skip(5).collect::<String>(),
        );
        js::set_str(&tick, "key", &format!("t{i}"));
        ticks.push(&tick.into());
        let _ = stack;
    }

    let mut legend: Vec<(String, String)> = Vec::new();
    for (i, model) in keep.iter().enumerate() {
        legend.push((
            model.clone(),
            if i == 0 { "" } else if i == 1 { "alt" } else { "alt2" }.to_string(),
        ));
    }
    if series > keep.len() {
        legend.push(("other".to_string(), "alt3".to_string()));
    }
    let legend_json = js_sys::Array::new();
    for (name, cls) in legend {
        let o = js::obj();
        js::set_str(&o, "name", &name);
        js::set_str(&o, "cls", &cls);
        legend_json.push(&o.into());
    }

    let out = js::obj();
    js::set(&out, "bars", &bars.into());
    js::set(&out, "ticks", &ticks.into());
    js::set(&out, "legend", &legend_json.into());
    js::set_num(&out, "width", W);
    js::set_num(&out, "height", H);
    js::set_num(&out, "padL", PAD_L);
    js::set_num(&out, "empty", if days.is_empty() { 1.0 } else { 0.0 });
    js::set_num(&out, "peak", peak);
    out.into()
}

pub fn parts(st: &str, field: &str, title: &str) -> Vec<Node> {
    let c = format!("{st}.{field}Stack()");
    vec![m("div").class("cs").kids(vec![
        m("div").class("cs-head").kids(vec![
            m("span").class("cs-title").child(lit(title)),
            m("span").class("cs-total").text(&format!("'peak $' + {c}.peak.toFixed(4)")),
        ]),
        m("p").class("cs-empty").show(&format!("{c}.empty > 0")).child(lit("no spend in this range")),
        m("svg")
            .class("cs-plot")
            .bind("viewBox", &format!("'0 0 ' + {c}.width + ' ' + {c}.height"))
            .kids(vec![
                m("g")
                    .for_each(&format!("b in {c}.bars"))
                    .key("b.key")
                    .kids(vec![m("rect")
                        .bind("class", "b.cls")
                        .bind("x", "b.x")
                        .bind("y", "b.y")
                        .bind("width", "b.w")
                        .bind("height", "b.h")
                        .attr("rx", "2")]),
                m("g")
                    .for_each(&format!("t in {c}.ticks"))
                    .key("t.key")
                    .kids(vec![m("text")
                        .class("cs-tick")
                        .attr("text-anchor", "middle")
                        .bind("x", "t.x")
                        .bind("y", "t.y")
                        .text("t.label")]),
            ]),
        m("div").class("cs-legend").kids(vec![m("span")
            .class("cs-key")
            .for_each(&format!("l in {c}.legend"))
            .key("l.name")
            .kids(vec![
                m("span").bind("class", "l.cls + ' cs-swatch'"),
                m("span").text("l.name"),
            ])]),
    ])]
}

pub fn demo() -> Node {
    m("div").kids(parts(crate::components::samples::EXPR, "metricsSample", "Spend per day by model"))
}

pub fn register() {
    css::inject("chart-stack", CSS);
}
