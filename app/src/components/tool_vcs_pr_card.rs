use rustex1_kit::h::{lit, m, Node};
use rustex1_kit::js;
use wasm_bindgen::JsValue;

use crate::components::{fold_card, samples, session, tool_call_card};
use crate::css;

pub const ICON: &str = "git-branch";
pub const KIND: &str = "tool_vcs_open_pr";

pub const CSS: &str = r#"
.tool-vcs-pr-demo { width: min(560px, 100%); }
.tool-vcs-pr-demo .mjs-chat.mode-sidebar { border-left: 0; }
:is(#sb, #home) .tool-kv {
  display: grid; grid-template-columns: max-content 1fr; gap: 2px 10px;
  font-size: 12px;
}
:is(#sb, #home) .tool-kv .tool-k {
  opacity: .7; text-transform: uppercase; letter-spacing: .02em; font-size: 11px;
}
:is(#sb, #home) .tool-kv .tool-v { word-break: break-word; }
:is(#sb, #home) .pr-chip {
  flex: 0 0 auto; display: inline-flex; align-items: center; gap: 4px;
  padding: 0 8px; border-radius: 999px;
  font-size: 11px; font-weight: 600; line-height: 18px; text-decoration: none;
  color: #fff; background: #166534; cursor: pointer;
}
:is(#sb, #home) .pr-chip:hover { filter: brightness(1.15); }
:is(#sb, #home) .pr-chip .ph { font-size: 12px; }
"#;

pub fn prepare(row: &JsValue) {
    let title = tool_call_card::arg_str(row, &["title"]);
    tool_call_card::set_labels(row, "opening PR", "opened PR", &title);
    let repo = tool_call_card::arg_str(row, &["repo"]);
    let number = js_sys::JSON::parse(&js::get_str(row, "resultText"))
        .ok()
        .and_then(|v| js::get(&v, "number").as_f64())
        .map(|n| n.to_string())
        .unwrap_or_default();
    js::set_str(row, "prRepo", &repo);
    js::set_str(row, "prNumber", &number);
    js::set_str(
        row,
        "prHref",
        &if number.is_empty() || repo.is_empty() { String::new() } else { crate::components::scope::pr_path(&repo, &number) },
    );
}

fn chip(v: &str) -> Node {
    m("a")
        .class("pr-chip")
        .bind("href", &format!("{v}.prHref"))
        .attr("title", "Open this pull request")
        .show(&format!("{v}.prHref"))
        .on(
            "click",
            &format!(
                "$event.stopPropagation(), (!$event.metaKey && !$event.ctrlKey && !$event.shiftKey && ($event.preventDefault(), $store.vcs.openPr({v}.prRepo, {v}.prNumber)))"
            ),
        )
        .kids(vec![
            Node::icon("git-pull-request").class("ph ph-git-pull-request"),
            m("span").text(&format!("'#' + {v}.prNumber")),
        ])
}

pub fn phrase(n: usize, running: bool) -> String {
    format!("{} {n} {}", if running { "opening" } else { "opened" }, if n == 1 { "pull request" } else { "pull requests" })
}

pub fn brief(n: usize) -> String {
    format!("{n} {}", if n == 1 { "PR" } else { "PRs" })
}

pub fn parts(st: &str, v: &str) -> Vec<Node> {
    let level = fold_card::lvl(v);
    let mut kids = vec![
        tool_call_card::facts(v, Vec::new()),
        m("div")
            .class("tool-sec")
            .iff(&format!("{level} === 'expanded'"))
            .kids(vec![
                tool_call_card::call_label(v),
                m("div").class("tool-kv").kids(vec![
                    m("span").class("tool-k").child(lit("repo")),
                    m("span").class("tool-v").text(&format!("{v}.args.repo || ''")),
                    m("span").class("tool-k").child(lit("branch")),
                    m("span").class("tool-v").text(&format!("{v}.args.sourceBranch || ''")),
                    m("span").class("tool-k").child(lit("title")),
                    m("span").class("tool-v").text(&format!("{v}.args.title || ''")),
                ]),
            ]),
    ];
    kids.extend(tool_call_card::result(v));
    vec![tool_call_card::card_with(
        st,
        v,
        KIND,
        "fold-tool-vcs-pr",
        ICON,
        vec![chip(v)],
        m("div").class("tool-body").kids(kids),
    )]
}

pub fn demo() -> Node {
    let (st, v) = (samples::EXPR, samples::row(KIND));
    m("div").class("tool-vcs-pr-demo").child(
        m("div")
            .class("mjs-chat mode-sidebar")
            .child(session::row(st, &v, parts(st, &v))),
    )
}

pub fn register() {
    css::inject("tool-vcs-pr-card", CSS);
}
