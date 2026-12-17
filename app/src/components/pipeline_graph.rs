// pipeline-graph — the run's stages as a VERTICAL Jenkins-style branching
// timeline (translated from the JS-era a-ui `components/pipeline-graph.mjs`).
// Round tinted nodes with a state glyph + ring + soft halo, thin grey
// connectors (dashed where a stage has not been reached), start/end caps, and
// parallel-branch lanes fanning off the main rail. Click a node/row to
// filter the journal to that stage (click again clears).
use rustex1_kit::h::{m, Node};

use crate::components::{job_run_chip, jobs, sandbox_dot, ui_duration};
use crate::css;

pub const CSS: &str = r#"
:is(#sb, #home) .pg {
  --rail: 44px;
  --c: 22px;
  --nd: 24px;
  --R: 14px;
  --g: 14px;
  --pad: 12px;
  --line: #4d5a6e;
  --line-dim: #2a323d;
  --halo: rgba(255, 255, 255, 0.045);
  position: relative;
  overflow-x: auto;
  padding: 2px 0 0;
  scrollbar-width: thin;
  scrollbar-color: rgba(255, 255, 255, 0.16) transparent;
}
:is(#sb, #home) .pg::-webkit-scrollbar { height: 8px; }
:is(#sb, #home) .pg::-webkit-scrollbar-track,
:is(#sb, #home) .pg::-webkit-scrollbar-corner { background: transparent; }
:is(#sb, #home) .pg::-webkit-scrollbar-thumb { background: rgba(255, 255, 255, 0.16); border-radius: 9999px; border: 2px solid transparent; background-clip: content-box; }
:is(#sb, #home) .pg-pick { cursor: pointer; outline: none; }

:is(#sb, #home) .pg-row,
:is(#sb, #home) .pg-cap { position: relative; display: grid; grid-template-columns: var(--rail) minmax(0, 1fr); }
:is(#sb, #home) .pg-rail,
:is(#sb, #home) .pg-cap-rail { position: relative; }
:is(#sb, #home) .pg-rail::before,
:is(#sb, #home) .pg-rail::after,
:is(#sb, #home) .pg-cap-rail::before,
:is(#sb, #home) .pg-cap-rail::after {
  content: ''; position: absolute; left: calc(var(--c) - 1px); width: 2px;
  background: repeating-linear-gradient(to bottom, var(--line-dim) 0 4px, transparent 4px 8px);
}
:is(#sb, #home) .pg-rail::before { top: 0; height: 8px; }
:is(#sb, #home) .pg-rail::after { top: calc(8px + var(--nd)); bottom: 0; }
:is(#sb, #home) .pg-row.in-on .pg-rail::before,
:is(#sb, #home) .pg-row.out-on .pg-rail::after { background: var(--line); }

:is(#sb, #home) .pg-node {
  --rgb: 142, 148, 162;
  position: relative; flex: 0 0 auto;
  width: var(--nd); height: var(--nd); border-radius: 50%;
  display: grid; place-items: center;
  color: rgb(var(--rgb));
  background: linear-gradient(rgba(var(--rgb), 0.17), rgba(var(--rgb), 0.17)), var(--panel);
  box-shadow: inset 0 0 0 1.5px rgba(var(--rgb), 0.85), 0 0 0 5px var(--halo);
  transition: box-shadow 0.18s, background 0.18s;
}
:is(#sb, #home) .pg-node i { font-size: 12px; line-height: 1; }
:is(#sb, #home) .pg-row .pg-node { position: absolute; left: calc(var(--c) - var(--nd) / 2); top: 8px; }
:is(#sb, #home) .pg-node.st-success { --rgb: 168, 228, 180; }
:is(#sb, #home) .pg-node.st-failure { --rgb: 242, 173, 171; }
:is(#sb, #home) .pg-node.st-aborted { --rgb: 242, 173, 171; background: var(--panel); }
:is(#sb, #home) .pg-node.st-running { --rgb: 124, 126, 248; }
:is(#sb, #home) .pg-node.st-provisioning { --rgb: 169, 172, 207; }
:is(#sb, #home) .pg-node.st-blocked { --rgb: 245, 216, 166; }
:is(#sb, #home) .pg-node.st-posting { --rgb: 201, 189, 224; }
:is(#sb, #home) .pg-node.st-stopping { --rgb: 240, 184, 206; }
:is(#sb, #home) .pg-node.st-skipped { --rgb: 142, 148, 162; }
:is(#sb, #home) .pg-node.st-pending,
:is(#sb, #home) .pg-node.st-queued {
  --rgb: 142, 148, 162; background: var(--panel); box-shadow: none;
  border: 1.5px dashed rgba(var(--rgb), 0.45);
}
:is(#sb, #home) .pg-pick:hover .pg-node,
:is(#sb, #home) .pg-pick:focus-visible .pg-node { box-shadow: inset 0 0 0 1.5px rgba(var(--rgb), 1), 0 0 0 5px rgba(var(--rgb), 0.16); }
:is(#sb, #home) .pg-pick.picked .pg-node { box-shadow: inset 0 0 0 1.5px rgba(var(--rgb), 1), 0 0 0 4px rgba(124, 126, 248, 0.42); }

@keyframes pgPulse { from { box-shadow: 0 0 0 0 rgba(var(--rgb), 0.5); } to { box-shadow: 0 0 0 11px rgba(var(--rgb), 0); } }
@keyframes pgSpin { to { transform: rotate(360deg); } }
:is(#sb, #home) .pg-node.live::before {
  content: ''; position: absolute; inset: 0; border-radius: 50%;
  animation: pgPulse 1.8s ease-out infinite;
}
:is(#sb, #home) .pg-node.live:not(.hold)::after {
  content: ''; position: absolute; inset: -4px; border-radius: 50%;
  background: conic-gradient(from 0deg, transparent 0 40%, rgb(var(--rgb)) 100%);
  -webkit-mask: radial-gradient(farthest-side, transparent calc(100% - 2.5px), #000 calc(100% - 2px));
          mask: radial-gradient(farthest-side, transparent calc(100% - 2.5px), #000 calc(100% - 2px));
  animation: pgSpin 1.1s linear infinite;
}
:is(#sb, #home) .pg-node.live.hold::before { animation-duration: 2.6s; }

:is(#sb, #home) .pg-body { min-width: 0; padding: 8px 10px 8px 6px; border-radius: 8px; margin: 0 4px 0 0; transition: background 0.15s; }
:is(#sb, #home) .pg-head { display: flex; flex-wrap: wrap; align-items: center; gap: 3px 10px; min-height: var(--nd); }
:is(#sb, #home) .pg-name { font: 650 13px var(--mono); color: var(--text); overflow-wrap: anywhere; }
:is(#sb, #home) .pg-dur { font: 600 12px var(--mono); color: var(--muted); font-variant-numeric: tabular-nums; }
:is(#sb, #home) .pg-dur.live { color: var(--accent); }
:is(#sb, #home) .pg-dur .ui-duration { font-size: inherit; color: inherit; font-weight: inherit; }
:is(#sb, #home) .pg-tag { display: inline-flex; align-items: center; gap: 4px; font: 500 11px var(--mono); color: var(--gray-dim); padding: 1px 7px; border-radius: 999px; border: 1px solid var(--border); }
:is(#sb, #home) .pg-tag i { font-size: 12px; }
:is(#sb, #home) .pg-chips { display: flex; flex-wrap: wrap; gap: 5px; margin-left: auto; }
:is(#sb, #home) .pg-chips:empty { display: none; }
:is(#sb, #home) .pg-chip {
  appearance: none; text-align: left;
  display: inline-flex; align-items: center; gap: 4px;
  padding: 2px 8px; border-radius: 6px; max-width: 100%;
  background: var(--panel-2); border: 1px solid var(--border);
  color: var(--muted); font: 500 11px var(--mono);
}
:is(#sb, #home) .pg-chip i { font-size: 11px; color: var(--gray-dim); }
:is(#sb, #home) .pg-chip span { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
:is(#sb, #home) .pg-chip.pg-chip-link { cursor: pointer; }
:is(#sb, #home) .pg-chip.pg-chip-link:hover { color: var(--text); border-color: var(--accent); }
:is(#sb, #home) .pg-err { margin: 4px 0 0; color: var(--pastel-red, #f2adab); font: 500 12px/1.45 var(--mono); overflow-wrap: anywhere; }
:is(#sb, #home) .pg-pick:hover > .pg-body { background: rgba(255, 255, 255, 0.03); }
:is(#sb, #home) .pg-pick:focus-visible > .pg-body { box-shadow: inset 0 0 0 1px var(--accent); }
:is(#sb, #home) .pg-pick.picked > .pg-body { background: color-mix(in srgb, var(--accent) 12%, transparent); box-shadow: inset 0 0 0 1px color-mix(in srgb, var(--accent) 30%, transparent); }

:is(#sb, #home) .pg-cap { height: 22px; }
:is(#sb, #home) .pg-cap-dot {
  position: absolute; left: calc(var(--c) - 6px); top: 5px; width: 12px; height: 12px; border-radius: 50%;
  box-shadow: inset 0 0 0 1.5px var(--line), 0 0 0 4px var(--halo); background: var(--panel);
}
:is(#sb, #home) .pg-cap-label { align-self: center; padding-left: 6px; font: 500 10.5px var(--mono); letter-spacing: 0.08em; text-transform: uppercase; color: var(--gray-dim); }
:is(#sb, #home) .pg-cap.start .pg-cap-rail::after { top: 17px; bottom: 0; }
:is(#sb, #home) .pg-cap.start .pg-cap-rail::before,
:is(#sb, #home) .pg-cap.end .pg-cap-rail::after { display: none; }
:is(#sb, #home) .pg-cap.end .pg-cap-rail::before { top: 0; height: 5px; }
:is(#sb, #home) .pg-cap.on .pg-cap-rail::before,
:is(#sb, #home) .pg-cap.on .pg-cap-rail::after { background: var(--line); }

:is(#sb, #home) .pg-par {
  --R: 13px;
  --gut: calc(var(--rail) + var(--pad));
  --lw: calc((100% - var(--gut)) / var(--n));
  --lw: round(down, calc((100% - var(--gut)) / var(--n)), 1px);
  position: relative;
  display: grid;
  grid-template-columns: var(--gut) repeat(var(--n), minmax(0, 1fr));
  grid-template-columns: var(--gut) repeat(var(--n), var(--lw));
  grid-template-rows: calc(2 * var(--R)) auto calc(2 * var(--R));
  min-width: calc(var(--gut) + var(--n) * 220px);
}
:is(#sb, #home) .pg-bypass {
  position: absolute; left: calc(var(--c) - 1px); top: 0; bottom: 0; width: 2px;
  background: repeating-linear-gradient(to bottom, var(--line-dim) 0 4px, transparent 4px 8px);
}
:is(#sb, #home) .pg-par.joined .pg-bypass { background: var(--line); }
:is(#sb, #home) .pg-lane { position: relative; grid-row: 2; display: grid; grid-template-columns: var(--nd) minmax(0, 1fr); align-items: start; padding-right: var(--g); }
:is(#sb, #home) .pg-lane .pg-body { padding: 0 8px 10px 10px; margin: 0; }
:is(#sb, #home) .pg-lane .pg-chips { margin: 5px 0 0; }
:is(#sb, #home) .pg-lane > .pg-node { grid-column: 1; grid-row: 1; }
:is(#sb, #home) .pg-lane > .pg-body { grid-column: 2; grid-row: 1; }
:is(#sb, #home) .pg-wire {
  position: absolute; top: 0; bottom: 0; left: calc(var(--c) - 1px);
  width: calc(var(--gut) + var(--i) * var(--lw) - var(--c) + 13px);
  height: 100%; pointer-events: none; overflow: hidden;
  color: var(--line-dim);
}
:is(#sb, #home) .pg-wire .seg { fill: none; stroke: var(--line-dim); stroke-width: 2; stroke-dasharray: 4 4; }
:is(#sb, #home) .pg-wire .bar { fill: var(--line-dim); }
:is(#sb, #home) .pg-wire .bar.h { fill: url(#pgDashH); }
:is(#sb, #home) .pg-wire .bar.v { fill: url(#pgDashV); }
:is(#sb, #home) .pg-wire.t-on .seg.t,
:is(#sb, #home) .pg-wire.b-on .seg.b { stroke: var(--line); stroke-dasharray: none; }
:is(#sb, #home) .pg-wire.t-on .bar.t,
:is(#sb, #home) .pg-wire.b-on .bar.b { fill: var(--line); }
.pg-demo { width: min(720px, 100%); }
"#;

fn node_rec(v: &str) -> Node {
    m("span")
        .class("pg-node")
        .bind("class", &format!("{v}.nodeCls"))
        .kids(vec![m("i").class("ph ph-bold").bind("class", &format!("('ph-' + {v}.glyph)"))])
}

fn chips(v: &str) -> Node {
    m("span").class("pg-chips").kids(vec![
        m("button")
            .class("pg-chip pg-chip-link")
            .attr("type", "button")
            .show(&format!("{v}.sandboxId"))
            .bind(
                "title",
                &format!("('sandbox ' + {v}.sandboxId + ' — ' + $store.jobs.sandboxState({v}.sandboxId))"),
            )
            .on(
                "click",
                &format!("$event.stopPropagation(); $store.jobs.openSandboxFromRun({v}.sandboxId)"),
            )
            .kids(vec![
                sandbox_dot::mount(&format!("{v}.sandboxId")),
                Node::icon("cube"),
                m("span").text(&format!("{v}.sandboxId")),
            ]),
        m("span")
            .class("pg-chip")
            .show(&format!("{v}.sessionId"))
            .attr("title", "agent session ref")
            .kids(vec![m("i").class("ph ph-cpu"), m("span").text(&format!("chatShortSession({v}.sessionId)"))]),
        m("span")
            .class("pg-chip pg-chip-link")
            .for_each(&format!("a in {v}.artifacts"))
            .key("a.label")
            .bind("title", "('open PR ' + a.label)")
            .on("click", "$event.stopPropagation(); $store.vcs.openPr(a.repo, '' + a.number)")
            .kids(vec![
                m("i").class("ph ph-git-pull-request"),
                m("span").text("a.label"),
            ]),
    ])
}

fn wire() -> Node {
    m("svg")
        .class("pg-wire")
        .bind("class", "x.wireCls")
        .bind("style", "x.wireStyle")
        .attr("aria-hidden", "true")
        .kids(vec![
            m("defs").kids(vec![
                m("pattern")
                    .at(&[("id", "pgDashH"), ("width", "8"), ("height", "2"), ("patternUnits", "userSpaceOnUse")])
                    .child(m("rect").at(&[("width", "4"), ("height", "2"), ("fill", "currentColor")])),
                m("pattern")
                    .at(&[("id", "pgDashV"), ("width", "2"), ("height", "8"), ("patternUnits", "userSpaceOnUse")])
                    .child(m("rect").at(&[("width", "2"), ("height", "4"), ("fill", "currentColor")])),
            ]),
            m("path").class("seg t").attr("d", "M 1 0 A 13 13 0 0 0 14 13"),
            m("rect")
                .class("bar t h")
                .attr("style", "x: 14px; y: 12px; width: calc(100% - 28px); height: 2px"),
            m("svg")
                .at(&[("x", "100%"), ("y", "0"), ("overflow", "visible"), ("width", "1"), ("height", "1")])
                .child(m("path").class("seg t").attr("d", "M -14 13 A 13 13 0 0 1 -1 26")),
            m("rect")
                .class("bar b v")
                .attr("style", "x: calc(100% - 2px); y: 50px; width: 2px; height: calc(100% - 76px)"),
            m("svg")
                .at(&[("x", "100%"), ("y", "100%"), ("overflow", "visible"), ("width", "1"), ("height", "1")])
                .child(m("path").class("seg b").attr("d", "M -1 -26 A 13 13 0 0 1 -14 -13")),
            m("rect")
                .class("bar b h")
                .attr("style", "x: 14px; y: calc(100% - 14px); width: calc(100% - 28px); height: 2px"),
            m("svg")
                .at(&[("x", "0"), ("y", "100%"), ("overflow", "visible"), ("width", "1"), ("height", "1")])
                .child(m("path").class("seg b").attr("d", "M 14 -13 A 13 13 0 0 0 1 0")),
        ])
}

pub fn parts(st: &str, stages: &str) -> Vec<Node> {
    let blocks = format!("{st}.pipelineBlocksOf({stages})");
    let picked_stage = format!("$store.jobs.stageFilter === b.rec.name");
    let picked_lane = format!("$store.jobs.stageFilter === x.rec.name");
    let cap = m("template")
        .iff("b.kind === 'cap'")
        .child(
            m("div")
                .class("pg-cap")
                .bind("class", "(b.end ? 'end' : 'start') + (b.on ? ' on' : '')")
                .kids(vec![
                    m("span").class("pg-cap-rail").child(m("span").class("pg-cap-dot")),
                    m("span").class("pg-cap-label").text("(b.end ? 'end' : 'start')"),
                ]),
        );
    let row = m("template")
        .iff("b.kind === 'stage'")
        .child(
            m("div")
                .class("pg-row pg-pick")
                .attr("role", "button")
                .attr("tabindex", "0")
                .bind("title", "b.rec.name + ' — click to filter the journal'")
                .bind(
                    "class",
                    &format!("({picked_stage} ? 'picked' : '') + (b.bOn ? ' in-on' : '') + (b.aOn ? ' out-on' : '')"),
                )
                .on("click", &format!("{st}.pickStage(b.rec.name)"))
                .on("keydown", &format!("{st}.pickStageKey($event, b.rec.name)"))
                .kids(vec![
                    m("div").class("pg-rail").child(node_rec("b.rec")),
                    m("div").class("pg-body").kids(vec![
                        m("div").class("pg-head").kids(vec![
                            m("span").class("pg-name").text("b.rec.name"),
                            m("span")
                                .class("pg-tag")
                                .show("b.n")
                                .attr(
                                    "title",
                                    "fork stage — its parallel branches run side by side below; this node is the join barrier",
                                )
                                .kids(vec![
                                    m("i").class("ph ph-git-fork"),
                                    m("span").text("b.n + ' parallel'"),
                                ]),
                            Node::host(job_run_chip::NAME, &[]).bind("state", "b.rec.state"),
                            m("span").class("pg-dur").show("!b.rec.live").bind("class", "b.rec.durCls").text("b.rec.durText"),
                            m("span").class("pg-dur live").show("b.rec.live").child(
                                ui_duration::live_short("b.rec.startedMs"),
                            ),
                            chips("b.rec"),
                        ]),
                        m("p").class("pg-err").show("b.rec.error").text("b.rec.error"),
                    ]),
                ]),
        );
    let lane = m("template")
        .for_each("x in b.items")
        .key("'l:' + x.key")
        .child(
            m("div")
                .class("pg-lane pg-pick")
                .attr("role", "button")
                .attr("tabindex", "0")
                .bind(
                    "title",
                    "x.rec.name + ' — parallel branch of ' + b.fork + ' · click to filter the journal'",
                )
                .bind(
                    "class",
                    &format!("({picked_lane} ? 'picked' : '') + (x.topOn ? ' in-on' : '') + (x.botOn ? ' out-on' : '')"),
                )
                .bind("style", "x.laneStyle")
                .on("click", &format!("{st}.pickStage(x.rec.name)"))
                .on("keydown", &format!("{st}.pickStageKey($event, x.rec.name)"))
                .kids(vec![
                    node_rec("x.rec"),
                    m("div").class("pg-body").kids(vec![
                        m("div").class("pg-head").kids(vec![
                            m("span").class("pg-name").text("x.rec.name"),
                            Node::host(job_run_chip::NAME, &[]).bind("state", "x.rec.state"),
                            m("span").class("pg-dur").show("!x.rec.live").bind("class", "x.rec.durCls").text("x.rec.durText"),
                            m("span").class("pg-dur live").show("x.rec.live").child(
                                ui_duration::live_short("x.rec.startedMs"),
                            ),
                        ]),
                        chips("x.rec"),
                        m("p").class("pg-err").show("x.rec.error").text("x.rec.error"),
                    ]),
                ]),
        );
    let par = m("template")
        .iff("b.kind === 'par'")
        .child(
            m("div")
                .class("pg-par")
                .bind("class", "b.parCls")
                .bind("style", "b.parStyle")
                .kids(vec![
                    m("span").class("pg-bypass"),
                    m("template").for_each("x in b.items").key("'w:' + x.key").child(wire()),
                    lane,
                ]),
        );
    vec![m("div")
        .class("pg")
        .kids(vec![m("template")
            .for_each(&format!("b in {blocks}"))
            .key("b.key")
            .kids(vec![cap, row, par])])]
}

pub fn demo() -> Node {
    m("div").class("pg-demo").kids(parts(
        jobs::EXPR,
        &format!("{}.runSample.stages", crate::components::samples::EXPR),
    ))
}

pub fn register() {
    css::inject("pipeline-graph", CSS);
}
