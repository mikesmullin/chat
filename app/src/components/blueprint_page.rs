use rustex1_kit::h::{m, Node};

use crate::components::{blueprint_graph, blueprint_inspector};
use crate::css;

pub const CSS: &str = r#"
:is(#sb, #home) .bp-page {
  position: relative; flex: 1 1 auto; min-height: 0; height: 100%;
  display: flex;
}
:is(#sb, #home) .bp-slot { flex: 1 1 auto; min-width: 0; min-height: 0; display: flex; }
:is(#sb, #home) .bp-run-head { position: absolute; top: 10px; left: 10px; z-index: 6; display: flex; align-items: center; gap: 8px; max-width: calc(54% - 30px); }
:is(#sb, #home) .bp-run-label { display: inline-flex; align-items: center; gap: 6px; min-width: 0; padding: 5px 9px; border: 1px solid var(--border); border-radius: 8px; background: var(--panel); color: var(--gray); }
:is(#sb, #home) .bp-run-label span { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
:is(#sb, #home) .bp-run-state { flex: none; font-size: 16px; color: var(--gray-dim); }
:is(#sb, #home) .bp-run-state.rs-running, :is(#sb, #home) .bp-run-state.rs-queued, :is(#sb, #home) .bp-run-state.rs-posting { color: var(--accent); }
:is(#sb, #home) .bp-run-state.rs-blocked { color: #d9a441; }
:is(#sb, #home) .bp-run-state.rs-failure, :is(#sb, #home) .bp-run-state.rs-fail, :is(#sb, #home) .bp-run-state.rs-aborted { color: #d9534f; }
:is(#sb, #home) .bp-run-state.rs-success { color: #3fb950; }
:is(#sb, #home) .bp-run-session { flex: none; color: var(--gray-dim); display: inline-flex; align-items: center; }
:is(#sb, #home) .bp-run-session:hover { color: var(--accent); }
:is(#sb, #home) .bp-run-spin { width: 12px; height: 12px; border: 2px solid var(--border); border-top-color: var(--accent); border-radius: 50%; animation: bp-run-spin 1s linear infinite; }
@keyframes bp-run-spin { to { transform: rotate(360deg); } }
:is(#sb, #home) .bp-panel {
  position: absolute; top: 10px; right: 10px; z-index: 6;
  display: flex; flex-direction: column; gap: 10px;
  width: min(380px, 46%);
  height: fit-content;
  max-height: calc(100% - 20px);
  padding: 12px;
  overflow-y: auto;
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
                m("i")
                    .class("bp-run-spin")
                    .iff(&format!("{st}.blueprint.run.live")),
                Node::icon("git-branch"),
                m("span").text(&format!("{st}.blueprint.run.title")),
                m("i").bind("class", &format!("'bp-run-state rs-' + {st}.blueprint.run.state + ({st}.blueprint.run.state === 'success' ? ' ph ph-check-circle' : ({st}.blueprint.run.state === 'failure' || {st}.blueprint.run.state === 'fail' || {st}.blueprint.run.state === 'aborted' ? ' ph ph-x-circle' : ({st}.blueprint.run.state === 'blocked' ? ' ph ph-pause-circle' : ' ph ph-circle-dashed')))"))
                    .bind("title", &format!("{st}.blueprint.run.state"))
                    .bind("aria-label", &format!("('Run state: ' + {st}.blueprint.run.state)")),
                m("a").class("bp-run-session").attr("title", "Open coordinator session").attr("aria-label", "Open coordinator session")
                    .attr("target", "_blank").attr("rel", "noopener noreferrer")
                    .show(&format!("{st}.blueprint.harnessUrl && {st}.blueprintRun"))
                    .bind("href", &format!("({st}.blueprint.harnessUrl + '/sessions/' + encodeURIComponent({st}.blueprintRun))"))
                    .child(Node::icon("arrow-square-out")),
            ]),
        ]),
        m("div")
            .class("bp-slot")
            .kids(blueprint_graph::parts(st, field)),
        m("div")
            .class("bp-panel")
            .kids(blueprint_inspector::parts(st, field)),
    ])]
}

pub fn demo() -> Node {
    m("div")
        .class("bp-page-demo")
        .kids(parts(crate::components::samples::EXPR, "blueprintSample"))
}

pub fn register() {
    css::inject("blueprint-page", CSS);
}
