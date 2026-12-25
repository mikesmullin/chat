use rustex1_kit::h::{lit, m, Node};

use crate::components::{blueprint_graph, blueprint_inspector, reltime, session_state};
use crate::css;

pub const CSS: &str = r#"
:is(#sb, #home) .bp-page {
  position: relative; flex: 1 1 auto; min-height: 0; height: 100%;
  display: flex;
}
:is(#sb, #home) .bp-slot { flex: 1 1 auto; min-width: 0; min-height: 0; display: flex; }
:is(#sb, #home) .bp-run-head { position: absolute; top: 10px; left: 10px; z-index: 6; display: flex; align-items: center; gap: 8px; max-width: calc(54% - 30px); }
:is(#sb, #home) .bp-run-label { display: inline-flex; align-items: center; gap: 8px; min-width: 0; max-width: 100%; padding: 5px 9px; border: 1px solid var(--border); border-radius: 8px; background: var(--panel); color: var(--gray); }
:is(#sb, #home) .bp-run-cycle-icon { flex: none; font-size: 13px; line-height: 1; color: var(--gray-dim); }
:is(#sb, #home) .bp-run-id { flex: none; font-family: var(--mono, ui-monospace, monospace); font-size: 10.5px; color: var(--gray-dim); }
:is(#sb, #home) .bp-run-prompt { flex: 0 1 auto; min-width: 0; max-width: 320px; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; font-size: 13px; color: var(--gray); }
:is(#sb, #home) .bp-run-state-chip { flex: none; display: inline-flex; align-items: center; gap: 4px; font-size: 10.5px; padding: 1px 6px; border-radius: 6px; border: 1px solid var(--border); color: var(--gray); }
:is(#sb, #home) .bp-run-reltime { flex: none; font-size: 10.5px; color: var(--gray-dim); }
:is(#sb, #home) .bp-metrics-link {
  flex: none; display: inline-flex; align-items: center; gap: 5px;
  border: 1px solid var(--border); border-radius: 8px; padding: 4px 8px;
  background: var(--panel); color: var(--muted); font: inherit; font-size: 12px; cursor: pointer;
}
:is(#sb, #home) .bp-metrics-link:hover { color: var(--text); border-color: var(--accent); }
:is(#sb, #home) .bp-stop-btn {
  flex: none; display: inline-flex; align-items: center; gap: 5px;
  border: 1px solid color-mix(in srgb, var(--danger, #d9534f) 45%, var(--border)); border-radius: 8px;
  padding: 4px 8px; background: var(--panel); color: var(--danger, #d9534f);
  font: inherit; font-size: 12px; cursor: pointer;
}
:is(#sb, #home) .bp-stop-btn:hover { background: color-mix(in srgb, var(--danger, #d9534f) 12%, var(--panel)); }
:is(#sb, #home) .bp-run-spin { width: 12px; height: 12px; border: 2px solid var(--border); border-top-color: var(--accent); border-radius: 50%; animation: bp-run-spin 1s linear infinite; }
@keyframes bp-run-spin { to { transform: rotate(360deg); } }
:is(#sb, #home) .bp-panel {
  position: absolute; top: 10px; right: 10px; z-index: 6;
  display: flex; flex-direction: column; gap: 10px;
  width: fit-content;
  max-width: min(380px, 46%);
  max-height: calc(100% - 20px);
  padding: 12px;
  overflow: hidden;
  border: 1px solid var(--border); border-radius: 14px;
  background: var(--panel);
  box-shadow: 0 18px 48px rgba(0, 0, 0, .45);
}
:is(#sb, #home) .bp-page-demo { width: 100%; min-width: min(100%, 720px); height: 520px; display: flex; }
"#;

/// The Blueprint page: a full-height graph with the inspector floating over it
/// on the right. Both halves are their own brick; this only places them.
pub fn parts(st: &str, field: &str) -> Vec<Node> {
    let run = format!("{st}.blueprint");
    let _ = &run;
    vec![m("div").class("bp-page").kids(vec![
        m("div").class("bp-run-head").init(&format!("{st}.loadRunBlueprint()")).kids(vec![
            m("span").class("bp-run-label").show(&format!("{st}.blueprint.run")).kids(vec![
                m("i").class("ph ph-fan bp-run-cycle-icon"),
                m("span").class("bp-run-id").text(&format!("{st}.blueprintRun")),
                m("span")
                    .class("bp-run-prompt")
                    .text(&format!("({st}.blueprint.run.request || {st}.blueprint.run.title)")),
                m("span").class("bp-run-state-chip").kids(vec![
                    Node::host(session_state::NAME, &[])
                        .bind(
                            "tone",
                            &format!("(({st}.blueprint.run.state === 'running' || {st}.blueprint.run.state === 'queued' ? 'working' : {st}.blueprint.run.state === 'blocked' ? 'blocked' : ({st}.blueprint.run.state === 'failure' || {st}.blueprint.run.state === 'aborted' || {st}.blueprint.run.state === 'fail') ? 'error' : 'done'))"),
                        )
                        .bind("title", &format!("{st}.blueprint.run.state")),
                    m("span").text(&format!("({st}.blueprint.run.state + ({st}.blueprint.run.currentStage ? ' · ' + {st}.blueprint.run.currentStage : ''))")),
                ]),
                m("span").class("bp-run-reltime").child(
                    Node::host(reltime::NAME, &[])
                        .bind("at", &format!("{st}.blueprint.run.startedAt")),
                ),
            ]),
            m("button")
                .class("bp-metrics-link")
                .attr("type", "button")
                .attr("title", "Metrics for this cycle run")
                .show(&format!("{st}.blueprint.run"))
                .on("click", &format!("$store.scope.openCycleMetrics({st}.blueprint.run.runId)"))
                .kids(vec![Node::icon("chart-bar"), m("span").child(lit("Metrics"))]),
            m("button")
                .class("bp-stop-btn")
                .attr("type", "button")
                .attr("title", "Stop this cycle and abort its running sessions")
                .show(&format!("{st}.blueprint.run && {st}.blueprint.run.live && {st}.blueprint.run.state !== 'stopping'"))
                .on("click", &format!("{st}.stopCycle({st}.blueprint.run.runId)"))
                .kids(vec![Node::icon("stop"), m("span").child(lit("Stop"))]),
        ]),
        m("div")
            .class("bp-slot")
            .kids(blueprint_graph::parts(st, field)),
        m("div")
            .class("bp-panel")
            .kids(blueprint_inspector::parts(st, field)),
    ])]
}

#[allow(dead_code)]
pub fn demo() -> Node {
    m("div")
        .class("bp-page-demo")
        .kids(parts(crate::components::samples::EXPR, "blueprintSample"))
}

pub fn register() {
    css::inject("blueprint-page", CSS);
}
