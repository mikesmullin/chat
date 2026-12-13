use rustex1_kit::h::{lit, m, Node};

use crate::components::{form_toolbar, switch, text_input};
use crate::css;

pub const CSS: &str = r#"
:is(#sb, #home) .whf { display: flex; flex-direction: column; gap: 10px; }
:is(#sb, #home) .whf-head { display: flex; align-items: center; gap: 8px; }
:is(#sb, #home) .whf-title { flex: 1 1 auto; font-size: 13px; font-weight: 700; }
:is(#sb, #home) .whf-path { font-family: var(--mono, ui-monospace, monospace); font-size: 10.5px; color: var(--gray-dim); }
:is(#sb, #home) .whf-field { display: flex; flex-direction: column; gap: 4px; }
:is(#sb, #home) .whf-label { font-size: 11px; color: var(--gray-dim); }
:is(#sb, #home) .whf-pair { display: flex; gap: 8px; }
:is(#sb, #home) .whf-pair > .whf-field { flex: 1 1 0; min-width: 0; }
:is(#sb, #home) .whf-select {
  padding: 6px 8px; border: 1px solid var(--border); border-radius: 8px;
  background: var(--panel-2); color: var(--fg); font: inherit; font-size: 12px;
}
:is(#sb, #home) .whf-code {
  padding: 6px 8px; border-radius: 8px; background: var(--panel-2); color: var(--fg);
  font-family: var(--mono, ui-monospace, monospace); font-size: 12px;
  overflow-x: auto; white-space: nowrap; user-select: all;
}
:is(#sb, #home) .whf-error { margin: 0; font-size: 11.5px; color: var(--danger, #d9534f); }
:is(#sb, #home) .whf-note { margin: 0; font-size: 11px; color: var(--gray-dim); }
:is(#sb, #home) .whf-secret {
  display: flex; flex-direction: column; gap: 6px; padding: 10px;
  border: 1px solid color-mix(in srgb, var(--accent) 50%, var(--border)); border-radius: 10px;
  background: var(--panel-2);
}
:is(#sb, #home) .whf-row { display: flex; align-items: center; gap: 8px; }
:is(#sb, #home) .whf-row > .whf-code { flex: 1 1 auto; min-width: 0; }
:is(#sb, #home) .whf-btn {
  display: inline-flex; align-items: center; gap: 5px; align-self: flex-start;
  padding: 4px 10px; border: 1px solid var(--border); border-radius: 8px;
  background: var(--panel-2); color: var(--gray); font: inherit; font-size: 11.5px; cursor: pointer;
}
:is(#sb, #home) .whf-btn:hover { color: var(--fg); border-color: var(--accent); }
:is(#sb, #home) .whf-section {
  display: flex; flex-direction: column; gap: 6px;
  padding-top: 12px; border-top: 1px solid var(--border);
}
:is(#sb, #home) .whf-section-head {
  font-size: 11px; font-weight: 700; color: var(--gray-dim);
  text-transform: uppercase; letter-spacing: .04em;
}
:is(#sb, #home) .whf-automation {
  display: flex; align-items: center; gap: 8px; padding: 5px 8px; border-radius: 8px;
  border: 0; background: transparent; color: var(--fg); font: inherit; font-size: 12.5px;
  text-align: left; cursor: pointer;
}
:is(#sb, #home) .whf-automation:hover { background: var(--panel-2); }
:is(#sb, #home) .whf-automation-meta { font-size: 11px; color: var(--gray-dim); }
:is(#sb, #home) .whf-delivery { display: flex; gap: 10px; font-size: 11px; color: var(--gray); }
:is(#sb, #home) .whf-delivery-id { font-family: var(--mono, ui-monospace, monospace); color: var(--fg); }
.whf-demo { width: min(760px, 100%); }
"#;

fn field(label: &str, control: Node) -> Node {
    m("div").class("whf-field").kids(vec![m("div").class("whf-label").child(lit(label)), control])
}

fn secret(st: &str) -> Node {
    let w = format!("{st}.webhookSecret");
    m("div").class("whf-secret").show(&format!("{w}.secret")).kids(vec![
        m("div").class("whf-label").text(&format!("'Secret ' + {w}.secretName")),
        m("div").class("whf-row").kids(vec![
            m("code").class("whf-code").text(&format!("{w}.secret")),
            m("button")
                .class("whf-btn")
                .attr("type", "button")
                .on("click", &format!("{st}.copySecret()"))
                .kids(vec![Node::icon("copy"), m("span").text(&format!("({w}.copied ? 'Copied' : 'Copy')"))]),
            m("button")
                .class("whf-btn")
                .attr("type", "button")
                .on("click", &format!("{st}.dismissSecret()"))
                .child(lit("Done")),
        ]),
        m("p").class("whf-note").child(lit("Copy it now: it will not be shown again.")),
    ])
}

fn automations(st: &str, d: &str) -> Node {
    m("div").class("whf-section").show(&format!("{d}.original")).kids(vec![
        m("div").class("whf-section-head").child(lit("Automations it triggers")),
        m("button")
            .class("whf-automation")
            .attr("type", "button")
            .for_each(&format!("a in {st}.webhookAutomations()"))
            .key("a.name")
            .on("click", &format!("{st}.editAutomation(a.name)"))
            .kids(vec![
                Node::icon("lightning"),
                m("span").text("(a.displayName || a.name)"),
                m("span").class("whf-automation-meta").text("(a.stage ? 'stage ' + a.stage : (a.worker ? 'worker ' + a.worker : 'blueprint'))"),
            ]),
        m("p")
            .class("whf-note")
            .show(&format!("{st}.webhookAutomations().length === 0"))
            .child(lit("No automation subscribes to this webhook yet, so its deliveries are only recorded.")),
        m("button")
            .class("whf-btn")
            .attr("type", "button")
            .on("click", &format!("{st}.newAutomationForWebhook({d}.original)"))
            .kids(vec![Node::icon("plus"), m("span").child(lit("New automation on this webhook"))]),
    ])
}

fn deliveries(st: &str, d: &str) -> Node {
    m("div").class("whf-section").show(&format!("{d}.original")).kids(vec![
        m("div").class("whf-section-head").child(lit("Recent deliveries")),
        m("div")
            .class("whf-delivery")
            .for_each(&format!("x in {st}.webhookDeliveries"))
            .key("x.deliveryId")
            .kids(vec![
                m("span").class("whf-delivery-id").text("x.deliveryId"),
                m("span").text("x.status"),
                m("span").text("x.outcome"),
                m("span").show("x.runId").text("('run ' + x.runId)"),
                m("span").text("(x.bytes + ' B')"),
                Node::host("uiRelTime", &[]).bind("at", "x.createdAt"),
            ]),
        m("p")
            .class("whf-note")
            .show(&format!("{st}.webhookDeliveries.length === 0"))
            .child(lit("No deliveries yet.")),
    ])
}

pub fn panel(st: &str) -> Node {
    let d = format!("{st}.webhookDraft");
    m("div").class("whf").show(&format!("{st}.webhookFormOpen")).kids(vec![
        form_toolbar::bar(vec![
            form_toolbar::tool_save("'Save'", "webhookDraft", &format!("{st}.saveWebhook()")),
            form_toolbar::tool(
                &format!("({st}.webhookConfirmDelete === {d}.original ? 'Really delete?' : 'Delete')"),
                "trash",
                &format!("{st}.deleteWebhook({d}.original)"),
            )
            .bind(
                "class",
                &format!("({st}.webhookConfirmDelete === {d}.original ? 'ae-tool danger is-confirm' : 'ae-tool danger')"),
            )
            .show(&format!("{d}.original")),
        ]),
        m("div").class("whf-head").kids(vec![
            Node::icon("webhooks-logo"),
            m("span").class("whf-title").text(&format!("({d}.original ? 'Webhook ' + {d}.original : 'New webhook')")),
            m("span").class("whf-path").show(&format!("{d}.path")).text(&format!("{d}.path")),
        ]),
        m("p").class("whf-error").show(&format!("{st}.webhookError")).text(&format!("{st}.webhookError")),
        secret(st),
        field("name (its file under webhooks/)", text_input::input("name", &d, "ci-builds")).show(&format!("!{d}.original")),
        field("url", m("code").class("whf-code").text(&format!("{d}.url"))).show(&format!("{d}.original")),
        m("div").class("whf-pair").kids(vec![
            field(
                "auth",
                m("select")
                    .class("whf-select")
                    .bind("value", &format!("{d}.authMode"))
                    .on("change", &format!("{st}.setWebhookMode($event.target.value)"))
                    .kids(vec![
                        m("option").attr("value", "token").child(lit("token header")),
                        m("option").attr("value", "url_token").child(lit("token in URL")),
                        m("option").attr("value", "signature").child(lit("signature")),
                    ]),
            ),
            field("signature scheme", text_input::input("signatureScheme", &d, "standard-webhooks"))
                .show(&format!("{d}.authMode === 'signature'")),
            field("delivery id header (optional)", text_input::input("deliveryIdHeader", &d, "X-Delivery-Id")),
        ]),
        switch::switch(&format!("{d}.enabled"), &format!("{st}.flipWebhookEnabled()"), Some("enabled"), None),
        automations(st, &d),
        deliveries(st, &d),
    ])
}

pub fn demo() -> Node {
    m("div").class("whf-demo").child(panel(crate::components::samples::EXPR))
}

pub fn register() {
    css::inject("webhook-form", CSS);
}
