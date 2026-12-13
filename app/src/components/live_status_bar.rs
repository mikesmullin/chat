use rustex1_kit::h::{lit, m, Node};

use crate::components::reltime;
use crate::css;

pub const CSS: &str = r#"
:is(#sb, #home) .live-status-bar {
  display: flex; align-items: center; gap: 8px;
  padding: 6px 10px; border-radius: 8px;
  border: 1px solid color-mix(in srgb, var(--accent) 40%, transparent);
  background: color-mix(in srgb, var(--accent) 8%, transparent);
  font-size: 11.5px; color: var(--fg);
}
:is(#sb, #home) .live-status-bar .lsb-spin { color: var(--accent); }
:is(#sb, #home) .live-status-bar .lsb-worker {
  margin-left: auto; font-size: 10.5px; padding: 1px 6px;
  border-radius: 6px; border: 1px solid var(--border); color: var(--gray);
}
.live-status-bar-demo { width: min(420px, 100%); }
"#;

pub fn parts(st: &str) -> Vec<Node> {
    let run = format!("{st}.runningRun()");
    vec![m("div")
        .class("live-status-bar")
        .show(&format!("{run}.sessionId"))
        .kids(vec![
            Node::icon("arrows-clockwise").class("lsb-spin"),
            m("span").child(lit("in progress")),
            Node::host(reltime::NAME, &[]).bind("at", &format!("{run}.stageStarted")),
            m("span")
                .class("lsb-worker")
                .show(&format!("{run}.agent"))
                .text(&format!("{run}.agent")),
        ])]
}

pub fn demo() -> Node {
    m("div")
        .class("live-status-bar-demo")
        .kids(parts(crate::components::samples::EXPR))
}

pub fn register() {
    css::inject("live-status-bar", CSS);
}