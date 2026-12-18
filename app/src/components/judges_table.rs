use rustex1_kit::h::{lit, m, Node};

use crate::components::page;
use crate::css;

pub const CSS: &str = r#"
:is(#sb, #home) .sc-table { display: flex; flex-direction: column; gap: 12px; }
:is(#sb, #home) .sc-head-row { display: flex; align-items: center; gap: 8px; padding: 0; }
:is(#sb, #home) .sc-head-row > i.ph { font-size: 16px; color: var(--text); }
:is(#sb, #home) .sc-head-title { flex: 1 1 auto; font-size: 15px; font-weight: 700; color: var(--text); }
:is(#sb, #home) .sc-head-count { font-size: 11px; color: var(--gray-dim); }
:is(#sb, #home) .sc-row {
  display: flex; align-items: center; gap: 10px;
  padding: 8px; border-radius: 8px; font-size: 12.5px; color: var(--fg);
}
:is(#sb, #home) .sc-row:hover { background: var(--panel-2); }
:is(#sb, #home) .sc-name {
  flex: 0 1 auto; min-width: 0; padding: 0; border: 0; background: transparent;
  color: var(--fg); font: inherit; font-weight: 700; cursor: pointer;
  overflow: hidden; text-overflow: ellipsis; white-space: nowrap;
}
:is(#sb, #home) .sc-name:hover { color: var(--accent); }
:is(#sb, #home) .sc-meta { color: var(--gray-dim); font-size: 11px; }
:is(#sb, #home) .sc-chip {
  font-size: 10.5px; padding: 1px 8px; border-radius: 999px;
  border: 1px solid var(--border); color: var(--gray-dim); white-space: nowrap;
}
:is(#sb, #home) .sc-chip.is-good {
  color: var(--accent); border-color: color-mix(in srgb, var(--accent) 50%, transparent);
}
:is(#sb, #home) .sc-chip.is-bad {
  color: var(--danger, #d9534f); border-color: color-mix(in srgb, var(--danger, #d9534f) 45%, transparent);
}
:is(#sb, #home) .sc-pct { margin-left: auto; font-size: 11px; color: var(--gray-dim); }
:is(#sb, #home) .sc-empty { font-size: 12px; color: var(--gray-dim); padding: 0; }
:is(#sb, #home) .sc-rows { display: flex; flex-direction: column; gap: 2px; }
"#;

pub fn table(st: &str, field: &str) -> Vec<Node> {
    vec![
        page::title("Judges", "gavel").kids(vec![
            m("span")
                .class("sc-head-count")
                .text(&format!("{st}.{field}.length + ' configured'")),
        ]),
        m("div").class("sc-rows").kids(vec![m("div")
            .for_each(&format!("s in {st}.{field}"))
            .key("s.slug")
            .kids(vec![m("div")
                .class("sc-row")
                .kids(vec![
                    m("button")
                        .class("sc-name")
                        .attr("type", "button")
                        .attr("title", "open this judge")
                        .on("click", &format!("{st}.openJudge(s.slug)"))
                        .text("s.name"),
                    m("span")
                        .class("sc-meta")
                        .text("s.stats.judgements + (s.stats.judgements === 1 ? ' classification' : ' classifications')"),
                    m("span").class("sc-meta").show("s.scopeRef").text("s.scopeRef"),
                    m("span").class("sc-chip").text("'pass ' + s.passingScore"),
                    m("span")
                        .class("sc-chip")
                        .text("'sample ' + Math.round(s.samplingRate * 100) + '%'"),
                    m("span")
                        .class("sc-chip")
                        .show("s.selfImprovement")
                        .text("'self-improve'"),
                    m("span").class("sc-pct").text(
                        "s.stats.judgements > 0 ? Math.round(s.stats.passRate * 100) + '% pass' : 'no judgements'",
                    ),
                ])]),
            m("p")
                .class("sc-empty")
                .show(&format!("{st}.{field}.length === 0"))
                .child(lit("No judges in this factory's definition yet.")),
        ]),
    ]
}

#[allow(dead_code)]
pub fn demo() -> Node {
    m("div")
        .class("sc-table")
        .kids(table(crate::components::samples::EXPR, "judgesSample"))
}

pub fn register() {
    css::inject("judges-table", CSS);
}
