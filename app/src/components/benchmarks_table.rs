use rustex1_kit::h::{lit, m, Node};

use crate::components::{dropdown, page};
use crate::css;

pub const CSS: &str = r#"
:is(#sb, #home) .bn-head-count { font-size: 11px; color: var(--gray-dim); }
:is(#sb, #home) .bn-new {
  margin-left: auto; padding: 4px 12px; border: 1px solid var(--border); border-radius: 8px;
  background: var(--panel-2); color: var(--accent); font: inherit; font-size: 12px; cursor: pointer;
}
:is(#sb, #home) .bn-new:hover { border-color: var(--accent); }
:is(#sb, #home) .bn-empty { font-size: 12px; color: var(--gray-dim); padding: 0; }
:is(#sb, #home) .bn-rows { display: flex; flex-direction: column; gap: 2px; }
:is(#sb, #home) .bn-row { display: flex; align-items: center; gap: 10px; padding: 6px 4px; border-radius: 8px; }
:is(#sb, #home) .bn-row:hover { background: var(--panel-2); }
:is(#sb, #home) .bn-name { border: 0; background: transparent; color: var(--fg); font: inherit; font-size: 12.5px; font-weight: 600; cursor: pointer; padding: 0; }
:is(#sb, #home) .bn-name:hover { color: var(--accent); }
:is(#sb, #home) .bn-meta { font-size: 11px; color: var(--gray-dim); white-space: nowrap; overflow: hidden; text-overflow: ellipsis; max-width: 280px; }
:is(#sb, #home) .bn-chip { font-size: 10px; padding: 1px 8px; border-radius: 999px; border: 1px solid var(--border); color: var(--gray-dim); }
:is(#sb, #home) .bn-chip.ok { color: var(--accent); border-color: color-mix(in srgb, var(--accent) 45%, transparent); }
:is(#sb, #home) .bn-chip.no { color: var(--danger, #d9534f); border-color: color-mix(in srgb, var(--danger, #d9534f) 45%, transparent); }

:is(#sb, #home) .bf { display: flex; flex-direction: column; gap: 10px; padding: 12px; border: 1px solid var(--border); border-radius: 10px; background: var(--panel); margin-bottom: 12px; }
:is(#sb, #home) .bf-head { display: flex; align-items: center; gap: 8px; }
:is(#sb, #home) .bf-title { font-size: 13px; font-weight: 700; color: var(--fg); }
:is(#sb, #home) .bf-field { display: flex; flex-direction: column; gap: 4px; }
:is(#sb, #home) .bf-label { font-size: 11px; color: var(--gray-dim); }
:is(#sb, #home) .bf-input, :is(#sb, #home) .bf-select, :is(#sb, #home) .bf-area {
  border: 1px solid var(--border); border-radius: 7px; background: var(--panel-2); color: var(--fg);
  font: inherit; font-size: 12px; padding: 5px 8px; min-width: 0;
}
:is(#sb, #home) .bf-select { width: auto; }
:is(#sb, #home) .bf-trials-row .bf-field { max-width: 220px; }
:is(#sb, #home) .bf-area { min-height: 64px; resize: vertical; }
:is(#sb, #home) .bf-pair { display: flex; gap: 8px; }
:is(#sb, #home) .bf-pair > .bf-field { flex: 1 1 0; min-width: 0; }
:is(#sb, #home) .bf-rows { display: flex; flex-direction: column; gap: 6px; }
:is(#sb, #home) .bf-row { display: flex; gap: 6px; align-items: center; }
:is(#sb, #home) .bf-row .bf-input { flex: 1 1 0; min-width: 0; }
:is(#sb, #home) .bf-row .bf-select { flex: 1 1 0; min-width: 0; }
:is(#sb, #home) .bf-rm { border: 0; background: transparent; color: var(--gray-dim); cursor: pointer; font-size: 14px; }
:is(#sb, #home) .bf-rm:hover { color: var(--danger, #d9534f); }
:is(#sb, #home) .bf-add { align-self: flex-start; border: 1px solid var(--border); border-radius: 7px; background: var(--panel-2); color: var(--muted); font: inherit; font-size: 11.5px; padding: 3px 9px; cursor: pointer; }
:is(#sb, #home) .bf-chips { display: flex; flex-wrap: wrap; gap: 5px; }
:is(#sb, #home) .bf-chip { border: 1px solid var(--border); border-radius: 999px; background: var(--panel-2); color: var(--muted); font: inherit; font-size: 11px; padding: 2px 9px; cursor: pointer; }
:is(#sb, #home) .bf-chip.on { color: var(--accent); border-color: var(--accent); }
:is(#sb, #home) .bf-error { margin: 0; font-size: 11.5px; color: var(--danger, #d9534f); }
:is(#sb, #home) .bf-actions { display: flex; gap: 8px; }
:is(#sb, #home) .bf-btn { border: 1px solid var(--border); border-radius: 8px; background: var(--panel-2); color: var(--fg); font: inherit; font-size: 12px; padding: 5px 14px; cursor: pointer; }
:is(#sb, #home) .bf-btn.primary { color: var(--accent); border-color: var(--accent); }
"#;

fn field(label: &str, control: Node) -> Node {
    m("div").class("bf-field").kids(vec![m("div").class("bf-label").child(lit(label)), control])
}

fn form(st: &str) -> Node {
    let d = format!("{st}.benchDraft");
    let opts = format!("{st}.benchOptions");
    let workers = format!("{opts}.workers");
    let exercises = format!("{opts}.exercises");
    let judges = format!("{opts}.judges");

    m("div").class("bf").show(&format!("{st}.benchFormOpen")).kids(vec![
        m("div").class("bf-head").kids(vec![
            Node::icon("flag-checkered"),
            m("span")
                .class("bf-title")
                .text(&format!("({d}.original ? 'Edit benchmark ' + {d}.original : 'New benchmark')")),
        ]),
        m("p").class("bf-error").show(&format!("{st}.benchError")).text(&format!("{st}.benchError")),
        m("div").class("bf-pair").kids(vec![
            field(
                "name",
                m("input")
                    .class("bf-input")
                    .attr("type", "text")
                    .attr("placeholder", "Pull request review")
                    .bind("value", &format!("{d}.name"))
                    .on("input", &format!("{st}.setBenchDraftField('name', $event.target.value)")),
            ),
            field(
                "slug (file name under benchmarks/)",
                m("input")
                    .class("bf-input")
                    .attr("type", "text")
                    .attr("placeholder", "pull-request-review")
                    .bind("value", &format!("{d}.slug"))
                    .on("input", &format!("{st}.setBenchDraftField('slug', $event.target.value)")),
            ),
        ]),
        field(
            "description",
            m("input")
                .class("bf-input")
                .attr("type", "text")
                .attr("placeholder", "Compare configurations for the review worker.")
                .bind("value", &format!("{d}.description"))
                .on("input", &format!("{st}.setBenchDraftField('description', $event.target.value)")),
        ),
        m("div").class("bf-pair bf-trials-row").kids(vec![
            field(
                "trials (repeats per exercise x agent)",
                m("input")
                    .class("bf-input bf-trials")
                    .attr("type", "number")
                    .attr("min", "1")
                    .attr("step", "1")
                    .bind("value", &format!("{d}.trials"))
                    .on("input", &format!("{st}.setBenchTrials($event.target.value)")),
            ),
        ]),
        m("div").class("bf-pair").kids(vec![
            field(
                "target (blueprint)",
                dropdown::picker(
                    "'bench-target-scope'",
                    &format!("{d}.scopeMode"),
                    "stack",
                    "'worker'",
                    "['worker','stage','scope_mode']",
                    "a",
                    "a",
                    "a",
                    "'scope:' + a",
                    &{
                        let st = st.to_string();
                        move |v| format!("{st}.setBenchDraftField('scopeMode', {v})")
                    },
                ),
            ),
            field(
                "target name / default worker",
                dropdown::picker(
                    "'bench-target-worker'",
                    &format!("{d}.worker"),
                    "robot",
                    "'—'",
                    &workers,
                    "w",
                    "w.name",
                    "w.name",
                    "'target-worker:' + w.name",
                    &{
                        let st = st.to_string();
                        move |v| format!("{st}.setBenchDraftField('worker', {v})")
                    },
                ),
            ),
        ]),
        field(
            "configurations — each is a dot (agent, optional model override)",
            m("div").class("bf-rows").kids(vec![
                m("div")
                    .for_each(&format!("c in {d}.configs"))
                    .key("$index")
                    .kids(vec![m("div").class("bf-row").kids(vec![
                        m("input")
                            .class("bf-input")
                            .attr("type", "text")
                            .attr("placeholder", "Baseline")
                            .bind("value", "c.name")
                            .on("input", &format!("{st}.setBenchConfigField($index, 'name', $event.target.value)")),
                        dropdown::picker(
                            "'bench-cfg-' + $index + '-worker'",
                            "c.worker",
                            "robot",
                            "'—'",
                            &workers,
                            "w",
                            "w.name",
                            "w.name",
                            "'cfg-worker:' + $index + ':' + w.name",
                            &{
                                let st = st.to_string();
                                move |v| format!("{st}.setBenchConfigField($index, 'worker', {v})")
                            },
                        ),
                        m("input")
                            .class("bf-input")
                            .attr("type", "text")
                            .attr("placeholder", "model override (optional)")
                            .bind("value", "c.model")
                            .on("input", &format!("{st}.setBenchConfigField($index, 'model', $event.target.value)")),
                        m("button")
                            .class("bf-rm")
                            .attr("type", "button")
                            .attr("title", "remove this configuration")
                            .on("click", &format!("{st}.removeBenchConfig($index)"))
                            .kids(vec![m("i").class("ph ph-trash")]),
                    ])]),
                m("button")
                    .class("bf-add")
                    .attr("type", "button")
                    .on("click", &format!("{st}.addBenchConfig()"))
                    .child(lit("+ add configuration")),
            ]),
        ),
        field(
            "exercises",
            m("div").class("bf-chips").kids(vec![m("button")
                .class("bf-chip")
                .attr("type", "button")
                .for_each(&format!("e in {exercises}"))
                .key("e.slug")
                .bind("class", &format!("'bf-chip' + ({d}.exercises.includes(e.slug) ? ' on' : '')"))
                .on("click", &format!("{st}.toggleBenchExercise(e.slug)"))
                .text("e.name")]),
        ),
        m("div").class("bf-pair").kids(vec![
            field(
                "new exercise name",
                m("input")
                    .class("bf-input")
                    .attr("type", "text")
                    .attr("placeholder", "broken-doc-link")
                    .bind("value", &format!("{st}.benchExcName"))
                    .on("input", &format!("{st}.setBenchExerciseDraft('benchExcName', $event.target.value)")),
            ),
            field(
                "new exercise prompt",
                m("textarea")
                    .class("bf-area")
                    .attr("placeholder", "Find the broken internal documentation link and update it.")
                    .bind("value", &format!("{st}.benchExcPrompt"))
                    .on("input", &format!("{st}.setBenchExerciseDraft('benchExcPrompt', $event.target.value)")),
            ),
        ]),
        m("div").kids(vec![m("button")
            .class("bf-add")
            .attr("type", "button")
            .on("click", &format!("{st}.saveExercise()"))
            .child(lit("Save exercise"))]),
        field(
            "judges",
            m("div").class("bf-chips").kids(vec![m("button")
                .class("bf-chip")
                .attr("type", "button")
                .for_each(&format!("j in {judges}"))
                .key("j.slug")
                .bind("class", &format!("'bf-chip' + ({d}.judges.includes(j.slug) ? ' on' : '')"))
                .on("click", &format!("{st}.toggleBenchJudge(j.slug)"))
                .text("j.name")]),
        ),
        m("div").class("bf-actions").kids(vec![
            m("button")
                .class("bf-btn primary")
                .attr("type", "button")
                .on("click", &format!("{st}.saveBenchmark()"))
                .child(lit("Save benchmark")),
            m("button")
                .class("bf-btn")
                .attr("type", "button")
                .on("click", &format!("{st}.cancelBenchForm()"))
                .child(lit("Cancel")),
        ]),
    ])
}

pub fn table(st: &str, field: &str) -> Vec<Node> {
    let list = format!("{st}.{field}");
    vec![
        page::title("Benchmarks", "flag-checkered").kids(vec![
            m("span")
                .class("bn-head-count")
                .text(&format!("({list} || []).length + ' benchmarks'")),
            m("button")
                .class("bn-new")
                .attr("type", "button")
                .on("click", &format!("{st}.newBenchmark()"))
                .child(lit("New benchmark")),
        ]),
        form(st),
        m("div").class("bn-rows").kids(vec![
            m("div")
                .for_each(&format!("b in ({list} || [])"))
                .key("b.slug")
                .kids(vec![m("div").class("bn-row").kids(vec![
                    m("button")
                        .class("bn-name")
                        .attr("type", "button")
                        .attr("title", "open this benchmark")
                        .on("click", &format!("{st}.openBenchmark(b.slug)"))
                        .text("b.name"),
                    m("span")
                        .class("bn-meta")
                        .text("(b.exerciseCount || 0) + ((b.exerciseCount === 1) ? ' exercise' : ' exercises')"),
                    m("span").class("bn-meta").text("(b.judges || []).join(' · ')"),
                    m("span")
                        .bind(
                            "class",
                            "(b.lastRun && b.lastRun.state === 'success' ? 'bn-chip ok' : (b.lastRun ? 'bn-chip no' : 'bn-chip'))",
                        )
                        .text("b.lastRun ? b.lastRun.state : 'never run'"),
                    m("span")
                        .class("bn-meta")
                        .show("b.lastRun")
                        .text("b.lastRun ? b.lastRun.summary : ''"),
                    m("span")
                        .class("bn-meta")
                        .text("(b.runs || 0) + ((b.runs === 1) ? ' run' : ' runs')"),
                ])]),
            m("p")
                .class("bn-empty")
                .show(&format!("({list} || []).length === 0"))
                .child(lit("No benchmarks in this factory's definition yet.")),
        ]),
    ]
}

#[allow(dead_code)]
pub fn demo() -> Node {
    m("div").kids(table(crate::components::samples::EXPR, "benchmarksSample"))
}

pub fn register() {
    css::inject("benchmarks-table", CSS);
}
