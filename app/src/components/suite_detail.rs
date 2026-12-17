use rustex1_kit::h::{lit, m, Node};

use crate::components::dot_plot;
use crate::css;

pub const CSS: &str = r#"
:is(#sb, #home) .bd-page { display: flex; flex-direction: column; gap: 14px; }
:is(#sb, #home) .bd-head { display: flex; align-items: flex-start; gap: 10px; }
:is(#sb, #home) .bd-back {
  border: 1px solid var(--border); border-radius: 8px; padding: 3px 8px;
  background: var(--panel-2); color: var(--gray); font: inherit; font-size: 11px; cursor: pointer;
}
:is(#sb, #home) .bd-back:hover { color: var(--fg); border-color: var(--accent); }
:is(#sb, #home) .bd-titles { flex: 1 1 auto; min-width: 0; display: flex; flex-direction: column; gap: 2px; }
:is(#sb, #home) .bd-name { font-size: 15px; font-weight: 700; color: var(--fg); }
:is(#sb, #home) .bd-desc { font-size: 11.5px; color: var(--gray-dim); }
:is(#sb, #home) .bd-run {
  padding: 5px 14px; border: 1px solid var(--border); border-radius: 8px;
  background: var(--panel-2); color: var(--accent); font: inherit; font-size: 12px; cursor: pointer;
}
:is(#sb, #home) .bd-run:hover { border-color: var(--accent); }
:is(#sb, #home) .bd-chips { display: flex; gap: 6px; flex-wrap: wrap; }
:is(#sb, #home) .bd-chip {
  font-size: 10.5px; padding: 1px 8px; border-radius: 999px;
  border: 1px solid var(--border); color: var(--gray-dim); white-space: nowrap;
}
:is(#sb, #home) .bd-table { display: flex; flex-direction: column; gap: 2px; }
:is(#sb, #home) .bd-th, :is(#sb, #home) .bd-tr {
  display: grid; grid-template-columns: 64px minmax(0, 1fr) 48px 56px 70px 70px;
  gap: 8px; align-items: center; padding: 6px 8px; font-size: 11.5px;
}
:is(#sb, #home) .bd-th { color: var(--gray-dim); font-size: 10.5px; text-transform: uppercase; letter-spacing: .04em; }
:is(#sb, #home) .bd-tr { border-radius: 8px; color: var(--fg); }
:is(#sb, #home) .bd-tr:hover { background: var(--panel-2); }
:is(#sb, #home) .bd-num { color: var(--gray-dim); font-variant-numeric: tabular-nums; }
:is(#sb, #home) .bd-ok { color: var(--accent); }
:is(#sb, #home) .bd-no { color: var(--danger, #d9534f); }
:is(#sb, #home) .bd-empty { font-size: 12px; color: var(--gray-dim); padding: 0 8px; }
:is(#sb, #home) .bd-tasks { display: flex; flex-direction: column; gap: 2px; }
:is(#sb, #home) .bd-task { font-size: 11.5px; color: var(--gray-dim); padding: 2px 8px; }
"#;

pub fn parts(st: &str, field: &str) -> Vec<Node> {
    let s = format!("{st}.{field}");
    vec![m("div").class("bd-page").kids(vec![
        m("div").class("bd-head").kids(vec![
            m("button")
                .class("bd-back")
                .attr("type", "button")
                .on("click", &format!("{st}.closeSuite()"))
                .child(lit("back")),
            m("div").class("bd-titles").kids(vec![
                m("span").class("bd-name").text(&format!("{s}.suite.name")),
                m("span").class("bd-desc").text(&format!("{s}.suite.description")),
            ]),
            m("button")
                .class("bd-run")
                .attr("type", "button")
                .attr("title", "run every task on every configuration")
                .on("click", &format!("{st}.runSuite({st}.{field}.suite.slug)"))
                .child(lit("Run")),
        ]),
        m("div").class("bd-chips").kids(vec![
            m("span")
                .class("bd-chip")
                .text(&format!("{s}.tasks.length + ' tasks'")),
            m("span")
                .class("bd-chip")
                .text(&format!("{s}.configs.join(' · ')")),
            m("span")
                .class("bd-chip")
                .show(&format!("{s}.suite.correctnessScorer"))
                .text(&format!("'scorer ' + {s}.suite.correctnessScorer")),
        ]),
        m("div").class("bd-tasks").kids(vec![m("div")
            .for_each(&format!("t in {s}.tasks"))
            .key("t.slug")
            .kids(vec![m("div")
                .class("bd-task")
                .text("'· ' + t.title")])]),
        m("div").kids(dot_plot::parts(st, field, "Correctness per configuration")),
        m("div").class("bd-table").kids(vec![
            m("div").class("bd-th").kids(vec![
                m("span").child(lit("Run")),
                m("span").child(lit("Configuration")),
                m("span").child(lit("Pass")),
                m("span").child(lit("Correct")),
                m("span").child(lit("Run time")),
                m("span").child(lit("Cost")),
            ]),
            m("div")
                .for_each(&format!("r in {st}.resultRows()"))
                .key("r.key")
                .kids(vec![m("div").class("bd-tr").kids(vec![
                    m("span").class("bd-num").text("r.run"),
                    m("span").text("r.config"),
                    m("span")
                        .bind("class", "(r.passed === r.trials ? 'bd-ok' : 'bd-no')")
                        .text("r.passed + '/' + r.trials"),
                    m("span")
                        .class("bd-num")
                        .text("Math.round(r.correctness * 100) + '%'"),
                    m("span")
                        .class("bd-num")
                        .text("Math.round(r.durationMs / 1000) + ' s'"),
                    m("span").class("bd-num").text("'$' + r.cost.toFixed(3)"),
                ])]),
            m("p")
                .class("bd-empty")
                .show(&format!("{s}.runs.length === 0"))
                .child(lit("No runs yet — press Run.")),
        ]),
    ])]
}

#[allow(dead_code)]
pub fn demo() -> Node {
    m("div").kids(parts(crate::components::samples::EXPR, "suiteSample"))
}

pub fn register() {
    css::inject("suite-detail", CSS);
}
