use rustex1_kit::h::{lit, m, Node};

use crate::components::chart_line;
use crate::css;

pub const CSS: &str = r#"
:is(#sb, #home) .sd-page { display: flex; flex-direction: column; gap: 14px; }
:is(#sb, #home) .sd-head { display: flex; align-items: flex-start; gap: 10px; }
:is(#sb, #home) .sd-back {
  border: 1px solid var(--border); border-radius: 8px; padding: 3px 8px;
  background: var(--panel-2); color: var(--gray); font: inherit; font-size: 11px; cursor: pointer;
}
:is(#sb, #home) .sd-back:hover { color: var(--fg); border-color: var(--accent); }
:is(#sb, #home) .sd-titles { flex: 1 1 auto; min-width: 0; display: flex; flex-direction: column; gap: 2px; }
:is(#sb, #home) .sd-name { font-size: 15px; font-weight: 700; color: var(--fg); }
:is(#sb, #home) .sd-desc { font-size: 11.5px; color: var(--gray-dim); }
:is(#sb, #home) .sd-chips { display: flex; gap: 6px; flex-wrap: wrap; }
:is(#sb, #home) .sd-chip {
  font-size: 10.5px; padding: 1px 8px; border-radius: 999px;
  border: 1px solid var(--border); color: var(--gray-dim); white-space: nowrap;
}
:is(#sb, #home) .sd-cand { display: flex; align-items: center; gap: 8px; flex-wrap: wrap; }
:is(#sb, #home) .sd-cand-label { font-size: 11px; color: var(--gray-dim); }
:is(#sb, #home) .sd-cand-btn {
  max-width: 260px; overflow: hidden; text-overflow: ellipsis; white-space: nowrap;
  border: 1px solid var(--border); border-radius: 999px; padding: 2px 10px;
  background: var(--panel-2); color: var(--fg); font: inherit; font-size: 11px; cursor: pointer;
}
:is(#sb, #home) .sd-cand-btn:hover { border-color: var(--accent); color: var(--accent); }
:is(#sb, #home) .sd-table { display: flex; flex-direction: column; gap: 2px; }
:is(#sb, #home) .sd-th, :is(#sb, #home) .sd-tr {
  display: grid; grid-template-columns: minmax(0, 1.5fr) minmax(0, 2fr) 48px 96px 74px 56px;
  gap: 8px; align-items: center; padding: 6px 8px; font-size: 11.5px;
}
:is(#sb, #home) .sd-th { color: var(--gray-dim); font-size: 10.5px; text-transform: uppercase; letter-spacing: .04em; }
:is(#sb, #home) .sd-tr { border-radius: 8px; color: var(--fg); }
:is(#sb, #home) .sd-tr:hover { background: var(--panel-2); }
:is(#sb, #home) .sd-run {
  min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap;
  border: 0; background: transparent; padding: 0; text-align: left;
  color: var(--fg); font: inherit; font-size: 11.5px; cursor: pointer;
}
:is(#sb, #home) .sd-run:hover { color: var(--accent); }
:is(#sb, #home) .sd-result { color: var(--gray); min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
:is(#sb, #home) .sd-pass { color: var(--accent); }
:is(#sb, #home) .sd-fail { color: var(--danger, #d9534f); }
:is(#sb, #home) .sd-num { color: var(--gray-dim); font-variant-numeric: tabular-nums; }
:is(#sb, #home) .sd-empty { font-size: 12px; color: var(--gray-dim); padding: 0 8px; }
"#;

pub fn parts(st: &str, field: &str) -> Vec<Node> {
    let s = format!("{st}.{field}");
    vec![m("div").class("sd-page").kids(vec![
        m("div").class("sd-head").kids(vec![
            m("button")
                .class("sd-back")
                .attr("type", "button")
                .on("click", &format!("{st}.closeScorer()"))
                .child(lit("back")),
            m("div").class("sd-titles").kids(vec![
                m("span").class("sd-name").text(&format!("{s}.scorer.name")),
                m("span").class("sd-desc").text(&format!("{s}.scorer.description")),
            ]),
            m("div").class("sd-chips").kids(vec![
                m("span")
                    .class("sd-chip")
                    .text(&format!("'pass ' + {s}.scorer.passingScore")),
                m("span")
                    .class("sd-chip")
                    .text(&format!("'sample ' + Math.round({s}.scorer.samplingRate * 100) + '%'")),
                m("span")
                    .class("sd-chip")
                    .show(&format!("{s}.scorer.scopeRef"))
                    .text(&format!("{s}.scorer.scopeRef")),
                m("span")
                    .class("sd-chip")
                    .show(&format!("{s}.scorer.model"))
                    .text(&format!("{s}.scorer.model")),
            ]),
        ]),
        m("div").class("sd-cand").kids(vec![
            m("span")
                .class("sd-cand-label")
                .show(&format!("{s}.candidates.length > 0"))
                .child(lit("score a run:")),
            m("span")
                .class("sd-cand-label")
                .show(&format!("{s}.candidates.length === 0"))
                .child(lit("every finished run has a verdict")),
            m("div")
                .for_each(&format!("c in {s}.candidates"))
                .key("c.sessionId")
                .kids(vec![m("button")
                    .class("sd-cand-btn")
                    .attr("type", "button")
                    .attr("title", "judge this run")
                    .on("click", &format!("{st}.scoreRun({st}.{field}.scorer.slug, c.sessionId)"))
                    .text("c.title")]),
        ]),
        chart_line::chart(st, field, "Pass rate and cost"),
        m("div").class("sd-table").kids(vec![
            m("div").class("sd-th").kids(vec![
                m("span").child(lit("Run")),
                m("span").child(lit("Result")),
                m("span").child(lit("Score")),
                m("span").child(lit("Classification")),
                m("span").child(lit("Run time")),
                m("span").child(lit("Cost")),
            ]),
            m("div")
                .for_each(&format!("v in {s}.verdicts"))
                .key("v.id")
                .kids(vec![m("div").class("sd-tr").kids(vec![
                    m("button")
                        .class("sd-run")
                        .attr("type", "button")
                        .attr("title", "open the run this verdict judges")
                        .on("click", &format!("$store.live.openSession(v.sourceSession)"))
                        .text("v.sourceTitle || v.sourceSession"),
                    m("span").class("sd-result").attr("title", "v.result").text("v.result"),
                    m("span")
                        .class("sd-num")
                        .text("Math.round(v.score * 100) / 100"),
                    m("span")
                        .bind("class", "(v.passed ? 'sd-pass' : 'sd-fail')")
                        .text("v.classification"),
                    m("span").class("sd-num").text("Math.round(v.durationMs) + ' ms'"),
                    m("span").class("sd-num").text("'$' + v.cost.toFixed(2)"),
                ])]),
            m("p")
                .class("sd-empty")
                .show(&format!("{s}.verdicts.length === 0"))
                .child(lit("No verdicts yet.")),
        ]),
    ])]
}

#[allow(dead_code)]
pub fn demo() -> Node {
    m("div").kids(parts(crate::components::samples::EXPR, "scorerSample"))
}

pub fn register() {
    css::inject("scorer-detail", CSS);
}
