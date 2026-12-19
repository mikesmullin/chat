use rustex1_kit::h::{lit, m, Node};

use crate::components::{dropdown, page};
use crate::css;

pub const CSS: &str = r#"
:is(#sb, #home) .sg { display: flex; flex-direction: column; gap: 12px; }
:is(#sb, #home) .sg-head { display: flex; align-items: center; gap: 8px; padding: 0; }
:is(#sb, #home) .sg-head > i.ph { font-size: 16px; color: var(--text); }
:is(#sb, #home) .sg-title { flex: 1 1 auto; font-size: 15px; font-weight: 700; color: var(--text); }
:is(#sb, #home) .sg-btn {
  padding: 5px 12px; border: 1px solid var(--border); border-radius: 8px;
  background: var(--panel-2); color: var(--gray); font: inherit; font-size: 12px; cursor: pointer;
}
:is(#sb, #home) .sg-btn:hover { color: var(--fg); border-color: var(--accent); }
:is(#sb, #home) .sg-btn.primary {
  color: var(--accent); border-color: color-mix(in srgb, var(--accent) 50%, transparent);
}
:is(#sb, #home) .sg-form {
  display: flex; flex-direction: column; gap: 8px; padding: 10px 12px;
  border: 1px solid var(--border); border-radius: 10px; background: var(--panel-2);
}
:is(#sb, #home) .sg-form-row { display: flex; align-items: center; gap: 10px; }
:is(#sb, #home) .sg-form-label { font-size: 12px; color: var(--gray); min-width: 64px; }
:is(#sb, #home) .sg-form-actions { display: flex; gap: 6px; }
:is(#sb, #home) .sg-tabs { display: flex; gap: 4px; padding: 0; }
:is(#sb, #home) .sg-tab {
  padding: 3px 10px; border-radius: 999px; border: 1px solid transparent;
  background: transparent; color: var(--gray-dim); font: inherit; font-size: 11.5px; cursor: pointer;
}
:is(#sb, #home) .sg-tab:hover { color: var(--fg); }
:is(#sb, #home) .sg-tab.is-on {
  color: var(--fg); background: var(--panel-2); border-color: var(--border);
}
:is(#sb, #home) .sg-row {
  display: grid; grid-template-columns: minmax(0, 1fr) minmax(0, 1fr) auto;
  gap: 10px; padding: 9px 8px; border-radius: 8px; align-items: start;
}
:is(#sb, #home) .sg-row:hover { background: var(--panel-2); }
:is(#sb, #home) .sg-cols {
  display: grid; grid-template-columns: minmax(0, 1fr) minmax(0, 1fr) auto;
  gap: 10px; padding: 0 8px 2px;
  font-size: 10.5px; color: var(--gray-dim); text-transform: uppercase; letter-spacing: .04em;
}
:is(#sb, #home) .sg-main { display: flex; flex-direction: column; gap: 3px; min-width: 0; }
:is(#sb, #home) .sg-name { font-size: 12.5px; font-weight: 700; color: var(--fg); }
:is(#sb, #home) .sg-body { font-size: 11.5px; color: var(--gray-dim); }
:is(#sb, #home) .sg-meta { display: flex; gap: 6px; flex-wrap: wrap; align-items: center; }
:is(#sb, #home) .sg-chip {
  font-size: 10px; padding: 1px 7px; border-radius: 999px;
  border: 1px solid var(--border); color: var(--gray-dim); white-space: nowrap;
}
:is(#sb, #home) .sg-chip.ok {
  color: var(--accent); border-color: color-mix(in srgb, var(--accent) 50%, transparent);
}
:is(#sb, #home) .sg-chip.no {
  color: var(--danger, #d9534f); border-color: color-mix(in srgb, var(--danger, #d9534f) 45%, transparent);
}
:is(#sb, #home) .sg-actions { display: flex; gap: 6px; }
:is(#sb, #home) .sg-act {
  border: 1px solid var(--border); border-radius: 8px; padding: 3px 9px;
  background: transparent; color: var(--gray); font: inherit; font-size: 11px; cursor: pointer;
}
:is(#sb, #home) .sg-act:hover { color: var(--fg); border-color: var(--accent); }
:is(#sb, #home) .sg-act.cycle { color: var(--accent); border-color: color-mix(in srgb, var(--accent) 40%, transparent); }
:is(#sb, #home) .sg-empty { font-size: 12px; color: var(--gray-dim); padding: 0; }
:is(#sb, #home) .sg-rows { display: flex; flex-direction: column; gap: 2px; }
"#;

pub fn table(st: &str, field: &str, tab: &str) -> Vec<Node> {
    let rows = format!("{st}.{field}");
    vec![
        m("div").class("sg").kids(vec![
            page::title("Self-improvement", "lightbulb-filament").kids(vec![
                page::action("Configure", "gear", "", "choose the agent that runs the pass")
                    .on("click", &format!("{st}.toggleSiForm()")),
                page::action("Run now", "play", "primary", "launch a pass now")
                    .on("click", &format!("{st}.runSelfImprovement()")),
            ]),
            m("div")
                .class("sg-form")
                .show(&format!("{st}.siFormOpen"))
                .kids(vec![
                    m("div").class("sg-form-row").kids(vec![
                        m("span").class("sg-form-label").child(lit("SI agent")),
                        dropdown::picker(
                            "'si-agent'",
                            &format!("{st}.siAgentDraft"),
                            "robot",
                            "'—'",
                            &format!("{st}.siWorkers"),
                            "w",
                            "w.name",
                            "w.name",
                            "'si-w:' + w.name",
                            &{
                                let st = st.to_string();
                                move |v| format!("{st}.setSiAgentDraft({v})")
                            },
                        ),
                    ]),
                    m("div").class("sg-form-actions").kids(vec![
                        m("button")
                            .class("sg-btn primary")
                            .attr("type", "button")
                            .on("click", &format!("{st}.saveSiAgent()"))
                            .child(lit("save")),
                        m("button")
                            .class("sg-btn")
                            .attr("type", "button")
                            .on("click", &format!("{st}.toggleSiForm()"))
                            .child(lit("cancel")),
                    ]),
                ]),
            m("div").class("sg-tabs").kids(vec![
                m("button")
                    .class("sg-tab")
                    .attr("type", "button")
                    .bind(
                        "class",
                        &format!("('sg-tab' + ({st}.{tab} === 'review' ? ' is-on' : ''))"),
                    )
                    .on("click", &format!("{st}.setSuggestionTab('review')"))
                    .child(lit("In review")),
                m("button")
                    .class("sg-tab")
                    .attr("type", "button")
                    .bind(
                        "class",
                        &format!("('sg-tab' + ({st}.{tab} === 'approved' ? ' is-on' : ''))"),
                    )
                    .on("click", &format!("{st}.setSuggestionTab('approved')"))
                    .child(lit("Approved")),
                m("button")
                    .class("sg-tab")
                    .attr("type", "button")
                    .bind(
                        "class",
                        &format!("('sg-tab' + ({st}.{tab} === 'rejected' ? ' is-on' : ''))"),
                    )
                    .on("click", &format!("{st}.setSuggestionTab('rejected')"))
                    .child(lit("Rejected")),
            ]),
            m("div").class("sg-rows").kids(vec![
                m("div")
                    .class("sg-cols")
                    .kids(vec![
                        m("span").child(lit("problem")),
                        m("span").child(lit("suggestion")),
                        m("span").child(lit("actions")),
                    ]),
                m("div")
                .for_each(&format!("s in {st}.{field}"))
                .key("s.id")
                .kids(vec![m("div").class("sg-row").kids(vec![
                    m("div").class("sg-main").kids(vec![
                        m("span").class("sg-name").text("s.problem"),
                        m("div").class("sg-meta").kids(vec![
                            m("span")
                                .bind(
                                    "class",
                                    "(s.status === 'approved' ? 'sg-chip ok' : (s.status === 'rejected' ? 'sg-chip no' : 'sg-chip'))",
                                )
                                .text("s.status"),
                        ]),
                    ]),
                    m("div").class("sg-main").kids(vec![
                        m("span").class("sg-body").text("s.solution"),
                    ]),
                    m("div").class("sg-actions").kids(vec![
                        m("button")
                            .class("sg-act cycle")
                            .attr("type", "button")
                            .on("click", &format!("{st}.cycleSuggestion(s.id)"))
                            .child(lit("cycle")),
                        m("button")
                            .class("sg-act")
                            .attr("type", "button")
                            .show("s.status !== 'approved'")
                            .on("click", &format!("{st}.setSuggestion(s.id, 'approved')"))
                            .child(lit("approve")),
                        m("button")
                            .class("sg-act")
                            .attr("type", "button")
                            .show("s.status !== 'rejected'")
                            .on("click", &format!("{st}.setSuggestion(s.id, 'rejected')"))
                            .child(lit("reject")),
                    ]),
                ])]),
                m("p")
                    .class("sg-empty")
                    .show(&format!("{rows}.length === 0"))
                    .child(lit("Nothing here yet — configure an SI agent, then press Run now.")),
            ]),
        ]),
    ]
}

#[allow(dead_code)]
pub fn demo() -> Node {
    m("div").kids(table(
        crate::components::samples::EXPR,
        "suggestionsSample",
        "suggestionTab",
    ))
}

pub fn register() {
    css::inject("suggestions-table", CSS);
}