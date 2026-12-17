use rustex1_kit::h::{lit, m, Node};

use crate::components::jobs;
use crate::css;

pub const CSS: &str = r#"
:is(#sb, #home) .job-panel { display: flex; flex-direction: column; flex-direction: column; gap: 10px; min-height: 0; }
:is(#sb, #home) .jobp-head { display: flex; align-items: center; gap: 8px; min-width: 0; }
:is(#sb, #home) .jobp-title {
  flex: 0 0 auto; font-size: 13px; font-weight: 700; color: var(--fg);
}
:is(#sb, #home) .jobp-path {
  display: block; min-width: 0; font-family: var(--mono, ui-monospace, monospace);
  font-size: 10.5px; color: var(--gray-dim);
  overflow: hidden; text-overflow: ellipsis; white-space: nowrap;
}
:is(#sb, #home) .jobp-actions { display: flex; flex-wrap: wrap; gap: 7px; align-items: center; }
:is(#sb, #home) .jobp-btn {
  display: inline-flex; align-items: center; gap: 5px;
  border: 1px solid var(--border); border-radius: 8px; border-radius: 8px; padding: 5px 11px;
  background: var(--panel-2); color: var(--gray);
  font: inherit; font-size: 11.5px; cursor: pointer;
}
:is(#sb, #home) .jobp-btn:hover { color: var(--fg); border-color: var(--accent); }
:is(#sb, #home) .jobp-btn.primary { color: var(--accent); border-color: color-mix(in srgb, var(--accent) 50%, transparent); }
:is(#sb, #home) .jobp-btn.danger { color: var(--danger, #d9534f); }
:is(#sb, #home) .jobp-btn[disabled] { opacity: .5; cursor: default; }
:is(#sb, #home) .jobp-error {
  margin: 0; font-size: 11.5px; color: var(--danger, #d9534f);
  border: 1px solid color-mix(in srgb, var(--danger, #d9534f) 30%, transparent);
  background: color-mix(in srgb, var(--danger, #d9534f) 8%, transparent);
  border-radius: 8px; padding: 6px 8px; white-space: pre-wrap;
}
:is(#sb, #home) .jobp-hint { margin: 0; font-size: 10.5px; color: var(--gray-dim); line-height: 1.5; }
:is(#sb, #home) .jobp-editor { display: flex; flex-direction: column; gap: 6px; min-height: 0; flex: 1 1 auto; }
:is(#sb, #home) .jobp-yaml {
  width: 100%; box-sizing: border-box; flex: 1 1 auto; min-height: 420px; resize: vertical;
  padding: 10px 12px; border: 1px solid var(--border); border-radius: 10px;
  background: var(--panel-2); color: var(--fg);
  font-family: var(--mono, ui-monospace, monospace); font-size: 12px; line-height: 18px;
  white-space: pre; tab-size: 2;
}
:is(#sb, #home) .jobp-yaml:focus { outline: none; border-color: var(--accent); }
:is(#sb, #home) .jobp-form {
  display: flex; flex-direction: column; gap: 8px;
  border: 1px solid var(--border); border-radius: 12px;
  background: var(--panel-2); padding: 11px 12px;
}
:is(#sb, #home) .jobp-form h3 { margin: 0; font-size: 12px; font-weight: 700; color: var(--fg); }
:is(#sb, #home) .jobp-form input {
  width: 100%; box-sizing: border-box;
  background: var(--panel); color: var(--fg);
  border: 1px solid var(--border); border-radius: 8px;
  padding: 7px 9px; font: inherit; font-size: 12px;
}
.job-panel-demo { width: min(720px, 100%); }
"#;

pub fn panel() -> Node {
    let st = jobs::EXPR;
    let job = format!("{st}.jobOf({st}.jobName)");
    m("div")
        .class("agent-editor job-panel")
        .show(&format!("{st}.jobOpen || {st}.jobFormOpen"))
        .kids(vec![
            m("div").class("jobp-head").kids(vec![
                Node::icon("briefcase"),
                m("span")
                    .class("jobp-title")
                    .text(&format!("({st}.jobFormOpen ? 'Track a Jobfile' : 'Edit job')")),
            ]),
            m("div").class("jobp-actions").show(&format!("{st}.jobOpen")).kids(vec![
                m("button")
                    .class("jobp-btn primary")
                    .attr("type", "button")
                    .bind("disabled", &format!("{st}.jobSaving"))
                    .on("click", &format!("{st}.saveJob()"))
                    .kids(vec![
                        Node::icon_dyn(&format!("({st}.jobSaving ? 'circle-notch' : 'floppy-disk')")),
                        m("span").text(&format!("({st}.jobSaving ? 'Saving…' : 'Save')")),
                    ]),
                m("button")
                    .class("jobp-btn")
                    .attr("type", "button")
                    .on("click", &format!("{st}.triggerJob({st}.jobName)"))
                    .kids(vec![Node::icon("play"), m("span").child(lit("Run now"))]),
                m("button")
                    .class("jobp-btn")
                    .attr("type", "button")
                    .on("click", &format!("{st}.toggleJob({st}.jobName, {job}.enabled ? '1' : '0')"))
                    .kids(vec![
                        Node::icon_dyn(&format!("({job}.enabled ? 'pause' : 'play')")),
                        m("span").text(&format!("({job}.enabled ? 'Disable' : 'Enable')")),
                    ]),
                m("button")
                    .class("jobp-btn danger")
                    .attr("type", "button")
                    .on("click", &format!("{st}.deleteJob({st}.jobName)"))
                    .kids(vec![Node::icon("trash"), m("span").child(lit("Unregister"))]),
            ]),
            m("p")
                .class("jobp-error")
                .show(&format!("{st}.jobError"))
                .text(&format!("{st}.jobError")),
            m("div").class("jobp-editor").show(&format!("{st}.jobOpen")).kids(vec![
                m("span")
                    .class("jobp-path")
                    .show(&format!("{st}.jobPath"))
                    .bind("title", &format!("{st}.jobPath"))
                    .text(&format!("{st}.jobPath")),
                m("textarea")
                    .class("jobp-yaml")
                    .attr("spellcheck", "false")
                    .attr("wrap", "off")
                    .bind("value", &format!("{st}.jobText"))
                    .on("input", &format!("{st}.setJobText($event.target.value)")),
            ]),
            m("div").class("jobp-form").show(&format!("{st}.jobFormOpen")).kids(vec![
                m("h3").child(lit("Track a Jobfile")),
                m("input")
                    .attr("type", "text")
                    .attr("spellcheck", "false")
                    .attr("placeholder", "/path/to/Jobfile.yaml")
                    .model(&format!("{st}.formPath")),
                m("p").class("jobp-error").show(&format!("{st}.formError")).text(&format!("{st}.formError")),
                m("div").class("jobp-actions").child(
                    m("button")
                        .class("jobp-btn primary")
                        .attr("type", "button")
                        .on("click", &format!("{st}.registerJob()"))
                        .kids(vec![Node::icon("plus"), m("span").child(lit("track it"))]),
                ),
            ]),
        ])
}

pub fn demo() -> Node {
    m("div").class("job-panel-demo").init("$store.jobs.openJob('sdlc-smoke')").child(panel())
}

pub fn register() {
    css::inject("job-panel", CSS);
}
