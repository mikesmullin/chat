use rustex1_kit::h::{lit, m, Node};

use crate::css;

pub const CSS: &str = r#"
:is(#sb, #home) .state-tabs { display: flex; align-items: center; gap: 4px; flex-wrap: wrap; }
:is(#sb, #home) .state-tabs .sw { margin-left: auto; }
:is(#sb, #home) .st-tab {
  border: 1px solid var(--border); border-radius: 999px;
  padding: 2px 10px; background: transparent; color: var(--gray);
  font-size: 11px; cursor: pointer;
}
:is(#sb, #home) .st-tab:hover { color: var(--fg); }
:is(#sb, #home) .st-tab.is-active {
  color: var(--accent); border-color: color-mix(in srgb, var(--accent) 55%, transparent);
  background: color-mix(in srgb, var(--accent) 10%, transparent);
}
"#;

const TABS: &[(&str, &str)] = &[
    ("all", "All"),
    ("running", "Running"),
    ("blocked", "Blocked"),
    ("complete", "Complete"),
    ("failed", "Failed"),
];

pub fn parts(st: &str) -> Vec<Node> {
    let mut kids = Vec::new();
    for (key, label) in TABS {
        kids.push(m("button")
            .class("st-tab")
            .bind("class", &format!("'st-tab' + ({st}.tab == '{key}' ? ' is-active' : '')"))
            .attr("type", "button")
            .on("click", &format!("{st}.setTab('{key}')"))
            .child(lit(*label)));
    }
    kids.push(crate::components::switch::switch(
        &format!("{st}.showTasks"),
        &format!("{st}.toggleTasks()"),
        Some("'Task sessions'"),
        None,
    ));
    vec![m("div").class("state-tabs").kids(kids)]
}

pub fn demo() -> Node {
    m("div")
        .class("state-tabs-demo")
        .kids(parts(crate::components::samples::EXPR))
}

pub fn register() {
    css::inject("state-tabs", CSS);
}