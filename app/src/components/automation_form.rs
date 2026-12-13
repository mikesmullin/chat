use rustex1_kit::h::{lit, m, Node};

use crate::components::{cron_field, form_toolbar, picker, radio_input, switch, text_area, text_input};
use crate::css;

pub const CSS: &str = r#"
:is(#sb, #home) .automation-form { display: flex; flex-direction: column; gap: 10px; }
:is(#sb, #home) .automation-form-head { display: flex; align-items: center; gap: 8px; }
:is(#sb, #home) .automation-form-title { flex: 1 1 auto; font-size: 13px; font-weight: 700; }
:is(#sb, #home) .af-field { display: flex; flex-direction: column; gap: 4px; }
:is(#sb, #home) .af-label { font-size: 11px; color: var(--gray-dim); }
:is(#sb, #home) .af-error { margin: 0; font-size: 11.5px; color: var(--danger, #d9534f); }
:is(#sb, #home) .af-chips { display: flex; flex-wrap: wrap; gap: 4px; }
:is(#sb, #home) .af-chip {
  font-size: 10.5px; padding: 1px 7px; border-radius: 999px;
  border: 1px solid var(--border); color: var(--gray);
}
:is(#sb, #home) .automation-form .picker { width: 100%; }
:is(#sb, #home) .automation-form .picker .dropdown-btn { width: 100%; justify-content: flex-start; }
:is(#sb, #home) .af-param { display: flex; align-items: center; gap: 6px; }
:is(#sb, #home) .af-param > * { flex: 1 1 0; min-width: 0; }
:is(#sb, #home) .af-param > .af-param-name { flex: 0 0 34%; }
:is(#sb, #home) .af-icon-btn {
  flex: 0 0 auto; display: inline-flex; align-items: center; justify-content: center;
  width: 26px; height: 26px; padding: 0; border: 1px solid var(--border); border-radius: 7px;
  background: var(--panel-2); color: var(--gray); cursor: pointer;
}
:is(#sb, #home) .af-icon-btn:hover { color: var(--danger, #d9534f); border-color: currentColor; }
:is(#sb, #home) .af-add {
  align-self: flex-start; display: inline-flex; align-items: center; gap: 5px;
  padding: 3px 10px; border: 1px dashed var(--border); border-radius: 8px;
  background: transparent; color: var(--gray); font: inherit; font-size: 11.5px; cursor: pointer;
}
:is(#sb, #home) .af-add:hover { color: var(--fg); border-color: var(--accent); }
:is(#sb, #home) .af-sim {
  display: flex; flex-direction: column; gap: 8px;
  margin-top: 8px; padding-top: 12px; border-top: 1px solid var(--border);
}
:is(#sb, #home) .af-sim-head {
  font-size: 11px; font-weight: 700; color: var(--gray-dim);
  text-transform: uppercase; letter-spacing: .04em;
}
:is(#sb, #home) .af-sim-note { font-size: 11px; line-height: 1.4; color: var(--gray-dim); }
:is(#sb, #home) .af-sim-btn {
  align-self: flex-start; display: inline-flex; align-items: center; gap: 5px;
  padding: 6px 12px; border-radius: 8px;
  border: 1px solid color-mix(in srgb, var(--accent) 50%, transparent);
  background: var(--panel-2); color: var(--accent); font: inherit; font-size: 12px; cursor: pointer;
}
:is(#sb, #home) .af-sim-btn:hover { background: var(--accent-glow); }
:is(#sb, #home) .af-sim-btn[disabled] { opacity: .5; cursor: default; }
:is(#sb, #home) .af-sim-status { margin: 0; font-size: 11px; color: var(--gray); }
"#;

fn draft(st: &str) -> String {
    format!("{st}.automationDraft")
}

fn labelled(label: &str, control: Node) -> Node {
    m("div")
        .class("af-field")
        .kids(vec![m("div").class("af-label").child(lit(label)), control])
}

fn text_field(st: &str, label: &str, key: &str, placeholder: &str) -> Node {
    labelled(label, text_input::input(key, &draft(st), placeholder))
}

fn triggers(st: &str) -> Node {
    let d = draft(st);
    labelled(
        "current triggers",
        m("div").class("af-chips").kids(vec![m("span")
            .class("af-chip")
            .for_each(&format!("t in ({d}.triggerLabels || [])"))
            .key("t")
            .text("t")]),
    )
    .show(&format!("{d}.triggerLabels && {d}.triggerLabels.length"))
}

fn stage_picker(st: &str) -> Node {
    picker::picker(&picker::Picker {
        key: "automation-stage",
        icon: "tree-structure",
        extra: "af-picker-stage",
        search: "Search blueprint stages…",
        items: &format!("{st}.automationStageItems()"),
        value: &format!("{}.stage", draft(st)),
        null: Some(("Start of blueprint", "begin at the start node")),
        null_icon: "play",
        on_pick: &format!("{st}.pickAutomationField('stage', {{}})"),
        on_edit: "",
        actions: &[],
    })
}

fn worker_picker(st: &str) -> Node {
    picker::picker(&picker::Picker {
        key: "automation-worker",
        icon: "robot",
        extra: "af-picker-worker",
        search: "Search workers…",
        items: &format!("{st}.automationWorkerItems()"),
        value: &format!("{}.worker", draft(st)),
        null: Some(("Default worker", "the factory's foreman")),
        null_icon: "robot",
        on_pick: &format!("{st}.pickAutomationField('worker', {{}})"),
        on_edit: "",
        actions: &[],
    })
}

fn webhook_picker(st: &str) -> Node {
    picker::picker(&picker::Picker {
        key: "automation-webhook",
        icon: "webhooks-logo",
        extra: "af-picker-webhook",
        search: "Search webhooks…",
        items: &format!("{st}.automationWebhookItems()"),
        value: &format!("{}.webhook", draft(st)),
        null: Some(("No webhook", "not fired by a delivery")),
        null_icon: "prohibit",
        on_pick: &format!("{st}.pickAutomationField('webhook', {{}})"),
        on_edit: "",
        actions: &[],
    })
}

fn target(st: &str) -> Node {
    let d = draft(st);
    labelled(
        "starts at",
        m("div").class("af-field").kids(vec![
            radio_input::input("target", &d, &["stage", "worker"]),
            stage_picker(st).show(&format!("{d}.target === 'stage'")),
            worker_picker(st).show(&format!("{d}.target !== 'stage'")),
        ]),
    )
}

fn params(st: &str) -> Node {
    let d = draft(st);
    labelled(
        "params (literal or ${payload.a.b})",
        m("div").class("af-field").kids(vec![
            m("div")
                .class("af-param")
                .for_each(&format!("p in {d}.params"))
                .key("p.key")
                .kids(vec![
                    text_input::input("name", "p", "NAME").class("af-param-name"),
                    text_input::input("value", "p", "value or ${payload.branch}"),
                    m("button")
                        .class("af-icon-btn")
                        .attr("type", "button")
                        .attr("title", "remove this param")
                        .on("click", &format!("{st}.removeAutomationParam(p.key)"))
                        .child(Node::icon("x")),
                ]),
            m("button")
                .class("af-add")
                .attr("type", "button")
                .on("click", &format!("{st}.addAutomationParam()"))
                .kids(vec![Node::icon("plus"), m("span").child(lit("Add param"))]),
        ]),
    )
}

fn run_now(st: &str) -> Node {
    m("div")
        .class("af-sim")
        .show(&format!("{}.id", draft(st)))
        .kids(vec![
            m("div").class("af-sim-head").child(lit("Run now")),
            m("div")
                .class("af-sim-note")
                .child(lit("Fire the saved automation now. The payload is optional JSON, read by ${payload.…} params.")),
            labelled(
                "event payload",
                text_area::input("automationEvent", st, "JSON, e.g. the body a webhook would deliver", 3.0),
            ),
            m("button")
                .class("af-sim-btn")
                .attr("type", "button")
                .bind("disabled", &format!("{st}.automationBusy"))
                .on("click", &format!("{st}.runDraftAutomation()"))
                .kids(vec![Node::icon("play"), m("span").child(lit("Run now"))]),
            m("p")
                .class("af-sim-status")
                .show(&format!("{st}.automationRunStatus"))
                .text(&format!("{st}.automationRunStatus")),
        ])
}

pub fn panel(st: &str) -> Node {
    let d = draft(st);
    let state = format!("({d}.enabled ? 'enabled' : 'disabled')");
    m("div")
        .class("automation-form")
        .show(&format!("{st}.automationFormOpen"))
        .kids(vec![
            form_toolbar::bar(vec![
                form_toolbar::tool_save("'Save'", "automationDraft", &format!("{st}.saveAutomation()")),
                form_toolbar::tool(
                    &format!("({st}.automationConfirmDelete ? 'Really delete?' : 'Delete')"),
                    "trash",
                    &format!("{st}.deleteAutomation()"),
                )
                .bind(
                    "class",
                    &format!("({st}.automationConfirmDelete ? 'ae-tool danger is-confirm' : 'ae-tool danger')"),
                )
                .show(&format!("{d}.id")),
            ]),
            m("div").class("automation-form-head").kids(vec![
                Node::icon("lightning"),
                m("span")
                    .class("automation-form-title")
                    .text(&format!("({d}.id ? 'Edit automation' : 'New automation')")),
                switch::switch(
                    &format!("{d}.enabled"),
                    &format!("{st}.toggleDraftEnabled()"),
                    Some(state.as_str()),
                    None,
                ),
            ]),
            m("p")
                .class("af-error")
                .show(&format!("{st}.automationError"))
                .text(&format!("{st}.automationError")),
            text_field(st, "name (its folder under automations/)", "name", "nightly-sweep"),
            text_field(st, "display name", "displayName", "Nightly sweep"),
            target(st),
            cron_field::field_expr(
                "Schedule",
                &d,
                &format!("{st}.cronDescriptionOf({d}.cron)"),
                &format!("{st}.cronNextOf({d}.cron)"),
                false,
            ),
            labelled("webhook", webhook_picker(st)),
            triggers(st),
            params(st),
            labelled(
                "prompt",
                text_area::input("prompt", &d, "What the run should do.", 4.0),
            ),
            run_now(st),
        ])
}

pub fn demo() -> Node {
    m("div").class("automation-form-demo").child(panel(crate::components::samples::EXPR))
}

pub fn register() {
    css::inject("automation-form", CSS);
}
