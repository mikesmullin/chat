use rustex1_kit::h::{lit, m, Node};

use crate::components::dropdown::LEVELS;
use crate::css;

pub const CSS: &str = r#"
:is(#sb, #home) .ae-models { display: flex; flex-direction: column; gap: 6px; }
:is(#sb, #home) .ae-model-item { display: flex; flex-direction: column; gap: 6px; }
:is(#sb, #home) .ae-model-row { display: flex; align-items: center; gap: 4px; width: fit-content; position: relative; }
:is(#sb, #home) .ae-model-row.drop-before .ae-combo::before,
:is(#sb, #home) .ae-model-row.drop-after .ae-combo::after {
  content: ""; position: absolute; left: -1px; right: -1px; height: 2px;
  border-radius: 999px; background: var(--accent); pointer-events: none;
}
:is(#sb, #home) .ae-model-row.drop-before .ae-combo::before { top: -4px; }
:is(#sb, #home) .ae-model-row.drop-after .ae-combo::after { bottom: -4px; }
.ae-drag-ghost {
  position: fixed; left: -9999px; top: -9999px; z-index: 9999;
  pointer-events: none; box-sizing: border-box;
  padding: 7px 9px; border: 2px solid var(--accent); border-radius: 10px;
  background: color-mix(in srgb, var(--accent) 12%, var(--panel));
  color: var(--fg); font-family: var(--sans); font-size: 12px; line-height: 18px;
  white-space: nowrap; overflow: hidden; text-overflow: ellipsis;
  box-shadow: 0 8px 24px rgba(0, 0, 0, .5);
}
:is(#sb, #home) .ae-model-row.is-extra { padding-left: 30px; }
:is(#sb, #home) .ae-model-fallbacks { display: flex; flex-direction: column; gap: 6px; }
:is(#sb, #home) .ae-model-fallbacks:empty { display: none; }
:is(#sb, #home) .ae-model-row.is-fallback { padding-left: 69px; }

:is(#sb, #home) .ae-mini-btn {
  width: 26px; height: 28px; flex: 0 0 auto;
  display: inline-flex; align-items: center; justify-content: center;
  border: 0; border-radius: 6px; background: var(--panel-2); color: var(--gray-dim);
  cursor: pointer; font-size: 13px; line-height: 1;
}
:is(#sb, #home) .ae-mini-btn:hover { color: var(--fg); }
:is(#sb, #home) .ae-grab {
  display: inline-flex; align-items: center; justify-content: center;
  width: 13px; height: 26px; flex: 0 0 auto;
  padding: 0; margin: 0 -1px; color: var(--gray-dim);
  font-size: 13px; line-height: 1; cursor: grab;
}
:is(#sb, #home) .ae-grab:active { cursor: grabbing; }
:is(#sb, #home) .ae-mini-btn.ae-del:hover { color: var(--danger, #f87171); }

:is(#sb, #home) .ae-row-actions {
  display: inline-flex; align-items: center; gap: 2px;
  opacity: 0; pointer-events: none; transition: opacity .1s ease;
}
:is(#sb, #home) .ae-model-row:hover .ae-row-actions { opacity: 1; pointer-events: auto; }

:is(#sb, #home) .ae-combo {
  position: relative; flex: 0 1 auto; min-width: 0;
  width: fit-content; max-width: 100%;
  display: inline-flex; align-items: center; gap: 6px;
  background: var(--panel-2); border: 1px solid transparent; border-radius: 8px;
  padding: 7px 9px; font-size: 12px; line-height: 18px;
}
:is(#sb, #home) .ae-combo:focus-within,
:is(#sb, #home) .ae-combo.is-open { border-color: var(--gray-dim); }
:is(#sb, #home) .ae-combo .ae-combo-input {
  flex: 0 1 auto; width: var(--combo-input-w, 18ch); min-width: 0; max-width: 100%;
  border: 0; background: transparent; color: var(--fg); border-radius: 0;
  padding: 0; min-height: 0; height: 18px;
  font-family: var(--sans); font-size: 12px; line-height: 1.5;
  outline: none; text-overflow: ellipsis; overflow: hidden; white-space: nowrap;
}
:is(#sb, #home) .ae-combo .ae-combo-input:focus { border: 0; outline: none; }
:is(#sb, #home) .ae-combo-caret { flex: 0 0 auto; font-size: 11px; color: var(--gray-dim); }
:is(#sb, #home) .ae-pill {
  flex: 0 0 auto; font-size: 9px; line-height: 1.5; letter-spacing: .05em;
  text-transform: uppercase; padding: 1px 5px; border-radius: 5px;
  border: 1px solid var(--border); background: transparent; color: var(--gray-dim);
  font-family: var(--mono, monospace);
}
:is(#sb, #home) .ae-pill.ae-pill-default,
:is(#sb, #home) .ae-pill.ae-pill-spec { color: #7c7ef8; border-color: color-mix(in srgb, currentColor 50%, transparent); }
:is(#sb, #home) .ae-pill.spec-llm { color: #7c7ef8; }
:is(#sb, #home) .ae-pill.spec-jev { color: #22c55e; }
:is(#sb, #home) .ae-pill.spec-vlm { color: #f0b072; }
:is(#sb, #home) button.ae-pill { cursor: pointer; }
:is(#sb, #home) button.ae-pill:hover { color: var(--pastel-amber, #f0b072); }
:is(#sb, #home) button.ae-pill.is-on { color: var(--pastel-amber, #f0b072); border-color: currentColor; }
:is(#sb, #home) .ae-combo-menu {
  position: absolute; top: calc(100% + 4px); left: 0; right: 0; z-index: 40;
  max-height: 260px; overflow-y: auto; overflow-x: hidden;
  display: flex; flex-direction: column; gap: 0; padding: 0;
  background: var(--panel-2); border: 1px solid var(--border); border-radius: 8px;
  box-shadow: 0 10px 28px rgba(0, 0, 0, .55);
}
:is(#sb, #home) .ae-combo-opt {
  display: flex; align-items: center; width: 100%;
  padding: 9px 12px; border: 0; border-radius: 0; background: transparent;
  color: var(--muted); font: inherit; font-size: 12.5px; line-height: 1.5;
  text-align: left; cursor: pointer; white-space: nowrap;
  overflow: hidden;
}
:is(#sb, #home) .ae-combo-opt-label {
  flex: 1 1 auto; min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap;
}
:is(#sb, #home) .ae-combo-opt:hover,
:is(#sb, #home) .ae-combo-opt.is-active { background: var(--accent-glow); color: var(--fg); }

:is(#sb, #home) .ae-reasoning .dropdown-btn.ae-mini-dd {
  background: var(--panel-2); border: 1px solid transparent; border-radius: 8px;
  padding: 7px 9px; font-size: 12px; line-height: 1.5; color: var(--fg);
}
:is(#sb, #home) .ae-reasoning .dropdown-btn.ae-mini-dd:hover { border-color: var(--gray-dim); }
"#;

fn reasoning(_st: &str) -> Node {
    let selected = |v: &str| format!("$store.agents.draft.reasoning === '{v}'");
    m("div")
        .class("dropdown ae-reasoning")
        .iff("i === 0")
        .bind(
            "class",
            "($store.dropdown.open === 'agent-reasoning' ? 'open' : '')",
        )
        .on("click.outside", "$store.dropdown.closeIf('agent-reasoning')")
        .kids(vec![
            m("button")
                .class("dropdown-btn ae-mini-dd")
                .attr("type", "button")
                .on("click", "$store.dropdown.toggle('agent-reasoning')")
                .kids(vec![
                    m("span")
                        .class("dropdown-value")
                        .text("($store.agents.draft.reasoning || 'default')"),
                    m("i").class("ph ph-caret-down dropdown-caret"),
                ]),
            m("div")
                .class("dropdown-menu down")
                .show("$store.dropdown.open === 'agent-reasoning'")
                .kids(
                    LEVELS
                        .iter()
                        .map(|v| {
                            m("button")
                                .class("dropdown-item")
                                .attr("type", "button")
                                .bind("class", &format!("({} ? 'on' : '')", selected(v)))
                                .on(
                                    "click",
                                    &format!("$store.agents.pickOption('reasoning', '{v}')"),
                                )
                                .child(m("span").class("dropdown-item-label").child(lit(*v)))
                        })
                        .collect::<Vec<_>>(),
                ),
        ])
}

fn opt_row(st: &str, i_expr: &str, fi_expr: &str) -> Node {
    m("button")
        .class("ae-combo-opt")
        .attr("type", "button")
        .for_each("opt in $store.agents.comboFiltered()")
        .key("opt")
        .bind(
            "class",
            "($index === $store.agents.comboActive ? 'ae-combo-opt is-active' : 'ae-combo-opt')",
        )
        .on(
            "click",
            &format!("{st}.comboPick(opt, {i_expr}, {fi_expr})"),
        )
        .child(m("span").class("ae-combo-opt-label").text("opt"))
}

pub fn field(st: &str) -> Node {
    let models = format!("{st}.draft.models");
    let item = m("div")
        .class("ae-model-item")
        .for_each(&format!("(d, i) in {models}"))
        .key("i")
        .kids(vec![
            m("div")
                .class("ae-model-row")
                .bind(
                    "class",
                    &format!(
                        "('ae-model-row' + (i > 0 ? ' is-extra' : '') + ({st}.dragIndex >= 0 && {st}.dropTarget === i ? ({st}.dropBefore ? ' drop-before' : ' drop-after') : ''))"
                    ),
                )
                .kids(vec![
                    m("button")
                        .class("ae-mini-btn ae-add")
                        .attr("type", "button")
                        .attr("title", "Add model")
                        .show("i === 0")
                        .on("click", &format!("{st}.addDep()"))
                        .child(Node::icon("plus")),
                    m("span")
                        .class("ae-grab")
                        .attr("title", "Drag to reorder")
                        .attr("draggable", "true")
                        .show(&format!("{models}.length > 1"))
                        .on("dragstart", &format!("{st}.dragStart($event, i)"))
                        .on("dragend", &format!("{st}.dragEnd()"))
                        .child(Node::icon("dots-six-vertical")),
                    m("div")
                        .class("ae-combo")
                        .bind(
                            "style",
                            &format!("('--combo-input-w: ' + {st}.comboChars() + 'ch')"),
                        )
                        .bind(
                            "class",
                            &format!(
                                "('ae-combo' + ($store.agents.comboOpen === ('m' + i) ? ' is-open' : ''))"
                            ),
                        )
                        .on("click.outside", &format!("{st}.comboCloseIf('m' + i)"))
                        .kids(vec![
                            m("input")
                                .class("ae-combo-input")
                                .attr("type", "text")
                                .attr("spellcheck", "false")
                                .attr("autocomplete", "off")
                                .bind("value", "d.ref")
                                .on("focus", &format!("{st}.comboOpenAt(i, -1)"))
                                .on("click", &format!("{st}.comboOpenAt(i, -1)"))
                                .on("input", &format!("{st}.comboInput($event, i, -1)"))
                                .on("keydown", &format!("{st}.comboKey($event, i, -1)")),
                            m("span")
                                .class("ae-pill ae-pill-spec")
                                .bind("class", "('ae-pill ae-pill-spec spec-' + tag.toLowerCase())")
                                .bind(
                                    "title",
                                    "(tag === 'LLM' ? 'Large language model' : tag === 'JEV' ? '(Jev-like) System One decision model' : tag === 'VLM' ? 'Vision-Language model' : '')",
                                )
                                .for_each(&format!("tag in {st}.modelTags(d.ref)"))
                                .key("tag")
                                .text("tag"),
                            m("button")
                                .class("ae-pill ae-pill-opt")
                                .attr("type", "button")
                                .show("i > 0")
                                .bind(
                                    "class",
                                    "('ae-pill ae-pill-opt' + (d.optional ? ' is-on' : ''))",
                                )
                                .on("click.stop", &format!("{st}.toggleDepOptional(i)"))
                                .child(lit("OPT")),
                            m("i").class("ph ph-caret-down ae-combo-caret"),
                            m("div")
                                .class("ae-combo-menu")
                                .show(&format!("$store.agents.comboOpen === ('m' + i)"))
                                .kids(vec![opt_row(st, "i", "-1")]),
                        ]),
                    reasoning(st),
                    m("div")
                        .class("ae-row-actions")
                        .show("i > 0")
                        .kids(vec![
                            m("button")
                                .class("ae-mini-btn")
                                .attr("type", "button")
                                .attr("title", "Add fallback")
                                .on("click", &format!("{st}.addFallback(i)"))
                                .child(Node::icon("arrow-elbow-down-right")),
                            m("button")
                                .class("ae-mini-btn ae-del")
                                .attr("type", "button")
                                .attr("title", "Remove model")
                                .on("click", &format!("{st}.removeDep(i)"))
                                .child(Node::icon("trash")),
                        ]),
                ]),
            m("div").class("ae-model-fallbacks").kids(vec![m("div")
                .class("ae-model-row is-fallback")
                .for_each("(fb, fi) in d.fallbacks")
                .key("fi")
                .kids(vec![
                    m("div")
                        .class("ae-combo")
                        .bind(
                            "style",
                            &format!("('--combo-input-w: ' + {st}.comboChars() + 'ch')"),
                        )
                        .bind(
                            "class",
                            &format!(
                                "('ae-combo' + ($store.agents.comboOpen === ('f' + i + '-' + fi) ? ' is-open' : ''))"
                            ),
                        )
                        .on(
                            "click.outside",
                            &format!("{st}.comboCloseIf('f' + i + '-' + fi)"),
                        )
                        .kids(vec![
                            m("input")
                                .class("ae-combo-input")
                                .attr("type", "text")
                                .attr("spellcheck", "false")
                                .attr("autocomplete", "off")
                                .bind("value", "fb")
                                .on("focus", &format!("{st}.comboOpenAt(i, fi)"))
                                .on("click", &format!("{st}.comboOpenAt(i, fi)"))
                                .on("input", &format!("{st}.comboInput($event, i, fi)"))
                                .on("keydown", &format!("{st}.comboKey($event, i, fi)")),
                            m("i").class("ph ph-caret-down ae-combo-caret"),
                            m("div")
                                .class("ae-combo-menu")
                                .show(&format!(
                                    "$store.agents.comboOpen === ('f' + i + '-' + fi)"
                                ))
                                .kids(vec![opt_row(st, "i", "fi")]),
                        ]),
                    m("div").class("ae-row-actions").kids(vec![m("button")
                        .class("ae-mini-btn ae-del")
                        .attr("type", "button")
                        .attr("title", "Remove fallback")
                        .on("click", &format!("{st}.removeFallback(i, fi)"))
                        .child(Node::icon("trash"))]),
                ])]),
        ]);
    m("div")
        .class("ae-field")
        .kids(vec![
            m("label")
                .class("ae-label")
                .child(m("span").child(lit("Model"))),
            m("div")
                .class("ae-models")
                .on("dragover.prevent", &format!("{st}.dragOverList($event)"))
                .on("drop.prevent", &format!("{st}.dropList($event)"))
                .kids(vec![item]),
        ])
}

pub fn register() {
    css::inject("model-field", CSS);
}
