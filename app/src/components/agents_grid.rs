use rustex1_kit::h::{m, Node};

use crate::components::page;
use crate::css;

pub const CSS: &str = r#"
:is(#sb, #home) .agents-head { display: flex; align-items: center; gap: 8px; padding: 0 0 10px; }
:is(#sb, #home) .agents-head > i.ph { font-size: 16px; color: var(--text); }
:is(#sb, #home) .agents-title { color: var(--text); }
:is(#sb, #home) .agents-title { flex: 1 1 auto; font-size: 15px; font-weight: 700; color: var(--fg); }
:is(#sb, #home) .agents-new {
  display: inline-flex; align-items: center; gap: 5px;
  padding: 5px 12px; border-radius: 8px; font: inherit; font-size: 12px; cursor: pointer;
  border: 1px solid color-mix(in srgb, var(--accent) 50%, transparent);
  background: var(--panel-2); color: var(--accent);
}
:is(#sb, #home) .agents-new:hover { border-color: var(--accent); }
:is(#sb, #home) .agents-grid {
  display: grid; grid-template-columns: repeat(auto-fill, minmax(220px, 1fr));
  gap: 10px; padding: 0;
}
:is(#sb, #home) .agent-card {
  display: flex; flex-direction: column; gap: 6px; text-align: left;
  padding: 12px; border: 1px solid var(--border); border-radius: 12px;
  background: var(--panel); color: var(--fg); cursor: pointer; font: inherit;
}
:is(#sb, #home) .agent-card:hover { background: var(--panel-2); }
:is(#sb, #home) .agent-card.is-selected { border-color: var(--accent); }
:is(#sb, #home) .agent-card-name {
  display: flex; align-items: center; gap: 8px; font-size: 13px; font-weight: 700;
  color: var(--agent-accent, var(--accent));
}
:is(#sb, #home) .agent-card-desc { font-size: 11.5px; color: var(--gray-dim); }
:is(#sb, #home) .agent-card-meta { display: flex; flex-wrap: wrap; gap: 4px; }
:is(#sb, #home) .agent-card-tools {
  display: inline-flex; align-items: center; gap: 4px; font-size: 10.5px; color: var(--gray);
}
:is(#sb, #home) .agent-card-chip {
  display: inline-flex; align-items: center; gap: 4px; font-size: 10.5px; color: var(--gray); overflow-wrap: anywhere; min-width: 0;
}
:is(#sb, #home) .agents-grid-empty { grid-column: 1 / -1; font-size: 12px; color: var(--gray-dim); }
"#;

pub fn grid_with(kind: &str, st: &str) -> Vec<Node> {
    let _ = kind;
    let init = format!("{st}.loadAgents()");
    vec![
        page::title_expr(
            &format!("({st}.kind === 'Worker' ? 'Workers' : 'Agents')"),
            &format!("({st}.kind === 'Worker' ? 'hard-hat' : 'robot')"),
        )
        .kids(vec![page::action_expr(
            &format!("({st}.kind === 'Worker' ? 'New worker' : 'New agent')"),
            "plus",
            "primary",
            "Define a new agent",
        )
        .on("click", &format!("{st}.newAgent()"))]),
        m("div")
            .class("agents-grid")
            .init(&init)
            .kids(vec![
                m("div")
                    .for_each(&format!("a in {st}.agents"))
                    .key("a.name")
                    .bind(
                        "class",
                        &format!(
                            "('agent-card' + ({st}.open && a.name === {st}.editing ? ' is-selected' : ''))"
                        ),
                    )
                    .on("click", &format!("{st}.select(a.name)"))
                    .bind("style", "'--agent-accent: ' + (a.accentColor || '#a78bfa')")
                    .kids(vec![
                        m("div").class("agent-card-name").kids(vec![
                            Node::icon_dyn("((a.icon === 'hard-hats' ? 'hard-hat' : a.icon) || 'robot')"),
                            m("span").text("a.name"),
                        ]),
                        m("div")
                            .class("agent-card-desc")
                            .show("a.description")
                            .text("a.description"),
                        m("div").class("agent-card-meta").kids(vec![
                            m("span").class("agent-card-chip").kids(vec![Node::icon("brain"), m("span").text("(a.model || 'default')")]),
                            m("span").class("agent-card-chip").show("a.sandbox").kids(vec![Node::icon("shipping-container").show("a.sandboxImage"), Node::icon("cube").show("!a.sandboxImage"), m("span").text("(a.sandboxImage || a.sandbox)")]),
                        ]),
                        m("div").class("agent-card-tools").kids(vec![
                            Node::icon("wrench"),
                            m("span").text("Object.keys(a.toolAcl || {}).length + (Object.keys(a.toolAcl || {}).length === 1 ? ' tool' : ' tools')"),
                        ]),
                    ]),
                m("p")
                    .class("agents-grid-empty")
                    .show(&format!("{st}.agents.length === 0"))
                    .text(&format!("({st}.kind === 'Worker' ? 'No workers defined yet.' : 'No agents defined yet.')")),
            ]),
    ]
}

pub fn grid(st: &str) -> Vec<Node> {
    grid_with("", st)
}

pub fn demo() -> Node {
    m("div").kids(grid(crate::components::samples::EXPR))
}

pub fn register() {
    css::inject("agents-grid", CSS);
}