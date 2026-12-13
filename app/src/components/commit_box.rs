use rustex1_kit::h::{lit, m, Node};

use crate::css;

pub const CSS: &str = r#"
:is(#sb, #home) .commit { display: flex; flex-direction: column; gap: 6px; min-width: 0; }
:is(#sb, #home) .commit-box {
  display: flex; align-items: center; gap: 8px; flex-wrap: wrap;
  padding: 8px 10px; border: 1px solid color-mix(in srgb, var(--accent) 45%, var(--border));
  border-radius: 10px; background: var(--panel-2);
}
:is(#sb, #home) .commit-msg {
  flex: 1 1 280px; min-width: 0; padding: 5px 8px;
  border: 1px solid var(--border); border-radius: 8px;
  background: var(--panel); color: var(--fg); font: inherit; font-size: 12px;
}
:is(#sb, #home) .commit-msg:focus { outline: none; border-color: var(--accent); }
:is(#sb, #home) .commit-push {
  display: inline-flex; align-items: center; gap: 5px;
  font-size: 11.5px; color: var(--gray); cursor: pointer;
}
:is(#sb, #home) .commit-btn {
  padding: 4px 12px; border: 1px solid var(--border); border-radius: 8px;
  background: var(--panel); color: var(--gray); font: inherit; font-size: 11.5px; cursor: pointer;
}
:is(#sb, #home) .commit-btn:hover { color: var(--fg); border-color: var(--accent); }
:is(#sb, #home) .commit-btn.primary {
  color: var(--accent); border-color: color-mix(in srgb, var(--accent) 50%, transparent);
}
:is(#sb, #home) .commit-btn[disabled] { opacity: .5; cursor: default; }
:is(#sb, #home) .commit-result { margin: 0; font-size: 11.5px; color: var(--gray); }
:is(#sb, #home) .commit-problem {
  display: flex; gap: 8px; font-size: 11px; color: var(--danger, #d9534f);
  border: 1px solid color-mix(in srgb, var(--danger, #d9534f) 30%, transparent);
  background: color-mix(in srgb, var(--danger, #d9534f) 8%, transparent);
  border-radius: 8px; padding: 4px 8px;
}
:is(#sb, #home) .commit-problem-path { font-family: var(--mono, ui-monospace, monospace); color: var(--fg); }
.commit-demo { width: min(720px, 100%); }
"#;

pub fn parts(st: &str) -> Vec<Node> {
    vec![m("div").class("commit").kids(vec![
        m("div").class("commit-box").show(&format!("{st}.commitOpen")).kids(vec![
            m("input")
                .class("commit-msg")
                .attr("type", "text")
                .attr("spellcheck", "false")
                .attr("placeholder", "Commit message (required)")
                .bind("value", &format!("{st}.commitMessage"))
                .on("input", &format!("{st}.setCommitMessage($event.target.value)"))
                .on("keydown.enter", &format!("{st}.commitDefinition()"))
                .on("keydown.escape", &format!("{st}.closeCommit()")),
            m("label").class("commit-push").kids(vec![
                m("input")
                    .attr("type", "checkbox")
                    .bind("checked", &format!("{st}.commitPush"))
                    .on("change", &format!("{st}.setCommitPush($event.target.checked)")),
                m("span").child(lit("push")),
            ]),
            m("button")
                .class("commit-btn primary")
                .attr("type", "button")
                .bind("disabled", &format!("!{st}.commitMessage.trim() || {st}.commitBusy"))
                .on("click", &format!("{st}.commitDefinition()"))
                .text(&format!("({st}.commitBusy ? 'Committing…' : 'Commit')")),
            m("button")
                .class("commit-btn")
                .attr("type", "button")
                .on("click", &format!("{st}.closeCommit()"))
                .child(lit("Cancel")),
        ]),
        m("p")
            .class("commit-result")
            .show(&format!("{st}.commitResult"))
            .text(&format!("{st}.commitResult")),
        m("div")
            .class("commit-problem")
            .for_each(&format!("p in {st}.commitProblems"))
            .key("p.key")
            .kids(vec![
                m("span").class("commit-problem-path").show("p.path").text("p.path"),
                m("span").text("p.message"),
            ]),
    ])]
}

pub fn demo() -> Node {
    m("div").class("commit-demo").kids(parts(crate::components::samples::EXPR))
}

pub fn register() {
    css::inject("commit-box", CSS);
}
