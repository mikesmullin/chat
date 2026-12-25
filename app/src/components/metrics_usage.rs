use rustex1_kit::h::{lit, m, Node};

use crate::css;

pub const CSS: &str = r#"
:is(#sb, #home) .mu-readout {
  min-height: 14px; font-size: 11.5px; line-height: 14px; color: var(--gray-dim); font-variant-numeric: tabular-nums;
  white-space: nowrap; overflow: hidden; text-overflow: ellipsis;
}
:is(#sb, #home) .mu-readout b { color: var(--text); font-weight: 600; }
:is(#sb, #home) .mu-bars { display: flex; align-items: flex-end; gap: 4px; height: 34px; padding-top: 0; }
:is(#sb, #home) .mu-day { flex: 1 1 0; min-width: 4px; height: 100%; display: flex; flex-direction: column; justify-content: flex-end; align-items: stretch; gap: 2px; border-radius: 3px; }
:is(#sb, #home) .mu-day:hover, :is(#sb, #home) .mu-day.is-hover { background: color-mix(in srgb, var(--text) 6%, transparent); }
:is(#sb, #home) .mu-pair { display: flex; align-items: flex-end; justify-content: center; gap: 2px; height: 100%; }
:is(#sb, #home) .mu-bar { flex: 1 1 0; max-width: 10px; border-radius: 2px 2px 0 0; min-height: 1px; }
:is(#sb, #home) .mu-tokens { background: var(--accent); }
:is(#sb, #home) .mu-cost { background: #00a888; }
:is(#sb, #home) .mu-axis { display: flex; justify-content: space-between; gap: 6px; font-size: 10px; color: var(--gray-dim); margin-top: 4px; }
:is(#sb, #home) .mu-key { display: flex; align-items: center; gap: 6px; font-size: 11px; color: var(--muted); }
"#;

pub fn readout(st: &str, v: &str) -> Node {
    let readout = format!(
        "(function(){{ var d = ({v}.days || []).find(function(x){{ return x.key === {st}.hoverDay; }}); return d ? d.label + ' · Tokens ' + d.tokensDisplay + ' · Cost ' + d.costDisplay + ' · ' + d.sessions + ' sessions' : ''; }})()"
    );
    m("span").class("mu-readout").text(&readout)
}

pub fn parts(st: &str, v: &str) -> Vec<Node> {
    vec![
        m("div").class("mu-bars").kids(vec![m("div")
            .bind("class", &format!("('mu-day' + ({st}.hoverDay === d.key ? ' is-hover' : ''))"))
            .for_each(&format!("d in ({v}.days || [])"))
            .key("d.key")
            .on("pointerenter", &format!("{st}.gmHover(d.key)"))
            .on("pointerleave", &format!("{st}.gmHover('')"))
            .kids(vec![m("div").class("mu-pair").kids(vec![
                m("span").class("mu-bar mu-tokens").bind("style", "'height:' + Math.max(2, (d.tokensFrac || 0) * 100) + '%'"),
                m("span").class("mu-bar mu-cost").bind("style", "'height:' + Math.max(2, (d.costFrac || 0) * 100) + '%'"),
            ])])]),
        m("div").class("mu-axis").kids(vec![
            m("span").text(&format!("({v}.days && {v}.days.length ? {v}.days[0].label : '')")),
            m("span").text(&format!("({v}.days && {v}.days.length ? {v}.days[{v}.days.length - 1].label : '')")),
        ]),
        m("div").class("mc-legend").kids(vec![
            m("span").class("mu-key").kids(vec![m("span").class("mc-swatch mc-c0"), m("span").child(lit("Tokens"))]),
            m("span").class("mu-key").kids(vec![m("span").class("mc-swatch mc-c1"), m("span").child(lit("Cost"))]),
        ]),
    ]
}

#[allow(dead_code)]
pub fn demo() -> Node {
    m("div").class("mc-card").kids(parts("$store.samples", "$store.samples.globalMetricsSample.usage"))
}

pub fn register() {
    css::inject("metrics-usage", CSS);
}
