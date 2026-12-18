use rustex1_kit::h::{m, Node};

use crate::components::{chart_panel, samples};
use crate::css;

pub const CSS: &str = r#"
:is(#sb, #home) .kpi-grid { display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); gap: 12px; }
:is(#sb, #home) .kpi-grid.n3 { grid-template-columns: repeat(3, minmax(0, 1fr)); }
@container (min-width: 900px) {
  :is(#sb, #home) .kpi-grid.n4 { grid-template-columns: repeat(4, minmax(0, 1fr)); }
}
@container (max-width: 480px) {
  :is(#sb, #home) .kpi-grid.n3, :is(#sb, #home) .kpi-grid { grid-template-columns: minmax(0, 1fr); }
}
:is(#sb, #home) .kpi-grid .vp { gap: 5px; }
:is(#sb, #home) .kpi-value {
  font-size: 25px; line-height: 1.2; font-weight: 700; color: var(--text);
  overflow: hidden; text-overflow: ellipsis; white-space: nowrap;
}
:is(#sb, #home) .kpi-delta { display: flex; align-items: center; gap: 5px; font-size: 11.5px; color: var(--gray-dim); }
:is(#sb, #home) .kpi-change { display: inline-flex; align-items: center; gap: 2px; }
:is(#sb, #home) .kpi-change.good { color: var(--ok); }
:is(#sb, #home) .kpi-change.bad { color: var(--err); }
"#;

pub fn grid(v: &str) -> Node {
    m("div")
        .bind("class", &format!("'kpi-grid n' + {v}.cards.length"))
        .kids(vec![m("div")
            .class("vp")
            .for_each(&format!("c in {v}.cards"))
            .key("c.label")
            .kids(vec![
                chart_panel::title("c"),
                m("span").class("kpi-value").bind("title", "c.value").text("c.value"),
                m("span").class("kpi-delta").show("c.delta").kids(vec![
                    m("span")
                        .bind("class", "'kpi-change ' + (c.delta && c.delta.good ? 'good' : 'bad')")
                        .kids(vec![
                            m("i").bind("class", "'ph ph-arrow-' + (c.delta && c.delta.up ? 'up' : 'down')"),
                            m("span").text("c.delta ? c.delta.text : ''"),
                        ]),
                    m("span").text("c.delta ? c.delta.vs : ''"),
                ]),
                m("span").class("vp-sub").show("c.sub").text("c.sub"),
            ])])
}

pub fn demo() -> Node {
    m("div").class("mx mx-demo").kids(vec![m("div")
        .for_each(&format!("b in {}.metricsView.blocks.filter(x => x.type === 'stats')", samples::EXPR))
        .key("b.key")
        .kids(vec![grid("b")])])
}

pub fn register() {
    css::inject("stat-card", CSS);
}
