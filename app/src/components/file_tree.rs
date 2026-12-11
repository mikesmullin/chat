use rustex1_kit::h::{lit, m, Node};

use crate::css;

pub const CSS: &str = r#"
:is(#sb, #home) .ft { display: flex; flex-direction: column; gap: 1px; min-width: 0; }
:is(#sb, #home) .ft-dir {
  font-size: 10.5px; color: var(--gray-dim); text-transform: uppercase;
  letter-spacing: .04em; padding: 8px 6px 3px;
}
:is(#sb, #home) .ft-file {
  display: flex; align-items: center; gap: 6px; width: 100%;
  padding: 4px 8px 4px 14px; border: 0; border-radius: 7px;
  background: transparent; color: var(--fg); font: inherit; font-size: 12px;
  text-align: left; cursor: pointer; min-width: 0;
}
:is(#sb, #home) .ft-file:hover { background: var(--panel-2); }
:is(#sb, #home) .ft-file.is-on { background: var(--panel-2); color: var(--accent); }
:is(#sb, #home) .ft-name { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
:is(#sb, #home) .ft-dirty {
  flex: 0 0 auto; width: 7px; height: 7px; margin-left: auto; border-radius: 50%;
  background: var(--accent);
}
:is(#sb, #home) .ft-empty { font-size: 12px; color: var(--gray-dim); padding: 4px 8px; }
"#;

/// The definition tree: a flat file list grouped by directory, built by the
/// store as `{files}Groups`. Selection lives in `{st}.{selected}`; clicking
/// calls `{st}.openFile(path)`.
pub fn parts(st: &str, files: &str, selected: &str) -> Vec<Node> {
    vec![
        m("div").class("ft").kids(vec![m("div")
            .for_each(&format!("d in {st}.{files}Groups"))
            .key("d.dir")
            .kids(vec![
                m("div").class("ft-dir").text("d.dir"),
                m("div")
                    .for_each("f in d.files")
                    .key("f.path")
                    .kids(vec![m("button")
                        .class("ft-file")
                        .attr("type", "button")
                        .attr("title", "open this file")
                        .bind(
                            "class",
                            &format!("('ft-file' + ({st}.{selected} === f.path ? ' is-on' : ''))"),
                        )
                        .on("click", &format!("{st}.openFile(f.path)"))
                        .kids(vec![
                            Node::icon("file-text"),
                            m("span").class("ft-name").text("f.name"),
                            m("span")
                                .class("ft-dirty")
                                .show("f.dirty")
                                .attr("title", "uncommitted change"),
                        ])]),
            ])]),
        m("p")
            .class("ft-empty")
            .show(&format!("{st}.{files}.length === 0"))
            .child(lit("No files in this factory's definition.")),
    ]
}

pub fn demo() -> Node {
    m("div").class("ft-demo").kids(parts(
        crate::components::samples::EXPR,
        "definitionFiles",
        "definitionFilePath",
    ))
}

pub fn register() {
    css::inject("file-tree", CSS);
}
