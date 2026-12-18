use js_sys::Array;
use wasm_bindgen::JsValue;

use rustex1_kit::h::{lit, m, Node};
use rustex1_kit::js;

use crate::components::pr_state_pill;
use crate::components::run_timeline::duration;
use crate::css;

pub const CSS: &str = r#"
:is(#sb, #home) .rd {
  flex: 0 0 320px; min-width: 0; min-height: 0; overflow-y: auto;
  display: flex; flex-direction: column; gap: 10px; padding: 12px;
  border-left: 1px solid var(--border); background: var(--panel);
}
:is(#sb, #home) .rd-tabs { display: flex; gap: 4px; }
:is(#sb, #home) .rd-tab {
  padding: 4px 10px; border: 1px solid transparent; border-radius: 8px;
  background: transparent; color: var(--gray); font: inherit; font-size: 12px; cursor: pointer;
}
:is(#sb, #home) .rd-tab:hover { color: var(--fg); }
:is(#sb, #home) .rd-tab.is-on { color: var(--fg); background: var(--panel-2); border-color: var(--border); }
:is(#sb, #home) .rd-parent {
  display: flex; align-items: center; gap: 6px; padding: 6px 8px; border-radius: 8px;
  border: 1px solid color-mix(in srgb, var(--accent) 45%, var(--border));
  background: var(--panel-2); color: var(--fg); font: inherit; font-size: 12px;
  text-align: left; cursor: pointer;
}
:is(#sb, #home) .rd-parent:hover { border-color: var(--accent); }
:is(#sb, #home) .rd-head {
  font-size: 10.5px; font-weight: 700; color: var(--gray-dim);
  text-transform: uppercase; letter-spacing: .04em;
}
:is(#sb, #home) .rd-section { display: flex; flex-direction: column; gap: 4px; }
:is(#sb, #home) .rd-empty { margin: 0; font-size: 11.5px; color: var(--gray-dim); }
:is(#sb, #home) .rd-pr {
  display: flex; align-items: center; gap: 6px; width: 100%;
  padding: 4px 8px; border: 1px solid var(--border); border-radius: 8px;
  background: var(--panel-2); color: var(--fg); font: inherit; font-size: 12px;
  text-align: left; cursor: pointer;
}
:is(#sb, #home) .rd-pr:hover { border-color: var(--accent); background: color-mix(in srgb, var(--accent) 10%, var(--panel-2)); }
:is(#sb, #home) .rd-pr-title { flex: 1 1 auto; min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
:is(#sb, #home) .rd-pr > .ph { flex: none; font-size: 14px; line-height: 1; color: var(--muted); }
:is(#sb, #home) .rd-pr .pr-pill > .ph { display: none; }
:is(#sb, #home) .rd-link {
  display: flex; align-items: center; gap: 6px; padding: 3px 0; border: 0; background: transparent;
  color: var(--accent); font-family: var(--mono, ui-monospace, monospace); font-size: 11.5px;
  text-align: left; cursor: pointer;
}
:is(#sb, #home) .rd-link:hover { text-decoration: underline; }
:is(#sb, #home) .rd-meta { display: flex; flex-direction: column; gap: 12px; }
:is(#sb, #home) .rd-row {
  display: grid; grid-template-columns: 116px minmax(0, 1fr); column-gap: 14px;
  align-items: start; font-size: 13px; line-height: 1.45;
}
:is(#sb, #home) .rd-key { color: var(--gray); font-size: 13px; }
:is(#sb, #home) .rd-val {
  display: flex; align-items: flex-start; flex-wrap: wrap; gap: 6px;
  min-width: 0; color: var(--fg); font-size: 13px; overflow-wrap: anywhere;
}
:is(#sb, #home) .rd-val > span { min-width: 0; }
:is(#sb, #home) .rd-copy {
  flex: 0 0 auto; display: inline-flex; align-items: center; justify-content: center;
  width: 18px; height: 18px; padding: 0; border: 0; border-radius: 5px;
  background: transparent; color: var(--gray-dim); cursor: pointer; font-size: 12px;
}
:is(#sb, #home) .rd-copy:hover { color: var(--fg); background: var(--panel-2); }
:is(#sb, #home) .rd-model-usage { color: var(--gray); }
:is(#sb, #home) .rd-chips { display: flex; flex-wrap: wrap; gap: 4px; }
:is(#sb, #home) .rd-score {
  display: flex; flex-direction: column; gap: 8px;
  padding: 12px; border: 1px solid var(--border); border-radius: 12px;
  background: var(--panel-2);
}
:is(#sb, #home) .rd-score-name { font-size: 13px; font-weight: 700; color: var(--fg); }
:is(#sb, #home) .rd-score-desc { margin: 0; font-size: 11.5px; color: var(--gray); line-height: 1.45; }
:is(#sb, #home) .rd-score-meta { display: flex; align-items: center; gap: 6px; flex-wrap: wrap; font-size: 11.5px; color: var(--gray); }
:is(#sb, #home) .rd-score-when { font-size: 11.5px; color: var(--gray); }
:is(#sb, #home) .rd-score-sec { font-size: 10.5px; font-weight: 700; color: var(--gray-dim); text-transform: uppercase; letter-spacing: .04em; }
:is(#sb, #home) .rd-score-result {
  display: flex; flex-direction: column; gap: 5px;
  padding: 8px 10px; border: 1px solid var(--border); border-radius: 8px; background: var(--panel);
}
:is(#sb, #home) .rd-score-result-head { display: flex; align-items: center; justify-content: space-between; gap: 8px; }
:is(#sb, #home) .rd-score-class { font-size: 12.5px; font-weight: 600; color: var(--fg); }
:is(#sb, #home) .rd-score-badge {
  flex: 0 0 auto; padding: 1px 7px; border: 1px solid; border-radius: 5px;
  font-size: 10px; font-weight: 700; letter-spacing: .04em;
}
:is(#sb, #home) .rd-score-badge.is-ok { color: var(--ok); border-color: color-mix(in srgb, var(--ok) 50%, transparent); }
:is(#sb, #home) .rd-score-badge.is-fail { color: var(--err); border-color: color-mix(in srgb, var(--err) 50%, transparent); background: color-mix(in srgb, var(--err) 12%, transparent); }
:is(#sb, #home) .rd-score-reason { margin: 0; font-size: 11.5px; color: var(--gray); line-height: 1.45; }
:is(#sb, #home) .rd-score-foot { display: flex; align-items: center; justify-content: space-between; gap: 8px; flex-wrap: wrap; }
:is(#sb, #home) .rd-score-foot .rd-link { padding: 0; font-family: inherit; font-size: 11.5px; }
:is(#sb, #home) .rd-score-result-meta { font-size: 10.5px; color: var(--gray-dim); }
:is(#sb, #home) .rd-chip {
  font-family: var(--mono, ui-monospace, monospace); font-size: 10.5px;
  padding: 1px 7px; border-radius: 999px; border: 1px solid var(--border); color: var(--gray);
}
.rd-demo { display: flex; height: 520px; }
"#;

fn row(out: &Array, label: &str, value: &str) {
    row_copy(out, label, value, "");
}

fn row_copy(out: &Array, label: &str, value: &str, copy: &str) {
    if value.trim().is_empty() {
        return;
    }
    let o = js::obj();
    js::set_str(&o, "key", label);
    js::set_str(&o, "label", label);
    js::set_str(&o, "value", value);
    if !copy.trim().is_empty() {
        js::set_str(&o, "copy", copy);
    }
    out.push(&o.into());
}

fn money(v: f64) -> String {
    format!("${v:.2}")
}

fn entries(v: &JsValue) -> Vec<(String, JsValue)> {
    if !v.is_object() {
        return Vec::new();
    }
    js_sys::Object::entries(&js_sys::Object::from(v.clone()))
        .iter()
        .map(|e| {
            let pair = Array::from(&e);
            (pair.get(0).as_string().unwrap_or_default(), pair.get(1))
        })
        .collect()
}

fn text(v: &JsValue) -> String {
    match v.as_string() {
        Some(s) => s,
        None if js::is_missing(v) => String::new(),
        None => js::describe(v),
    }
}

pub fn view(detail: &JsValue) -> JsValue {
    let out = js::obj();
    let run = js::get(detail, "run");
    let meta = js::get(detail, "metadata");
    js::set_str(&out, "title", &js::get_str(&run, "title"));
    js::set_str(&out, "runSession", &js::get_str(&run, "sessionId"));
    js::set_bool(&out, "worker", js::get_str(detail, "viewing") == "worker");
    js::set_str(&out, "requester", &js::get_str(&meta, "requester"));
    js::set_str(&out, "requestNote", &js::get_str(&meta, "requestNote"));
    let by = js::get_str(&meta, "createdBy");
    if let Some(name) = by.strip_prefix("automation:") {
        js::set_str(&out, "automation", name);
        js::set_str(&out, "requestFrom", &js::get_str(&meta, "source"));
        js::set_str(&out, "createdBy", &by);
    }

    let rows = Array::new();
    let run_id = text(&js::get(&run, "id"));
    let run_line = format!("{} · #{} · {}", run_id, text(&js::get(&run, "number")), js::get_str(&run, "state"));
    row_copy(&rows, "run", &run_line, &run_id);
    row(&rows, "error", &js::get_str(&run, "error"));
    let team = js::get_str(&meta, "team");
    let factory = js::get_str(&meta, "factory");
    let factory_line = format!("{team} / {factory}");
    row_copy(&rows, "factory", &factory_line, &factory_line);
    let sha = js::get_str(&meta, "definitionSha");
    row_copy(&rows, "definition", &sha.chars().take(7).collect::<String>(), &sha);
    let by = js::get_str(&meta, "createdBy");
    row(
        &rows,
        "source",
        &format!("{}{}", js::get_str(&meta, "source"), if by.is_empty() { String::new() } else { format!(" by {by}") }),
    );
    let coordinator = js::get_str(&meta, "coordinator");
    row_copy(&rows, "coordinator", &coordinator, &coordinator);
    let runner = js::get(&meta, "runner");
    let shape = entries(&js::get(&runner, "shape"))
        .into_iter()
        .map(|(k, v)| format!("{k} {}", text(&v)))
        .collect::<Vec<_>>()
        .join(", ");
    let runner_name = js::get_str(&runner, "name");
    let runner_text = [runner_name.clone(), js::get_str(&runner, "image"), shape]
        .into_iter()
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>()
        .join(" · ");
    row_copy(&rows, "runner", &runner_text, &runner_name);
    row(&rows, "harness", &js::get_str(&meta, "harness"));
    row(&rows, "total cost", &money(js::get_num(&meta, "cost")));
    row(&rows, "run time", &duration(js::get_num(&meta, "runtimeMs")));
    let created = js::get_str(&meta, "createdAt");
    if !created.is_empty() {
        let date = js_sys::Date::new(&JsValue::from_str(&created));
        row(&rows, "created", &date.to_locale_string("default", &JsValue::UNDEFINED).as_string().unwrap_or(created));
    }
    js::set(&out, "rows", &rows.into());

    let params = Array::new();
    for (k, v) in entries(&js::get(&meta, "params")) {
        params.push(&JsValue::from_str(&format!("{k}={}", text(&v))));
    }
    js::set(&out, "params", &params.into());

    let models = Array::new();
    for mdl in Array::try_from(js::get(&meta, "models")).unwrap_or_default().iter() {
        let o = js::obj();
        let name = js::get_str(&mdl, "model");
        js::set_str(&o, "key", &name);
        js::set_str(&o, "label", &name);
        js::set_str(&o, "copy", &name);
        js::set_str(
            &o,
            "value",
            &format!(
                "{} in · {} out · {}",
                js::get_num(&mdl, "inputTokens") as i64,
                js::get_num(&mdl, "outputTokens") as i64,
                money(js::get_num(&mdl, "cost"))
            ),
        );
        models.push(&o.into());
    }
    js::set(&out, "models", &models.into());

    let artifacts = js::get(detail, "artifacts");
    let prs = Array::new();
    for pr in Array::try_from(js::get(&artifacts, "prs")).unwrap_or_default().iter() {
        let o = js::obj();
        let repo = js::get_str(&pr, "repo");
        let number = text(&js::get(&pr, "number"));
        let num = format!("{repo}#{number}");
        js::set_str(&o, "key", &num);
        js::set_str(&o, "num", &num);
        js::set_str(&o, "repo", &repo);
        js::set_str(&o, "number", &number);
        js::set_str(&o, "title", &js::get_str(&pr, "title"));
        js::set_str(&o, "state", &js::get_str(&pr, "state"));
        prs.push(&o.into());
    }
    js::set(&out, "prs", &prs.into());
    let sessions = Array::try_from(js::get(&artifacts, "sessions")).unwrap_or_default();
    js::set(&out, "sessions", &sessions.into());
    js::set(&out, "judgements", &js::get(detail, "judgements"));
    out.into()
}

fn tab(st: &str, id: &str, label: &str) -> Node {
    m("button")
        .attr("type", "button")
        .bind("class", &format!("({st}.runTab === '{id}' ? 'rd-tab is-on' : 'rd-tab')"))
        .on("click", &format!("{st}.setRunTab('{id}')"))
        .child(lit(label))
}

fn artifacts(st: &str) -> Node {
    let v = format!("{st}.runInfo");
    m("div").class("rd-section").show(&format!("{st}.runTab === 'artifacts'")).kids(vec![
        m("div").class("rd-head").child(lit("Pull requests")),
        m("button")
            .class("rd-pr")
            .attr("type", "button")
            .for_each(&format!("p in {v}.prs"))
            .key("p.key")
            .on("click", &format!("$store.vcs.openPr(p.repo, p.number)"))
            .kids(vec![
                Node::icon("git-pull-request"),
                m("span")
                    .class("rd-pr-title")
                    .text(&format!("('#' + p.number + ' ' + p.title)")),
                Node::host(pr_state_pill::NAME, &[]).bind("state", "p.state"),
            ]),
        m("p")
            .class("rd-empty")
            .show(&format!("!{v}.prs || {v}.prs.length === 0"))
            .child(lit("No pull requests from this run.")),
        m("div").class("rd-head").child(lit("Worker sessions")),
        m("button")
            .class("rd-link")
            .attr("type", "button")
            .for_each(&format!("s in {v}.sessions"))
            .key("s")
            .on("click", &format!("{st}.openSession(s)"))
            .kids(vec![Node::icon("chat-circle"), m("span").text("s")]),
        m("p")
            .class("rd-empty")
            .show(&format!("!{v}.sessions || {v}.sessions.length === 0"))
            .child(lit("No worker has run yet.")),
    ])
}

fn copy_button(expr: &str) -> Node {
    m("button")
        .class("rd-copy")
        .attr("type", "button")
        .attr("title", "Copy")
        .attr("aria-label", "Copy")
        .show(expr)
        .on("click", &format!("navigator.clipboard && navigator.clipboard.writeText({expr})"))
        .child(Node::icon("copy"))
}

fn metadata(st: &str) -> Node {
    let v = format!("{st}.runInfo");
    m("div").class("rd-section").show(&format!("{st}.runTab === 'metadata'")).kids(vec![
        m("div").class("rd-meta").kids(vec![
            m("div")
                .class("rd-row")
                .for_each(&format!("r in {v}.rows"))
                .key("r.key")
                .kids(vec![
                    m("span").class("rd-key").text("r.label"),
                    m("span").class("rd-val").kids(vec![
                        m("span").text("r.value"),
                        copy_button("r.copy"),
                    ]),
                ]),
            m("div")
                .class("rd-row")
                .show(&format!("{v}.params && {v}.params.length"))
                .kids(vec![
                    m("span").class("rd-key").child(lit("params")),
                    m("span").class("rd-val rd-chips").kids(vec![m("span")
                        .class("rd-chip")
                        .for_each(&format!("p in {v}.params"))
                        .key("p")
                        .text("p")]),
                ]),
            m("div")
                .class("rd-row")
                .for_each(&format!("x in {v}.models"))
                .key("x.key")
                .kids(vec![
                    m("span").class("rd-key").child(lit("model")),
                    m("span").class("rd-val").kids(vec![
                        m("span").text("x.label"),
                        copy_button("x.copy"),
                        m("span").class("rd-model-usage").text("x.value"),
                    ]),
                ]),
        ]),
    ])
}

fn judgements(st: &str) -> Node {
    let v = format!("{st}.runInfo");
    m("div").class("rd-section").show(&format!("{st}.runTab === 'judgements'")).kids(vec![
        m("div").class("rd-head").child(lit("Judgements")),
        m("article")
            .class("rd-score")
            .for_each(&format!("s in ({v}.judgements || [])"))
            .key("s.key")
            .kids(vec![
                m("div").class("rd-score-name").text("s.judgeName"),
                m("p").class("rd-score-desc").show("s.judgeDescription").text("s.judgeDescription"),
                m("div")
                    .class("rd-score-meta")
                    .show("s.worker")
                    .kids(vec![
                        m("span").child(lit("Agent:")),
                        crate::components::name_tag::inline(st, "s.worker"),
                    ]),
                m("div")
                    .class("rd-score-when")
                    .show("s.createdAt")
                    .text(&format!("'Judged ' + {st}.relAgo(s.createdAt)")),
                m("div").class("rd-score-sec").child(lit("Score")),
                m("div").class("rd-score-result").kids(vec![
                    m("div").class("rd-score-result-head").kids(vec![
                        m("span")
                            .class("rd-score-class")
                            .text("s.classificationTitle || s.classification"),
                        m("span")
                            .bind("class", &format!("'rd-score-badge ' + (s.passed ? 'is-ok' : 'is-fail')"))
                            .text("s.passed ? 'PASS' : 'FAIL'"),
                    ]),
                    m("p")
                        .class("rd-score-reason")
                        .show("s.labelDescription")
                        .text("s.labelDescription"),
                ]),
                m("div").class("rd-score-foot").kids(vec![
                    m("span").class("rd-score-result-meta").text("s.result"),
                    m("button")
                        .class("rd-link")
                        .attr("type", "button")
                        .show("s.judgingSession")
                        .on("click", &format!("{st}.openSession(s.judgingSession)"))
                        .kids(vec![Node::icon("gavel"), m("span").child(lit("View judge run"))]),
                ]),
            ]),
        m("p")
            .class("rd-empty")
            .show(&format!("!{v}.judgements || {v}.judgements.length === 0"))
            .child(lit("No judgements for this run yet.")),
    ])
}

pub fn panel(st: &str) -> Node {
    let v = format!("{st}.runInfo");
    m("aside")
        .class("rd")
        .attr("aria-label", "Run details")
        .show(&format!("{st}.runTab && {st}.runDetail.run"))
        .kids(vec![
            m("button")
                .class("rd-parent")
                .attr("type", "button")
                .show(&format!("{v}.worker"))
                .on("click", &format!("{st}.openSession({v}.runSession)"))
                .kids(vec![Node::icon("arrow-bend-up-left"), m("span").text(&format!("'Part of run ' + {v}.title"))]),
            m("div").class("rd-tabs").kids(vec![
                tab(st, "artifacts", "Artifacts"),
                tab(st, "metadata", "Metadata"),
                tab(st, "judgements", "Judgements"),
            ]),
            artifacts(st),
            metadata(st),
            judgements(st),
        ])
}

pub fn demo() -> Node {
    m("div").class("rd-demo").child(panel(crate::components::samples::EXPR))
}

pub fn register() {
    css::inject("run-details", CSS);
}
