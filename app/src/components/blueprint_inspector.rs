use rustex1_kit::h::{lit, m, Node};

use crate::css;

pub const CSS: &str = r#"
:is(#sb, #home) .bp-inspector-body { display: flex; flex-direction: column; gap: 10px; min-width: 0; }
:is(#sb, #home) .bp-insp-head { display: flex; align-items: center; gap: 8px; min-width: 0; cursor: pointer; user-select: none; }
:is(#sb, #home) .bp-insp-head:hover .bp-insp-title { color: var(--accent); }
:is(#sb, #home) .bp-insp-caret { margin-left: auto; flex: none; font-size: 14px; color: var(--gray-dim); }
:is(#sb, #home) .bp-insp-content {
  display: flex; flex-direction: column; gap: 10px;
  flex: 1 1 auto; min-height: 0; overflow-y: auto;
}
:is(#sb, #home) .bp-insp-crumb { font-size: 10.5px; color: var(--gray-dim); }
:is(#sb, #home) .bp-insp-title { font-size: 13px; font-weight: 700; color: var(--fg); }
:is(#sb, #home) .bp-insp-tabs { display: flex; gap: 4px; }
:is(#sb, #home) .bp-tab {
  padding: 3px 10px; border-radius: 999px; border: 1px solid transparent;
  background: transparent; color: var(--gray-dim); font: inherit; font-size: 11.5px; cursor: pointer;
}
:is(#sb, #home) .bp-tab:hover { color: var(--fg); }
:is(#sb, #home) .bp-tab.is-on { color: var(--fg); background: var(--panel-2); border-color: var(--border); }
:is(#sb, #home) .bp-insp-section { display: flex; flex-direction: column; gap: 3px; }
:is(#sb, #home) .bp-insp-title-row { display: flex; align-items: baseline; gap: 6px; }
:is(#sb, #home) .bp-insp-label {
  font-size: 10.5px; color: var(--gray-dim); text-transform: uppercase; letter-spacing: .04em;
}
:is(#sb, #home) .bp-insp-count { font-size: 10.5px; color: var(--gray-dim); }
:is(#sb, #home) .bp-insp-row {
  display: flex; align-items: baseline; gap: 6px; min-width: 0;
  padding: 3px 6px; border-radius: 7px; font-size: 11.5px; color: var(--fg);
}
:is(#sb, #home) .bp-insp-row.is-clickable { cursor: pointer; }
:is(#sb, #home) .bp-insp-row:is(.is-clickable, [data-transition], [data-worker]):hover,
:is(#sb, #home) .bp-insp-row.is-graph-hovered { background: var(--panel-2); }
:is(#sb, #home) .bp-transition-icon { color: var(--gray-dim); }
:is(#sb, #home) .bp-insp-meta { font-size: 10.5px; color: var(--gray-dim); }
:is(#sb, #home) .bp-insp-when { font-size: 10.5px; color: var(--gray-dim); font-style: italic; }
:is(#sb, #home) .bp-insp-node { font-weight: 600; }
:is(#sb, #home) .bp-insp-stage { display: inline-flex; flex: none; align-items: center; gap: 5px; }
:is(#sb, #home) .bp-insp-empty { font-size: 11px; color: var(--gray-dim); padding: 2px 6px; }
:is(#sb, #home) .bp-insp-prompt {
  margin: 0; padding: 6px 8px; border-radius: 8px; background: var(--panel-2);
  color: var(--gray); font-size: 11px; line-height: 1.5; white-space: pre-wrap;
  min-height: 28px; max-height: 220px; box-sizing: border-box; overflow: auto;
}
:is(#sb, #home) .bp-runs-group { display: flex; flex-direction: column; flex-direction: column; gap: 1px; }
:is(#sb, #home) .bp-runs-group-title {
  font-size: 10.5px; color: var(--gray-dim); padding: 6px 6px 2px; text-transform: uppercase;
  letter-spacing: .04em;
}
:is(#sb, #home) .bp-run {
  display: flex; align-items: center; gap: 6px; min-width: 0;
  padding: 4px 6px; border-radius: 7px; font-size: 11.5px; color: var(--fg);
}
:is(#sb, #home) .bp-run.is-clickable { cursor: pointer; }
:is(#sb, #home) .bp-run.is-clickable:hover { background: var(--panel-2); }
:is(#sb, #home) .bp-run-title { flex: 1 1 auto; min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
:is(#sb, #home) .bp-run-state {
  font-size: 10px; padding: 0 6px; border-radius: 999px; border: 1px solid var(--border);
  color: var(--gray-dim); white-space: nowrap;
}
:is(#sb, #home) .bp-run-state.ok { color: var(--accent); border-color: color-mix(in srgb, var(--accent) 50%, transparent); }
:is(#sb, #home) .bp-run-state.bad { color: var(--danger, #d9534f); border-color: color-mix(in srgb, var(--danger, #d9534f) 45%, transparent); }
:is(#sb, #home) .bp-run-age { font-size: 10px; color: var(--gray-dim); white-space: nowrap; }
"#;

fn runs_list(st: &str, runs: &str) -> Node {
    m("div")
        .class("bp-runs-group")
        .kids(vec![
            m("div")
                .class("bp-run is-clickable")
                .for_each(&format!("r in {runs}"))
                .key("r.sessionId")
                .on("click", &format!("r.sessionId && {st}.openSession(r.sessionId)"))
                .kids(vec![
                    m("span")
                        .bind(
                            "class",
                            "(r.state === 'success' ? 'bp-run-state ok' : (r.state === 'aborted' || r.state === 'failure' || r.state === 'blocked' ? 'bp-run-state bad' : 'bp-run-state'))",
                        )
                        .text("r.state"),
                    m("span").class("bp-run-title").text("r.title"),
                    m("span")
                        .class("bp-run-age")
                        .text(&format!(
                            "(r.startedAt ? {st}.runAge(r.startedAt) : '—')"
                        )),
                ]),
            m("p")
                .class("bp-insp-empty")
                .show(&format!("{runs}.length === 0"))
                .child(lit("No runs through this stage yet.")),
        ])
}

fn overview_body(st: &str, bp: &str) -> Node {
    m("div").class("bp-inspector-body").kids(vec![
        m("div").class("bp-insp-section").kids(vec![
            m("div").class("bp-insp-title-row").kids(vec![
                m("span").class("bp-insp-label").child(lit("Stages")),
                m("span").class("bp-insp-count").text(&format!("'' + {bp}.nodes.length")),
            ]),
            m("div")
                .class("bp-insp-row is-clickable")
                .for_each(&format!("s in {st}.stageTree()"))
                .key("s.key")
                .bind("style", "('padding-left:' + s.indent)")
                .bind("data-stage", "s.path")
                .bind("class", &format!("'bp-insp-row is-clickable' + ({st}.bpHovered === s.path ? ' is-graph-hovered' : '')"))
                .on("mouseenter", &format!("{st}.bpHoverStage = s.path"))
                .on("mouseleave", &format!("{st}.bpHoverStage = ''"))
                .on("click", &format!("{st}.selectStage(s.path)"))
                .kids(vec![
                    stage_label(st, "s.path", "s.title"),
                    m("span")
                        .class("bp-insp-meta")
                        .show("s.scope")
                        .text("s.nested + ' nested'"),
                    m("span")
                        .class("bp-insp-meta")
                        .show("!s.scope && s.runCount > 0")
                        .text("s.runCount + (s.runCount === 1 ? ' run' : ' runs')"),
                ]),
        ]),
        m("div").class("bp-insp-section").kids(vec![
            m("div").class("bp-insp-title-row").kids(vec![
                m("span").class("bp-insp-label").child(lit("Transitions")),
                m("span").class("bp-insp-count").text(&format!("'' + {bp}.edges.length")),
            ]),
            m("div")
                .class("bp-insp-row")
                .for_each(&format!("e in {bp}.edges"))
                .key("e.from + '>' + e.to + ':' + (e.when || '')")
                .bind("data-transition", "e.from + '>' + e.to + ':' + (e.when || '')")
                .bind("class", &format!("'bp-insp-row' + ({st}.bpGraphEdge === e.from + '>' + e.to + ':' + (e.when || '') ? ' is-graph-hovered' : '')"))
                .on("mouseenter", &format!("{st}.bpHoverEdge = e.from + '>' + e.to + ':' + (e.when || '')"))
                .on("mouseleave", &format!("{st}.bpHoverEdge = ''"))
                .kids(vec![
                    m("span").class("bp-transition-icon").attr("aria-hidden", "true").child(Node::icon("paper-plane-tilt")),
                    stage_label(st, "e.from", "e.fromTitle"),
                    m("span").class("bp-insp-meta").child(lit("→")),
                    stage_label(st, "e.to", "e.toTitle"),
                    m("span").class("bp-insp-when").show("e.when").text("e.when"),
                ]),
            m("p")
                .class("bp-insp-empty")
                .show(&format!("{bp}.edges.length === 0"))
                .child(lit("No transitions.")),
        ]),
        m("div").class("bp-insp-section").kids(vec![
            m("div").class("bp-insp-title-row").kids(vec![
                m("span").class("bp-insp-label").child(lit("Workers")),
                m("span")
                    .class("bp-insp-count")
                    .text(&format!("'' + {st}.workerList().length")),
            ]),
            m("div")
                .class("bp-insp-row")
                .for_each(&format!("w in {st}.workerList()"))
                .key("w")
                .bind("data-worker", "w")
                .on("mouseenter", &format!("{st}.bpHoverWorker = w"))
                .on("mouseleave", &format!("{st}.bpHoverWorker = ''"))
                .kids(vec![crate::components::name_tag::inline(st, "w")]),
        ]),
    ])
}

fn graph_runs_body(st: &str) -> Node {
    m("div")
        .class("bp-inspector-body")
        .kids(vec![
            m("div")
                .class("bp-runs-group")
                .for_each(&format!("g in {st}.runGroups()"))
                .key("g.path")
                .kids(vec![
                    m("div").class("bp-runs-group-title").text("g.title"),
                    runs_list(st, "g.runs"),
                ]),
            m("p")
                .class("bp-insp-empty")
                .show(&format!("{st}.runGroups().length === 0"))
                .child(lit("No runs through this blueprint yet.")),
        ])
}

fn stage_runs_body(st: &str) -> Node {
    m("div").class("bp-inspector-body").kids(vec![runs_list(
        st,
        &format!("{st}.stageRuns()"),
    )])
}

fn stage_overview(st: &str) -> Node {
    let node = format!("{st}.stageNode()");
    m("div").class("bp-inspector-body").kids(vec![
        m("div").class("bp-insp-section").kids(vec![
            m("div").class("bp-insp-row").kids(vec![
                m("span").class("bp-insp-meta").child(lit("Worker")),
                m("span").show(&format!("{node}.worker")).child(crate::components::name_tag::inline(st, &format!("{node}.worker"))),
                m("span").show(&format!("!{node}.worker")).child(lit("—")),
            ]),
            m("div").class("bp-insp-row").kids(vec![
                m("span").class("bp-insp-meta").child(lit("Nested stages")),
                m("span").class("bp-insp-node").text(&format!("'' + {node}.nested")),
            ]),
            m("div").class("bp-insp-row").kids(vec![
                m("span").class("bp-insp-meta").child(lit("Gates")),
                m("span").class("bp-insp-node").text(&format!("'' + {node}.gates.length")),
            ]),
        ]),
        m("div").class("bp-insp-section").kids(vec![
            m("div").class("bp-insp-title-row").kids(vec![
                m("span").class("bp-insp-label").child(lit("Transitions")),
                m("span")
                    .class("bp-insp-count")
                    .text(&format!("'' + {st}.stageOutgoing().length")),
            ]),
            m("div")
                .class("bp-insp-row")
                .for_each(&format!("e in {st}.stageOutgoing()"))
                .key("e.from + '>' + e.to + ':' + (e.when || '')")
                .bind("data-transition", "e.from + '>' + e.to + ':' + (e.when || '')")
                .bind("class", &format!("'bp-insp-row' + ({st}.bpGraphEdge === e.from + '>' + e.to + ':' + (e.when || '') ? ' is-graph-hovered' : '')"))
                .on("mouseenter", &format!("{st}.bpHoverEdge = e.from + '>' + e.to + ':' + (e.when || '')"))
                .on("mouseleave", &format!("{st}.bpHoverEdge = ''"))
                .kids(vec![
                    m("span").class("bp-transition-icon").attr("aria-hidden", "true").child(Node::icon("paper-plane-tilt")),
                    m("span").class("bp-insp-meta").child(lit("→")),
                    stage_label(st, "e.to", "e.toTitle"),
                ]),
            m("p")
                .class("bp-insp-empty")
                .show(&format!("{st}.stageOutgoing().length === 0"))
                .child(lit("Terminal stage.")),
        ]),
    ])
}

fn stage_label(st: &str, path: &str, title: &str) -> Node {
    m("span").class("bp-insp-stage").kids(vec![
        crate::components::blueprint_graph::stage_icon(st, path),
        m("span").class("bp-insp-node").text(title),
    ])
}

fn stage_config(st: &str) -> Node {
    let node = format!("{st}.stageNode()");
    m("div").class("bp-inspector-body").kids(vec![
        m("div").class("bp-insp-section").kids(vec![
            m("div").class("bp-insp-title-row").kids(vec![
                m("span").class("bp-insp-label").child(lit("Entry conditions")),
                m("span")
                    .class("bp-insp-count")
                    .text(&format!("'' + {st}.stageIncoming().length")),
            ]),
            m("div")
                .class("bp-insp-row")
                .for_each(&format!("e in {st}.stageIncoming()"))
                .key("e.from + '>' + e.to + ':' + (e.when || '')")
                .bind("data-transition", "e.from + '>' + e.to + ':' + (e.when || '')")
                .bind("class", &format!("'bp-insp-row' + ({st}.bpGraphEdge === e.from + '>' + e.to + ':' + (e.when || '') ? ' is-graph-hovered' : '')"))
                .on("mouseenter", &format!("{st}.bpHoverEdge = e.from + '>' + e.to + ':' + (e.when || '')"))
                .on("mouseleave", &format!("{st}.bpHoverEdge = ''"))
                .kids(vec![
                    m("span").class("bp-insp-when").show("e.when").text("e.when"),
                    m("span").class("bp-insp-meta").child(lit("from")),
                    stage_label(st, "e.from", "e.fromTitle"),
                ]),
            m("p")
                .class("bp-insp-empty")
                .show(&format!("{st}.stageIncoming().length === 0"))
                .child(lit("Start of the blueprint.")),
        ]),
        m("div").class("bp-insp-section").kids(vec![
            m("div").class("bp-insp-title-row").kids(vec![
                m("span").class("bp-insp-label").child(lit("Exit conditions")),
                m("span")
                    .class("bp-insp-count")
                    .text(&format!("'' + {st}.stageOutgoing().length")),
            ]),
            m("div")
                .class("bp-insp-row")
                .for_each(&format!("e in {st}.stageOutgoing()"))
                .key("e.from + '>' + e.to + ':' + (e.when || '')")
                .bind("data-transition", "e.from + '>' + e.to + ':' + (e.when || '')")
                .bind("class", &format!("'bp-insp-row' + ({st}.bpGraphEdge === e.from + '>' + e.to + ':' + (e.when || '') ? ' is-graph-hovered' : '')"))
                .on("mouseenter", &format!("{st}.bpHoverEdge = e.from + '>' + e.to + ':' + (e.when || '')"))
                .on("mouseleave", &format!("{st}.bpHoverEdge = ''"))
                .kids(vec![
                    m("span").class("bp-insp-when").show("e.when").text("e.when"),
                    m("span").class("bp-transition-icon").attr("aria-hidden", "true").child(Node::icon("paper-plane-tilt")),
                    m("span").class("bp-insp-meta").child(lit("→")),
                    stage_label(st, "e.to", "e.toTitle"),
                ]),
        ]),
        m("div")
            .class("bp-insp-section")
            .show(&format!("!{node}.reserved || {node}.path === 'start' || {node}.path.endsWith('/start')"))
            .kids(vec![
                m("div").class("bp-insp-title-row").kids(vec![
                    m("span")
                        .class("bp-insp-label")
                        .text(&format!("({node}.path === 'start' || {node}.path.endsWith('/start') ? 'User Input' : 'Prompt')")),
                ]),
                m("pre")
                    .class("bp-insp-prompt")
                    .text(&format!("({node}.path === 'start' || {node}.path.endsWith('/start')) ? ((({st}.blueprint.run && {st}.blueprint.run.request) || '')) : ({node}.promptText !== undefined ? {node}.promptText : ({node}.prompt || ''))")),
            ]),
    ])
}

/// The blueprint inspector. Two modes, chosen by selection: no stage → the
/// graph's own Overview | Runs; a stage → that stage's Overview | Config | Runs.
/// Each body is emitted once with a single `show` gate, so there is no
/// nesting of gates to disagree about.
pub fn parts(st: &str, field: &str) -> Vec<Node> {
    let bp = format!("{st}.{field}");
    let node = format!("{st}.stageNode()");
    let graph_overview = format!(
        "{st}.selectedStage === '' && {st}.inspectorTab === 'overview'"
    );
    let graph_runs = format!("{st}.selectedStage === '' && {st}.inspectorTab === 'runs'");
    let stage_overview_gate = format!(
        "{st}.selectedStage !== '' && {st}.stageTab === 'overview'"
    );
    let stage_config_gate = format!(
        "{st}.selectedStage !== '' && {st}.stageTab === 'config'"
    );
    let stage_runs_gate = format!("{st}.selectedStage !== '' && {st}.stageTab === 'runs'");

    vec![
        m("div")
            .class("bp-insp-head")
            .attr("title", "Toggle inspector")
            .bind("aria-expanded", &format!("(!{st}.inspectorCollapsed ? 'true' : 'false')"))
            .on("click", &format!("{st}.toggleInspector()"))
            .kids(vec![
                m("span")
                    .class("bp-insp-crumb")
                    .show(&format!("{st}.selectedStage !== ''"))
                    .text(&format!("{node}.path")),
                m("span")
                    .class("bp-insp-title")
                    .text(&format!("{st}.selectedStage !== '' ? {node}.title : 'Blueprint'")),
                m("i").bind(
                    "class",
                    &format!("'ph bp-insp-caret ' + ({st}.inspectorCollapsed ? 'ph-caret-right' : 'ph-caret-down')"),
                ),
            ]),
        m("div")
            .class("bp-insp-content")
            .show(&format!("!{st}.inspectorCollapsed"))
            .kids(vec![
        m("div").class("bp-insp-tabs").kids(vec![
            m("button")
                .class("bp-tab")
                .attr("type", "button")
                .show(&format!("{st}.selectedStage === ''"))
                .bind(
                    "class",
                    &format!("('bp-tab' + ({st}.inspectorTab === 'overview' ? ' is-on' : ''))"),
                )
                .on("click", &format!("{st}.setInspectorTab('overview')"))
                .child(lit("Overview")),
            m("button")
                .class("bp-tab")
                .attr("type", "button")
                .show(&format!("{st}.selectedStage !== ''"))
                .bind(
                    "class",
                    &format!("('bp-tab' + ({st}.stageTab === 'overview' ? ' is-on' : ''))"),
                )
                .on("click", &format!("{st}.setStageTab('overview')"))
                .child(lit("Overview")),
            m("button")
                .class("bp-tab")
                .attr("type", "button")
                .show(&format!("{st}.selectedStage !== ''"))
                .bind(
                    "class",
                    &format!("('bp-tab' + ({st}.stageTab === 'config' ? ' is-on' : ''))"),
                )
                .on("click", &format!("{st}.setStageTab('config')"))
                .child(lit("Config")),
            m("button")
                .class("bp-tab")
                .attr("type", "button")
                .bind(
                    "class",
                    &format!("('bp-tab' + (({st}.selectedStage !== '' ? {st}.stageTab : {st}.inspectorTab) === 'runs' ? ' is-on' : ''))"),
                )
                .on("click", &format!("{st}.selectedStage !== '' ? {st}.setStageTab('runs') : {st}.setInspectorTab('runs')"))
                .child(lit("Runs")),
        ]),
        overview_body(st, &bp).show(&graph_overview),
        graph_runs_body(st).show(&graph_runs),
        stage_overview(st).show(&stage_overview_gate),
        stage_config(st).show(&stage_config_gate),
        stage_runs_body(st).show(&stage_runs_gate),
            ]),
    ]
}

#[allow(dead_code)]
pub fn demo() -> Node {
    m("div").kids(parts(crate::components::samples::EXPR, "blueprintSample"))
}

pub fn register() {
    css::inject("blueprint-inspector", CSS);
}
