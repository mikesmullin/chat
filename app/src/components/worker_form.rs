#![allow(dead_code)]
use rustex1_kit::h::{lit, m, Node};

use crate::components::{form_toolbar, text_area, text_input};
use crate::css;

pub const CSS: &str = r#"
:is(#sb, #home) .wf { display: flex; flex-direction: column; gap: 10px; }
:is(#sb, #home) .wf-head { display: flex; align-items: center; gap: 8px; }
:is(#sb, #home) .wf-title { flex: 1 1 auto; font-size: 13px; font-weight: 700; }
:is(#sb, #home) .wf-path { font-family: var(--mono, ui-monospace, monospace); font-size: 10.5px; color: var(--gray-dim); }
:is(#sb, #home) .wf-field { display: flex; flex-direction: column; gap: 4px; }
:is(#sb, #home) .wf-label { font-size: 11px; color: var(--gray-dim); }
:is(#sb, #home) .wf-pair { display: flex; gap: 8px; }
:is(#sb, #home) .wf-pair > .wf-field { flex: 1 1 0; min-width: 0; }
:is(#sb, #home) .wf-error { margin: 0; font-size: 11.5px; color: var(--danger, #d9534f); }
"#;

fn field(label: &str, control: Node) -> Node {
    m("div")
        .class("wf-field")
        .kids(vec![m("div").class("wf-label").child(lit(label)), control])
}

pub fn panel(st: &str) -> Node {
    let d = format!("{st}.workerDraft");
    m("div")
        .class("wf")
        .show(&format!("{st}.workerFormOpen"))
        .kids(vec![
            form_toolbar::bar(vec![
                form_toolbar::tool_save("'Save'", "workerDraft", &format!("{st}.saveWorker()")),
                form_toolbar::tool(
                    &format!("({st}.workerConfirmDelete ? 'Really delete?' : 'Delete')"),
                    "trash",
                    &format!("{st}.deleteWorker()"),
                )
                .bind(
                    "class",
                    &format!("({st}.workerConfirmDelete ? 'ae-tool danger is-confirm' : 'ae-tool danger')"),
                )
                .show(&format!("{d}.original")),
            ]),
            m("div").class("wf-head").kids(vec![
                Node::icon_dyn(&format!("({d}.icon || 'robot')")),
                m("span")
                    .class("wf-title")
                    .text(&format!("({d}.original ? 'Worker ' + {d}.original : 'New worker')")),
                m("span").class("wf-path").show(&format!("{d}.path")).text(&format!("{d}.path")),
            ]),
            m("p")
                .class("wf-error")
                .show(&format!("{st}.workerError"))
                .text(&format!("{st}.workerError")),
            field("name (its folder under agents/)", text_input::input("name", &d, "reviewer"))
                .show(&format!("!{d}.original")),
            field("description", text_input::input("description", &d, "What this worker does.")),
            m("div").class("wf-pair").kids(vec![
                field("model", text_input::input("model", &d, "inherits the factory default")).child(
                    m("span")
                        .class("wf-label")
                        .show(&format!("!{d}.model && {d}.inheritedModel"))
                        .text(&format!("'inherits ' + {d}.inheritedModel")),
                ),
                field("runner", text_input::input("runner", &d, "inherits the factory default")),
            ]),
            m("div").class("wf-pair").kids(vec![
                field("icon", text_input::input("icon", &d, "robot")),
                field("accent colour", text_input::input("accentColor", &d, "#a78bfa")),
            ]),
            field("prompt", text_area::input("prompt", &d, "The worker's system prompt.", 8.0)),
        ])
}

pub fn demo() -> Node {
    m("div").child(panel(crate::components::samples::EXPR))
}

pub fn register() {
    css::inject("worker-form", CSS);
}
