// journal-tail — the run's journal as a CI job log: a toolbar (search, raw log,
// wrap, step back/next between folds, fullscreen) over a dark console. Folds
// nest stage > step > entry (any entry longer than one line folds too) and start
// open. The pill on the right is the time until the next entry was emitted; on a
// stage or step it covers the whole fold. Newest entries sit at the bottom.
use std::cell::Cell;
use std::collections::HashMap;

use rustex1_kit::h::{lit, m, Node};
use rustex1_kit::mjs::{self, Def};
use rustex1_kit::{js, lifecycle};
use wasm_bindgen::JsValue;

use crate::components::{jobs, samples};
use crate::css;

const STORE: &str = "jconsole";
const EXPR: &str = "$store.jconsole";
const VIEWPORT: &str = ".run-panel .journal-viewport";

pub const CSS: &str = r#"
:is(#sb, #home) .jc {
  --jc-blue: #79b8ff;
  display: flex; flex-direction: column; min-height: 0; min-width: 0;
  border: 1px solid var(--border); border-radius: 8px; overflow: hidden;
}
:is(#sb, #home) .jc-bar {
  flex: 0 0 auto; display: flex; align-items: center; justify-content: flex-end; flex-wrap: wrap; gap: 8px;
  padding: 8px 10px; background: var(--panel-2); border-bottom: 1px solid var(--border);
}
:is(#sb, #home) .jc-bar .run-filter-chip { margin-right: auto; }
:is(#sb, #home) .jc-search { display: flex; flex: 0 1 360px; min-width: 180px; }
:is(#sb, #home) .jc-search input[type="text"] {
  flex: 1 1 auto; min-width: 0; height: 32px; padding: 0 10px;
  background: var(--bg); color: var(--text);
  border: 1px solid var(--border); border-radius: 7px 0 0 7px;
  font: 12.5px var(--sans); outline: none;
}
:is(#sb, #home) .jc-search input[type="text"]:focus { border-color: var(--accent); }
:is(#sb, #home) .jc-count { color: var(--muted); font: 11.5px var(--mono); white-space: nowrap; }
:is(#sb, #home) .jc-btn {
  flex: 0 0 auto; width: 32px; height: 32px; padding: 0;
  display: inline-flex; align-items: center; justify-content: center;
  border: 1px solid var(--border); border-radius: 7px; background: var(--panel); color: var(--muted);
  font-size: 15px; cursor: pointer;
}
:is(#sb, #home) .jc-btn:hover { color: var(--text); border-color: var(--accent); }
:is(#sb, #home) .jc-btn.on { color: var(--text); background: var(--accent-tint); border-color: var(--accent); }
:is(#sb, #home) .jc-search .jc-btn { border-left: 0; border-radius: 0 7px 7px 0; }
:is(#sb, #home) .journal-viewport {
  position: relative; max-height: max(380px, 60vh); overflow: auto; overscroll-behavior: contain;
  background: var(--bg); padding: 8px 0;
  font: 12.5px/1.6 var(--mono); color: var(--text);
}
:is(#sb, #home) .jc-line {
  display: grid; grid-template-columns: 26px 40px minmax(0, 1fr) auto;
  column-gap: 10px; align-items: stretch; padding: 0 12px 0 6px;
}
:is(#sb, #home) .jc-line:hover { background: color-mix(in srgb, var(--text) 5%, transparent); }
:is(#sb, #home) .jc-head { cursor: pointer; }
:is(#sb, #home) .jc-head.cur { background: var(--accent-tint); }
:is(#sb, #home) .jc-chev { color: var(--muted); font-size: 13px; text-align: center; line-height: 20px; }
:is(#sb, #home) .jc-num { color: var(--gray-dim); text-align: right; user-select: none; font-variant-numeric: tabular-nums; }
:is(#sb, #home) .jc-text { white-space: pre-wrap; overflow-wrap: anywhere; min-width: 0; }
:is(#sb, #home) .jc.nowrap .jc-line { grid-template-columns: 26px 40px max-content auto; width: max-content; min-width: 100%; box-sizing: border-box; }
:is(#sb, #home) .jc.nowrap .jc-text { white-space: pre; overflow-wrap: normal; }
:is(#sb, #home) .jc-cell { display: flex; min-width: 0; }
:is(#sb, #home) .jc-indent {
  flex: 0 0 auto;
  background: repeating-linear-gradient(to right, transparent 0 3px, var(--line-2) 3px 4px, transparent 4px 2ch);
}
:is(#sb, #home) .jc-text { flex: 1 1 auto; }
:is(#sb, #home) .jc-head.jc-group .jc-text { font-weight: 700; }
:is(#sb, #home) .jc-preview { color: var(--gray-dim); font-weight: 400; margin-left: 12px; }
:is(#sb, #home) .jc-dur {
  grid-column: 4; justify-self: end; align-self: center; padding: 0 9px; border-radius: 999px;
  background: var(--panel-2); color: var(--muted); font-size: 11px; line-height: 18px;
  white-space: nowrap; font-variant-numeric: tabular-nums;
}
:is(#sb, #home) .jc .t-cmd { color: var(--pastel-green, #a8e4b4); }
:is(#sb, #home) .jc .t-err { color: var(--pastel-red, #f2adab); }
:is(#sb, #home) .jc .t-out { color: var(--text); }
:is(#sb, #home) .jc .t-info { color: var(--jc-blue); }
:is(#sb, #home) .jc .t-warn { color: var(--pastel-amber, #f5d8a6); }
:is(#sb, #home) .jc .t-dim { color: var(--gray-dim); }
:is(#sb, #home) .jc .t-think { color: var(--pastel-violet, #c9bde0); font-style: italic; }
:is(#sb, #home) .jc-hit { background: color-mix(in srgb, var(--pastel-amber, #f5d8a6) 30%, transparent); border-radius: 2px; }
:is(#sb, #home) .jc-hit.cur { background: var(--pastel-amber, #f5d8a6); color: #111; }
:is(#sb, #home) .journal-empty { padding: 2px 16px; color: var(--gray-dim); }

/* Fullscreen: the console is the only thing left in the middle column. */
:is(#sb, #home) .run-panel.console-full { flex: 1 1 auto; height: 100%; min-height: 0; box-sizing: border-box; padding: 6px; gap: 0; }
:is(#sb, #home) .run-panel.console-full > :not(.run-console) { display: none !important; }
:is(#sb, #home) .run-panel.console-full .run-console { flex: 1 1 auto; min-height: 0; display: flex; flex-direction: column; }
:is(#sb, #home) .run-panel.console-full .run-card-title { display: none; }
:is(#sb, #home) .run-panel.console-full .jc { flex: 1 1 auto; }
:is(#sb, #home) .run-panel.console-full .journal-viewport { flex: 1 1 auto; max-height: none; min-height: 0; }
.journal-tail-demo { width: min(760px, 100%); }
"#;

fn button(icon: &str, title: &str, expr: &str) -> Node {
    m("button")
        .class("jc-btn")
        .attr("type", "button")
        .attr("title", title)
        .attr("aria-label", title)
        .on("click", expr)
        .child(Node::icon(icon))
}

/// Toolbar + console for the journal entries produced by the `rows` expression.
pub fn parts(rows: &str) -> Vec<Node> {
    let st = jobs::EXPR;
    let toolbar = m("div").class("jc-bar").kids(vec![
        m("button")
            .class("run-filter-chip")
            .attr("type", "button")
            .show("$store.jobs.stageFilter")
            .attr("title", "clear the stage filter (pipeline node click)")
            .on("click", &format!("{st}.clearStageFilter()"))
            .kids(vec![
                Node::icon("funnel-x"),
                m("span").text("$store.jobs.stageFilter"),
                Node::icon("x"),
            ]),
        m("span")
            .class("jc-count")
            .show(&format!("{EXPR}.query"))
            .text(&format!("{EXPR}.countText({rows})")),
        m("div").class("jc-search").kids(vec![
            m("input")
                .attr("type", "text")
                .attr("placeholder", "Search")
                .attr("aria-label", "Search job log")
                .attr("title", "Enter: next match · Shift+Enter: previous · Esc: clear")
                .bind("value", &format!("{EXPR}.query"))
                .on("input", &format!("{EXPR}.search($event.target.value, {rows})"))
                .on("keydown", &format!("{EXPR}.searchKey($event, {rows})")),
            button("magnifying-glass", "next match", &format!("{EXPR}.nextMatch(1, {rows})")),
        ]),
        button("file-arrow-down", "download raw log", &format!("{EXPR}.download({rows})")),
        button("arrow-u-down-left", "toggle line wrap", &format!("{EXPR}.toggleWrap()"))
            .bind("class", &format!("({EXPR}.wrap ? 'on' : '')")),
        m("button")
            .class("jc-btn")
            .attr("type", "button")
            .attr("aria-label", "collapse or expand all folds")
            .bind(
                "title",
                &format!("({EXPR}.anyClosed({rows}) ? 'expand all folds' : 'collapse all folds')"),
            )
            .on("click", &format!("{EXPR}.toggleAll({rows})"))
            .child(
                m("i")
                    .class("ph")
                    .bind(
                        "class",
                        &format!("({EXPR}.anyClosed({rows}) ? 'ph-arrows-out-line-vertical' : 'ph-arrows-in-line-vertical')"),
                    ),
            ),
        button("arrow-line-up", "previous fold", &format!("{EXPR}.step(-1)")),
        button("arrow-line-down", "next fold", &format!("{EXPR}.step(1)")),
        button("arrows-out-simple", "fullscreen (Esc to exit)", &format!("{EXPR}.toggleFull()"))
            .bind("class", &format!("({EXPR}.full ? 'on' : '')")),
    ]);

    let line = m("div")
        .class("jc-line")
        .for_each(&format!("l in {EXPR}.view({rows})"))
        .key("l.key")
        .bind("class", "l.rowCls")
        .bind("data-fold", "l.fold")
        .bind("title", "l.title")
        .bind("role", "(l.fold ? 'button' : 'presentation')")
        .bind("tabindex", "(l.fold ? '0' : '-1')")
        .on("click", &format!("{EXPR}.toggle(l.fold)"))
        .on("keydown", &format!("{EXPR}.headKey($event, l.fold)"))
        .kids(vec![
            m("i").class("ph jc-chev").bind("class", "l.chev"),
            m("span").class("jc-num").text("l.num"),
            m("span").class("jc-cell").kids(vec![
                m("span").class("jc-indent").bind("style", "l.indent"),
                m("span").class("jc-text").bind("class", "l.cls").kids(vec![
                    m("span").kids(vec![m("span")
                        .for_each("s in l.segs")
                        .key("s.key")
                        .bind("class", "s.cls")
                        .text("s.t")]),
                    m("span").class("jc-preview").show("l.preview").text("l.preview"),
                ]),
            ]),
            m("span").class("jc-dur").show("l.durText").text("l.durText"),
        ]);

    vec![m("div")
        .class("jc")
        .bind("class", &format!("({EXPR}.wrap ? '' : 'nowrap')"))
        .on("keydown", &format!("{EXPR}.escape($event)"))
        .kids(vec![
            toolbar,
            m("div").class("journal-viewport").kids(vec![
                m("div").class("jc-rows").child(line),
                m("div")
                    .class("journal-empty")
                    .show(&format!("{rows}.length === 0"))
                    .child(lit("no journal entries yet")),
            ]),
        ])]
}

pub fn demo() -> Node {
    let rows = format!(
        "{}.journalRows({}.journal, '2026-11-27T22:30:59.000Z')",
        jobs::EXPR,
        samples::EXPR
    );
    m("div").class("journal-tail-demo").kids(parts(&rows))
}

// ---- view model -----------------------------------------------------------

/// Split `text` around case-insensitive occurrences of `query`.
fn split_hits(text: &str, query: &str) -> Vec<(String, bool)> {
    let fold = |c: char| c.to_lowercase().next().unwrap_or(c);
    let chars: Vec<char> = text.chars().collect();
    let needle: Vec<char> = query.chars().map(fold).collect();
    let mut out: Vec<(String, bool)> = Vec::new();
    let mut plain = String::new();
    let mut i = 0;
    while i < chars.len() {
        let hit = !needle.is_empty()
            && i + needle.len() <= chars.len()
            && needle.iter().enumerate().all(|(k, n)| fold(chars[i + k]) == *n);
        if hit {
            if !plain.is_empty() {
                out.push((std::mem::take(&mut plain), false));
            }
            out.push((chars[i..i + needle.len()].iter().collect(), true));
            i += needle.len();
        } else {
            plain.push(chars[i]);
            i += 1;
        }
    }
    if !plain.is_empty() || out.is_empty() {
        out.push((plain, false));
    }
    out
}

/// Segments of one line; `seen` counts matches across the whole log.
fn segments(text: &str, query: &str, current: usize, seen: &mut usize) -> js_sys::Array {
    let out = js_sys::Array::new();
    for (i, (t, hit)) in split_hits(text, query).into_iter().enumerate() {
        let mut cls = "";
        if hit {
            cls = "jc-hit";
            if *seen == current {
                cls = "jc-hit cur";
            }
            *seen += 1;
        }
        let s = js::obj();
        js::set_num(&s, "key", i as f64);
        js::set_str(&s, "t", &t);
        js::set_str(&s, "cls", cls);
        out.push(&s);
    }
    out
}

fn entries(rows: &JsValue) -> Vec<JsValue> {
    if js_sys::Array::is_array(rows) {
        js_sys::Array::from(rows).iter().collect()
    } else {
        Vec::new()
    }
}

fn lines_of(e: &JsValue) -> Vec<(String, String, usize)> {
    let mut lines: Vec<(String, String, usize)> = entries(&js::get(e, "lines"))
        .iter()
        .map(|l| {
            (
                js::get_str(l, "text"),
                js::get_str(l, "cls"),
                js::get_num(l, "indent").max(0.0) as usize,
            )
        })
        .collect();
    if lines.is_empty() {
        lines.push((String::new(), String::new(), 0));
    }
    lines
}

/// Where one entry lands in the fold tree.
#[derive(Debug, PartialEq)]
struct Placed {
    entry: usize,
    /// Entries whose folds enclose this one, outermost first.
    parents: Vec<usize>,
    /// A stage or step: it folds its children.
    group: bool,
    /// Latest entry inside this fold (itself for a plain entry).
    last: usize,
}

/// Nest `(kind, stage)` entries as stage > step > entry, in display order.
/// Folds are tracked per stage, so parallel stages keep their own output.
fn nest(metas: &[(String, String)]) -> Vec<Placed> {
    let mut children: Vec<Vec<usize>> = vec![Vec::new(); metas.len()];
    let mut roots: Vec<usize> = Vec::new();
    let mut stages: HashMap<&str, usize> = HashMap::new();
    let mut steps: HashMap<&str, usize> = HashMap::new();
    for (i, (kind, stage)) in metas.iter().enumerate() {
        let stage = stage.as_str();
        let parent = match kind.as_str() {
            _ if stage.is_empty() => None,
            "stage_start" => {
                stages.insert(stage, i);
                steps.remove(stage);
                None
            }
            "step_start" => {
                steps.insert(stage, i);
                stages.get(stage).copied()
            }
            "step_end" => steps.remove(stage).or_else(|| stages.get(stage).copied()),
            "stage_end" => {
                steps.remove(stage);
                stages.remove(stage)
            }
            _ => steps.get(stage).or_else(|| stages.get(stage)).copied(),
        };
        match parent {
            Some(p) => children[p].push(i),
            None => roots.push(i),
        }
    }
    fn walk(i: usize, metas: &[(String, String)], children: &[Vec<usize>], parents: &mut Vec<usize>, out: &mut Vec<Placed>) -> usize {
        let at = out.len();
        let group = matches!(metas[i].0.as_str(), "stage_start" | "step_start");
        out.push(Placed { entry: i, parents: parents.clone(), group, last: i });
        let mut last = i;
        parents.push(i);
        for &c in &children[i] {
            last = last.max(walk(c, metas, children, parents, out));
        }
        parents.pop();
        out[at].last = last;
        last
    }
    let mut out = Vec::new();
    for r in roots {
        walk(r, metas, &children, &mut Vec::new(), &mut out);
    }
    out
}

fn layout(list: &[JsValue]) -> Vec<Placed> {
    let metas: Vec<(String, String)> = list.iter().map(|e| (js::get_str(e, "kind"), js::get_str(e, "stage"))).collect();
    nest(&metas)
}

/// Fold ids that must be open to show match number `current`, and the total
/// number of matches.
fn find_match(rows: &JsValue, query: &str, current: usize) -> (Vec<String>, usize) {
    let mut total = 0;
    let mut path = Vec::new();
    if query.is_empty() {
        return (path, total);
    }
    let list = entries(rows);
    for p in layout(&list) {
        for (i, (text, _, _)) in lines_of(&list[p.entry]).iter().enumerate() {
            let n = split_hits(text, query).iter().filter(|s| s.1).count();
            if current >= total && current < total + n {
                path = p.parents.iter().map(|&a| id_of(&list[a])).collect();
                if i > 0 {
                    path.push(id_of(&list[p.entry]));
                }
            }
            total += n;
        }
    }
    (path, total)
}

fn id_of(e: &JsValue) -> String {
    format!("{}", js::get_num(e, "id") as i64)
}

/// Time between two emissions.
fn span_label(ms: f64) -> String {
    let ms = ms.max(0.0);
    if ms < 1000.0 {
        return format!("{}ms", ms.round() as i64);
    }
    if ms < 10_000.0 {
        return format!("{:.1}s", ms / 1000.0);
    }
    let total = (ms / 1000.0).round() as i64;
    let (h, m, s) = (total / 3600, (total % 3600) / 60, total % 60);
    if h > 0 {
        format!("{h}h {m:02}m {s:02}s")
    } else if m > 0 {
        format!("{m}m {s:02}s")
    } else {
        format!("{s}s")
    }
}

/// The visible console lines, numbered as if nothing were folded.
fn view(_this: JsValue, args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    let query = js::get_str(&s, "query");
    let current = js::get_num(&s, "hit") as usize;
    let cursor = js::get_str(&s, "cursor");
    let closed = js::get(&s, "closed");
    let list = entries(&js::arg(&args, 0));
    let out = js_sys::Array::new();
    let (mut num, mut seen) = (0, 0usize);
    for p in layout(&list) {
        let e = &list[p.entry];
        let id = id_of(e);
        let lines = lines_of(e);
        let foldable = p.group || lines.len() > 1;
        let open = !js::get_bool(&closed, &id);
        let hidden = p.parents.iter().any(|&a| js::get_bool(&closed, &id_of(&list[a])));
        let at = js::get(&list[p.entry], "at").as_f64();
        // A stage or step lasts until whatever follows its final entry.
        let next = js::get(&list[p.last], "next").as_f64();
        let dur = match (at, next) {
            (Some(at), Some(next)) => span_label(next - at),
            (Some(at), None) => format!("+{}", span_label(js_sys::Date::now() - at)),
            _ => String::new(),
        };
        for (i, (text, cls, extra)) in lines.iter().enumerate() {
            num += 1;
            let segs = segments(text, &query, current, &mut seen);
            let head = i == 0;
            if hidden || (!head && !open) {
                continue;
            }
            let fold = if head && foldable { id.as_str() } else { "" };
            let mut row = String::new();
            if !fold.is_empty() {
                row.push_str("jc-head");
                if p.group {
                    row.push_str(" jc-group");
                }
                if cursor == id {
                    row.push_str(" cur");
                }
            }
            let chev = match (fold.is_empty(), open) {
                (true, _) => "",
                (false, true) => "ph-caret-down",
                (false, false) => "ph-caret-right",
            };
            let preview = if !fold.is_empty() && !open && !p.group {
                format!("⋯ {} more", lines.len() - 1)
            } else {
                String::new()
            };
            let depth = p.parents.len() + usize::from(!head) + *extra;
            let l = js::obj();
            js::set_str(&l, "key", &format!("{id}:{i}"));
            js::set_str(&l, "rowCls", &row);
            js::set_str(&l, "fold", fold);
            js::set_str(&l, "chev", chev);
            js::set_num(&l, "num", num as f64);
            js::set_str(&l, "indent", &format!("width: {}ch", depth * 2));
            js::set_str(&l, "cls", cls);
            js::set(&l, "segs", &segs);
            js::set_str(&l, "preview", &preview);
            js::set_str(&l, "durText", if head { &dur } else { "" });
            js::set_str(&l, "title", &if head { js::get_str(e, "title") } else { String::new() });
            out.push(&l);
        }
    }
    out.into()
}

// ---- interactions ---------------------------------------------------------

fn set_closed(id: &str, value: bool) {
    let s = mjs::store_ref(STORE);
    let next = js::obj();
    let old = js::get(&s, "closed");
    for key in js_sys::Object::keys(&js_sys::Object::from(old.clone())).iter() {
        let key = key.as_string().unwrap_or_default();
        js::set_bool(&next, &key, js::get_bool(&old, &key));
    }
    js::set_bool(&next, id, value);
    js::set(&s, "closed", &next);
}

/// Ids of every foldable entry (stage/step folds, or any entry spanning more
/// than one console line).
fn fold_ids(rows: &JsValue) -> Vec<String> {
    let list = entries(rows);
    layout(&list)
        .iter()
        .filter(|p| p.group || lines_of(&list[p.entry]).len() > 1)
        .map(|p| id_of(&list[p.entry]))
        .collect()
}

fn any_closed(rows: &JsValue) -> bool {
    let closed = js::get(&mjs::store_ref(STORE), "closed");
    fold_ids(rows).iter().any(|id| js::get_bool(&closed, id))
}

fn any_closed_method(_this: JsValue, args: js_sys::Array) -> JsValue {
    JsValue::from_bool(any_closed(&js::arg(&args, 0)))
}

/// If at least one fold is closed, expand them all; otherwise collapse all.
fn toggle_all(_this: JsValue, args: js_sys::Array) -> JsValue {
    let rows = js::arg(&args, 0);
    let s = mjs::store_ref(STORE);
    let next = js::obj();
    if !any_closed(&rows) {
        for id in fold_ids(&rows) {
            js::set_bool(&next, &id, true);
        }
    }
    js::set(&s, "closed", &next);
    mjs::redraw();
    JsValue::UNDEFINED
}

fn toggle(_this: JsValue, args: js_sys::Array) -> JsValue {
    let id = js::arg_str(&args, 0);
    if id.is_empty() {
        return JsValue::UNDEFINED;
    }
    let closed = js::get(&mjs::store_ref(STORE), "closed");
    set_closed(&id, !js::get_bool(&closed, &id));
    mjs::redraw();
    JsValue::UNDEFINED
}

fn head_key(_this: JsValue, args: js_sys::Array) -> JsValue {
    let ev = js::arg(&args, 0);
    let key = js::get_str(&ev, "key");
    if key == "Enter" || key == " " {
        js::call(&ev, "preventDefault", &[]);
        let rest = js_sys::Array::new();
        rest.push(&js::arg(&args, 1));
        toggle(JsValue::UNDEFINED, rest);
    }
    JsValue::UNDEFINED
}

fn viewport() -> Option<JsValue> {
    js::query(VIEWPORT)
}

/// Scroll position of `el` inside the viewport's content.
fn offset_in(vp: &JsValue, el: &JsValue) -> f64 {
    let top = |n: &JsValue| js::get_num(&js::call(n, "getBoundingClientRect", &[]), "top");
    top(el) - top(vp) + js::get_num(vp, "scrollTop")
}

/// Unfold and scroll to the current search match.
fn reveal(rows: &JsValue) {
    let s = mjs::store_ref(STORE);
    let (path, _) = find_match(rows, &js::get_str(&s, "query"), js::get_num(&s, "hit") as usize);
    for id in path {
        set_closed(&id, false);
    }
    mjs::redraw();
    lifecycle::after(30.0, || {
        let (Some(vp), Some(el)) = (viewport(), js::query(&format!("{VIEWPORT} .jc-hit.cur"))) else {
            return;
        };
        let target = offset_in(&vp, &el) - js::get_num(&vp, "clientHeight") / 2.0;
        js::set_num(&vp, "scrollTop", target.max(0.0));
    });
}

fn search(_this: JsValue, args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    js::set_str(&s, "query", &js::arg_str(&args, 0));
    js::set_num(&s, "hit", 0.0);
    reveal(&js::arg(&args, 1));
    JsValue::UNDEFINED
}

fn move_match(dir: i64, rows: &JsValue) {
    let s = mjs::store_ref(STORE);
    let (_, total) = find_match(rows, &js::get_str(&s, "query"), 0);
    if total == 0 {
        return;
    }
    let next = (js::get_num(&s, "hit") as i64 + dir).rem_euclid(total as i64);
    js::set_num(&s, "hit", next as f64);
    reveal(rows);
}

fn next_match(_this: JsValue, args: js_sys::Array) -> JsValue {
    let dir = js::arg(&args, 0).as_f64().unwrap_or(1.0) as i64;
    move_match(dir, &js::arg(&args, 1));
    JsValue::UNDEFINED
}

fn search_key(_this: JsValue, args: js_sys::Array) -> JsValue {
    let ev = js::arg(&args, 0);
    let rows = js::arg(&args, 1);
    let s = mjs::store_ref(STORE);
    match js::get_str(&ev, "key").as_str() {
        "Enter" => move_match(if js::get_bool(&ev, "shiftKey") { -1 } else { 1 }, &rows),
        // Esc clears a query first; a second Esc bubbles up to leave fullscreen.
        "Escape" if !js::get_str(&s, "query").is_empty() => {
            js::call(&ev, "stopPropagation", &[]);
            js::set_str(&s, "query", "");
            mjs::redraw();
        }
        _ => {}
    }
    JsValue::UNDEFINED
}

fn count_text(_this: JsValue, args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    let hit = js::get_num(&s, "hit") as usize;
    let (_, total) = find_match(&js::arg(&args, 0), &js::get_str(&s, "query"), hit);
    let text = if total == 0 { "no matches".to_string() } else { format!("{}/{total}", hit.min(total - 1) + 1) };
    JsValue::from_str(&text)
}

/// Jump the scroll to the previous (-1) or next (+1) fold header.
fn step(_this: JsValue, args: js_sys::Array) -> JsValue {
    let dir = js::arg(&args, 0).as_f64().unwrap_or(1.0) as i64;
    let Some(vp) = viewport() else { return JsValue::UNDEFINED };
    let found = js::call(&vp, "querySelectorAll", &[JsValue::from_str(".jc-head")]);
    let heads: Vec<JsValue> = js_sys::Array::from(&found).iter().collect();
    if heads.is_empty() {
        return JsValue::UNDEFINED;
    }
    let tops: Vec<f64> = heads.iter().map(|h| offset_in(&vp, h) - 8.0).collect();
    let ids: Vec<String> = heads
        .iter()
        .map(|h| js::call(h, "getAttribute", &[JsValue::from_str("data-fold")]).as_string().unwrap_or_default())
        .collect();
    let s = mjs::store_ref(STORE);
    let cursor = js::get_str(&s, "cursor");
    let at = js::get_num(&vp, "scrollTop");
    let max = (js::get_num(&vp, "scrollHeight") - js::get_num(&vp, "clientHeight")).max(0.0);
    let resting = |top: f64| top.clamp(0.0, max);
    // Keep walking from the last stepped fold unless the user scrolled away.
    let from_cursor = ids.iter().position(|id| *id == cursor).filter(|&i| (resting(tops[i]) - at).abs() <= 2.0);
    let here = from_cursor.unwrap_or_else(|| tops.iter().rposition(|&t| t <= at + 2.0).unwrap_or(0));
    let last = heads.len() - 1;
    let next = if dir > 0 {
        (here + 1).min(last)
    } else if from_cursor.is_none() && tops[here] < at - 2.0 {
        here
    } else {
        here.saturating_sub(1)
    };
    let target = ids[next].clone();
    if js::get_bool(&js::get(&s, "closed"), &target) {
        set_closed(&target, false);
    }
    js::set_str(&s, "cursor", &target);
    let top = tops[next];
    js::set_num(&vp, "scrollTop", resting(top));
    mjs::redraw();
    // Expansion changes the scrollable height; settle the scroll after the
    // redraw has stamped the newly visible rows.
    lifecycle::after(30.0, move || {
        let Some(vp) = viewport() else { return };
        let max = (js::get_num(&vp, "scrollHeight") - js::get_num(&vp, "clientHeight")).max(0.0);
        js::set_num(&vp, "scrollTop", top.clamp(0.0, max));
    });
    JsValue::UNDEFINED
}

fn toggle_wrap(_this: JsValue, _args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    js::set_bool(&s, "wrap", !js::get_bool(&s, "wrap"));
    mjs::redraw();
    JsValue::UNDEFINED
}

fn set_full(on: bool) {
    let s = mjs::store_ref(STORE);
    js::set_bool(&s, "full", on);
    mjs::redraw();
}

fn toggle_full(_this: JsValue, _args: js_sys::Array) -> JsValue {
    set_full(!js::get_bool(&mjs::store_ref(STORE), "full"));
    JsValue::UNDEFINED
}

fn escape(_this: JsValue, args: js_sys::Array) -> JsValue {
    if js::get_str(&js::arg(&args, 0), "key") == "Escape" && js::get_bool(&mjs::store_ref(STORE), "full") {
        set_full(false);
    }
    JsValue::UNDEFINED
}

/// Save the entries on screen as plain text.
fn download(_this: JsValue, args: js_sys::Array) -> JsValue {
    let mut text = String::new();
    let list = entries(&js::arg(&args, 0));
    for p in layout(&list) {
        let e = &list[p.entry];
        for (i, (line, _, extra)) in lines_of(e).iter().enumerate() {
            let indent = "  ".repeat(p.parents.len() + usize::from(i > 0) + *extra);
            text.push_str(&format!("{} {indent}{line}\n", js::get_str(e, "createdAt")));
        }
    }
    let encoded = js_sys::encode_uri_component(&text).as_string().unwrap_or_default();
    let doc: JsValue = js::document().into();
    let a = js::call(&doc, "createElement", &[JsValue::from_str("a")]);
    js::set_str(&a, "href", &format!("data:text/plain;charset=utf-8,{encoded}"));
    js::set_str(&a, "download", "job.log");
    js::call(&a, "click", &[]);
    JsValue::UNDEFINED
}

thread_local! {
    static PINNED: Cell<bool> = const { Cell::new(true) };
    /// A newly opened run still owes its first jump to the newest entry.
    static FRESH: Cell<bool> = const { Cell::new(true) };
}

/// Call before replacing the journal: remembers whether the view sits at the
/// newest entry, so a refresh never yanks a reader away.
pub fn before_refresh(empty: bool) {
    if empty {
        FRESH.set(true);
    }
    let at_end = viewport().is_none_or(|vp| {
        js::get_num(&vp, "scrollHeight") - js::get_num(&vp, "scrollTop") - js::get_num(&vp, "clientHeight") < 8.0
    });
    PINNED.set(FRESH.get() || at_end);
}

pub fn after_refresh() {
    if !PINNED.get() {
        return;
    }
    lifecycle::after(60.0, || {
        let Some(vp) = viewport() else { return };
        js::set_num(&vp, "scrollTop", js::get_num(&vp, "scrollHeight"));
        if js::get_num(&vp, "clientHeight") > 0.0 {
            FRESH.set(false);
        }
    });
}

/// Forget per-run state (folds, search, fullscreen) when another run opens.
pub fn reset() {
    let s = mjs::store_ref(STORE);
    js::set(&s, "closed", &js::obj());
    js::set_str(&s, "query", "");
    js::set_str(&s, "cursor", "");
    js::set_num(&s, "hit", 0.0);
    js::set_bool(&s, "full", false);
}

pub fn register() {
    css::inject("journal-tail", CSS);
    let mut d = Def::new().named("store jconsole");
    d.val("closed", &js::obj().into())
        .str("query", "")
        .str("cursor", "")
        .num("hit", 0.0)
        .bool("wrap", true)
        .bool("full", false)
        .method("view", view)
        .method("toggle", toggle)
        .method("toggleAll", toggle_all)
        .method("anyClosed", any_closed_method)
        .method("headKey", head_key)
        .method("search", search)
        .method("searchKey", search_key)
        .method("nextMatch", next_match)
        .method("countText", count_text)
        .method("step", step)
        .method("toggleWrap", toggle_wrap)
        .method("toggleFull", toggle_full)
        .method("escape", escape)
        .method("download", download);
    mjs::store(STORE, &d.finish());
}

#[cfg(test)]
mod tests {
    use super::{nest, span_label, split_hits};

    fn shape(entries: &[(&str, &str)]) -> Vec<(usize, usize, usize)> {
        let metas: Vec<(String, String)> = entries.iter().map(|(k, s)| (k.to_string(), s.to_string())).collect();
        nest(&metas).iter().map(|p| (p.entry, p.parents.len(), p.last)).collect()
    }

    #[test]
    fn nests_stage_step_entry() {
        let got = shape(&[
            ("stage_start", "a"),
            ("step_start", "a"),
            ("note", "a"),
            ("step_end", "a"),
            ("stage_end", "a"),
            ("note", ""),
        ]);
        assert_eq!(got, vec![(0, 0, 4), (1, 1, 3), (2, 2, 2), (3, 2, 3), (4, 1, 4), (5, 0, 5)]);
    }

    #[test]
    fn keeps_parallel_stages_apart() {
        let got = shape(&[("stage_start", "a"), ("stage_start", "b"), ("note", "a"), ("note", "b")]);
        assert_eq!(got, vec![(0, 0, 2), (2, 1, 2), (1, 0, 3), (3, 1, 3)]);
    }

    #[test]
    fn labels_spans() {
        assert_eq!(span_label(3.0), "3ms");
        assert_eq!(span_label(1500.0), "1.5s");
        assert_eq!(span_label(1_236_000.0), "20m 36s");
    }

    fn hit(t: &str) -> (String, bool) {
        (t.to_string(), true)
    }
    fn plain(t: &str) -> (String, bool) {
        (t.to_string(), false)
    }

    #[test]
    fn splits_case_insensitively() {
        assert_eq!(split_hits("Echo echo!", "echo"), vec![hit("Echo"), plain(" "), hit("echo"), plain("!")]);
        assert_eq!(split_hits("plain", ""), vec![plain("plain")]);
        assert_eq!(split_hits("", "x"), vec![plain("")]);
        assert_eq!(split_hits("héllo É", "é"), vec![plain("h"), hit("é"), plain("llo "), hit("É")]);
    }
}
