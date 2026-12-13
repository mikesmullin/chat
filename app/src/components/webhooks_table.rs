use rustex1_kit::h::{lit, m, Node};

use crate::components::switch;
use crate::css;

pub const CSS: &str = r#"
:is(#sb, #home) .wh { display: flex; flex-direction: column; gap: 4px; }
:is(#sb, #home) .wh-head { display: flex; align-items: center; gap: 8px; padding: 0 4px 6px; }
:is(#sb, #home) .wh-title { flex: 1 1 auto; font-size: 13px; font-weight: 700; color: var(--fg); }
:is(#sb, #home) .wh-btn {
  display: inline-flex; align-items: center; gap: 5px;
  padding: 4px 10px; border: 1px solid var(--border); border-radius: 8px;
  background: var(--panel-2); color: var(--gray); font: inherit; font-size: 11.5px; cursor: pointer;
}
:is(#sb, #home) .wh-btn:hover { color: var(--fg); border-color: var(--accent); }
:is(#sb, #home) .wh-btn.danger { color: var(--danger, #d9534f); }
:is(#sb, #home) .wh-btn.danger.is-confirm {
  border-color: var(--danger, #d9534f);
  background: color-mix(in srgb, var(--danger, #d9534f) 14%, var(--panel-2));
}
:is(#sb, #home) .wh-error { margin: 0 4px; font-size: 11.5px; color: var(--danger, #d9534f); }
:is(#sb, #home) .wh-row {
  display: flex; align-items: center; gap: 10px;
  padding: 7px 8px; border-radius: 8px; font-size: 12.5px; color: var(--fg); cursor: pointer;
}
:is(#sb, #home) .wh-row:hover { background: var(--panel-2); }
:is(#sb, #home) .wh-name { font-weight: 700; }
:is(#sb, #home) .wh-meta { font-size: 11px; color: var(--gray-dim); white-space: nowrap; }
:is(#sb, #home) .wh-url {
  font-family: var(--mono, ui-monospace, monospace); font-size: 11px; color: var(--gray);
  min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap;
}
:is(#sb, #home) .wh-chip {
  font-size: 10.5px; padding: 1px 7px; border-radius: 999px;
  border: 1px solid var(--border); color: var(--gray); white-space: nowrap;
}
:is(#sb, #home) .wh-tail { margin-left: auto; display: flex; align-items: center; gap: 6px; }
:is(#sb, #home) .wh-empty { margin: 0; font-size: 12px; color: var(--gray-dim); padding: 0 8px; }
.wh-demo { width: min(760px, 100%); }
"#;

fn row(st: &str) -> Node {
    m("div")
        .class("wh-row")
        .attr("title", "open webhook")
        .on("click", &format!("{st}.editWebhook(w.name)"))
        .kids(vec![
            Node::icon("webhooks-logo"),
            m("span").class("wh-name").text("w.name"),
            m("span").class("wh-meta").text("w.authMode"),
            m("span").class("wh-url").bind("title", "w.url").text("w.url"),
            m("span")
                .class("wh-chip")
                .show("w.boundTo")
                .attr("title", "automations this webhook triggers")
                .text("('→ ' + w.boundTo)"),
            m("div").class("wh-tail").on("click", "$event.stopPropagation()").kids(vec![
                m("span").class("wh-meta").text("(w.deliveries + (w.deliveries === 1 ? ' delivery' : ' deliveries'))"),
                switch::switch(
                    "w.enabled",
                    &format!("{st}.toggleWebhook(w.name, w.enabled ? 'false' : 'true')"),
                    None,
                    None,
                ),
                m("button")
                    .attr("type", "button")
                    .bind(
                        "class",
                        &format!(
                            "({st}.webhookConfirmDelete === w.name ? 'wh-btn danger is-confirm' : 'wh-btn danger')"
                        ),
                    )
                    .bind(
                        "title",
                        &format!("({st}.webhookConfirmDelete === w.name ? 'Really delete?' : 'Delete')"),
                    )
                    .on("click", &format!("{st}.deleteWebhook(w.name)"))
                    .child(Node::icon("trash")),
            ]),
        ])
}

pub fn parts(st: &str) -> Vec<Node> {
    vec![m("div").class("wh").init(&format!("{st}.loadWebhooks()")).kids(vec![
        m("div").class("wh-head").kids(vec![
            m("span").class("wh-title").child(lit("Webhooks")),
            m("button")
                .class("wh-btn")
                .attr("type", "button")
                .on("click", &format!("{st}.newWebhook()"))
                .kids(vec![Node::icon("plus"), m("span").child(lit("New webhook"))]),
        ]),
        m("p")
            .class("wh-error")
            .show(&format!("{st}.webhookError"))
            .text(&format!("{st}.webhookError")),
        row(st).for_each(&format!("w in {st}.webhooks")).key("w.name"),
        m("p")
            .class("wh-empty")
            .show(&format!("{st}.webhooks.length === 0"))
            .child(lit("No webhooks yet.")),
    ])]
}

pub fn demo() -> Node {
    m("div").class("wh-demo").kids(parts(crate::components::samples::EXPR))
}

pub fn register() {
    css::inject("webhooks-table", CSS);
}
