use rustex1_kit::h::{m, Node};

use crate::components::{reltime, samples, session_state};
use crate::css;

pub const CSS: &str = r#"
:is(#sb, #home) .run-row {
  display: flex; align-items: center; gap: 8px;
  padding: 6px 8px; border-radius: 8px; cursor: pointer;
}
:is(#sb, #home) .run-row:hover { background: var(--panel-2); }
:is(#sb, #home) .rr-title {
  flex: 1 1 auto; min-width: 0;
  font-size: 12.5px; color: var(--fg);
  overflow: hidden; text-overflow: ellipsis; white-space: nowrap;
}
:is(#sb, #home) .rr-chip {
  flex: 0 0 auto; font-size: 10.5px; padding: 1px 6px;
  border-radius: 6px; border: 1px solid var(--border); color: var(--gray);
}
.run-row-demo { width: min(420px, 100%); display: flex; flex-direction: column; gap: 4px; }
"#;

pub fn parts(st: &str, v: &str) -> Vec<Node> {
    vec![m("div")
        .class("run-row")
        .attr("title", "open run")
        .on("click", &format!("{st}.openRunRow({v}.sessionId, {v}.runId)"))
        .kids(vec![
            Node::host(session_state::NAME, &[])
                .bind(
                    "tone",
                    &format!(
                        "({v}.phase === 'running' || {v}.phase === 'blocked' ? 'working' : {v}.phase === 'failed' ? 'error' : 'done')"
                    ),
                )
                .bind("title", &format!("{v}.status")),
            m("span").class("rr-title").text(&format!("{v}.title")),
            m("span")
                .class("rr-chip")
                .show(&format!("{v}.currentStage || {v}.runState"))
                .text(&format!("{v}.currentStage || {v}.runState")),
            Node::host(reltime::NAME, &[]).bind("at", &format!("{v}.updatedAt")),
        ])]
}

pub fn demo() -> Node {
    m("div").class("run-row-demo").kids(vec![m("div")
        .for_each(&format!("r in {}.runsSample", samples::EXPR))
        .key("r.key")
        .kids(parts(samples::EXPR, "r"))])
}

pub fn register() {
    css::inject("run-row", CSS);
}