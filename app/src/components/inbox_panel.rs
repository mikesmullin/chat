use rustex1_kit::h::{m, Node};

use crate::components::page;
use crate::css;

pub fn panel(st: &str) -> Node {
    m("div")
        .class("agent-editor inbox-panel")
        .show(&format!("{st}.folderOpen"))
        .kids(vec![page::title("Edit queue", "tray")])
}

#[allow(dead_code)]
pub fn demo() -> Node {
    panel(crate::components::samples::EXPR)
}

pub fn register() {
    css::inject("inbox-panel", "");
}
