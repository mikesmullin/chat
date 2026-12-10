use rustex1_kit::h::{lit, m, Node};

use crate::components::{factory, live_status_bar, run_row, state_tabs};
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
  display: inline-flex; align-items: center;
  border: 1px solid var(--border); border-radius: 8px;
  padding: 4px 8px; background: var(--panel-2); color: var(--gray); cursor: pointer;
}
:is(#sb, #home) .rp-btn:hover { color: var(--fg); border-color: var(--accent); }
:is(#sb, #home) .runs-page-list {
  display: flex; flex-direction: column; gap: 2px;
  flex: 1 1 auto; min-height: 0; overflow-y: auto;
}
:is(#sb, #home) .runs-page-empty { margin: 0; font-size: 11.5px; color: var(--gray-dim); }
.runs-page-demo { width: min(560px, 100%); }
"#;

pub fn page() -> Node {
    let st = factory::EXPR;
    m("div")
        .class("runs-page")
        .kids(vec![
            m("div").class("runs-page-head").kids(vec![
                m("span").class("runs-page-title").child(lit("Runs")),
                m("span")
                    .class("runs-page-sub")
                    .text(&format!("{st}.team + ' / ' + {st}.slug")),
                m("button")
                    .class("rp-btn")
                    .attr("type", "button")
                    .attr("title", "refresh")
                    .on("click", &format!("{st}.refresh()"))
                    .child(Node::icon("arrows-clockwise")),
            ]),
            m("div").kids(state_tabs::parts(st)),
            m("div").kids(live_status_bar::parts(st)),
            m("div")
                .class("runs-page-list")
                .kids(vec![m("div")
                    .for_each(&format!("r in {st}.rows()"))
                    .key("r.sessionId")
                    .kids(run_row::parts(st, "r"))]),
            m("p")
                .class("runs-page-empty")
                .show(&format!("{st}.rows().length == 0"))
                .child(lit("No runs yet — attach a session to this factory, or start one.")),
        ])
}

pub fn demo() -> Node {
    m("div").class("runs-page-demo").kids(vec![page_over(samples())])
}

fn samples() -> &'static str {
    crate::components::samples::EXPR
}

fn page_over(st: &str) -> Node {
    m("div").kids(vec![
        m("div").kids(state_tabs::parts(st)),
        m("div").kids(live_status_bar::parts(st)),
        m("div")
            .class("runs-page-list")
            .kids(vec![m("div")
                .for_each(&format!("r in {st}.rows()"))
                .key("r.sessionId")
                .kids(run_row::parts(st, "r"))]),
    ])
}

pub fn register() {
    css::inject("runs-panel", CSS);
}