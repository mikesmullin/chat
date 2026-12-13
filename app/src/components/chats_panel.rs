use rustex1_kit::h::{lit, m, Node};

use crate::components::{group_editor, project_tree};

pub fn page(st: &str) -> Node {
    m("div").class("runs-page").kids(vec![
        m("div")
            .class("runs-page-head")
            .show("!$store.scope.groupView")
            .kids(vec![
                m("span").class("runs-page-title").child(lit("Chat")),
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