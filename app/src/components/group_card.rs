use rustex1_kit::h::{m, Node};

use crate::components::{fold_card, ui_duration};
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
  min-width: 0; overflow: hidden; white-space: nowrap; text-overflow: ellipsis;
}
/* Head shimmer is a "still working" cue only while collapsed. Once the card is
   partial/expanded its running children shimmer on their own, so revert the head
   label to normal text instead of doubling the effect. */
:is(#sb, #home) .group-card:not(.is-collapsed) .group-head .fold-label.shimmer {
  animation: none; background: none;
  color: inherit; -webkit-text-fill-color: currentColor;
}
:is(#sb, #home) .group-card:not(.is-collapsed) > .group-head .group-digest { display: none; }
:is(#sb, #home) .group-digest { margin-left: -0.27em; }
:is(#sb, #home) .group-digest:empty { display: none; }
:is(#sb, #home) .group-body {
  margin: 4px 0 0 7px;
  padding-left: 10px;
  border-left: 2px solid color-mix(in srgb, var(--agent-accent, #a78bfa) 75%, transparent);
}
:is(#sb, #home) .group-card.is-collapsed > .group-body { display: none; }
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

pub fn label(v: &str, running_text: &str, done_text: &str) -> Node {
    m("span")
        .class("fold-label")
        .bind("class", &format!("('fold-label ' + ({v}.running ? 'shimmer' : ''))"))
        .kids(vec![
            m("span").text(&format!("({v}.running ? '{running_text}' : '{done_text}')")),
            ui_duration::live(&format!("{v}.durStart"), &format!("{v}.durText"), false),
            m("span").class("group-digest").text(&format!("{v}.digest || ''")),
        ])
}

pub fn summary(v: &str) -> Node {
    m("span")
        .class("fold-label")
        .bind("class", &format!("('fold-label ' + ({v}.running ? 'shimmer' : ''))"))
        .text(&format!("{v}.summary"))
}

pub fn shell(st: &str, v: &str, kind: &str, class: &str, icon: &str, label: Node, var: &str, item: Vec<Node>) -> Node {
    m("div")
        .class(&format!("group-card {class}"))
        .bind("class", &format!("('is-' + {} + ({v}.running ? ' is-running' : '') + ({v}.moreRows > 0 ? ' has-more' : ''))", fold_card::lvl(v)))
        .kids(vec![
            m("div")
                .class("group-head")
                .attr("title", "Click to expand or collapse")
                .on("click", &format!("{st}.toggleCard({v}.id)"))
                .kids(vec![m("i").bind("class", &format!("('ph ph-' + ({v}.icon || '{icon}'))")), label]),
            m("div")
                .class("group-body")
                .iff(&format!("{} !== 'collapsed'", fold_card::lvl(v)))
                .on("click", &format!("$event.target === $el && {st}.toggleCard({v}.id)"))
                .kids(vec![
                m("div").class("group-item").for_each(&format!("{var} in {v}.rows")).key(&format!("{var}.id")).kids(item),
                m("div")
                    .class("group-more")
                    .show(&format!("{v}.moreRows > 0"))
                    .on("click", &format!("{st}.toggleCard({v}.id)"))
                    .text(&format!("'... (' + {v}.moreRows + ' more, click to expand)'")),
            ]),
        ])
        .iff(&format!("{v}.kind === '{kind}'"))
}

pub fn register() {
    css::inject("group-card", CSS);
}
