use rustex1_kit::h::{lit, m, Node};
use rustex1_kit::mjs::Def;
use rustex1_kit::{js, mjs};
use wasm_bindgen::JsValue;

use crate::css;

pub const NAME: &str = "uiDotPlot";

pub const CSS: &str = r#"
:is(#sb, #home) .ui-dp { display: flex; flex-direction: column; gap: 6px; max-width: 820px; }
:is(#sb, #home) .ui-dp-head { display: flex; align-items: baseline; gap: 10px; }
:is(#sb, #home) .ui-dp-title { font-size: 12px; font-weight: 700; color: var(--fg); }
:is(#sb, #home) .ui-dp-axis { margin-left: auto; font-size: 10.5px; color: var(--gray-dim); }
:is(#sb, #home) .ui-dp-plot { width: 100%; height: auto; display: block; overflow: visible; aspect-ratio: 640 / 240; }
:is(#sb, #home) .ui-dp-grid line, :is(#sb, #home) .ui-dp-xgrid line { stroke: var(--border); stroke-width: 1; }
:is(#sb, #home) .ui-dp-axis { stroke: var(--gray-dim); stroke-width: 1; opacity: .55; }
:is(#sb, #home) .ui-dp-tick { fill: var(--gray-dim); font-size: 9px; }
:is(#sb, #home) .ui-dp-dot { fill: var(--accent); stroke: var(--panel); stroke-width: 1.5; }
:is(#sb, #home) .ui-dp-label { fill: var(--fg); font-size: 10px; font-weight: 600; }
:is(#sb, #home) .ui-dp-val { fill: var(--gray-dim); font-size: 9px; }
:is(#sb, #home) .ui-dp-empty { font-size: 12px; color: var(--gray-dim); }
:is(#sb, #home) .ui-dp-x { font-size: 10px; color: var(--gray-dim); text-align: center; }
"#;

/// Mount the chart from a layout object expression
/// (`{points, grid, width, height, padL, padB, empty, xLabel, yLabel}`).
///
/// The bound expressions must be stable values — never a fresh literal like
/// `x.points || []`: m-js compares props by identity, and a new array every
/// render makes applyProps write the reactive prop and schedules another
/// redraw (a hot loop). So the host must provide a complete layout object.
pub fn mount(layout: &str) -> Node {
    Node::host_bound(
        NAME,
        &[
            ("title", &format!("{layout}.title")),
            ("points", &format!("{layout}.points")),
            ("grid", &format!("{layout}.grid")),
            ("xticks", &format!("{layout}.xTicks")),
            ("width", &format!("{layout}.width")),
            ("height", &format!("{layout}.height")),
            ("padl", &format!("{layout}.padL")),
            ("padb", &format!("{layout}.padB")),
            ("plotleft", &format!("{layout}.plotLeft")),
            ("plotright", &format!("{layout}.plotRight")),
            ("plottop", &format!("{layout}.plotTop")),
            ("plotbottom", &format!("{layout}.plotBottom")),
            ("empty", &format!("{layout}.empty")),
            ("xlabel", &format!("{layout}.xLabel")),
            ("ylabel", &format!("{layout}.yLabel")),
        ],
    )
}

#[allow(dead_code)]
pub fn demo() -> Node {
    mount("$store.samples.dotPlotSample")
}

pub fn register() {
    css::inject("dot-plot", CSS);
    let mut d = Def::new().named(NAME);
    d.prop_str("title", "")
        .prop("points", &js_sys::Array::new().into())
        .prop("grid", &js_sys::Array::new().into())
        .prop("xticks", &js_sys::Array::new().into())
        .prop_num("width", 640.0)
        .prop_num("height", 240.0)
        .prop_num("padl", 48.0)
        .prop_num("padb", 36.0)
        .prop_num("plotleft", 48.0)
        .prop_num("plotright", 616.0)
        .prop_num("plottop", 18.0)
        .prop_num("plotbottom", 204.0)
        .prop_bool("empty", false)
        .prop_str("xlabel", "")
        .prop_str("ylabel", "")
        .prop_num("dotr", 5.0)
        .tree(m("div").class("ui-dp").kids(vec![
            m("div").class("ui-dp-head").kids(vec![
                Node::icon("chart-scatter"),
                m("span")
                    .class("ui-dp-title")
                    .text("(ylabel || xlabel) ? ((ylabel || '') + ' vs ' + (xlabel || '')) : (title || '')"),
            ]),
            m("p")
                .class("ui-dp-empty")
                .show("empty")
                .child(lit("no results yet")),
            m("svg")
                .class("ui-dp-plot")
                .attr("viewBox", "0 0 640 240")
                .kids(vec![
                    m("line")
                        .class("ui-dp-axis")
                        .bind("x1", "plotleft")
                        .bind("x2", "plotleft")
                        .bind("y1", "plottop")
                        .bind("y2", "plotbottom"),
                    m("line")
                        .class("ui-dp-axis")
                        .bind("x1", "plotleft")
                        .bind("x2", "plotright")
                        .bind("y1", "plotbottom")
                        .bind("y2", "plotbottom"),
                    m("g")
                        .class("ui-dp-xgrid")
                        .for_each("t in xticks")
                        .key("t.key")
                        .kids(vec![
                            m("line")
                                .bind("x1", "t.x")
                                .bind("x2", "t.x")
                                .bind("y1", "plottop")
                                .bind("y2", "plotbottom"),
                            m("text")
                                .class("ui-dp-tick")
                                .attr("text-anchor", "middle")
                                .bind("x", "t.x")
                                .bind("y", "t.labelY")
                                .text("t.label"),
                        ]),
                    m("g")
                        .class("ui-dp-grid")
                        .for_each("g in grid")
                        .key("g.key")
                        .kids(vec![
                            m("line")
                                .bind("x1", "g.x1")
                                .bind("x2", "g.x2")
                                .bind("y1", "g.y")
                                .bind("y2", "g.y"),
                            m("text")
                                .class("ui-dp-tick")
                                .attr("text-anchor", "end")
                                .bind("x", "padl - 6")
                                .bind("y", "g.y + 3")
                                .text("g.label"),
                        ]),
                    m("g")
                        .for_each("p in points")
                        .key("p.key")
                        .kids(vec![
                            m("circle")
                                .class("ui-dp-dot")
                                .bind("r", "dotr")
                                .bind("cx", "p.cx")
                                .bind("cy", "p.cy")
                                .bind("style", "'fill:' + p.color"),
                            m("text")
                                .class("ui-dp-label")
                                .attr("text-anchor", "middle")
                                .bind("x", "p.labelX")
                                .bind("y", "p.labelY")
                                .bind("style", "'fill:' + p.color")
                                .text("p.label"),
                        ]),
                ]),
            m("div").class("ui-dp-x").text("xlabel"),
        ]));
    mjs::component(NAME, &d.finish());
}

/// A small sample layout for the Storybook card.
pub fn sample_layout() -> JsValue {
    let out = js::obj();
    js::set_str(&out, "title", "Score vs cost");
    js::set_num(&out, "width", 640.0);
    js::set_num(&out, "height", 240.0);
    js::set_num(&out, "padL", 48.0);
    js::set_num(&out, "padB", 36.0);
    js::set_bool(&out, "empty", false);
    js::set_str(&out, "xLabel", "cost ($)");
    js::set_str(&out, "yLabel", "overall");
    js::set_num(&out, "plotleft", 48.0);
    js::set_num(&out, "plotright", 616.0);
    js::set_num(&out, "plottop", 18.0);
    js::set_num(&out, "plotbottom", 204.0);
    let grid = js_sys::Array::new();
    for (i, label) in ["100%", "75%", "50%", "25%", "0%"].iter().enumerate() {
        let g = js::obj();
        js::set_str(&g, "key", &format!("g{i}"));
        js::set_num(&g, "y", 20.0 + i as f64 * 42.0);
        js::set_num(&g, "x1", 48.0);
        js::set_num(&g, "x2", 616.0);
        js::set_str(&g, "label", label);
        grid.push(&g.into());
    }
    js::set(&out, "grid", &grid.into());
    let xticks = js_sys::Array::new();
    for (i, label) in ["$0", "$0.05", "$0.10", "$0.15", "$0.20"].iter().enumerate() {
        let t = js::obj();
        js::set_str(&t, "key", &format!("x{i}"));
        js::set_num(&t, "x", 48.0 + i as f64 * 142.0);
        js::set_num(&t, "labelY", 220.0);
        js::set_str(&t, "label", label);
        xticks.push(&t.into());
    }
    js::set(&out, "xTicks", &xticks.into());
    let points = js_sys::Array::new();
    for (i, (label, cx, cy, value)) in [
        ("baseline", 180.0, 34.0, "92% · $0.04"),
        ("candidate", 420.0, 47.0, "84% · $0.11"),
    ]
    .iter()
    .enumerate()
    {
        let p = js::obj();
        js::set_str(&p, "key", &format!("p{i}"));
        js::set_num(&p, "cx", *cx);
        js::set_num(&p, "cy", *cy);
        js::set_str(&p, "color", if i == 0 { "var(--accent)" } else { "#38bdf8" });
        js::set_str(&p, "label", label);
        js::set_num(&p, "labelX", *cx);
        js::set_num(&p, "labelY", cy - 10.0);
        js::set_str(&p, "value", value);
        js::set_num(&p, "valueY", cy + 16.0);
        points.push(&p.into());
    }
    js::set(&out, "points", &points.into());
    out.into()
}
