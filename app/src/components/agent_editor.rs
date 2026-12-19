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
:is(#sb, #home) .ae-mode.is-on { color: var(--mode-accent, var(--accent)); border-color: currentColor; }
:is(#sb, #home) .ae-mode i { line-height: 18px; }
:is(#sb, #home) .ae-mode-note {
  margin: 0;
  font-size: 11px; color: var(--gray-dim); line-height: 1.5; min-height: 16px;
}

:is(#sb, #home) .ae-icon { display: flex; gap: 8px; align-items: center; }
:is(#sb, #home) .ae-ident-row { display: flex; align-items: center; gap: 8px; }
:is(#sb, #home) .ae-ident-row > input {
  flex: 1 1 auto; min-width: 0; width: auto;
}
:is(#sb, #home) .ae-field .ae-ident-row .cp-wrap { flex: 0 0 auto; }
:is(#sb, #home) .ae-field .ae-ident-row .cp-bar {
  height: 30px; padding: 0; font-size: 8px;
  display: flex; align-items: center; justify-content: center;
  overflow: hidden; white-space: nowrap;
}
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
    let mut head = vec![m("span").child(lit(label))];
    if !hint.is_empty() {
        head.push(m("span").class("hint").child(lit(hint)));
    }
    m("div").class("ae-field").kids(vec![
        m("label").class("ae-label").kids(head),
        field_input(rows, placeholder, model, None),
    ])
}

fn auto_field(label: &str, hint: &str, model: &str, placeholder: &str, max_rows: u32) -> Node {
    let mut head = vec![m("span").child(lit(label))];
    if !hint.is_empty() {
        head.push(m("span").class("hint").child(lit(hint)));
    }
    m("div").class("ae-field").kids(vec![
        m("label").class("ae-label").kids(head),
        crate::components::auto_textarea::auto_textarea(model, placeholder, max_rows),
    ])
}

fn mode(value: &str, label: &str, icon: &str, accent: &str) -> Node {
    let btn = m("button")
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
        ]);
    if accent.is_empty() {
        btn
    } else {
        btn.attr("style", &format!("--mode-accent: {accent}"))
    }
}

fn isolation_mode(value: &str, label: &str, icon: &str, accent: &str) -> Node {
    let btn = m("button")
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
        ]);
    if accent.is_empty() {
        btn
    } else {
        btn.attr("style", &format!("--mode-accent: {accent}"))
    }
}

pub fn agent_editor() -> Node {
    m("div")
        .class("agent-editor")
        .show(&format!("{ST}.open"))
        .kids(vec![
            form_toolbar::bar(vec![
                form_toolbar::tool("Previous agent", "caret-left", &format!("{ST}.prevAgent()")),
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
                form_toolbar::tool("Next agent", "caret-right", &format!("{ST}.nextAgent()")),
            ]),
            page::title_expr(
                &format!("({ST}.creating ? 'New ' + {ST}.kind.toLowerCase() : 'Edit ' + {ST}.kind.toLowerCase())"),
                &format!("({ST}.kind === 'Worker' ? 'hard-hat' : 'robot')"),
            ),
            validation_info::error(&format!("{ST}.error")),
            section(ST, "identity", "identification-badge", "Identity", vec![
            m("div").class("ae-field").kids(vec![
                m("label").class("ae-label").child(m("span").child(lit("Name"))),
                m("div")
                    .class("ae-ident-row")
                    .bind(
                        "style",
                        &format!(
                            "('--agent-accent: ' + ({ST}.draft.accentColor || '#a78bfa'))"
                        ),
                    )
                    .kids(vec![
                        color_field::bar(&format!("{ST}.draft.accentColor"), "38px"),
                        crate::components::icon_picker::icon_picker(
                            &crate::components::icon_picker::IconPicker {
                                key: "agent-icon",
                                model: &format!("{ST}.draft.icon"),
                                on_pick: &format!("{ST}.pickIcon({{}})"),
                            },
                        ),
                        m("input")
                            .attr("type", "text")
                            .attr("placeholder", "scout")
                            .model(&format!("{ST}.draft.name")),
                    ]),
            ]),
            m("div").class("ae-field").kids(vec![
                m("label").class("ae-label").child(m("span").child(lit("Description"))),
                crate::components::auto_textarea::auto_textarea(
                    &format!("{ST}.draft.description"),
                    "",
                    4,
                ),
            ]),
            ]),
            section(ST, "behavior", "mask-happy", "Behavior", vec![

            m("div").class("ae-field").kids(vec![
                m("label").class("ae-label").child(m("span").child(lit("Engagement"))),
                m("div").class("ae-modes").kids(vec![
                    mode("invoked", "Invoked", "ph-at", ""),
                    mode("relevant", "Relevant", "ph-funnel", ""),
                    mode("engaged", "Engaged", "ph-chats-circle", ""),
                ]),
                m("p")
                    .class("ae-mode-note")
                    .text(&format!("{ST}.engagementLabel({ST}.draft.engagement)")),
            ]),

            auto_field(
                "Soul",
                "",
                &format!("{ST}.draft.soul"),
                "You are Scout, a terse ops engineer.",
                4,
            ),
            auto_field(
                "Goals",
                "",
                &format!("{ST}.draft.goals"),
                "Keep deploys healthy.",
                4,
            ),
            auto_field(
                "Blackboard",
                "",
                &format!("{ST}.draft.memory"),
                "(empty)",
                4,
            ),
            ]),
            section(ST, "model", "cpu", "Model", vec![

            crate::components::model_field::field(ST),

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
                    isolation_mode("host", "Host", "ph-desktop", "var(--danger, #d9534f)"),
                    isolation_mode("sandbox", "Sandbox", "ph-shipping-container", ""),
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
                m("label").class("ae-label").child(m("span").child(lit("Tools"))),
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
