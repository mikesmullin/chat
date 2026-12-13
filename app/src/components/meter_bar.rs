use rustex1_kit::h::{m, Node};

use crate::css;

pub const CSS: &str = r#"
:is(#sb, #home) .mb { display: flex; flex-direction: column; gap: 6px; }
:is(#sb, #home) .mb-head { display: flex; align-items: baseline; gap: 10px; }
:is(#sb, #home) .mb-big { font-size: 22px; font-weight: 800; color: var(--fg); font-variant-numeric: tabular-nums; }
:is(#sb, #home) .mb-label { font-size: 11px; color: var(--gray-dim); }
:is(#sb, #home) .mb-track {
  display: flex; height: 8px; width: 100%; overflow: hidden;
  border-radius: 999px; background: var(--panel-2);
}
:is(#sb, #home) .mb-seg { height: 100%; }
:is(#sb, #home) .mb-seg.ok { background: var(--accent); }
:is(#sb, #home) .mb-seg.no { background: var(--danger, #d9534f); }
:is(#sb, #home) .mb-seg.wait { background: color-mix(in srgb, var(--gray-dim) 55%, transparent); }
:is(#sb, #home) .mb-legend { display: flex; gap: 10px; font-size: 10.5px; color: var(--gray-dim); }
:is(#sb, #home) .mb-key { display: inline-flex; align-items: center; gap: 4px; }
:is(#sb, #home) .mb-swatch { width: 8px; height: 8px; border-radius: 2px; }
:is(#sb, #home) .mb-swatch.ok { background: var(--accent); }
:is(#sb, #home) .mb-swatch.no { background: var(--danger, #d9534f); }
:is(#sb, #home) .mb-swatch.wait { background: color-mix(in srgb, var(--gray-dim) 55%, transparent); }
"#;

/// A stacked meter over three counts: `approved`, `rejected`, `review`.
pub fn parts(st: &str, field: &str) -> Vec<Node> {
    let c = format!("{st}.{field}");
    let total = format!("(({c}.approved || 0) + ({c}.rejected || 0) + ({c}.review || 0))");
    let pct = |part: &str| {
        format!(
            "(function(){{ var t = {total}; return t > 0 ? Math.round((({c}.{part} || 0) / t) * 100) : 0; }})()"
        )
    };
    vec![m("div").class("mb").kids(vec![
        m("div").class("mb-head").kids(vec![
            m("span")
                .class("mb-big")
                .text(&format!(
                    "({c}.approved || 0) + '/' + ({total}) + ' ' + {} + '%'",
                    pct("approved")
                )),
            m("span")
                .class("mb-label")
                .text(&format!("'approved of ' + ({total}) + ' suggestions'")),
        ]),
        m("div").class("mb-track").kids(vec![
            m("div")
                .class("mb-seg ok")
                .bind("style", &format!("'width:' + {} + '%'", pct("approved"))),
            m("div")
                .class("mb-seg no")
                .bind("style", &format!("'width:' + {} + '%'", pct("rejected"))),
            m("div")
                .class("mb-seg wait")
                .bind("style", &format!("'width:' + {} + '%'", pct("review"))),
        ]),
        m("div").class("mb-legend").kids(vec![
            m("span").class("mb-key").kids(vec![
                m("span").class("mb-swatch ok"),
                m("span").text(&format!("'approved ' + ({c}.approved || 0)")),
            ]),
            m("span").class("mb-key").kids(vec![
                m("span").class("mb-swatch no"),
                m("span").text(&format!("'rejected ' + ({c}.rejected || 0)")),
            ]),
            m("span").class("mb-key").kids(vec![
                m("span").class("mb-swatch wait"),
                m("span").text(&format!("'in review ' + ({c}.review || 0)")),
            ]),
        ]),
    ])]
}

pub fn demo() -> Node {
    m("div").kids(parts(crate::components::samples::EXPR, "suggestionCounts"))
}

pub fn register() {
    css::inject("meter-bar", CSS);
}
