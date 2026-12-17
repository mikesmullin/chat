use rustex1_kit::h::{lit, m, Node};

use crate::components::page;
use crate::css;

pub const CSS: &str = r#"
:is(#sb, #home) .bn-table { display: flex; flex-direction: column; gap: 12px; }
:is(#sb, #home) .bn-head-row { display: flex; align-items: center; gap: 8px; padding: 0; }
:is(#sb, #home) .bn-head-row > i.ph { font-size: 16px; color: var(--text); }
:is(#sb, #home) .bn-head-title { flex: 1 1 auto; font-size: 15px; font-weight: 700; color: var(--text); }
:is(#sb, #home) .bn-head-count { font-size: 11px; color: var(--gray-dim); }
:is(#sb, #home) .bn-row {
  display: flex; align-items: center; gap: 10px;
  padding: 8px; border-radius: 8px; font-size: 12.5px; color: var(--fg);
}
:is(#sb, #home) .bn-row:hover { background: var(--panel-2); }
:is(#sb, #home) .bn-name {
  padding: 0; border: 0; background: transparent; color: var(--fg);
  font: inherit; font-weight: 700; cursor: pointer; min-width: 0;
  overflow: hidden; text-overflow: ellipsis; white-space: nowrap;
}
:is(#sb, #home) .bn-name:hover { color: var(--accent); }
:is(#sb, #home) .bn-meta { font-size: 11px; color: var(--gray-dim); }
:is(#sb, #home) .bn-chip {
  font-size: 10.5px; padding: 1px 8px; border-radius: 999px;
  border: 1px solid var(--border); color: var(--gray-dim); white-space: nowrap;
}
:is(#sb, #home) .bn-chip.ok {
  color: var(--accent); border-color: color-mix(in srgb, var(--accent) 50%, transparent);
}
:is(#sb, #home) .bn-chip.no {
  color: var(--danger, #d9534f); border-color: color-mix(in srgb, var(--danger, #d9534f) 45%, transparent);
}
:is(#sb, #home) .bn-empty { font-size: 12px; color: var(--gray-dim); padding: 0; }
:is(#sb, #home) .bn-rows { display: flex; flex-direction: column; gap: 2px; }
"#;

pub fn table(st: &str, field: &str) -> Vec<Node> {
    vec![
        page::title("Benchmarks", "flag-checkered").kids(vec![
            m("span")
                .class("bn-head-count")
                .text(&format!("{st}.{field}.length + ' suites'")),
        ]),
        m("div").class("bn-rows").kids(vec![m("div")
            .for_each(&format!("s in {st}.{field}"))
            .key("s.slug")
            .kids(vec![m("div").class("bn-row").kids(vec![
                m("button")
                    .class("bn-name")
                    .attr("type", "button")
                    .attr("title", "open this suite")
                    .on("click", &format!("{st}.openSuite(s.slug)"))
                    .text("s.name"),
                m("span")
                    .class("bn-meta")
                    .text("s.tasks + (s.tasks === 1 ? ' task' : ' tasks')"),
                m("span").class("bn-meta").show("s.scopeRef").text("s.scopeRef"),
                m("span")
                    .bind(
                        "class",
                        "(s.lastRun && s.lastRun.state === 'success' ? 'bn-chip ok' : (s.lastRun ? 'bn-chip no' : 'bn-chip'))",
                    )
                    .text("s.lastRun ? s.lastRun.state : 'never run'"),
                m("span")
                    .class("bn-meta")
                    .show("s.lastRun")
                    .text("s.lastRun ? s.lastRun.summary : ''"),
                m("span")
                    .class("bn-meta")
                    .text("s.runs + (s.runs === 1 ? ' run' : ' runs')"),
            ])]),
            m("p")
                .class("bn-empty")
                .show(&format!("{st}.{field}.length === 0"))
                .child(lit("No benchmark suites in this factory's definition yet.")),
        ]),
    ]
}

#[allow(dead_code)]
pub fn demo() -> Node {
    m("div")
        .class("bn-table")
        .kids(table(crate::components::samples::EXPR, "suitesSample"))
}

pub fn register() {
    css::inject("benchmarks-table", CSS);
}
