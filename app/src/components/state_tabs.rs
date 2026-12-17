use rustex1_kit::h::{lit, m, Node};

use crate::css;

pub const CSS: &str = r#"
:is(#sb, #home) .state-tabs { display: flex; align-items: center; gap: 4px; flex-wrap: wrap; }
.state-tabs .st-sep { flex: 0 0 auto; width: 8px; }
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
    kids.push(m("div").class("st-sep"));
    for (value, label) in [
        ("all", "All"),
        ("runs", "Cycles"),
        ("tasks", "Task sessions"),
        ("improvement", "Self-improvement"),
        ("benchmark", "Benchmarks"),
        ("scorer", "Scorers"),
    ] {
        kids.push(m("button")
            .class("st-tab")
            .bind("class", &format!("'st-tab' + ({st}.kindTab == '{value}' ? ' is-active' : '')"))
            .attr("type", "button")
            .on("click", &format!("{st}.setKindTab('{value}')"))
            .child(lit(label)));
    }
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