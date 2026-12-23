use rustex1_kit::h::{m, Node};
use rustex1_kit::js;
use wasm_bindgen::JsValue;

use crate::components::{automation_chip, card, name_tag, samples, session};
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
:is(#sb, #home) .bubble-user.is-expanded { cursor: pointer; }
:is(#sb, #home) .bubble-user.is-collapsed .md-body {
  overflow: hidden;
  max-height: calc(1.45em * 1);
}
:is(#sb, #home) .bubble-user.is-collapsed .md-body :first-child { margin-top: 0; }
:is(#sb, #home) .bubble-user .user-more {
  display: none;
  margin-top: 3px;
  font-size: 11px;
  line-height: 1.3;
  color: var(--gray-dim, var(--mjs-gray));
}
:is(#sb, #home) .bubble-user.is-collapsed .user-more { display: block; }

.user-demo { width: min(560px, 100%); }
.user-demo .mjs-chat.mode-sidebar { border-left: 0; }
"#;

pub fn prepare(row: &JsValue) {
    if js::get_str(row, "kind") != "user" {
        return;
    }
    let text = js::get_str(row, "text");
    let non_empty = text.lines().filter(|l| !l.trim().is_empty()).count();
    js::set_num(row, "moreLines", non_empty.saturating_sub(1) as f64);
}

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
    let default = format!("({v}.directReply ? 'expanded' : 'collapsed')");
    let lvl = card::level_expr(v, &default);
    let toggle = card::toggle_expr(st, v, &default, false);
    vec![
        m("div")
            .class("bubble-user")
            .iff(&format!("{v}.kind === 'user'"))
            .attr("title", "Click to expand or collapse")
            .bind(
                "class",
                &format!("(({other} ? 'from-other ' : '') + 'is-' + {lvl} + ({v}.directReply ? ' direct-reply-bubble' : ''))"),
            )
            .on(
                "click",
                &format!("($event.target && $event.target.closest && $event.target.closest('a,button')) ? null : {toggle}"),
            )
            .kids(vec![
                m("div").class("md-body").inner_html(&format!("{v}.html")),
                m("div")
                    .class("user-more")
                    .show(&format!("{v}.moreLines > 0"))
                    .text(&format!(
                        "({v}.moreLines === 1 ? '1 more line...' : {v}.moreLines + ' more lines...')"
                    )),
            ]),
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
