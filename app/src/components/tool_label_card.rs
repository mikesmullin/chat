use rustex1_kit::h::{lit, m, Node};
use rustex1_kit::js;
use wasm_bindgen::JsValue;

use crate::components::card::{self, CardOpts};
use crate::components::{error_card, samples, session, tool_call_card};
use crate::css;

pub const ICON: &str = "tag";
pub const KIND: &str = "tool_label";

pub const CSS: &str = r#"
:is(#sb, #home) .label-tag-line {
  display: flex;
  align-items: center;
  padding: 2px 0;
}
:is(#sb, #home) .label-tag {
  display: inline-flex;
  padding: 1px;
  background: #8a6a18;
  clip-path: polygon(0 0, calc(100% - 8px) 0, 100% 50%, calc(100% - 8px) 100%, 0 100%);
  border-radius: 2px 0 0 2px;
}
:is(#sb, #home) .label-tag-in {
  display: inline-flex;
  align-items: center;
  gap: 5px;
  padding: 2px 11px 2px 7px;
  background: #f5d76e;
  color: #3d3006;
  clip-path: polygon(0 0, calc(100% - 8px) 0, 100% 50%, calc(100% - 8px) 100%, 0 100%);
  font: 600 12px/18px var(--mono, monospace);
}
:is(#sb, #home) .label-tag-hole {
  width: 6px;
  height: 6px;
  flex: 0 0 auto;
  border-radius: 50%;
  background: #3d3006;
  opacity: .55;
}
:is(#sb, #home) .fold-tool-label:not(.is-collapsed) {
  border-left: 0;
  padding: 0;
  margin: 2px 0;
}
:is(#sb, #home) .fold-tool-label:not(.is-collapsed) > .fold-head {
  display: none;
}
.tool-label-demo { width: min(560px, 100%); }
.tool-label-demo .mjs-chat.mode-sidebar { border-left: 0; }
"#;

pub fn prepare(row: &JsValue) {
    let label = tool_call_card::arg_str(row, &["label"]);
    js::set_str(row, "labelText", &label);
}

pub fn phrase(n: usize, running: bool) -> String {
    format!(
        "{} {n} {}",
        if running { "labeling" } else { "labeled" },
        if n == 1 { "checkpoint" } else { "checkpoints" }
    )
}

pub fn brief(n: usize) -> String {
    format!("{n} {}", if n == 1 { "label" } else { "labels" })
}

pub fn parts(st: &str, v: &str) -> Vec<Node> {
    let failed = format!("({v}.done && !{v}.resultOk)");
    let label_expr = format!("{v}.labelText || ({v}.args && {v}.args.label) || ''");
    let head = card::head(
        ICON,
        m("span").class("fold-label").child(lit("Labeled")),
        Some(&label_expr),
        Vec::new(),
    );
    let body = m("div").class("label-tag-line").child(
        m("span")
            .class("label-tag")
            .bind("title", &format!("(({v}.args && {v}.args.label) || '')"))
            .child(
                m("span").class("label-tag-in").kids(vec![
                    m("span").class("label-tag-hole"),
                    m("span").class("label-tag-text").text(&label_expr),
                ]),
            ),
    );
    vec![
        card::render(
            st,
            v,
            CardOpts {
                class: "fold-tool-label",
                default: "'expanded'",
                has_partial: false,
                ..CardOpts::default()
            },
            head,
            body,
        )
        .iff(&format!("{v}.kind === '{KIND}' && !{failed}")),
        error_card::card(st, v, &format!("{v}.resultText || ''"))
            .iff(&format!("{v}.kind === '{KIND}' && {failed}")),
    ]
}

pub fn demo() -> Node {
    let (st, v) = (samples::EXPR, samples::row(KIND));
    m("div").class("tool-label-demo").child(
        m("div")
            .class("mjs-chat mode-sidebar")
            .child(session::row(st, &v, parts(st, &v))),
    )
}

pub fn register() {
    css::inject("tool-label-card", CSS);
}
