use rustex1_kit::h::{m, Node};

use crate::css;

pub const CSS: &str = r#"
:is(#sb, #home) .mt-tally { display: flex; flex-direction: column; gap: 6px; min-width: 0; }
:is(#sb, #home) .mt-row { display: grid; grid-template-columns: minmax(0, 1fr) auto auto; gap: 10px; align-items: center; font-size: 12px; padding: 3px 0; border-bottom: 1px solid color-mix(in srgb, var(--border) 55%, transparent); }
:is(#sb, #home) .mt-row:last-child { border-bottom: 0; }
:is(#sb, #home) .mt-name { display: inline-flex; align-items: center; gap: 6px; min-width: 0; color: var(--text); }
:is(#sb, #home) .mt-name > span { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
:is(#sb, #home) .mt-count { color: var(--muted); font-variant-numeric: tabular-nums; white-space: nowrap; }
:is(#sb, #home) .mt-last { color: var(--gray-dim); font-size: 10.5px; white-space: nowrap; }
"#;

pub fn card(st: &str, key: &str, v: &str) -> Node {
    m("div")
        .class("mc-card")
        .bind("class", &crate::components::metrics_shared::collapsed(st, key))
        .kids(vec![
        m("div").class("mc-card-head").child(m("div").class("mc-card-titles").on("click", &crate::components::metrics_shared::toggle(st, key)).kids(vec![
            m("span").class("mc-card-title").text(&format!("{v}.title")),
            m("span").class("mc-card-sub").text(&format!("{v}.sub")),
        ])),
        m("div").class("mt-tally").kids(vec![
            m("div")
                .class("mt-row")
                .for_each(&format!("r in ({v}.rows || [])"))
                .key("r.key")
                .kids(vec![
                    m("span").class("mt-name").kids(vec![
                        m("span").bind("class", "('mc-swatch mc-c' + (r.slot || 0))"),
                        m("span").bind("title", "r.label").text("r.label"),
                    ]),
                    m("span").class("mt-count").text("r.countDisplay"),
                    m("span").class("mt-last").text("r.lastDisplay"),
                ]),
            m("p").class("mc-empty").show(&format!("({v}.rows || []).length === 0")).child(rustex1_kit::h::lit("No activity in this range.")),
        ]),
    ])
}

#[allow(dead_code)]
pub fn demo() -> Node {
    card("$store.samples", "tally-demo", "$store.samples.globalMetricsSample.tallies.tools")
}

pub fn register() {
    css::inject("metrics-tally", CSS);
}
