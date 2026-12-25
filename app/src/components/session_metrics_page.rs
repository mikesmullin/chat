use wasm_bindgen::JsValue;

use rustex1_kit::h::{lit, m, Node};
use rustex1_kit::mjs::Def;
use rustex1_kit::{js, mjs};

use crate::api;
use crate::components::{
    metrics_donut, metrics_shared, metrics_stack, metrics_tally, metrics_timeline, page, samples,
};
use crate::css;

pub const STORE: &str = "sessionMetrics";
pub const EXPR: &str = "$store.sessionMetrics";

pub const CSS: &str = r#"
:is(#sb, #home) .sm-stats { display: grid; grid-template-columns: repeat(auto-fit, minmax(118px, 1fr)); gap: 8px; }
:is(#sb, #home) .sm-context-used { display: flex; align-items: baseline; justify-content: space-between; gap: 10px; font-size: 12px; color: var(--muted); }
:is(#sb, #home) .sm-context-used b { color: var(--text); font-size: 15px; }
:is(#sb, #home) .sm-items { display: flex; flex-direction: column; gap: 3px; max-height: 380px; overflow-y: auto; padding-right: 2px; }
:is(#sb, #home) .sm-item { border: 1px solid color-mix(in srgb, var(--border) 65%, transparent); border-radius: 8px; background: color-mix(in srgb, var(--bg) 35%, var(--panel)); }
:is(#sb, #home) .sm-item > summary { display: flex; align-items: center; gap: 7px; padding: 5px 8px; cursor: pointer; font-size: 11.5px; color: var(--text); list-style: none; }
:is(#sb, #home) .sm-item > summary::-webkit-details-marker { display: none; }
:is(#sb, #home) .sm-item-label { flex: 1 1 auto; min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
:is(#sb, #home) .sm-item-tok { flex: 0 0 auto; color: var(--gray-dim); font-variant-numeric: tabular-nums; }
:is(#sb, #home) .sm-item-body { padding: 0 8px 8px; }
:is(#sb, #home) .sm-item-status { font-size: 9.5px; padding: 0 5px; border: 1px solid var(--border); border-radius: 4px; color: var(--gray-dim); }
:is(#sb, #home) .sm-item-status.ok { color: var(--ok); border-color: color-mix(in srgb, var(--ok) 50%, transparent); }
:is(#sb, #home) .sm-item-status.error { color: var(--err); border-color: color-mix(in srgb, var(--err) 50%, transparent); }
:is(#sb, #home) .sm-events { display: flex; flex-direction: column; gap: 4px; max-height: 300px; overflow-y: auto; }
:is(#sb, #home) .sm-event { display: flex; align-items: baseline; gap: 7px; font-size: 11.5px; color: var(--muted); padding: 3px 0; border-bottom: 1px solid color-mix(in srgb, var(--border) 45%, transparent); }
:is(#sb, #home) .sm-event-kind { flex: 0 0 auto; font-size: 9.5px; text-transform: uppercase; letter-spacing: .04em; color: var(--accent); }
:is(#sb, #home) .sm-event-main { flex: 1 1 auto; min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
:is(#sb, #home) .sm-event-when { flex: 0 0 auto; color: var(--gray-dim); font-size: 10px; }
:is(#sb, #home) .sm-cats { display: flex; gap: 4px; flex-wrap: wrap; }
:is(#sb, #home) .sm-cats .mc-pill { border-color: color-mix(in srgb, var(--c) 45%, var(--border)); }
:is(#sb, #home) .sm-cats .mc-pill.is-on { color: var(--bg); background: var(--c); border-color: var(--c); }
:is(#sb, #home) .sm-demo { width: 100%; max-width: 1000px; }
"#;

fn load_for(id: &str, step: &str) {
    let s = mjs::store_ref(STORE);
    js::set_str(&s, "id", id);
    js::set_str(&s, "step", step);
    let want = id.to_string();
    api::metrics_session(id, step, move |v| {
        let s = mjs::store_ref(STORE);
        if js::get_str(&s, "id") != want {
            return;
        }
        js::set(&s, "view", &v);
        mjs::redraw();
    });
}

fn load(_this: JsValue, _args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    let id = js::get_str(&s, "id");
    let step = js::get_str(&s, "step");
    if !id.is_empty() {
        load_for(&id, &step);
    }
    JsValue::UNDEFINED
}

#[allow(dead_code)]
pub fn open(id: &str) {
    let s = mjs::store_ref(STORE);
    let same = js::get_str(&s, "id") == id;
    js::set_str(&s, "id", id);
    if !same {
        js::set_str(&s, "step", "");
    }
    let step = js::get_str(&s, "step");
    if !id.is_empty() {
        load_for(id, &step);
    }
}

fn sm_open(_this: JsValue, args: js_sys::Array) -> JsValue {
    let id = js::arg_str(&args, 0);
    if !id.is_empty() {
        let s = mjs::store_ref(STORE);
        if js::get_str(&s, "id") != id {
            js::set_str(&s, "smCategory", "");
        }
        js::set_str(&s, "id", &id);
        js::set_str(&s, "step", "");
        let step = js::get_str(&s, "step");
        load_for(&id, &step);
    }
    JsValue::UNDEFINED
}

fn sm_select(_this: JsValue, args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    let id = js::get_str(&s, "id");
    let seq = js::arg(&args, 0);
    let step = seq
        .as_f64()
        .map(|n| format!("{}", n as i64))
        .or_else(|| seq.as_string())
        .unwrap_or_default();
    let cur = js::get_str(&s, "step");
    let next = if !cur.is_empty() && cur == step { String::new() } else { step };
    js::set_str(&s, "step", &next);
    if !id.is_empty() {
        load_for(&id, &next);
    }
    JsValue::UNDEFINED
}

fn sm_reset(_this: JsValue, _args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    let id = js::get_str(&s, "id");
    js::set_str(&s, "step", "");
    if !id.is_empty() {
        load_for(&id, "");
    }
    JsValue::UNDEFINED
}

fn sm_cat(_this: JsValue, args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    let key = js::arg_str(&args, 0);
    let cur = js::get_str(&s, "smCategory");
    js::set_str(&s, "smCategory", if cur == key { "" } else { &key });
    mjs::redraw();
    JsValue::UNDEFINED
}

fn sm_open_chat(_this: JsValue, args: js_sys::Array) -> JsValue {
    let id = js::arg_str(&args, 0);
    if id.is_empty() {
        return JsValue::UNDEFINED;
    }
    js::call(&mjs::store_ref("live"), "openSession", &[JsValue::from_str(&id)]);
    JsValue::UNDEFINED
}

fn mc_hover_seg(_this: JsValue, args: js_sys::Array) -> JsValue {
    metrics_shared::hover_seg(STORE, &args)
}

fn mc_hover_stack(_this: JsValue, args: js_sys::Array) -> JsValue {
    metrics_shared::hover_map(STORE, "hoverStack", &args)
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
    let s = format!("{v}.stats");
    let cur = format!("{v}.current");
    let tim = format!("{v}.timing");
    let br = format!("{v}.browser");
    vec![m("div").class("mc-page").init(&format!("{st}.smLoad()")).kids(vec![
        page::title("Session Metrics", "chart-line").kids(vec![
            m("button")
                .class("mc-btn")
                .attr("type", "button")
                .on("click", &format!("{st}.smOpenChat({v}.session.id)"))
                .kids(vec![Node::icon("chat-circle"), m("span").child(lit("Open chat"))]),
        ]),
        m("p").class("mc-note").show(&format!("{v}.note")).text(&format!("{v}.note")),
        m("div").class("sm-stats").kids(vec![
            kpi("Turns", &format!("{s}.turnsDisplay"), ""),
            kpi("Steps", &format!("{s}.stepsDisplay"), &format!("{s}.answersDisplay + ' answers'")),
            kpi("Human Inputs", &format!("{s}.humanInputsDisplay"), ""),
            kpi("Tool Calls", &format!("{s}.toolCallsDisplay"), &format!("{s}.toolDisplay")),
            kpi("Input / Output", &format!("{s}.inputDisplay + ' / ' + {s}.outputDisplay"), &format!("{s}.totalDisplay + ' total'")),
            kpi("Cache Hit", &format!("{s}.cacheHit"), &format!("{s}.cachedDisplay + ' cached'")),
            kpi("Est. Cost", &format!("{s}.costDisplay"), &format!("{s}.skillLoadsDisplay + ' skill loads'")),
            kpi("Active Time", &format!("{s}.activeDisplay"), &format!("{s}.modelDisplay + ' model'")),
        ]),
        m("div").class("mc-two").kids(vec![
            m("div").class("mc-card").bind("class", &metrics_shared::collapsed(st, "current")).kids(vec![
                m("div").class("mc-card-head").child(m("div").class("mc-card-titles").on("click", &metrics_shared::toggle(st, "current")).kids(vec![
                    m("span").class("mc-card-title").kids(vec![Node::icon("stack"), m("span").child(lit("Current Context"))]),
                    m("span").class("mc-card-sub").text(&format!("{cur}.usedDisplay + ' / ' + {cur}.windowDisplay + ' tokens · ' + {cur}.pct + ' of context used'")),
                    metrics_stack::readout(st, &cur, "current"),
                ])),
                m("div").class("sm-context-used").kids(vec![
                    m("b").text(&format!("{cur}.usedDisplay + ' / ' + {cur}.windowDisplay + ' tokens'")),
                    m("span").text(&format!("{cur}.pct + ' of context used'")),
                ]),
                metrics_stack::bar(st, &cur, "current"),
                metrics_stack::legend(&cur),
            ]),
            m("div").class("mc-card").bind("class", &metrics_shared::collapsed(st, "timing")).kids(vec![
                m("div").class("mc-card-head").child(m("div").class("mc-card-titles").on("click", &metrics_shared::toggle(st, "timing")).kids(vec![
                    m("span").class("mc-card-title").kids(vec![Node::icon("timer"), m("span").child(lit("Timing Stats"))]),
                    m("span").class("mc-card-sub").text(&format!("({tim}.tpsDisplay || '—') + ' · TTFT ' + ({tim}.ttftDisplay || '—')")),
                    metrics_donut::readout(st, &tim, "timing"),
                ])),
                metrics_donut::ring(st, &tim, &format!("{tim}.activeDisplay"), "active", "timing", metrics_stack::legend(&tim)),
            ]),
        ]),
        m("div").class("mc-card").bind("class", &metrics_shared::collapsed(st, "timeline")).kids(vec![
            m("div").class("mc-card-head").kids(vec![
                m("div").class("mc-card-titles").on("click", &metrics_shared::toggle(st, "timeline")).kids(vec![
                    m("span").class("mc-card-title").kids(vec![Node::icon("chart-bar-horizontal"), m("span").child(lit("Context Timeline"))]),
                    m("span").class("mc-card-sub").text(&format!("'Every request size across ' + ({v}.timeline || []).length + ' steps'")),
                    metrics_timeline::readout(st, &format!("{v}.timeline"), "timeline"),
                ]),
                m("div").class("mc-card-tools").kids(vec![
                    m("button")
                        .attr("type", "button")
                        .bind("class", &format!("'mc-pill' + ({st}.step ? ' is-on' : '')"))
                        .on("click", &format!("{st}.smReset()"))
                        .text(&format!("({st}.step ? {br}.selectedLabel + ' ×' : 'Live · Latest Request')")),
                ]),
            ]),
            metrics_timeline::chart(st, &format!("{v}.timeline"), "smSelect", &format!("({st}.step ? {br}.selectedSeq : -1)"), "timeline"),
            m("div").class("mc-legend").kids(vec![
                m("span").class("mc-kv-key").text(&format!("'Actual prompt ' + {br}.actualPrompt")),
                m("span").class("mc-kv-key").text(&format!("'Output ' + {br}.actualOutput")),
                m("span").class("mc-kv-key").text(&format!("'Cache ' + {br}.actualCache")),
            ]),
        ]),
        m("div").class("mc-card").bind("class", &metrics_shared::collapsed(st, "browser")).kids(vec![
            m("div").class("mc-card-head").kids(vec![
                m("div").class("mc-card-titles").on("click", &metrics_shared::toggle(st, "browser")).kids(vec![
                    m("span").class("mc-card-title").kids(vec![Node::icon("cube"), m("span").child(lit("Context Browser"))]),
                    m("span").class("mc-card-sub").text(&format!("{br}.selectedLabel + ' · ' + ({br}.items || []).length + ' items'")),
                ]),
                m("div").class("sm-cats").kids(vec![m("button")
                    .attr("type", "button")
                    .bind("class", &format!("'mc-pill mc-c' + (c.slot || 0) + ({st}.smCategory === c.key ? ' is-on' : '')"))
                    .for_each(&format!("c in ({br}.categories || [])"))
                    .key("c.key")
                    .bind("title", "c.label + ' · ' + c.tokensDisplay + ' tokens — click to filter'")
                    .bind("aria-pressed", &format!("({st}.smCategory === c.key ? 'true' : 'false')"))
                    .on("click", &format!("{st}.smCat(c.key)"))
                    .text("c.label + ' ' + c.countDisplay")]),
            ]),
            m("div").class("sm-items").kids(vec![
                m("details")
                    .class("sm-item")
                    .for_each(&format!("it in (({br}.items || []).filter(it => !{st}.smCategory || it.category === {st}.smCategory))"))
                    .key("it.key")
                    .kids(vec![
                        m("summary").kids(vec![
                            m("span").bind("class", "('mc-swatch mc-c' + (it.slot || 0))"),
                            m("span").class("sm-item-label").text("it.label"),
                            m("span").class("sm-item-tok").text("it.tokensDisplay + ' · ' + it.catLabel"),
                        ]),
                        m("div").class("sm-item-body").kids(vec![
                            m("div").class("mc-kv").kids(vec![
                                m("span").class("mc-kv-key").child(lit("Kind")),
                                m("span").class("mc-kv-val is-mono").text("it.kind + (it.toolName ? ' · ' + it.toolName : '')"),
                                m("span").class("mc-kv-key").child(lit("At")),
                                m("span").class("mc-kv-val").text("it.atLabel"),
                            ]),
                            m("pre").class("mc-pre").text("it.preview"),
                        ]),
                    ]),
                m("p").class("mc-empty").show(&format!("({br}.items || []).length === 0")).child(lit("No context items recorded.")),
            ]),
        ]),
        m("div").class("mc-two").kids(vec![
            m("div").class("mc-card").bind("class", &metrics_shared::collapsed(st, "events")).kids(vec![
                m("div").class("mc-card-head").child(m("div").class("mc-card-titles").on("click", &metrics_shared::toggle(st, "events")).kids(vec![
                    m("span").class("mc-card-title").kids(vec![Node::icon("list-bullets"), m("span").child(lit("Context Events"))]),
                    m("span").class("mc-card-sub").text(&format!("({v}.events || []).length + ' events'")),
                ])),
                m("div").class("sm-events").kids(vec![
                    m("div")
                        .class("sm-event")
                        .for_each(&format!("e in ({v}.events || [])"))
                        .key("e.seq")
                        .kids(vec![
                            m("span").class("sm-event-kind").text("e.label"),
                            m("span").class("sm-event-main").bind("title", "e.detail").text("e.detail"),
                            m("span").class("sm-event-when").text("e.atLabel"),
                        ]),
                    m("p").class("mc-empty").show(&format!("({v}.events || []).length === 0")).child(lit("No context events recorded.")),
                ]),
            ]),
            m("div").class("mc-card").bind("class", &metrics_shared::collapsed(st, "info")).kids(vec![
                m("div").class("mc-card-head").child(m("div").class("mc-card-titles").on("click", &metrics_shared::toggle(st, "info")).kids(vec![
                    m("span").class("mc-card-title").kids(vec![Node::icon("info"), m("span").child(lit("Session Info"))]),
                    m("span").class("mc-card-sub").text(&format!("{s}.participants + ' participants'")),
                ])),
                m("div").class("mc-kv").kids(vec![m("div")
                    .class("mc-kv-row")
                    .for_each(&format!("r in ({v}.info || [])"))
                    .key("r.label")
                    .bind("class", "r.mono ? 'mc-kv-val is-mono' : 'mc-kv-val'")
                    .attr("style", "display:contents")
                    .kids(vec![
                        m("span").class("mc-kv-key").text("r.label"),
                        m("span").bind("class", "r.mono ? 'mc-kv-val is-mono' : 'mc-kv-val'").text("r.value"),
                    ])]),
            ]),
        ]),
        m("div").class("gm-tallies").kids(vec![
            metrics_tally::card(st, "tally-commands", &format!("{v}.tallies.commands")),
            metrics_tally::card(st, "tally-skills", &format!("{v}.tallies.skills")),
            metrics_tally::card(st, "tally-files", &format!("{v}.tallies.files")),
        ]),
    ])]
}

pub fn demo() -> Node {
    m("div").class("sm-demo mc-page").kids(parts(samples::EXPR, "$store.samples.sessionMetricsSample"))
}

pub fn register() {
    css::inject("session-metrics-page", CSS);
    let mut d = Def::new().named("store sessionMetrics");
    d.str("id", "")
        .str("step", "")
        .str("smCategory", "")
        .val("hoverSeg", &js::obj().into())
        .val("hoverStack", &js::obj().into())
        .val("mcCollapsed", &js::obj().into())
        .val("view", &js::obj().into())
        .method("smLoad", load)
        .method("smOpen", sm_open)
        .method("smSelect", sm_select)
        .method("smCat", sm_cat)
        .method("smReset", sm_reset)
        .method("smOpenChat", sm_open_chat)
        .method("mcHoverSeg", mc_hover_seg)
        .method("mcHoverStack", mc_hover_stack)
        .method("mcToggle", mc_toggle);
    mjs::store(STORE, &d.finish());
}
