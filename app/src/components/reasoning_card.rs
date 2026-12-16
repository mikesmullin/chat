use rustex1_kit::h::{lit, m, Node};
use rustex1_kit::js;
use wasm_bindgen::JsValue;

use crate::components::{fold_card, samples, session, ui_duration};
use crate::css;

pub const CSS: &str = r#"
.reasoning-demo { width: min(560px, 100%); }
.reasoning-demo .mjs-chat.mode-sidebar { border-left: 0; }
:is(#sb, #home) .fold-reasoning .fold-body { font-family: var(--mjs-sans); }
:is(#sb, #home) .fold-stream.is-partial .fold-stream-body {
  max-height: calc(var(--lh) * 5); overflow: hidden; line-height: var(--lh);
  display: flex; flex-direction: column; justify-content: flex-end;
}
:is(#sb, #home) .fold-gist { font-weight: 400; opacity: .7; }
:is(#sb, #home) .fold-card:not(.is-collapsed) .fold-gist { display: none; }
"#;

pub fn prepare(row: &JsValue) {
    let text = js::get_str(row, "text");
    let lines: Vec<&str> = text.lines().collect();
    js::set_str(row, "partialText", &lines.iter().take(session::PARTIAL_LINES).copied().collect::<Vec<_>>().join("\n"));
    js::set_num(row, "moreLines", lines.len().saturating_sub(session::PARTIAL_LINES) as f64);
    js::set_bool(row, "twoState", lines.len() <= session::PARTIAL_LINES);
    let label = match js::get(row, "ms").as_f64() {
        Some(ms) => format!("Thought for {}", ui_duration::format_ms(ms)),
        None => "Thought".to_string(),
    };
    js::set_str(row, "label", &label);
    js::set_str(row, "gist", &text.split_whitespace().collect::<Vec<_>>().join(" ").chars().take(400).collect::<String>());
}

pub const STREAM_ID: &str = "stream-reasoning";

pub fn stream_row() -> JsValue {
    let row = js::obj();
    js::set_str(&row, "id", STREAM_ID);
    js::set_str(&row, "kind", "reasoning");
    js::set_bool(&row, "running", true);
    row.into()
}

pub fn stream(st: &str) -> Node {
    let v = format!("{st}.streamRow");
    fold_card::fold_lvl(
        st,
        &v,
        "fold-reasoning fold-stream",
        "false",
        vec![
            m("i").bind("class", "'ph ph-brain'"),
            m("span").class("fold-label shimmer").child(lit("Thinking")),
        ],
        m("div")
            .class("fold-body md-body fold-stream-body")
            .attr("data-live-stream", "reasoning")
            .ignore(),
    )
}

pub fn parts(st: &str, v: &str) -> Vec<Node> {
    let level = fold_card::lvl(v);
    vec![fold_card::fold_lvl(
        st,
        v,
        "fold-reasoning",
        "false",
        vec![
            m("i").bind("class", "'ph ph-brain'"),
            m("span").class("fold-label").kids(vec![
                m("span").text(&format!("{v}.label || 'Thought'")),
                m("span").class("fold-gist").text(&format!("' ' + ({v}.gist || '')")),
            ]),
        ],
        m("div").class("fold-body-wrap").kids(vec![
            m("div")
                .iff(&format!("{level} === 'partial'"))
                .kids(vec![
                    fold_card::pre(&format!("{v}.partialText || ''")),
                    fold_card::more(&format!("{v}.moreLines")),
                ]),
            m("div")
                .class("fold-body md-body")
                .iff(&format!("{level} === 'expanded'"))
                .inner_html(&format!("{v}.html || {v}.text")),
        ]),
    )
    .iff(&format!("{v}.kind === 'reasoning'"))]
}

pub fn demo() -> Node {
    let (st, v) = (samples::EXPR, samples::row("reasoning"));
    m("div").class("reasoning-demo").child(
        m("div")
            .class("mjs-chat mode-sidebar")
            .child(session::row(st, &v, parts(st, &v))),
    )
}

pub fn register() {
    css::inject("reasoning-card", CSS);
}
