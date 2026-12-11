use rustex1_kit::h::{m, Node};

use crate::css;

pub const CSS: &str = r#"
:is(#sb, #home) .automation-chip {
  display: inline-flex; align-items: center; gap: 4px;
  padding: 0 8px; border-radius: 999px; height: 18px;
  font: inherit; font-size: 10.5px; font-weight: 600; line-height: 1;
  border: 1px solid color-mix(in srgb, var(--accent) 40%, transparent);
  background: color-mix(in srgb, var(--accent) 12%, transparent);
  color: var(--accent); cursor: pointer; white-space: nowrap;
}
:is(#sb, #home) .automation-chip:hover { background: color-mix(in srgb, var(--accent) 22%, transparent); }
:is(#sb, #home) .automation-chip:focus-visible { outline: 2px solid var(--accent); outline-offset: 1px; }
:is(#sb, #home) .automation-chip .ph { font-size: 11px; }
.automation-chip-demo { display: flex; gap: 10px; }
"#;

pub fn chip(name_expr: &str, show: &str) -> Node {
    m("button")
        .class("automation-chip")
        .attr("type", "button")
        .show(show)
        .bind("title", &format!("('Triggered by automation ' + {name_expr})"))
        .on("click", &format!("$store.scope.openItem('automations', {name_expr})"))
        .kids(vec![Node::icon("lightning"), m("span").text(name_expr)])
}

pub fn demo() -> Node {
    m("div").class("automation-chip-demo").kids(vec![chip("'ci-webhook'", "true"), chip("'nightly-sweep'", "true")])
}

pub fn register() {
    css::inject("automation-chip", CSS);
}
