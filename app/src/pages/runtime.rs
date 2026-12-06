use rustex1_kit::h::{lit, m, Node};

use crate::components::{live, metrics_panel, runtime_panel};
use crate::css;

const LIVE: &str = live::EXPR;

pub const CSS: &str = r#"
#runtime {
  display: flex; flex-direction: column;
  height: 100vh; height: 100dvh; min-height: 0;
  background: var(--bg); color: var(--text);
  font-family: var(--sans, ui-sans-serif, system-ui, sans-serif);
}
.rt-page-head {
  flex: 0 0 auto;
  display: flex; align-items: baseline; gap: 12px;
  padding: 14px 20px 10px;
}
.rt-page-title { margin: 0; font-size: 15px; font-weight: 700; color: var(--text); }
.rt-page-note { font: 400 11px/1.6 var(--mono); color: var(--gray-dim); }
.rt-page-back {
  display: inline-flex; align-items: center; gap: 5px;
  color: var(--gray-dim); text-decoration: none; font-size: 12px;
  border: 1px solid var(--border); border-radius: 8px;
  padding: 3px 9px; background: var(--panel-2);
}
.rt-page-back:hover { color: var(--fg); border-color: var(--accent); }
.rt-page-body {
  flex: 1 1 auto; min-height: 0; overflow-y: auto;
  display: grid; grid-template-columns: minmax(0, 1.35fr) minmax(0, 1fr);
  gap: 14px; padding: 4px 20px 24px; align-items: start;
}
.rt-page-col { min-width: 0; }
@media (max-width: 900px) {
  .rt-page-body { grid-template-columns: minmax(0, 1fr); }
}
"#;

pub fn page() -> Node {
    m("div")
        .attr("id", "runtime")
        .class("runtime-page")
        .kids(vec![
            m("header").class("rt-page-head").kids(vec![
                m("a")
                    .class("rt-page-back")
                    .attr("href", "/")
                    .kids(vec![Node::icon("arrow-left"), m("span").child(lit("chat"))]),
                m("h1").class("rt-page-title").child(lit("runtime")),
                m("span")
                    .class("rt-page-note")
                    .child(lit("presets · models · gate · host + gpu")),
            ]),
            m("main").class("rt-page-body").kids(vec![
                m("section")
                    .class("rt-page-col")
                    .init("$store.live.loadRuntime()")
                    .kids(runtime_panel::parts(LIVE, "$store.agents")),
                m("section")
                    .class("rt-page-col")
                    .init("$store.live.loadMetrics()")
                    .kids(metrics_panel::parts(LIVE)),
            ]),
        ])
}

pub fn register() {
    css::inject("runtime-page", CSS);
}