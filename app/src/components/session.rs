use rustex1_kit::h::{lit, m, Node};
use rustex1_kit::js;
use wasm_bindgen::JsValue;

use crate::components::{
    approval_card, ask_card, assistant_card, card, decision_card, error_card, prompt_card,
    queued_card, reasoning_card, stage_event_card, system_card, task_card, thread,
    thought_group_card, tool_card, tool_group_card, user_card, work_group_card,
};
use crate::css;

pub const CSS: &str = r#"
.mjs-chat .messages {
  flex: 1;
  min-height: 0;
  overflow-y: auto;
  overflow-x: hidden;
  padding: 20px 24px 12px;
  display: flex;
  flex-direction: column;
  gap: 4px;
  overscroll-behavior: contain;
  overflow-anchor: none;
}
.mjs-chat.mode-sidebar .messages { padding: 10px; }
.mjs-chat .messages > .vpad { flex: 0 0 auto; width: 100%; }
.mjs-chat .messages > .turn-row,
.mjs-chat .messages > .msg-block,
.mjs-chat .messages > .thread-row { flex: 0 0 auto; }
.mjs-chat .messages > .stop-note {
  align-self: flex-start;
  color: var(--mjs-dim);
  font-size: 13px;
  padding: 4px 0;
}

:is(#sb, #home) .turn-row {
  display: flex;
  align-items: stretch;
  gap: 10px;
}
:is(#sb, #home) .turn-row { --turn-gap: 4px; --dot-center: 10px; }
:is(#sb, #home) .turn-row:has(.bubble-assistant) { --dot-center: 14px; }
:is(#sb, #home) .turn-row .msg-block { flex: 1 1 auto; min-width: 0; }
:is(#sb, #home) .turn-row .msg-block.msg-user {
  align-items: flex-end;
  flex: 0 1 auto;
  margin-left: auto;
}
:is(#sb, #home) .turn-row .msg-block.msg-user .bubble-user {
  width: auto;
  max-width: 100%;
  align-self: stretch;
}
:is(#sb, #home) .turn-row .msg-block.msg-user.msg-from-other {
  margin-left: 0;
  margin-right: auto;
  align-items: flex-start;
}
/* A direct reply answers the assistant row above it: extend that row's rail
   through the gap so the direct-reply card's rail connects to it. */
:is(#sb, #home) .turn-row:has(+ .turn-row .msg-block.msg-direct-reply) > .turn-rail::before {
  display: block;
  top: var(--dot-center, 10px);
  bottom: calc(var(--turn-gap, 4px) * -1);
  height: auto;
  border-radius: 0 0 2px 2px;
}
:is(#sb, #home) .turn-row .name-tag { align-self: flex-start; margin-top: 4px; }

:is(#sb, #home) .byline-reply {
  display: inline-flex; align-items: center; gap: 4px;
  border: 0; background: transparent; cursor: pointer;
  font: inherit; font-size: 11px; line-height: 18px;
  color: var(--gray-dim); padding: 0 4px; border-radius: 6px;
}
:is(#sb, #home) .byline-reply i { font-size: 12px; line-height: 18px; }
:is(#sb, #home) .byline-reply:hover {
  color: var(--agent-accent, var(--accent));
  background: var(--panel-2);
}
:is(#sb, #home) .byline-reply:focus-visible {
  outline: 2px solid var(--accent); outline-offset: 1px;
}
:is(#sb, #home) .byline-reply.is-target { color: var(--agent-accent, var(--accent)); }
:is(#sb, #home) .turn-row > .byline-reply { flex: 0 0 auto; align-self: flex-start; margin-top: 1px; }

:is(#sb, #home) .turn-row .bubble-assistant > div > :first-child { margin-top: 0; }
:is(#sb, #home) .turn-row .bubble-assistant > div > :last-child { margin-bottom: 0; }




.session-demo { width: min(640px, 100%); height: 560px; }
.session-demo .mjs-chat.mode-sidebar { border-left: 0; }
.session-demo .mjs-chat { height: 100%; }
"#;

pub fn transcript(st: &str) -> Node {
    m("section").class("main").child(messages(st))
}

pub fn session(st: &str) -> Node {
    m("div")
        .class("mjs-chat mode-sidebar")
        .attr("aria-label", "Session")
        .child(transcript(st))
}

pub fn demo() -> Node {
    m("div")
        .class("session-demo")
        .child(session(crate::components::samples::EXPR))
}

pub fn register() {
    css::inject("session", CSS);
}


fn card_kids(st: &str, v: &str) -> Vec<Node> {
    let mut out = Vec::new();
    out.extend(user_card::parts(st, v));
    out.extend(assistant_card::parts(st, v));
    out.extend(error_card::parts(st, v));
    out.extend(system_card::parts(st, v));
    out.extend(reasoning_card::parts(st, v));
    out.extend(prompt_card::system_parts(st, v));
    out.extend(prompt_card::user_parts(st, v));
    out.extend(decision_card::parts(st, v));
    out.extend(tool_card::parts(st, v));
    out.extend(work_group_card::parts(st, v));
    out.extend(thought_group_card::parts(st, v));
    out.extend(tool_group_card::parts(st, v));
    out.extend(task_card::parts(st, v));
    out.extend(stage_event_card::parts(st, v));
    out
}

pub fn prepare_row(row: &wasm_bindgen::JsValue) {
    user_card::prepare(row);
    ask_card::prepare(row);
    task_card::prepare(row);
    stage_event_card::prepare(row);
}

pub const GROUP_KINDS: &[&str] = &["work_group", "thought_group", "tool_group"];

pub const PARTIAL_LINES: usize = 5;

pub fn tool_kind(name: &str) -> &'static str {
    tool_card::kind_for(name)
}

pub fn is_leveled(kind: &str) -> bool {
    kind == "reasoning"
        || kind == "user"
        || tool_card::is_work_kind(kind)
        || GROUP_KINDS.contains(&kind)
}

fn is_work(kind: &str) -> bool {
    kind == "reasoning" || tool_card::is_work_kind(kind)
}

/// Whether clicking this card cycles through `partial` (`true`) or strictly
/// `collapsed <-> expanded` (`false`).
pub fn row_has_partial(row: &JsValue) -> bool {
    let kind = js::get_str(row, "kind");
    match kind.as_str() {
        "user" => false,
        _ => tool_card::has_partial(&kind),
    }
}

/// Per-instance default fold level for a row or group. Groups inherit
/// `"expanded"` iff at least one of their actual child rows defaults to
/// `"expanded"`, so groups containing only collapsed tools stay collapsed.
pub fn row_default_level(row: &JsValue) -> &'static str {
    let kind = js::get_str(row, "kind");
    match kind.as_str() {
        "user" => {
            if js::get_bool(row, "directReply") {
                "expanded"
            } else {
                "collapsed"
            }
        }
        "work_group" | "tool_group" => {
            let rows = js::get(row, "rows");
            if js_sys::Array::is_array(&rows)
                && js_sys::Array::from(&rows)
                    .iter()
                    .any(|child| row_default_level(&child) == "expanded")
            {
                "expanded"
            } else {
                "collapsed"
            }
        }
        _ => tool_card::default_level(row),
    }
}

pub fn pair_tool_rows(list: &JsValue) {
    let rows = js_sys::Array::from(list);
    let n = rows.length();
    let mut results: std::collections::HashMap<String, JsValue> = std::collections::HashMap::new();
    let mut replaced: std::collections::HashMap<String, JsValue> = std::collections::HashMap::new();
    for row in rows.iter() {
        let k = js::get_str(&row, "kind");
        let id = js::get_str(&row, "callId");
        if id.is_empty() {
            continue;
        }
        match k.as_str() {
            "tool_result" => {
                results.insert(id, row);
            }
            "ask" | "task" => {
                replaced.insert(id, row);
            }
            _ => {}
        }
    }
    for i in 0..n {
        let row = rows.get(i);
        let mut kind = js::get_str(&row, "kind");
        if kind == "tool_call" {
            kind = tool_kind(&js::get_str(&row, "name")).to_string();
            js::set_str(&row, "kind", &kind);
        }
        if !tool_card::is_pairable_kind(&kind) {
            continue;
        }
        if !js::get_bool(&row, "done") {
            let id = js::get_str(&row, "callId");
            let name = js::get_str(&row, "name");
            if !id.is_empty() {
                if let Some(rep) = replaced.get(&id) {
                    let (from, to) = (ts_ms(&row), ts_ms(rep));
                    if from > 0.0 && to >= from && js::get(rep, "ms").as_f64().is_none() {
                        js::set_num(rep, "ms", to - from);
                    }
                    js::set_str(&row, "kind", "paired");
                    continue;
                }
            }
            let mut result = if id.is_empty() { None } else { results.get(&id).cloned() };
            if result.is_none() && id.is_empty() && i + 1 < n {
                let next = rows.get(i + 1);
                if js::get_str(&next, "name") == name {
                    match js::get_str(&next, "kind").as_str() {
                        "tool_result" => result = Some(next),
                        "ask" | "task" => js::set_str(&row, "kind", "paired"),
                        _ => {}
                    }
                }
            }
            if let Some(res) = result {
                let okv = js::get(&res, "ok");
                let ok = js::is_missing(&okv) || js::get_bool(&res, "ok");
                js::set_str(&row, "resultText", &js::get_str(&res, "text"));
                js::set_bool(&row, "resultOk", ok && !js::get_bool(&res, "denied"));
                js::set_bool(&row, "done", true);
                let ms = js::get(&res, "ms");
                if let Some(ms) = ms.as_f64() {
                    js::set_num(&row, "ms", ms);
                } else {
                    let (from, to) = (ts_ms(&row), ts_ms(&res));
                    if from > 0.0 && to >= from {
                        js::set_num(&row, "ms", to - from);
                    }
                }
                js::set_str(&res, "kind", "paired");
            }
        }
        if js::get_str(&row, "kind") != "paired" {
            tool_card::prepare(&kind, &row);
        }
    }
}

pub fn members_js(members: &[JsValue]) -> js_sys::Array {
    let a = js_sys::Array::new();
    for m in members {
        a.push(m);
    }
    a
}

fn turn_key(row: &JsValue) -> String {
    let t = js::get(row, "turn");
    match t.as_string() {
        Some(s) => s,
        None if t.is_truthy() => "1".to_string(),
        None => String::new(),
    }
}

fn ts_ms(row: &JsValue) -> f64 {
    let ts = js::get_str(row, "ts");
    if ts.is_empty() {
        return 0.0;
    }
    let ms = js_sys::Date::parse(&ts);
    if ms.is_nan() { 0.0 } else { ms }
}

fn num(row: &JsValue, key: &str) -> f64 {
    js::get(row, key).as_f64().unwrap_or(0.0)
}

fn set_span(g: &JsValue, start: f64, end: f64, running: bool) {
    js::set_num(g, "durStart", if running { start } else { 0.0 });
    let end_at = if running || end <= 0.0 { js_sys::Date::now() } else { end };
    let ms = if start > 0.0 { (end_at - start).max(0.0) } else { 0.0 };
    js::set_str(g, "durText", &crate::components::ui_duration::format_ms(ms));
    js::set_bool(g, "running", running);
}

fn tool_phrases(members: &[JsValue], brief: bool) -> String {
    let mut order: Vec<(String, String, usize, bool)> = Vec::new();
    for m in members {
        let kind = js::get_str(m, "kind");
        let name = if kind == approval_card::KIND {
            approval_card::KIND.to_string()
        } else {
            js::get_str(m, "name")
        };
        let running = js::get_bool(m, "running")
            || (js::get_bool(m, "done") && !js::get_bool(m, "resultOk"));
        match order.iter_mut().find(|(n, k, _, _)| *n == name && *k == kind) {
            Some(slot) => {
                slot.2 += 1;
                slot.3 |= running;
            }
            None => order.push((name, kind, 1, running)),
        }
    }
    let phrases: Vec<String> = order
        .iter()
        .map(|(name, kind, n, running)| {
            if brief {
                tool_card::brief(kind, name, *n)
            } else {
                tool_card::phrase(kind, name, *n, *running)
            }
        })
        .collect();
    phrases.join(", ")
}

fn tool_summary(members: &[JsValue]) -> String {
    tool_phrases(members, true)
}

fn finish_group(g: &JsValue, kind: &str, members: &[JsValue], ctx: &Ctx) {
    js::set(g, "rows", &members_js(members).into());
    let first = &members[0];
    let last = &members[members.len() - 1];
    js::set_bool(g, "turn", js::get(first, "turn").is_truthy());
    js::set_str(g, "handle", &js::get_str(first, "handle"));
    js::set_bool(g, "turnFirst", js::get_bool(first, "turnFirst"));
    js::set_bool(g, "turnLast", js::get_bool(last, "turnLast"));
    js::set_num(g, "moreRows", members.len().saturating_sub(PARTIAL_LINES) as f64);
    let any_running = members.iter().any(|m| js::get_bool(m, "running"));
    match kind {
        "tool_group" => {
            js::set_str(g, "summary", &tool_summary(members));
            let first_kind = js::get_str(first, "kind");
            let same = members.iter().all(|m| js::get_str(m, "kind") == first_kind);
            js::set_str(g, "icon", if same { tool_card::icon(&first_kind) } else { tool_group_card::ICON });
            js::set_bool(g, "running", any_running);
            js::set_str(g, "defaultLevel", row_default_level(g));
        }
        "thought_group" => {
            let start = ts_ms(first) - num(first, "ms");
            let end = ts_ms(last);
            set_span(g, start, end, any_running);
        }
        _ => {
            let first_at = ts_ms(first) - if js::get_str(first, "kind") == "reasoning" { num(first, "ms") } else { 0.0 };
            let start = if ctx.turn_start > 0.0 && ctx.turn_start <= first_at { ctx.turn_start } else { first_at };
            let thinking: f64 = members.iter().filter(|m| js::get_str(m, "kind") == "reasoning").map(|m| num(m, "ms")).sum();
            let tools: Vec<JsValue> = members.iter().filter(|m| js::get_str(m, "kind") != "reasoning").cloned().collect();
            let mut digest = String::new();
            if thinking >= 1000.0 {
                digest.push_str(&format!(", thought for {}", crate::components::ui_duration::format_ms(thinking)));
            }
            if !tools.is_empty() {
                digest.push_str(&format!(", {}", tool_phrases(&tools, true)));
            }
            js::set_str(g, "digest", &digest);
            let running = any_running || (ctx.live && !ctx.closed);
            let end = if ctx.closed_at > 0.0 { ctx.closed_at } else { ts_ms(last) + num(last, "ms") };
            set_span(g, start, end, running);
        }
    }
}

struct Ctx {
    live: bool,
    closed: bool,
    closed_at: f64,
    turn_start: f64,
}

pub fn build_rows(
    list: &JsValue,
    active: bool,
    make: &dyn Fn(&str, String, &[JsValue]) -> JsValue,
) -> Vec<JsValue> {
    let items: Vec<JsValue> = js_sys::Array::from(list)
        .iter()
        .filter(|r| js::get_str(r, "kind") != "paired")
        .collect();
    // A direct reply carries the accent of the assistant it replies to.
    let handles: std::collections::HashMap<String, String> = items
        .iter()
        .filter_map(|r| {
            let id = js::get_str(r, "eventId");
            if id.is_empty() { None } else { Some((id, js::get_str(r, "handle"))) }
        })
        .collect();
    for row in &items {
        if !js::get_bool(row, "directReply") { continue; }
        let target = js::get_str(row, "directReplyTo");
        if let Some(handle) = handles.get(&target) {
            if !handle.is_empty() {
                js::set_str(row, "handle", handle);
            }
        }
    }
    const REPLYABLE: [&str; 3] = ["assistant", "error", "system"];
    let reply_target = items.len().checked_sub(1).filter(|&i| {
        REPLYABLE.contains(&js::get_str(&items[i], "kind").as_str())
    });
    let last_handle = items
        .iter()
        .rev()
        .filter(|r| js::get_str(r, "kind") != "user")
        .find_map(|r| {
            let h = js::get_str(r, "handle");
            if h.is_empty() { None } else { Some(h) }
        })
        .unwrap_or_default();
    for (idx, row) in items.iter().enumerate() {
        let kind = js::get_str(row, "kind");
        let is_target = reply_target == Some(idx);
        match kind.as_str() {
            "assistant" => js::set_bool(row, "replyHidden", !is_target),
            "error" | "system" => {
                js::set_bool(row, "replyTarget", is_target);
                if is_target && js::get_str(row, "handle").is_empty() {
                    js::set_str(row, "handle", &last_handle);
                }
            }
            _ => {}
        }
    }
    let mut out = Vec::with_capacity(items.len());
    let mut turn_start = 0.0;
    let mut i = 0;
    while i < items.len() {
        let kind = js::get_str(&items[i], "kind");
        if kind == "user" {
            turn_start = ts_ms(&items[i]);
        }
        if kind == "assistant" {
            let turn = turn_key(&items[i]);
            let superseded = !turn.is_empty()
                && items[i + 1..]
                    .iter()
                    .take_while(|r| js::get_str(r, "kind") != "user" && matches!(turn_key(r), ref t if t.is_empty() || *t == turn))
                    .any(|r| js::get_str(r, "kind") == "assistant" && turn_key(r) == turn);
            js::set_bool(&items[i], "bylineHidden", superseded);
        }
        if !is_work(&kind) {
            out.push(items[i].clone());
            i += 1;
            continue;
        }
        let turn = turn_key(&items[i]);
        let mut j = i;
        while j < items.len() && turn_key(&items[j]) == turn && {
            let k = js::get_str(&items[j], "kind");
            is_work(&k) || k == "tool_result"
        } {
            j += 1;
        }
        let run: Vec<JsValue> = items[i..j].iter().filter(|r| is_work(&js::get_str(r, "kind"))).cloned().collect();
        let later = &items[j..];
        let live = active && later.iter().all(|r| {
            let t = turn_key(r);
            t.is_empty() || t == turn
        });
        let closer = later
            .iter()
            .take_while(|r| turn_key(r) == turn || turn_key(r).is_empty())
            .find(|r| matches!(js::get_str(r, "kind").as_str(), "assistant" | "error"));
        let ctx = Ctx {
            live,
            closed: closer.is_some(),
            closed_at: closer.map(ts_ms).unwrap_or(0.0),
            turn_start,
        };
        for (at, leaf) in run.iter().enumerate() {
            if js::get_str(leaf, "kind") == "reasoning" {
                if js::get(leaf, "ms").as_f64().is_none() {
                    let prev = if at > 0 { Some(&run[at - 1]) } else { i.checked_sub(1).map(|p| &items[p]) };
                    if let Some(prev) = prev {
                        let (from, to) = (ts_ms(prev), ts_ms(leaf));
                        if from > 0.0 && to > from {
                            js::set_num(leaf, "ms", to - from);
                        }
                    }
                }
                reasoning_card::prepare(leaf);
            } else {
                let running = js::get_bool(leaf, "demoRunning") || (live && !js::get_bool(leaf, "done"));
                js::set_bool(leaf, "running", running);
                js::set_num(leaf, "elapsedStart", if running { ts_ms(leaf) } else { 0.0 });
            }
        }
        for leaf in &run {
            js::set_bool(leaf, "nested", false);
        }
        let node = work_node(&run, &ctx, make);
        js::set_bool(&node, "nested", false);
        out.push(node);
        i = j;
    }
    // While a turn is in flight with no work items yet, show an empty running
    // work group so the user sees "Working for Ns" instead of a blank wait.
    if active && items.last().map(|r| js::get_str(r, "kind") == "user").unwrap_or(false) {
        let uid = js::get_str(items.last().unwrap(), "id");
        let g = make("work_group", format!("{uid}#w"), &[]);
        js::set_str(&g, "kind", "work_group");
        js::set_bool(&g, "running", true);
        js::set_num(&g, "durStart", js_sys::Date::now());
        js::set_str(&g, "durText", "");
        js::set(&g, "rows", &js_sys::Array::new().into());
        js::set_num(&g, "moreRows", 0.0);
        js::set_str(&g, "defaultLevel", "collapsed");
        js::set_bool(&g, "nested", false);
        out.push(g);
    }
    out
}

fn work_node(run: &[JsValue], ctx: &Ctx, make: &dyn Fn(&str, String, &[JsValue]) -> JsValue) -> JsValue {
    let mut nodes: Vec<JsValue> = Vec::new();
    let mut k = 0;
    while k < run.len() {
        let thought = js::get_str(&run[k], "kind") == "reasoning";
        let mut e = k;
        while e < run.len() && (js::get_str(&run[e], "kind") == "reasoning") == thought {
            e += 1;
        }
        let members = &run[k..e];
        if members.len() == 1 {
            nodes.push(members[0].clone());
        } else {
            let kind = if thought { "thought_group" } else { "tool_group" };
            let suffix = if thought { "th" } else { "tg" };
            let g = make(kind, format!("{}#{suffix}", js::get_str(&members[0], "id")), members);
            js::set_str(&g, "kind", kind);
            finish_group(&g, kind, members, ctx);
            nodes.push(g);
        }
        k = e;
    }
    if nodes.len() == 1 && matches!(js::get_str(&nodes[0], "kind").as_str(), "reasoning" | "thought_group") {
        return nodes.remove(0);
    }
    for node in &nodes {
        js::set_bool(node, "nested", js::get_str(node, "kind").ends_with("_group"));
    }
    let g = make("work_group", format!("{}#w", js::get_str(&run[0], "id")), &nodes);
    js::set_str(&g, "kind", "work_group");
    finish_group(&g, "work_group", run, ctx);
    js::set(&g, "rows", &members_js(&nodes).into());
    js::set_num(&g, "moreRows", nodes.len().saturating_sub(PARTIAL_LINES) as f64);
    js::set_str(&g, "defaultLevel", row_default_level(&g));
    g
}

pub fn find_row(roots: &JsValue, id: &str) -> Option<JsValue> {
    for r in js_sys::Array::from(roots).iter() {
        if js::get_str(&r, "id") == id {
            return Some(r);
        }
        let kids = js::get(&r, "rows");
        if js_sys::Array::is_array(&kids) {
            if let Some(found) = find_row(&kids, id) {
                return Some(found);
            }
        }
    }
    None
}

pub fn toggle_row(row: &JsValue, default: &str, has_partial: Option<bool>) {
    if is_leveled(&js::get_str(row, "kind")) {
        let hp = has_partial.unwrap_or_else(|| row_has_partial(row));
        card::toggle_level(row, default, row_default_level(row), hp, GROUP_KINDS);
    } else {
        let open = js::get_bool(row, "expanded");
        js::set_bool(row, "expanded", !open);
    }
}

const SIMPLE_HIDDEN: &[&str] = &["system", "system_prompt", "agent_prompt", "tool_result"];

pub(crate) fn hidden_kind(kind: &str) -> bool {
    SIMPLE_HIDDEN.contains(&kind)
}

fn visible_event(v: &str) -> String {
    let kinds = SIMPLE_HIDDEN.iter().map(|kind| format!("'{kind}'")).collect::<Vec<_>>().join(", ");
    format!("($store.mode.advanced || {v}.commandNotice || ![{kinds}].includes({v}.kind))")
}

pub fn assign_rail(items: &[JsValue], advanced: bool) {
    let mut group: Vec<&JsValue> = Vec::new();
    let flush = |group: &mut Vec<&JsValue>| {
        let n = group.len();
        for (i, row) in group.drain(..).enumerate() {
            js::set_bool(row, "railFirst", i == 0);
            js::set_bool(row, "railLast", i + 1 == n);
        }
    };
    for item in items {
        if !js::get(item, "turn").is_truthy() {
            flush(&mut group);
            continue;
        }
        if js::get_bool(item, "turnFirst") {
            flush(&mut group);
        }
        let hidden = hidden_kind(&js::get_str(item, "kind")) && !js::get(item, "commandNotice").is_truthy();
        if advanced || !hidden {
            group.push(item);
        }
        if js::get_bool(item, "turnLast") {
            flush(&mut group);
        }
    }
    flush(&mut group);
}

pub(crate) fn turn_edges(_this: JsValue, args: js_sys::Array) -> JsValue {
    let row = js::arg(&args, 0);
    let (first, last) = if js::is_missing(&js::get(&row, "railFirst")) {
        (js::get_bool(&row, "turnFirst"), js::get_bool(&row, "turnLast"))
    } else {
        (js::get_bool(&row, "railFirst"), js::get_bool(&row, "railLast"))
    };
    JsValue::from_str(&format!("{}{}", if first { " turn-first" } else { "" }, if last { " turn-last" } else { "" }))
}

pub(crate) fn stream_edges(this: JsValue, args: js_sys::Array) -> JsValue {
    let reasoning = js::arg_str(&args, 0) == "reasoning";
    let advanced = js::arg(&args, 1).as_bool().unwrap_or(false);
    let rows = js_sys::Array::from(&js::get(&this, "messages"));
    let mut preceding = false;
    for row in rows.iter().collect::<Vec<_>>().into_iter().rev() {
        let kind = js::get_str(&row, "kind");
        if kind == "user" { break; }
        if js::get(&row, "turn").is_truthy() && (advanced || !SIMPLE_HIDDEN.contains(&kind.as_str())) {
            preceding = true;
            break;
        }
    }
    if js_sys::Array::from(&js::get(&this, "approvals")).length() > 0 { preceding = true; }
    if !reasoning && advanced && !js::get_str(&this, "streamReasoning").is_empty() { preceding = true; }
    let last = !reasoning || js::get_str(&this, "streamText").is_empty();
    JsValue::from_str(&format!("{}{}", if preceding { "" } else { " turn-first" }, if last { " turn-last" } else { "" }))
}

pub fn reply_button(st: &str, v: &str, show: &str) -> Node {
    m("button")
        .class("byline-reply")
        .show(show)
        .attr("type", "button")
        .attr("title", "Enter direct reply — messages go to this agent only until you exit")
        .attr("aria-label", "Reply to this agent")
        .bind(
            "class",
            &format!("('byline-reply' + ({v}.handle && {v}.handle === {st}.replyTo && {v}.eventId && {v}.eventId === {st}.replyToEvent ? ' is-target' : ''))"),
        )
        .on("click", &format!("{st}.startReply({v}.handle, {v}.eventId)"))
        .kids(vec![
            Node::icon("arrow-elbow-left"),
            m("span").child(lit("Reply")),
        ])
}

pub fn row(st: &str, v: &str, parts: Vec<Node>) -> Node {
    m("div")
        .class("turn-row")
        .bind("style", &format!("('--agent-accent: ' + {st}.accentOf({v}.handle || ''))"))
        .kids(vec![
            crate::components::rail::rail(&format!(
                "(({v}.directReply ? 'in-turn no-dot' : (({v}.turn ? 'in-turn' : 'no-turn') + ({v}.kind === 'assistant' ? '' : ' no-dot'))) + {st}.turnEdges({v}, $store.mode.advanced))"
            )),
            m("div")
                .class("msg-block")
                .bind("class", &format!("(({v}.kind === 'user' ? 'msg-user' : '') + (($store.ident.loaded && {v}.from && {v}.from !== $store.ident.name) ? ' msg-from-other' : '') + ({v}.directReply ? ' msg-direct-reply' : ''))"))
                .kids(parts),
            reply_button(st, v, &format!("{v}.replyTarget")),
        ])
}

fn streaming_answer() -> Node {
    m("div").class("bubble-assistant md-body streaming")
        .attr("data-live-stream", "answer").ignore()
}

pub(crate) fn refresh_stream_nodes(el: &JsValue, answer: &str, reasoning: &str) {
    if js::is_missing(el) { return; }
    for (kind, html) in [("answer", answer), ("reasoning", reasoning)] {
        let node = js::call(el, "querySelector", &[JsValue::from_str(&format!("[data-live-stream='{kind}']"))]);
        if !js::is_missing(&node) && js::get_str(&node, "innerHTML") != html {
            js::set_str(&node, "innerHTML", html);
        }
    }
}

pub fn messages_threaded(st: &str) -> Node {
    m("div")
        .class("messages")
        .effect(&format!(
            "({st}.streamText, {st}.compacted, {st}.treeOpen, {st}.waiting, {st}.refreshStream($el))"
        ))
        .on("scroll", &format!("{st}.onScroll($event)"))
        .on(
            "click",
            "$event.target.tagName === 'IMG' && $store.lightbox.open($event.target.src)",
        )
        .kids(vec![
            m("div")
                .class("thread-row")
                .for_each(&format!("t in {st}.threads"))
                .key("t.id")
                .show(&format!("(!t.leaf || !t.message || {})", visible_event("t.message")))
                .bind("style", "('--d: ' + t.depth)")
                .kids(vec![
                    m("div")
                        .iff("!t.leaf")
                        .class("thread-slot")
                        .child(thread::row(st)),
                    m("div")
                        .iff("t.leaf && t.message")
                        .bind(
                            "class",
                            "('msg-block ' + (t.message.kind === 'user' ? 'msg-user' : '') + (($store.ident.loaded && t.message.from && t.message.from !== $store.ident.name) ? ' msg-from-other' : '') + (t.message.directReply ? ' msg-direct-reply' : ''))",
                        )
                        .kids(card_kids(st, "t.message")),
                ]),
            stage_event_card::running(st),
            m("div")
                .class("msg-block")
                .show(&format!("{st}.streamText"))
                .child(
                    streaming_answer(),
                ),
            m("div").class("stop-note").show(&format!("{st}.waiting && ({st}.stopping || {st}.stopUnconfirmed)"))
                .text(&format!("({st}.stopping ? 'Stopping…' : 'Stop not confirmed. Try again.')")),
        ]
        .into_iter()
        .chain(queued_card::queue_parts(st))
        .collect())
}

pub fn messages(st: &str) -> Node {
    m("div")
        .class("messages")
        .effect(&format!(
            "({st}.messages.length, {st}.window, {st}.streamText, {st}.streamReasoning, \
              {st}.compacted, {st}.treeOpen, $store.mode.advanced, {st}.waiting, \
              {st}.refreshStream($el))"
        ))
        .on("scroll", &format!("{st}.onScroll($event)"))
        .on(
            "click",
            "$event.target.tagName === 'IMG' && $store.lightbox.open($event.target.src)",
        )
        .kids(vec![
        m("div").class("vpad"),

        row(st, "m", card_kids(st, "m"))
            .for_each(&format!("m in {st}.window"))
            .key("m.id")
            .attr("data-mid", "")
            .bind("data-mid", "m.id")
            .attr("data-mkind", "")
            .bind("data-mkind", "m.kind")
            .show(&visible_event("m")),

        m("div").class("vpad"),

        stage_event_card::running(st),

        m("div")
            .class("turn-row in-turn")
            .show(&format!("$store.mode.advanced && {st}.streamReasoning"))
            .bind("style", &format!("('--agent-accent: ' + {st}.accentOf({st}.streamHandle))"))
            .kids(vec![
            crate::components::rail::rail(&format!("'in-turn no-dot' + {st}.streamEdges('reasoning', $store.mode.advanced)")),
            m("div").class("msg-block").child(
                reasoning_card::stream(st),
            )]),
        m("div")
            .class("turn-row in-turn")
            .show(&format!("{st}.streamText"))
            .bind("style", &format!("('--agent-accent: ' + {st}.accentOf({st}.streamHandle))"))
            .kids(vec![
                crate::components::rail::rail(&format!("'in-turn' + {st}.streamEdges('answer', $store.mode.advanced)")),
                m("div").class("msg-block").child(
                    streaming_answer(),
                ),
            ]),
        m("div").class("stop-note").show(&format!("{st}.waiting && ({st}.stopping || {st}.stopUnconfirmed)"))
            .text(&format!("({st}.stopping ? 'Stopping…' : 'Stop not confirmed. Try again.')")),
    ]
    .into_iter()
    .chain(queued_card::queue_parts(st))
    .collect())
}
