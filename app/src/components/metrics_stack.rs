use rustex1_kit::h::{m, Node};

use crate::css;

pub const CSS: &str = r#"
:is(#sb, #home) .ms-bar { display: flex; width: 100%; height: 14px; border-radius: 999px; overflow: hidden; background: var(--panel-2); }
:is(#sb, #home) .ms-seg { display: block; height: 100%; background: var(--c); min-width: 1px; }
:is(#sb, #home) .ms-bar .ms-seg { cursor: pointer; }
:is(#sb, #home) .ms-bar .ms-seg:hover { filter: brightness(1.25); }
:is(#sb, #home) .ms-readout {
  min-height: 14px; font-size: 11.5px; line-height: 14px; color: var(--gray-dim); font-variant-numeric: tabular-nums;
  white-space: nowrap; overflow: hidden; text-overflow: ellipsis;
}
:is(#sb, #home) .ms-mini { display: flex; width: 100%; height: 6px; border-radius: 999px; overflow: hidden; background: var(--panel-2); }
:is(#sb, #home) .ms-mini .ms-seg { cursor: pointer; }
:is(#sb, #home) .ms-mini .ms-seg:hover { filter: brightness(1.25); }
:is(#sb, #home) .ms-legend { display: grid; grid-template-columns: repeat(auto-fit, minmax(145px, 1fr)); gap: 5px 12px; }
:is(#sb, #home) .ms-key { display: flex; align-items: center; gap: 6px; min-width: 0; font-size: 11.5px; color: var(--muted); }
:is(#sb, #home) .ms-key-label { flex: 1 1 auto; min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
:is(#sb, #home) .ms-key-val { flex: 0 0 auto; color: var(--text); font-variant-numeric: tabular-nums; }
"#;

pub fn bar(st: &str, v: &str, owner: &str) -> Node {
    m("div").class("ms-bar").kids(vec![m("span")
        .bind("class", "('ms-seg mc-c' + (p.slot || 0))")
        .for_each(&format!("p in ({v}.parts || [])"))
        .key("p.key")
        .bind("style", "'width:' + ((p.frac || 0) * 100) + '%'")
        .on("pointerenter", &format!("{st}.mcHoverStack('{owner}', p.key)"))
        .on("pointerleave", &format!("{st}.mcHoverStack('{owner}', '')"))])
}

pub fn readout(st: &str, v: &str, owner: &str) -> Node {
    let expr = format!(
        "(function(){{ var parts = ({v}.parts || []); var key = (({st}.hoverStack || {{}}))['{owner}']; var p = parts.find(function(x){{ return x.key === key; }}); return p ? p.label + ' · ' + (p.tokensDisplay || '') + ' · ' + (p.pct || '') : ''; }})()"
    );
    m("span").class("ms-readout").text(&expr)
}

pub fn mini(st: &str, parts: &str, owner: &str) -> Node {
    m("div").class("ms-mini").kids(vec![m("span")
        .bind("class", "('ms-seg mc-c' + (p.slot || 0))")
        .for_each(&format!("p in ({parts} || [])"))
        .key("p.key")
        .bind("style", "'width:' + ((p.frac || 0) * 100) + '%'")
        .on("pointerenter", &format!("{st}.mcHoverStack({owner}, p.key)"))
        .on("pointerleave", &format!("{st}.mcHoverStack({owner}, '')"))])
}

pub fn mini_readout(st: &str, parts: &str, owner: &str) -> Node {
    let expr = format!(
        "(function(){{ var parts = ({parts} || []); var key = (({st}.hoverStack || {{}}))[({owner})]; var p = parts.find(function(x){{ return x.key === key; }}); return p ? p.label + ' · ' + (p.tokensDisplay || '') + ' · ' + (p.pct || '') : ''; }})()"
    );
    m("span").class("msc-readout").text(&expr)
}

pub fn legend(v: &str) -> Node {
    m("div").class("ms-legend").kids(vec![m("div")
        .class("ms-key")
        .for_each(&format!("p in ({v}.parts || {v}.segments || [])"))
        .key("p.key")
        .kids(vec![
            m("span").bind("class", "('mc-swatch mc-c' + (p.slot || 0))"),
            m("span").class("ms-key-label").text("p.label"),
            m("span").class("ms-key-val").text("(p.tokensDisplay || p.display || '') + ' · ' + (p.pct || '')"),
        ])])
}

#[allow(dead_code)]
pub fn demo() -> Node {
    m("div").class("mc-card").kids(vec![bar("$store.samples", "$store.samples.sessionMetricsSample.current", "current"), legend("$store.samples.sessionMetricsSample.current")])
}

pub fn register() {
    css::inject("metrics-stack", CSS);
}
