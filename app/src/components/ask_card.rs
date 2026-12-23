use rustex1_kit::h::{lit, m, Node};
use rustex1_kit::js;
use wasm_bindgen::{JsCast, JsValue};

use crate::components::card::{self, CardOpts};
use crate::components::{samples, session};
use crate::css;

pub const TOOL: &str = "chat__ask";
pub const KIND: &str = "ask";
pub const ICON: &str = "question";

pub fn phrase(n: usize, running: bool) -> String {
    format!(
        "{} {n} {}",
        if running { "asking" } else { "asked" },
        if n == 1 { "question" } else { "questions" }
    )
}

pub fn brief(n: usize) -> String {
    format!("{n} {}", if n == 1 { "ask" } else { "asks" })
}

pub const CSS: &str = r#"
:is(#sb, #home) .ask-card {
  border: 1px solid var(--border); border-radius: 12px; background: var(--panel);
  overflow: hidden; max-width: 640px; margin: 4px 0;
}
:is(#sb, #home) .ask-head {
  display: flex; align-items: center; gap: 6px; padding: 8px 14px;
  background: var(--panel-2); color: var(--gray-dim); font-size: 11.5px; font-weight: 600;
}
:is(#sb, #home) .ask-head .ph { font-size: 13px; }
:is(#sb, #home) .ask-q { padding: 10px 14px 6px; display: flex; flex-direction: column; gap: 2px; min-width: 0; }
:is(#sb, #home) .ask-q + .ask-q { border-top: 1px solid var(--border); }
:is(#sb, #home) .ask-text { padding: 0 0 6px; font-size: 13px; font-weight: 600; color: var(--text, #f1f3f6); }
:is(#sb, #home) .ask-opt {
  display: flex; align-items: center; gap: 10px; width: 100%;
  padding: 6px 8px; border: 1px solid transparent; border-radius: 8px;
  background: transparent; color: var(--text, #f1f3f6); font: inherit; font-size: 13px; text-align: left; cursor: pointer;
}
:is(#sb, #home) .ask-opt:hover:not(:disabled) { background: var(--panel-2); color: #fff; }
:is(#sb, #home) .ask-opt:focus-visible { outline: 2px solid var(--accent); outline-offset: 1px; }
:is(#sb, #home) .ask-opt.is-picked { border-color: var(--accent); background: color-mix(in srgb, var(--accent) 12%, transparent); color: #fff; }
:is(#sb, #home) .ask-opt:disabled { cursor: default; }
:is(#sb, #home) .ask-opt:disabled:not(.is-picked) { opacity: .55; }
:is(#sb, #home) .ask-n {
  flex: none; width: 20px; height: 20px; border-radius: 5px; border: 1px solid var(--border);
  display: inline-flex; align-items: center; justify-content: center; font-size: 11px; color: var(--gray-dim);
}
:is(#sb, #home) .ask-opt.is-picked .ask-n { border-color: var(--accent); color: var(--accent); }
:is(#sb, #home) .ask-label { flex: 1 1 auto; min-width: 0; }
:is(#sb, #home) .ask-rec { flex: none; font-size: 11px; color: var(--gray-dim); }
:is(#sb, #home) .ask-other {
  margin: 4px 0 4px 38px; padding: 6px 10px; border-radius: 8px; border: 1px solid var(--border);
  background: var(--panel-2); color: var(--text, #f1f3f6); font: inherit; font-size: 13px;
}
:is(#sb, #home) .ask-other:focus { outline: none; border-color: var(--accent); }
:is(#sb, #home) .ask-foot {
  display: flex; align-items: center; justify-content: flex-end; gap: 12px;
  padding: 8px 14px; border-top: 1px solid var(--border);
}
:is(#sb, #home) .ask-hint { margin-right: auto; font-size: 11.5px; color: var(--gray-dim); }
:is(#sb, #home) .ask-submit {
  padding: 5px 12px; border-radius: 8px; border: 1px solid var(--accent);
  background: var(--accent); color: var(--bg, #111); font: inherit; font-size: 12.5px; font-weight: 600; cursor: pointer;
}
:is(#sb, #home) .ask-submit:disabled { background: var(--panel-2); border-color: var(--border); color: var(--gray-dim); cursor: default; }
.ask-demo { width: min(640px, 100%); }
.ask-demo .mjs-chat.mode-sidebar { border-left: 0; }
:is(#sb, #home) .fold-ask-card.is-pending > .fold-head { color: var(--text, #f1f3f6); }
"#;

fn arr(v: JsValue) -> js_sys::Array {
    if js_sys::Array::is_array(&v) { v.into() } else { js_sys::Array::new() }
}

pub fn parse(text: &str) -> JsValue {
    js_sys::JSON::parse(text).unwrap_or_else(|_| js::obj().into())
}

pub fn is_ask(row: &JsValue) -> bool {
    js::get_str(row, "kind") == "tool_result" && js::get_str(row, "name") == TOOL
}

pub fn prepare(row: &JsValue) {
    if !is_ask(row) {
        return;
    }
    let parsed = parse(&js::get_str(row, "text"));
    js::set_str(row, "kind", KIND);
    js::set_bool(row, "answered", false);
    js::set_str(row, "askId", &js::get_str(&parsed, "ask"));
    js::set(row, "questions", &js::get(&parsed, "questions"));
    js::set_str(row, "askFrom", &js::get_str(&parsed, "from"));
}

fn edit(drafts: &JsValue, id: &str, change: impl FnOnce(&JsValue)) -> JsValue {
    let copy = js_sys::JSON::stringify(drafts).ok().and_then(|t| t.as_string()).and_then(|t| js_sys::JSON::parse(&t).ok()).unwrap_or_else(|| js::obj().into());
    let mut d = js::get(&copy, id);
    if js::is_missing(&d) {
        d = js::obj().into();
        js::set(&copy, id, &d);
    }
    for key in ["picks", "others"] {
        if !js_sys::Array::is_array(&js::get(&d, key)) {
            js::set(&d, key, &js_sys::Array::new().into());
        }
    }
    change(&d);
    copy
}

pub fn view(row: &JsValue, records: &JsValue, drafts: &JsValue) -> JsValue {
    let id = js::get_str(row, "askId");
    let or_empty = |v: JsValue| if js::is_missing(&v) { JsValue::from(js::obj()) } else { v };
    let record = or_empty(js::get(records, &id));
    let answered = js::get_str(&record, "status") == "answered";
    let answers = arr(js::get(&record, "answers"));
    let draft = or_empty(js::get(drafts, &id));
    let picks = arr(js::get(&draft, "picks"));
    let others = arr(js::get(&draft, "others"));
    let questions = arr(js::get(row, "questions"));
    let out_questions = js_sys::Array::new();
    let mut complete = true;
    for (qi, q) in questions.iter().enumerate() {
        let qi = qi as u32;
        let (pick, other_text) = if answered {
            let a = or_empty(answers.get(qi));
            if js::get_bool(&a, "other") {
                (Some(-1.0), js::get_str(&a, "text"))
            } else {
                (js::get(&a, "choice").as_f64(), String::new())
            }
        } else {
            (picks.get(qi).as_f64(), others.get(qi).as_string().unwrap_or_default())
        };
        let recommended = js::get(&q, "recommended").as_f64();
        let options = js_sys::Array::new();
        let labels = arr(js::get(&q, "options"));
        for (oi, label) in labels.iter().enumerate() {
            let o = js::obj();
            js::set_num(&o, "index", oi as f64);
            js::set_num(&o, "n", oi as f64 + 1.0);
            js::set(&o, "label", &label);
            js::set_bool(&o, "recommended", recommended == Some(oi as f64));
            js::set_bool(&o, "picked", pick == Some(oi as f64));
            options.push(&o);
        }
        let allow_other = js::get(&q, "allowOther").as_bool().unwrap_or(true);
        let other_picked = pick == Some(-1.0);
        let done = match pick {
            Some(p) if p >= 0.0 => true,
            Some(_) => !other_text.trim().is_empty(),
            None => false,
        };
        complete &= done;
        let v = js::obj();
        js::set_num(&v, "index", qi as f64);
        js::set(&v, "question", &js::get(&q, "question"));
        js::set(&v, "options", &options.into());
        js::set_bool(&v, "allowOther", allow_other);
        js::set_num(&v, "otherN", labels.length() as f64 + 1.0);
        js::set_bool(&v, "otherPicked", other_picked);
        js::set_str(&v, "otherText", &other_text);
        out_questions.push(&v);
    }
    let out = js::obj();
    js::set_str(&out, "id", &id);
    js::set(&out, "questions", &out_questions.into());
    js::set_bool(&out, "answered", answered);
    js::set_bool(&out, "complete", complete && questions.length() > 0);
    js::set_str(&out, "answeredBy", &js::get_str(&record, "answeredBy"));
    js::set_str(&out, "answeredAt", &js::get_str(&record, "answeredAt"));
    js::set_bool(&out, "busy", js::get_bool(&draft, "busy"));
    js::set_str(&out, "error", &js::get_str(&draft, "error"));
    out.into()
}

pub fn choose(drafts: &JsValue, id: &str, qi: u32, oi: f64) -> JsValue {
    edit(drafts, id, |d| {
        js::get(d, "picks").unchecked_into::<js_sys::Array>().set(qi, JsValue::from_f64(oi));
        js::set_str(d, "error", "");
    })
}

pub fn typed(drafts: &JsValue, id: &str, qi: u32, text: &str) -> JsValue {
    edit(drafts, id, |d| js::get(d, "others").unchecked_into::<js_sys::Array>().set(qi, JsValue::from_str(text)))
}

pub fn set_busy(drafts: &JsValue, id: &str, busy: bool, error: &str) -> JsValue {
    edit(drafts, id, |d| {
        js::set_bool(d, "busy", busy);
        js::set_str(d, "error", error);
    })
}

pub fn payload(view: &JsValue) -> JsValue {
    let answers = js_sys::Array::new();
    for q in arr(js::get(view, "questions")).iter() {
        let a = js::obj();
        if js::get_bool(&q, "otherPicked") {
            js::set_str(&a, "other", &js::get_str(&q, "otherText"));
        } else if let Some(o) = arr(js::get(&q, "options")).iter().find(|o| js::get_bool(o, "picked")) {
            js::set(&a, "choice", &js::get(&o, "index"));
        }
        answers.push(&a);
    }
    let out = js::obj();
    js::set(&out, "answers", &answers.into());
    out.into()
}

pub fn parts(st: &str, v: &str) -> Vec<Node> {
    let option = m("button")
        .attr("type", "button")
        .for_each("o in q.options")
        .key("o.index")
        .bind("class", "(o.picked ? 'ask-opt is-picked' : 'ask-opt')")
        .bind("aria-pressed", "(o.picked ? 'true' : 'false')")
        .bind("disabled", "a.answered || a.busy")
        .on("click", &format!("{st}.askChoose(a.id, q.index, o.index)"))
        .kids(vec![
            m("span").class("ask-n").attr("aria-hidden", "true").text("o.n"),
            m("span").class("ask-label").text("o.label"),
            m("span").class("ask-rec").show("o.recommended").child(lit("Recommended")),
        ]);
    let other = m("button")
        .attr("type", "button")
        .show("q.allowOther")
        .bind("class", "(q.otherPicked ? 'ask-opt is-picked' : 'ask-opt')")
        .bind("aria-pressed", "(q.otherPicked ? 'true' : 'false')")
        .bind("disabled", "a.answered || a.busy")
        .on("click", &format!("{st}.askChoose(a.id, q.index, -1)"))
        .kids(vec![
            m("span").class("ask-n").attr("aria-hidden", "true").text("q.otherN"),
            m("span").class("ask-label").child(lit("Other")),
        ]);
    let typed = m("input")
        .class("ask-other")
        .attr("type", "text")
        .attr("placeholder", "Type your answer")
        .attr("aria-label", "Your answer")
        .show("q.otherPicked")
        .bind("value", "q.otherText")
        .bind("disabled", "a.answered || a.busy")
        .on("input", &format!("{st}.askType(a.id, q.index, $event.target.value)"))
        .on("keydown.enter", &format!("a.complete && {st}.askSubmit(a.id)"));
    let question = m("div")
        .class("ask-q")
        .attr("role", "group")
        .for_each("q in a.questions")
        .key("q.index")
        .bind("aria-label", "q.question")
        .kids(vec![m("div").class("ask-text").text("q.question"), option, other, typed]);

    let head = card::head(
        ICON,
        m("span")
            .class("fold-label")
            .text(&format!(
                "(({v}.askFrom || {v}.handle) ? ({v}.askFrom || {v}.handle) + (a.answered ? ' asked' : ' asks') : 'Questions')"
            )),
        Some("(a.questions && a.questions.length > 0 ? a.questions[0].question : '')"),
        Vec::new(),
    );
    let body = m("div").class("fold-body tool-body").child(
        m("div").class("ask-card").kids(vec![
            question,
            m("div").class("ask-foot").kids(vec![
                m("span").class("ask-hint").text(&format!(
                    "a.error || (a.answered ? ('Answered' + (a.answeredBy ? ' by ' + a.answeredBy : '') + (a.answeredAt ? ' · ' + {st}.relAgo(a.answeredAt) : '')) : (a.complete ? '' : 'Answer all questions before submitting.'))"
                )),
                m("button")
                    .class("ask-submit")
                    .attr("type", "button")
                    .show("!a.answered")
                    .bind("disabled", "!a.complete || a.busy")
                    .on("click", &format!("{st}.askSubmit(a.id)"))
                    .text("(a.busy ? 'Submitting…' : 'Submit answers')"),
            ]),
        ]),
    );

    vec![m("div").iff(&format!("{v}.kind === '{KIND}'")).child(
        m("div")
            .for_each(&format!("a in [{st}.askView({v})]"))
            .key("a.id")
            .child(card::render(
                st,
                v,
                CardOpts {
                    class: "fold-ask-card",
                    default: "(a.answered ? 'collapsed' : 'expanded')",
                    has_partial: false,
                    head_only_toggle: true,
                    failed: "false",
                    extra_class: "(!a.answered ? ' is-pending' : ' is-answered')",
                },
                head,
                body,
            )),
    )]
}

pub fn demo() -> Node {
    let (st, v) = (samples::EXPR, samples::row("ask"));
    m("div").class("ask-demo").child(m("div").class("mjs-chat mode-sidebar").child(session::row(st, &v, parts(st, &v))))
}

pub fn register() {
    css::inject("ask-card", CSS);
}
