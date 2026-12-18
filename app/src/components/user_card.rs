use rustex1_kit::h::{m, Node};

use crate::components::{automation_chip, name_tag, samples, session};
use crate::css;

pub const CSS: &str = r#"
:is(#sb, #home) .bubble-fork {
  display: inline-flex; align-items: center; justify-content: center;
  width: 24px; height: 24px;
  border: 0; background: transparent; color: var(--gray-dim);
  cursor: pointer; padding: 2px; line-height: 16px; font: inherit;
  opacity: 1; pointer-events: auto; transition: opacity 100ms ease;
}
:is(#sb, #home) .bubble-fork:hover { color: var(--accent); }
:is(#sb, #home) .bubble-fork:focus-visible { outline: 2px solid var(--accent); outline-offset: 2px; border-radius: 4px; }

:is(#sb, #home) .bubble-user.from-other {
  background: color-mix(in srgb, #2dd4bf 14%, transparent);
  border-color: color-mix(in srgb, #2dd4bf 35%, transparent);
  border-radius: 14px 14px 14px 4px;
}
:is(#sb, #home) .bubble-user.is-collapsed,
:is(#sb, #home) .bubble-user.is-partial { cursor: pointer; }
:is(#sb, #home) .bubble-user.is-collapsed .md-body,
:is(#sb, #home) .bubble-user.is-partial .md-body { overflow: hidden; }
:is(#sb, #home) .bubble-user.is-collapsed .md-body { max-height: calc(1.45em * 1); }
:is(#sb, #home) .bubble-user.is-partial .md-body { max-height: calc(1.45em * 5); }

.user-demo { width: min(560px, 100%); }
.user-demo .mjs-chat.mode-sidebar { border-left: 0; }
"#;

fn fork_button(st: &str, v: &str) -> Node {
    m("button")
        .class("bubble-fork")
        .attr("type", "button")
        .attr("title", "Edit this prompt on a new branch")
        .attr("aria-label", "Edit this prompt on a new branch")
        .on("click", &format!("{st}.forkPrompt({v}.eventId, {v}.text)"))
        .child(Node::icon("git-branch").class("ph ph-git-branch"))
}

pub fn parts(st: &str, v: &str) -> Vec<Node> {
    let other = format!("($store.ident.loaded && {v}.from && {v}.from !== $store.ident.name)");
    let name_expr = format!(
        "(({v}.from ? {v}.from : {}) + ({st}.runInfo.requestNote && {v}.from === {st}.runInfo.requester ? ' ' + {st}.runInfo.requestNote : ''))",
        crate::components::presence::user_name(st)
    );
    vec![
        m("div")
            .class("bubble-user")
            .iff(&format!("{v}.kind === 'user'"))
            .attr("title", "Click to expand or collapse")
            .bind(
                "class",
                &format!("(({other} ? 'from-other ' : '') + 'is-' + {} + ({v}.directReply ? ' direct-reply-bubble' : ''))", crate::components::fold_card::lvl(v)),
            )
            .on(
                "click",
                &format!("($event.target.closest && $event.target.closest('a,button')) ? null : {st}.toggleCard({v}.id)"),
            )
            .child(m("div").class("md-body").inner_html(&format!("{v}.html"))),
        name_tag::user_byline_as(
            st,
            &name_expr,
            &format!("{v}.ts"),
            &format!("{v}.kind === 'user'"),
            vec![
                fork_button(st, v),
                automation_chip::chip(
                    &format!("{st}.runInfo.automation"),
                    &format!("{st}.runInfo.automation && ({v}.from === {st}.runInfo.requestFrom || {v}.from === {st}.runInfo.createdBy || ({st}.runInfo.requester && {v}.from === {st}.runInfo.requester))"),
                ),
            ],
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
