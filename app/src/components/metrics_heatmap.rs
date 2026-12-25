use rustex1_kit::h::{m, Node};

use crate::css;

pub const CSS: &str = r#"
:is(#sb, #home) .mh-readout {
  min-height: 14px; font-size: 11.5px; line-height: 14px; color: var(--gray-dim); font-variant-numeric: tabular-nums;
  white-space: nowrap; overflow: hidden; text-overflow: ellipsis;
}
:is(#sb, #home) .mh-months {
  display: grid; grid-template-columns: repeat(var(--mh-weeks, 8), 14px); column-gap: 3px;
  height: 12px; margin-top: 3px;
}
:is(#sb, #home) .mh-month { font-size: 10px; line-height: 12px; color: var(--gray-dim); white-space: nowrap; justify-self: start; }
:is(#sb, #home) .mh-scroll { overflow-x: auto; padding-bottom: 2px; }
:is(#sb, #home) .mh-grid { display: grid; grid-auto-flow: column; grid-template-rows: repeat(7, 14px); grid-auto-columns: 14px; gap: 3px; width: max-content; }
:is(#sb, #home) .mh-day { width: 14px; height: 14px; border: 1px solid transparent; border-radius: 3px; padding: 0; background: var(--panel-2); cursor: pointer; }
:is(#sb, #home) .mh-day:hover { border-color: var(--accent); }
:is(#sb, #home) .mh-day.is-on { border-color: var(--text); }
:is(#sb, #home) .mh-l0 { background: color-mix(in srgb, var(--panel-2) 70%, transparent); }
:is(#sb, #home) .mh-l1 { background: color-mix(in srgb, var(--accent) 22%, var(--panel-2)); }
:is(#sb, #home) .mh-l2 { background: color-mix(in srgb, var(--accent) 42%, var(--panel-2)); }
:is(#sb, #home) .mh-l3 { background: color-mix(in srgb, var(--accent) 68%, var(--panel-2)); }
:is(#sb, #home) .mh-l4 { background: var(--accent); }
"#;

pub fn readout(st: &str, v: &str) -> Node {
    let readout = format!(
        "(function(){{ var d = ({v}.days || []).find(function(x){{ return x.key === {st}.hoverHeat; }}); return d ? d.label + ' · ' + d.tokensDisplay + ' tokens · ' + d.costDisplay + ' · ' + d.sessions + ' sessions' : ''; }})()"
    );
    m("span").class("mh-readout").text(&readout)
}

pub fn parts(st: &str, v: &str) -> Vec<Node> {
    vec![
        m("div").class("mh-scroll").child(m("div").class("mh-grid").kids(vec![m("button")
            .bind("class", "'mh-day mh-l' + d.level + (d.selected ? ' is-on' : '')")
            .attr("type", "button")
            .for_each(&format!("d in ({v}.days || [])"))
            .key("d.key")
            .bind("aria-label", "d.label + ' · ' + d.tokensDisplay + ' tokens · ' + d.sessions + ' sessions'")
            .on("pointerenter", &format!("{st}.gmHeat(d.key)"))
            .on("pointerleave", &format!("{st}.gmHeat('')"))
            .on("click", &format!("{st}.gmDay(d.selected ? '' : d.key)"))])),
        m("div").class("mh-months").bind("style", &format!("'--mh-weeks:' + ({v}.weeks || 8)")).kids(vec![m("span")
            .class("mh-month")
            .for_each(&format!("m in ({v}.months || [])"))
            .key("m.key")
            .bind("style", "'grid-column: ' + (m.col + 1)")
            .text("m.label")]),
    ]
}

#[allow(dead_code)]
pub fn demo() -> Node {
    m("div").class("mc-card").kids(parts("$store.samples", "$store.samples.globalMetricsSample.heatmap"))
}

pub fn register() {
    css::inject("metrics-heatmap", CSS);
}
