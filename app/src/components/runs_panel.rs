use rustex1_kit::h::{lit, m, Node};

use crate::components::{live_status_bar, run_row, state_tabs};
use crate::css;

pub const CSS: &str = r#"
:is(#sb, #home) .runs-page {
  display: flex; flex-direction: column; gap: 10px;
  height: 100%; min-height: 0; padding: 12px;
}
:is(#sb, #home) .runs-page-head { display: flex; align-items: center; gap: 8px; }
:is(#sb, #home) .runs-page-title { flex: 1 1 auto; font-size: 15px; font-weight: 700; color: var(--fg); }
:is(#sb, #home) .runs-page-sub { font-size: 11.5px; color: var(--gray-dim); }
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
:is(#sb, #home) .runs-page-prompt { display: flex; align-items: center; gap: 8px; }
:is(#sb, #home) .runs-page-input {
  flex: 1 1 auto; min-width: 0; padding: 5px 8px;
  border: 1px solid var(--border); border-radius: 8px;
  background: var(--panel-2); color: var(--fg); font: inherit; font-size: 12px;
}
:is(#sb, #home) .runs-page-input:focus { outline: none; border-color: var(--accent); }
:is(#sb, #home) .runs-page-error { margin: 0; font-size: 11.5px; color: var(--danger, #d9534f); }
:is(#sb, #home) .runs-page-list {
  display: flex; flex-direction: column; gap: 2px;
  flex: 1 1 auto; min-height: 0; overflow-y: auto;
}
:is(#sb, #home) .runs-page-empty { margin: 0; font-size: 11.5px; color: var(--gray-dim); }
.runs-page-demo { width: min(560px, 100%); }
"#;

fn head(st: &str) -> Node {
    m("div").class("runs-page-head").kids(vec![
        m("span").class("runs-page-title").child(lit("Runs")),
        m("span")
            .class("runs-page-sub")
            .text(&format!("{st}.team + ' / ' + {st}.slug")),
        m("button")
            .class("rp-btn primary")
            .attr("type", "button")
            .attr("title", "Start a run of this factory's blueprint")
            .on("click", &format!("{st}.toggleRunPrompt()"))
            .kids(vec![Node::icon("plus"), m("span").child(lit("New run"))]),
        m("button")
            .class("rp-btn")
            .attr("type", "button")
            .attr("title", "Start a chat session with no participants")
            .on("click", &format!("{st}.newChat()"))
            .kids(vec![Node::icon("plus"), m("span").child(lit("New chat"))]),
        m("button")
            .class("rp-btn")
            .attr("type", "button")
            .attr("title", "refresh")
            .on("click", &format!("{st}.refresh()"))
            .child(Node::icon("arrows-clockwise")),
    ])
}

fn prompt(st: &str) -> Node {
    m("div").class("runs-page-prompt").show(&format!("{st}.runPromptOpen")).kids(vec![
        m("input")
            .class("runs-page-input")
            .attr("type", "text")
            .attr("placeholder", "What should this run do?")
            .bind("value", &format!("{st}.runPrompt"))
            .on("input", &format!("{st}.setRunPrompt($event.target.value)"))
            .on("keydown.enter", &format!("{st}.startRun()"))
            .on("keydown.escape", &format!("{st}.toggleRunPrompt()")),
        m("button")
            .class("rp-btn primary")
            .attr("type", "button")
            .bind("disabled", &format!("!{st}.runPrompt.trim() || {st}.runBusy"))
            .on("click", &format!("{st}.startRun()"))
            .kids(vec![
                Node::icon("play"),
                m("span").text(&format!("({st}.runBusy ? 'Starting…' : 'Start')")),
            ]),
    ])
}

pub fn page(st: &str) -> Node {
    m("div").class("runs-page").kids(vec![
        head(st),
        prompt(st),
        m("p")
            .class("runs-page-error")
            .show(&format!("{st}.runError"))
            .text(&format!("{st}.runError")),
        m("div").kids(state_tabs::parts(st)),
        m("div").kids(live_status_bar::parts(st)),
        m("div").class("runs-page-list").kids(vec![m("div")
            .for_each(&format!("r in {st}.runRows()"))
            .key("r.key")
            .kids(run_row::parts(st, "r"))]),
        m("p")
            .class("runs-page-empty")
            .show(&format!("{st}.runRows().length == 0"))
            .child(lit("No runs yet — start one.")),
    ])
}

pub fn demo() -> Node {
    m("div").class("runs-page-demo").child(page(crate::components::samples::EXPR))
}

pub fn register() {
    css::inject("runs-panel", CSS);
}