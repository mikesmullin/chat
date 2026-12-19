use rustex1_kit::h::{lit, m, Node};
use rustex1_kit::js;
use wasm_bindgen::JsValue;

use crate::css;
use crate::components::{color_field, dropdown, form_toolbar, page, tool_access, validation_info};

pub const CSS: &str = r#"
:is(#sb, #home) .agent-editor {
  display: flex; flex-direction: column; gap: 14px;
  font-size: 12px; color: var(--gray);
}
:is(#sb, #home) .agent-editor-head {
  display: flex; align-items: center; gap: 8px;
}
:is(#sb, #home) .agent-editor-title {
  flex: 1; min-width: 0; font-size: 13px; color: var(--fg);
  overflow: hidden; text-overflow: ellipsis; white-space: nowrap;
}
:is(#sb, #home) .ae-field { display: flex; flex-direction: column; gap: 5px; }
:is(#sb, #home) .ae-label {
  font-size: 11px; color: var(--gray-dim); line-height: 16px;
  display: contents;
}
:is(#sb, #home) .ae-label .hint {
  order: 1; display: block; margin-top: 2px;
  color: var(--gray-dim); opacity: .7; font-size: 10px;
}
:is(#sb, #home) .ae-field input,
:is(#sb, #home) .ae-field textarea,
:is(#sb, #home) .ae-field select {
  width: 100%; box-sizing: border-box;
  background: var(--panel-2); color: var(--fg);
  border: 1px solid transparent; border-radius: 8px;
  padding: 7px 9px; font-size: 12px; font-family: var(--sans); line-height: 1.5;
  resize: vertical;
}
:is(#sb, #home) .ae-field textarea { min-height: 64px; font-size: 12px; }
:is(#sb, #home) .ae-field input.ae-num { width: 7em; }
:is(#sb, #home) .ae-field input.ae-num::-webkit-outer-spin-button,
:is(#sb, #home) .ae-field input.ae-num::-webkit-inner-spin-button {
  -webkit-appearance: none; margin: 0;
}
:is(#sb, #home) .ae-field input.ae-num { -moz-appearance: textfield; appearance: textfield; }
:is(#sb, #home) .ae-field input:focus,
:is(#sb, #home) .ae-field textarea:focus {
  outline: none; border-color: var(--gray-dim);
}
:is(#sb, #home) .ae-field input::placeholder,
:is(#sb, #home) .ae-field textarea::placeholder { color: var(--gray-dim); }

:is(#sb, #home) .ae-field > .dropdown { display: flex; }
:is(#sb, #home) .ae-field > .dropdown > .dropdown-btn {
  width: 100%; padding: 7px 9px; background: var(--panel-2); border-radius: 8px;
}
:is(#sb, #home) .ae-field > .dropdown .dropdown-value { flex: 1; text-align: left; }

:is(#sb, #home) .ae-deps { display: flex; flex-direction: column; gap: 6px; }
:is(#sb, #home) .ae-dep {
  display: grid; grid-template-columns: minmax(0, 1.3fr) minmax(0, 1fr) auto auto auto auto;
  gap: 6px; align-items: center;
}
:is(#sb, #home) .ae-dep input {
  width: 100%; box-sizing: border-box; min-width: 0;
  background: var(--panel-2); color: var(--fg);
  border: 1px solid transparent; border-radius: 7px;
  padding: 5px 8px; font: 400 11px/1.6 var(--mono);
}
:is(#sb, #home) .ae-dep input:focus { outline: none; border-color: var(--gray-dim); }
:is(#sb, #home) .ae-dep-opt {
  border: 1px solid var(--border); border-radius: 6px;
  background: transparent; color: var(--gray-dim);
  font: 400 10px/1.6 var(--mono); text-transform: uppercase; letter-spacing: .06em;
  padding: 1px 6px; cursor: pointer;
}
:is(#sb, #home) .ae-dep-opt.is-on { color: var(--pastel-amber); border-color: currentColor; }
:is(#sb, #home) .ae-dep-move,
:is(#sb, #home) .ae-dep-del {
  border: 0; background: transparent; color: var(--gray-dim);
  padding: 2px; border-radius: 6px; cursor: pointer;
  display: inline-flex; align-items: center; justify-content: center;
  font-size: 12px; line-height: 1;
}
:is(#sb, #home) .ae-dep-move:hover { color: var(--fg); background: var(--panel-2); }
:is(#sb, #home) .ae-dep-del:hover { color: var(--danger, #d9534f); background: var(--panel-2); }
:is(#sb, #home) .ae-deps > .ae-btn { align-self: flex-start; }
:is(#sb, #home) .ae-modes { display: flex; gap: 4px; }
:is(#sb, #home) .ae-mode {
  flex: 1; display: inline-flex; align-items: center; justify-content: center; gap: 5px;
  border: 1px solid transparent; border-radius: 7px;
  background: var(--panel-2); color: var(--gray-dim);
  padding: 6px 4px; cursor: pointer; font: inherit; font-size: 11px; line-height: 18px;
}
:is(#sb, #home) .ae-mode:hover { color: var(--fg); }
:is(#sb, #home) .ae-mode.is-on { color: var(--accent); border-color: var(--accent); }
:is(#sb, #home) .ae-mode i { line-height: 18px; }
:is(#sb, #home) .ae-mode-note {
  font-size: 11px; color: var(--gray-dim); line-height: 1.5; min-height: 16px;
}

:is(#sb, #home) .ae-icon { display: flex; gap: 8px; align-items: center; }
:is(#sb, #home) .ae-icon .ae-icon-preview {
  width: 38px; height: 30px; flex: 0 0 auto;
  display: inline-flex; align-items: center; justify-content: center;
  background: var(--panel-2); border-radius: 8px;
  color: var(--agent-accent, var(--accent));
  font-size: 17px; line-height: 1;
}
:is(#sb, #home) .ae-icon input { flex: 1; font-family: var(--mono, monospace); }

:is(#sb, #home) .ae-section {
  background: var(--panel);
}
:is(#sb, #home) .ae-section-head {
  display: flex; align-items: center; gap: 8px; width: 100%;
  margin-bottom: 8px; padding: 0;
  border: 0; background: transparent;
  color: var(--fg); font: inherit; font-size: 12px; font-weight: 600; cursor: pointer;
}
:is(#sb, #home) .ae-section-head .ae-section-caret { margin-left: auto; color: var(--gray-dim); }
:is(#sb, #home) .ae-section-body {
  display: flex; flex-direction: column; gap: 14px;
}

:is(#sb, #home) .ae-btn {
  display: inline-flex; align-items: center; gap: 5px;
  border: 0; border-radius: 7px; background: var(--panel-2); color: var(--gray);
  padding: 6px 11px; cursor: pointer; font: inherit; font-size: 12px; line-height: 18px;
}
:is(#sb, #home) .ae-btn:hover { color: var(--fg); }
:is(#sb, #home) .ae-btn.primary { color: var(--accent); }
:is(#sb, #home) .ae-btn.danger,
:is(#sb, #home) .ae-btn.is-confirm { color: var(--danger, #d9534f); }
:is(#sb, #home) .ae-btn[disabled] { opacity: .5; cursor: default; }
:is(#sb, #home) .ae-input-icon { position: relative; display: flex; align-items: center; }
:is(#sb, #home) .ae-input-glyph {
  position: absolute; left: 10px; z-index: 1; pointer-events: none;
  color: #fff; font-size: 14px; line-height: 1;
}
:is(#sb, #home) .ae-input-icon input { padding-left: 32px; }
:is(#sb, #home) .ae-device-icon {
  color: #fff; font-size: 12px; line-height: 1.6; flex: 0 0 auto;
}
:is(#sb, #home) .ae-devices {
  display: flex; flex-direction: column; gap: 4px;
  padding: 8px 10px; border: 1px solid var(--line-soft, var(--line));
  border-radius: 8px; min-height: 34px;
}
:is(#sb, #home) .ae-device {
  display: flex; flex-wrap: wrap; align-items: center; gap: 6px 10px;
}
:is(#sb, #home) .ae-device-fp,
:is(#sb, #home) .ae-device-ip {
  font: 400 11px/1.6 var(--mono); color: var(--gray-dim);
  overflow-wrap: anywhere;
}
:is(#sb, #home) .ae-device-when {
  font: 400 11px/1.6 var(--mono); color: var(--gray-dim);
}
:is(#sb, #home) .ae-device-del {
  border: 0; background: transparent; color: var(--gray-dim);
  cursor: pointer; padding: 2px; border-radius: 6px; font-size: 12px;
  line-height: 1;
  opacity: 0; pointer-events: none; transition: opacity 100ms ease;
}
:is(#sb, #home) .ae-device:hover .ae-device-del,
:is(#sb, #home) .ae-bans:hover .ae-device-del,
:is(#sb, #home) .ae-device-del:focus-visible {
  opacity: 1; pointer-events: auto;
}
:is(#sb, #home) .ae-device-del:hover { color: var(--danger, #f87171); background: var(--panel-2); }
:is(#sb, #home) .ae-bans {
  display: flex; flex-wrap: wrap; gap: 6px 10px; align-items: center;
  margin-top: 6px;
}
:is(#sb, #home) .ae-bans-head { display: flex; flex-direction: column; gap: 1px; }
:is(#sb, #home) .ae-bans-title { font-size: 12px; font-weight: 700; color: var(--fg); line-height: 1.4; }
:is(#sb, #home) .ae-bans-hint { font-size: 10px; color: var(--gray-dim); opacity: .7; }
:is(#sb, #home) .ae-ban-add {
  display: flex; align-items: center; gap: 6px; margin-top: 2px;
}
:is(#sb, #home) .ae-ban-add input {
  flex: 1 1 auto; min-width: 0;
  background: var(--panel-2); color: var(--fg);
  border: 1px solid transparent; border-radius: 8px;
  padding: 6px 9px; font: 400 12px/1.5 var(--mono);
}
:is(#sb, #home) .ae-ban-add input:focus { outline: none; border-color: var(--gray-dim); }
:is(#sb, #home) .ae-ban-btn {
  flex: none; padding: 6px 12px; border: 1px solid var(--border); border-radius: 8px;
  background: var(--panel-2); color: var(--gray); font: inherit; font-size: 11.5px;
  cursor: pointer;
}
:is(#sb, #home) .ae-ban-btn:hover { color: var(--fg); border-color: var(--accent); }
:is(#sb, #home) .ae-ban-error,
:is(#sb, #home) .ae-bans-empty {
  margin: 4px 0 0; font-size: 11.5px; color: var(--gray-dim);
}
:is(#sb, #home) .ae-ban-error { color: var(--danger, #d9534f); }

"#;

const ST: &str = "$store.agents";

fn sec_field(key: &str) -> String {
    format!("sec{}", key[..1].to_uppercase() + &key[1..])
}

fn sec_key(key: &str) -> String {
    format!("chat.agentEditor.{}", sec_field(key))
}

/// Section open/closed state, persisted globally in localStorage.
pub fn section_stored(key: &str) -> bool {
    let storage = js::get(&js::global(), "localStorage");
    if js::is_missing(&storage) {
        return true;
    }
    let v = js::call(&storage, "getItem", &[JsValue::from_str(&sec_key(key))]);
    match v.as_string().as_deref() {
        Some("0") | Some("false") => false,
        _ => true,
    }
}

pub fn section_remember(key: &str, open: bool) {
    let storage = js::get(&js::global(), "localStorage");
    if js::is_missing(&storage) {
        return;
    }
    let _ = js::call(
        &storage,
        "setItem",
        &[JsValue::from_str(&sec_key(key)), JsValue::from_str(if open { "1" } else { "0" })],
    );
}

fn section(st: &str, key: &str, icon: &str, label: &str, body: Vec<Node>) -> Node {
    let field = sec_field(key);
    m("div").class("ae-section").kids(vec![
        m("button")
            .class("ae-section-head")
            .attr("type", "button")
            .on("click", &format!("{st}.toggleSection('{key}')"))
            .kids(vec![
                m("i").class(&format!("ph ph-{icon}")),
                m("span").child(lit(label)),
                m("i").bind(
                    "class",
                    &format!("('ph ae-section-caret ' + ({st}.{field} ? 'ph-caret-down' : 'ph-caret-right'))"),
                ),
            ]),
        m("div").class("ae-section-body").show(&format!("{st}.{field}")).kids(body),
    ])
}

fn field_input(rows: usize, placeholder: &str, model: &str, on_input: Option<&str>) -> Node {
    let input = if rows == 0 {
        m("input")
            .attr("type", "text")
            .attr("placeholder", placeholder)
            .model(model)
    } else {
        m("textarea")
            .attr("rows", &rows.to_string())
            .attr("placeholder", placeholder)
            .model(model)
    };
    match on_input {
        Some(expr) => input.on("input", expr),
        None => input,
    }
}

fn field(label: &str, hint: &str, model: &str, placeholder: &str, rows: usize) -> Node {
    m("div").class("ae-field").kids(vec![
        m("label").class("ae-label").kids(vec![
            m("span").child(lit(label)),
            m("span").class("hint").child(lit(hint)),
        ]),
        field_input(rows, placeholder, model, None),
    ])
}

fn mode(value: &str, label: &str, icon: &str) -> Node {
    m("button")
        .class("ae-mode")
        .attr("type", "button")
        .bind(
            "class",
            &format!("({ST}.draft.engagement === '{value}' ? 'is-on' : '')"),
        )
        .on("click", &format!("{ST}.setEngagement('{value}')"))
        .kids(vec![
            m("i").class(&format!("ph {icon}")),
            m("span").child(lit(label)),
        ])
}

fn isolation_mode(value: &str, label: &str, icon: &str) -> Node {
    m("button")
        .class("ae-mode")
        .attr("type", "button")
        .bind(
            "class",
            &format!("({ST}.draft.isolation === '{value}' ? 'is-on' : '')"),
        )
        .on("click", &format!("{ST}.setIsolation('{value}')"))
        .kids(vec![
            m("i").class(&format!("ph {icon}")),
            m("span").child(lit(label)),
        ])
}

pub fn agent_editor() -> Node {
    m("div")
        .class("agent-editor")
        .show(&format!("{ST}.open"))
        .kids(vec![
            form_toolbar::bar(vec![
                form_toolbar::tool_save(
                    &format!("({ST}.saving ? 'Saving…' : 'Save')"),
                    "agents",
                    &format!("{ST}.save()"),
                )
                .bind("disabled", &format!("{ST}.saving")),
                form_toolbar::tool_label(
                    "users-three",
                    "Share…",
                    "$store.share.open('agent', $store.agents.draft.name)",
                )
                .show(&format!("!{ST}.creating")),
                form_toolbar::tool(
                    &format!("({ST}.confirmDelete ? 'Really delete?' : 'Delete')"),
                    "trash",
                    &format!("{ST}.remove()"),
                )
                .class("ae-tool danger")
                .bind("class", &format!("({ST}.confirmDelete ? ' is-confirm' : '')"))
                .show(&format!("!{ST}.creating")),
            ]),
            page::title_expr(
                &format!("({ST}.creating ? 'New ' + {ST}.kind.toLowerCase() : 'Edit ' + {ST}.kind.toLowerCase())"),
                &format!("({ST}.kind === 'Worker' ? 'hard-hat' : 'robot')"),
            ),
            validation_info::error(&format!("{ST}.error")),
            section(ST, "identity", "identification-badge", "Identity", vec![
            m("div").class("ae-field").kids(vec![
                m("label").class("ae-label").kids(vec![
                    m("span").child(lit("Icon")),
                    m("span")
                        .class("hint")
                        .child(lit("a phosphor name; blank = robot")),
                ]),
                m("div")
                    .class("ae-icon")
                    .bind(
                        "style",
                        &format!(
                            "('--agent-accent: ' + ({ST}.draft.accentColor || '#a78bfa'))"
                        ),
                    )
                    .kids(vec![
                        m("span")
                            .class("ae-icon-preview")
                            .child(Node::icon_dyn(&format!(
                                "({ST}.draft.icon || 'robot')"
                            ))),
                        m("input")
                            .attr("type", "text")
                            .attr("spellcheck", "false")
                            .attr("placeholder", "robot")
                            .attr("title", "phosphoricons.com — the name under the glyph")
                            .model(&format!("{ST}.draft.icon")),
                    ]),
            ]),

            color_field::field("Accent colour", "how it is drawn", &format!("{ST}.draft.accentColor")),

            field("Name", "the @handle", &format!("{ST}.draft.name"), "scout", 0),
            field(
                "Description",
                "what it is for",
                &format!("{ST}.draft.description"),
                "an ops engineer who reads deploy logs",
                2,
            ),
            ]),
            section(ST, "behavior", "mask-happy", "Behavior", vec![

            m("div").class("ae-field").kids(vec![
                m("label").class("ae-label").kids(vec![
                    m("span").child(lit("Engagement")),
                    m("span").class("hint").child(lit("when it speaks")),
                ]),
                m("div").class("ae-modes").kids(vec![
                    mode("invoked", "Invoked", "ph-at"),
                    mode("relevant", "Relevant", "ph-funnel"),
                    mode("engaged", "Engaged", "ph-chats-circle"),
                ]),
                m("p")
                    .class("ae-mode-note")
                    .text(&format!("{ST}.engagementLabel({ST}.draft.engagement)")),
            ]),

            field(
                "Soul",
                "who it is",
                &format!("{ST}.draft.soul"),
                "You are Scout, a terse ops engineer.",
                5,
            ),
            field(
                "Goals",
                "what it is working toward",
                &format!("{ST}.draft.goals"),
                "Keep deploys healthy.",
                3,
            ),
            field(
                "Memory",
                "what it has learned — it may rewrite this",
                &format!("{ST}.draft.memory"),
                "(empty)",
                3,
            ),
            ]),
            section(ST, "model", "cpu", "Model", vec![

            m("div").class("ae-field").kids(vec![
                m("label").class("ae-label").child(lit("Model")),
                dropdown::agent_option("model", "cpu"),
            ]),
            m("div").class("ae-field").kids(vec![
                m("label").class("ae-label").kids(vec![
                    m("span").child(lit("Model deps")),
                    m("span")
                        .class("hint")
                        .child(lit("local:<preset> / provider:model — the turn starts every dep; fallbacks are tried in order")),
                ]),
                m("div").class("ae-deps").kids(vec![
                    m("div")
                        .class("ae-dep")
                        .for_each(&format!("(d, i) in {ST}.draft.models"))
                        .key("i")
                        .kids(vec![
                            m("input")
                                .class("ae-dep-ref")
                                .attr("type", "text")
                                .attr("list", "ae-dep-refs")
                                .attr("spellcheck", "false")
                                .attr("placeholder", "local:qwen4-35b-a3b-strata")
                                .bind("value", "d.ref")
                                .on(
                                    "change",
                                    &format!("{ST}.setDepRef($index, $event.target.value)"),
                                ),
                            m("input")
                                .class("ae-dep-fb")
                                .attr("type", "text")
                                .attr("spellcheck", "false")
                                .attr("placeholder", "fallbacks (comma-separated)")
                                .bind("value", "d.fallback")
                                .on(
                                    "change",
                                    &format!("{ST}.setDepFallback($index, $event.target.value)"),
                                ),
                            m("button")
                                .class("ae-dep-opt")
                                .attr("type", "button")
                                .attr("title", "optional — the turn continues if it fails to start")
                                .bind("class", "(d.optional ? 'ae-dep-opt is-on' : 'ae-dep-opt')")
                                .on("click", &format!("{ST}.toggleDepOptional($index)"))
                                .child(lit("opt")),
                            m("button")
                                .class("ae-dep-move")
                                .attr("type", "button")
                                .attr("title", "move up")
                                .on("click", &format!("{ST}.moveDep($index, -1)"))
                                .child(Node::icon("arrow-up")),
                            m("button")
                                .class("ae-dep-move")
                                .attr("type", "button")
                                .attr("title", "move down")
                                .on("click", &format!("{ST}.moveDep($index, 1)"))
                                .child(Node::icon("arrow-down")),
                            m("button")
                                .class("ae-dep-del")
                                .attr("type", "button")
                                .attr("title", "remove this dep")
                                .on("click", &format!("{ST}.removeDep($index)"))
                                .child(Node::icon("x")),
                        ]),
                    m("button")
                        .class("ae-btn")
                        .attr("type", "button")
                        .on("click", &format!("{ST}.addDep()"))
                        .kids(vec![Node::icon("plus"), m("span").child(lit("dep"))]),
                ]),
                m("datalist").attr("id", "ae-dep-refs").child(
                    m("option")
                        .for_each("ref in $store.live.models")
                        .bind("value", "ref"),
                ),
            ]),
            m("div").class("ae-field").kids(vec![
                m("label").class("ae-label").child(lit("Reasoning")),
                dropdown::agent_option("reasoning", "brain"),
            ]),
            m("div").class("ae-field").kids(vec![
                m("label").class("ae-label").kids(vec![
                    m("span").child(lit("Max turns")),
                    m("span")
                        .class("hint")
                        .child(lit("model round-trips per reply; blank = 5")),
                ]),
                m("input")
                    .class("ae-num")
                    .attr("type", "number")
                    .attr("min", "1")
                    .attr("max", "1000")
                    .attr("step", "1")
                    .attr("placeholder", "5")
                    .model(&format!("{ST}.draft.maxTurns")),
            ]),
            ]),
            section(ST, "tools", "wrench", "Tools", vec![

            m("div").class("ae-field").kids(vec![
                m("label").class("ae-label").child(lit("Isolation")),
                m("div").class("ae-modes").kids(vec![
                    isolation_mode("host", "Host", "ph-desktop"),
                    isolation_mode("sandbox", "Sandbox", "ph-shipping-container"),
                ]),
                m("p")
                    .class("ae-mode-note")
                    .text(&format!("{ST}.isolationLabel({ST}.draft.isolation)")),
            ]),
            m("div").class("ae-field").show(&format!("{ST}.draft.isolation === 'sandbox'")).kids(vec![
                m("label").class("ae-label").kids(vec![
                    m("span").child(lit("Sandbox")),
                    m("span").class("hint").child(lit("required; defined in .factory")),
                ]),
                dropdown::agent_sandbox(),
            ]),
            m("div").class("ae-field").kids(vec![
                m("label").class("ae-label").kids(vec![
                    m("span").child(lit("Tools")),
                    m("span")
                        .class("hint")
                        .child(lit("what it may call, and whether a call must be approved")),
                ]),
                tool_access::table(ST),
            ]),
            ]),
        ])
}

pub fn settings_panel() -> Node {
    let st = "$store.settings";
    m("div")
        .class("agent-editor settings-panel")
        .iff(&format!("{st}.open"))
        .init("$store.ident.loadPerimeter()")
        .kids(vec![
            m("div").class("agent-editor-head").kids(vec![
                Node::icon("gear").class("ph ph-gear"),
                m("span").class("agent-editor-title").child(lit("Settings")),
            ]),
            validation_info::error("$store.ident.error"),
            m("div").class("ae-field").show("$store.ident.admin").kids(vec![
                m("label").class("ae-label").kids(vec![
                    m("span").child(lit("Shields")),
                    m("span").class("hint").child(lit("up: strangers are firewalled · down: invite by name")),
                ]),
                crate::components::switch::switch(
                    "($store.ident.shields !== 'down')",
                    "$store.ident.setShields($store.ident.shields !== 'down')",
                    Some("($store.ident.shields === 'down' ? 'Down' : 'Up')"),
                    Some(m("i").bind(
                        "class",
                        "($store.ident.shields === 'down' ? 'ph ph-bold ph-shield sw-glyph' : 'ph ph-bold ph-shield-check sw-glyph')",
                    )),
                )
                .attr("title", "Toggle shields"),
            ]),
            m("div").class("ae-field").show("$store.ident.admin").kids(vec![
                m("div").class("ae-bans-head").kids(vec![
                    m("span").class("ae-bans-title").child(lit("Ban list")),
                    m("span").class("ae-bans-hint").child(lit("IPs blocked from reaching this instance")),
                ]),
                m("div").class("ae-ban-add").kids(vec![
                    m("input")
                        .attr("type", "text")
                        .attr("placeholder", "IP address")
                        .model("$store.ident.banIp"),
                    m("button")
                        .class("ae-ban-btn")
                        .attr("type", "button")
                        .on("click", "$store.ident.ban()")
                        .child(lit("Ban")),
                ]),
                m("p").class("ae-ban-error").show("$store.ident.banError").text("$store.ident.banError"),
                m("div")
                    .class("ae-bans")
                    .for_each("ip in $store.ident.bans")
                    .kids(vec![
                        m("span").class("ae-device-ip").text("ip"),
                        m("button")
                            .class("ae-device-del")
                            .attr("type", "button")
                            .attr("title", "Unban")
                            .on("click", "$store.ident.unban(ip)")
                            .child(Node::icon("trash").class("ph ph-trash")),
                    ]),
                m("p").class("ae-bans-empty").show("$store.ident.bans.length === 0").child(lit("No banned IPs.")),
            ]),
        ])
}

pub fn register() {
    css::inject("agent-editor", CSS);
}
