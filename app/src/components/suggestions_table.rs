use rustex1_kit::h::{lit, m, Node};

use crate::components::page;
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
  display: grid; grid-template-columns: minmax(0, 1fr) auto;
  gap: 10px; padding: 9px 8px; border-radius: 8px; align-items: start;
}
:is(#sb, #home) .sg-row:hover { background: var(--panel-2); }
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
:is(#sb, #home) .sg-empty { font-size: 12px; color: var(--gray-dim); padding: 0; }
:is(#sb, #home) .sg-rows { display: flex; flex-direction: column; gap: 2px; }
"#;

pub fn table(st: &str, field: &str, tab: &str) -> Vec<Node> {
    let rows = format!("{st}.{field}");
    vec![
        m("div").class("sg").kids(vec![
            page::title("Self-improvement", "lightbulb-filament").kids(vec![
                page::action("Run now", "play", "primary", "launch a pass now")
                    .on("click", &format!("{st}.runSelfImprovement()")),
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
            m("div").class("sg-rows").kids(vec![m("div")
                .for_each(&format!("s in {st}.suggestionRows()"))
                .key("s.id")
                .kids(vec![m("div").class("sg-row").kids(vec![
                    m("div").class("sg-main").kids(vec![
                        m("span").class("sg-name").text("s.title"),
                        m("span").class("sg-body").text("s.body"),
                        m("div").class("sg-meta").kids(vec![
                            m("span").class("sg-chip").show("s.scorer").text("s.scorer"),
                            m("span").class("sg-chip").text("s.target"),
                            m("span")
                                .class("sg-chip")
                                .show("s.fails > 0")
                                .text("s.fails + ' failing run' + (s.fails === 1 ? '' : 's')"),
                            m("span")
                                .bind(
                                    "class",
                                    "(s.status === 'approved' ? 'sg-chip ok' : (s.status === 'rejected' ? 'sg-chip no' : 'sg-chip'))",
                                )
                                .text("s.status"),
                        ]),
                    ]),
                    m("div").class("sg-actions").kids(vec![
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
                    .child(lit("Nothing here yet — press Run now to start a pass.")),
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
