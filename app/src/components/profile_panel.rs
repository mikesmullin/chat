use rustex1_kit::h::{lit, m, Node};

use crate::components::validation_info;
use crate::css;

pub const CSS: &str = r#"
:is(#sb, #home) .profile-demo { display: flex; flex-direction: column; gap: 12px; }
:is(#sb, #home) .ae-pats { display: flex; flex-direction: column; gap: 6px; }
:is(#sb, #home) .ae-pat {
  display: flex; align-items: center; gap: 8px;
  padding: 5px 7px; border: 1px solid var(--border, var(--line));
  border-radius: 8px; background: var(--panel-2, transparent);
}
:is(#sb, #home) .ae-pat-alias {
  flex: 1 1 auto; min-width: 0; overflow: hidden; text-overflow: ellipsis;
  white-space: nowrap; color: var(--fg, var(--text)); font-size: 12px;
}
:is(#sb, #home) .ae-pat-when, :is(#sb, #home) .ae-pat-exp { font-size: 10.5px; color: var(--gray-dim); white-space: nowrap; }
:is(#sb, #home) .ae-pat-exp { min-width: 62px; text-align: right; }
:is(#sb, #home) .ae-pat-del {
  display: inline-flex; align-items: center; justify-content: center;
  width: 22px; height: 22px; padding: 0; flex: none;
  border: 0; border-radius: 6px; background: transparent;
  color: var(--gray-dim); cursor: pointer; opacity: 0;
  transition: opacity .12s ease, color .12s ease, background .12s ease;
}
:is(#sb, #home) .ae-pat:hover .ae-pat-del, :is(#sb, #home) .ae-pat-del:focus-visible { opacity: 1; }
:is(#sb, #home) .ae-pat-del:hover { color: var(--err, #ef4444); background: var(--panel, transparent); }
:is(#sb, #home) .ae-pat-empty { font-size: 11.5px; color: var(--gray-dim); }
:is(#sb, #home) .ae-pat-new {
  align-self: flex-start;
  display: inline-flex; align-items: center; gap: 5px;
  padding: 5px 10px; border: 1px solid var(--border, var(--line));
  border-radius: 8px; background: var(--panel); color: var(--fg, var(--text));
  font-size: 11.5px; cursor: pointer;
}
:is(#sb, #home) .ae-pat-new:hover { border-color: var(--accent); }
:is(#sb, #home) .ae-token-shown {
  display: flex; flex-direction: column; gap: 6px;
  padding: 8px 9px; border-radius: 8px;
  border: 1px solid color-mix(in srgb, var(--accent) 45%, transparent);
  background: color-mix(in srgb, var(--accent) 8%, transparent);
}
:is(#sb, #home) .ae-token-note { font-size: 11px; color: var(--accent); }
:is(#sb, #home) .ae-token-row { display: flex; align-items: center; gap: 6px; }
:is(#sb, #home) .ae-token-row input {
  flex: 1 1 auto; min-width: 0;
  background: var(--panel); color: var(--fg, var(--text));
  border: 1px solid var(--border, var(--line)); border-radius: 7px;
  padding: 5px 7px; font: 11.5px/1.4 var(--mono);
}
:is(#sb, #home) .ae-token-btn {
  display: inline-flex; align-items: center; justify-content: center;
  width: 26px; height: 26px; padding: 0; flex: none;
  border: 1px solid var(--border, var(--line)); border-radius: 7px;
  background: var(--panel); color: var(--gray); cursor: pointer;
}
:is(#sb, #home) .ae-token-btn:hover { color: var(--fg, var(--text)); border-color: var(--accent); }
"#;

pub fn panel() -> Node {
    m("div")
        .class("agent-editor profile-panel")
        .show("$store.ident.panelOpen")
        .init("$store.ident.loadDevices()")
        .kids(vec![
            m("div").class("agent-editor-head").kids(vec![
                Node::icon("user").class("ph ph-user"),
                m("span").class("agent-editor-title").child(lit("Profile")),
            ]),
            validation_info::error("$store.ident.error"),
            m("div").class("ae-field").kids(vec![
                m("label").class("ae-label").kids(vec![
                    m("span").child(lit("Location")),
                    m("span").class("hint").child(lit("where you are · shared with agents")),
                ]),
                m("div").class("ae-input-icon").kids(vec![
                    Node::icon("globe").class("ph ph-bold ph-globe ae-input-glyph"),
                    m("input")
                        .attr("type", "text")
                        .attr("placeholder", "City, State")
                        .model("$store.ident.location")
                        .on("input", "$store.ident.queueSave($event)"),
                ]),
            ]),
            m("div").class("ae-field").kids(vec![
                m("label").class("ae-label").kids(vec![
                    m("span").child(lit("Devices")),
                    m("span").class("hint").child(lit("most recent activity")),
                ]),
                m("div")
                    .class("ae-devices")
                    .init("$store.ident.loadDevices()")
                    .kids(vec![m("div")
                        .class("ae-device")
                        .for_each("d in $store.ident.devices")
                        .kids(vec![
                            m("i").bind(
                                "class",
                                "((d.userAgent || '').includes('Mobile') ? 'ph ph-bold ph-device-mobile ae-device-icon' : 'ph ph-bold ph-laptop ae-device-icon')",
                            ),
                            m("span").class("ae-device-fp").text("d.fingerprint"),
                            m("span").class("ae-device-ip").text("d.ip"),
                            Node::host("uiRelTime", &[])
                                .class("ae-device-when")
                                .bind("at", "new Date(d.lastSeenAt).toISOString()"),
                            m("button")
                                .class("ae-device-del")
                                .attr("type", "button")
                                .attr("title", "Force-expire this device")
                                .on("click", "$store.ident.revoke(d.id)")
                                .child(Node::icon("trash").class("ph ph-trash")),
                        ])]),
            ]),
            m("div").class("ae-field").kids(vec![
                m("label").class("ae-label").kids(vec![
                    m("span").child(lit("Personal access tokens")),
                    m("span").class("hint").child(lit("bearer credentials for scripts and MCP clients")),
                ]),
                m("div").class("ae-pats").init("$store.ident.loadPats()").kids(vec![
                    m("div").class("ae-token-shown").show("$store.ident.patToken").kids(vec![
                        m("span").class("ae-token-note")
                            .child(lit("copy it now — this is the only time it is shown")),
                        m("div").class("ae-token-row").kids(vec![
                            m("input")
                                .attr("type", "text")
                                .attr("readonly", "readonly")
                                .attr("spellcheck", "false")
                                .bind("value", "$store.ident.patToken"),
                            m("button")
                                .class("ae-token-btn")
                                .attr("type", "button")
                                .attr("title", "copy token")
                                .on("click", "$store.ident.copyPat()")
                                .child(Node::icon("copy").class("ph ph-copy")),
                            m("button")
                                .class("ae-token-btn")
                                .attr("type", "button")
                                .attr("title", "done")
                                .on("click", "$store.ident.dismissPat()")
                                .child(Node::icon("check").class("ph ph-check")),
                        ]),
                    ]),
                    m("div")
                        .class("ae-pat")
                        .for_each("p in $store.ident.pats")
                        .kids(vec![
                            m("span").class("ae-pat-alias").text("p.alias"),
                            Node::host(crate::components::reltime::NAME, &[])
                                .class("ae-pat-when")
                                .bind("at", "p.createdAt"),
                            m("span")
                                .class("ae-pat-exp")
                                .text("(p.revoked ? 'revoked' : (p.expiresAt ? 'expires ' + new Date(p.expiresAt).toLocaleDateString() : 'never'))"),
                            m("button")
                                .class("ae-pat-del")
                                .attr("type", "button")
                                .attr("title", "Revoke this token")
                                .show("!p.revoked")
                                .on("click", "$store.ident.revokePat(p.id)")
                                .child(Node::icon("trash").class("ph ph-trash")),
                        ]),
                    m("div").class("ae-pat-empty").show("$store.ident.pats.length === 0")
                        .child(lit("No tokens yet.")),
                    m("button")
                        .class("ae-pat-new")
                        .attr("type", "button")
                        .on("click", "$store.ident.newPat()")
                        .kids(vec![Node::icon("plus").class("ph ph-plus"), m("span").child(lit("New token"))]),
                ]),
            ]),
        ])
}

pub fn demo() -> Node {
    m("div")
        .class("profile-demo")
        .init("$store.ident.panelOpen = true")
        .child(panel())
}

pub fn register() {
    css::inject("profile-panel", CSS);
}
