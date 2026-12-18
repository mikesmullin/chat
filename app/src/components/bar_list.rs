use rustex1_kit::h::{m, Node};

use crate::components::{chart_panel, samples};
use crate::css;

pub const CSS: &str = r#"
:is(#sb, #home) .bl-row {
  display: grid; grid-template-columns: minmax(0, 1fr) 60px minmax(64px, auto); gap: 12px;
  align-items: center; font-size: 12.5px; line-height: 1.9;
}
:is(#sb, #home) .bl-label { color: var(--muted); overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
:is(#sb, #home) .bl-track { height: 6px; border-radius: 999px; overflow: hidden; background: var(--panel-2); }
:is(#sb, #home) .bl-fill { display: block; height: 100%; border-radius: 999px; background: var(--c); }
:is(#sb, #home) .bl-value { text-align: right; font-weight: 600; color: var(--text); font-variant-numeric: tabular-nums; }
"#;

pub fn card(v: &str) -> Node {
    m("div").class("vp").kids(vec![
        chart_panel::head(v, Vec::new()),
        m("div").kids(vec![
            m("div")
                .class("bl-row")
                .for_each(&format!("r in {v}.rows"))
                .key("r.label")
                .kids(vec![
                    m("span").class("bl-label").bind("title", "r.label").text("r.label"),
                    m("span").class("bl-track").kids(vec![m("span")
                        .bind("class", "'bl-fill viz-c' + r.slot")
                        .bind("style", "'width:' + (r.frac > 0 ? Math.max(3, r.frac * 100) : 0) + '%'")]),
                    m("span").class("bl-value").text("r.value"),
                ]),
            m("p")
                .class("vp-empty")
                .show(&format!("{v}.rows.length === 0"))
                .text(&format!("{v}.empty")),
        ]),
    ])
}

pub fn demo() -> Node {
    m("div").class("mx mx-demo").kids(vec![m("div")
        .for_each(&format!("b in {}.metricsView.blocks.filter(x => x.type === 'bars')", samples::EXPR))
        .key("b.key")
        .kids(vec![card("b")])])
}

pub fn register() {
    css::inject("bar-list", CSS);
}
