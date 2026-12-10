use rustex1_kit::h::{lit, m, Node};

use crate::css;

pub const CSS: &str = r#"
:is(#sb, #home) .automation-form { display: flex; flex-direction: column; gap: 10px; }
:is(#sb, #home) .automation-form-head { display: flex; align-items: center; gap: 8px; }
:is(#sb, #home) .automation-form-title { flex: 1 1 auto; font-size: 13px; font-weight: 700; }
:is(#sb, #home) .af-field { display: flex; flex-direction: column; gap: 4px; }
:is(#sb, #home) .af-label { font-size: 11px; color: var(--gray-dim); }
:is(#sb, #home) .af-input {
  width: 100%; box-sizing: border-box; padding: 6px 8px;
  border: 1px solid var(--border); border-radius: 8px;
  background: var(--panel-2); color: var(--fg); font: inherit; font-size: 12px;
}
:is(#sb, #home) .af-input:focus { outline: none; border-color: var(--accent); }
:is(#sb, #home) .af-actions { display: flex; gap: 8px; justify-content: flex-end; }
:is(#sb, #home) .af-btn {
  padding: 5px 12px; border: 1px solid var(--border); border-radius: 8px;
  background: var(--panel-2); color: var(--gray); font: inherit; font-size: 12px; cursor: pointer;
}
:is(#sb, #home) .af-btn:hover { color: var(--fg); border-color: var(--accent); }
:is(#sb, #home) .af-btn.primary {
  color: var(--accent); border-color: color-mix(in srgb, var(--accent) 50%, transparent);
}
"#;

fn field(st: &str, label: &str, key: &str) -> Node {
    m("div")
        .class("af-field")
        .kids(vec![
            m("div").class("af-label").child(lit(label)),
            crate::components::text_input::input(key, &format!("{st}.automationDraft"), label),
        ])
}

pub fn panel(st: &str) -> Node {
    m("div")
        .class("automation-form")
        .show(&format!("{st}.automationFormOpen"))
        .kids(vec![
            m("div").class("automation-form-head").kids(vec![
                m("span")
                    .class("automation-form-title")
                    .text(&format!("{st}.automationDraft.id ? 'Edit automation' : 'New automation'")),
                m("button")
                    .class("af-btn")
                    .attr("type", "button")
                    .on("click", &format!("{st}.closeAutomation()"))
                    .child(lit("cancel")),
                m("button")
                    .class("af-btn primary")
                    .attr("type", "button")
                    .on("click", &format!("{st}.saveAutomation()"))
                    .child(lit("save")),
            ]),
            field(st, "name", "name"),
            field(st, "cron (schedule)", "cron"),
            field(st, "webhook (event trigger)", "webhook"),
            field(st, "job", "job"),
            field(st, "blueprint stage", "stage"),
            field(st, "agent", "agent"),
            field(st, "prompt", "prompt"),
        ])
}

pub fn demo() -> Node {
    m("div").class("automation-form-demo").child(panel("$store.samples"))
}

pub fn register() {
    css::inject("automation-form", CSS);
}