use rustex1_kit::h::{m, Node};

use crate::components::{
    group_card::{self, GroupSpec},
    reasoning_card, samples, session, thought_group_card, tool_card, tool_group_card,
};
use crate::css;

pub const KIND: &str = "work_group";

pub const CSS: &str = r#"
.work-group-demo { width: min(560px, 100%); }
.work-group-demo .mjs-chat.mode-sidebar { border-left: 0; }
"#;

pub fn parts(st: &str, v: &str) -> Vec<Node> {
    let mut items = Vec::new();
    items.extend(thought_group_card::parts(st, "g"));
    items.extend(tool_group_card::parts(st, "g"));
    items.extend(reasoning_card::parts(st, "g"));
    items.extend(tool_card::parts(st, "g"));
    let digest = format!("{v}.digest || ''");
    let default = format!("({v}.defaultLevel || 'collapsed')");
    vec![group_card::render(
        st,
        v,
        GroupSpec {
            kind: KIND,
            class: "work-group-card",
            icon: "hammer",
            heading: group_card::duration_heading(v, "Working for ", "Worked for "),
            summary: Some(&digest),
            default: &default,
            has_partial: true,
            item_var: "g",
            items,
        },
    )]
}

pub fn demo() -> Node {
    let (st, v) = (samples::EXPR, samples::row("work_group"));
    m("div").class("work-group-demo").child(
        m("div")
            .class("mjs-chat mode-sidebar")
            .child(session::row(st, &v, parts(st, &v))),
    )
}

pub fn register() {
    css::inject("work-group-card", CSS);
}
