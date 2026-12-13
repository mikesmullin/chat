use rustex1_kit::h::{lit, m, Node};

use crate::css;

pub const CSS: &str = r#"
:is(#sb, #home) .agents-head { display: flex; align-items: center; gap: 8px; padding: 4px 4px 8px; }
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
  gap: 10px; padding: 4px;
}
:is(#sb, #home) .agent-card {
  display: flex; flex-direction: column; gap: 6px; text-align: left;
  padding: 12px; border: 1px solid var(--border); border-radius: 12px;
  background: var(--panel); color: var(--fg); cursor: pointer; font: inherit;
  border-left: 3px solid var(--agent-accent, var(--accent));
}
:is(#sb, #home) .agent-card:hover { background: var(--panel-2); }
:is(#sb, #home) .agent-card.is-selected { border-color: var(--accent); }
:is(#sb, #home) .agent-card-name { display: flex; align-items: center; gap: 8px; font-size: 13px; font-weight: 700; }
:is(#sb, #home) .agent-card-desc { font-size: 11.5px; color: var(--gray-dim); }
:is(#sb, #home) .agent-card-meta { display: flex; flex-wrap: wrap; gap: 4px; }
:is(#sb, #home) .agent-card-chip {
  font-size: 10.5px; padding: 1px 7px; border-radius: 999px;
  border: 1px solid var(--border); color: var(--gray); white-space: nowrap;
}
:is(#sb, #home) .agents-grid-empty { grid-column: 1 / -1; font-size: 12px; color: var(--gray-dim); }
"#;

pub fn grid(st: &str) -> Vec<Node> {
    vec![
        m("div").class("agents-head").kids(vec![
            m("span").class("agents-title").child(lit("Agents")),
            m("button")
                .class("agents-new")
                .attr("type", "button")
                .on("click", &format!("{st}.newAgent()"))
                .kids(vec![Node::icon("plus"), m("span").child(lit("New agent"))]),
        ]),
        m("div")
            .class("agents-grid")
            .init(&format!("{st}.loadAgents()"))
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
                            Node::icon_dyn("(a.icon || 'robot')"),
                            m("span").text("a.name"),
                        ]),
                        m("div")
                            .class("agent-card-desc")
                            .show("a.description")
                            .text("a.description"),
                        m("div").class("agent-card-meta").kids(vec![
                            m("span").class("agent-card-chip").show("a.model").text("a.model"),
                            m("span").class("agent-card-chip").show("a.engagement").text("a.engagement"),
                        ]),
                    ]),
                m("p")
                    .class("agents-grid-empty")
                    .show(&format!("{st}.agents.length === 0"))
                    .child(lit("No agents defined yet.")),
            ]),
    ]
}

pub fn demo() -> Node {
    m("div").kids(grid(crate::components::samples::EXPR))
}

pub fn register() {
    css::inject("agents-grid", CSS);
}