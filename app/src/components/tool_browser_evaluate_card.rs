use rustex1_kit::h::{m, Node};
use wasm_bindgen::JsValue;

use crate::components::{samples, session, tool_call_card};
use crate::css;

pub const ICON: &str = "code";
pub const KIND: &str = "tool_browser_evaluate";

pub const CSS: &str = r#"
.tool-browser-evaluate-demo { width: min(560px, 100%); }
.tool-browser-evaluate-demo .mjs-chat.mode-sidebar { border-left: 0; }
"#;

pub fn prepare(row: &JsValue) {
    let expression = tool_call_card::arg_str(row, &["expression", "script"]);
    tool_call_card::set_labels(row, "evaluating", "evaluated", &expression);
    tool_call_card::mark_call_simple(row, &expression);
}

pub fn phrase(n: usize, running: bool) -> String {
    format!("{} {n} {}", if running { "evaluating" } else { "evaluated" }, if n == 1 { "expression" } else { "expressions" })
}

pub fn brief(n: usize) -> String {
    format!("{n} {}", if n == 1 { "eval" } else { "evals" })
}

pub fn parts(st: &str, v: &str) -> Vec<Node> {
    vec![tool_call_card::card(
        st,
        v,
        KIND,
        "fold-tool-browser-evaluate",
        ICON,
        tool_call_card::body(v, &format!("{v}.args.expression || ''")),
    )]
}

pub fn demo() -> Node {
    let (st, v) = (samples::EXPR, samples::row(KIND));
    m("div").class("tool-browser-evaluate-demo").child(
        m("div")
            .class("mjs-chat mode-sidebar")
            .child(session::row(st, &v, parts(st, &v))),
    )
}

pub fn register() {
    css::inject("tool-browser-evaluate-card", CSS);
}
