use rustex1_kit::h::{m, Node};
use rustex1_kit::js;
use wasm_bindgen::JsValue;

use crate::components::{chart_panel, list, samples, sparkline};
use crate::css;

pub const CSS: &str = r#"
:is(#sb, #home) .tc-headline { font-size: 23px; font-weight: 700; color: var(--text); line-height: 1.2; }
:is(#sb, #home) .tc-legend { display: flex; gap: 4px; flex-wrap: wrap; justify-content: flex-end; }
:is(#sb, #home) .tc-key {
  display: inline-flex; align-items: center; gap: 5px; padding: 2px 4px; border: 0; border-radius: 6px;
  background: transparent; color: var(--muted); font: inherit; font-size: 11.5px; cursor: pointer;
}
:is(#sb, #home) .tc-key:hover { background: var(--panel-2); }
:is(#sb, #home) .tc-check {
  width: 13px; height: 13px; border-radius: 4px; border: 1px solid var(--c);
  display: inline-flex; align-items: center; justify-content: center; font-size: 10px; color: transparent;
}
:is(#sb, #home) .tc-key.on .tc-check { background: var(--c); color: var(--bg); }
:is(#sb, #home) .tc-body { display: grid; grid-template-columns: 44px minmax(0, 1fr); gap: 0 8px; padding-top: 6px; }
:is(#sb, #home) .tc-y, :is(#sb, #home) .tc-x { position: relative; font-size: 10.5px; color: var(--gray-dim); font-variant-numeric: tabular-nums; }
:is(#sb, #home) .tc-y span { position: absolute; right: 0; transform: translateY(-50%); white-space: nowrap; }
:is(#sb, #home) .tc-x { grid-column: 2; height: 16px; margin-top: 6px; }
:is(#sb, #home) .tc-x span { position: absolute; top: 0; white-space: nowrap; }
:is(#sb, #home) .tc-plot { position: relative; height: 160px; }
:is(#sb, #home) .tc-plot svg { position: absolute; inset: 0; width: 100%; height: 100%; overflow: visible; }
:is(#sb, #home) .tc-grid { position: absolute; left: 0; right: 0; height: 1px; background: var(--border); }
:is(#sb, #home) .tc-area { fill: var(--c); opacity: .22; stroke: none; }
:is(#sb, #home) .tc-line { fill: none; stroke: var(--c); stroke-width: 2; stroke-linejoin: round; vector-effect: non-scaling-stroke; }
:is(#sb, #home) .tc-line.gap { stroke-width: 1.4; stroke-dasharray: 4 4; }
:is(#sb, #home) .tc-dot {
  position: absolute; width: 7px; height: 7px; margin: -3.5px 0 0 -3.5px; border-radius: 999px;
  border: 1.6px solid var(--c); background: var(--panel);
}
:is(#sb, #home) .tc-col { position: absolute; top: 0; bottom: 0; }
:is(#sb, #home) .tc-col:hover { background: color-mix(in srgb, var(--text) 6%, transparent); }
:is(#sb, #home) .tc-tip {
  display: none; position: absolute; top: 4px; left: calc(50% + 8px); z-index: 20; pointer-events: none;
  padding: 6px 9px; border: 1px solid var(--border); border-radius: 8px; background: var(--panel-2);
  box-shadow: 0 6px 18px rgba(0, 0, 0, .35); font-size: 11.5px; line-height: 1.6; white-space: nowrap; color: var(--text);
}
:is(#sb, #home) .tc-tip.flip { left: auto; right: calc(50% + 8px); }
:is(#sb, #home) .tc-col:hover .tc-tip { display: block; }
:is(#sb, #home) .tc-tip-row { display: flex; align-items: center; gap: 6px; }
:is(#sb, #home) .tc-tip-row i { width: 8px; height: 8px; border-radius: 2px; background: var(--c); }
:is(#sb, #home) .tc-tip-row span { flex: 1 1 auto; color: var(--muted); }
:is(#sb, #home) .tc-stages { display: grid; grid-template-columns: minmax(0, 1.4fr) auto minmax(60px, 1fr); gap: 8px 14px; align-items: center; font-size: 12px; }
:is(#sb, #home) .tc-stage { display: contents; }
:is(#sb, #home) .tc-stage-label { display: flex; align-items: center; gap: 8px; color: var(--muted); }
:is(#sb, #home) .tc-stage-label i { flex: 0 0 auto; width: 6px; height: 6px; border-radius: 999px; background: var(--c); }
:is(#sb, #home) .tc-stage-value { font-weight: 600; color: var(--text); text-align: right; }
:is(#sb, #home) .tc-plot-head { display: flex; justify-content: space-between; gap: 8px; flex-wrap: wrap; border-top: 1px solid var(--border); padding-top: 10px; font-size: 11.5px; color: var(--gray-dim); }
:is(#sb, #home) .tc-plot-head b { color: var(--muted); font-weight: 600; }
"#;

fn pct(v: f64) -> String {
    format!("{v:.3}%")
}

fn trim(v: f64, places: usize) -> String {
    let s = format!("{v:.places$}");
    if s.contains('.') {
        s.trim_end_matches('0').trim_end_matches('.').to_string()
    } else {
        s
    }
}

fn format(v: f64, unit: &str) -> String {
    match unit {
        "usd" if v == 0.0 => "$0".into(),
        "usd" if v >= 1000.0 => format!("${}k", trim(v / 1000.0, 1)),
        "usd" if v >= 1.0 => format!("${}", trim(v, 2)),
        "usd" => format!("${}", trim(v, 6)),
        "tokens" if v >= 1e6 => format!("{}M", trim(v / 1e6, 1)),
        "tokens" if v >= 1e3 => format!("{}k", trim(v / 1e3, 1)),
        "hours" => format!("{}h", trim(v, 2)),
        "minutes" if v >= 1440.0 => format!("{}d", trim(v / 1440.0, 1)),
        "minutes" if v >= 60.0 => format!("{}h", trim(v / 60.0, 1)),
        "minutes" => format!("{}m", trim(v, 1)),
        "pct" => format!("{}%", trim(v, 1)),
        _ => trim(v, 1),
    }
}

fn step(max: f64, unit: &str) -> f64 {
    if unit == "pct" {
        return 25.0;
    }
    let raw = if max > 0.0 { max / 4.0 } else { 0.25 };
    if unit == "minutes" {
        if let Some(s) = [1.0, 2.0, 5.0, 10.0, 15.0, 30.0, 60.0, 120.0, 180.0, 360.0, 720.0, 1440.0, 2880.0, 5760.0, 10080.0]
            .into_iter()
            .find(|s| *s >= raw)
        {
            return s;
        }
    }
    let mag = 10f64.powf(raw.log10().floor());
    let nice = [1.0, 2.0, 2.5, 5.0, 10.0].into_iter().find(|s| s * mag >= raw).unwrap_or(10.0) * mag;
    if unit == "count" && max >= 4.0 {
        nice.ceil()
    } else {
        nice
    }
}

struct Series {
    key: String,
    name: String,
    slot: String,
    values: Vec<Option<f64>>,
}

fn obj(strings: &[(&str, &str)]) -> js_sys::Object {
    let o = js::obj();
    for (k, v) in strings {
        js::set_str(&o, k, v);
    }
    o
}

pub fn layout(block: &JsValue, hidden: &JsValue) -> JsValue {
    let key = js::get_str(block, "key");
    let kind = js::get_str(block, "kind");
    let unit = js::get_str(block, "unit");
    let labels: Vec<String> = list(&js::get(block, "labels")).iter().filter_map(|v| v.as_string()).collect();
    let n = labels.len();
    let all: Vec<Series> = list(&js::get(block, "series"))
        .iter()
        .map(|s| Series {
            key: js::get_str(&s, "key"),
            name: js::get_str(&s, "name"),
            slot: js::get_str(&s, "slot"),
            values: list(&js::get(&s, "values")).iter().map(|v| v.as_f64()).collect(),
        })
        .collect();
    let is_on = |s: &Series| !js::get_bool(hidden, &format!("{key}/{}", s.key));
    let shown: Vec<&Series> = all.iter().filter(|s| is_on(s)).collect();
    let stacked = kind == "stack";

    let max = if stacked {
        (0..n)
            .map(|i| shown.iter().filter_map(|s| s.values.get(i).copied().flatten()).sum::<f64>())
            .fold(0.0, f64::max)
    } else {
        shown.iter().flat_map(|s| s.values.iter().flatten().copied()).fold(0.0, f64::max)
    };
    let step = step(max, &unit);
    let count = if unit == "pct" { 4 } else { ((max / step).ceil() as usize).max(2) };
    let top = step * count as f64;

    let x = |i: usize| if n <= 1 { 50.0 } else { i as f64 / (n - 1) as f64 * 100.0 };
    let y = |v: f64| 100.0 - (v / top).clamp(0.0, 1.0) * 100.0;

    let out = js::obj();

    let yticks = js_sys::Array::new();
    for i in 0..=count {
        let v = step * i as f64;
        let o = obj(&[("key", &i.to_string()), ("label", &format(v, &unit)), ("top", &pct(y(v)))]);
        yticks.push(&o.into());
    }

    let xticks = js_sys::Array::new();
    let stride = n.div_ceil(6).max(1);
    for i in 0..n {
        if (n - 1 - i) % stride != 0 {
            continue;
        }
        let shift = if n > 1 && x(i) < 4.0 { "0" } else if n > 1 && x(i) > 96.0 { "-100%" } else { "-50%" };
        let style = format!("left:{};transform:translateX({shift})", pct(x(i)));
        xticks.push(&obj(&[("key", &i.to_string()), ("label", &labels[i]), ("style", &style)]).into());
    }

    let bridge = js::get_bool(block, "bridge");
    let isolated = js::get_str(block, "dots") == "isolated";

    let paths = js_sys::Array::new();
    let dots = js_sys::Array::new();
    let mut base = vec![0.0; n];
    let mut any = false;
    for s in &shown {
        let at = |i: usize| s.values.get(i).copied().flatten();
        any |= (0..n).any(|i| at(i).is_some());
        if stacked && (0..n).all(|i| at(i).unwrap_or(0.0) == 0.0) {
            continue;
        }
        let mut line = String::new();
        let mut gaps = String::new();
        let mut pen = false;
        let mut last: Option<(usize, f64)> = None;
        let mut upper = Vec::with_capacity(n);
        for i in 0..n {
            let value = if stacked { Some(base[i] + at(i).unwrap_or(0.0)) } else { at(i) };
            let Some(value) = value else {
                if bridge {
                    pen = false;
                }
                continue;
            };
            if let Some((from, before)) = last.filter(|(from, _)| bridge && *from + 1 < i) {
                gaps.push_str(&format!(
                    "M{:.2} {:.2} L{:.2} {:.2} ",
                    x(from) * 10.0,
                    y(before) * 10.0,
                    x(i) * 10.0,
                    y(value) * 10.0
                ));
            }
            last = Some((i, value));
            line.push_str(&format!("{}{:.2} {:.2} ", if pen { "L" } else { "M" }, x(i) * 10.0, y(value) * 10.0));
            pen = true;
            upper.push((i, value));
            let alone = (i == 0 || at(i - 1).is_none()) && at(i + 1).is_none();
            if kind == "line" && (!isolated || alone) {
                let style = format!("left:{};top:{}", pct(x(i)), pct(y(value)));
                dots.push(&obj(&[("key", &format!("{}-{i}", s.key)), ("cls", &format!("viz-c{}", s.slot)), ("style", &style)]).into());
            }
        }
        let mut area = String::new();
        if kind != "line" && !upper.is_empty() {
            area.push_str(&line);
            for (i, _) in upper.iter().rev() {
                area.push_str(&format!("L{:.2} {:.2} ", x(*i) * 10.0, y(base[*i]) * 10.0));
            }
            area.push('Z');
        }
        if stacked {
            for (i, v) in upper {
                base[i] = v;
            }
        }
        paths.push(&obj(&[("key", &s.key), ("cls", &format!("viz-c{}", s.slot)), ("line", &line), ("gaps", &gaps), ("area", &area)]).into());
    }

    let cols = js_sys::Array::new();
    let width = if n <= 1 { 100.0 } else { 100.0 / (n - 1) as f64 };
    for (i, label) in labels.iter().enumerate() {
        let rows = js_sys::Array::new();
        for s in &shown {
            if let Some(v) = s.values.get(i).copied().flatten() {
                let value = format(v, &unit);
                rows.push(&obj(&[("key", &s.key), ("name", &s.name), ("cls", &format!("viz-c{}", s.slot)), ("value", &value)]).into());
            }
        }
        if rows.length() == 0 {
            continue;
        }
        let left = (x(i) - width / 2.0).max(0.0);
        let right = (x(i) + width / 2.0).min(100.0);
        let style = format!("left:{};width:{}", pct(left), pct(right - left));
        let o = obj(&[("key", &i.to_string()), ("label", label), ("style", &style)]);
        js::set_bool(&o, "flip", x(i) > 55.0);
        js::set(&o, "rows", &rows.into());
        cols.push(&o.into());
    }

    let legend = js_sys::Array::new();
    if all.len() > 1 {
        for s in &all {
            let o = obj(&[("key", &s.key), ("name", &s.name), ("cls", &format!("viz-c{}", s.slot))]);
            js::set_bool(&o, "on", is_on(s));
            legend.push(&o.into());
        }
    }

    for (k, v) in [("yticks", yticks), ("xticks", xticks), ("paths", paths), ("dots", dots), ("cols", cols), ("legend", legend)] {
        js::set(&out, k, &v.into());
    }
    js::set_bool(&out, "empty", !any);
    out.into()
}

pub fn plot(v: &str) -> Node {
    let g = format!("{v}.g");
    m("div").class("tc-figure").kids(vec![
        m("p")
            .class("vp-empty")
            .show(&format!("{g}.empty"))
            .text(&format!("{v}.empty || 'No data in this range.'")),
        m("div").class("tc-body").show(&format!("!{g}.empty")).kids(vec![
            m("div").class("tc-y").kids(vec![m("span")
                .for_each(&format!("t in {g}.yticks"))
                .key("t.key")
                .bind("style", "'top:' + t.top")
                .text("t.label")]),
            m("div").class("tc-plot").kids(vec![
                m("div").kids(vec![m("div")
                    .class("tc-grid")
                    .for_each(&format!("t in {g}.yticks"))
                    .key("t.key")
                    .bind("style", "'top:' + t.top")]),
                m("svg")
                    .attr("viewBox", "0 0 1000 1000")
                    .attr("preserveAspectRatio", "none")
                    .kids(vec![m("g")
                        .for_each(&format!("p in {g}.paths"))
                        .key("p.key")
                        .bind("class", "p.cls")
                        .kids(vec![
                            m("path").class("tc-area").bind("d", "p.area"),
                            m("path").class("tc-line").bind("d", "p.line"),
                            m("path").class("tc-line gap").bind("d", "p.gaps"),
                        ])]),
                m("div").kids(vec![m("span")
                    .for_each(&format!("d in {g}.dots"))
                    .key("d.key")
                    .bind("class", "'tc-dot ' + d.cls")
                    .bind("style", "d.style")]),
                m("div").kids(vec![m("div")
                    .class("tc-col")
                    .for_each(&format!("h in {g}.cols"))
                    .key("h.key")
                    .bind("style", "h.style")
                    .kids(vec![m("div").bind("class", "'tc-tip' + (h.flip ? ' flip' : '')").kids(vec![
                        m("b").text("h.label"),
                        m("div").kids(vec![m("div")
                            .for_each("r in h.rows")
                            .key("r.key")
                            .bind("class", "'tc-tip-row ' + r.cls")
                            .kids(vec![m("i"), m("span").text("r.name"), m("b").text("r.value")])]),
                    ])])]),
            ]),
            m("div").class("tc-x").kids(vec![m("span")
                .for_each(&format!("t in {g}.xticks"))
                .key("t.key")
                .bind("style", "t.style")
                .text("t.label")]),
        ]),
    ])
}

pub fn card(st: &str, v: &str) -> Node {
    let g = format!("{v}.g");
    m("div").class("vp").kids(vec![
        chart_panel::head(v, vec![m("div").class("tc-legend").kids(vec![m("button")
            .for_each(&format!("l in {g}.legend"))
            .key("l.key")
            .attr("type", "button")
            .bind("class", "'tc-key ' + l.cls + (l.on ? ' on' : '')")
            .bind("aria-pressed", "l.on ? 'true' : 'false'")
            .on("click", &format!("{st}.toggleSeries({v}.key, l.key)"))
            .kids(vec![
                m("span").class("tc-check").kids(vec![m("i").class("ph ph-check")]),
                m("span").text("l.name"),
            ])])]),
        m("span")
            .class("tc-headline")
            .show(&format!("{v}.headline"))
            .text(&format!("{v}.headline")),
        m("div").class("tc-stages").show(&format!("{v}.stages")).kids(vec![m("div")
            .class("tc-stage")
            .for_each(&format!("s in ({v}.stages || [])"))
            .key("s.label")
            .kids(vec![
                m("span")
                    .bind("class", "'tc-stage-label viz-c' + s.slot")
                    .kids(vec![m("i"), m("span").text("s.label")]),
                m("span").class("tc-stage-value").text("s.value"),
                sparkline::line("s.path", "s.slot"),
            ])]),
        m("div").class("tc-plot-head").show(&format!("{v}.plotTitle")).kids(vec![
            m("b").text(&format!("{v}.plotTitle")),
            m("span").text(&format!("{v}.plotSub")),
        ]),
        plot(v),
        m("span")
            .class("vp-sub")
            .show(&format!("{v}.footer"))
            .text(&format!("{v}.footer")),
    ])
}

pub fn demo() -> Node {
    m("div").class("mx mx-demo").kids(vec![m("div")
        .for_each(&format!("b in {}.metricsView.blocks.filter(x => x.type === 'chart')", samples::EXPR))
        .key("b.key")
        .kids(vec![card(samples::EXPR, "b")])])
}

pub fn register() {
    css::inject("time-chart", CSS);
}
