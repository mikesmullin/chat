use rustex1_kit::h::{lit, m, Node};

use crate::css;

pub const CSS: &str = r#"
:is(#sb, #home) .fold-card {
  width: 100%;
  margin: 4px 0 8px;
  padding: 2px 0 2px 12px;
  border-radius: 0;
  border: 0;
  border-left: 2px solid color-mix(in srgb, var(--agent-accent, #a78bfa) 75%, transparent);
  background: transparent;
  color: color-mix(in srgb, var(--agent-accent, #a78bfa) 55%, #ffffff);
  cursor: pointer;
}
:is(#sb, #home) .fold-head {
  display: flex; align-items: center; gap: 6px;
  margin-bottom: 6px;
  font-size: 12px; font-weight: 600;
  letter-spacing: 0.02em; text-transform: uppercase;
  color: color-mix(in srgb, var(--agent-accent, #a78bfa) 72%, #ffffff);
}
:is(#sb, #home) .fold-note {
  font-weight: 400; text-transform: none; letter-spacing: 0;
  opacity: .75; flex: 0 0 auto;
}
:is(#sb, #home) .fold-body {
  font-size: 13px; line-height: 1.5;
  word-break: break-word;
}
:is(#sb, #home) .fold-pre {
  margin: 0; white-space: pre-wrap; font-family: var(--mono, monospace);
  font-size: 12px; max-height: 60vh; overflow: auto;
}
:is(#sb, #home) .fold-card.is-err { border-left: 2px solid rgba(217, 83, 79, .8); }
:is(#sb, #home) .fold-card.is-err .fold-head { color: #e8908c; }
:is(#sb, #home) .fold-card.is-err .fold-body { color: #e8b4b1; }

:is(#sb, #home) .fold-card.is-collapsed {
  display: flex; align-items: baseline; gap: 6px;
  min-width: 0;
  margin: 2px 0; padding: 0;
  background: transparent; border: 0; border-radius: 0;
}
:is(#sb, #home) .fold-card.is-collapsed .fold-head {
  flex: 0 0 auto; margin-bottom: 0; min-width: 0;
}
:is(#sb, #home) .fold-card.is-collapsed .fold-body {
  flex: 1 1 auto; min-width: 0;
  white-space: nowrap; overflow: hidden; text-overflow: ellipsis;
  max-height: none;
}
:is(#sb, #home) .fold-card.is-collapsed .fold-body * {
  display: inline; margin: 0; padding: 0;
  white-space: inherit; border: 0; background: transparent;
}
:is(#sb, #home) .fold-card.is-collapsed .fold-body br { display: none; }

@keyframes fold-shimmer {
  from { background-position: 200% 0; }
  to { background-position: -200% 0; }
}
:is(#sb, #home) .shimmer {
  background: linear-gradient(90deg, var(--mjs-gray) 0%, var(--mjs-gray) 35%, #f2f4f8 50%, var(--mjs-gray) 65%, var(--mjs-gray) 100%);
  background-size: 200% 100%;
  -webkit-background-clip: text; background-clip: text;
  color: transparent; -webkit-text-fill-color: transparent;
  animation: fold-shimmer 2.2s linear infinite;
}
@media (prefers-reduced-motion: reduce) {
  :is(#sb, #home) .shimmer {
    animation: none; background: none;
    color: inherit; -webkit-text-fill-color: currentColor;
  }
}
:is(#sb, #home) .fold-lv { color: var(--mjs-gray); }
:is(#sb, #home) .fold-lv .fold-head {
  color: var(--mjs-gray);
  text-transform: none; letter-spacing: 0; font-weight: 400; font-size: 13px;
}
:is(#sb, #home) .fold-lv .fold-pre { font-size: 13px; }
:is(#sb, #home) .fold-lv.is-collapsed > :not(.fold-head) { display: none; }
:is(#sb, #home) .fold-lv.is-failed { --agent-accent: #d9534f; }
:is(#sb, #home) .fold-lv.is-failed .fold-head { color: #e8908c; }
:is(#sb, #home) .fold-more { font-size: 11px; opacity: .75; }
:is(#sb, #home) .fold-lv, :is(#sb, #home) .group-card { --lh: 18px; }
:is(#sb, #home) .fold-lv > .fold-head {
  height: var(--lh); line-height: var(--lh); margin-bottom: 0; overflow: hidden;
}
:is(#sb, #home) .fold-lv.is-collapsed { height: var(--lh); overflow: hidden; }
:is(#sb, #home) .fold-lv.is-expanded, :is(#sb, #home) .fold-lv.is-expanded .fold-pre { height: auto; max-height: none; overflow: visible; }
:is(#sb, #home) .fold-lv.is-partial { overflow: hidden; }
:is(#sb, #home) .fold-lv.is-partial.is-running { height: calc(var(--lh) * 9); }
:is(#sb, #home) .fold-lv.is-partial > :not(.fold-head) { margin-top: 6px; }
:is(#sb, #home) .fold-lv.is-partial .fold-pre {
  max-height: calc(var(--lh) * 5); overflow: hidden;
  line-height: var(--lh); white-space: pre; text-overflow: ellipsis;
}
:is(#sb, #home) .fold-lv.is-partial.is-running .fold-pre { height: calc(var(--lh) * 5); }
:is(#sb, #home) .fold-lv.is-partial .tool-facts { height: var(--lh); line-height: var(--lh); overflow: hidden; }

.fold-card-demo { width: min(560px, 100%); }
.fold-card-demo .mjs-chat.mode-sidebar { border-left: 0; }
"#;

pub fn head(icon: &str, label: &str, note: Option<&str>) -> Vec<Node> {
    let mut out = vec![
        Node::icon(icon).class(&format!("ph ph-{icon}")),
        m("span").class("fold-label").child(lit(label)),
    ];
    if let Some(expr) = note {
        out.push(m("span").class("fold-note").text(expr));
    }
    out
}

pub fn head_dyn(icon_expr: &str, label_expr: &str, note: Option<&str>) -> Vec<Node> {
    let mut out = vec![
        m("i").bind("class", icon_expr),
        m("span").class("fold-label").text(label_expr),
    ];
    if let Some(expr) = note {
        out.push(m("span").class("fold-note").text(expr));
    }
    out
}

pub fn fold(
    st: &str,
    v: &str,
    class: &str,
    icon: &str,
    label: &str,
    note: Option<&str>,
    body: Node,
) -> Node {
    fold_as(st, v, class, "", head(icon, label, note), body)
}

pub fn fold_as(st: &str, v: &str, class: &str, extra: &str, head: Vec<Node>, body: Node) -> Node {
    let collapse = format!("({v}.expanded ? '' : 'is-collapsed')");
    let state = if extra.is_empty() {
        collapse
    } else {
        format!("({collapse} + ' ' + {extra})")
    };
    m("div")
        .class(&format!("fold-card {class}"))
        .bind("class", &state)
        .attr("title", "Click to expand or collapse")
        .on("click", &format!("{st}.toggleCard({v}.id)"))
        .kids(vec![m("div").class("fold-head").kids(head), body])
}

pub fn lvl(v: &str) -> String {
    format!("({v}.level || ({v}.nested ? 'expanded' : (($store.mode.advanced && {v}.running) ? 'partial' : 'collapsed')))")
}

pub fn more(count_expr: &str) -> Node {
    m("div")
        .class("fold-more")
        .show(&format!("{count_expr} > 0"))
        .text(&format!("'... (' + {count_expr} + ' more lines, click to expand)'"))
}

pub fn fold_lvl(st: &str, v: &str, class: &str, failed: &str, head: Vec<Node>, body: Node) -> Node {
    m("div")
        .class(&format!("fold-card fold-lv {class}"))
        .bind("class", &format!("('is-' + {} + ({v}.running ? ' is-running' : '') + ({failed} ? ' is-failed' : ''))", lvl(v)))
        .attr("title", "Click to expand or collapse")
        .on("click", &format!("{st}.toggleCard({v}.id)"))
        .kids(vec![m("div").class("fold-head").kids(head), body])
}

pub fn pre_html(expr: &str) -> Node {
    m("pre").class("fold-body fold-pre").inner_html(expr)
}

pub fn pre(expr: &str) -> Node {
    m("pre").class("fold-body fold-pre").text(expr)
}

pub fn demo() -> Node {
    let st = crate::components::samples::EXPR;
    let v = crate::components::samples::row("reasoning");
    m("div").class("fold-card-demo").child(
        m("div").class("mjs-chat mode-sidebar").child(fold(
            st,
            &v,
            "fold-reasoning",
            "brain",
            "Reasoning",
            None,
            pre(&format!("{v}.text")),
        )),
    )
}

pub fn register() {
    css::inject("fold-card", CSS);
}
