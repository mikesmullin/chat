#![allow(dead_code)]
use rustex1_kit::h::{lit, m, Node};

use crate::css;

pub const CSS: &str = r#"
:is(#sb, #home) .workers-head { display: flex; align-items: center; gap: 8px; padding: 4px 4px 8px; }
:is(#sb, #home) .workers-title { flex: 1 1 auto; font-size: 15px; font-weight: 700; color: var(--fg); }
:is(#sb, #home) .workers-new {
  display: inline-flex; align-items: center; gap: 5px;
  padding: 5px 12px; border-radius: 8px; font: inherit; font-size: 12px; cursor: pointer;
  border: 1px solid color-mix(in srgb, var(--accent) 50%, transparent);
  background: var(--panel-2); color: var(--accent);
}
:is(#sb, #home) .workers-new:hover { border-color: var(--accent); }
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
:is(#sb, #home) .worker-card-meta { display: flex; flex-wrap: wrap; gap: 4px; }
:is(#sb, #home) .worker-card-chip {
  font-size: 10.5px; padding: 1px 7px; border-radius: 999px;
  border: 1px solid var(--border); color: var(--gray); white-space: nowrap;
}
:is(#sb, #home) .workers-grid-empty { grid-column: 1 / -1; font-size: 12px; color: var(--gray-dim); }
"#;

pub fn grid(st: &str) -> Vec<Node> {
    vec![
        m("div").class("workers-head").kids(vec![
            m("span").class("workers-title").child(lit("Workers")),
            m("button")
                .class("workers-new")
                .attr("type", "button")
                .on("click", &format!("{st}.newWorker()"))
                .kids(vec![Node::icon("plus"), m("span").child(lit("New worker"))]),
        ]),
        m("div")
            .class("workers-grid")
            .init(&format!("{st}.loadWorkers()"))
            .kids(vec![
                m("div")
                    .for_each(&format!("a in {st}.workerDefs"))
                    .key("a.name")
                    .bind(
                        "class",
                        &format!(
                            "('worker-card' + ({st}.workerFormOpen && a.name === {st}.workerDraft.original ? ' is-selected' : ''))"
                        ),
                    )
                    .on("click", &format!("{st}.editWorker(a.name)"))
                    .bind("style", "'--agent-accent: ' + (a.accentColor || '#a78bfa')")
                    .kids(vec![
                        m("div").class("worker-card-name").kids(vec![
                            Node::icon_dyn("(a.icon || 'robot')"),
                            m("span").text("a.name"),
                        ]),
                        m("div")
                            .class("worker-card-desc")
                            .show("a.description")
                            .text("a.description"),
                        m("div").class("worker-card-meta").kids(vec![
                            m("span").class("worker-card-chip").show("a.model").text("a.model"),
                            m("span").class("worker-card-chip").show("a.runner").text("('runner ' + a.runner)"),
                            m("span")
                                .class("worker-card-chip")
                                .show("!a.inBlueprint")
                                .attr("title", "no blueprint stage uses this worker")
                                .child(lit("unused")),
                        ]),
                    ]),
                m("p")
                    .class("workers-grid-empty")
                    .show(&format!("{st}.workerDefs.length === 0"))
                    .child(lit("No workers defined in this factory yet.")),
            ]),
    ]
}

pub fn demo() -> Node {
    m("div").kids(grid(crate::components::samples::EXPR))
}

pub fn register() {
    css::inject("workers-grid", CSS);
}
