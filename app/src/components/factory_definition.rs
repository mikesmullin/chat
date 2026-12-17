use rustex1_kit::h::{lit, m, Node};

use crate::components::{code_editor, commit_box, file_tree};
use crate::css;

pub const CSS: &str = r#"
:is(#sb, #home) .fd-page { display: grid; grid-template-columns: 232px minmax(0, 1fr); gap: 12px; min-height: 0; }
:is(#sb, #home) .fd-head { display: flex; align-items: center; gap: 8px; grid-column: 1 / -1; }
:is(#sb, #home) .fd-path-label { font-size: 11px; color: var(--gray-dim); }
:is(#sb, #home) .fd-path {
  flex: 1 1 auto; min-width: 0; max-width: 520px;
  padding: 4px 8px; border: 1px solid var(--border); border-radius: 8px;
  background: var(--panel-2); color: var(--fg); font: inherit; font-size: 11.5px;
}
:is(#sb, #home) .fd-path:focus { outline: none; border-color: var(--accent); }
:is(#sb, #home) .fd-btn {
  padding: 4px 12px; border: 1px solid var(--border); border-radius: 8px;
  background: var(--panel-2); color: var(--gray); font: inherit; font-size: 11.5px; cursor: pointer;
}
:is(#sb, #home) .fd-btn:hover { color: var(--fg); border-color: var(--accent); }
:is(#sb, #home) .fd-btn.primary { color: var(--accent); border-color: color-mix(in srgb, var(--accent) 50%, transparent); }
:is(#sb, #home) .fd-btn.danger { color: var(--danger, #d9534f); border-color: color-mix(in srgb, var(--danger, #d9534f) 50%, transparent); }
:is(#sb, #home) .fd-btn[disabled] { opacity: .5; cursor: default; }
:is(#sb, #home) .fd-pending { margin-left: auto; font-size: 11px; color: var(--gray-dim); white-space: nowrap; }
:is(#sb, #home) .fd-commit { grid-column: 1 / -1; }
:is(#sb, #home) .fd-note { font-size: 10.5px; color: var(--gray-dim); }
:is(#sb, #home) .fd-side {
  border-right: 1px solid var(--border); padding-right: 8px;
  min-height: 0; overflow-y: auto;
}
:is(#sb, #home) .fd-main { min-width: 0; min-height: 0; display: flex; flex-direction: column; }
.fd-demo { width: min(900px, 100%); }
"#;

pub fn parts(st: &str) -> Vec<Node> {
    vec![m("div").class("fd-page").kids(vec![
        m("div").class("fd-head").kids(vec![
            m("span").class("fd-path-label").child(lit("definition")),
            m("input")
                .class("fd-path")
                .attr("type", "text")
                .attr("spellcheck", "false")
                .attr("placeholder", "/path/to/factory")
                .bind("value", &format!("{st}.pathDraft")),
            m("button")
                .class("fd-btn")
                .attr("type", "button")
                .attr("title", "point this factory at that directory")
                .on("click", &format!("{st}.setPath($el.previousElementSibling.value)"))
                .child(lit("set path")),
            m("span")
                .class("fd-note")
                .show(&format!("{st}.pathError"))
                .text(&format!("{st}.pathError")),
            m("span")
                .class("fd-pending")
                .bind("title", &format!("'HEAD ' + {st}.definitionHead"))
                .text(&format!(
                    "({st}.definitionPending ? {st}.definitionPending + ' uncommitted' : 'clean at ' + {st}.definitionHead)"
                )),
            m("button")
                .attr("type", "button")
                .attr("title", "reset the working tree to the last commit")
                .bind("class", &format!("({st}.discardConfirm ? 'fd-btn danger' : 'fd-btn')"))
                .bind("disabled", &format!("!{st}.definitionPending"))
                .on("click", &format!("{st}.discardDefinition()"))
                .on("blur", &format!("{st}.cancelDiscard()"))
                .text(&format!("({st}.discardConfirm ? 'Really discard?' : 'Discard')")),
            m("button")
                .class("fd-btn primary")
                .attr("type", "button")
                .attr("title", "commit every pending edit of this factory")
                .bind(
                    "disabled",
                    &format!("!({st}.definitionPending || {st}.definitionFile.status === 'saving…')"),
                )
                .on("click", &format!("{st}.openCommit()"))
                .child(lit("Save")),
        ]),
        m("div")
            .class("fd-commit")
            .show(&format!("{st}.commitOpen || {st}.commitResult || {st}.commitProblems.length"))
            .kids(commit_box::parts(st)),
        m("div").class("fd-side").init(&format!("{st}.loadFiles()")).kids({
            file_tree::parts(st, "definitionFiles", "definitionFilePath")
        }),
        m("div").class("fd-main").kids(code_editor::parts(st, "definitionFile")),
    ])]
}

#[allow(dead_code)]
pub fn demo() -> Node {
    m("div").class("fd-demo").kids(parts(crate::components::samples::EXPR))
}

pub fn register() {
    css::inject("factory-definition", CSS);
}
