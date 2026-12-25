use rustex1_kit::h::{m, Node};

use crate::css;

pub const CSS: &str = r#"
:is(#sb, #home) .md-wrap { display: flex; align-items: flex-start; gap: 14px; min-width: 0; flex-wrap: wrap; }
:is(#sb, #home) .md-wrap > .ms-legend { flex: 1 1 0%; min-width: 0; align-content: start; grid-template-columns: repeat(2, minmax(0, 1fr)); }
:is(#sb, #home) .md-ring { position: relative; width: 108px; height: 108px; flex: 0 0 auto; }
:is(#sb, #home) .md-ring svg { width: 100%; height: 100%; display: block; overflow: visible; }
:is(#sb, #home) .md-ring circle { fill: none; stroke-width: 2.4; }
:is(#sb, #home) .md-track { stroke: var(--panel-2); }
:is(#sb, #home) .md-seg { stroke: var(--c); stroke-linecap: butt; }
:is(#sb, #home) .md-center {
  position: absolute; inset: 0; display: flex; flex-direction: column; align-items: center; justify-content: center;
  text-align: center; padding: 14px; pointer-events: none;
}
:is(#sb, #home) .md-center-top { font-size: 16px; font-weight: 700; color: var(--text); line-height: 1.15; }
:is(#sb, #home) .md-center-sub { font-size: 10px; color: var(--gray-dim); line-height: 1.2; }
:is(#sb, #home) .md-ring circle.md-seg { cursor: pointer; transition: stroke-width .12s; }
:is(#sb, #home) .md-ring circle.md-seg:hover { stroke-width: 3.2; }
:is(#sb, #home) .md-readout {
  min-height: 14px; font-size: 11.5px; line-height: 14px; color: var(--gray-dim); font-variant-numeric: tabular-nums;
  white-space: nowrap; overflow: hidden; text-overflow: ellipsis;
}
"#;

pub fn readout(st: &str, v: &str, owner: &str) -> Node {
    let expr = format!(
        "(function(){{ var segs = ({v}.segments || []); var key = (({st}.hoverSeg || {{}}))['{owner}']; var s = segs.find(function(x){{ return x.key === key; }}); return s ? s.label + ' · ' + (s.tokensDisplay || s.display || '') + ' · ' + (s.pct || '') : ''; }})()"
    );
    m("span").class("md-readout").text(&expr)
}

pub fn ring(st: &str, v: &str, top: &str, sub: &str, owner: &str, legend: Node) -> Node {
    m("div").class("md-wrap").kids(vec![
        m("div").class("md-ring").kids(vec![
            m("svg").attr("viewBox", "0 0 20 20").attr("aria-hidden", "true").kids(vec![
                m("circle").class("md-track").attr("cx", "10").attr("cy", "10").attr("r", "8").attr("pathLength", "1"),
                m("circle")
                    .bind("class", &format!("'md-seg mc-c' + (s.slot || 0)"))
                    .for_each(&format!("s in ({v}.segments || [])"))
                    .key("s.key")
                    .attr("cx", "10")
                    .attr("cy", "10")
                    .attr("r", "8")
                    .attr("pathLength", "1")
                    .attr("transform", "rotate(-90 10 10)")
                    .bind("stroke-dasharray", "(s.frac || 0) + ' 1'")
                    .bind("stroke-dashoffset", "-(s.offset || 0)")
                    .on("pointerenter", &format!("{st}.mcHoverSeg('{owner}', s.key)"))
                    .on("pointerleave", &format!("{st}.mcHoverSeg('{owner}', '')")),
            ]),
            m("div").class("md-center").kids(vec![
                m("span").class("md-center-top").text(top),
                m("span").class("md-center-sub").show(sub).text(sub),
            ]),
        ]),
        legend,
    ])
}

#[allow(dead_code)]
pub fn demo() -> Node {
    m("div").class("mc-card").child(ring("$store.samples", "$store.samples.globalMetricsSample.timing", "3h", "active", "demo", crate::components::metrics_stack::legend("$store.samples.globalMetricsSample.timing")))
}

pub fn register() {
    css::inject("metrics-donut", CSS);
}
