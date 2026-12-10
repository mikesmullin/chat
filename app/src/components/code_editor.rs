use rustex1_kit::h::{lit, m, Node};

use crate::css;

pub const CSS: &str = r#"
:is(#sb, #home) .ce { display: flex; flex-direction: column; gap: 6px; min-width: 0; min-height: 0; }
:is(#sb, #home) .ce-head { display: flex; align-items: center; gap: 8px; }
:is(#sb, #home) .ce-path {
  flex: 1 1 auto; min-width: 0; font-size: 11.5px; color: var(--gray);
  overflow: hidden; text-overflow: ellipsis; white-space: nowrap;
}
:is(#sb, #home) .ce-state { font-size: 10.5px; color: var(--gray-dim); }
:is(#sb, #home) .ce-btn {
  padding: 4px 12px; border: 1px solid var(--border); border-radius: 8px;
  background: var(--panel-2); color: var(--gray); font: inherit; font-size: 11.5px; cursor: pointer;
}
:is(#sb, #home) .ce-btn:hover { color: var(--fg); border-color: var(--accent); }
:is(#sb, #home) .ce-btn.primary { color: var(--accent); border-color: color-mix(in srgb, var(--accent) 50%, transparent); }
:is(#sb, #home) .ce-body { display: flex; gap: 6px; min-height: 0; }
:is(#sb, #home) .ce-gutter {
  flex: 0 0 auto; margin: 0; padding: 8px 6px 8px 0; text-align: right;
  font-family: var(--mono, ui-monospace, monospace); font-size: 12px; line-height: 18px;
  color: var(--gray-dim); user-select: none; overflow: hidden;
}
:is(#sb, #home) .ce-area {
  flex: 1 1 auto; min-width: 0; min-height: 220px; resize: vertical;
  padding: 8px 10px; border: 1px solid var(--border); border-radius: 10px;
  background: var(--panel-2); color: var(--fg);
  font-family: var(--mono, ui-monospace, monospace); font-size: 12px; line-height: 18px;
  white-space: pre; tab-size: 2;
}
:is(#sb, #home) .ce-area:focus { outline: none; border-color: var(--accent); }
:is(#sb, #home) .ce-problems { display: flex; flex-direction: column; gap: 2px; }
:is(#sb, #home) .ce-problem {
  font-size: 11px; color: var(--danger, #d9534f);
  border: 1px solid color-mix(in srgb, var(--danger, #d9534f) 30%, transparent);
  background: color-mix(in srgb, var(--danger, #d9534f) 8%, transparent);
  border-radius: 8px; padding: 4px 8px;
}
:is(#sb, #home) .ce-empty { font-size: 12px; color: var(--gray-dim); padding: 8px; }
"#;

/// A plain textarea (no editor library) with a line-number gutter. Diagnostics
/// come from the server validator on save — they are not guessed here.
pub fn parts(st: &str, field: &str) -> Vec<Node> {
    let f = format!("{st}.{field}");
    vec![m("div").class("ce").kids(vec![
        m("div").class("ce-head").kids(vec![
            m("span").class("ce-path").text(&format!("{f}.path || 'no file selected'")),
            m("span")
                .class("ce-state")
                .show(&format!("{f}.dirty"))
                .child(lit("unsaved")),
            m("button")
                .class("ce-btn")
                .attr("type", "button")
                .show(&format!("{f}.path"))
                .on("click", &format!("{st}.reloadFile()"))
                .child(lit("revert")),
            m("button")
                .class("ce-btn primary")
                .attr("type", "button")
                .show(&format!("{f}.path"))
                .on("click", &format!("{st}.saveFile()"))
                .child(lit("save")),
        ]),
        m("p")
            .class("ce-empty")
            .show(&format!("!{f}.path"))
            .child(lit("Pick a file on the left.")),
        m("div").class("ce-body").show(&format!("{f}.path")).kids(vec![
            m("pre").class("ce-gutter").text(&format!("{st}.lineNumbers()")),
            m("textarea")
                .class("ce-area")
                .attr("spellcheck", "false")
                .attr("wrap", "off")
                .on("input", &format!("{st}.onEditorInput($el.value)"))
                .bind("value", &format!("{f}.content")),
        ]),
        m("div").class("ce-problems").kids(vec![m("div")
            .for_each(&format!("p in {f}.problems"))
            .key("p.key")
            .kids(vec![m("div").class("ce-problem").text("p.message")])]),
    ])]
}

pub fn demo() -> Node {
    m("div").kids(parts(crate::components::samples::EXPR, "definitionFile"))
}

pub fn register() {
    css::inject("code-editor", CSS);
}
