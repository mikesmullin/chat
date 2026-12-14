use rustex1_kit::h::{lit, m, Node};

use crate::css;

pub const CSS: &str = r#"
:is(#sb, #home) .ss { position: relative; padding: 0 6px; }
:is(#sb, #home) .ss-btn {
  display: flex; align-items: center; gap: 8px; width: 100%;
  padding: 7px 8px; border: 1px solid transparent; border-radius: 8px;
  background: transparent; color: var(--fg); font: inherit; font-size: 13px;
  text-align: left; cursor: pointer; min-width: 0;
}
:is(#sb, #home) .ss-btn:hover { background: var(--panel-2); border-color: var(--border); }
:is(#sb, #home) .ss-name {
  flex: 1 1 auto; min-width: 0; font-weight: 700;
  overflow: hidden; text-overflow: ellipsis; white-space: nowrap;
}
:is(#sb, #home) .ss-caret { color: var(--gray-dim); font-size: 11px; }
:is(#sb, #home) .ss-pop {
  position: absolute; z-index: 70; top: 100%; left: 6px; right: 6px;
  margin-top: 4px; padding: 6px;
  border: 1px solid var(--border); border-radius: 10px;
  background: var(--panel); box-shadow: 0 16px 40px rgba(0,0,0,.45);
  display: flex; flex-direction: column; gap: 4px;
}
:is(#sb, #home) .ss-search {
  width: 100%; box-sizing: border-box; padding: 5px 8px;
  border: 1px solid var(--border); border-radius: 8px;
  background: var(--panel-2); color: var(--fg); font: inherit; font-size: 12px;
}
:is(#sb, #home) .ss-search:focus { outline: none; border-color: var(--accent); }
:is(#sb, #home) .ss-team { font-size: 10.5px; color: var(--gray-dim); padding: 6px 6px 2px; text-transform: uppercase; letter-spacing: .04em; }
:is(#sb, #home) .ss-activity { font-size: 10px; color: var(--gray-dim); padding: 2px 6px 3px; text-transform: uppercase; letter-spacing: .04em; opacity: .75; }
:is(#sb, #home) .ss-factory {
  display: flex; align-items: center; gap: 6px; width: 100%;
  padding: 5px 8px; border: 0; border-radius: 7px;
  background: transparent; color: var(--fg); font: inherit; font-size: 12px;
  text-align: left; cursor: pointer; min-width: 0;
}
:is(#sb, #home) .ss-factory:hover { background: var(--panel-2); }
:is(#sb, #home) .ss-factory.is-on { background: var(--panel-2); color: var(--accent); }
:is(#sb, #home) .ss-empty { font-size: 11.5px; color: var(--gray-dim); padding: 4px 6px; }
"#;

/// The team→factory switcher that sits at the top of the rail — the same slot
/// warp uses. It lists only the teams the current user belongs to, because that
/// is all `/api/factory/teams` returns.
pub fn widget(st: &str) -> Node {
    m("div").class("ss").kids(vec![
        m("button")
            .class("ss-btn")
            .attr("type", "button")
            .attr("aria-label", "Switch team or factory")
            .bind(
                "aria-expanded",
                &format!("({st}.open ? 'true' : 'false')"),
            )
            .on("click", &format!("{st}.toggle()"))
            .kids(vec![
                Node::icon("stack"),
                m("span")
                    .class("ss-name")
                    .text(&format!(
                        "{st}.team ? ({st}.slug ? {st}.team + ' · ' + {st}.slug : {st}.team) : 'no team'"
                    )),
                m("span").class("ss-caret").child(lit("▾")),
            ]),
        m("div")
            .class("ss-pop")
            .show(&format!("{st}.open"))
            .kids(vec![
                crate::components::text_input::input(
                    "scope-search",
                    &format!("{st}.filter"),
                    "Search teams and factories",
                )
                .on("input", &format!("{st}.search($event.target.value)")),
                m("div")
                    .for_each(&format!("t in {st}.scopeRows()"))
                    .key("t.key")
                    .kids(vec![
                        m("div").class("ss-team").text("t.name"),
                        m("div").class("ss-activity").child(lit("activity")),
                        m("div")
                            .for_each("f in t.factories")
                            .key("f.id")
                            .kids(vec![m("button")
                                .class("ss-factory")
                                .attr("type", "button")
                                .bind(
                                    "class",
                                    &format!(
                                        "('ss-factory' + ({st}.team === t.slug && {st}.slug === f.slug ? ' is-on' : ''))"
                                    ),
                                )
                                .on("click", &format!("{st}.pick(t.slug, f.slug)"))
                                .kids(vec![
                                    Node::icon("cube"),
                                    m("span").text("f.name"),
                                ])]),
                    ]),
                m("p")
                    .class("ss-empty")
                    .show(&format!("{st}.scopeRows().length === 0"))
                    .child(lit("No teams match your search.")),
            ]),
    ])
}

pub fn demo() -> Node {
    m("div").class("ss-demo").child(widget(crate::components::samples::EXPR))
}

pub fn register() {
    css::inject("scope-switcher", CSS);
}
