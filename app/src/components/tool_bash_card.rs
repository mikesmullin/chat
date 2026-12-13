use rustex1_kit::h::{m, Node};
use rustex1_kit::js;
use wasm_bindgen::JsValue;

use crate::components::{samples, session, tool_call_card};
use crate::css;

pub const ICON: &str = "terminal-window";
pub const KIND: &str = "tool_bash";

const DEFAULT_TIMEOUT_SECS: f64 = 180.0;

pub const CSS: &str = r#"
.tool-bash-demo { width: min(560px, 100%); }
.tool-bash-demo .mjs-chat.mode-sidebar { border-left: 0; }
"#;

pub fn prepare(row: &JsValue) {
    let command = tool_call_card::arg_str(row, &["command"]);
    tool_call_card::set_labels(row, "running", "ran", &command);
    tool_call_card::mark_call_simple(row, &command);
    let timeout = js::get(&js::get(row, "args"), "timeout").as_f64().unwrap_or(DEFAULT_TIMEOUT_SECS);
    js::set_str(row, "timeoutText", &format!("Timeout {timeout}s"));
}

pub fn phrase(n: usize, running: bool) -> String {
    format!("{} {n} {}", if running { "running" } else { "ran" }, if n == 1 { "command" } else { "commands" })
}

pub fn brief(n: usize) -> String {
    format!("{n} {}", if n == 1 { "cmd" } else { "cmds" })
}

pub fn parts(st: &str, v: &str) -> Vec<Node> {
    vec![tool_call_card::card(
        st,
        v,
        KIND,
        "fold-tool-bash",
        ICON,
        tool_call_card::body_with(
            v,
            &format!("{v}.args.command || ''"),
            vec![m("span").text(&format!("{v}.timeoutText"))],
        ),
    )]
}

pub fn demo() -> Node {
    let (st, v) = (samples::EXPR, samples::row(KIND));
    m("div").class("tool-bash-demo").child(
        m("div")
            .class("mjs-chat mode-sidebar")
            .child(session::row(st, &v, parts(st, &v))),
    )
}

pub fn register() {
    css::inject("tool-bash-card", CSS);
}
