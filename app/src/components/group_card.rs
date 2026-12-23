//! Reusable `GroupCard` component extending base `Card`.
//!
//! `WorkGroup`, `ToolGroup`, and `ThoughtGroup` are all thin configurations of
//! this single component, following the universal `Card` anatomy:
//!
//! ```text
//! | (icon) (heading) (summary)
//! | (content — nested GroupCards and/or ToolCards)
//! ```
//!
//! - `summary` uses `.card-summary` (single-line CSS ellipsis, hidden when not
//!   collapsed).
//! - `content` renders inside `.group-body` (with `.is-single` automatically
//!   suppressing a redundant outer accent rail when wrapping a single child).
//! - Inherits `Card`'s `collapsed | partial | expanded` state machine,
//!   configurable `default`, and `has_partial`.

use rustex1_kit::h::{m, Node};

use crate::components::{card, ui_duration};
use crate::css;

pub const CSS: &str = r#"
:is(#sb, #home) .group-card {
  --group-gap: 2px;
  margin: 2px 0;
  color: var(--mjs-gray);
}
:is(#sb, #home) .group-head {
  display: flex; align-items: center; gap: 6px;
  height: var(--lh); line-height: var(--lh); overflow: hidden;
  font-size: 13px; font-weight: 400;
  color: var(--mjs-gray);
  cursor: pointer;
}
:is(#sb, #home) .group-head .ui-duration { font-size: inherit; color: inherit; }
:is(#sb, #home) .group-head .fold-label {
  flex: 0 1 auto; min-width: 0; overflow: hidden; white-space: nowrap; text-overflow: ellipsis;
}
/* Head shimmer is a "still working" cue only while collapsed. Once the card is
   partial/expanded its running children shimmer on their own, so revert the head
   label to normal text instead of doubling the effect. */
:is(#sb, #home) .group-card:not(.is-collapsed) .group-head .fold-label.shimmer {
  animation: none; background: none;
  color: inherit; -webkit-text-fill-color: currentColor;
}
:is(#sb, #home) .group-body {
  margin: 4px 0 0 7px;
  padding-left: 10px;
  border-left: 2px solid color-mix(in srgb, var(--agent-accent, #a78bfa) 75%, transparent);
}
:is(#sb, #home) .group-card.is-collapsed > .group-body { display: none; }
/* A group wrapping a single row would draw a blockquote around a blockquote;
   drop the accent rail + indent in that case. */
:is(#sb, #home) .group-body.is-single {
  margin-left: 0; padding-left: 0; border-left: 0;
}
:is(#sb, #home) .group-card.is-partial.has-more > .group-body > .group-item {
  max-height: calc(var(--lh) * 9); overflow: hidden;
}
:is(#sb, #home) .group-card.is-partial > .group-body > .group-item:nth-child(n+6) { display: none; }
:is(#sb, #home) .group-card.is-partial.is-running > .group-body { display: flex; flex-direction: column; }
:is(#sb, #home) .group-card.is-partial.is-running > .group-body > .group-item:nth-child(n+6) { display: block; }
:is(#sb, #home) .group-card.is-partial.is-running > .group-body > .group-item:nth-last-child(n+7) { display: none; }
:is(#sb, #home) .group-card.is-partial.is-running > .group-body > .group-more { order: -1; }
:is(#sb, #home) .group-card.is-expanded > .group-body > .group-more { display: none; }

:is(#sb, #home) .group-more { font-size: 11px; opacity: .75; margin-top: 2px; cursor: pointer; }
:is(#sb, #home) .group-more:hover { opacity: 1; }
"#;

/// Configuration for a `GroupCard` preset (`work_group`, `tool_group`, `thought_group`).
pub struct GroupSpec<'a> {
    pub kind: &'a str,
    pub class: &'a str,
    pub icon: &'a str,
    pub heading: Node,
    /// Optional JS expression for the collapsed-only `.card-summary` preview.
    pub summary: Option<&'a str>,
    /// JS expression for the default fold level (e.g. `"'collapsed'"` or `"(v.defaultLevel || 'collapsed')"`).
    pub default: &'a str,
    /// `false` skips `partial` and cycles strictly `collapsed <-> expanded`.
    pub has_partial: bool,
    pub item_var: &'a str,
    pub items: Vec<Node>,
}

/// Duration heading helper (`Working for 15s` / `Worked for 15s`, `Thinking for ...` / `Thought for ...`).
pub fn duration_heading(v: &str, running_text: &str, done_text: &str) -> Node {
    m("span")
        .class("fold-label")
        .bind("class", &format!("('fold-label ' + ({v}.running ? 'shimmer' : ''))"))
        .kids(vec![
            m("span").text(&format!("({v}.running ? '{running_text}' : '{done_text}')")),
            ui_duration::live(&format!("{v}.durStart"), &format!("{v}.durText"), false),
        ])
}

/// Text heading helper bound to `{v}.summary` (used by `ToolGroup`, e.g. `"1 speech, 1 ask"`).
pub fn text_heading(v: &str) -> Node {
    m("span")
        .class("fold-label")
        .bind("class", &format!("('fold-label ' + ({v}.running ? 'shimmer' : ''))"))
        .text(&format!("{v}.summary"))
}

/// Render a `GroupCard` built on `Card`'s level engine and header anatomy.
pub fn render(st: &str, v: &str, spec: GroupSpec<'_>) -> Node {
    let lvl = card::level_expr(v, spec.default);
    let toggle = card::toggle_expr(st, v, spec.default, spec.has_partial);
    let mut head_kids = vec![
        m("i").bind("class", &format!("('ph ph-' + ({v}.icon || '{}'))", spec.icon)),
        spec.heading,
    ];
    if let Some(summary_expr) = spec.summary {
        head_kids.push(m("span").class("card-summary is-digest").text(summary_expr));
    }
    m("div")
        .class(&format!("group-card {}", spec.class))
        .bind(
            "class",
            &format!(
                "('is-' + {lvl} + ({v}.running ? ' is-running' : '') + ({v}.moreRows > 0 ? ' has-more' : ''))"
            ),
        )
        .kids(vec![
            m("div")
                .class("group-head")
                .attr("title", "Click to expand or collapse")
                .on("click", &toggle)
                .kids(head_kids),
            m("div")
                .bind(
                    "class",
                    &format!(
                        "('group-body' + ({v}.rows && {v}.rows.length === 1 ? ' is-single' : ''))"
                    ),
                )
                .iff(&format!("{lvl} !== 'collapsed'"))
                .on("click", &format!("$event.target === $el && {toggle}"))
                .kids(vec![
                    m("div")
                        .class("group-item")
                        .for_each(&format!("{} in {v}.rows", spec.item_var))
                        .key(&format!("{}.id", spec.item_var))
                        .kids(spec.items),
                    m("div")
                        .class("group-more")
                        .show(&format!("{v}.moreRows > 0"))
                        .on("click", &toggle)
                        .text(&format!("'... (' + {v}.moreRows + ' more, click to expand)'")),
                ]),
        ])
        .iff(&format!("{v}.kind === '{}'", spec.kind))
}

pub fn register() {
    css::inject("group-card", CSS);
}
