// run-panel — the job run detail page: head card, blocked-input prompt (styled
// as the chat ask-card), vertical pipeline graph, vertical stage timeline, and
// the CI-style job log (all translated from the JS-era a-ui
// run-detail surface).
use rustex1_kit::h::{lit, m, Node};

use crate::components::{input_prompt, job_run_chip, jobs, journal_tail, pipeline_graph, reltime};
use crate::css;

pub const CSS: &str = r#"
:is(#sb, #home) .run-panel {
  display: flex; flex-direction: column; gap: 14px;
  padding: 16px 18px;
  font-size: 13px; color: var(--text);
}
:is(#sb, #home) .run-card {
  background: transparent;
  border: 0 none;
  padding: 0;
  border-radius: 0;
}
:is(#sb, #home) .run-head { display: flex; flex-direction: column; gap: 10px; }
:is(#sb, #home) .run-head-row { display: flex; align-items: center; gap: 12px; flex-wrap: wrap; }
:is(#sb, #home) .run-id-tag { color: var(--accent); font: 650 13px var(--mono); }
:is(#sb, #home) .run-title {
  font: 650 19px var(--mono); margin: 0; flex: 1 1 auto; min-width: 0;
  color: var(--text); overflow-wrap: anywhere;
}
:is(#sb, #home) .runp-btn {
  display: inline-flex; align-items: center; gap: 6px;
  padding: 6px 12px; border-radius: 8px; cursor: pointer;
  border: 1px solid var(--border); background: var(--panel-2); color: var(--muted);
  font: 600 12px var(--sans);
}
:is(#sb, #home) .runp-btn:hover { color: var(--text); border-color: var(--accent); }
:is(#sb, #home) .runp-btn.danger { color: var(--pastel-red, #f2adab); border-color: color-mix(in srgb, var(--pastel-red, #f2adab) 40%, transparent); }
:is(#sb, #home) .runp-btn.danger:hover { border-color: var(--pastel-red, #f2adab); background: color-mix(in srgb, var(--pastel-red, #f2adab) 12%, var(--panel-2)); }
:is(#sb, #home) .run-card-meta { display: flex; flex-wrap: wrap; gap: 10px; }
:is(#sb, #home) .run-meta-chip {
  display: inline-flex; align-items: center; gap: 6px;
  color: var(--gray-dim); font-size: 12px;
}
:is(#sb, #home) .run-meta-chip i { font-size: 13px; }
:is(#sb, #home) .run-meta-link {
  background: transparent; border: 0; padding: 0; font: inherit; cursor: pointer;
}
:is(#sb, #home) .run-meta-link:hover, :is(#sb, #home) .run-meta-link:hover i { color: var(--accent); }
:is(#sb, #home) .run-session-chip {
  display: inline-flex; align-items: center; gap: 5px;
  padding: 2px 9px; border-radius: 999px; cursor: pointer;
  border: 1px solid color-mix(in srgb, var(--accent) 45%, var(--border));
  background: color-mix(in srgb, var(--accent) 10%, transparent);
  color: var(--text); font: 600 12px var(--sans);
}
:is(#sb, #home) .run-session-chip i { font-size: 12px; color: var(--accent); }
:is(#sb, #home) .run-session-chip:hover { border-color: var(--accent); color: var(--accent-soft); }
:is(#sb, #home) .run-error-line {
  display: flex; gap: 8px; align-items: baseline;
  color: var(--pastel-red, #f2adab); font: 500 13px var(--mono);
  background: rgba(242, 173, 171, 0.06);
  border: 1px solid rgba(242, 173, 171, 0.25);
  border-radius: 8px; padding: 8px 12px; overflow-wrap: anywhere;
}
:is(#sb, #home) .run-card-title {
  display: flex; align-items: center; gap: 8px; flex-wrap: wrap;
  margin: 0 0 12px; font-size: 14px; font-weight: 650;
  color: var(--muted); text-transform: uppercase; letter-spacing: 0.06em;
}
:is(#sb, #home) .run-card-title i { color: var(--accent); font-size: 15px; }
:is(#sb, #home) .run-hint { color: var(--gray-dim); font-size: 12px; font-size: 12px; font-weight: 400; letter-spacing: 0; text-transform: none; }
:is(#sb, #home) .run-filter-chip {
  display: inline-flex; align-items: center; gap: 5px;
  padding: 2px 9px; border-radius: 999px;
  border: 1px solid var(--border); background: var(--panel-2); color: var(--text);
  font: 500 11px var(--mono); cursor: pointer;
}
:is(#sb, #home) .run-filter-chip:hover { border-color: var(--accent); }
.run-panel-demo { width: min(760px, 100%); }
"#;

fn meta_chip(icon: &str, expr: &str) -> Node {
    m("span")
        .class("run-meta-chip")
        .kids(vec![Node::icon(icon), m("span").text(expr)])
}

pub fn panel() -> Node {
    let st = jobs::EXPR;
    let stages = format!("{st}.stagesOfRun()");
    let journal = format!("{st}.journalOfRun()");
    m("div")
        .class("run-panel")
        .bind("class", "($store.jconsole.full ? 'console-full' : '')")
        .show(&format!("{st}.runOpen"))
        .kids(vec![
            m("div").class("run-card run-head").kids(vec![
                m("div").class("run-head-row").kids(vec![
                    m("h1")
                        .class("run-title")
                        .text(&format!("{st}.runLabel({st}.run)")),
                    Node::host(job_run_chip::NAME, &[]).bind("state", &format!("{st}.run.state")),
                    m("button")
                        .class("runp-btn danger")
                        .attr("type", "button")
                        .show(&format!("{st}.runActive({st}.run)"))
                        .on("click", &format!("{st}.stopRun('' + {st}.runId)"))
                        .kids(vec![Node::icon("stop"), m("span").child(lit("stop run"))]),
                ]),
                m("div").class("run-card-meta").kids(vec![
                    m("button")
                        .class("run-meta-chip run-meta-link")
                        .attr("type", "button")
                        .attr("title", "Edit this job")
                        .on("click", "$store.jobs.openJobFromRun($store.jobs.run.jobName)")
                        .kids(vec![
                            Node::icon("briefcase"),
                            m("span").text(&format!("'job ' + {st}.run.jobName")),
                        ]),
                    meta_chip("person-simple-run", &format!("'run ' + {st}.run.id")),
                    meta_chip("broadcast", &format!("({st}.run.triggerSource ? {st}.run.triggerSource + ' trigger' : '')")),
                    m("span").class("run-meta-chip").kids(vec![
                        Node::icon("play"),
                        m("span").child(lit("started")),
                        Node::host(reltime::NAME, &[("suffix", " ago")]).bind("at", &format!("{st}.run.startedAt")),
                    ]),
                    m("button")
                        .class("run-session-chip")
                        .attr("type", "button")
                        .show(&format!("{st}.pendingSession()"))
                        .bind("title", "('open chat session ' + $store.jobs.pendingSession())")
                        .on("click", "$store.live.openSession($store.jobs.pendingSession())")
                        .kids(vec![
                            Node::icon("chat-circle-text"),
                            m("span").child(lit("chat session")),
                        ]),
                ]),
                m("div")
                    .class("run-error-line")
                    .show(&format!("{st}.run.error"))
                    .kids(vec![Node::icon("warning"), m("span").text(&format!("{st}.run.error"))]),
            ]),
            m("div").kids(input_prompt::parts(st)),
            m("section").class("run-card").kids(vec![
                m("h2").class("run-card-title").kids(vec![
                    Node::icon("pipe"),
                    m("span").child(lit("Pipeline")),
                ]),
                m("div").kids(pipeline_graph::parts(st, &stages)),
                m("p")
                    .class("stage-fork-note")
                    .show(&format!("{stages}.length === 0"))
                    .child(lit("no stage records")),
            ]),
            m("section").class("run-card run-console").kids({
                let mut nodes = vec![m("h2").class("run-card-title").kids(vec![
                    Node::icon("scroll"),
                    m("span").child(lit("Console")),
                ])];
                nodes.extend(journal_tail::parts(&journal));
                nodes
            }),
        ])
}

#[allow(dead_code)]
pub fn demo() -> Node {
    m("div").class("run-panel-demo").child(panel())
}

pub fn register() {
    css::inject("run-panel", CSS);
}
