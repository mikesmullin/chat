use rustex1_kit::h::{lit, m, Node};

use crate::components::rail_head;
use crate::css;

pub const CSS: &str = r#"
:is(#sb, #home) .mcp-list { display: flex; flex-direction: column; gap: 1px; }
:is(#sb, #home) .mcp-row {
  display: flex; align-items: center; gap: 8px;
  width: 100%; text-align: left;
  border: 0; border-radius: 7px;
  background: transparent; color: var(--muted);
  padding: 4px 8px; font: inherit; font-size: 12px; line-height: 18px;
}
:is(#sb, #home) .mcp-row:hover { background: var(--panel-2); color: var(--text); }
:is(#sb, #home) .mcp-row.is-off { opacity: .45; }
:is(#sb, #home) .mcp-row.is-enabled .mcp-name { color: var(--fg); }
:is(#sb, #home) .mcp-row > .ph {
  flex: 0 0 auto;
  color: var(--gray-dim);
  font-size: 11px; line-height: 1;
}
:is(#sb, #home) .mcp-state {
  display: inline-flex; align-items: center;
  flex: 0 0 auto;
}
:is(#sb, #home) .mcp-state .state-ball {
  margin-bottom: 0;
  background: var(--gray-dim);
}
:is(#sb, #home) .mcp-row.is-connected .mcp-state .state-ball {
  background: var(--ok);
  box-shadow: 0 0 6px color-mix(in srgb, var(--ok) 55%, transparent), 0 1px 2px rgba(0, 0, 0, .45);
}
:is(#sb, #home) .mcp-row.is-busy .mcp-state .state-ball {
  background: var(--pastel-amber);
  animation: mcp-connect-ping 1.1s cubic-bezier(0, 0, 0.2, 1) infinite;
}
/* a ring of light reaching outward — the connection is still reaching for its peer */
@keyframes mcp-connect-ping {
  0%   { box-shadow: 0 0 0 0 color-mix(in srgb, var(--pastel-amber) 60%, transparent), 0 1px 2px rgba(0, 0, 0, .45); }
  70%  { box-shadow: 0 0 0 7px transparent, 0 1px 2px rgba(0, 0, 0, .45); }
  100% { box-shadow: 0 0 0 0 transparent, 0 1px 2px rgba(0, 0, 0, .45); }
}
@media (prefers-reduced-motion: reduce) {
  :is(#sb, #home) .mcp-row.is-busy .mcp-state .state-ball { animation: none; }
}
:is(#sb, #home) .mcp-name {
  flex: 1 1 auto; min-width: 0;
  overflow: hidden; text-overflow: ellipsis; white-space: nowrap;
}
:is(#sb, #home) .mcp-enable {
  flex: 0 0 auto;
  width: 22px; height: 22px;
  display: inline-flex; align-items: center; justify-content: center;
  border: 0; border-radius: 6px;
  background: transparent; color: var(--gray-dim);
  cursor: pointer; font: inherit; line-height: 1;
  transition: color .13s, background .13s;
}
:is(#sb, #home) .mcp-enable:hover { color: var(--accent); background: var(--panel-2); }
:is(#sb, #home) .mcp-enable:disabled { opacity: .5; cursor: not-allowed; }
:is(#sb, #home) .mcp-enable .ph { font-size: 13px; line-height: 1; }
:is(#sb, #home) .mcp-row.is-enabled .mcp-enable { color: var(--ok); }
:is(#sb, #home) .mcp-toggle {
  flex: 0 0 auto;
  width: 22px; height: 22px;
  display: inline-flex; align-items: center; justify-content: center;
  border: 0; border-radius: 6px;
  background: transparent; color: var(--gray-dim);
  cursor: pointer; font: inherit; line-height: 1;
  transition: color .13s, background .13s;
}
:is(#sb, #home) .mcp-toggle:hover { color: var(--accent); background: var(--panel-2); }
:is(#sb, #home) .mcp-toggle:disabled { opacity: .5; cursor: not-allowed; }
:is(#sb, #home) .mcp-toggle .ph { font-size: 13px; line-height: 1; }
:is(#sb, #home) .mcp-spin { animation: mcp-spin 1s linear infinite; }
@keyframes mcp-spin { to { transform: rotate(360deg); } }
:is(#sb, #home) .mcp-error {
  display: flex; align-items: flex-start; gap: 6px;
  margin: 6px 8px 2px; padding: 6px 8px;
  border-radius: 7px;
  background: color-mix(in srgb, var(--err) 14%, transparent);
  color: var(--err);
  font-size: 11px; line-height: 1.45;
  overflow-wrap: anywhere;
}
:is(#sb, #home) .mcp-error > .ph { flex: 0 0 auto; margin-top: 1px; }
:is(#sb, #home) .mcp-empty { margin: 0; padding: 10px 0; color: var(--gray-dim); font-size: 11px; }
"#;

pub fn page(st: &str) -> Node {
    m("div")
        .class("mcp-menu")
        .kids(vec![
            rail_head::page("MCPs", "plugs", None, None),
            m("div")
                .class("mcp-list")
                .kids(vec![
                    m("p")
                        .class("mcp-error")
                        .show(&format!("{st}.mcpError"))
                        .kids(vec![
                            Node::icon("x-circle"),
                            m("span").text(&format!("{st}.mcpError")),
                        ]),
                    m("div")
                        .for_each(&format!("s in {st}.mcps"))
                        .key("s.name")
                        .bind(
                            "class",
                            &format!(
                                "('mcp-row' + (s.enabled ? ' is-enabled' : ' is-off') + (s.connected ? ' is-connected' : '') \
                                 + ({st}.mcpBusy === s.name ? ' is-busy' : ''))"
                            ),
                        )
                        .bind("title", "s.description || s.name")
                        .kids(vec![
                            Node::icon("plugs"),
                            m("span").class("mcp-name").text("s.name"),
                            m("button")
                                .class("mcp-enable")
                                .attr("type", "button")
                                .bind(
                                    "title",
                                    "(s.enabled ? 'Enabled for this activity — click to disable' : 'Not enabled for this activity — click to enable')",
                                )
                                .bind("aria-pressed", "(s.enabled ? 'true' : 'false')")
                                .bind("disabled", &format!("{st}.mcpBusy === s.name"))
                                .on("click", &format!("{st}.toggleMcpEnabled(s.name)"))
                                .child(m("i").bind(
                                    "class",
                                    &format!("'ph ph-' + (s.enabled ? 'check-circle' : 'circle')"),
                                )),
                            m("span")
                                .class("mcp-state")
                                .bind(
                                    "title",
                                    "(s.connected ? 'connected' : 'not connected') + ' (global)'",
                                )
                                .child(m("span").class("state-ball")),
                            m("button")
                                .class("mcp-toggle")
                                .attr("type", "button")
                                .show("s.disabled !== true")
                                .bind(
                                    "title",
                                    "(s.connected ? 'Disconnect ' : 'Reconnect ') + s.name",
                                )
                                .bind("disabled", &format!("{st}.mcpBusy === s.name"))
                                .on("click", &format!("{st}.toggleMcp(s.name)"))
                                .child(m("i").bind(
                                    "class",
                                    &format!(
                                        "'ph ph-' + ({st}.mcpBusy === s.name ? 'circle-notch mcp-spin' : (s.connected ? 'plugs-connected' : 'plug'))"
                                    ),
                                )),
                        ]),
                    m("p")
                        .class("mcp-empty")
                        .show(&format!("{st}.mcps.length === 0"))
                        .child(lit("No MCP servers configured.")),
                ]),
        ])
}

pub fn demo() -> Node {
    page(crate::components::samples::EXPR)
}

pub fn register() {
    css::inject("mcp-menu", CSS);
}