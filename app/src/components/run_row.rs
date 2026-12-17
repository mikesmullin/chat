use rustex1_kit::h::{lit, m, Node};

use crate::components::{reltime, samples, session_state};
use crate::css;

pub const CSS: &str = r#"
:is(#sb, #home) .run-row {
  display: flex; align-items: center; gap: 8px;
  padding: 6px 8px; border-radius: 8px; cursor: pointer;
}
:is(#sb, #home) .run-row:hover { background: var(--panel-2); }
:is(#sb, #home) .run-row.is-selected {
  background: color-mix(in srgb, var(--accent) 14%, transparent);
}
:is(#sb, #home) .run-row.is-selected:hover {
  background: color-mix(in srgb, var(--accent) 20%, transparent);
}
:is(#sb, #home) .rr-cycle-icon {
  flex: none; font-size: 13px; line-height: 1; color: var(--gray-dim);
}
:is(#sb, #home) .rr-id {
  flex: none; font-family: var(--mono, ui-monospace, monospace);
  font-size: 10.5px; color: var(--gray-dim);
}
:is(#sb, #home) .rr-title {
  flex: 0 1 auto; min-width: 0;
  font-size: 12.5px; color: var(--fg);
  overflow: hidden; text-overflow: ellipsis; white-space: nowrap;
  cursor: pointer;
}
:is(#sb, #home) .rr-spacer { flex: 1 1 0; }
:is(#sb, #home) .rr-chip {
  flex: 0 0 auto; display: inline-flex; align-items: center; gap: 4px;
  font-size: 10.5px; padding: 1px 6px;
  border-radius: 6px; border: 1px solid var(--border); color: var(--gray);
}
:is(#sb, #home) .rr-clone {
  display: none; align-items: center; gap: 4px; flex: none;
  border: 1px solid transparent; border-radius: 6px; background: transparent;
  color: var(--gray-dim); font: inherit; font-size: 10.5px; cursor: pointer;
  padding: 1px 5px;
}
:is(#sb, #home) .run-row:hover .rr-clone { display: inline-flex; }
:is(#sb, #home) .rr-clone:hover { color: var(--accent); background: var(--panel-2); border-color: var(--border); }
:is(#sb, #home) .rr-clone .ph { font-size: 12px; }
.run-row-demo { width: min(420px, 100%); display: flex; flex-direction: column; gap: 4px; }
"#;

pub fn parts(st: &str, v: &str) -> Vec<Node> {
    vec![m("div")
        .bind(
            "class",
            &format!(
                "'run-row' + ({v}.kind === 'run' && $store.factory.selRuns.includes({v}.key) ? ' is-selected' : '')"
            ),
        )
        .on(
            "click",
            &format!(
                "({v}.kind === 'run' ? \
                    ($event.shiftKey ? $store.factory.rangeSelectRun({v}.key, {st}.runRows()) \
                        : $event.metaKey || $event.ctrlKey ? $store.factory.toggleRunSel({v}.key) \
                        : ($store.factory.selRuns.includes({v}.key) \
                            ? $store.factory.deselectRuns() \
                            : $store.factory.replaceSelectRun({v}.key))) \
                    : {st}.openRunRow({v}.sessionId, {v}.runId))"
            ),
        )
        .kids(vec![
            m("i").class("ph ph-fan rr-cycle-icon"),
            m("span")
                .class("rr-id")
                .show(&format!("{v}.runId"))
                .text(&format!("{v}.runId")),
            m("span")
                .class("rr-title")
                .attr("title", "open run")
                .on(
                    "click",
                    &format!("$event.stopPropagation(); {st}.openRunRow({v}.sessionId, {v}.runId)"),
                )
                .text(&format!("{v}.title")),
            m("div").class("rr-spacer"),
            m("button")
                .class("rr-clone")
                .attr("type", "button")
                .attr("title", "Retry this prompt in a new cycle")
                .on(
                    "click",
                    &format!("$event.stopPropagation(); {st}.cloneRunPrompt({v}.prompt || {v}.title)"),
                )
                .kids(vec![Node::icon("arrow-u-up-right"), m("span").child(lit("Retry"))]),
            m("span")
                .class("rr-chip")
                .show(&format!("{v}.currentStage || {v}.runState"))
                .kids(vec![
                    Node::host(session_state::NAME, &[])
                        .bind(
                            "tone",
                            &format!(
                                "({v}.phase === 'running' || {v}.phase === 'blocked' ? 'working' : {v}.phase === 'failed' ? 'error' : 'done')"
                            ),
                        )
                        .bind("title", &format!("{v}.status")),
                    m("span").text(&format!("({v}.runState + ({v}.currentStage ? ' · ' + {v}.currentStage : ''))")),
                ]),
            Node::host(reltime::NAME, &[]).bind("at", &format!("{v}.updatedAt")),
        ])]
}

#[allow(dead_code)]
pub fn demo() -> Node {
    m("div").class("run-row-demo").kids(vec![m("div")
        .for_each(&format!("r in {}.runsSample", samples::EXPR))
        .key("r.key")
        .kids(parts(samples::EXPR, "r"))])
}

pub fn register() {
    css::inject("run-row", CSS);
}
