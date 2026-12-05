use rustex1_kit::h::{lit, m, Node};

use crate::components::{name_tag, samples, session};
use crate::css;

pub const CSS: &str = r#"
.assistant-demo { width: min(560px, 100%); }
.assistant-demo .mjs-chat.mode-sidebar { border-left: 0; }

:is(#sb, #home) .byline-reply {
  display: inline-flex; align-items: center; gap: 4px;
  border: 0; background: transparent; cursor: pointer;
  font: inherit; font-size: 11px; line-height: 18px;
  color: var(--gray-dim); padding: 0 4px; border-radius: 6px;
}
:is(#sb, #home) .byline-reply i { font-size: 12px; line-height: 18px; }
:is(#sb, #home) .byline-reply:hover {
  color: var(--agent-accent, var(--accent));
  background: var(--panel-2);
}
:is(#sb, #home) .byline-reply:focus-visible {
  outline: 2px solid var(--accent); outline-offset: 1px;
}
:is(#sb, #home) .byline-reply.is-target { color: var(--agent-accent, var(--accent)); }
"#;

pub fn parts(st: &str, v: &str) -> Vec<Node> {
    vec![m("div")
        .class("bubble-assistant md-body")
        .iff(&format!("{v}.kind === 'assistant'"))
        .kids(vec![
            m("div").inner_html(&format!("{v}.html || {v}.text")),
            name_tag::byline(
                st,
                &format!("{v}.handle"),
                &format!("{v}.ts"),
                &format!("{v}.handle"),
                vec![reply_button(st, v)],
            ),
        ])]
}

fn reply_button(st: &str, v: &str) -> Node {
    m("button")
        .class("byline-reply")
        .attr("type", "button")
        .attr("title", "Enter direct reply — messages go to this agent only until you exit")
        .attr("aria-label", "Reply to this agent")
        .bind(
            "class",
            &format!("('byline-reply' + ({v}.handle && {v}.handle === {st}.replyTo ? ' is-target' : ''))"),
        )
        .on("click", &format!("{st}.startReply({v}.handle)"))
        .kids(vec![
            Node::icon("arrow-elbow-left"),
            m("span").child(lit("Reply")),
        ])
}

pub fn demo() -> Node {
    let (st, v) = (samples::EXPR, samples::row("assistant"));
    m("div").class("assistant-demo").child(
        m("div")
            .class("mjs-chat mode-sidebar")
            .child(session::row(st, &v, parts(st, &v))),
    )
}

pub fn register() {
    css::inject("assistant-card", CSS);
}
