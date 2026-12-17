use rustex1_kit::h::{lit, m, Node};

use crate::components::{group_editor, project_tree};
use crate::css;

pub const CSS: &str = r#"
:is(#sb, #home) .runs-page {
  display: flex; flex-direction: column; gap: 10px;
  height: 100%; min-height: 0; padding: 12px;
}
:is(#sb, #home) .runs-page-head { display: flex; align-items: center; gap: 8px; }
:is(#sb, #home) .runs-page-title { flex: 1 1 auto; font-size: 15px; font-weight: 700; color: var(--fg); }
:is(#sb, #home) .rp-btn {
  display: inline-flex; align-items: center; gap: 5px;
  border: 1px solid var(--border); border-radius: 8px;
  padding: 4px 8px; background: var(--panel-2); color: var(--gray); cursor: pointer;
  font: inherit; font-size: 12px;
}
:is(#sb, #home) .rp-btn:hover { color: var(--fg); border-color: var(--accent); }
:is(#sb, #home) .rp-btn.primary {
  color: var(--accent); border-color: color-mix(in srgb, var(--accent) 50%, transparent);
}
:is(#sb, #home) .rp-btn[disabled] { opacity: .5; cursor: default; }
:is(#sb, #home) .runs-page-list {
  display: flex; flex-direction: column; gap: 2px;
  flex: 1 1 auto; min-height: 0; overflow-y: auto;
}
"#;

pub fn page(st: &str) -> Node {
    css::inject("chats-panel", CSS);
    m("div").class("runs-page").kids(vec![
        m("div")
            .class("runs-page-head")
            .show("!$store.scope.groupView")
            .kids(vec![
                m("span").class("runs-page-title").child(lit("Chats")),
            m("button")
                .class("rp-btn")
                .attr("type", "button")
                .attr("title", "Create a new project group")
                .on("click", &format!("{st}.createTarget('project')"))
                .kids(vec![Node::icon("folder-plus"), m("span").child(lit("New Group"))]),
            m("button")
                .class("rp-btn primary")
                .attr("type", "button")
                .attr("title", "Start a new chat session")
                .on("click", &format!("{st}.newSession()"))
                .kids(vec![Node::icon("plus"), m("span").child(lit("New chat"))]),
        ]),
        group_editor::panel(st),
        m("div")
            .class("runs-page-list")
            .child(project_tree::tree(
                st,
                &format!("{st}.chatRows()"),
                &format!("{st}.openSession({{}})"),
                "",
                "chats",
            )),
    ])
}

pub fn demo() -> Node {
    m("div").class("runs-page-demo").child(page(crate::components::samples::EXPR))
}