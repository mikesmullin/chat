use rustex1_kit::h::{lit, m, Node};

use crate::components::rail_head;
use crate::css;

pub fn page(_st: &str) -> Node {
    m("div")
        .class("inbox-menu")
        .kids(vec![
            rail_head::page("Queues", "tray", None, None),
            m("p")
                .class("queues-placeholder")
                .child(lit("Queues are not defined yet.")),
        ])
}

#[allow(dead_code)]
pub fn demo() -> Node {
    page(crate::components::samples::EXPR)
}

pub fn register() {
    css::inject(
        "inbox-menu",
        r#"
:is(#sb, #home) .queues-placeholder {
  margin: 0; padding: 10px 0;
  color: var(--gray-dim); font-size: 11px;
}
"#,
    );
}
