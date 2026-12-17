use rustex1_kit::h::{lit, m, Node};

use crate::components::page;
use crate::css;

pub const CSS: &str = r#"
:is(#sb, #home) .mx { display: flex; flex-direction: column; gap: 12px; }
:is(#sb, #home) .mx-head { display: flex; align-items: center; gap: 8px; padding: 0; flex-wrap: wrap; }
:is(#sb, #home) .mx-head > i.ph { font-size: 16px; color: var(--text); }
:is(#sb, #home) .mx-title { flex: 1 1 auto; font-size: 15px; font-weight: 700; color: var(--text); }
:is(#sb, #home) .mx-tabs { display: flex; gap: 4px; }
:is(#sb, #home) .mx-tab {
  padding: 3px 10px; border-radius: 999px; border: 1px solid transparent;
  background: transparent; color: var(--gray-dim); font: inherit; font-size: 11.5px; cursor: pointer;
}
:is(#sb, #home) .mx-tab:hover { color: var(--fg); }
:is(#sb, #home) .mx-tab.is-on { color: var(--fg); background: var(--panel-2); border-color: var(--border); }
:is(#sb, #home) .mx-range {
  border: 1px solid var(--border); border-radius: 999px; padding: 2px 8px;
  background: var(--panel-2); color: var(--gray); font: inherit; font-size: 11px; cursor: pointer;
}
:is(#sb, #home) .mx-cards { display: grid; grid-template-columns: repeat(auto-fit, minmax(120px, 1fr)); gap: 8px; }
:is(#sb, #home) .mx-card {
  border: 1px solid var(--border); border-radius: 10px; padding: 8px 10px;
  background: var(--panel-2); display: flex; flex-direction: column; gap: 2px; min-width: 0;
}
:is(#sb, #home) .mx-card-label { font-size: 10.5px; color: var(--gray-dim); }
:is(#sb, #home) .mx-card-value {
  font-size: 17px; font-weight: 700; color: var(--fg); font-variant-numeric: tabular-nums;
  overflow: hidden; text-overflow: ellipsis; white-space: nowrap;
}
:is(#sb, #home) .mx-table { display: flex; flex-direction: column; gap: 2px; }
:is(#sb, #home) .mx-th, :is(#sb, #home) .mx-tr {
  display: grid; grid-template-columns: minmax(0, 1.6fr) 64px 64px 70px 72px;
  gap: 8px; align-items: center; padding: 5px 8px; font-size: 11.5px;
}
:is(#sb, #home) .mx-th { color: var(--gray-dim); font-size: 10.5px; text-transform: uppercase; letter-spacing: .04em; }
:is(#sb, #home) .mx-tr { border-radius: 8px; color: var(--fg); }
:is(#sb, #home) .mx-tr:hover { background: var(--panel-2); }
:is(#sb, #home) .mx-num { color: var(--gray-dim); font-variant-numeric: tabular-nums; }
:is(#sb, #home) .mx-empty { font-size: 12px; color: var(--gray-dim); padding: 0; }
"#;

fn card(label: &str, value: &str) -> Node {
    m("div").class("mx-card").kids(vec![
        m("span").class("mx-card-label").child(lit(label)),
        m("span").class("mx-card-value").text(value),
    ])
}

/// Head (sub-tabs + range) and the counters row for the metrics page.
pub fn head(st: &str, field: &str) -> Vec<Node> {
    let t = format!("{st}.{field}");
    let tab = |label: &str, key: &str| {
        m("button")
            .class("mx-tab")
            .attr("type", "button")
            .bind(
                "class",
                &format!("('mx-tab' + ({st}.metricTab === '{key}' ? ' is-on' : ''))"),
            )
            .on("click", &format!("{st}.setMetricTab('{key}')"))
            .child(lit(label))
    };
    vec![
        page::title("Metrics", "chart-donut").kids(vec![
            m("div").class("mx-tabs").kids(vec![
                tab("Spend", "spend"),
                tab("Efficiency", "efficiency"),
                tab("Productivity", "productivity"),
                tab("Scorers", "scorers"),
                tab("Autonomy", "autonomy"),
            ]),
            m("select")
                .class("mx-range")
                .on("change", &format!("{st}.setMetricRange($event.target.value)"))
                .kids(vec![
                    m("option").attr("value", "7d").text("'Last 7 days'"),
                    m("option").attr("value", "30d").text("'Last 30 days'"),
                    m("option").attr("value", "90d").child(lit("Last 90 days")),
                ]),
        ]),
        m("div").class("mx-cards").kids(vec![
            card("total spend", &format!("'$' + {t}.totals.spend.toFixed(4)")),
            card(
                "agent spend",
                &format!("'$' + {t}.totals.agentSpend.toFixed(4)"),
            ),
            card(
                "background spend",
                &format!(
                    "'$' + ({t}.background.scoring + {t}.background.benchmarking + {t}.background.selfImprovement).toFixed(4)"
                ),
            ),
            card("runs", &format!("'' + {t}.totals.sessions")),
            card(
                "verdicts",
                &format!(
                    "'' + {t}.totals.verdicts + ' · ' + Math.round({t}.totals.passRate * 100) + '% pass'"
                ),
            ),
            card(
                "tokens",
                &format!(
                    "Math.round(({t}.totals.inputTokens + {t}.totals.outputTokens) / 1000) + 'k'"
                ),
            ),
            card("benchmark runs", &format!("'' + {t}.totals.benchmarkRuns")),
            card("suggestions", &format!("'' + {t}.totals.suggestions")),
        ]),
    ]
}

/// Spend by model, plus the scorer breakdown (the metrics page's tables).
pub fn tables(st: &str, field: &str) -> Vec<Node> {
    let t = format!("{st}.{field}");
    vec![
        m("div").class("mx-table").kids(vec![
            m("div").class("mx-th").kids(vec![
                m("span").child(lit("Model")),
                m("span").child(lit("Turns")),
                m("span").child(lit("In")),
                m("span").child(lit("Out")),
                m("span").child(lit("Spend")),
            ]),
            m("div")
                .for_each(&format!("m in {t}.byModel"))
                .key("m.model")
                .kids(vec![m("div").class("mx-tr").kids(vec![
                    m("span").text("m.model"),
                    m("span").class("mx-num").text("'' + m.turns"),
                    m("span").class("mx-num").text("Math.round(m.inputTokens / 1000) + 'k'"),
                    m("span").class("mx-num").text("Math.round(m.outputTokens / 1000) + 'k'"),
                    m("span")
                        .class("mx-num")
                        .text("'$' + m.spend.toFixed(4)"),
                ])]),
            m("p")
                .class("mx-empty")
                .show(&format!("{t}.byModel.length === 0"))
                .child(lit("No spend in this range.")),
        ]),
        m("div").class("mx-table").kids(vec![
            m("div").class("mx-th").kids(vec![
                m("span").child(lit("Scorer")),
                m("span").child(lit("Verdicts")),
                m("span").child(lit("Pass")),
                m("span").child(lit("Avg")),
                m("span").child(lit("Spend")),
            ]),
            m("div")
                .for_each(&format!("s in {t}.scorers"))
                .key("s.scorer")
                .kids(vec![m("div").class("mx-tr").kids(vec![
                    m("span").text("s.scorer"),
                    m("span").class("mx-num").text("'' + s.verdicts"),
                    m("span")
                        .class("mx-num")
                        .text("Math.round(s.passRate * 100) + '%'"),
                    m("span")
                        .class("mx-num")
                        .text("Math.round(s.avgScore * 100) / 100"),
                    m("span")
                        .class("mx-num")
                        .text("'$' + s.spend.toFixed(4)"),
                ])]),
            m("p")
                .class("mx-empty")
                .show(&format!("{t}.scorers.length === 0"))
                .child(lit("No verdicts in this range.")),
        ]),
    ]
}

#[allow(dead_code)]
pub fn demo() -> Node {
    m("div").class("mx").kids({
        let mut nodes = head(crate::components::samples::EXPR, "metricsSample");
        nodes.extend(tables(crate::components::samples::EXPR, "metricsSample"));
        nodes
    })
}

pub fn register() {
    css::inject("metrics-page", CSS);
}
