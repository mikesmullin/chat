use wasm_bindgen::JsValue;

use rustex1_kit::h::{lit, m, Node};
use rustex1_kit::mjs::Def;
use rustex1_kit::{js, mjs};

use crate::api;
use crate::components::{metrics_network, metrics_shared, metrics_timeline, page, samples};
use crate::css;

pub const STORE: &str = "cycleMetrics";
pub const EXPR: &str = "$store.cycleMetrics";

pub const CSS: &str = r#"
:is(#sb, #home) .cm-summary-head { display: flex; align-items: center; gap: 8px; flex-wrap: wrap; }
:is(#sb, #home) .cm-stats { display: grid; grid-template-columns: repeat(3, minmax(0, 1fr)); gap: 8px; align-content: start; min-width: 0; }
:is(#sb, #home) .cm-cols { display: flex; align-items: flex-start; gap: 12px; width: 100%; min-width: 0; }
:is(#sb, #home) .cm-col { flex: 1 1 0%; min-width: 0; display: flex; flex-direction: column; gap: 12px; }
@media (max-width: 980px) {
  :is(#sb, #home) .cm-cols { flex-direction: column; align-items: stretch; }
  :is(#sb, #home) .cm-col { width: 100%; }
}
:is(#sb, #home) .cm-run-title { font-size: 15px; font-weight: 700; color: var(--text); }
:is(#sb, #home) .cm-run-sub { font-size: 11.5px; color: var(--gray-dim); }
:is(#sb, #home) .cm-pill { display: inline-flex; align-items: center; gap: 4px; padding: 2px 8px; border-radius: 999px; border: 1px solid var(--border); font-size: 10.5px; color: var(--muted); }
:is(#sb, #home) .cm-pill.t-ok { color: var(--ok); border-color: color-mix(in srgb, var(--ok) 50%, transparent); }
:is(#sb, #home) .cm-pill.t-busy { color: var(--warn); border-color: color-mix(in srgb, var(--warn) 50%, transparent); }
:is(#sb, #home) .cm-pill.t-err { color: var(--err); border-color: color-mix(in srgb, var(--err) 50%, transparent); }
:is(#sb, #home) .cm-pill.t-idle { color: var(--gray-dim); }
:is(#sb, #home) .cm-work { display: flex; flex-direction: column; gap: 4px; }
:is(#sb, #home) .cm-work-row {
  display: flex; align-items: center; gap: 8px; padding: 6px 8px; border: 1px solid color-mix(in srgb, var(--border) 65%, transparent);
  border-radius: 9px; background: color-mix(in srgb, var(--bg) 35%, var(--panel)); font-size: 12px; color: var(--muted);
  text-align: left; cursor: pointer; width: 100%; font-family: inherit;
}
:is(#sb, #home) .cm-work-row:hover { border-color: var(--accent); }
:is(#sb, #home) .cm-work-main { flex: 1 1 auto; min-width: 0; display: flex; flex-direction: column; gap: 1px; }
:is(#sb, #home) .cm-work-title { color: var(--text); font-weight: 600; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
:is(#sb, #home) .cm-work-sub { font-size: 10.5px; color: var(--gray-dim); overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
:is(#sb, #home) .cm-work-meta { flex: 0 0 auto; font-size: 10.5px; color: var(--gray-dim); white-space: nowrap; }
:is(#sb, #home) .cm-notes { display: flex; flex-direction: column; gap: 4px; margin-top: 4px; }
:is(#sb, #home) .cm-note-row { padding: 5px 8px; border-left: 2px solid var(--accent); background: color-mix(in srgb, var(--accent) 6%, transparent); border-radius: 0 7px 7px 0; font-size: 11.5px; color: var(--muted); }
:is(#sb, #home) .cm-notes-title { font-size: 11px; color: var(--gray-dim); text-transform: uppercase; letter-spacing: .04em; }
:is(#sb, #home) .cm-events { display: flex; flex-direction: column; gap: 3px; max-height: 320px; overflow-y: auto; }
:is(#sb, #home) .cm-event { display: flex; align-items: baseline; gap: 7px; font-size: 11.5px; color: var(--muted); padding: 3px 0; border-bottom: 1px solid color-mix(in srgb, var(--border) 45%, transparent); }
:is(#sb, #home) .cm-event-stage { flex: 0 0 auto; font-family: var(--mono); font-size: 10px; color: var(--accent); }
:is(#sb, #home) .cm-event-main { flex: 1 1 auto; min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
:is(#sb, #home) .cm-event-when { flex: 0 0 auto; color: var(--gray-dim); font-size: 10px; }
:is(#sb, #home) .cm-demo { width: 100%; max-width: 1000px; }
"#;

#[allow(dead_code)]
fn enc(v: &str) -> String {
    js_sys::encode_uri_component(v).as_string().unwrap_or_default()
}

fn load_for(team: &str, slug: &str, id: &str) {
    let s = mjs::store_ref(STORE);
    js::set_str(&s, "team", team);
    js::set_str(&s, "slug", slug);
    js::set_str(&s, "id", id);
    let want = id.to_string();
    api::metrics_cycle(team, slug, id, move |v| {
        let s = mjs::store_ref(STORE);
        if js::get_str(&s, "id") != want {
            return;
        }
        js::set(&s, "view", &v);
        if js::get_str(&s, "selectedAgent").is_empty() {
            js::set_str(&s, "selectedAgent", &js::get_str(&v, "selectedAgent"));
        }
        mjs::redraw();
    });
}

#[allow(dead_code)]
pub fn open(team: &str, slug: &str, id: &str) {
    let s = mjs::store_ref(STORE);
    let same = js::get_str(&s, "id") == id;
    if !same {
        js::set_str(&s, "selectedAgent", "");
    }
    load_for(team, slug, id);
}

fn load(_this: JsValue, _args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    let team = js::get_str(&s, "team");
    let slug = js::get_str(&s, "slug");
    let id = js::get_str(&s, "id");
    if !id.is_empty() {
        load_for(&team, &slug, &id);
    }
    JsValue::UNDEFINED
}

fn cm_open(_this: JsValue, args: js_sys::Array) -> JsValue {
    let team = js::arg_str(&args, 0);
    let slug = js::arg_str(&args, 1);
    let id = js::arg_str(&args, 2);
    if !id.is_empty() {
        let s = mjs::store_ref(STORE);
        js::set_str(&s, "id", &id);
        load_for(&team, &slug, &id);
    }
    JsValue::UNDEFINED
}

fn cm_select(_this: JsValue, args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    let v = js::arg(&args, 0);
    let id = if v.as_string().is_some() {
        v.as_string().unwrap_or_default()
    } else {
        js::get_str(&v, "id")
    };
    js::set_str(&s, "selectedAgent", &id);
    mjs::redraw();
    JsValue::UNDEFINED
}

fn cm_open_session(_this: JsValue, args: js_sys::Array) -> JsValue {
    let id = js::arg_str(&args, 0);
    if id.is_empty() {
        return JsValue::UNDEFINED;
    }
    js::call(&mjs::store_ref("live"), "openSession", &[JsValue::from_str(&id)]);
    JsValue::UNDEFINED
}

fn cm_open_cycle(_this: JsValue, args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    let team = js::get_str(&s, "team");
    let slug = js::get_str(&s, "slug");
    let raw = js::arg(&args, 0);
    let id = raw
        .as_string()
        .or_else(|| raw.as_f64().map(|n| format!("{}", n as i64)))
        .unwrap_or_default();
    if id.is_empty() {
        return JsValue::UNDEFINED;
    }
    if let Some(path) = crate::components::scope::factory_path("cycles", &id) {
        let _ = (team, slug);
        mjs::router_set(&path);
        crate::components::scope::apply_uri(&path, true);
        mjs::redraw();
    }
    JsValue::UNDEFINED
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
    let sum = format!("{v}.summary");
    let selected_expr = format!("({st}.selectedAgent || {v}.selectedAgent)");
    let mut net_nodes = metrics_network::parts(st, v);
    let workers_node = net_nodes.remove(0);
    let stage_node = net_nodes.remove(0);
    vec![m("div").class("mc-page").init(&format!("{st}.cmLoad()")).kids(vec![
        page::title("Cycle Metrics", "fan").kids(vec![
            m("button")
                .class("mc-btn")
                .attr("type", "button")
                .on("click", &format!("{st}.cmOpenCycle({sum}.runId)"))
                .kids(vec![Node::icon("arrow-left"), m("span").child(lit("Cycle"))]),
            m("button")
                .class("mc-btn")
                .attr("type", "button")
                .attr("title", "Refresh metrics")
                .on("click", &format!("{st}.cmLoad()"))
                .child(Node::icon("arrows-clockwise")),
        ]),
        m("p").class("mc-note").show(&format!("{v}.note")).text(&format!("{v}.note")),
        m("div").class("cm-summary-head").kids(vec![
            Node::icon("fan"),
            m("span").class("cm-run-title").text(&format!("{sum}.name + ' #' + {sum}.number + ' · ' + {sum}.title")),
            m("span").bind("class", &format!("('cm-pill ' + ({sum}.stateTone === 'done' ? 't-ok' : {sum}.stateTone === 'working' ? 't-busy' : {sum}.stateTone === 'error' ? 't-err' : 't-idle'))")).text(&format!("{sum}.state")),
            m("span").class("cm-run-sub").text(&format!("'elapsed ' + {sum}.elapsedDisplay + ' · ' + {sum}.triggerSource + ' · ' + {sum}.createdBy")),
        ]),
        m("div").class("cm-pill").show(&format!("{sum}.error")).text(&format!("{sum}.error")),
        m("div").class("cm-cols").kids(vec![
            m("div").class("cm-col").kids(vec![
                m("div").class("cm-stats").kids(vec![
                    kpi("Agents", &format!("{sum}.agents"), &format!("{sum}.runningAgents + ' running'")),
                    kpi("Work Items", &format!("{sum}.workDone + ' / ' + {sum}.workTotal"), &format!("{sum}.workRunning + ' running · ' + {sum}.workPending + ' pending'")),
                    kpi("Interactions", &format!("{sum}.interactions"), &format!("{sum}.messages + ' notifications'")),
                    kpi("Tokens", &format!("{sum}.tokensDisplay"), &format!("{sum}.costDisplay")),
                    kpi("Active Time", &format!("{sum}.activeDisplay"), &format!("'coordinator ' + ({sum}.coordinatorTokens || '—')")),
                    kpi("Stages", &format!("{sum}.stages"), &format!("{sum}.tasks + ' tasks'")),
                ]),
                stage_node,
                m("div").class("mc-card").bind("class", &metrics_shared::collapsed(st, "work")).kids(vec![
                    m("div").class("mc-card-head").child(m("div").class("mc-card-titles").on("click", &metrics_shared::toggle(st, "work")).kids(vec![
                        m("span").class("mc-card-title").kids(vec![Node::icon("list-checks"), m("span").child(lit("Teamwork Tasks"))]),
                        m("span").class("mc-card-sub").text(&format!("{sum}.workDone + ' / ' + {sum}.workTotal + ' work items'")),
                    ])),
                    m("div").class("cm-work").kids(vec![m("button")
                        .attr("type", "button")
                        .class("cm-work-row")
                        .for_each(&format!("w in ({v}.workItems || [])"))
                        .key("w.key")
                        .on("click", &format!("{st}.cmOpenSession(w.sessionId)"))
                        .kids(vec![
                            m("span").bind("class", "('cm-pill ' + (w.stateTone === 'done' ? 't-ok' : w.stateTone === 'working' ? 't-busy' : w.stateTone === 'error' ? 't-err' : 't-idle'))").text("w.state"),
                            m("span").class("cm-work-main").kids(vec![
                                m("span").class("cm-work-title").text("w.title"),
                                m("span").class("cm-work-sub").text("(w.worker || 'worker') + ' · ' + (w.stage || '') + (w.prompt ? ' · ' + w.prompt : '')"),
                            ]),
                            m("span").class("cm-work-meta").text("w.durationDisplay || w.startLabel || ''"),
                        ])]),
                    m("p").class("mc-empty").show(&format!("({v}.workItems || []).length === 0")).child(lit("No work items recorded.")),
                    m("div").class("cm-notes").show(&format!("({v}.notifications || []).length > 0")).kids(vec![
                        m("span").class("cm-notes-title").child(lit("Notifications")),
                        m("div")
                            .class("cm-note-row")
                            .for_each(&format!("n in ({v}.notifications || [])"))
                            .key("n.key")
                            .text("n.fromName + ' · ' + n.summary + ' — ' + n.detail"),
                    ]),
                ]),
            ]),
            m("div").class("cm-col").kids(vec![
                m("div").class("mc-card").bind("class", &metrics_shared::collapsed(st, "timeline")).kids(vec![
                    m("div").class("mc-card-head").child(m("div").class("mc-card-titles").on("click", &metrics_shared::toggle(st, "timeline")).kids(vec![
                        m("span").class("mc-card-title").kids(vec![Node::icon("chart-bar-horizontal"), m("span").child(lit("Cycle Timeline"))]),
                        m("span").class("mc-card-sub").text(&format!("'Context growth across ' + ({v}.agents || []).length + ' agents'")),
                        metrics_timeline::readout(st, &format!("{v}.timeline"), "cycle"),
                    ])),
                    metrics_timeline::chart(st, &format!("{v}.timeline"), "cmSelect", &selected_expr, "cycle"),
                ]),
                workers_node,
                m("div").class("mc-card").bind("class", &metrics_shared::collapsed(st, "info")).kids(vec![
                    m("div").class("mc-card-head").child(m("div").class("mc-card-titles").on("click", &metrics_shared::toggle(st, "info")).kids(vec![
                        m("span").class("mc-card-title").kids(vec![Node::icon("info"), m("span").child(lit("Cycle Info"))]),
                        m("span").class("mc-card-sub").text(&format!("{sum}.name")),
                    ])),
                    m("div").class("mc-kv").kids(vec![m("div")
                        .attr("style", "display:contents")
                        .for_each(&format!("r in ({v}.info || [])"))
                        .key("r.label")
                        .kids(vec![
                            m("span").class("mc-kv-key").text("r.label"),
                            m("span").bind("class", "r.mono ? 'mc-kv-val is-mono' : 'mc-kv-val'").bind("title", "r.value").text("r.value"),
                        ])]),
                ]),
                        m("div").class("mc-card").bind("class", &metrics_shared::collapsed(st, "events")).kids(vec![
                            m("div").class("mc-card-head").child(m("div").class("mc-card-titles").on("click", &metrics_shared::toggle(st, "events")).kids(vec![
                                m("span").class("mc-card-title").kids(vec![Node::icon("list-bullets"), m("span").child(lit("Event Inspection"))]),
                                m("span").class("mc-card-sub").text(&format!("({v}.events || []).length + ' journal records'")),
                            ])),
                            m("div").class("cm-events").kids(vec![
                                m("div")
                                    .class("cm-event")
                                    .for_each(&format!("e in ({v}.events || [])"))
                                    .key("e.key")
                                    .kids(vec![
                                        m("span").class("cm-event-stage").text("e.stage || 'run'"),
                                        m("span").class("cm-event-main").bind("title", "e.message").text("'[' + e.label + '] ' + e.message"),
                                        m("span").class("cm-event-when").text("e.atLabel"),
                                    ]),
                                m("p").class("mc-empty").show(&format!("({v}.events || []).length === 0")).child(lit("No journal records.")),
                            ]),
                        ])            ]),
        ]),
    ])]
}

pub fn demo() -> Node {
    m("div").class("cm-demo mc-page").kids(parts(samples::EXPR, "$store.samples.cycleMetricsSample"))
}

pub fn register() {
    css::inject("cycle-metrics-page", CSS);
    let mut d = Def::new().named("store cycleMetrics");
    d.str("team", "")
        .str("slug", "")
        .str("id", "")
        .str("selectedAgent", "")
        .val("mcCollapsed", &js::obj().into())
        .val("view", &js::obj().into())
        .method("cmLoad", load)
        .method("cmOpen", cm_open)
        .method("cmSelect", cm_select)
        .method("cmOpenSession", cm_open_session)
        .method("cmOpenCycle", cm_open_cycle)
        .method("mcHoverStack", mc_hover_stack)
        .method("mcToggle", mc_toggle);
    mjs::store(STORE, &d.finish());
}
