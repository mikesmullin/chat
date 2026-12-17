use rustex1_kit::h::{lit, m, Node};

use crate::components::switch;
use crate::css;

pub const CSS: &str = r#"
:is(#sb, #home) .auto-table { display: flex; flex-direction: column; gap: 14px; }
:is(#sb, #home) .auto-section { display: flex; flex-direction: column; gap: 2px; }
:is(#sb, #home) .auto-head-row {
  display: flex; align-items: center; gap: 8px; padding: 0 4px 8px;
}
:is(#sb, #home) .auto-head-title { flex: 1 1 auto; font-size: 15px; font-weight: 700; color: var(--fg); }
:is(#sb, #home) .auto-btn {
  display: inline-flex; align-items: center; gap: 5px;
  padding: 5px 12px; border: 1px solid var(--border); border-radius: 8px;
  background: var(--panel-2); color: var(--gray); font: inherit; font-size: 12px; cursor: pointer;
}
:is(#sb, #home) .auto-btn:hover { color: var(--fg); border-color: var(--accent); }
:is(#sb, #home) .auto-btn.primary {
  color: var(--accent); border-color: color-mix(in srgb, var(--accent) 50%, transparent);
}
:is(#sb, #home) .auto-status {
  display: flex; align-items: center; gap: 8px; padding: 0 8px 6px;
  font-size: 11.5px; color: var(--gray);
}
:is(#sb, #home) .auto-row {
  display: flex; align-items: center; gap: 10px;
  padding: 7px 8px; border-radius: 8px; font-size: 12.5px; color: var(--fg);
}
:is(#sb, #home) .auto-row:hover { background: var(--panel-2); }
:is(#sb, #home) .auto-name {
  padding: 0; border: 0; background: transparent; color: var(--fg);
  font: inherit; font-weight: 700; cursor: pointer;
  min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap;
}
:is(#sb, #home) .auto-name:hover { color: var(--accent); }
:is(#sb, #home) .auto-meta { color: var(--gray-dim); font-size: 11px; }
:is(#sb, #home) .auto-chip {
  font-size: 10.5px; padding: 1px 7px; border-radius: 999px;
  border: 1px solid var(--border); color: var(--gray); white-space: nowrap;
}
:is(#sb, #home) .auto-triggers {
  display: flex; align-items: center; gap: 4px; flex-wrap: wrap; min-width: 0;
}
:is(#sb, #home) .auto-chip.is-trigger {
  color: var(--fg); border-color: color-mix(in srgb, var(--accent) 40%, var(--border));
}
:is(#sb, #home) .auto-last { font-size: 11px; color: var(--gray-dim); white-space: nowrap; }
:is(#sb, #home) .auto-run {
  margin-left: auto; display: inline-flex; align-items: center; justify-content: center;
  width: 26px; height: 24px; padding: 0; border: 1px solid var(--border); border-radius: 7px;
  background: var(--panel-2); color: var(--gray); cursor: pointer;
}
:is(#sb, #home) .auto-run:hover { color: var(--accent); border-color: var(--accent); }
:is(#sb, #home) .auto-run[disabled] { opacity: .5; cursor: default; }
:is(#sb, #home) .auto-switch { display: flex; align-items: center; }
:is(#sb, #home) .auto-empty { font-size: 12px; color: var(--gray-dim); padding: 0 8px; }
"#;

pub fn table(st: &str, field: &str) -> Vec<Node> {
    let is_crons = field == "crons";
    let title = if is_crons { "Crons" } else { "Automations" };
    let new_label = if is_crons { "New cron" } else { "New automation" };
    let empty = if is_crons { "No crons yet." } else { "No automations yet." };
    let load = if is_crons {
        format!("{st}.loadCrons()")
    } else {
        format!("{st}.loadAutomations()")
    };
    vec![
        m("div").class("auto-head-row").kids(vec![
            m("span").class("auto-head-title").child(lit(title)),
            m("button")
                .class("auto-btn primary")
                .attr("type", "button")
                .on("click", &format!("{st}.newAutomation()"))
                .kids(vec![Node::icon("plus"), m("span").child(lit(new_label))]),
        ]),
        m("div").class("auto-status").show(&format!("{st}.automationRunStatus")).kids(vec![
            m("span").text(&format!("{st}.automationRunStatus")),
            m("button")
                .class("auto-btn")
                .attr("type", "button")
                .show(&format!("{st}.automationRunId"))
                .on("click", &format!("{st}.openRunRow('', {st}.automationRunId)"))
                .child(lit("Open run")),
        ]),
        m("div")
            .class("auto-section")
            .init(&load)
            .kids(vec![
                m("div")
                    .for_each(&format!("a in {st}.{field}"))
                    .key("a.name")
                    .kids(vec![m("div").class("auto-row").kids(vec![
                        m("button")
                            .class("auto-name")
                            .attr("type", "button")
                            .attr("title", "edit this automation")
                            .on("click", &format!("{st}.editAutomation(a.name)"))
                            .text("(a.displayName || a.name)"),
                        m("span")
                            .class("auto-meta")
                            .show("a.displayName && a.displayName !== a.name")
                            .text("a.name"),
                        m("div")
                            .class("auto-triggers")
                            .bind("title", "a.triggerDetail")
                            .kids(vec![m("span")
                                .class("auto-chip is-trigger")
                                .for_each("t in (a.triggerLabels || [])")
                                .key("t")
                                .text("t")]),
                        m("span")
                            .class("auto-chip")
                            .show("a.stage || a.worker")
                            .attr("title", "where a run of this automation starts")
                            .text("(a.stage ? 'stage ' + a.stage : 'worker ' + a.worker)"),
                        Node::host("uiRelTime", &[])
                            .class("auto-last")
                            .bind("at", "a.lastRunIso")
                            .bind("title", "a.lastRunIso")
                            .show("a.lastRunIso"),
                        m("button")
                            .class("auto-run")
                            .attr("type", "button")
                            .attr("title", "Run now")
                            .attr("aria-label", "Run now")
                            .bind("disabled", &format!("{st}.automationBusy"))
                            .on("click", &format!("{st}.runAutomation(a.name)"))
                            .child(Node::icon("play")),
                        m("div").class("auto-switch").child(switch::switch(
                            "a.enabled",
                            &format!("{st}.toggleAutomation(a.name, a.enabled ? 'false' : 'true')"),
                            None,
                            None,
                        )),
                    ])]),
                m("p")
                    .class("auto-empty")
                    .show(&format!("{st}.{field}.length === 0"))
                    .child(lit(empty)),
            ]),
    ]
}

pub fn demo() -> Node {
    m("div")
        .class("auto-table")
        .kids(table(crate::components::samples::EXPR, "automations"))
}

pub fn register() {
    css::inject("automations-table", CSS);
}
