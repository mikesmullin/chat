use rustex1_kit::h::{m, Node};

use crate::components::{
    group_card, samples, session, tool_bash_card, tool_browser_evaluate_card,
    tool_browser_open_card, tool_call_card, tool_codemode_card, tool_vcs_pr_card,
};
use crate::css;

pub const KIND: &str = "tool_group";
pub const ICON: &str = "stack";

pub const CSS: &str = r#"
.tool-group-demo { width: min(560px, 100%); }
.tool-group-demo .mjs-chat.mode-sidebar { border-left: 0; }
"#;

pub fn leaves(st: &str, v: &str) -> Vec<Node> {
    let mut out = Vec::new();
    out.extend(tool_call_card::parts(st, v));
    out.extend(tool_bash_card::parts(st, v));
    out.extend(tool_codemode_card::parts(st, v));
    out.extend(tool_browser_evaluate_card::parts(st, v));
    out.extend(tool_browser_open_card::parts(st, v));
    out.extend(tool_vcs_pr_card::parts(st, v));
    out
}

pub fn parts(st: &str, v: &str) -> Vec<Node> {
    vec![group_card::shell(
        st,
        v,
        KIND,
        "tool-group-card",
        ICON,
        group_card::summary(v),
        "k",
        leaves(st, "k"),
    )]
}

pub fn demo() -> Node {
    let st = samples::EXPR;
    let mut card = m("div").class("mjs-chat mode-sidebar");
    for id in ["tg-open", "tg-closed"] {
        let v = samples::row(id);
        card = card.child(session::row(st, &v, parts(st, &v)));
    }
    m("div").class("tool-group-demo").child(card)
}

pub fn register() {
    css::inject("tool-group-card", CSS);
}
