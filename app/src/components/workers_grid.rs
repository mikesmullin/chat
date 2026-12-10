use rustex1_kit::h::{lit, m, Node};

use crate::css;

pub const CSS: &str = r#"
:is(#sb, #home) .workers-grid {
  display: grid; grid-template-columns: repeat(auto-fill, minmax(220px, 1fr));
  gap: 10px; padding: 4px;
}
:is(#sb, #home) .worker-card {
  display: flex; flex-direction: column; gap: 6px; text-align: left;
  padding: 12px; border: 1px solid var(--border); border-radius: 12px;
  background: var(--panel); color: var(--fg); cursor: pointer; font: inherit;
  border-left: 3px solid var(--agent-accent, var(--accent));
}
:is(#sb, #home) .worker-card:hover { background: var(--panel-2); }
:is(#sb, #home) .worker-card.is-selected { border-color: var(--accent); }
:is(#sb, #home) .worker-card-name { display: flex; align-items: center; gap: 8px; font-size: 13px; font-weight: 700; }
:is(#sb, #home) .worker-card-desc { font-size: 11.5px; color: var(--gray-dim); }
:is(#sb, #home) .workers-grid-empty { grid-column: 1 / -1; font-size: 12px; color: var(--gray-dim); }
"#;

pub fn grid(st: &str) -> Vec<Node> {
    vec![m("div")
        .class("workers-grid")
        .init(&format!("{st}.loadAgents()"))
        .kids(vec![
            m("div")
                .for_each(&format!("a in {st}.agents"))
                .key("a.name")
                .bind(
                    "class",
                    &format!(
                        "('worker-card' + ({st}.open && a.name === {st}.editing ? ' is-selected' : ''))"
                    ),
                )
                .on("click", &format!("{st}.toggle(a.name)"))
                .bind(
                    "style",
                    "'--agent-accent: ' + (a.accentColor || '#a78bfa')",
                )
                .kids(vec![
                    m("div")
                        .class("worker-card-name")
                        .kids(vec![
                            Node::icon_dyn("(a.icon || 'robot')"),
                            m("span").text("a.name"),
                        ]),
                    m("div")
                        .class("worker-card-desc")
                        .show("a.description")
                        .text("a.description"),
                ]),
            m("p")
                .class("workers-grid-empty")
                .show(&format!("{st}.agents.length === 0"))
                .child(lit("No agents defined yet.")),
        ])]
}

pub fn demo() -> Node {
    m("div").kids(grid("$store.agents"))
}

pub fn register() {
    css::inject("workers-grid", CSS);
}