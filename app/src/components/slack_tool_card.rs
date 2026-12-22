use rustex1_kit::h::{lit, m, Node};
use rustex1_kit::js;
use wasm_bindgen::JsValue;

use crate::components::{fold_card, samples, session, tool_call_card};
use crate::css;

pub const ICON: &str = "slack-logo";

/// Custom tool card for the Slack speak tool (`slack__speak`): renders the
/// call as a Slack-style chat message — bot avatar, handle, app badge, and
/// the message bubble — instead of the generic JSON fold card.
pub const CSS: &str = r#"
:is(#sb, #home) .slack-msg { display: flex; gap: 10px; padding: 10px 12px; }
:is(#sb, #home) .slack-avatar {
  flex: 0 0 36px; width: 36px; height: 36px; border-radius: 8px;
  background: linear-gradient(135deg, #36c5f0, #2eb67d);
  color: #fff; display: flex; align-items: center; justify-content: center;
  font-weight: 800; font-size: 12px; letter-spacing: .02em;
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
  white-space: pre-wrap; word-break: break-word;
  background: color-mix(in srgb, #36c5f0 6%, transparent);
}
:is(#sb, #home) .slack-bubble.is-empty { opacity: .6; font-style: italic; }
:is(#sb, #home) .slack-foot {
  margin-top: 6px; font-size: 11px; opacity: .75;
  display: flex; gap: 12px; flex-wrap: wrap;
}
:is(#sb, #home) .slack-foot .is-failed { color: #e8908c; opacity: 1; }
"#;

pub fn name_expr(v: &str) -> String {
    format!(
        "({v}.name === 'slack__speak' || {v}.name === 'scv__slack_speak')"
    )
}

/// The slack-styled card; gated to `kind === 'tool_call'` and the renamed
/// tool. Returns an empty vec when the row is not a slack speak call.
pub fn parts(st: &str, v: &str) -> Vec<Node> {
    let body = m("div")
        .class("tool-body")
        .kids(vec![m("div").class("slack-msg").kids(vec![
            m("div").class("slack-avatar").child(lit("SCV")),
            m("div").class("slack-main").kids(vec![
                m("div").class("slack-name-row").kids(vec![
                    m("span").class("slack-name").child(lit("SCV")),
                    m("span").class("slack-meta").child(lit("@scv_local")),
                    m("span").class("slack-app-badge").child(lit("APP")),
                    m("span")
                        .class("slack-meta")
                        .text(&format!(
                            "→ {v}.args && {v}.args.channel ? {v}.args.channel : ''"
                        )),
                    m("span")
                        .class("slack-meta")
                        .iff(&format!("{v}.args && {v}.args.thread_ts"))
                        .child(lit("· in thread")),
                ]),
                m("div")
                    .class("slack-bubble")
                    .bind(
                        "class",
                        &format!(
                            "('slack-bubble' + (({v}.args && {v}.args.text) ? '' : ' is-empty'))"
                        ),
                    )
                    .text(&format!(
                        "({v}.args && {v}.args.text) ? {v}.args.text : '(no message text)'"
                    )),
                m("div").class("slack-foot").kids(vec![
                    m("span")
                        .show(&format!("{v}.done && {v}.elapsedText"))
                        .text(&format!("({v}.done ? {v}.elapsedText : '')")),
                    m("span")
                        .show(&format!("{v}.done && {v}.resultOk && {v}.resultText"))
                        .text(&format!("({v}.done && {v}.resultOk ? {v}.resultText : '')")),
                    m("span")
                        .class("is-failed")
                        .show(&format!("{v}.done && !{v}.resultOk && {v}.resultText"))
                        .text(&format!("({v}.done && !{v}.resultOk ? {v}.resultText : '')")),
                ]),
            ]),
        ])]);

    let head = vec![
        m("i").bind("class", &format!("'ph ph-{ICON}'")),
        m("span").class("fold-label").child(lit("slack message")),
        tool_call_card::status(v),
    ];

    let ne = name_expr(v);
    vec![fold_card::fold_lvl(
        st,
        v,
        "fold-slack-card",
        &format!("({v}.done && !{v}.resultOk)"),
        head,
        body,
    )
    .iff(&format!("({v}.kind === 'tool_call' && {ne})"))]
}

pub fn demo() -> Node {
    let st = samples::EXPR;
    let v = "({id:'slack-demo',kind:'tool_call',name:'slack__speak',level:'expanded',done:true,resultOk:true,elapsedText:'0.3s',resultText:'posted 1797922908.809759 in C0D05QD3HR6',args:{channel:'C0D05QD3HR6',thread_ts:'1797921116.052439',text:'Hey team — deploying SCV to the sandbox today. Reply in this thread if you hit anything.'}})";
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