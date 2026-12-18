use rustex1_kit::h::{lit, m, Node};
use rustex1_kit::js;
use wasm_bindgen::JsValue;

use crate::components::{action_menu, date_range, dropdown, list, modal, samples, time_chart, toggle_button};
use crate::css;

const PAGE: u32 = 50;

pub const CSS: &str = r#"
:is(#sb, #home) .sd-page { display: flex; flex-direction: column; gap: 16px; width: 100%; max-width: 920px; margin: 0 auto; min-width: 0; container-type: inline-size; }
:is(#sb, #home) .sd-head { display: flex; align-items: flex-start; gap: 12px; flex-wrap: wrap; }
:is(#sb, #home) .sd-titles { flex: 1 1 260px; min-width: 0; display: flex; flex-direction: column; gap: 6px; }
:is(#sb, #home) .sd-name { margin: 0; font-size: 22px; font-weight: 700; color: var(--text); overflow-wrap: anywhere; }
:is(#sb, #home) .sd-desc { margin: 0; font-size: 13px; color: var(--muted); }
:is(#sb, #home) .sd-btn {
  display: inline-flex; align-items: center; gap: 6px; padding: 6px 12px; border-radius: 8px;
  border: 1px solid var(--border); background: var(--panel-2); color: var(--text); font: inherit; font-size: 12px; cursor: pointer;
}
:is(#sb, #home) .sd-btn:hover { border-color: var(--accent); }
:is(#sb, #home) .sd-btn[disabled] { opacity: .45; cursor: default; border-color: var(--border); }
:is(#sb, #home) .sd-tabs { display: flex; gap: 4px; }
:is(#sb, #home) .sd-tab { padding: 6px 12px; border: 0; border-radius: 8px; background: transparent; color: var(--muted); font: inherit; font-size: 12.5px; font-weight: 600; cursor: pointer; }
:is(#sb, #home) .sd-tab:hover { color: var(--text); }
:is(#sb, #home) .sd-tab.is-on { color: var(--text); background: var(--panel-2); }
:is(#sb, #home) .sd-note { margin: 0; font-size: 12px; color: var(--warn); }
:is(#sb, #home) .sd-cost { display: flex; flex-direction: column; gap: 4px; padding-bottom: 12px; border-bottom: 1px solid var(--border); }
:is(#sb, #home) .sd-cost b { font-size: 22px; color: var(--text); }
:is(#sb, #home) .sd-trend { display: flex; align-items: flex-start; justify-content: space-between; gap: 10px; flex-wrap: wrap; font-size: 12px; color: var(--muted); }
:is(#sb, #home) .sd-metrics { display: flex; gap: 4px; }
:is(#sb, #home) .sd-metric { padding: 4px 6px; border: 0; border-bottom: 2px solid transparent; background: transparent; color: var(--muted); font: inherit; font-size: 12px; cursor: pointer; }
:is(#sb, #home) .sd-metric.is-on { color: var(--text); border-bottom-color: var(--text); }
:is(#sb, #home) .sd-chips { display: flex; align-items: center; gap: 8px; flex-wrap: wrap; }
:is(#sb, #home) .sd-chip { display: inline-flex; align-items: center; gap: 5px; padding: 2px 10px; border: 1px solid var(--border); border-radius: 999px; background: transparent; color: var(--muted); font: inherit; font-size: 11.5px; cursor: pointer; }
:is(#sb, #home) .sd-chip.is-on { background: var(--panel-2); color: var(--text); }
:is(#sb, #home) .sd-clear { border: 0; background: transparent; color: var(--gray-dim); font: inherit; font-size: 11.5px; cursor: pointer; }
:is(#sb, #home) .sd-clear:hover { color: var(--text); }
:is(#sb, #home) .sd-row {
  display: grid; grid-template-columns: minmax(0, 2.2fr) repeat(5, minmax(0, 1fr)) 28px; gap: 10px;
  align-items: center; padding: 9px 0; border-top: 1px solid var(--border); font-size: 12.5px; color: var(--muted);
}
:is(#sb, #home) .sd-row.head { border-top: 0; padding-top: 0; font-size: 11px; color: var(--gray-dim); }
:is(#sb, #home) .sd-run { min-width: 0; display: flex; flex-direction: column; gap: 2px; padding: 0; border: 0; background: transparent; font: inherit; text-align: left; cursor: pointer; }
:is(#sb, #home) .sd-run b { color: var(--text); font-weight: 600; }
:is(#sb, #home) .sd-run small { color: var(--gray-dim); font-size: 11px; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; max-width: 100%; }
:is(#sb, #home) .sd-run:hover b { color: var(--accent); }
:is(#sb, #home) .sd-pass { color: var(--ok); }
:is(#sb, #home) .sd-fail { color: var(--err); }
:is(#sb, #home) .sd-cap { text-transform: capitalize; overflow: hidden; text-overflow: ellipsis; }
:is(#sb, #home) .sd-more { border: 0; border-radius: 6px; padding: 3px; background: transparent; color: var(--muted); cursor: pointer; font-size: 16px; }
:is(#sb, #home) .sd-more:hover { background: var(--panel-2); color: var(--text); }
:is(#sb, #home) .sd-foot { display: flex; align-items: center; gap: 8px; flex-wrap: wrap; border-top: 1px solid var(--border); padding-top: 10px; font-size: 11.5px; color: var(--gray-dim); }
:is(#sb, #home) .sd-foot span { flex: 1 1 auto; }
@container (max-width: 640px) {
  :is(#sb, #home) .sd-row { grid-template-columns: minmax(0, 2fr) minmax(0, 1fr) minmax(0, 1fr) 28px; }
  :is(#sb, #home) .sd-row > .sd-wide { display: none; }
}
:is(#sb, #home) .sd-form { display: flex; flex-direction: column; gap: 22px; max-width: 720px; width: 100%; margin: 0 auto; }
:is(#sb, #home) .sd-field { display: flex; flex-direction: column; gap: 6px; }
:is(#sb, #home) .sd-label { font-size: 13px; font-weight: 600; color: var(--text); }
:is(#sb, #home) .sd-hint { font-size: 11.5px; color: var(--gray-dim); }
:is(#sb, #home) .sd-input {
  box-sizing: border-box; width: 100%; margin: 0; padding: 8px 10px; border: 1px solid var(--border); border-radius: 8px;
  background: var(--panel); color: var(--text); font: inherit; font-size: 13px;
}
:is(#sb, #home) textarea.sd-input { min-height: 110px; resize: vertical; line-height: 1.5; }
:is(#sb, #home) .sd-box {
  display: flex; flex-direction: column; gap: 4px; padding: 8px; border: 1px solid #2a2a2a; border-radius: 12px;
  background: color-mix(in srgb, var(--bg) 35%, var(--panel));
}
:is(#sb, #home) .sd-box .am { align-self: flex-start; }
:is(#sb, #home) .sd-item-row { display: flex; align-items: center; gap: 8px; padding: 6px 8px; font-size: 13px; color: var(--text); }
:is(#sb, #home) .sd-item-row > span { flex: 1 1 auto; }
:is(#sb, #home) .sd-cls {
  --cls-ink: rgba(255, 255, 255, .3);
  display: grid; grid-template-columns: minmax(0, 1fr) 28px; gap: 8px; align-items: center;
  min-height: 56px; padding: 6px 10px 6px 9px; border-radius: 5px; background: #460809;
}
:is(#sb, #home) .sd-cls.passes { background: #032e15; }
:is(#sb, #home) .sd-cls-main { display: grid; grid-template-columns: auto minmax(0, 1fr); align-items: center; column-gap: 7px; row-gap: 3px; min-width: 0; }
:is(#sb, #home) .sd-cls-top { display: contents; }
:is(#sb, #home) .sd-cls input {
  box-sizing: border-box; margin: 0; padding: 0; border: 0; border-radius: 4px; background: transparent; font-family: var(--sans);
  min-width: 0; min-height: 0; outline: none;
}
:is(#sb, #home) .sd-cls input:focus-visible { outline: 1px solid rgba(255, 255, 255, .28); outline-offset: 2px; }
:is(#sb, #home) .sd-cls input::placeholder { color: var(--cls-ink); opacity: .7; }
:is(#sb, #home) .sd-cls input.sd-cls-score {
  flex: 0 0 auto; width: 22px; min-width: 22px; height: 22px; padding: 0 3px; text-align: center; border: 1px solid rgba(255, 255, 255, .1);
  border-radius: 4px; background: rgba(0, 0, 0, .25); color: var(--cls-ink); font: 400 11px/1 var(--mono);
  -moz-appearance: textfield; appearance: textfield;
}
:is(#sb, #home) .sd-cls input.sd-cls-score::-webkit-inner-spin-button, :is(#sb, #home) .sd-cls input.sd-cls-score::-webkit-outer-spin-button { -webkit-appearance: none; margin: 0; }
@supports (field-sizing: content) {
  :is(#sb, #home) .sd-cls input.sd-cls-score { width: auto; field-sizing: content; }
}
:is(#sb, #home) .sd-cls input.sd-cls-name { flex: 1 1 auto; font-size: 16px; line-height: 24px; color: rgba(255, 255, 255, .88); }
:is(#sb, #home) .sd-cls input.sd-cls-desc { grid-column: 2; width: 100%; padding-left: 4px; font-size: 12px; line-height: 17px; color: var(--cls-ink); }
:is(#sb, #home) .sd-cls .sd-more { color: var(--cls-ink); font-size: 16px; }
:is(#sb, #home) .sd-cls .sd-more:hover { color: rgba(255, 255, 255, .8); background: rgba(255, 255, 255, .08); }
:is(#sb, #home) .sd-add { align-self: flex-start; display: inline-flex; align-items: center; gap: 8px; padding: 10px 12px; border: 0; background: transparent; color: var(--gray-dim); font: inherit; font-size: 15px; cursor: pointer; }
:is(#sb, #home) .sd-add i { font-size: 14px; }
:is(#sb, #home) .sd-add:hover { color: var(--text); }
:is(#sb, #home) .sd-count { margin: 0; font-size: 12.5px; color: var(--text); }
:is(#sb, #home) .sd-slide { display: flex; align-items: center; gap: 12px; }
:is(#sb, #home) .sd-slide input[type=range] { flex: 1 1 auto; min-width: 0; accent-color: var(--accent); }
:is(#sb, #home) .sd-slide .sd-input { width: 82px; flex: 0 0 auto; }
:is(#sb, #home) .sd-field .field.toggle, :is(#sb, #home) .sd-field .dropdown { align-self: flex-start; }
:is(#sb, #home) .sd-inline { display: flex; align-items: center; gap: 10px; flex-wrap: wrap; }
:is(#sb, #home) .sd-inline .sd-label { flex: 0 0 auto; }
:is(#sb, #home) .sd-inline .field.toggle { align-self: center; }
"#;

fn clone(value: &JsValue) -> JsValue {
    js_sys::JSON::stringify(value)
        .ok()
        .and_then(|s| s.as_string())
        .and_then(|s| js_sys::JSON::parse(&s).ok())
        .unwrap_or_else(|| js::obj().into())
}

pub fn view(data: &JsValue, metric: &str, page: f64) -> JsValue {
    let out = js::obj();
    let trend = js::get(data, "trend");
    let cost = metric == "cost";
    let series = js::obj();
    js::set_str(&series, "key", "trend");
    js::set_str(&series, "name", if cost { "Daily cost" } else { "Pass rate" });
    js::set_str(&series, "slot", "0");
    js::set(&series, "values", &js::get(&trend, if cost { "cost" } else { "passRate" }));
    let block = js::obj();
    js::set_str(&block, "key", "judge-trend");
    js::set_str(&block, "kind", "line");
    js::set_str(&block, "unit", if cost { "usd" } else { "pct" });
    js::set_str(&block, "dots", "isolated");
    js::set_bool(&block, "bridge", true);
    js::set(&block, "labels", &js::get(&trend, "labels"));
    js::set(&block, "series", &js_sys::Array::of1(&series).into());
    js::set(&out, "g", &time_chart::layout(&block, &js::obj().into()));

    let rows = list(&js::get(data, "judgements"));
    let pages = rows.length().div_ceil(PAGE).max(1);
    let page = (page.max(0.0) as u32).min(pages - 1);
    let start = page * PAGE;
    js::set(&out, "rows", &rows.slice(start, (start + PAGE).min(rows.length())).into());
    js::set_num(&out, "page", page as f64);
    js::set_num(&out, "pages", pages as f64);
    out.into()
}

pub fn draft(data: &JsValue) -> JsValue {
    let judge = js::get(data, "judge");
    let out = js::obj();
    for key in ["slug", "rubric", "model", "scopeMode"] {
        js::set_str(&out, key, &js::get_str(&judge, key));
    }
    js::set(&out, "workers", &clone(&js::get(&judge, "workers")));
    js::set(&out, "stages", &clone(&js::get(&judge, "stages")));
    js::set(&out, "labels", &clone(&js::get(&judge, "labels")));
    js::set_num(&out, "passingScore", js::get_num(&judge, "passingScore"));
    js::set_num(&out, "samplingPct", (js::get_num(&judge, "samplingRate") * 100.0).round());
    js::set_bool(&out, "selfImprovement", js::get_bool(&judge, "selfImprovement"));
    out.into()
}

fn header(st: &str, s: &str) -> Node {
    m("div").class("sd-head").kids(vec![
        m("div").class("sd-titles").kids(vec![
            m("h1").class("sd-name").text(&format!("{s}.judge.name")),
            m("p").class("sd-desc").text(&format!("{s}.judge.description")),
        ]),
        m("button")
            .class("sd-btn")
            .attr("type", "button")
            .show(&format!("{st}.judgeTab === 'details'"))
            .on("click", &format!("{st}.openBackfill()"))
            .kids(vec![m("i").class("ph ph-clock-counter-clockwise"), m("span").child(lit("Judge past runs"))]),
        m("button")
            .class("sd-btn")
            .attr("type", "button")
            .show(&format!("{st}.judgeTab === 'config'"))
            .on("click", &format!("{st}.saveJudge()"))
            .child(lit("Save")),
    ])
}

fn backfill_modal(st: &str) -> Node {
    let b = format!("{st}.judgeBackfill");
    let close = format!("{st}.closeBackfill()");
    let eligible = format!("({b}.preview ? {b}.preview.eligible : 0)");
    modal::dialog(
        &format!("{b}.open"),
        "Judge past runs",
        &close,
        vec![
            m("p").class("sd-hint").child(lit("Judge the finished runs in this judge's scope that started within a date range.")),
            date_range::picker(&b, &format!("{st}.previewBackfill()")),
            m("div")
                .on("field", &format!("{st}.previewBackfill()"))
                .child(toggle_button::input("rejudge", &b).attr("label", "Re-judge runs that already have a judgement")),
            m("span")
                .class("sd-hint")
                .child(lit("Turn this on after changing the judge instructions or classifications.")),
            m("p").class("sd-count").text(&format!(
                "{b}.preview ? ({b}.preview.eligible + ' of ' + {b}.preview.total + ' runs in scope will be judged' + ({b}.preview.judged ? ' · ' + {b}.preview.judged + ' already judged' : '')) : 'Counting runs…'"
            )),
            m("p").class("md-error").show(&format!("{b}.error")).text(&format!("{b}.error")),
        ],
        vec![
            modal::button("'Cancel'", &close, false, "false"),
            modal::button(
                &format!("{b}.busy ? 'Starting…' : 'Judge ' + {eligible} + (({eligible}) === 1 ? ' run' : ' runs')"),
                &format!("{st}.runBackfill()"),
                true,
                &format!("{b}.busy || !({eligible} > 0)"),
            ),
        ],
    )
}

fn tabs(st: &str) -> Node {
    let tab = |label: &str, key: &str| {
        m("button")
            .attr("type", "button")
            .bind("class", &format!("'sd-tab' + ({st}.judgeTab === '{key}' ? ' is-on' : '')"))
            .on("click", &format!("{st}.setJudgeTab('{key}')"))
            .child(lit(label))
    };
    m("div").class("sd-tabs").kids(vec![tab("Details", "details"), tab("Config", "config")])
}

fn trend_card(st: &str, s: &str) -> Node {
    let v = format!("{st}.judgeView");
    let metric = |label: &str, key: &str| {
        m("button")
            .attr("type", "button")
            .bind("class", &format!("'sd-metric' + ({st}.judgeMetric === '{key}' ? ' is-on' : '')"))
            .on("click", &format!("{st}.setJudgeMetric('{key}')"))
            .child(lit(label))
    };
    m("div").class("vp").kids(vec![
        m("div").class("sd-cost").kids(vec![
            m("span").class("vp-sub").child(lit("All-time judge cost")),
            m("b").text(&format!("{s}.cost")),
        ]),
        m("div").class("sd-trend").kids(vec![
            m("div").kids(vec![
                m("div").child(lit("Judge trend · last 30 days")),
                m("div").class("vp-sub").text(&format!("{s}.trend ? {s}.trend.range : ''")),
            ]),
            m("div").class("sd-metrics").kids(vec![metric("Pass rate", "passRate"), metric("Daily cost", "cost")]),
        ]),
        time_chart::plot(&v),
        m("span").class("vp-sub").text(&format!("{s}.trend ? {s}.trend.through : ''")),
        m("div").class("sd-chips").kids(vec![
            m("button")
                .for_each(&format!("w in ({s}.workers || [])"))
                .key("w")
                .attr("type", "button")
                .bind("class", &format!("'sd-chip' + ({st}.judgeWorker === w ? ' is-on' : '')"))
                .on("click", &format!("{st}.setJudgeWorker({st}.judgeWorker === w ? '' : w)"))
                .kids(vec![
                    m("span").text("w"),
                    m("i").class("ph ph-x").show(&format!("{st}.judgeWorker === w")),
                ]),
            m("button")
                .class("sd-clear")
                .attr("type", "button")
                .show(&format!("{st}.judgeWorker"))
                .on("click", &format!("{st}.setJudgeWorker('')"))
                .child(lit("Clear selection")),
        ]),
    ])
}

fn runs_card(st: &str, s: &str) -> Node {
    let v = format!("{st}.judgeView");
    let head = |label: &str, wide: bool| m("span").class(if wide { "sd-wide" } else { "" }).child(lit(label));
    let key = "'row' + r.id";
    let actions = action_menu::menu(
        key,
        "right",
        m("button")
            .class("sd-more")
            .attr("type", "button")
            .attr("aria-label", "Open menu")
            .child(Node::icon("dots-three-vertical")),
        vec![
            action_menu::item(key, "View worker run", "the judged subject", &format!("{st}.openSession(r.sourceSession)")),
            action_menu::item(key, "View judging run", "the judge", &format!("{st}.openSession(r.judgingSession)"))
                .show("r.judgingSession"),
            action_menu::item(
                key,
                "Re-judge",
                "run this judge against the worker run again",
                &format!("{st}.judgeRun({s}.judge.slug, r.sourceSession)"),
            ),
        ],
    );
    m("div").class("vp").kids(vec![
        m("div").kids(vec![
            m("div").class("sd-row head").kids(vec![
                head("Run", false),
                head("Result", false),
                head("Score", false),
                head("Classification", true),
                head("Run time", true),
                head("Cost", true),
                head("", false),
            ]),
            m("div")
                .class("sd-row")
                .for_each(&format!("r in ({v}.rows || [])"))
                .key("r.id")
                .kids(vec![
                    m("button")
                        .class("sd-run")
                        .attr("type", "button")
                        .bind("title", "r.sourceTitle")
                        .on("click", &format!("{st}.openSession(r.sourceSession)"))
                        .kids(vec![
                            m("b").text("r.when"),
                            m("small").text("[r.worker ? 'Agent: ' + r.worker : 'Run session', r.sourceTitle].filter(Boolean).join(' · ')"),
                        ]),
                    m("span")
                        .bind("class", "r.passed ? 'sd-pass' : 'sd-fail'")
                        .bind("title", "r.result")
                        .text("r.passed ? 'Pass' : 'Fail'"),
                    m("span").text("r.scoreText"),
                    m("span").class("sd-wide sd-cap").text("r.classification"),
                    m("span").class("sd-wide").text("r.runTime"),
                    m("span").class("sd-wide").text("r.costText"),
                    actions,
                ]),
            m("p")
                .class("vp-empty")
                .show(&format!("({v}.rows || []).length === 0"))
                .child(lit("No judging runs yet.")),
        ]),
        m("div").class("sd-foot").kids(vec![
            m("span").child(lit("Showing up to 50 judging runs")),
            m("button")
                .class("sd-btn")
                .attr("type", "button")
                .bind("disabled", &format!("!{v}.page"))
                .on("click", &format!("{st}.pageJudge(-1)"))
                .child(lit("Previous")),
            m("button")
                .class("sd-btn")
                .attr("type", "button")
                .bind("disabled", &format!("!({v}.page + 1 < {v}.pages)"))
                .on("click", &format!("{st}.pageJudge(1)"))
                .child(lit("Next")),
        ]),
    ])
}

fn field(label: &str, hint: &str, kids: Vec<Node>) -> Node {
    let mut all = vec![
        m("span").class("sd-label").child(lit(label)),
        m("span").class("sd-hint").child(lit(hint)),
    ];
    all.extend(kids);
    m("div").class("sd-field").kids(all)
}

fn slider(d: &str, key: &str, max: &str, step: &str, label: &str) -> Node {
    let model = format!("{d}.{key}");
    let input = |kind: &str, class: &str| {
        m("input")
            .class(class)
            .attr("type", kind)
            .attr("min", "0")
            .attr("max", max)
            .attr("step", step)
            .attr("aria-label", label)
            .bind("value", &model)
            .on("input", &format!("{model} = Number($event.target.value)"))
    };
    m("div").class("sd-slide").kids(vec![input("range", ""), input("number", "sd-input")])
}

fn add_worker(st: &str, s: &str, d: &str) -> Node {
    let rest = format!("({s}.definedWorkers || []).filter(x => !({d}.workers || []).includes(x))");
    let key = "'judge-worker'";
    action_menu::menu(
        key,
        "left",
        m("button")
            .class("sd-add")
            .attr("type", "button")
            .kids(vec![m("i").class("ph ph-plus"), m("span").child(lit("Add worker"))]),
        vec![
            m("button")
                .class("am-item")
                .attr("type", "button")
                .for_each(&format!("o in {rest}"))
                .key("o")
                .on("click", &format!("$store.dropdown.closeIf({key}); {st}.addJudgeWorker(o)"))
                .child(crate::components::name_tag::inline(st, "o")),
            action_menu::note("Every worker is already listed.").show(&format!("{rest}.length === 0")),
        ],
    )
}

fn config(st: &str, s: &str) -> Node {
    let d = format!("{st}.judgeDraft");
    m("div").class("sd-form").kids(vec![
        field(
            "Scope*",
            "Which runs this judge applies to.",
            vec![
                m("select")
                    .class("sd-input")
                    .attr("aria-label", "Scope")
                    .on("change", &format!("{d}.scopeMode = $event.target.value"))
                    .kids(vec![
                        m("option").attr("value", "worker").bind("selected", &format!("{d}.scopeMode === 'worker'")).child(lit("Workers")),
                        m("option").attr("value", "task").bind("selected", &format!("{d}.scopeMode === 'task'")).child(lit("Every run session")),
                        m("option").attr("value", "stage").bind("selected", &format!("{d}.scopeMode === 'stage'")).bind("disabled", &format!("!({d}.stages || []).length")).child(lit("Stages (edit in the file)")),
                    ]),
                m("div").class("sd-box").show(&format!("{d}.scopeMode === 'worker'")).kids(vec![
                    m("div")
                        .class("sd-item-row")
                        .for_each(&format!("w in ({d}.workers || [])"))
                        .key("w")
                        .kids(vec![
                            crate::components::name_tag::inline(st, "w"),
                            m("button")
                                .class("sd-more")
                                .attr("type", "button")
                                .attr("aria-label", "Remove worker")
                                .on("click", &format!("{st}.removeJudgeWorker(w)"))
                                .kids(vec![m("i").class("ph ph-trash")]),
                        ]),
                    add_worker(st, s, &d),
                ]),
            ],
        ),
        field(
            "Judge instructions*",
            "Tell the judge how to evaluate the run.",
            vec![m("textarea").class("sd-input").attr("aria-label", "Judge instructions").model(&format!("{d}.rubric"))],
        ),
        field(
            "Classifications*",
            "The criteria that give a run a passing or failing score.",
            vec![m("div").class("sd-box").kids(vec![
                m("div")
                    .for_each(&format!("(l, i) in ({d}.labels || [])"))
                    .key("i")
                    .bind("class", &format!("'sd-cls' + (Number(l.score) >= {d}.passingScore ? ' passes' : '')"))
                    .bind("title", &format!("Number(l.score) >= {d}.passingScore ? 'passes current threshold' : 'fails current threshold'"))
                    .kids(vec![
                        m("div").class("sd-cls-main").kids(vec![
                            m("div").class("sd-cls-top").kids(vec![
                                m("input").class("sd-cls-score").attr("type", "number").attr("min", "0").attr("max", "1").attr("step", "0.1").attr("aria-label", "Score").model("l.score"),
                                m("input").class("sd-cls-name").attr("placeholder", "name").attr("aria-label", "Classification name").model("l.value"),
                            ]),
                            m("input").class("sd-cls-desc").attr("placeholder", "when does it apply?").attr("aria-label", "Criteria").model("l.description"),
                        ]),
                        m("button")
                            .class("sd-more")
                            .attr("type", "button")
                            .attr("aria-label", "Remove classification")
                            .on("click", &format!("{st}.removeJudgeLabel(i)"))
                            .kids(vec![m("i").class("ph ph-trash")]),
                    ]),
                m("button")
                    .class("sd-add")
                    .attr("type", "button")
                    .on("click", &format!("{st}.addJudgeLabel()"))
                    .kids(vec![m("i").class("ph ph-plus"), m("span").child(lit("Add classification"))]),
            ])],
        ),
        field(
            "Judge model",
            "The decision model that judges each run.",
            vec![dropdown::model(
                "judge-model",
                &format!("{d}.model"),
                "cpu",
                &format!("'default: ' + {s}.judgeModel"),
                &|value| format!("{d}.model = {value}; $store.dropdown.closeIf('judge-model')"),
            )],
        ),
        field(
            "Pass threshold*",
            "The score that counts as a pass, from 0 to 1.",
            vec![slider(&d, "passingScore", "1", "0.05", "Pass threshold")],
        ),
        field(
            "Sample rate*",
            "Percentage of eligible runs judged automatically. 0 pauses automatic judging.",
            vec![slider(&d, "samplingPct", "100", "1", "Sample rate")],
        ),
        m("div").class("sd-field").kids(vec![
            m("div").class("sd-inline").kids(vec![
                m("span").class("sd-label").child(lit("Self-improvement*")),
                toggle_button::input("selfImprovement", &d).attr("label", "Enabled"),
            ]),
            m("span")
                .class("sd-hint")
                .child(lit("Analyze failing runs to suggest improvements to this factory.")),
        ]),
    ])
}

pub fn parts(st: &str, data: &str) -> Vec<Node> {
    let s = format!("{st}.{data}");
    vec![m("div").class("sd-page").iff(&format!("{s}.judge")).kids(vec![
        header(st, &s),
        tabs(st),
        m("p").class("sd-note").show(&format!("{st}.judgeNote")).text(&format!("{st}.judgeNote")),
        m("p")
            .class("sd-note")
            .show(&format!("{s}.batch"))
            .text(&format!("'Judging past runs: ' + {s}.batch.done + ' of ' + {s}.batch.total + ' done'")),
        m("div")
            .class("sd-page")
            .show(&format!("{st}.judgeTab === 'details'"))
            .kids(vec![trend_card(st, &s), runs_card(st, &s)]),
        m("div").show(&format!("{st}.judgeTab === 'config'")).kids(vec![config(st, &s)]),
    ]), backfill_modal(st)]
}

pub fn demo() -> Node {
    m("div").class("mx-demo").kids(parts(samples::EXPR, "judgeSample"))
}

pub fn register() {
    css::inject("judge-detail", CSS);
}
