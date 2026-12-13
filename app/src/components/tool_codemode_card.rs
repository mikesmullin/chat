use rustex1_kit::h::{lit, m, Node};
use rustex1_kit::js;
use wasm_bindgen::JsValue;

use crate::components::{fold_card, samples, session, tool_call_card};
use crate::css;
use crate::helpers::{esc_html, highlight_js, highlight_json};

pub const KIND: &str = "tool_codemode";
pub const ICON: &str = "play-circle";

const DEFAULT_TIMEOUT_MS: f64 = 60_000.0;

pub const CSS: &str = r#"
.tool-codemode-demo { width: min(560px, 100%); }
.tool-codemode-demo .mjs-chat.mode-sidebar { border-left: 0; }
:is(#sb, #home) .js-k { color: #c792ea; }
:is(#sb, #home) .js-key { color: #82aaff; }
:is(#sb, #home) .js-s { color: #a5d6a7; }
:is(#sb, #home) .js-n { color: #f0b072; }
:is(#sb, #home) .js-c { color: #6e7a8a; font-style: italic; }
"#;

fn between<'a>(text: &'a str, open: &str, close: &str) -> Option<(&'a str, usize, usize)> {
    let start = text.find(open)?;
    let end = text[start..].find(close)? + start;
    Some((text[start + open.len()..end].trim_matches('\n'), start, end + close.len()))
}

fn split_result(text: &str) -> (String, String, String) {
    let mut rest = text.to_string();
    let mut console = String::new();
    let mut ret = String::new();
    if let Some((body, s, e)) = between(&rest, "<console_output>", "</console_output>") {
        console = body.to_string();
        rest.replace_range(s..e, "");
    }
    if let Some((body, s, e)) = between(&rest, "<return>", "</return>") {
        ret = body.to_string();
        rest.replace_range(s..e, "");
    }
    let other: Vec<&str> = rest
        .lines()
        .filter(|l| {
            let t = l.trim();
            t != "Script completed" && t != "Script failed" && t != "Output:" && !t.starts_with("Wall time ")
        })
        .collect();
    let mut other = other.join("\n").trim().to_string();
    while other.contains("\n\n\n") {
        other = other.replace("\n\n\n", "\n\n");
    }
    (console, ret, other)
}

pub fn prepare(row: &JsValue) {
    let code = tool_call_card::arg_str(row, &["code", "script"]);
    tool_call_card::set_labels(row, "running", "ran", &code);
    js::set_str(row, "codeHtml", &highlight_js(&code));
    let timeout = js::get(&js::get(row, "args"), "timeout_ms").as_f64().unwrap_or(DEFAULT_TIMEOUT_MS);
    js::set_str(row, "timeoutText", &format!("Timeout {}s", timeout / 1000.0));
    if js::get_bool(row, "done") {
        if js::get_str(row, "resultText").starts_with("Script failed") {
            js::set_bool(row, "resultOk", false);
        }
        let (console, ret, other) = split_result(&js::get_str(row, "resultText"));
        js::set_str(row, "cmConsole", &console);
        js::set_str(row, "cmReturn", &highlight_json(&ret));
        js::set_str(row, "cmOther", &esc_html(&other));
        let view = [console, ret, other]
            .into_iter()
            .filter(|p| !p.is_empty())
            .collect::<Vec<_>>()
            .join("\n");
        js::set_str(row, "resultView", &view);
    }
}

pub fn phrase(n: usize, running: bool) -> String {
    format!("{} {n} {}", if running { "running" } else { "ran" }, if n == 1 { "script" } else { "scripts" })
}

pub fn brief(n: usize) -> String {
    format!("{n} {}", if n == 1 { "script" } else { "scripts" })
}

fn section(v: &str, label: &str, field: &str, html: bool) -> Node {
    let level = fold_card::lvl(v);
    m("div")
        .class("tool-sec tool-sec-result")
        .iff(&format!("{level} === 'expanded' && {v}.{field}"))
        .kids(vec![
            m("span").class("tool-sec-label").child(lit(label)),
            if html { fold_card::pre_html(&format!("{v}.{field}")) } else { fold_card::pre(&format!("{v}.{field}")) },
        ])
}

pub fn parts(st: &str, v: &str) -> Vec<Node> {
    let level = fold_card::lvl(v);
    vec![tool_call_card::card(
        st,
        v,
        KIND,
        "fold-tool-codemode",
        ICON,
        m("div").class("tool-body").kids(vec![
            tool_call_card::facts(v, vec![m("span").text(&format!("{v}.timeoutText"))]),
            m("div")
                .class("tool-sec")
                .iff(&format!("{level} === 'expanded'"))
                .kids(vec![
                    tool_call_card::call_label(v),
                    fold_card::pre_html(&format!("{v}.codeHtml")),
                ]),
            tool_call_card::result_partial(v),
            section(v, "console", "cmConsole", false),
            section(v, "return", "cmReturn", true),
            section(v, "output", "cmOther", true),
        ]),
    )]
}

pub fn demo() -> Node {
    let (st, v) = (samples::EXPR, samples::row(KIND));
    m("div").class("tool-codemode-demo").child(
        m("div")
            .class("mjs-chat mode-sidebar")
            .child(session::row(st, &v, parts(st, &v))),
    )
}

pub fn register() {
    css::inject("tool-codemode-card", CSS);
}
