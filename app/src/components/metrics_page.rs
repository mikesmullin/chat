use rustex1_kit::h::{lit, m, Node};
use rustex1_kit::js;
use wasm_bindgen::JsValue;

use crate::components::{bar_list, data_table, list, page, samples, sparkline, stat_card, time_chart};
use crate::css;

pub const CSS: &str = r#"
:is(#sb, #home) .mx { display: flex; flex-direction: column; gap: 12px; min-width: 0; width: 100%; container-type: inline-size; }
:is(#sb, #home) .mx-demo { width: 100%; max-width: 920px; }
:is(#sb, #home) .mx-tabs { display: flex; gap: 4px; flex-wrap: wrap; }
:is(#sb, #home) .mx-tab {
  padding: 5px 12px; border-radius: 8px; border: 1px solid var(--border);
  background: transparent; color: var(--muted); font: inherit; font-size: 12px; font-weight: 500; cursor: pointer;
}
:is(#sb, #home) .mx-tab:hover { color: var(--text); background: var(--panel-2); }
:is(#sb, #home) .mx-tab.is-on { color: var(--bg); background: var(--text); border-color: var(--text); }
:is(#sb, #home) .mx-filters {
  display: flex; align-items: center; gap: 8px; flex-wrap: wrap;
  padding: 10px 0; border-block: 1px solid var(--border);
}
:is(#sb, #home) .mx-filters > i { font-size: 15px; color: var(--gray-dim); }
:is(#sb, #home) .mx-select {
  width: auto; margin: 0; border: 1px solid var(--border); border-radius: 8px; padding: 5px 8px;
  background: var(--panel); color: var(--muted); font: inherit; font-size: 12px; cursor: pointer;
}
:is(#sb, #home) .mx-select.range { margin-left: auto; color: var(--text); }
:is(#sb, #home) .mx-note { margin: 0; font-size: 12px; color: var(--warn); }
:is(#sb, #home) .mx-grid { display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); gap: 12px; }
:is(#sb, #home) .mx-block, :is(#sb, #home) .mx-block > div { display: grid; min-width: 0; }
:is(#sb, #home) .mx-block.span2 { grid-column: 1 / -1; }
@container (max-width: 620px) {
  :is(#sb, #home) .mx-block { grid-column: 1 / -1; }
}
"#;

pub fn view(data: &JsValue, tab: &str, hidden: &JsValue) -> JsValue {
    let tabs = js::get(data, "tabs");
    let source = list(&js::get(&tabs, tab));
    let blocks = js_sys::Array::new();
    for block in source.iter() {
        let copy = js_sys::Object::assign(&js::obj(), &js_sys::Object::from(block.clone()));
        match js::get_str(&block, "type").as_str() {
            "chart" => {
                js::set(&copy, "g", &time_chart::layout(&block, hidden));
                for s in list(&js::get(&block, "stages")).iter() {
                    js::set_str(&s, "path", &sparkline::path(&js::get(&s, "spark"), None));
                }
            }
            "spark" => js::set_str(&copy, "path", &sparkline::path(&js::get(&block, "spark"), Some(100.0))),
            _ => {}
        }
        blocks.push(&copy);
    }
    let out = js::obj();
    js::set(&out, "blocks", &blocks.into());
    js::set_str(&out, "note", &js::get_str(data, "note"));
    let filters = js::get(data, "filters");
    for field in ["users", "triggers"] {
        js::set(&out, field, &list(&js::get(&filters, field)).into());
    }
    js::set_bool(&out, "ready", !js::is_missing(&tabs));
    out.into()
}

fn filter_select(st: &str, field: &str, options: &str, all: &str) -> Node {
    m("select")
        .class("mx-select")
        .attr("aria-label", all)
        .on("change", &format!("{st}.setMetricFilter('{field}', $event.target.value)"))
        .kids(vec![
            m("option")
                .attr("value", "")
                .bind("selected", &format!("!{st}.{field}"))
                .child(lit(all)),
            m("option")
                .for_each(&format!("o in ({options} || [])"))
                .key("o")
                .bind("value", "o")
                .bind("selected", &format!("{st}.{field} === o"))
                .text("o"),
        ])
}

pub fn parts(st: &str) -> Vec<Node> {
    let view = format!("{st}.metricsView");
    let tab = |label: &str, key: &str| {
        m("button")
            .attr("type", "button")
            .bind("class", &format!("'mx-tab' + ({st}.metricTab === '{key}' ? ' is-on' : '')"))
            .on("click", &format!("{st}.setMetricTab('{key}')"))
            .child(lit(label))
    };
    let range = |value: &str, label: &str| {
        m("option")
            .attr("value", value)
            .bind("selected", &format!("{st}.metricRange === '{value}'"))
            .child(lit(label))
    };
    let block = |kind: &str, child: Node| m("div").iff(&format!("b.type === '{kind}'")).kids(vec![child]);
    vec![m("div").class("mx").kids(vec![
        page::title("Metrics", "chart-donut").kids(vec![m("div").class("mx-tabs").kids(vec![
            tab("Spend", "spend"),
            tab("Efficiency", "efficiency"),
            tab("Productivity", "productivity"),
            tab("Scorers", "scorers"),
            tab("Autonomy", "autonomy"),
        ])]),
        m("div").class("mx-filters").kids(vec![
            m("i").class("ph ph-funnel-simple"),
            filter_select(st, "metricUser", &format!("{view}.users"), "User · All"),
            filter_select(st, "metricTrigger", &format!("{view}.triggers"), "Trigger · All"),
            m("select")
                .class("mx-select range")
                .attr("aria-label", "Time range")
                .on("change", &format!("{st}.setMetricRange($event.target.value)"))
                .kids(vec![
                    range("7d", "Last 7 days"),
                    range("30d", "Last 30 days"),
                    range("90d", "Last 90 days"),
                ]),
        ]),
        m("p").class("mx-note").show(&format!("{view}.note")).text(&format!("{view}.note")),
        m("p").class("vp-empty").show(&format!("!{view}.ready")).child(lit("Loading metrics…")),
        m("div").class("mx-grid").kids(vec![m("div")
            .for_each(&format!("b in ({view}.blocks || [])"))
            .key("b.key")
            .bind("class", "'mx-block span' + b.span")
            .kids(vec![
                block("stats", stat_card::grid("b")),
                block("chart", time_chart::card(st, "b")),
                block("bars", bar_list::card("b")),
                block("table", data_table::card("b")),
                block("spark", sparkline::card("b")),
            ])]),
    ])]
}

pub fn demo() -> Node {
    m("div").class("mx-demo").kids(parts(samples::EXPR))
}

pub fn register() {
    css::inject("metrics-page", CSS);
}
