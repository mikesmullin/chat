use rustex1_kit::h::{m, Node};

use crate::components::{
    group_card::{self, GroupSpec},
    reasoning_card, samples, session,
};
use crate::css;

pub const KIND: &str = "thought_group";

pub const CSS: &str = r#"
.thought-group-demo { width: min(560px, 100%); }
.thought-group-demo .mjs-chat.mode-sidebar { border-left: 0; }
"#;

pub fn parts(st: &str, v: &str) -> Vec<Node> {
    vec![group_card::render(
        st,
        v,
        GroupSpec {
            kind: KIND,
            class: "thought-group-card",
            icon: "brain",
            heading: group_card::duration_heading(v, "Thinking for ", "Thought for "),
            summary: None,
            default: "'collapsed'",
            has_partial: true,
            item_var: "k",
            items: reasoning_card::parts(st, "k"),
        },
    )]
}

pub fn demo() -> Node {
    let (st, v) = (samples::EXPR, samples::row("thought_group"));
    m("div").class("thought-group-demo").child(
        m("div")
            .class("mjs-chat mode-sidebar")
            .child(session::row(st, &v, parts(st, &v))),
    )
}

pub fn register() {
    css::inject("thought-group-card", CSS);
}
