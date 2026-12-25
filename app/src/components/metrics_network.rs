use rustex1_kit::h::{m, Node};

use crate::components::metrics_shared;
use crate::css;

pub const CSS: &str = r#"
:is(#sb, #home) .mn-wrap { display: flex; flex-direction: column; gap: 10px; min-width: 0; }
:is(#sb, #home) .mn-nodes { display: grid; grid-template-columns: repeat(auto-fill, minmax(195px, 1fr)); gap: 8px; }
:is(#sb, #home) .mn-node {
  display: flex; flex-direction: column; gap: 5px; min-width: 0; padding: 9px 10px;
  border: 1px solid var(--border); border-radius: 10px; background: var(--panel-2);
  text-align: left; cursor: pointer; color: inherit; font: inherit;
}
:is(#sb, #home) .mn-node:hover { border-color: var(--accent); }
:is(#sb, #home) .mn-node.is-on { border-color: var(--accent); background: color-mix(in srgb, var(--accent) 10%, var(--panel-2)); }
:is(#sb, #home) .mn-node-head { display: flex; align-items: center; gap: 6px; min-width: 0; }
:is(#sb, #home) .mn-node-name { flex: 1 1 auto; min-width: 0; font-size: 12.5px; font-weight: 650; color: var(--text); overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
:is(#sb, #home) .mn-node-role { font-size: 10.5px; color: var(--gray-dim); overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
:is(#sb, #home) .mn-pill { flex: 0 0 auto; padding: 1px 6px; border: 1px solid var(--border); border-radius: 999px; font-size: 9.5px; color: var(--gray-dim); }
:is(#sb, #home) .mn-pill.t-ok { color: var(--ok); border-color: color-mix(in srgb, var(--ok) 50%, transparent); }
:is(#sb, #home) .mn-pill.t-busy { color: var(--warn); border-color: color-mix(in srgb, var(--warn) 50%, transparent); }
:is(#sb, #home) .mn-pill.t-err { color: var(--err); border-color: color-mix(in srgb, var(--err) 50%, transparent); }
:is(#sb, #home) .mn-node-stats { display: flex; flex-wrap: wrap; gap: 4px 8px; font-size: 10.5px; color: var(--muted); font-variant-numeric: tabular-nums; }
:is(#sb, #home) .mn-edges { display: flex; flex-direction: column; gap: 4px; }
:is(#sb, #home) .mn-edge { display: flex; align-items: center; gap: 7px; min-width: 0; padding: 5px 7px; border: 1px solid color-mix(in srgb, var(--border) 65%, transparent); border-radius: 8px; background: color-mix(in srgb, var(--bg) 35%, var(--panel)); font-size: 11.5px; color: var(--muted); }
:is(#sb, #home) .mn-edge-status { flex: none; font-size: 14px; line-height: 1; }
:is(#sb, #home) .mn-edge-status.ok { color: var(--ok); }
:is(#sb, #home) .mn-edge-status.error { color: var(--err); }
:is(#sb, #home) .mn-edge-main { flex: 1 1 auto; min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
:is(#sb, #home) .mn-edge-when { flex: none; color: var(--gray-dim); font-size: 10px; }
:is(#sb, #home) .mn-edge-detail { color: var(--gray-dim); font-size: 10.5px; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
"#;

#[allow(dead_code)]
fn tone_class(tone: &str) -> &'static str {
    match tone {
        "done" => "t-ok",
        "working" => "t-busy",
        "error" => "t-err",
        _ => "t-idle",
    }
}

pub fn parts(st: &str, v: &str) -> Vec<Node> {
    let selected = format!("{st}.selectedAgent");
    vec![
        m("div").class("mc-card").bind("class", &metrics_shared::collapsed(st, "network")).kids(vec![
            m("div").class("mc-card-head").child(m("div").class("mc-card-titles").on("click", &metrics_shared::toggle(st, "network")).kids(vec![
                m("span").class("mc-card-title").kids(vec![Node::icon("graph"), m("span").child(rustex1_kit::h::lit("Workers"))]),
                m("span").class("mc-card-sub").text(&format!("'Live context of this worker and its stages · ' + ({v}.agents || []).length + ' agents'")),
            ])),
            m("div").class("mn-wrap").child(m("div").class("mn-nodes").kids(vec![m("button")
                .attr("type", "button")
                .bind("class", &format!("('mn-node' + ({selected} === a.id ? ' is-on' : ''))"))
                .for_each(&format!("a in ({v}.agents || [])"))
                .key("a.id")
                .on("click", &format!("{st}.cmSelect(a.id)"))
                .kids(vec![
                    m("span").class("mn-node-head").kids(vec![
                        Node::icon("robot"),
                        m("span").class("mn-node-name").text("a.name"),
                        m("span").bind("class", "('mn-pill ' + (a.stateTone === 'done' ? 't-ok' : a.stateTone === 'working' ? 't-busy' : a.stateTone === 'error' ? 't-err' : 't-idle'))").text("a.state"),
                    ]),
                    m("span").class("mn-node-role").text("(a.role || '') + ' · ' + (a.stageTitle || a.stage || '')"),
                    m("span").class("mn-node-stats").kids(vec![
                        m("span").text("(a.tokensDisplay || '0') + ' tok'"),
                        m("span").text("(a.costDisplay || '$0')"),
                        m("span").text("(a.stepsDisplay || '0') + ' steps'"),
                        m("span").text("(a.activeDisplay || '')"),
                    ]),
                ])])),
        ]),
        m("div").class("mc-card").bind("class", &metrics_shared::collapsed(st, "collab")).kids(vec![
            m("div").class("mc-card-head").child(m("div").class("mc-card-titles").on("click", &metrics_shared::toggle(st, "collab")).kids(vec![
                m("span").class("mc-card-title").kids(vec![Node::icon("users-three"), m("span").child(rustex1_kit::h::lit("Stage Progression"))]),
                m("span").class("mc-card-sub").text(&format!("({v}.interactions || []).length + ' records'")),
            ])),
            m("div").class("mn-edges").kids(vec![
                m("div")
                    .class("mn-edge")
                    .for_each(&format!("e in ({v}.interactions || [])"))
                    .key("e.key")
                    .kids(vec![
                        m("i")
                            .class("ph mn-edge-status")
                            .bind("class", "('ph mn-edge-status ' + (e.status === 'error' ? 'ph-x-circle error' : 'ph-check-circle ok'))")
                            .bind("title", "e.resultMessage || e.detail || ''"),
                        m("span").class("mn-edge-main").bind("title", "e.detail").text("e.label || ((e.fromName || '') + ' → ' + (e.toName || ''))"),
                        m("span").class("mn-edge-when").text("e.elapsedDisplay || e.atLabel"),
                    ]),
                m("p").class("mc-empty").show(&format!("({v}.interactions || []).length === 0")).child(rustex1_kit::h::lit("No cross-agent interactions recorded.")),
            ]),
        ]),
    ]
}

#[allow(dead_code)]
pub fn demo() -> Node {
    m("div").class("mn-wrap").kids(parts("$store.samples", "$store.samples.cycleMetricsSample"))
}

pub fn register() {
    css::inject("metrics-network", CSS);
}
