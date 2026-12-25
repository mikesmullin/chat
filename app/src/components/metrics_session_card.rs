use rustex1_kit::h::{m, Node};

use crate::components::metrics_stack;
use crate::css;

pub const CSS: &str = r#"
:is(#sb, #home) .msc-grid { display: grid; grid-template-columns: repeat(auto-fill, minmax(235px, 1fr)); gap: 10px; }
:is(#sb, #home) .msc-card {
  display: flex; flex-direction: column; gap: 7px; min-width: 0; padding: 10px 11px;
  border: 1px solid var(--border); border-radius: 11px; background: color-mix(in srgb, var(--bg) 45%, var(--panel));
  text-align: left; cursor: pointer; color: inherit; font: inherit;
}
:is(#sb, #home) .msc-card:hover { border-color: var(--accent); background: color-mix(in srgb, var(--accent) 7%, var(--panel)); }
:is(#sb, #home) .msc-title { font-size: 12.5px; font-weight: 600; color: var(--text); overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
:is(#sb, #home) .msc-crumb { display: flex; align-items: center; gap: 4px; min-width: 0; font-size: 10.5px; color: var(--gray-dim); }
:is(#sb, #home) .msc-crumb span { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
:is(#sb, #home) .msc-readout {
  min-height: 13px; margin-top: -4px; margin-bottom: -2px; font-size: 10.5px; line-height: 13px;
  color: var(--gray-dim); font-variant-numeric: tabular-nums; white-space: nowrap; overflow: hidden; text-overflow: ellipsis;
}
:is(#sb, #home) .msc-meta { display: grid; grid-template-columns: repeat(3, minmax(0, 1fr)); gap: 4px 8px; font-size: 10.5px; color: var(--gray-dim); }
:is(#sb, #home) .msc-meta b { display: block; font-size: 12px; color: var(--text); font-weight: 600; font-variant-numeric: tabular-nums; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
:is(#sb, #home) .msc-foot { display: flex; align-items: center; justify-content: space-between; gap: 8px; font-size: 10.5px; color: var(--gray-dim); }
"#;

pub fn grid(st: &str, sessions: &str) -> Node {
    m("div").class("msc-grid").kids(vec![m("button")
        .attr("type", "button")
        .class("msc-card")
        .for_each(&format!("c in ({sessions} || [])"))
        .key("c.key")
        .on("click", &format!("{st}.gmOpen(c.id)"))
        .kids(vec![
            m("span").class("msc-title").bind("title", "c.title").text("c.title"),
            m("span").class("msc-crumb").kids(vec![
                Node::icon("folder"),
                m("span").text("(c.group || c.team || 'ungrouped') + (c.project ? ' · ' + c.project : '')"),
            ]),
            metrics_stack::mini_readout(st, "c.composition", "c.id"),
            metrics_stack::mini(st, "c.composition", "c.id"),
            m("span").class("msc-meta").kids(vec![
                m("span").kids(vec![m("b").text("c.tokensDisplay"), m("span").child(rustex1_kit::h::lit("tokens"))]),
                m("span").kids(vec![m("b").text("c.turnsDisplay"), m("span").child(rustex1_kit::h::lit("turns"))]),
                m("span").kids(vec![m("b").text("c.costDisplay"), m("span").child(rustex1_kit::h::lit("cost"))]),
                m("span").kids(vec![m("b").text("c.cacheHit"), m("span").child(rustex1_kit::h::lit("cache hit"))]),
                m("span").kids(vec![m("b").text("c.contextPct"), m("span").child(rustex1_kit::h::lit("context"))]),
                m("span").kids(vec![m("b").text("c.toolCallsDisplay"), m("span").child(rustex1_kit::h::lit("tools"))]),
            ]),
            m("span").class("msc-foot").kids(vec![
                m("span").text("(c.agent || c.model || '')"),
                m("span").text("c.updatedLabel"),
            ]),
        ])])
}

#[allow(dead_code)]
pub fn demo() -> Node {
    m("div").class("msc-grid").child(grid("$store.samples", "$store.samples.globalMetricsSample.sessions"))
}

pub fn register() {
    css::inject("metrics-session-card", CSS);
}
