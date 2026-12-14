use rustex1_kit::h::{m, Node};
use rustex1_kit::js;
use wasm_bindgen::JsValue;

use crate::components::{fold_card, samples, session, ui_duration};
use crate::css;

pub const FROM: &str = "blueprint";

pub const CSS: &str = r#"
:is(#sb, #home) .stage-msg { display: flex; flex-direction: column; gap: 2px; padding: 2px 0; }
:is(#sb, #home) .stage-msg + .stage-msg { margin-top: 6px; }
:is(#sb, #home) .stage-msg-summary { font-weight: 600; }
:is(#sb, #home) .stage-done {
  display: flex; align-items: center; gap: 8px; width: 100%;
  margin: 2px 0 8px; padding: 6px 8px; border-radius: 8px; border: 0;
  background: transparent; color: var(--fg); font: inherit; font-size: 13px; text-align: left; cursor: pointer;
}
:is(#sb, #home) .stage-done:hover { background: var(--panel-2); }
:is(#sb, #home) .stage-done:focus-visible { outline: 2px solid var(--accent); outline-offset: 1px; }
:is(#sb, #home) .stage-done-cube { font-size: 15px; flex: none; }
:is(#sb, #home) .stage-done-title { font-weight: 600; }
:is(#sb, #home) .stage-done-when { color: var(--gray-dim); }
:is(#sb, #home) .stage-done-mark { flex: none; font-size: 15px; }
:is(#sb, #home) .stage-done-mark.is-success { color: var(--pastel-green, #22c55e); }
:is(#sb, #home) .stage-done-mark.is-fail { color: var(--danger, #d9534f); }
:is(#sb, #home) .stage-done-err { color: var(--danger, #d9534f); min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
.stage-event-demo { width: min(640px, 100%); }
.stage-event-demo .mjs-chat.mode-sidebar { border-left: 0; }
"#;

fn duration(ms: f64) -> String {
    let s = (ms / 1000.0).floor() as i64;
    if s < 60 { format!("{s}s") } else { format!("{}min {}s", s / 60, s % 60) }
}

pub fn prepare(row: &JsValue) {
    if js::get_str(row, "kind") != "user" || js::get_str(row, "from") != FROM {
        return;
    }
    let text = js::get_str(row, "text");
    let event = text
        .find("<!-- blueprint ")
        .and_then(|at| {
            let rest = &text[at + "<!-- blueprint ".len()..];
            rest.find(" -->").map(|end| rest[..end].to_string())
        })
        .and_then(|json| js_sys::JSON::parse(&json).ok());
    let Some(event) = event else {
        js::set_str(row, "kind", "system");
        js::set_str(row, "text", "Reminded the coordinating worker to route the run.");
        return;
    };
    let ms = js::get(&event, "ms").as_f64().unwrap_or(0.0);
    let ok = js::get_str(&event, "state") == "success";
    js::set_str(&event, "verdict", &if ok { format!("Completed in {}", duration(ms)) } else { format!("Failed after {}", duration(ms)) });
    js::set_bool(&event, "ok", ok);
    js::set_str(&event, "stageVar", &crate::helpers::stage_var(&js::get_str(&event, "stage")));
    let list = js::get(&event, "messages");
    let count = if js_sys::Array::is_array(&list) { js_sys::Array::from(&list).length() } else { 0 };
    js::set_num(&event, "count", count as f64);
    js::set_str(row, "kind", "stage_event");
    js::set(row, "event", &event);
    js::set_bool(row, "expanded", true);
}

pub fn parts(st: &str, v: &str) -> Vec<Node> {
    let e = format!("{v}.event");
    let messages = fold_card::fold_as(
        st,
        v,
        "fold-stage-msgs",
        "",
        fold_card::head_dyn(
            "'ph ph-envelope-simple'",
            &format!("'Received ' + {e}.count + ({e}.count === 1 ? ' message' : ' messages') + ' from ' + {e}.worker + ' worker'"),
            None,
        ),
        m("div").class("fold-body").child(
            m("div")
                .class("stage-msg")
                .for_each(&format!("msg in {e}.messages"))
                .kids(vec![m("span").class("stage-msg-summary").text("msg.summary"), m("span").text("msg.detail")]),
        ),
    )
    .show(&format!("{e}.count > 0"));
    let done = m("button")
        .class("stage-done")
        .attr("type", "button")
        .bind("title", &format!("('Open the ' + {e}.worker + ' session')"))
        .on("click", &format!("{st}.openSession({e}.session)"))
        .kids(vec![
            m("i").class("ph ph-cube stage-done-cube").attr("aria-hidden", "true").bind("style", &format!("('color: var(' + {e}.stageVar + ', var(--mjs-accent))')")),
            m("span").class("stage-done-title").text(&format!("{e}.stageTitle")),
            m("span").class("stage-done-when").text(&format!("{e}.verdict")),
            m("i").attr("aria-hidden", "true").bind("class", &format!("({e}.ok ? 'ph ph-check-circle stage-done-mark is-success' : 'ph ph-x-circle stage-done-mark is-fail')")),
            m("span").class("stage-done-err").show(&format!("!{e}.ok && {e}.error")).text(&format!("{e}.error")),
        ]);
    vec![m("div").iff(&format!("{v}.kind === 'stage_event'")).kids(vec![messages, done])]
}

pub fn running(st: &str) -> Node {
    let activity = format!("({st}.stageActivities[{st}.activeId] || {{}})");
    m("button").class("stage-done").attr("type", "button")
        .show(&format!("{activity}.session"))
        .on("click", &format!("{st}.openSession({activity}.session)"))
        .kids(vec![Node::icon("cube"), m("span").class("stage-done-title").text(&format!("{activity}.title")),
            m("span").class("stage-done-when").child(rustex1_kit::h::lit("Running")),
            ui_duration::live(&format!("{activity}.startedAt"), "'0s'", false)])
}

pub fn demo() -> Node {
    let (st, v) = (samples::EXPR, samples::row("stage_event"));
    m("div").class("stage-event-demo").child(m("div").class("mjs-chat mode-sidebar").child(session::row(st, &v, parts(st, &v))))
}

pub fn register() {
    css::inject("stage-event-card", CSS);
}
