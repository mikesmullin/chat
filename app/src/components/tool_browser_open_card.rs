use rustex1_kit::h::{m, Node};
use wasm_bindgen::JsValue;

use crate::components::{samples, session, tool_call_card};
use crate::css;

pub const ICON: &str = "globe-hemisphere-east";
pub const KIND: &str = "tool_browser_open";

pub const CSS: &str = r#"
.tool-browser-open-demo { width: min(560px, 100%); }
.tool-browser-open-demo .mjs-chat.mode-sidebar { border-left: 0; }
"#;

pub fn prepare(row: &JsValue) {
    let url = tool_call_card::arg_str(row, &["url"]);
    tool_call_card::set_labels(row, "opening", "opened", &url);
    tool_call_card::mark_call_simple(row, &url);
}

pub fn phrase(n: usize, running: bool) -> String {
    format!("{} {n} {}", if running { "opening" } else { "opened" }, if n == 1 { "page" } else { "pages" })
}

pub fn brief(n: usize) -> String {
    format!("{n} {}", if n == 1 { "browse" } else { "browses" })
}

pub fn parts(st: &str, v: &str) -> Vec<Node> {
    vec![tool_call_card::card(
        st,
        v,
        KIND,
        "fold-tool-browser-open",
        ICON,
        tool_call_card::body(v, &format!("{v}.args.url || ''")),
    )]
}

pub fn demo() -> Node {
    let (st, v) = (samples::EXPR, samples::row(KIND));
    m("div").class("tool-browser-open-demo").child(
        m("div")
            .class("mjs-chat mode-sidebar")
            .child(session::row(st, &v, parts(st, &v))),
    )
}

pub fn register() {
    css::inject("tool-browser-open-card", CSS);
}
