use rustex1_kit::h::{m, Node};

use crate::components::presence;
use crate::css;

pub const CSS: &str = r#"
:is(#sb, #home) .name-tag {
  display: inline-flex; align-items: center; gap: 6px;
  font-size: 11px; line-height: 18px;
  color: var(--agent-accent, #a78bfa);
}
:is(#sb, #home) .name-tag-who { display: inline-flex; align-items: center; gap: 5px; }
:is(#sb, #home) .name-tag i { font-size: 13px; line-height: 18px; }
:is(#sb, #home) .name-tag-when { color: var(--gray-dim); }
:is(#sb, #home) button.name-tag {
  background: transparent; border: 0; padding: 0;
  font-family: inherit; text-align: left; cursor: pointer;
}
:is(#sb, #home) button.name-tag:focus-visible {
  outline: 2px solid var(--accent); outline-offset: 2px; border-radius: 4px;
}
"#;

fn who(icon: &str, name: &str) -> Node {
    m("span").class("name-tag-who").kids(vec![
        Node::icon_dyn(icon),
        m("span").text(name),
    ])
}

pub fn is_person(st: &str, handle_expr: &str) -> String {
    format!(
        "(({handle_expr}) === 'user' || ({st}.userName && ({handle_expr}) === {st}.userName) \
         || ($store.ident.name && ({handle_expr}) === $store.ident.name))"
    )
}

pub fn icon_expr(st: &str, handle_expr: &str) -> String {
    format!(
        "({} ? '{}' : {st}.iconOf(({handle_expr}) || ''))",
        is_person(st, handle_expr),
        presence::USER_ICON
    )
}

pub fn accent_expr(st: &str, handle_expr: &str) -> String {
    format!(
        "({} ? '{}' : {st}.accentOf(({handle_expr}) || ''))",
        is_person(st, handle_expr),
        presence::USER_ACCENT
    )
}

pub fn who_link(icon: &str, accent: &str, name: &str, on: &str) -> Node {
    m("button")
        .class("name-tag")
        .attr("type", "button")
        .bind("style", &format!("('--agent-accent: ' + ({accent}))"))
        .on("click", on)
        .child(who(icon, name))
}

pub fn labeled(icon: &str, accent: &str, name: &str) -> Node {
    m("span")
        .class("name-tag")
        .bind("style", &format!("('--agent-accent: ' + ({accent}))"))
        .bind("title", name)
        .child(who(icon, name))
}

pub fn inline(st: &str, handle_expr: &str) -> Node {
    m("span")
        .class("name-tag")
        .bind("style", &format!("('--agent-accent: ' + {})", accent_expr(st, handle_expr)))
        .child(who(&icon_expr(st, handle_expr), handle_expr))
}

pub fn mention(st: &str, handle: &str) -> Node {
    m("span")
        .class("name-tag")
        .bind("style", &format!("('--agent-accent: ' + {})", accent_expr(st, handle)))
        .child(who(&icon_expr(st, handle), handle))
}

pub fn byline(st: &str, handle_expr: &str, ts_expr: &str, when: &str, extras: Vec<Node>) -> Node {
    let mut kids = vec![
        who(&icon_expr(st, handle_expr), handle_expr),
        m("span")
            .class("name-tag-when")
            .show(ts_expr)
            .bind("title", &format!("({ts_expr} ? new Date({ts_expr}).toString() : '')"))
            .text(&format!("'· ' + {st}.relAgo({ts_expr})")),
    ];
    kids.extend(extras);
    m("div")
        .class("name-tag")
        .iff(when)
        .kids(kids)
}

pub fn user_byline_as(
    st: &str,
    name_expr: &str,
    ts_expr: &str,
    when: &str,
    actions: Vec<Node>,
) -> Node {
    m("div")
        .class("name-tag name-tag-user")
        .attr("style", &format!("--agent-accent: {}", presence::USER_ACCENT))
        .iff(when)
        .kids(vec![
            who(&format!("'{}'", presence::USER_ICON), name_expr),
            m("span")
                .class("name-tag-when")
                .show(ts_expr)
                .bind("title", &format!("({ts_expr} ? new Date({ts_expr}).toString() : '')"))
                .text(&format!("'· ' + {st}.relAgo({ts_expr})")),
        ])
        .kids(actions)
}

pub fn register() {
    css::inject("name-tag", CSS);
}
