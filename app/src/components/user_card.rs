use rustex1_kit::h::{m, Node};

use crate::components::{automation_chip, name_tag, samples, session};
use crate::css;

pub const CSS: &str = r#"
:is(#sb, #home) .bubble-fork {
  display: inline-flex; align-items: center; justify-content: center;
  width: 24px; height: 24px;
  border: 0; background: transparent; color: var(--gray-dim);
  cursor: pointer; padding: 2px; line-height: 16px; font: inherit;
  opacity: 0; pointer-events: none; transition: opacity 100ms ease;
}
:is(#sb, #home) .msg-user:hover .bubble-fork,
:is(#sb, #home) .bubble-fork:focus-visible { opacity: 1; pointer-events: auto; }
:is(#sb, #home) .bubble-fork:hover { color: var(--accent); }
:is(#sb, #home) .bubble-fork:focus-visible { outline: 2px solid var(--accent); outline-offset: 2px; border-radius: 4px; }

:is(#sb, #home) .bubble-user.from-other {
  background: color-mix(in srgb, #2dd4bf 14%, transparent);
  border-color: color-mix(in srgb, #2dd4bf 35%, transparent);
  border-radius: 14px 14px 14px 4px;
}

.user-demo { width: min(560px, 100%); }
.user-demo .mjs-chat.mode-sidebar { border-left: 0; }
"#;

pub fn parts(st: &str, v: &str) -> Vec<Node> {
    let other = format!("({v}.from && {v}.from !== $store.ident.name)");
    vec![
        m("div")
            .class("bubble-user")
            .iff(&format!("{v}.kind === 'user'"))
            .bind("class", &format!("({other} ? 'from-other' : '')"))
            .child(m("div").class("md-body").inner_html(&format!("{v}.html"))),
        name_tag::user_byline_as(
            st,
            &format!("(({v}.from ? {v}.from : {}) + ({st}.runInfo.requestNote && {v}.from === {st}.runInfo.requester ? ' ' + {st}.runInfo.requestNote : ''))", crate::components::presence::user_name(st)),
            &format!("{v}.ts"),
            &format!("{v}.kind === 'user'"),
            vec![m("button")
                .class("bubble-fork")
                .attr("type", "button")
                .attr("title", "Edit this prompt on a new branch")
                .attr("aria-label", "Edit this prompt on a new branch")
                .on("click", &format!("{st}.forkPrompt({v}.eventId, {v}.text)"))
                .child(Node::icon("git-branch").class("ph ph-git-branch")),
            automation_chip::chip(
                &format!("{st}.runInfo.automation"),
                &format!("{st}.runInfo.automation && ({v}.from === {st}.runInfo.requestFrom || {v}.from === {st}.runInfo.createdBy || ({st}.runInfo.requester && {v}.from === {st}.runInfo.requester))"),
            )],
        ),
    ]
}

pub fn demo() -> Node {
    let (st, v) = (samples::EXPR, samples::row("user"));
    m("div").class("user-demo").child(
        m("div")
            .class("mjs-chat mode-sidebar")
            .child(session::row(st, &v, parts(st, &v))),
    )
}

pub fn register() {
    css::inject("user-card", CSS);
}
