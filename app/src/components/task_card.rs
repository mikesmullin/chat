use rustex1_kit::h::{lit, m, Node};
use rustex1_kit::js;
use wasm_bindgen::JsValue;

use crate::components::{fold_card, samples, session};
use crate::css;

pub const TOOL: &str = "factory__transit_blueprint";

pub const CSS: &str = r#"
:is(#sb, #home) .task-row {
  display: flex; align-items: center; gap: 8px; width: 100%; min-width: 0;
  padding: 4px 6px; margin: 0 -6px; border-radius: 7px;
  background: transparent; border: 0; color: inherit; font: inherit; font-size: 13px;
  text-align: left; cursor: pointer;
}
:is(#sb, #home) .task-row:hover { background: color-mix(in srgb, var(--agent-accent, #a78bfa) 14%, transparent); }
:is(#sb, #home) .task-row:focus-visible { outline: 2px solid var(--accent); outline-offset: 1px; }
:is(#sb, #home) .task-worker { font-family: var(--mono, monospace); font-size: 12px; font-weight: 600; flex: none; }
:is(#sb, #home) .task-brief { min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; opacity: .85; }
:is(#sb, #home) .task-state { flex: none; font-size: 11px; font-weight: 600; text-transform: none; letter-spacing: 0; }
:is(#sb, #home) .task-state.is-running, :is(#sb, #home) .task-state.is-idle { color: var(--pastel-amber, #f5d8a6); }
:is(#sb, #home) .task-state.is-blocked { color: var(--pastel-amber, #f5d8a6); }
:is(#sb, #home) .task-state.is-success { color: var(--pastel-green, #22c55e); }
:is(#sb, #home) .task-state.is-fail { color: var(--danger, #d9534f); }
.task-card-demo { width: min(640px, 100%); }
.task-card-demo .mjs-chat.mode-sidebar { border-left: 0; }
"#;

pub fn prepare(row: &JsValue) {
    if js::get_str(row, "kind") != "tool_result" || js::get_str(row, "name") != TOOL {
        return;
    }
    let parsed = js_sys::JSON::parse(&js::get_str(row, "text")).unwrap_or(JsValue::UNDEFINED);
    let task = js::get(&parsed, "task");
    if js::is_missing(&task) {
        return;
    }
    js::set_str(row, "kind", "task");
    js::set(row, "task", &task);
    js::set_bool(row, "expanded", true);
}

pub fn state_label(state: &str) -> &'static str {
    match state {
        "success" => "Done",
        "fail" => "Failed",
        "blocked" => "Blocked",
        "running" => "Running",
        _ => "Starting",
    }
}

pub fn parts(st: &str, v: &str) -> Vec<Node> {
    let state = format!("{st}.taskState({v}.task.id)");
    let chip = m("span")
        .bind("class", &format!("('task-state is-' + ({state} || 'idle'))"))
        .text(&format!("{st}.taskLabel({v}.task.id)"));
    let row = m("button")
        .class("task-row")
        .attr("type", "button")
        .bind("title", &format!("('Open the ' + {v}.task.worker + ' session')"))
        .on("click", &format!("$event.stopPropagation(); {st}.openSession({v}.task.sessionId)"))
        .kids(vec![
            m("span").class("task-worker").text(&format!("{v}.task.worker")),
            m("span").class("task-brief").text(&format!("{v}.task.stageTitle + ': ' + ({v}.task.prompt || '').split('\\n')[0]")),
        ]);
    vec![fold_card::fold_as(
        st,
        v,
        "fold-task",
        "",
        vec![
            Node::icon("robot").class("ph ph-robot"),
            m("span").class("fold-label").child(lit("Launched 1 worker")),
            chip,
        ],
        m("div").class("fold-body").child(row),
    )
    .iff(&format!("{v}.kind === 'task'"))]
}

pub fn demo() -> Node {
    let (st, v) = (samples::EXPR, samples::row("task"));
    m("div").class("task-card-demo").child(m("div").class("mjs-chat mode-sidebar").child(session::row(st, &v, parts(st, &v))))
}

pub fn register() {
    css::inject("task-card", CSS);
}
