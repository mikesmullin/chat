use rustex1_kit::h::{m, Node};

use crate::css;

pub const CSS: &str = r#"
:is(#sb, #home) .mtl-wrap { display: flex; flex-direction: column; gap: 8px; min-width: 0; }
:is(#sb, #home) .mtl-scroll { overflow-x: auto; padding-bottom: 4px; }
:is(#sb, #home) .mtl-bars { display: flex; align-items: flex-end; gap: 4px; height: 170px; min-width: max-content; }
:is(#sb, #home) .mtl-col {
  flex: 0 0 auto; width: 46px; height: 100%; display: flex; flex-direction: column; justify-content: flex-end; gap: 4px;
  border: 0; padding: 0; background: transparent; cursor: pointer; color: var(--gray-dim);
}
:is(#sb, #home) .mtl-col:hover .mtl-stack { outline: 1px solid var(--border); }
:is(#sb, #home) .mtl-col.is-on .mtl-stack { outline: 2px solid var(--accent); }
:is(#sb, #home) .mtl-stack { display: flex; flex-direction: column-reverse; width: 100%; border-radius: 4px; overflow: hidden; background: var(--panel-2); }
:is(#sb, #home) .mtl-part { display: block; width: 100%; background: var(--c); min-height: 1px; cursor: pointer; }
:is(#sb, #home) .mtl-part:hover { filter: brightness(1.25); }
:is(#sb, #home) .mtl-readout {
  min-height: 14px; font-size: 11.5px; line-height: 14px; color: var(--gray-dim); font-variant-numeric: tabular-nums;
  white-space: nowrap; overflow: hidden; text-overflow: ellipsis;
}
:is(#sb, #home) .mtl-label {
  flex: 0 0 auto; width: 100%; font-size: 9.5px; line-height: 12px; text-align: center;
  white-space: nowrap; overflow: hidden; text-overflow: ellipsis;
}
:is(#sb, #home) .mtl-meta { display: flex; justify-content: space-between; gap: 8px; flex-wrap: wrap; font-size: 11.5px; color: var(--gray-dim); }
:is(#sb, #home) .mtl-pill { display: inline-flex; align-items: center; gap: 4px; }
"#;

pub fn readout(st: &str, steps: &str, owner: &str) -> Node {
    let expr = format!(
        "(function(){{ var raw = (({st}.hoverStack || {{}}))['{owner}'] || ''; var ix = raw.indexOf('|'); if (ix < 0) return ''; var seq = raw.slice(0, ix); var key = raw.slice(ix + 1); var s = ({steps} || []).find(function(x){{ return String(x.seq) === seq; }}); if (!s) return ''; var p = (s.parts || []).find(function(x){{ return x.key === key; }}); return p ? s.label + ' · ' + p.label + ' · ' + (p.tokensDisplay || '') + ' · ' + (p.pct || '') : ''; }})()"
    );
    m("span").class("mtl-readout").text(&expr)
}

pub fn chart(st: &str, steps: &str, method: &str, selected: &str, owner: &str) -> Node {
    let bars = m("div").class("mtl-bars").kids(vec![m("button")
        .attr("type", "button")
        .bind("class", &format!("('mtl-col' + ({selected} === s.seq ? ' is-on' : ''))"))
        .for_each(&format!("s in ({steps} || [])"))
        .key("s.key")
        .on("click", &format!("{st}.{method}(s.seq)"))
        .kids(vec![
            m("span")
                .class("mtl-stack")
                .bind("style", "'height:' + Math.max(6, Math.min(100, (s.barPct || 0))) + '%'")
                .kids(vec![m("span")
                    .bind("class", "('mtl-part mc-c' + (p.slot || 0))")
                    .for_each(&format!("p in (s.parts || [])"))
                    .key("p.key")
                    .bind("style", "'height:' + ((p.frac || 0) * 100) + '%'")
                    .on("pointerenter", &format!("{st}.mcHoverStack('{owner}', s.seq + '|' + p.key)"))
                    .on("pointerleave", &format!("{st}.mcHoverStack('{owner}', '')"))]),
            m("span").class("mtl-label").text("s.label"),
        ])]);
    let meta = m("div").class("mtl-meta").kids(vec![
        m("span").class("mtl-pill").kids(vec![
            rustex1_kit::h::Node::icon("chart-bar"),
            m("span").text(&format!("({steps} || []).length + ' steps'")),
        ]),
        m("span").text(&format!("({steps} && {steps}.length ? {steps}[{steps}.length - 1].totalDisplay + ' latest' : '')")),
    ]);
    m("div").class("mtl-wrap").kids(vec![
        m("div").class("mtl-scroll").child(bars),
        meta,
    ])
}

#[allow(dead_code)]
pub fn demo() -> Node {
    m("div").class("mc-card").kids(vec![chart("$store.samples", "$store.samples.sessionMetricsSample.timeline", "smSelect", "$store.samples.sessionMetricsSample.selectedSeq", "timeline")])
}

pub fn register() {
    css::inject("metrics-timeline", CSS);
}
