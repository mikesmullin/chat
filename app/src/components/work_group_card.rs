use rustex1_kit::h::{m, Node};

use crate::components::{
    group_card, reasoning_card, samples, session, thought_group_card, tool_group_card,
};
use crate::css;

pub const KIND: &str = "work_group";

pub const CSS: &str = r#"
.work-group-demo { width: min(560px, 100%); }
.work-group-demo .mjs-chat.mode-sidebar { border-left: 0; }
"#;

pub fn parts(st: &str, v: &str) -> Vec<Node> {
    let mut item = Vec::new();
    item.extend(thought_group_card::parts(st, "g"));
    item.extend(tool_group_card::parts(st, "g"));
    item.extend(reasoning_card::parts(st, "g"));
    item.extend(tool_group_card::leaves(st, "g"));
    vec![group_card::shell(
        st,
        v,
        KIND,
        "work-group-card",
        "hammer",
        group_card::label(v, "Working for ", "Worked for "),
        "g",
        item,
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
