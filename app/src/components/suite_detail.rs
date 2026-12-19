use rustex1_kit::h::{lit, m, Node};

use crate::components::{dot_plot, dropdown};
use crate::css;

pub const CSS: &str = r#"
:is(#sb, #home) .bd-page { display: flex; flex-direction: column; gap: 14px; }
:is(#sb, #home) .bd-head { display: flex; align-items: flex-start; gap: 10px; }
:is(#sb, #home) .bd-back, :is(#sb, #home) .bd-edit {
  border: 1px solid var(--border); border-radius: 8px; padding: 3px 8px;
  background: var(--panel-2); color: var(--gray); font: inherit; font-size: 11px; cursor: pointer;
}
:is(#sb, #home) .bd-back:hover, :is(#sb, #home) .bd-edit:hover { color: var(--fg); border-color: var(--accent); }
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
:is(#sb, #home) .bd-tasks { display: flex; flex-direction: column; gap: 2px; }
:is(#sb, #home) .bd-task { font-size: 11.5px; color: var(--gray-dim); padding: 2px 8px; }
:is(#sb, #home) .bd-controls { display: flex; align-items: center; gap: 6px; flex-wrap: wrap; }
:is(#sb, #home) .bd-select {
  width: auto;
  border: 1px solid var(--border); border-radius: 7px; background: var(--panel-2);
  color: var(--fg); font: inherit; font-size: 11.5px; padding: 3px 6px;
}
:is(#sb, #home) .bd-word { font-size: 11px; color: var(--gray-dim); }
:is(#sb, #home) .bd-warn {
  display: flex; flex-direction: column; gap: 2px; padding: 8px 10px;
  border: 1px solid color-mix(in srgb, var(--danger, #d9534f) 40%, transparent);
  border-radius: 8px; background: color-mix(in srgb, var(--danger, #d9534f) 8%, transparent);
}
:is(#sb, #home) .bd-warn-title { font-size: 11.5px; font-weight: 600; color: var(--fg); }
:is(#sb, #home) .bd-warn-line { font-size: 11px; color: var(--gray-dim); }
:is(#sb, #home) .bd-table { display: flex; flex-direction: column; gap: 2px; }
:is(#sb, #home) .bd-tr {
  display: flex; gap: 8px; align-items: center; padding: 6px 8px; font-size: 11.5px;
  border-radius: 8px; color: var(--fg);
}
:is(#sb, #home) .bd-tr:hover { background: var(--panel-2); }
:is(#sb, #home) .bd-th { color: var(--gray-dim); font-size: 10.5px; text-transform: uppercase; letter-spacing: .04em; }
:is(#sb, #home) .bd-cell { flex: 1 1 0; min-width: 64px; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
:is(#sb, #home) .bd-cell.name { flex: 2 1 0; min-width: 140px; display: flex; align-items: center; gap: 6px; }
:is(#sb, #home) .bd-group { cursor: pointer; }
:is(#sb, #home) .bd-chevron { color: var(--gray-dim); font-size: 12px; line-height: 1; flex: 0 0 auto; }
:is(#sb, #home) .bd-num { color: var(--gray-dim); font-variant-numeric: tabular-nums; }
:is(#sb, #home) .bd-empty { font-size: 12px; color: var(--gray-dim); padding: 0 8px; }
:is(#sb, #home) .bd-trials { display: flex; flex-direction: column; gap: 2px; margin-left: 10px; padding: 2px 8px 8px 16px; border-left: 1px solid var(--border); }
:is(#sb, #home) .bd-trial { display: flex; gap: 10px; align-items: center; font-size: 11px; color: var(--gray-dim); padding: 3px 6px; border-radius: 6px; cursor: pointer; }
:is(#sb, #home) .bd-trial:hover { background: var(--panel-2); color: var(--fg); }
:is(#sb, #home) .bd-trial-ex { flex: 0 0 auto; color: var(--fg); }
:is(#sb, #home) .bd-trial-agent { flex: 1 1 auto; }
:is(#sb, #home) .bd-trial-state { flex: 0 0 auto; }
:is(#sb, #home) .bd-trial-session { flex: 0 0 auto; margin-left: auto; display: inline-flex; align-items: center; gap: 4px; color: var(--accent); white-space: nowrap; }
"#;

fn agg_dropdown(st: &str, axis: &str) -> Node {
    let key = format!("'bench-{axis}-agg'");
    let field = if axis == "x" { "benchXAgg" } else { "benchYAgg" };
    let current = format!("{st}.{field}");
    let axis_s = axis.to_string();
    let item_key = format!("'{axis}:' + a");
    dropdown::picker(
        &key,
        &current,
        "arrows-down-up",
        "'mean'",
        "['min','max','mean','median','95p']",
        "a",
        "a",
        "a",
        &item_key,
        &move |v| format!("{st}.setBenchAgg('{axis_s}', {v})"),
    )
}

fn factor_dropdown(st: &str, axis: &str) -> Node {
    let key = format!("'bench-{axis}-factor'");
    let field = if axis == "x" { "benchXFactor" } else { "benchYFactor" };
    let current = format!("{st}.{field}");
    let list = format!("{st}.benchFactors");
    let axis_s = axis.to_string();
    let st_s = st.to_string();
    let item_key = format!("'{axis}:' + f.id");
    dropdown::picker(
        &key,
        &current,
        "list-bullets",
        "'overall'",
        &list,
        "f",
        "f.id",
        "f.label",
        &item_key,
        &move |v| format!("{st_s}.setBenchFactor('{axis_s}', {v})"),
    )
}

pub fn parts(st: &str, field: &str) -> Vec<Node> {
    let detail = format!("{st}.{field}");
    let bm = format!("{detail}.benchmark");
    let runs = format!("{detail}.runs");
    let plot = format!("{st}.benchPlot");
    vec![m("div").class("bd-page").kids(vec![
        m("div").class("bd-head").kids(vec![
            m("div").class("bd-titles").kids(vec![
                m("span").class("bd-name").text(&format!("{bm}.name")),
                m("span").class("bd-desc").text(&format!("{bm}.description")),
            ]),
            m("button")
                .class("bd-edit")
                .attr("type", "button")
                .attr("title", "edit this benchmark")
                .on("click", &format!("{st}.editBenchmark()"))
                .child(lit("Edit")),
            m("button")
                .class("bd-run")
                .attr("type", "button")
                .attr("title", "run every configuration on every exercise")
                .on("click", &format!("{st}.runBenchmark()"))
                .child(lit("Run")),
        ]),
        m("div").class("bd-chips").kids(vec![
            m("span")
                .class("bd-chip")
                .text(&format!("({detail}.exercises || []).length + ' exercises'")),
            m("span").class("bd-chip").text(&format!("({bm}.judges || []).join(' · ')")),
            m("span")
                .class("bd-chip")
                .text(&format!("({bm}.configs || []).length + ' configurations'")),
            m("span")
                .class("bd-chip")
                .text(&format!("'trials: ' + ({bm}.trials || 1)")),
        ]),
        m("div").class("bd-tasks").kids(vec![m("div")
            .for_each(&format!("e in ({detail}.exercises || [])"))
            .key("e.slug")
            .kids(vec![m("div")
                .class("bd-task")
                .text("'· ' + e.name + (e.prompt ? ' — ' + e.prompt : '')")])]),
        m("div").class("bd-controls").kids(vec![
            agg_dropdown(st, "x"),
            m("span").class("bd-word").child(lit("of")),
            factor_dropdown(st, "x"),
            m("span").class("bd-word").child(lit("vs")),
            agg_dropdown(st, "y"),
            m("span").class("bd-word").child(lit("of")),
            factor_dropdown(st, "y"),
        ]),
        m("div").child(dot_plot::mount(&plot)),
        m("div")
            .class("bd-warn")
            .show(&format!("({st}.benchIncomplete || []).length > 0"))
            .kids(vec![
                m("span")
                    .class("bd-warn-title")
                    .child(lit("Some plotted results are incomplete")),
                m("div")
                    .for_each(&format!("w in ({st}.benchIncomplete || [])"))
                    .key("$index")
                    .kids(vec![m("span").class("bd-warn-line").text("w")]),
            ]),
        m("div").class("bd-table").kids(vec![
            m("div").class("bd-tr bd-th").kids(vec![
                m("span").class("bd-cell name").child(lit("Configuration")),
                m("span")
                    .class("bd-cell")
                    .for_each(&format!("j in ({bm}.judges || [])"))
                    .key("j")
                    .text("j"),
                m("span").class("bd-cell").child(lit("Overall")),
                m("span").class("bd-cell").child(lit("Trials")),
            ]),
            m("div")
                .for_each(&format!("r in ({st}.benchRows || [])"))
                .key("r.key")
                .kids(vec![
                    m("div")
                        .class("bd-tr bd-group")
                        .on("click", &format!("{st}.toggleBenchConfig(r.config)"))
                        .kids(vec![
                            m("span").class("bd-cell name").kids(vec![
                                Node::icon_dyn("(r.open ? 'caret-down' : 'caret-right')")
                                    .class("bd-chevron"),
                                m("span").text("r.config"),
                            ]),
                            m("span")
                                .class("bd-cell bd-num")
                                .for_each("c in r.cells")
                                .key("c.key")
                                .text("c.text"),
                            m("span").class("bd-cell bd-num").text("r.overallText"),
                            m("span").class("bd-cell bd-num").text("r.trialsText"),
                        ]),
                    m("div").class("bd-trials").show("r.open").kids(vec![m("div")
                        .for_each("t in r.trials")
                        .key("t.key")
                        .kids(vec![m("div")
                            .class("bd-trial")
                            .on("click", &format!("{st}.openSession(t.session)"))
                            .kids(vec![
                                m("span").class("bd-trial-ex").text("t.exercise"),
                                m("span").class("bd-trial-agent").text("t.agent"),
                                m("span").class("bd-trial-state").text("t.state"),
                                m("span").class("bd-num").text("t.value"),
                                m("span").class("bd-trial-session").kids(vec![
                                    Node::icon("chat-circle"),
                                    m("span").text("'chat ' + t.sessionText"),
                                ]),
                            ])])]),
                ]),
            m("p")
                .class("bd-empty")
                .show(&format!("({runs} || []).length === 0"))
                .child(lit("No runs yet — press Run.")),
        ]),
    ])]
}

pub fn register() {
    css::inject("suite-detail", CSS);
}
