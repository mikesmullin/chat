use rustex1_kit::h::{lit, m, Node};
use wasm_bindgen::JsValue;

use crate::components::card::{self, CardOpts};
use crate::components::{samples, session, tool_call_card};
use crate::css;

pub const ICON: &str = "slack-logo";
pub const KIND: &str = "tool_slack";

pub fn prepare(row: &JsValue) {
    let text = tool_call_card::arg_str(row, &["text"]);
    tool_call_card::set_labels(row, "sending", "sent", &text);
}

pub fn phrase(n: usize, running: bool) -> String {
    format!(
        "{} {n} {}",
        if running { "sending" } else { "sent" },
        if n == 1 { "slack message" } else { "slack messages" }
    )
}

pub fn brief(n: usize) -> String {
    format!("{n} {}", if n == 1 { "speech" } else { "speeches" })
}

/// Custom tool card for the Slack speak tool (`slack__speak`): renders the
/// call as a Slack-style chat message — bot avatar, handle, app badge, and
/// the message bubble — instead of the generic JSON fold card.
pub const CSS: &str = r#"
:is(#sb, #home) .fold-slack-card.is-partial > .fold-body { max-height: none; overflow: visible; }
:is(#sb, #home) .slack-msg { display: flex; gap: 10px; padding: 10px 12px; }
:is(#sb, #home) .slack-avatar {
  flex: 0 0 36px; width: 36px; height: 36px; border-radius: 8px;
  object-fit: cover; background: transparent;
}
:is(#sb, #home) .slack-main { flex: 1 1 auto; min-width: 0; }
:is(#sb, #home) .slack-name-row {
  display: flex; align-items: baseline; gap: 8px; flex-wrap: wrap;
}
:is(#sb, #home) .slack-name { font-weight: 800; font-size: 15px; }
:is(#sb, #home) .slack-app-badge {
  font-size: 10px; border: 1px solid color-mix(in srgb, currentColor 35%, transparent);
  border-radius: 4px; padding: 0 4px; opacity: .8;
}
:is(#sb, #home) .slack-meta { font-size: 12px; opacity: .7; }
:is(#sb, #home) .slack-bubble {
  margin-top: 4px; border: 1px solid color-mix(in srgb, #36c5f0 30%, transparent);
  border-radius: 8px; padding: 8px 10px; font-size: 14px; line-height: 1.45;
  word-break: break-word;
  background: color-mix(in srgb, #36c5f0 6%, transparent);
  color: #fff;
}
:is(#sb, #home) .slack-bubble.is-empty { opacity: .6; font-style: italic; }
:is(#sb, #home) .slack-bubble > :first-child { margin-top: 0; }
:is(#sb, #home) .slack-bubble > :last-child { margin-bottom: 0; }
:is(#sb, #home) .slack-bubble p { margin: 0 0 8px; }
:is(#sb, #home) .slack-bubble ul, :is(#sb, #home) .slack-bubble ol { margin: 0 0 8px; padding-left: 20px; }
:is(#sb, #home) .slack-bubble code { background: rgba(255,255,255,.08); border-radius: 4px; padding: 0 4px; }
:is(#sb, #home) .slack-bubble pre { background: rgba(0,0,0,.3); border-radius: 6px; padding: 8px; overflow-x: auto; }
:is(#sb, #home) .slack-bubble pre code { background: none; padding: 0; }
:is(#sb, #home) .slack-foot {
  margin-top: 6px; font-size: 11px; opacity: .75;
  display: flex; gap: 12px; flex-wrap: wrap;
}
:is(#sb, #home) .slack-foot .is-failed { color: #e8908c; opacity: 1; }
"#;

/// The slack-styled card; gated to `kind === 'tool_slack'`.
pub fn parts(st: &str, v: &str) -> Vec<Node> {
    let body = m("div")
        .class("tool-body")
        .kids(vec![m("div").class("slack-msg").kids(vec![
            m("img")
                .class("slack-avatar")
                .bind(
                    "src",
                    "'/api/slack/avatar?team=' + encodeURIComponent($store.scope.team || '') + '&activity=' + encodeURIComponent($store.scope.slug || '')",
                ),
            m("div").class("slack-main").kids(vec![
                m("div").class("slack-name-row").kids(vec![
                    m("span").class("slack-name").child(lit("SCV")),
                    m("span").class("slack-app-badge").child(lit("APP")),
                    m("span")
                        .class("slack-meta")
                        .text(&format!(
                            "(function(){{const m=/posted ([0-9]+(?:\\.[0-9]+)?)/.exec({v}.resultText||''); if(!m) return ''; const s=(Date.now()/1000)-parseFloat(m[1]); if(s<0) return 'just now'; if(s<60) return Math.floor(s)+'s ago'; if(s<3600) return Math.floor(s/60)+'m ago'; if(s<86400) return Math.floor(s/3600)+'h ago'; return Math.floor(s/86400)+'d ago';}})()"
                        )),
                ]),
                m("div")
                    .class("slack-bubble")
                    .bind(
                        "class",
                        &format!(
                            "('slack-bubble' + (({v}.args && {v}.args.text) ? '' : ' is-empty'))"
                        ),
                    )
                    .inner_html(&format!(
                        "({v}.args && {v}.args.text) ? {st}.mdHtml({v}.args.text) : '(no message text)'"
                    )),
                m("div").class("slack-foot").kids(vec![
                    m("span")
                        .class("is-failed")
                        .show(&format!("{v}.done && !{v}.resultOk && {v}.resultText"))
                        .text(&format!("({v}.done && !{v}.resultOk ? {v}.resultText : '')")),
                ]),
            ]),
        ])]);

    let summary = format!("(({v}.args && {v}.args.text) ? {v}.args.text : '')");
    let head = card::head(
        ICON,
        m("span").class("fold-label").child(lit("slack message sent")),
        Some(&summary),
        vec![tool_call_card::status(v)],
    );
    let failed = format!("({v}.done && !{v}.resultOk)");

    vec![card::render(
        st,
        v,
        CardOpts {
            class: "fold-slack-card",
            default: "'expanded'",
            has_partial: true,
            failed: &failed,
            ..CardOpts::default()
        },
        head,
        body,
    )
    .iff(&format!("{v}.kind === '{KIND}'"))]
}

pub fn demo() -> Node {
    let st = samples::EXPR;
    let v = "({id:'slack-demo',kind:'tool_slack',name:'slack__speak',level:'expanded',done:true,resultOk:true,elapsedText:'0.3s',resultText:'posted 1797922908.809759 in C0D05QD3HR6',args:{channel:'C0D05QD3HR6',thread_ts:'1797921116.052439',text:'Hey team — deploying SCV to the sandbox today. Reply in this thread if you hit anything.'}})";
    m("div")
        .class("tool-call-demo")
        .child(
            m("div")
                .class("mjs-chat mode-sidebar")
                .child(session::row(st, v, parts(st, v))),
        )
}

pub fn register() {
    css::inject("slack-tool-card", CSS);
}