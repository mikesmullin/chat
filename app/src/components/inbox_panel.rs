use rustex1_kit::h::{lit, m, Node};

use crate::css;

pub fn panel(st: &str) -> Node {
    m("div")
        .class("agent-editor inbox-panel")
        .show(&format!("{st}.folderOpen"))
        .kids(vec![m("div").class("agent-editor-head").kids(vec![
            Node::icon("tray"),
            m("span").class("agent-editor-title").child(lit("Edit queue")),
        ])])
}

pub fn demo() -> Node {
    panel(crate::components::samples::EXPR)
}

pub fn register() {
    css::inject("inbox-panel", "");
}
