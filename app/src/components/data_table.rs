use rustex1_kit::h::{m, Node};

use crate::components::{chart_panel, samples};
use crate::css;

pub const CSS: &str = r#"
:is(#sb, #home) .dtab { overflow-x: auto; }
:is(#sb, #home) .dtab-row {
  display: grid; gap: 10px; align-items: center; min-width: 560px; padding: 9px 0;
  border-top: 1px solid var(--border); font-size: 12px; color: var(--text);
}
:is(#sb, #home) .dtab-row.head { border-top: 0; padding-top: 0; font-size: 11px; color: var(--gray-dim); }
:is(#sb, #home) .dtab-cell { min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
:is(#sb, #home) .dtab-cell.dim { color: var(--muted); }
:is(#sb, #home) .dtab-cell.num { font-family: var(--mono); font-size: 11.5px; color: var(--muted); }
:is(#sb, #home) .dtab-cell.ok { color: var(--ok); text-transform: capitalize; }
:is(#sb, #home) .dtab-cell.err { color: var(--err); text-transform: capitalize; }
:is(#sb, #home) .dtab-cell.cap { color: var(--muted); text-transform: capitalize; }
"#;

pub fn card(v: &str) -> Node {
    let cols = format!("'grid-template-columns:' + {v}.cols");
    m("div").class("vp").kids(vec![
        chart_panel::head(v, Vec::new()),
        m("div").class("dtab").show(&format!("{v}.rows.length > 0")).kids(vec![
            m("div").class("dtab-row head").bind("style", &cols).kids(vec![m("span")
                .class("dtab-cell")
                .for_each(&format!("h in {v}.heads"))
                .key("h")
                .text("h")]),
            m("div")
                .class("dtab-row")
                .for_each(&format!("r in {v}.rows"))
                .key("r.key")
                .bind("style", &cols)
                .kids(vec![m("span")
                    .for_each("(c, i) in r.cells")
                    .key("i")
                    .bind("class", "'dtab-cell ' + c.tone")
                    .bind("title", "c.text")
                    .text("c.text")]),
        ]),
        m("p")
            .class("vp-empty")
            .show(&format!("{v}.rows.length === 0"))
            .text(&format!("{v}.empty")),
    ])
}

pub fn demo() -> Node {
    m("div").class("mx mx-demo").kids(vec![m("div")
        .for_each(&format!("b in {}.metricsView.blocks.filter(x => x.type === 'table')", samples::EXPR))
        .key("b.key")
        .kids(vec![card("b")])])
}

pub fn register() {
    css::inject("data-table", CSS);
}
