// stage-timeline — the run's stage records as a vertical timeline (translated
// from the JS-era a-ui `components/stage-timeline.mjs`): rail dot + connector,
// stage name, fork group tag, state badge, duration, and compact chips for the
// sandbox id / agent session / artifact PRs.
use rustex1_kit::h::{m, Node};

use crate::components::{job_run_chip, jobs, samples, sandbox_dot, ui_duration};
use crate::css;

pub const CSS: &str = r#"
:is(#sb, #home) .stage-timeline { display: flex; flex-direction: column; }
:is(#sb, #home) .stage-row { display: flex; gap: 0; }
:is(#sb, #home) .stage-rail { display: flex; flex-direction: column; align-items: center; flex: 0 0 22px; }
:is(#sb, #home) .stage-dot {
  flex: 0 0 auto; width: 11px; height: 11px; border-radius: 50%;
  margin-top: 6px; border: 2px solid var(--line, var(--border)); background: var(--panel-2);
}
:is(#sb, #home) .stage-dot.d-success { border-color: var(--pastel-green, #a8e4b4); background: rgba(168, 228, 180, 0.35); }
:is(#sb, #home) .stage-dot.d-failure { border-color: var(--pastel-red, #f2adab); background: rgba(242, 173, 171, 0.35); }
:is(#sb, #home) .stage-dot.d-aborted { border-color: var(--pastel-red, #f2adab); background: transparent; }
:is(#sb, #home) .stage-dot.d-running { border-color: var(--accent); background: color-mix(in srgb, var(--accent) 30%, transparent); }
:is(#sb, #home) .stage-dot.d-provisioning { border-color: var(--accent-soft); background: color-mix(in srgb, var(--accent-soft) 30%, transparent); }
:is(#sb, #home) .stage-dot.d-blocked { border-color: var(--pastel-amber, #f5d8a6); background: rgba(245, 216, 166, 0.35); }
:is(#sb, #home) .stage-dot.d-posting { border-color: var(--pastel-violet, #c9bde0); background: rgba(201, 189, 224, 0.35); }
:is(#sb, #home) .stage-dot.d-stopping { border-color: var(--pastel-pink, #f0b8ce); background: rgba(240, 184, 206, 0.3); }
:is(#sb, #home) .stage-dot.d-skipped,
:is(#sb, #home) .stage-dot.d-pending { opacity: 0.5; }
:is(#sb, #home) .stage-link { flex: 1; width: 2px; min-height: 18px; background: var(--border); }
:is(#sb, #home) .stage-row:last-child .stage-link { background: transparent; }
:is(#sb, #home) .stage-main { flex: 1; min-width: 0; padding: 0 0 16px 12px; }
:is(#sb, #home) .stage-row:last-child .stage-main { padding-bottom: 2px; }
:is(#sb, #home) .stage-head { display: flex; align-items: center; gap: 9px; flex-wrap: wrap; }
:is(#sb, #home) .stage-name { font: 650 13px var(--mono); color: var(--text); }
:is(#sb, #home) .stage-branch { color: var(--gray-dim); font: 500 11px var(--mono); display: inline-flex; align-items: center; gap: 4px; }
:is(#sb, #home) .stage-dur { color: var(--gray-dim); font: 600 12px var(--mono); font-variant-numeric: tabular-nums; }
:is(#sb, #home) .stage-dur.live { color: var(--accent); }
:is(#sb, #home) .stage-dur .ui-duration { font-size: inherit; color: inherit; font-weight: inherit; }
:is(#sb, #home) .stage-chips { display: flex; flex-wrap: wrap; gap: 6px; margin-top: 6px; }
:is(#sb, #home) .stage-chips .pg-chip { font-size: 11px; }
:is(#sb, #home) .stage-error { margin: 6px 0 0; color: var(--pastel-red, #f2adab); font: 500 12px var(--mono); overflow-wrap: anywhere; }
:is(#sb, #home) .stage-branch-group { margin-left: 14px; }
:is(#sb, #home) .stage-fork-note { margin: 3px 0 0 0; color: var(--gray-dim); font-size: 11.5px; }
.stage-timeline-demo { width: min(640px, 100%); }
"#;

pub fn parts(st: &str, stages: &str) -> Vec<Node> {
    let rows = format!("{st}.stageRows({stages})");
    vec![m("div").class("stage-timeline").kids(vec![
        m("div")
            .class("stage-row")
            .for_each(&format!("s in {rows}"))
            .key("s.name")
            .bind("class", "(s.group ? 'stage-branch-group' : '')")
            .kids(vec![
                m("div").class("stage-rail").kids(vec![
                    m("span").class("stage-dot").bind("class", "s.dotCls"),
                    m("span").class("stage-link"),
                ]),
                m("div").class("stage-main").kids(vec![
                    m("div").class("stage-head").kids(vec![
                        m("span").class("stage-name").text("s.name"),
                        m("span")
                            .class("stage-branch")
                            .show("s.group")
                            .bind("title", "('parallel branch of fork ' + s.group)")
                            .kids(vec![
                                m("i").class("ph ph-tree-structure"),
                                m("span").text("s.group"),
                            ]),
                        Node::host(job_run_chip::NAME, &[]).bind("state", "s.state"),
                        m("span").class("stage-dur").show("!s.live").bind("class", "s.durCls").text("s.durText"),
                        m("span").class("stage-dur live").show("s.live").child(
                            ui_duration::live_short("s.startedMs"),
                        ),
                    ]),
                    m("div")
                        .class("stage-chips")
                        .show("s.sandboxId || s.sessionId || s.artifacts.length > 0")
                        .kids(vec![
                            m("button")
                                .class("pg-chip pg-chip-link")
                                .attr("type", "button")
                                .show("s.sandboxId")
                                .bind("title", "('sandbox ' + s.sandboxId + ' — ' + $store.jobs.sandboxState(s.sandboxId))")
                                .on("click", "$event.stopPropagation(); $store.jobs.openSandboxFromRun(s.sandboxId)")
                                .kids(vec![
                                    sandbox_dot::mount("s.sandboxId"),
                                    Node::icon("cube"),
                                    m("span").text("s.sandboxId"),
                                ]),
                            m("span")
                                .class("pg-chip")
                                .show("s.sessionId")
                                .attr("title", "agent session ref")
                                .kids(vec![m("i").class("ph ph-cpu"), m("span").text("chatShortSession(s.sessionId)")]),
                            m("span")
                                .class("pg-chip pg-chip-link")
                                .for_each("a in s.artifacts")
                                .key("a.label")
                                .bind("title", "('open PR ' + a.label)")
                                .on(
                                    "click",
                                    "$event.stopPropagation(); $store.vcs.openPr(a.repo, '' + a.number)",
                                )
                                .kids(vec![
                                    m("i").class("ph ph-git-pull-request"),
                                    m("span").text("a.label"),
                                ]),
                        ]),
                    m("p").class("stage-error").show("s.error").text("s.error"),
                ]),
            ]),
        m("p")
            .class("stage-fork-note")
            .show(&format!("{rows}.length === 0"))
            .child(rustex1_kit::h::lit("no stage records")),
    ])]
}

pub fn demo() -> Node {
    m("div").class("stage-timeline-demo").kids(parts(
        jobs::EXPR,
        &format!("{}.runSample.stages", samples::EXPR),
    ))
}

pub fn register() {
    css::inject("stage-timeline", CSS);
}
