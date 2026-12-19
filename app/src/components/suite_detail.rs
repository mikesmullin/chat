use rustex1_kit::h::{lit, m, Node};

use crate::components::{dot_plot, dropdown, page};
use crate::css;

pub const CSS: &str = r#"
:is(#sb, #home) .bd-page { display: flex; flex-direction: column; gap: 12px; width: 100%; max-width: 960px; margin: 0 auto; min-width: 0; container-type: inline-size; }
:is(#sb, #home) .bd-desc { margin: 0; font-size: 12.5px; color: var(--muted); }
:is(#sb, #home) .bd-chips { display: flex; gap: 6px; flex-wrap: wrap; }
:is(#sb, #home) .bd-chip {
  display: inline-flex; align-items: center; gap: 5px; padding: 2px 10px; border-radius: 999px;
  border: 1px solid var(--border); color: var(--muted); font-size: 11.5px; white-space: nowrap;
}
:is(#sb, #home) .bd-chip .ph { font-size: 12px; line-height: 1; color: var(--gray-dim); }
:is(#sb, #home) .bd-ex { display: flex; flex-direction: column; gap: 3px; padding: 9px 0; border-top: 1px solid var(--border); }
:is(#sb, #home) .bd-ex-name { font-size: 12.5px; font-weight: 600; color: var(--text); }
:is(#sb, #home) .bd-ex-prompt { font-size: 12px; color: var(--muted); line-height: 1.5; display: -webkit-box; -webkit-line-clamp: 2; -webkit-box-orient: vertical; overflow: hidden; }
:is(#sb, #home) .bd-controls {
  display: flex; align-items: center; gap: 6px; flex-wrap: wrap;
  padding: 8px 0; border-block: 1px solid var(--border);
}
:is(#sb, #home) .bd-controls > i { font-size: 15px; color: var(--gray-dim); margin-right: 2px; }
:is(#sb, #home) .bd-word { font-size: 12px; color: var(--gray-dim); }
:is(#sb, #home) .bd-warn {
  display: flex; flex-direction: column; gap: 4px; padding: 10px 14px;
  border: 1px solid color-mix(in srgb, var(--pastel-amber) 35%, transparent);
  border-radius: 12px; background: color-mix(in srgb, var(--pastel-amber) 7%, transparent);
}
:is(#sb, #home) .bd-warn-title { display: flex; align-items: center; gap: 6px; font-size: 12px; font-weight: 600; color: var(--pastel-amber); }
:is(#sb, #home) .bd-warn-line { font-size: 11.5px; color: var(--muted); }
:is(#sb, #home) .bd-scroll { overflow-x: auto; }
:is(#sb, #home) .bd-row {
  display: grid; gap: 10px; align-items: center; min-width: 560px; padding: 9px 0;
  border-top: 1px solid var(--border); font-size: 12px; color: var(--text);
}
:is(#sb, #home) .bd-row.head { border-top: 0; padding-top: 0; font-size: 11px; color: var(--gray-dim); }
:is(#sb, #home) .bd-group { cursor: pointer; }
:is(#sb, #home) .bd-group:hover .bd-name { color: var(--accent); }
:is(#sb, #home) .bd-cell { min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
:is(#sb, #home) .bd-cell.name { display: flex; align-items: center; gap: 8px; }
:is(#sb, #home) .bd-name { overflow: hidden; text-overflow: ellipsis; }
:is(#sb, #home) .bd-chevron { flex: 0 0 auto; font-size: 12px; line-height: 1; color: var(--gray-dim); }
:is(#sb, #home) .bd-swatch { flex: 0 0 auto; width: 8px; height: 8px; border-radius: 999px; }
:is(#sb, #home) .bd-num { font-family: var(--mono); font-size: 11.5px; color: var(--muted); }
:is(#sb, #home) .bd-num.strong { color: var(--text); }
:is(#sb, #home) .bd-empty { margin: 0; padding: 14px 0 6px; border-top: 1px solid var(--border); font-size: 12px; color: var(--gray-dim); }
:is(#sb, #home) .bd-trials { display: flex; flex-direction: column; margin: 0 0 6px 4px; padding-left: 14px; border-left: 1px solid var(--border); min-width: 556px; }
:is(#sb, #home) .bd-trial {
  display: grid; grid-template-columns: minmax(0, .9fr) minmax(0, 2fr) 28px 150px 72px; align-items: center; gap: 12px; padding: 5px 6px; border-radius: 6px;
  font-size: 11.5px; color: var(--muted); cursor: pointer;
}
:is(#sb, #home) .bd-trial:hover { background: var(--panel-2); color: var(--text); }
:is(#sb, #home) .bd-trial-ex, :is(#sb, #home) .bd-trial-agent { min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
:is(#sb, #home) .bd-trial-ex { color: var(--text); }
:is(#sb, #home) .bd-trial .bd-num { text-align: right; }
:is(#sb, #home) .bd-trial-state.ok { color: var(--ok); }
:is(#sb, #home) .bd-trial-state.bad { color: var(--err); }
:is(#sb, #home) .bd-trial-session { display: inline-flex; justify-content: flex-end; align-items: center; gap: 4px; color: var(--accent); white-space: nowrap; }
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
    let rows = format!("({st}.benchRows || [])");
    let exercises = format!("({detail}.exercises || [])");
    let cols = format!(
        "'grid-template-columns: minmax(0, 2.2fr) repeat(' + ((({bm}.judges || []).length) + 2) + ', minmax(0, 1fr))'"
    );
    let chip = |icon: &str, text: String| m("span").class("bd-chip").kids(vec![Node::icon(icon), m("span").text(&text)]);
    vec![m("div").class("bd-page").kids(vec![
        page::title_expr(&format!("{bm}.name"), "'flag-checkered'").kids(vec![
            page::action("Edit", "pencil-simple", "", "edit this benchmark")
                .on("click", &format!("{st}.editBenchmark()")),
            page::action("Run", "play", "primary", "run every configuration on every exercise")
                .on("click", &format!("{st}.runBenchmark()")),
        ]),
        m("p")
            .class("bd-desc")
            .show(&format!("{bm}.description"))
            .text(&format!("{bm}.description")),
        m("div").class("bd-chips").kids(vec![
            chip(
                "list-checks",
                format!("{exercises}.length + ({exercises}.length === 1 ? ' exercise' : ' exercises')"),
            ),
            chip("gavel", format!("({bm}.judges || []).join(' · ')")),
            chip(
                "stack",
                format!("({bm}.configs || []).length + (({bm}.configs || []).length === 1 ? ' configuration' : ' configurations')"),
            ),
            chip("repeat", format!("({bm}.trials || 1) + (({bm}.trials || 1) === 1 ? ' trial' : ' trials')")),
        ]),
        m("div").class("vp").kids(vec![
            m("div").class("vp-head").kids(vec![m("div").class("vp-titles").kids(vec![
                m("span").class("vp-title").child(lit("Exercises")),
            ])]),
            m("div")
                .class("bd-ex")
                .for_each(&format!("e in {exercises}"))
                .key("e.slug")
                .kids(vec![
                    m("span").class("bd-ex-name").text("e.name"),
                    m("span").class("bd-ex-prompt").show("e.prompt").text("e.prompt"),
                ]),
        ]),
        m("div").class("vp").kids(vec![
            m("div").class("vp-head").kids(vec![m("div").class("vp-titles").kids(vec![
                m("span").class("vp-title").text(&format!(
                    "(({plot}.yLabel || {plot}.xLabel) ? (({plot}.yLabel || '') + ' vs ' + ({plot}.xLabel || '')) : ({plot}.title || ''))"
                )),
                m("span").class("vp-sub").child(lit("Aggregate any two factors against each other")),
            ])]),
            m("div").class("bd-controls").kids(vec![
                m("i").class("ph ph-sliders-horizontal"),
                agg_dropdown(st, "x"),
                m("span").class("bd-word").child(lit("of")),
                factor_dropdown(st, "x"),
                m("span").class("bd-word").child(lit("vs")),
                agg_dropdown(st, "y"),
                m("span").class("bd-word").child(lit("of")),
                factor_dropdown(st, "y"),
            ]),
            dot_plot::mount(&plot),
        ]),
        m("div")
            .class("bd-warn")
            .show(&format!("({st}.benchIncomplete || []).length > 0"))
            .kids(vec![
                m("span").class("bd-warn-title").kids(vec![
                    Node::icon("warning"),
                    m("span").child(lit("Some plotted results are incomplete")),
                ]),
                m("div")
                    .for_each(&format!("w in ({st}.benchIncomplete || [])"))
                    .key("$index")
                    .kids(vec![m("span").class("bd-warn-line").text("w")]),
            ]),
        m("div").class("vp").kids(vec![
            m("div").class("vp-head").kids(vec![m("div").class("vp-titles").kids(vec![
                m("span").class("vp-title").child(lit("Results")),
                m("span")
                    .class("vp-sub")
                    .text(&format!("{rows}.length + ({rows}.length === 1 ? ' configuration' : ' configurations') + ' · mean score per judge'")),
            ])]),
            m("div").class("bd-scroll").kids(vec![
                m("div").class("bd-row head").bind("style", &cols).kids(vec![
                    m("span").class("bd-cell").child(lit("Configuration")),
                    m("span")
                        .class("bd-cell")
                        .for_each(&format!("j in ({bm}.judges || [])"))
                        .key("j")
                        .text("j"),
                    m("span").class("bd-cell").child(lit("Overall")),
                    m("span").class("bd-cell").child(lit("Trials")),
                ]),
                m("div").for_each(&format!("r in {rows}")).key("r.key").kids(vec![
                    m("div")
                        .class("bd-row bd-group")
                        .bind("style", &cols)
                        .on("click", &format!("{st}.toggleBenchConfig(r.config)"))
                        .kids(vec![
                            m("span").class("bd-cell name").kids(vec![
                                Node::icon_dyn("(r.open ? 'caret-down' : 'caret-right')").class("bd-chevron"),
                                m("span").class("bd-swatch").bind("style", "'background:' + r.color"),
                                m("span").class("bd-name").text("r.config"),
                            ]),
                            m("span")
                                .class("bd-cell bd-num")
                                .for_each("c in r.cells")
                                .key("c.key")
                                .text("c.text"),
                            m("span").class("bd-cell bd-num strong").text("r.overallText"),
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
                                m("span")
                                    .bind(
                                        "class",
                                        "'bd-trial-state ' + (t.state === 'ok' ? 'ok' : ((t.state === 'failed' || t.state === 'error') ? 'bad' : ''))",
                                    )
                                    .text("t.state"),
                                m("span").class("bd-num").text("t.value"),
                                m("span").class("bd-trial-session").kids(vec![
                                    Node::icon("chat-circle"),
                                    m("span").text("t.sessionText"),
                                ]),
                            ])])]),
                ]),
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
