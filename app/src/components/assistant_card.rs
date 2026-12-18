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
:is(#sb, #home) .finish-icon { font-size: 14px; line-height: 18px; }
:is(#sb, #home) .finish-icon.is-stop { color: #5fbf73; }
:is(#sb, #home) .finish-icon.is-length { color: #e0a84a; }
:is(#sb, #home) .finish-icon.is-error { color: #e8908c; }
:is(#sb, #home) .finish-icon.is-other { color: var(--gray-dim); }
:is(#sb, #home) .byline-reply.is-target { color: var(--agent-accent, var(--accent)); }
"#;

fn finish_icon(v: &str) -> Node {
    let reason = format!("({v}.finishReason || ({v}.telemetry && {v}.telemetry.finish_reason) || '')");
    m("i")
        .show(&reason)
        .bind(
            "class",
            &format!(
                "('finish-icon ph ' + ({reason} === 'stop' ? 'ph-check-circle is-stop' : {reason} === 'length' ? 'ph-warning-circle is-length' : ({reason} === 'content_filter' || {reason} === 'error') ? 'ph-x-circle is-error' : 'ph-circle is-other'))"
            ),
        )
        .bind(
            "title",
            &format!(
                "({reason} === 'stop' ? 'Finished: stop' : {reason} === 'length' ? 'Finished: cut off at the token limit' : 'Finished: ' + {reason})"
            ),
        )
}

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
                vec![finish_icon(v), reply_button(st, v)],
            )
            .show(&format!("!{v}.bylineHidden")),
        ])]
}

fn reply_button(st: &str, v: &str) -> Node {
    m("button")
        .class("byline-reply")
        .show(&format!("!{v}.replyHidden"))
        .attr("type", "button")
        .attr("title", "Enter direct reply — messages go to this agent only until you exit")
        .attr("aria-label", "Reply to this agent")
        .bind(
            "class",
            &format!("('byline-reply' + ({v}.handle && {v}.handle === {st}.replyTo && {v}.eventId && {v}.eventId === {st}.replyToEvent ? ' is-target' : ''))"),
        )
        .on("click", &format!("{st}.startReply({v}.handle, {v}.eventId)"))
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
