use rustex1_kit::h::{m, Node};

use crate::components::{
    group_card::{self, GroupSpec},
    samples, session, tool_card,
};
use crate::css;

pub const KIND: &str = "tool_group";
pub const ICON: &str = "stack";

pub const CSS: &str = r#"
.tool-group-demo { width: min(560px, 100%); }
.tool-group-demo .mjs-chat.mode-sidebar { border-left: 0; }
"#;

pub fn parts(st: &str, v: &str) -> Vec<Node> {
    let default = format!("({v}.defaultLevel || 'collapsed')");
    vec![group_card::render(
        st,
        v,
        GroupSpec {
            kind: KIND,
            class: "tool-group-card",
            icon: ICON,
            heading: group_card::text_heading(v),
            summary: None,
            default: &default,
            has_partial: true,
            item_var: "k",
            items: tool_card::parts(st, "k"),
        },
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
