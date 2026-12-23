use rustex1_kit::h::{lit, m, Node};
use rustex1_kit::js;
use wasm_bindgen::JsValue;

use crate::components::{fold_card, samples, session, ui_duration};
use crate::css;

pub const ICON: &str = "wrench";
pub const KIND: &str = "tool_call";

pub const CSS: &str = r#"
.tool-call-demo { width: min(560px, 100%); }
.tool-call-demo .mjs-chat.mode-sidebar { border-left: 0; }
:is(#sb, #home) .tool-status { text-transform: none; letter-spacing: 0; }
:is(#sb, #home) .tool-status.is-failed { color: #e8908c; }
:is(#sb, #home) .tool-status.is-running,
:is(#sb, #home) .tool-status.is-ok { display: none; }
:is(#sb, #home) .tool-body { display: flex; flex-direction: column; gap: 6px; }
:is(#sb, #home) .fold-subject { font-weight: 700; }
:is(#sb, #home) .fold-lv > .fold-head { min-width: 0; }
:is(#sb, #home) .fold-lv > .fold-head > .fold-label {
  flex: 0 1 auto; min-width: 0;
  overflow: hidden; white-space: nowrap; text-overflow: ellipsis;
}
:is(#sb, #home) .fold-lv.is-collapsed > .fold-head { flex: 1 1 auto; }
:is(#sb, #home) .tool-error {
  font-family: var(--mjs-sans); font-size: 13px; white-space: pre-wrap; word-break: break-word;
}
:is(#sb, #home) .fold-lv.is-partial .tool-error {
  max-height: calc(var(--lh) * 5); overflow: hidden; line-height: var(--lh);
}
:is(#sb, #home) .tool-facts {
  display: flex; flex-wrap: wrap; gap: 4px 14px;
  font-size: 11px; opacity: .85; font-variant-numeric: tabular-nums;
}
:is(#sb, #home) .tool-facts:empty { display: none; }
:is(#sb, #home) .tool-fact { display: inline-flex; gap: .3em; }
:is(#sb, #home) .tool-sec { display: flex; flex-direction: column; gap: 2px; }
:is(#sb, #home) .tool-sec + .tool-sec {
  border-top: 1px dashed color-mix(in srgb, var(--agent-accent, #a78bfa) 25%, transparent);
  padding-top: 6px;
}
:is(#sb, #home) .tool-sec-head { display: flex; align-items: baseline; gap: 6px; }
:is(#sb, #home) .tool-fn { font-size: 11px; font-weight: 700; }
:is(#sb, #home) .tool-sec-label {
  font-size: 10px; text-transform: uppercase; letter-spacing: .04em; opacity: .7;
}
"#;

const SUMMARY_CAP: usize = 400;

struct Verb {
    keys: &'static [&'static str],
    now: &'static str,
    done: &'static str,
    one: &'static str,
    many: &'static str,
    args: &'static [&'static str],
    brief: &'static str,
}

const fn verb(
    keys: &'static [&'static str],
    now: &'static str,
    done: &'static str,
    one: &'static str,
    many: &'static str,
    args: &'static [&'static str],
) -> Verb {
    Verb { keys, now, done, one, many, args, brief: "" }
}

const FILE_ARGS: &[&str] = &["path", "file", "file_path"];

const VERBS: &[Verb] = &[
    verb(&["read_file", "read", "cat", "open_file"], "reading", "read", "file", "files", FILE_ARGS),
    verb(&["write_file", "write", "create_file"], "writing", "wrote", "file", "files", FILE_ARGS),
    verb(&["edit_file", "edit", "patch", "apply_patch", "str_replace"], "editing", "edited", "file", "files", FILE_ARGS),
    verb(&["list_dir", "list_files", "ls", "glob", "find"], "listing", "listed", "directory", "directories", &["path", "pattern", "dir"]),
    verb(&["grep", "rg", "search_files"], "searching", "searched", "pattern", "patterns", &["pattern", "query"]),
    verb(&["search"], "searching", "searched", "query", "queries", &["query", "q", "pattern"]),
    Verb { brief: "screenshot", ..verb(&["browser_snapshot"], "snapshotting", "snapshotted", "", "", &[]) },
    verb(&["browser_navigate"], "navigating", "navigated", "", "", &["url"]),
    verb(&["browser_act"], "interacting", "interacted", "", "", &["action", "kind", "ref"]),
    verb(&["browser_close"], "closing", "closed", "", "", &[]),
    verb(&["browser_dialog"], "handling dialog", "handled dialog", "", "", &[]),
    verb(&["browser_fullscreen"], "toggling fullscreen", "toggled fullscreen", "", "", &[]),
    verb(&["browser_list"], "listing tabs", "listed tabs", "", "", &[]),
    verb(&["browser_narrate"], "narrating", "narrated", "", "", &["text"]),
    verb(&["browser_recording_start"], "starting recording", "started recording", "", "", &["path"]),
    verb(&["browser_recording_stop"], "stopping recording", "stopped recording", "", "", &[]),
    verb(&["browser_resize"], "resizing", "resized", "", "", &[]),
    verb(&["browser_status"], "checking status", "checked status", "", "", &[]),
    verb(&["browser_wait_for"], "waiting", "waited", "", "", &["text", "selector"]),
    verb(&["sandbox_screenshot"], "taking screenshot", "took screenshot", "", "", &[]),
    verb(&["transcript"], "transcribing", "transcribed", "", "", &["url", "video", "id"]),
    verb(&["notify_supervisor"], "notifying supervisor", "notified supervisor", "", "", &["message", "text"]),
    verb(&["stage_outcome"], "reporting stage outcome", "reported stage outcome", "", "", &[]),
    verb(&["factory_judges"], "querying judges", "queried judges", "", "", &[]),
    verb(&["judging_sessions"], "listing judging sessions", "listed judging sessions", "", "", &[]),
    verb(&["judging_session_read"], "reading judging session", "read judging session", "", "", &[]),
    verb(&["si_suggest"], "suggesting improvement", "suggested improvement", "", "", &[]),
    verb(&["vcs_pr_detach"], "detaching PR", "detached PR", "", "", &[]),
];

pub fn one_line(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ").chars().take(SUMMARY_CAP).collect()
}

fn upper(s: &str) -> String {
    let mut c = s.chars();
    match c.next() {
        Some(f) => f.to_uppercase().collect::<String>() + c.as_str(),
        None => String::new(),
    }
}

pub fn set_labels(row: &JsValue, now: &str, done: &str, subject: &str) {
    let (now, done) = (upper(now), upper(done));
    js::set_str(row, "verbNow", &now);
    js::set_str(row, "verbDone", &done);
    js::set_str(row, "subject", &one_line(subject));
}

pub fn arg_str(row: &JsValue, keys: &[&str]) -> String {
    let args = js::get(row, "args");
    if js::is_missing(&args) || args.is_null() {
        return String::new();
    }
    for key in keys {
        let v = js::get(&args, key);
        if let Some(s) = v.as_string() {
            if !s.trim().is_empty() {
                return s;
            }
        }
    }
    String::new()
}

fn short(name: &str) -> &str {
    name.rsplit("__").next().unwrap_or(name)
}

fn verb_for(name: &str) -> Option<&'static Verb> {
    let tail = short(name);
    VERBS.iter().find(|v| v.keys.contains(&tail))
}

pub fn prepare(row: &JsValue) {
    let name = js::get_str(row, "name");
    match verb_for(&name) {
        Some(v) => set_labels(row, v.now, v.done, &arg_str(row, v.args)),
        None => set_labels(row, "calling", "called", short(&name)),
    }
}

pub fn phrase(name: &str, n: usize, running: bool) -> String {
    match verb_for(name) {
        Some(v) if !v.one.is_empty() => {
            format!("{} {n} {}", if running { v.now } else { v.done }, if n == 1 { v.one } else { v.many })
        }
        Some(v) => {
            let verb = if running { v.now } else { v.done };
            if n == 1 { verb.to_string() } else { format!("{verb} {n} times") }
        }
        None => {
            let verb = if running { "calling" } else { "called" };
            if n == 1 { format!("{verb} {}", short(name)) } else { format!("{verb} {} {n} times", short(name)) }
        }
    }
}

fn is_singular_s_word(word: &str) -> bool {
    word.ends_with("ss")
        || word.ends_with("us")
        || word.ends_with("is")
        || word.ends_with("os")
        || word.ends_with("as")
        || matches!(word, "bus" | "gas" | "lens" | "plus" | "yes")
}

fn singularize_word(word: &str) -> String {
    if word.len() <= 2 || !word.ends_with('s') || is_singular_s_word(word) {
        return word.to_string();
    }
    if word.ends_with("ies") && word.len() > 3 {
        return format!("{}y", &word[..word.len() - 3]);
    }
    if (word.ends_with("ches")
        || word.ends_with("shes")
        || word.ends_with("xes")
        || word.ends_with("zes")
        || word.ends_with("sses")
        || word.ends_with("uses")
        || word.ends_with("ases"))
        && word.len() > 3
    {
        return word[..word.len() - 2].to_string();
    }
    word[..word.len() - 1].to_string()
}

fn pluralize_word(word: &str) -> String {
    if word.is_empty() {
        return String::new();
    }
    if word.ends_with('s') && !is_singular_s_word(word) {
        return word.to_string();
    }
    if word.ends_with("ch")
        || word.ends_with("sh")
        || word.ends_with('s')
        || word.ends_with('x')
        || word.ends_with('z')
    {
        return format!("{word}es");
    }
    if word.ends_with('y') && word.len() > 1 {
        let prev = word.as_bytes()[word.len() - 2];
        if !matches!(prev, b'a' | b'e' | b'i' | b'o' | b'u') {
            return format!("{}ies", &word[..word.len() - 1]);
        }
    }
    format!("{word}s")
}

fn inflect_noun(noun: &str, n: usize) -> String {
    match noun.rsplit_once(' ') {
        Some((prefix, last)) => {
            let inflected = if n == 1 {
                singularize_word(last)
            } else {
                pluralize_word(last)
            };
            format!("{prefix} {inflected}")
        }
        None => {
            if n == 1 {
                singularize_word(noun)
            } else {
                pluralize_word(noun)
            }
        }
    }
}

pub fn brief(name: &str, n: usize) -> String {
    let noun = match verb_for(name) {
        Some(v) if !v.brief.is_empty() => v.brief.to_string(),
        _ => {
            let tail = short(name);
            let tail = tail.strip_prefix("browser_").unwrap_or(tail);
            let tail = tail
                .strip_suffix("_files")
                .or_else(|| tail.strip_suffix("_file"))
                .unwrap_or(tail);
            tail.replace('_', " ")
        }
    };
    format!("{n} {}", inflect_noun(&noun, n))
}

const SIMPLE_CALL_CHARS: usize = 100;

pub fn mark_call_simple(row: &JsValue, text: &str) {
    let simple = !text.trim().is_empty() && !text.trim().contains('\n') && text.chars().count() <= SIMPLE_CALL_CHARS;
    js::set_bool(row, "callSimple", simple);
}

pub fn finish_row(row: &JsValue) {
    if js::get_bool(row, "done") {
        let view = js::get_str(row, "resultView");
        let text = if view.is_empty() { js::get_str(row, "resultText") } else { view };
        let lines: Vec<&str> = text.lines().collect();
        js::set_str(row, "resultHead", &lines.iter().take(session::PARTIAL_LINES).copied().collect::<Vec<_>>().join("\n"));
        js::set_num(row, "resultMore", lines.len().saturating_sub(session::PARTIAL_LINES) as f64);
        match js::get(row, "ms").as_f64() {
            Some(ms) => js::set_str(row, "elapsedText", &ui_duration::format_secs(ms)),
            None => js::set_str(row, "elapsedText", ""),
        }
    }
    let more = js::get(row, "resultMore").as_f64().unwrap_or(0.0);
    js::set_bool(row, "twoState", js::get_bool(row, "callSimple") && more == 0.0);
}

pub fn failed(v: &str) -> String {
    format!("({v}.done && !{v}.resultOk)")
}

pub fn status(v: &str) -> Node {
    m("span")
        .class("fold-note")
        .bind(
            "class",
            &format!(
                "('tool-status ' + ({v}.done ? ({v}.resultOk ? 'is-ok' : 'is-failed') : 'is-running'))"
            ),
        )
        .text(&format!("{v}.done ? ({v}.resultOk ? 'ok' : 'failed') : 'running'"))
}

pub fn head(v: &str, icon: &str) -> Vec<Node> {
    vec![
        m("i").bind("class", &format!("'ph ph-{icon}'")),
        m("span")
            .class("fold-label")
            .bind("class", &format!("('fold-label ' + ({v}.running ? 'shimmer' : ''))"))
            .kids(vec![
                m("span").text(&format!("(({v}.running || {}) ? {v}.verbNow : {v}.verbDone) + ' '", failed(v))),
                m("span").class("fold-subject").text(&format!("{v}.subject")),
            ]),
        status(v),
    ]
}

pub fn facts(v: &str, extras: Vec<Node>) -> Node {
    let mut kids = extras;
    kids.push(
        m("span")
            .class("tool-fact")
            .show(&format!("{v}.running || {v}.elapsedText"))
            .kids(vec![
                m("span").text(&format!("({v}.running ? 'Elapsed' : 'Took')")),
                ui_duration::live(&format!("{v}.elapsedStart"), &format!("{v}.elapsedText || ''"), true),
            ]),
    );
    m("div").class("tool-facts").kids(kids)
}

pub fn result_partial(v: &str) -> Node {
    m("div")
        .class("tool-sec tool-sec-result")
        .iff(&format!("{} === 'partial' && {v}.resultHead", fold_card::lvl(v)))
        .kids(vec![
            fold_card::pre(&format!("{v}.resultHead || ''")),
            fold_card::more(&format!("{v}.resultMore")),
        ])
}

fn prose(expr: &str) -> Node {
    m("div").class("fold-body tool-error").text(expr)
}

pub fn result(v: &str) -> Vec<Node> {
    let level = fold_card::lvl(v);
    let failed = failed(v);
    vec![
        m("div")
            .class("tool-sec tool-sec-result")
            .iff(&format!("{level} === 'partial' && {v}.resultHead && !{failed}"))
            .kids(vec![fold_card::pre(&format!("{v}.resultHead || ''")), fold_card::more(&format!("{v}.resultMore"))]),
        m("div")
            .class("tool-sec tool-sec-result")
            .iff(&format!("{level} === 'partial' && {v}.resultHead && {failed}"))
            .kids(vec![prose(&format!("{v}.resultHead || ''")), fold_card::more(&format!("{v}.resultMore"))]),
        m("div")
            .class("tool-sec tool-sec-result")
            .iff(&format!("{level} === 'expanded' && {v}.resultText && !{failed}"))
            .kids(vec![
                m("span").class("tool-sec-label").child(lit("result")),
                fold_card::pre(&format!("{v}.resultText || ''")),
            ]),
        m("div")
            .class("tool-sec tool-sec-result")
            .iff(&format!("{level} === 'expanded' && {v}.resultText && {failed}"))
            .kids(vec![
                m("span").class("tool-sec-label").child(lit("result")),
                prose(&format!("{v}.resultText || ''")),
            ]),
    ]
}

pub fn call_label(v: &str) -> Node {
    m("div").class("tool-sec-head").kids(vec![
        m("span").class("tool-sec-label").child(lit("call")),
        m("span").class("tool-fn").text(&format!("{v}.name")),
    ])
}

pub fn body_with(v: &str, call_expr: &str, extras: Vec<Node>) -> Node {
    let level = fold_card::lvl(v);
    let mut kids = vec![
        facts(v, extras),
        m("div")
            .class("tool-sec")
            .iff(&format!("{level} === 'expanded'"))
            .kids(vec![
                call_label(v),
                fold_card::pre(call_expr),
            ]),
    ];
    kids.extend(result(v));
    m("div").class("tool-body").kids(kids)
}

pub fn body(v: &str, call_expr: &str) -> Node {
    body_with(v, call_expr, Vec::new())
}

pub fn card(st: &str, v: &str, kind: &str, class: &str, icon: &str, body: Node) -> Node {
    card_with(st, v, kind, class, icon, Vec::new(), body)
}

pub fn card_with(st: &str, v: &str, kind: &str, class: &str, icon: &str, extra: Vec<Node>, body: Node) -> Node {
    let mut head = head(v, icon);
    head.extend(extra);
    fold_card::fold_lvl(st, v, class, &failed(v), head, body).iff(&format!("{v}.kind === '{kind}'"))
}

pub fn parts(st: &str, v: &str) -> Vec<Node> {
    vec![fold_card::fold_lvl(
        st,
        v,
        "fold-tool-call",
        &failed(v),
        head(v, ICON),
        body(v, &format!("{v}.args ? JSON.stringify({v}.args, null, 2) : ''")),
    )
    .iff(&format!("{v}.kind === '{KIND}'"))]
}

pub fn demo() -> Node {
    let (st, v) = (samples::EXPR, samples::row("tool_call"));
    m("div").class("tool-call-demo").child(
        m("div")
            .class("mjs-chat mode-sidebar")
            .child(session::row(st, &v, parts(st, &v))),
    )
}

pub fn register() {
    css::inject("tool-call-card", CSS);
}
