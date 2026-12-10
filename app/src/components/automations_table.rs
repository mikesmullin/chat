use rustex1_kit::h::{lit, m, Node};

use crate::css;

pub const CSS: &str = r#"
:is(#sb, #home) .auto-table { display: flex; flex-direction: column; gap: 14px; }
:is(#sb, #home) .auto-section { display: flex; flex-direction: column; gap: 2px; }
:is(#sb, #home) .auto-head {
  font-size: 11px; font-weight: 700; color: var(--gray-dim);
  text-transform: uppercase; letter-spacing: .04em; padding: 0 8px 4px;
}
:is(#sb, #home) .auto-head-row {
  display: flex; align-items: center; gap: 8px; padding: 0 4px 8px;
}
:is(#sb, #home) .auto-head-title { flex: 1 1 auto; font-size: 15px; font-weight: 700; color: var(--fg); }
:is(#sb, #home) .auto-btn {
  padding: 5px 12px; border: 1px solid var(--border); border-radius: 8px;
  background: var(--panel-2); color: var(--gray); font: inherit; font-size: 12px; cursor: pointer;
}
:is(#sb, #home) .auto-btn:hover { color: var(--fg); border-color: var(--accent); }
:is(#sb, #home) .auto-btn.primary {
  color: var(--accent); border-color: color-mix(in srgb, var(--accent) 50%, transparent);
}
:is(#sb, #home) .auto-row {
  display: flex; align-items: center; gap: 10px;
  padding: 7px 8px; border-radius: 8px; font-size: 12.5px; color: var(--fg);
}
:is(#sb, #home) .auto-row:hover { background: var(--panel-2); }
:is(#sb, #home) .auto-name {
  padding: 0; border: 0; background: transparent; color: var(--fg);
  font: inherit; font-weight: 700; cursor: pointer;
  min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap;
}
:is(#sb, #home) .auto-name:hover { color: var(--accent); }
:is(#sb, #home) .auto-meta { color: var(--gray-dim); font-size: 11px; }
:is(#sb, #home) .auto-chip {
  font-size: 10.5px; padding: 1px 7px; border-radius: 999px;
  border: 1px solid var(--border); color: var(--gray); white-space: nowrap;
}
:is(#sb, #home) .auto-enabled {
  margin-left: auto; font-size: 10.5px; padding: 1px 8px; border-radius: 999px;
  border: 1px solid var(--border); color: var(--gray-dim);
  background: transparent; font: inherit; font-size: 10.5px; cursor: pointer;
}
:is(#sb, #home) .auto-enabled:hover { color: var(--fg); border-color: var(--accent); }
:is(#sb, #home) .auto-enabled.is-on {
  color: var(--accent); border-color: color-mix(in srgb, var(--accent) 50%, transparent);
}
:is(#sb, #home) .auto-empty { font-size: 12px; color: var(--gray-dim); padding: 0 8px; }
"#;

pub fn table(auto_st: &str, auto_field: &str, wh_st: &str, wh_field: &str) -> Vec<Node> {
    vec![
        m("div")
            .class("auto-head-row")
            .kids(vec![
                m("span").class("auto-head-title").child(lit("Automations")),
                m("button")
                    .class("auto-btn primary")
                    .attr("type", "button")
                    .on("click", &format!("{auto_st}.newAutomation()"))
                    .child(lit("New automation")),
            ]),
        m("div")
            .class("auto-section")
            .init(&format!("{auto_st}.loadAutomations()"))
            .kids(vec![
                m("div").class("auto-head").child(lit("Scheduled (cron)")),
                m("div")
                    .for_each(&format!("a in {auto_st}.{auto_field}"))
                    .key("a.id")
                    .kids(vec![m("div")
                        .class("auto-row")
                        .kids(vec![
                            m("button")
                                .class("auto-name")
                                .attr("type", "button")
                                .attr("title", "edit this automation")
                                .on("click", &format!("{auto_st}.editAutomation(a.id)"))
                                .text("a.name"),
                            m("span")
                                .class("auto-meta")
                                .show("a.agent")
                                .text("a.agent"),
                            m("span")
                                .class("auto-meta")
                                .show("a.cron")
                                .text("a.cron"),
                            m("span")
                                .class("auto-chip")
                                .show("a.webhook")
                                .attr("title", "webhook trigger")
                                .text("a.webhook ? ('webhook ' + a.webhook) : ''"),
                            m("span")
                                .class("auto-chip")
                                .show("a.job")
                                .attr("title", "job this automation enqueues")
                                .text("a.job ? ('job ' + a.job) : ''"),
                            m("span")
                                .class("auto-chip")
                                .show("a.stage")
                                .attr("title", "blueprint stage this automation starts at")
                                .text("a.stage ? ('stage ' + a.stage) : ''"),
                            m("button")
                                .class("auto-enabled")
                                .attr("type", "button")
                                .attr("title", "toggle enabled")
                                .on(
                                    "click",
                                    &format!(
                                        "{auto_st}.toggleAutomation(a.id, a.enabled ? 'false' : 'true')"
                                    ),
                                )
                                .bind(
                                    "class",
                                    "('auto-enabled' + (a.enabled ? ' is-on' : ''))",
                                )
                                .text("a.enabled ? 'enabled' : 'off'"),
                        ])]),
                m("p")
                    .class("auto-empty")
                    .show(&format!("{auto_st}.{auto_field}.length === 0"))
                    .child(lit("No scheduled automations yet.")),
            ]),
        m("div")
            .class("auto-section")
            .init(&format!("{wh_st}.loadWebhooks()"))
            .kids(vec![
                m("div").class("auto-head").child(lit("Webhooks (events)")),
                m("div")
                    .for_each(&format!("w in {wh_st}.{wh_field}"))
                    .key("w.id")
                    .kids(vec![m("div")
                        .class("auto-row")
                        .kids(vec![
                            m("span").class("auto-name").text("w.name"),
                            m("span")
                                .class("auto-meta")
                                .show("w.authMode")
                                .text("w.authMode"),
                            m("span")
                                .class("auto-meta")
                                .show("w.secretName")
                                .text("w.secretName"),
                            m("span")
                                .class("auto-chip")
                                .show("w.boundTo")
                                .attr("title", "automation this webhook fires")
                                .text("w.boundTo ? ('→ ' + w.boundTo) : ''"),
                            m("button")
                                .class("auto-enabled")
                                .attr("type", "button")
                                .attr("title", "toggle enabled")
                                .on(
                                    "click",
                                    &format!(
                                        "{wh_st}.toggleWebhook(w.name, w.enabled ? 'false' : 'true')"
                                    ),
                                )
                                .bind(
                                    "class",
                                    "('auto-enabled' + (w.enabled ? ' is-on' : ''))",
                                )
                                .text("w.enabled ? 'enabled' : 'off'"),
                        ])]),
                m("p")
                    .class("auto-empty")
                    .show(&format!("{wh_st}.{wh_field}.length === 0"))
                    .child(lit("No webhooks yet.")),
            ]),
    ]
}

pub fn demo() -> Node {
    m("div")
        .class("auto-table")
        .kids(table(
            "$store.samples",
            "automations",
            "$store.samples",
            "webhooksSample",
        ))
}

pub fn register() {
    css::inject("automations-table", CSS);
}