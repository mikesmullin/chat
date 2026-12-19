use rustex1_kit::h::{lit, m, Node};

use crate::components::{dropdown, meter_bar, page};
use crate::css;

pub const CSS: &str = r#"
:is(#sb, #home) .sg { display: flex; flex-direction: column; gap: 12px; min-width: 0; width: 100%; container-type: inline-size; }
:is(#sb, #home) .sg-form-row { display: flex; align-items: center; gap: 10px; }
:is(#sb, #home) .sg-form-label { font-size: 12px; color: var(--muted); min-width: 64px; }
:is(#sb, #home) .sg-form-actions { display: flex; gap: 8px; }
:is(#sb, #home) .sg-count { margin-left: 6px; opacity: .6; font-variant-numeric: tabular-nums; }
:is(#sb, #home) :is(.sg-cols, .sg-row) {
  display: grid; grid-template-columns: minmax(0, 1fr) minmax(0, 1.4fr) auto; gap: 8px 16px; align-items: start;
}
:is(#sb, #home) .sg-row { padding: 10px 0; border-top: 1px solid var(--border); font-size: 12px; color: var(--muted); }
:is(#sb, #home) .sg-cols { padding: 0; font-size: 11px; color: var(--gray-dim); }
:is(#sb, #home) .sg-main { display: flex; flex-direction: column; align-items: flex-start; gap: 6px; min-width: 0; }
:is(#sb, #home) .sg-name { font-size: 12.5px; font-weight: 500; color: var(--text); line-height: 1.5; }
:is(#sb, #home) .sg-body { font-size: 12px; color: var(--muted); line-height: 1.5; }
:is(#sb, #home) .sg-chip {
  display: inline-flex; align-items: center; font-size: 11px; padding: 1px 8px; border-radius: 999px;
  border: 1px solid var(--border); color: var(--gray-dim); white-space: nowrap; text-transform: capitalize;
}
:is(#sb, #home) .sg-chip.ok { color: var(--ok); border-color: color-mix(in srgb, var(--ok) 40%, transparent); }
:is(#sb, #home) .sg-chip.no { color: var(--err); border-color: color-mix(in srgb, var(--err) 40%, transparent); }
:is(#sb, #home) .sg-actions { display: flex; gap: 6px; flex-wrap: wrap; justify-content: flex-end; }
:is(#sb, #home) .sg-act {
  display: inline-flex; align-items: center; gap: 5px; padding: 4px 8px; border: 1px solid var(--border); border-radius: 8px;
  background: var(--panel-2); color: var(--muted); font: inherit; font-size: 12px; cursor: pointer; white-space: nowrap;
}
:is(#sb, #home) .sg-act .ph { font-size: 13px; line-height: 1; }
:is(#sb, #home) .sg-act:hover { color: var(--text); border-color: var(--accent); }
:is(#sb, #home) .sg-act.cycle { color: var(--accent); border-color: color-mix(in srgb, var(--accent) 50%, transparent); }
:is(#sb, #home) .sg-act.reject:hover { color: var(--err); border-color: color-mix(in srgb, var(--err) 50%, transparent); }
:is(#sb, #home) .sg-empty { display: flex; flex-direction: column; align-items: center; gap: 4px; padding: 22px 0 16px; text-align: center; }
:is(#sb, #home) .sg-empty .ph { font-size: 22px; line-height: 1; color: var(--gray-dim); margin-bottom: 4px; }
:is(#sb, #home) .sg-empty-title { font-size: 13px; font-weight: 600; color: var(--muted); }
:is(#sb, #home) .sg-empty-hint { font-size: 12px; color: var(--gray-dim); }
@container (max-width: 640px) {
  :is(#sb, #home) :is(.sg-cols, .sg-row) { grid-template-columns: minmax(0, 1fr); }
  :is(#sb, #home) .sg-cols { display: none; }
  :is(#sb, #home) .sg-actions { justify-content: flex-start; }
}
"#;

fn tab(st: &str, tab: &str, key: &str, label: &str) -> Node {
    m("button")
        .attr("type", "button")
        .bind(
            "class",
            &format!("'mx-tab' + ({st}.{tab} === '{key}' ? ' is-on' : '')"),
        )
        .on("click", &format!("{st}.setSuggestionTab('{key}')"))
        .kids(vec![
            m("span").child(lit(label)),
            m("span")
                .class("sg-count")
                .text(&format!("'' + ({st}.suggestionCounts.{key} || 0)")),
        ])
}

pub fn table(st: &str, field: &str, tab_field: &str) -> Vec<Node> {
    let rows = format!("{st}.{field}");
    let tab_expr = format!("{st}.{tab_field}");
    vec![m("div").class("sg").kids({
        let mut kids = vec![page::title("Self-improvement", "lightbulb-filament").kids(vec![
            page::action("Configure", "gear", "", "choose the agent that runs the pass")
                .on("click", &format!("{st}.toggleSiForm()")),
            page::action("Run now", "play", "primary", "launch a pass now")
                .on("click", &format!("{st}.runSelfImprovement()")),
        ])];
        kids.extend(meter_bar::parts(st, "suggestionCounts"));
        kids.push(
            m("div")
                .class("vp")
                .show(&format!("{st}.siFormOpen"))
                .kids(vec![
                    m("span").class("vp-title").child(lit("Self-improvement agent")),
                    m("div").class("sg-form-row").kids(vec![
                        m("span").class("sg-form-label").child(lit("Agent")),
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
                        page::action("Save", "check", "primary", "save the SI agent")
                            .on("click", &format!("{st}.saveSiAgent()")),
                        page::action("Cancel", "x", "", "discard changes")
                            .on("click", &format!("{st}.toggleSiForm()")),
                    ]),
                ]),
        );
        kids.push(m("div").class("mx-tabs").kids(vec![
            tab(st, tab_field, "review", "In review"),
            tab(st, tab_field, "approved", "Approved"),
            tab(st, tab_field, "rejected", "Rejected"),
        ]));
        kids.push(m("div").class("vp").kids(vec![
            m("div")
                .class("sg-cols")
                .show(&format!("{rows}.length > 0"))
                .kids(vec![
                    m("span").child(lit("Problem")),
                    m("span").child(lit("Suggestion")),
                    m("span").child(lit("Actions")),
                ]),
            m("div")
                .class("sg-row")
                .for_each(&format!("s in {rows}"))
                .key("s.id")
                .kids(vec![
                    m("div").class("sg-main").kids(vec![
                        m("span").class("sg-name").text("s.problem"),
                        m("span")
                            .bind(
                                "class",
                                "(s.status === 'approved' ? 'sg-chip ok' : (s.status === 'rejected' ? 'sg-chip no' : 'sg-chip'))",
                            )
                            .text("s.status"),
                    ]),
                    m("span").class("sg-body").text("s.solution"),
                    m("div").class("sg-actions").kids(vec![
                        m("button")
                            .class("sg-act cycle")
                            .attr("type", "button")
                            .on("click", &format!("{st}.cycleSuggestion(s.id)"))
                            .kids(vec![Node::icon("arrows-clockwise"), m("span").child(lit("Cycle"))]),
                        m("button")
                            .class("sg-act")
                            .attr("type", "button")
                            .show("s.status !== 'approved'")
                            .on("click", &format!("{st}.setSuggestion(s.id, 'approved')"))
                            .kids(vec![Node::icon("check"), m("span").child(lit("Approve"))]),
                        m("button")
                            .class("sg-act reject")
                            .attr("type", "button")
                            .show("s.status !== 'rejected'")
                            .on("click", &format!("{st}.setSuggestion(s.id, 'rejected')"))
                            .kids(vec![Node::icon("x"), m("span").child(lit("Reject"))]),
                    ]),
                ]),
            m("div")
                .class("sg-empty")
                .show(&format!("{rows}.length === 0"))
                .kids(vec![
                    Node::icon("lightbulb"),
                    m("span").class("sg-empty-title").text(&format!(
                        "({tab_expr} === 'approved' ? 'Nothing approved yet' : ({tab_expr} === 'rejected' ? 'Nothing rejected' : 'Nothing in review'))"
                    )),
                    m("span")
                        .class("sg-empty-hint")
                        .show(&format!("{tab_expr} === 'review'"))
                        .child(lit("Configure an SI agent, then press Run now.")),
                ]),
        ]));
        kids
    })]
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
