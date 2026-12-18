use rustex1_kit::h::{m, Node};

use crate::css;

pub const CSS: &str = r#"
:is(#sb, #home) .vp {
  min-width: 0; display: flex; flex-direction: column; gap: 10px; padding: 14px 16px;
  border: 1px solid var(--border); border-radius: 12px;
  background: color-mix(in srgb, var(--bg) 55%, var(--panel));
}
:is(#sb, #home) .vp-head { display: flex; align-items: flex-start; gap: 8px; flex-wrap: wrap; }
:is(#sb, #home) .vp-titles { flex: 1 1 140px; min-width: 0; display: flex; flex-direction: column; gap: 3px; }
:is(#sb, #home) .vp-title { display: flex; align-items: center; gap: 6px; font-size: 13px; font-weight: 600; color: var(--muted); }
:is(#sb, #home) .vp-sub { font-size: 11.5px; color: var(--gray-dim); }
:is(#sb, #home) .vp-help { font-size: 13px; color: var(--gray-dim); cursor: help; }
:is(#sb, #home) .tc-figure { display: flex; flex-direction: column; min-width: 0; }
:is(#sb, #home) .vp-empty { margin: 0; font-size: 12px; color: var(--gray-dim); }
"#;

pub fn title(expr: &str) -> Node {
    let help = format!("{expr}.help");
    m("span").class("vp-title").kids(vec![
        m("span").text(&format!("{expr}.title || {expr}.label")),
        m("i")
            .class("ph ph-question vp-help")
            .show(&help)
            .bind("title", &help)
            .bind("aria-label", &help),
    ])
}

pub fn head(v: &str, trailing: Vec<Node>) -> Node {
    let sub = format!("{v}.sub");
    let mut kids = vec![m("div").class("vp-titles").kids(vec![
        title(v),
        m("span").class("vp-sub").show(&sub).text(&sub),
    ])];
    kids.extend(trailing);
    m("div").class("vp-head").kids(kids)
}

pub fn register() {
    css::inject("chart-panel", CSS);
}
