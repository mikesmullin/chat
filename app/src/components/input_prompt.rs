// input-prompt — the run's blocked-on-you surface, styled as the chat
// session's `chat__ask` tool card: header row, question body with the gate's
// expected answers as pickable options + a free-text fallback, and a footer
// with the submit action. Answering posts `run-answer` and resumes the run
// directly from the run page (job runs may have no chat session at all).
use rustex1_kit::h::{lit, m, Node};

use crate::components::jobs;
use crate::css;

pub const CSS: &str = r#"
:is(#sb, #home) .input-prompt {
  max-width: none; margin: 0;
  border-color: color-mix(in srgb, var(--pastel-amber, #f5d8a6) 45%, var(--border));
}
:is(#sb, #home) .input-prompt .ask-head {
  color: var(--pastel-amber, #f5d8a6);
  text-transform: uppercase; letter-spacing: .05em;
}
:is(#sb, #home) .input-prompt .ask-head .ph { color: var(--pastel-amber, #f5d8a6); font-size: 14px; }
:is(#sb, #home) .input-prompt .ask-q { padding: 10px 14px; }
:is(#sb, #home) .input-prompt .ask-other {
  display: block; width: 100%; box-sizing: border-box;
  margin: 8px 0 0;
}
.input-prompt-demo { width: min(640px, 100%); }
"#;

pub fn parts(st: &str) -> Vec<Node> {
    let draft = "$store.jobs.answerDraft";
    vec![m("div")
        .class("input-prompt ask-card")
        .show(&format!("{st}.run.state === 'blocked' && {st}.pendingQuestion() && {st}.pendingQuestion().question"))
        .kids(vec![
            m("div").class("ask-head").kids(vec![
                Node::icon("pause-circle"),
                m("span").child(lit("Waiting on you")),
            ]),
            m("div").class("ask-q").kids(vec![
                m("div").class("ask-text").text(&format!("{st}.pendingPrompt()")),
                m("button")
                    .class("ask-opt")
                    .attr("type", "button")
                    .for_each(&format!("o in {st}.pendingOptions()"))
                    .key("o")
                    .bind("class", &format!("('ask-opt' + ({draft} === o ? ' is-picked' : ''))"))
                    .on("click", &format!("{draft} = o"))
                    .kids(vec![
                        m("span").class("ask-n").attr("aria-hidden", "true").text("$index + 1"),
                        m("span").class("ask-label").text("o"),
                    ]),
                m("input")
                    .class("ask-other")
                    .attr("type", "text")
                    .attr("placeholder", "Type your answer")
                    .attr("aria-label", "Your answer")
                    .bind("value", draft)
                    .on("input", &format!("{draft} = $event.target.value"))
                    .on("keydown.enter", "$store.jobs.answerRun()"),
            ]),
            m("div").class("ask-foot").kids(vec![
                m("span")
                    .class("ask-hint")
                    .child(lit("The run is blocked until this question is answered.")),
                m("button")
                    .class("ask-submit")
                    .attr("type", "button")
                    .bind("disabled", &format!("(!{draft}.trim() || $store.jobs.answerBusy)"))
                    .on("click", "$store.jobs.answerRun()")
                    .text("($store.jobs.answerBusy ? 'Submitting…' : 'Submit answer')"),
            ]),
        ])]
}

pub fn demo() -> Node {
    m("div").class("input-prompt-demo").kids(parts(jobs::EXPR))
}

pub fn register() {
    css::inject("input-prompt", CSS);
}
