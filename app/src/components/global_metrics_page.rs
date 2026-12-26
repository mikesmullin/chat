use wasm_bindgen::JsValue;

use rustex1_kit::h::{lit, m, Node};
use rustex1_kit::mjs::Def;
use rustex1_kit::{js, mjs};

use crate::api;
use crate::components::{
    metrics_donut, metrics_heatmap, metrics_session_card, metrics_shared, metrics_stack,
    metrics_tally, metrics_tool_perf, metrics_usage, page, samples,
};
use crate::css;

pub const STORE: &str = "globalMetrics";
pub const EXPR: &str = "$store.globalMetrics";

pub const CSS: &str = r#"
:is(#sb, #home) .gm-top { display: flex; align-items: flex-start; gap: 12px; width: 100%; min-width: 0; }
:is(#sb, #home) .gm-top > * { flex: 1 1 0; min-width: 0; width: 50%; }
:is(#sb, #home) .gm-top-left { display: flex; flex-direction: column; gap: 8px; min-width: 0; }
:is(#sb, #home) .gm-top-right { display: flex; flex-direction: column; gap: 12px; min-width: 0; }
:is(#sb, #home) .gm-kpis { display: grid; grid-template-columns: repeat(3, minmax(0, 1fr)); gap: 8px; }
:is(#sb, #home) .gm-sessions-head { display: flex; align-items: center; gap: 6px; flex-wrap: wrap; }
:is(#sb, #home) .gm-input {
  flex: 1 1 130px; min-width: 110px; max-width: 240px; padding: 4px 8px;
  border: 1px solid var(--border); border-radius: 8px; background: var(--panel-2);
  color: var(--text); font: inherit; font-size: 12px;
}
:is(#sb, #home) .gm-input:focus { outline: none; border-color: var(--accent); }
:is(#sb, #home) .gm-chips { display: flex; align-items: center; gap: 4px; flex-wrap: wrap; }
:is(#sb, #home) .gm-tallies { display: grid; grid-template-columns: repeat(auto-fit, minmax(220px, 1fr)); gap: 12px; align-items: start; }
:is(#sb, #home) .gm-row4 { display: grid; grid-template-columns: repeat(4, minmax(0, 1fr)); gap: 12px; align-items: start; min-width: 0; }
:is(#sb, #home) .gm-list-head { display: flex; align-items: center; gap: 8px; flex-wrap: wrap; }
:is(#sb, #home) .gm-list-title { font-size: 13px; font-weight: 650; color: var(--muted); }
:is(#sb, #home) .gm-count { font-size: 11px; color: var(--gray-dim); padding: 1px 7px; border: 1px solid var(--border); border-radius: 999px; }
:is(#sb, #home) .gm-demo { width: 100%; max-width: 1000px; }
"#;

fn enc(v: &str) -> String {
    js_sys::encode_uri_component(v).as_string().unwrap_or_default()
}

fn load(_this: JsValue, _args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    let range = js::get_str(&s, "range");
    let q = js::get_str(&s, "query");
    let group = js::get_str(&s, "group");
    let sort = js::get_str(&s, "sort");
    let day = js::get_str(&s, "day");
    let query = format!(
        "range={}&q={}&group={}&sort={}&day={}",
        enc(&range),
        enc(&q),
        enc(&group),
        enc(&sort),
        enc(&day)
    );
    api::metrics_global(&query, |v| {
        let s = mjs::store_ref(STORE);
        js::set(&s, "view", &v);
        mjs::redraw();
    });
    JsValue::UNDEFINED
}

fn set_range(_this: JsValue, args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    let range = js::arg_str(&args, 0);
    js::set_str(&s, "range", &range);
    let storage = js::get(&js::global(), "localStorage");
    js::call(&storage, "setItem", &[JsValue::from_str("chat.metrics.range"), JsValue::from_str(&range)]);
    load(JsValue::UNDEFINED, js_sys::Array::new())
}

fn set_query(_this: JsValue, args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    js::set_str(&s, "query", &js::arg_str(&args, 0));
    load(JsValue::UNDEFINED, js_sys::Array::new())
}

fn set_group(_this: JsValue, args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    js::set_str(&s, "group", &js::arg_str(&args, 0));
    load(JsValue::UNDEFINED, js_sys::Array::new())
}

fn set_sort(_this: JsValue, args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    js::set_str(&s, "sort", &js::arg_str(&args, 0));
    load(JsValue::UNDEFINED, js_sys::Array::new())
}

fn set_day(_this: JsValue, args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    js::set_str(&s, "day", &js::arg_str(&args, 0));
    load(JsValue::UNDEFINED, js_sys::Array::new())
}

fn open_session(_this: JsValue, args: js_sys::Array) -> JsValue {
    let id = js::arg_str(&args, 0);
    if id.is_empty() {
        return JsValue::UNDEFINED;
    }
    js::call(&mjs::store_ref("live"), "openSession", &[JsValue::from_str(&id)]);
    JsValue::UNDEFINED
}

fn gm_hover(_this: JsValue, args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    js::set_str(&s, "hoverDay", &js::arg_str(&args, 0));
    mjs::redraw();
    JsValue::UNDEFINED
}

fn gm_heat(_this: JsValue, args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    js::set_str(&s, "hoverHeat", &js::arg_str(&args, 0));
    mjs::redraw();
    JsValue::UNDEFINED
}

fn mc_hover_seg(_this: JsValue, args: js_sys::Array) -> JsValue {
    metrics_shared::hover_seg(STORE, &args)
}

fn mc_hover_stack(_this: JsValue, args: js_sys::Array) -> JsValue {
    metrics_shared::hover_map(STORE, "hoverStack", &args)
}

fn gm_perf_kind(_this: JsValue, args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    js::set_str(&s, "perfKind", &js::arg_str(&args, 0));
    mjs::redraw();
    JsValue::UNDEFINED
}

fn gm_perf_lens(_this: JsValue, args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    let lens = js::arg_str(&args, 0);
    let cur = js::get_str(&s, "perfLens");
    let next = if lens == "all" {
        "all".to_string()
    } else if cur == lens {
        "all".to_string()
    } else {
        lens
    };
    js::set_str(&s, "perfLens", &next);
    mjs::redraw();
    JsValue::UNDEFINED
}

fn gm_perf_pick_attn(_this: JsValue, args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    let name = js::arg_str(&args, 0);
    if name.is_empty() {
        return JsValue::UNDEFINED;
    }
    let cur = js::get_str(&s, "perfFnQuery");
    let next = if cur == name { String::new() } else { name };
    js::set_str(&s, "perfFnQuery", &next);
    js::set_str(&s, "perfCallQuery", &next);
    mjs::redraw();
    JsValue::UNDEFINED
}

fn gm_perf_pick_fn(_this: JsValue, args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    let name = js::arg_str(&args, 0);
    if name.is_empty() {
        return JsValue::UNDEFINED;
    }
    let cur = js::get_str(&s, "perfCallQuery");
    let next = if cur == name { String::new() } else { name };
    js::set_str(&s, "perfCallQuery", &next);
    mjs::redraw();
    JsValue::UNDEFINED
}

fn gm_perf_fn_query(_this: JsValue, args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    js::set_str(&s, "perfFnQuery", &js::arg_str(&args, 0));
    mjs::redraw();
    JsValue::UNDEFINED
}

fn gm_perf_call_query(_this: JsValue, args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    js::set_str(&s, "perfCallQuery", &js::arg_str(&args, 0));
    mjs::redraw();
    JsValue::UNDEFINED
}

fn mc_toggle(_this: JsValue, args: js_sys::Array) -> JsValue {
    metrics_shared::toggle_card(STORE, &args)
}

fn kpi(label: &str, value: &str, sub: &str) -> Node {
    let sub_node = if sub.is_empty() {
        m("span").class("mc-stat-sub").show("false").text("''")
    } else {
        let expr = format!("({sub})");
        m("span").class("mc-stat-sub").show(&expr).text(&expr)
    };
    m("div").class("mc-stat").kids(vec![
        m("span").class("mc-stat-label").child(lit(label)),
        m("span").class("mc-stat-value").text(value),
        sub_node,
    ])
}

pub fn parts(st: &str, v: &str) -> Vec<Node> {
    let range_pill = |label: &str, key: &str| {
        m("button")
            .attr("type", "button")
            .bind("class", &format!("'mc-pill' + ({v}.range === '{key}' ? ' is-on' : '')"))
            .on("click", &format!("{st}.gmRange('{key}')"))
            .child(lit(label))
    };
    let sort_pill = |label: &str, key: &str| {
        m("button")
            .attr("type", "button")
            .bind("class", &format!("'mc-pill' + ({v}.sort === '{key}' ? ' is-on' : '')"))
            .on("click", &format!("{st}.gmSort('{key}')"))
            .child(lit(label))
    };
    let kpi_v = format!("{v}.kpi");
    vec![m("div").class("mc-page").init(&format!("{st}.gmLoad()")).kids(vec![
        page::title("Metrics", "chart-donut").kids(vec![
            range_pill("7d", "7d"),
            range_pill("30d", "30d"),
            range_pill("90d", "90d"),
            m("button")
                .class("mc-btn")
                .attr("type", "button")
                .attr("title", "Refresh metrics")
                .on("click", &format!("{st}.gmLoad()"))
                .child(Node::icon("arrows-clockwise")),
        ]),
        m("p").class("mc-note").show(&format!("{v}.note")).text(&format!("{v}.note")),
        m("div").class("gm-top").kids(vec![
            m("div").class("gm-top-left").kids(vec![
                m("div").class("gm-kpis").kids(vec![
                    kpi("Sessions", &format!("{kpi_v}.sessionsDisplay"), &format!("{kpi_v}.sessionsSub")),
                    kpi("Tokens Used", &format!("{kpi_v}.tokensDisplay"), &format!("'turns ' + ({kpi_v}.turnsDisplay || '')")),
                    kpi("Est. Cost", &format!("{kpi_v}.costDisplay"), &format!("{kpi_v}.inputDisplay + ' in · ' + {kpi_v}.outputDisplay + ' out'")),
                ]),
                m("div").class("gm-kpis").kids(vec![
                    kpi("Cache Hit", &format!("{kpi_v}.cacheHit"), &format!("{kpi_v}.cachedDisplay + ' cached'")),
                    kpi("Tool Calls", &format!("{kpi_v}.toolCallsDisplay"), &format!("{kpi_v}.toolSub")),
                    kpi("Active Time", &format!("{kpi_v}.activeDisplay"), &format!("{kpi_v}.activeSub")),
                ]),
            ]),
            m("div").class("gm-top-right").kids(vec![
                m("div").class("mc-card").bind("class", &metrics_shared::collapsed(st, "usage")).kids(vec![
                    m("div").class("mc-card-head").child(m("div").class("mc-card-titles").on("click", &metrics_shared::toggle(st, "usage")).kids(vec![
                        m("span").class("mc-card-title").kids(vec![Node::icon("chart-bar"), m("span").text(&format!("{v}.usage.title"))]),
                        m("span").class("mc-card-sub").text(&format!("{v}.usage.sub")),
                        metrics_usage::readout(st, &format!("{v}.usage")),
                    ])),
                    m("div").kids(metrics_usage::parts(st, &format!("{v}.usage"))),
                ]),
            ]),
        ]),
        m("div").class("mc-two").kids(vec![
            m("div").class("mc-card").bind("class", &metrics_shared::collapsed(st, "tokens")).kids(vec![
                m("div").class("mc-card-head").child(m("div").class("mc-card-titles").on("click", &metrics_shared::toggle(st, "tokens")).kids(vec![
                    m("span").class("mc-card-title").kids(vec![Node::icon("chart-donut"), m("span").text(&format!("{v}.tokens.title"))]),
                    m("span").class("mc-card-sub").text(&format!("{v}.tokens.sub")),
                    metrics_donut::readout(st, &format!("{v}.tokens"), "tokens"),
                ])),
                metrics_donut::ring(st, &format!("{v}.tokens"), &format!("{v}.tokens.totalDisplay"), "tokens", "tokens", metrics_stack::legend(&format!("{v}.tokens"))),
            ]),
            m("div").class("mc-card").bind("class", &metrics_shared::collapsed(st, "timing")).kids(vec![
                m("div").class("mc-card-head").child(m("div").class("mc-card-titles").on("click", &metrics_shared::toggle(st, "timing")).kids(vec![
                    m("span").class("mc-card-title").kids(vec![Node::icon("timer"), m("span").child(lit("Timing Stats"))]),
                    m("span").class("mc-card-sub").text(&format!("({v}.timing.tpsDisplay || '—') + ' · TTFT ' + ({v}.timing.ttftDisplay || '—')")),
                    metrics_donut::readout(st, &format!("{v}.timing"), "timing"),
                ])),
                metrics_donut::ring(st, &format!("{v}.timing"), &format!("{v}.timing.activeDisplay"), "active", "timing", metrics_stack::legend(&format!("{v}.timing"))),
            ]),
        ]),
        m("div").class("gm-row4").kids(vec![
            m("div").class("mc-card").bind("class", &metrics_shared::collapsed(st, "heatmap")).kids(vec![
                m("div").class("mc-card-head").child(m("div").class("mc-card-titles").on("click", &metrics_shared::toggle(st, "heatmap")).kids(vec![
                    m("span").class("mc-card-title").kids(vec![Node::icon("calendar-dots"), m("span").text(&format!("{v}.heatmap.title"))]),
                    m("span").class("mc-card-sub").text(&format!("{v}.heatmap.sub")),
                    metrics_heatmap::readout(st, &format!("{v}.heatmap")),
                ])),
                m("div").kids(metrics_heatmap::parts(st, &format!("{v}.heatmap"))),
                m("div").class("mc-legend").kids(vec![
                    m("span").class("mc-legend-key").child(m("span").child(lit("Less"))),
                    m("span").class("mc-swatch mh-l1"),
                    m("span").class("mc-swatch mh-l2"),
                    m("span").class("mc-swatch mh-l3"),
                    m("span").class("mc-swatch mh-l4"),
                    m("span").class("mc-legend-key").child(m("span").child(lit("More"))),
                ]),
            ]),
            metrics_tally::card(st, "tally-skills", &format!("{v}.tallies.skills")),
            metrics_tally::card(st, "tally-tools", &format!("{v}.tallies.tools")),
            metrics_tally::card(st, "tally-commands", &format!("{v}.tallies.commands")),
        ]),
        metrics_tool_perf::card(st, "tool-perf", v),
        m("div").class("mc-card").bind("class", &metrics_shared::collapsed(st, "sessions")).kids(vec![
            m("div").class("gm-list-head mc-card-head").kids(vec![
                m("span").class("gm-list-title mc-card-title").on("click", &metrics_shared::toggle(st, "sessions")).child(lit("Sessions")),
                m("span").class("gm-count").text(&format!("({v}.sessions || []).length")),
                m("input")
                    .class("gm-input")
                    .attr("type", "search")
                    .attr("placeholder", "Search sessions…")
                    .bind("value", &format!("{v}.query"))
                    .on("input", &format!("{st}.gmQuery($event.target.value)")),
                m("div").class("gm-chips").kids(vec![
                    m("button")
                        .attr("type", "button")
                        .bind("class", &format!("'mc-pill' + ({v}.group === '' ? ' is-on' : '')"))
                        .on("click", &format!("{st}.gmGroup('')"))
                        .child(lit("All")),
                    m("button")
                        .attr("type", "button")
                        .class("mc-pill")
                        .for_each(&format!("g in ({v}.groups || [])"))
                        .key("g.key")
                        .bind("class", &format!("'mc-pill' + ({v}.group === g.key ? ' is-on' : '')"))
                        .on("click", &format!("{st}.gmGroup(g.key)"))
                        .text("g.label + ' ' + g.countDisplay"),
                    m("button")
                        .attr("type", "button")
                        .class("mc-pill")
                        .show(&format!("{v}.day"))
                        .on("click", &format!("{st}.gmDay('')"))
                        .text(&format!("'day ' + {v}.day + ' ×'")),
                ]),
                m("div").class("gm-chips").kids(vec![
                    sort_pill("Recent", "recent"),
                    sort_pill("Tokens", "tokens"),
                    sort_pill("Context", "context"),
                    sort_pill("Name", "name"),
                ]),
            ]),
            m("p").class("mc-empty").show(&format!("({v}.sessions || []).length === 0")).child(lit("No sessions match this view.")),
            m("div").show(&format!("({v}.sessions || []).length > 0")).child(metrics_session_card::grid(st, &format!("{v}.sessions"))),
        ]),
    ])]
}

pub fn demo() -> Node {
    m("div").class("gm-demo mc-page").kids(parts(samples::EXPR, "$store.samples.globalMetricsSample"))
}

pub fn register() {
    css::inject("global-metrics-page", CSS);
    let range = {
        let storage = js::get(&js::global(), "localStorage");
        let v = js::call(&storage, "getItem", &[JsValue::from_str("chat.metrics.range")]);
        match v.as_string().as_deref() {
            Some("7d") | Some("90d") => v.as_string().unwrap_or_else(|| "30d".into()),
            _ => "30d".to_string(),
        }
    };
    let mut d = Def::new().named("store globalMetrics");
    d.str("range", &range)
        .str("query", "")
        .str("group", "")
        .str("sort", "recent")
        .str("day", "")
        .str("hoverDay", "")
        .str("hoverHeat", "")
        .str("perfKind", "tools")
        .str("perfLens", "all")
        .str("perfFnQuery", "")
        .str("perfCallQuery", "")
        .val("hoverSeg", &js::obj().into())
        .val("hoverStack", &js::obj().into())
        .val("mcCollapsed", &js::obj().into())
        .val("view", &js::obj().into())
        .method("gmLoad", load)
        .method("gmRange", set_range)
        .method("gmQuery", set_query)
        .method("gmGroup", set_group)
        .method("gmSort", set_sort)
        .method("gmDay", set_day)
        .method("gmOpen", open_session)
        .method("gmHover", gm_hover)
        .method("gmHeat", gm_heat)
        .method("mcHoverSeg", mc_hover_seg)
        .method("mcHoverStack", mc_hover_stack)
        .method("gmPerfKind", gm_perf_kind)
        .method("gmPerfLens", gm_perf_lens)
        .method("gmPerfPickAttn", gm_perf_pick_attn)
        .method("gmPerfPickFn", gm_perf_pick_fn)
        .method("gmPerfFnQuery", gm_perf_fn_query)
        .method("gmPerfCallQuery", gm_perf_call_query)
        .method("mcToggle", mc_toggle);
    mjs::store(STORE, &d.finish());
}
