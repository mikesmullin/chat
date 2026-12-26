use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::Path;

use chrono::{DateTime, Datelike, Duration, Local, TimeZone, Utc};
use rusqlite::Connection;
use serde_json::{json, Value};

use crate::err::ApiError;

const DAY_MS: i64 = 86_400_000;

const CATS: [(&str, &str, &str); 8] = [
    ("system", "System Prompt", "0"),
    ("tools", "Tool Schemas", "1"),
    ("user", "User Messages", "2"),
    ("injected", "Injected Context", "3"),
    ("skills", "Skill Injections", "4"),
    ("assistant", "Assistant Messages", "5"),
    ("tool_calls", "Tool Calls", "6"),
    ("tool_results", "Tool Results", "7"),
];

fn cat_label(key: &str) -> &'static str {
    CATS.iter().find(|(k, _, _)| *k == key).map(|(_, l, _)| *l).unwrap_or("Other")
}

fn cat_slot(key: &str) -> &'static str {
    CATS.iter().find(|(k, _, _)| *k == key).map(|(_, _, s)| *s).unwrap_or("7")
}

fn parse_ms(s: &str) -> i64 {
    DateTime::parse_from_rfc3339(s)
        .map(|t| t.timestamp_millis())
        .unwrap_or(0)
}

fn iso_from_ms(ms: i64) -> String {
    Utc.timestamp_millis_opt(ms)
        .single()
        .map(|t| t.to_rfc3339_opts(chrono::SecondsFormat::Millis, true))
        .unwrap_or_default()
}

fn short_when(ms: i64) -> String {
    if ms <= 0 {
        return String::new();
    }
    Local
        .timestamp_millis_opt(ms)
        .single()
        .map(|t| t.format("%b %-d %H:%M").to_string())
        .unwrap_or_default()
}

fn day_key(ms: i64) -> String {
    Local
        .timestamp_millis_opt(ms)
        .single()
        .map(|t| t.format("%Y-%m-%d").to_string())
        .unwrap_or_default()
}

fn commas_u(n: u64) -> String {
    let s = n.to_string();
    let mut out = String::new();
    for (i, ch) in s.chars().enumerate() {
        if i > 0 && (s.len() - i) % 3 == 0 {
            out.push(',');
        }
        out.push(ch);
    }
    out
}

fn compact(n: f64) -> String {
    let a = n.abs();
    if a >= 1_000_000_000.0 {
        format!("{:.1}B", n / 1e9)
    } else if a >= 1_000_000.0 {
        format!("{:.1}M", n / 1e6)
    } else if a >= 10_000.0 {
        format!("{:.0}k", n / 1e3)
    } else if a >= 1_000.0 {
        format!("{:.1}k", n / 1e3)
    } else if a.fract() == 0.0 {
        format!("{n:.0}")
    } else {
        format!("{n:.1}")
    }
}

fn money(v: f64) -> String {
    if v >= 100.0 {
        format!("${}", commas_u(v.round() as u64))
    } else if v >= 0.995 {
        format!("${v:.2}")
    } else if v >= 0.00005 {
        format!("${v:.4}")
    } else {
        "$0".to_string()
    }
}

fn duration(ms: f64) -> String {
    let s = (ms.max(0.0) / 1000.0).round() as i64;
    if s >= 86_400 {
        return format!("{}d {}h", s / 86_400, (s % 86_400) / 3600);
    }
    if s >= 3600 {
        let m = (s % 3600) / 60;
        return if m > 0 { format!("{}h{}m", s / 3600, m) } else { format!("{}h", s / 3600) };
    }
    if s >= 60 {
        return format!("{}m{}s", s / 60, s % 60);
    }
    format!("{s}s")
}

fn pct(v: f64) -> String {
    format!("{v:.1}%")
}

fn est_tokens(text: &str) -> u64 {
    ((text.chars().count() as f64) / 4.0).ceil().max(1.0) as u64
}

fn clip(s: &str, n: usize) -> String {
    let mut out: String = s.chars().take(n).collect();
    if s.chars().count() > n {
        out.push('…');
    }
    out
}

#[derive(Clone, Default)]
struct Node {
    seq: i64,
    kind: String,
    role: String,
    tool_name: String,
    content: String,
    ts: i64,
    duration_ms: f64,
    payload: Value,
    prompt: u64,
    completion: u64,
    cached: u64,
    ttft: f64,
    gen_ms: f64,
    model: String,
    ok: Option<bool>,
}

impl Node {
    fn text(&self) -> String {
        if !self.content.is_empty() {
            return self.content.clone();
        }
        if let Some(s) = self.payload.get("content").and_then(Value::as_str) {
            return s.to_string();
        }
        if let Some(s) = self.payload.get("text").and_then(Value::as_str) {
            return s.to_string();
        }
        if let Some(s) = self.payload.get("message").and_then(Value::as_str) {
            return s.to_string();
        }
        if let Some(s) = self.payload.get("error").and_then(Value::as_str) {
            return s.to_string();
        }
        if let Some(args) = self.payload.get("args") {
            return serde_json::to_string(args).unwrap_or_default();
        }
        serde_json::to_string(&self.payload).unwrap_or_default()
    }

    fn tokens(&self) -> u64 {
        est_tokens(&self.text())
    }
}

fn rows<T>(
    c: &Connection,
    sql: &str,
    params: impl rusqlite::Params,
    map: impl FnMut(&rusqlite::Row<'_>) -> rusqlite::Result<T>,
) -> Vec<T> {
    let Ok(mut stmt) = c.prepare(sql) else { return Vec::new() };
    let Ok(iter) = stmt.query_map(params, map) else { return Vec::new() };
    iter.flatten().collect()
}

fn load_nodes(c: &Connection, ids: &[String]) -> HashMap<String, Vec<Node>> {
    let mut out: HashMap<String, Vec<Node>> = HashMap::new();
    if ids.is_empty() {
        return out;
    }
    let list = json!(ids).to_string();
    for row in rows(
        c,
        "SELECT conversation_id, seq, kind, COALESCE(role, ''), COALESCE(tool_name, ''),
                COALESCE(content, ''), COALESCE(ts, created_at), COALESCE(duration_ms, 0),
                COALESCE(payload, '{}'), COALESCE(gen_prompt_tokens, 0),
                COALESCE(gen_completion_tokens, 0), COALESCE(gen_ttft_ms, 0),
                COALESCE(gen_duration_ms, 0), ok
         FROM nodes WHERE conversation_id IN (SELECT value FROM json_each(?1))
         ORDER BY conversation_id, seq",
        [&list],
        |r| {
            Ok((
                r.get::<_, String>(0)?,
                Node {
                    seq: r.get(1)?,
                    kind: r.get(2)?,
                    role: r.get(3)?,
                    tool_name: r.get(4)?,
                    content: r.get(5)?,
                    ts: parse_ms(&r.get::<_, String>(6)?),
                    duration_ms: r.get(7)?,
                    payload: crate::db::parse_json(&r.get::<_, String>(8)?),
                    prompt: r.get::<_, i64>(9)?.max(0) as u64,
                    completion: r.get::<_, i64>(10)?.max(0) as u64,
                    cached: 0,
                    ttft: r.get(11)?,
                    gen_ms: r.get(12)?,
                    model: String::new(),
                    ok: match r.get::<_, Option<i64>>(13)? {
                        Some(v) => Some(v != 0),
                        None => None,
                    },
                },
            ))
        },
    ) {
        let (id, mut node) = row;
        node.cached = node
            .payload
            .get("cached_tokens")
            .and_then(Value::as_u64)
            .unwrap_or(0);
        node.model = node
            .payload
            .get("model")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string();
        out.entry(id).or_default().push(node);
    }
    out
}

fn skill_name_of(node: &Node) -> Option<String> {
    let lower = node.tool_name.to_ascii_lowercase();
    let payload = serde_json::to_string(&node.payload).unwrap_or_default();
    let hay = format!("{lower}\n{payload}");
    if !hay.to_ascii_lowercase().contains("skill") {
        return None;
    }
    if let Some(args) = node.payload.get("args") {
        for key in ["skill", "name", "path", "file", "file_path"] {
            if let Some(s) = args.get(key).and_then(Value::as_str) {
                if !s.is_empty() {
                    if let Some(base) = s.rsplit('/').next() {
                        if base.eq_ignore_ascii_case("SKILL.md") {
                            let parts: Vec<&str> = s.split('/').collect();
                            if parts.len() >= 2 {
                                return Some(parts[parts.len() - 2].to_string());
                            }
                        }
                        return Some(base.trim_end_matches(".md").to_string());
                    }
                    return Some(s.to_string());
                }
            }
        }
    }
    if lower.contains("skill") {
        return Some(node.tool_name.clone());
    }
    None
}

fn command_name_of(node: &Node) -> Option<String> {
    let name = node.tool_name.to_ascii_lowercase();
    let is_shell = name == "bash"
        || name.ends_with("__bash")
        || name.contains("shell")
        || name.contains("command")
        || name.ends_with("__exec");
    if !is_shell {
        return None;
    }
    let args = node.payload.get("args");
    let cmd = args
        .and_then(|a| a.get("command").or_else(|| a.get("cmd")).or_else(|| a.get("code")))
        .and_then(Value::as_str)
        .unwrap_or("");
    let first = cmd.split_whitespace().next().unwrap_or("");
    let program = first.rsplit('/').next().unwrap_or(first);
    if program.is_empty() {
        Some(node.tool_name.clone())
    } else {
        Some(program.to_string())
    }
}

fn file_activity_of(node: &Node) -> Option<(String, String)> {
    let name = node.tool_name.to_ascii_lowercase();
    let kind = if name.contains("read") || name.contains("view") {
        "read"
    } else if name.contains("write") || name.contains("edit") || name.contains("patch") {
        "write"
    } else if name.contains("search") || name.contains("grep") || name.contains("glob") || name.contains("find") {
        "search"
    } else if name.contains("image") {
        "image"
    } else {
        return None;
    };
    let args = node.payload.get("args");
    let path = args
        .and_then(|a| a.get("path").or_else(|| a.get("file")).or_else(|| a.get("file_path")).or_else(|| a.get("pattern")).or_else(|| a.get("query")))
        .and_then(Value::as_str)
        .unwrap_or("");
    if path.trim().is_empty() {
        return None;
    }
    Some((kind.to_string(), path.to_string()))
}

fn cost_of(model: &str, prompt: u64, completion: u64, cached: u64) -> f64 {
    let price = crate::aigw::price_of(model);
    let non_cached = prompt.saturating_sub(cached);
    price.cost(non_cached, completion, cached)
}

struct Step {
    seq: i64,
    ts: i64,
    prompt: u64,
    completion: u64,
    cached: u64,
    ttft: f64,
    duration_ms: f64,
    model: String,
    turn: u32,
    step: u32,
    tool_ms: f64,
    cost: f64,
    cats: BTreeMap<&'static str, u64>,
}

struct Analysis {
    nodes: Vec<Node>,
    steps: Vec<Step>,
    turns: u64,
    tool_calls: u64,
    answers: u64,
    reasoning_tokens: u64,
    input_tokens: u64,
    output_tokens: u64,
    total_tokens: u64,
    cached_tokens: u64,
    cost: f64,
    prompt_tokens: u64,
    model_ms: f64,
    tool_ms: f64,
    active_ms: f64,
    ttft_sum: f64,
    ttft_n: u64,
    decode_ms: f64,
    decode_tokens: u64,
    context_used: u64,
    context_window: u64,
    cats: BTreeMap<&'static str, u64>,
    events: Vec<Value>,
    commands: BTreeMap<String, (u64, i64)>,
    skills: BTreeMap<String, (u64, i64)>,
    files: BTreeMap<String, (u64, i64, String)>,
    tool_names: BTreeMap<String, (u64, i64)>,
    participants: Vec<Value>,
    first_ts: i64,
    last_ts: i64,
}

fn scale_cats(raw: &BTreeMap<&'static str, u64>, target: u64) -> BTreeMap<&'static str, u64> {
    let sum: u64 = raw.values().sum();
    if sum == 0 {
        return raw.clone();
    }
    let mut out = BTreeMap::new();
    let mut used = 0u64;
    for (k, v) in raw {
        let scaled = ((*v as f64) * (target as f64) / (sum as f64)).round() as u64;
        out.insert(*k, scaled);
        used += scaled;
    }
    if let Some(first) = CATS.iter().map(|(k, _, _)| *k).find(|k| out.contains_key(k)) {
        let diff = target.saturating_sub(used);
        if let Some(v) = out.get_mut(first) {
            *v += diff;
        }
    }
    out
}

fn analyze(nodes: &[Node], context_window: u64) -> Analysis {
    let mut a = Analysis {
        nodes: nodes.to_vec(),
        steps: Vec::new(),
        turns: 0,
        tool_calls: 0,
        answers: 0,
        reasoning_tokens: 0,
        input_tokens: 0,
        output_tokens: 0,
        total_tokens: 0,
        cached_tokens: 0,
        cost: 0.0,
        prompt_tokens: 0,
        model_ms: 0.0,
        tool_ms: 0.0,
        active_ms: 0.0,
        ttft_sum: 0.0,
        ttft_n: 0,
        decode_ms: 0.0,
        decode_tokens: 0,
        context_used: 0,
        context_window: if context_window == 0 { 128_000 } else { context_window },
        cats: BTreeMap::new(),
        events: Vec::new(),
        commands: BTreeMap::new(),
        skills: BTreeMap::new(),
        files: BTreeMap::new(),
        tool_names: BTreeMap::new(),
        participants: Vec::new(),
        first_ts: 0,
        last_ts: 0,
    };
    let mut cats: BTreeMap<&'static str, u64> = CATS.iter().map(|(k, _, _)| (*k, 0u64)).collect();
    let mut tool_names: HashSet<String> = HashSet::new();
    let mut open_calls: HashMap<String, i64> = HashMap::new();
    let mut step_tool_ms = 0.0f64;
    let mut turn = 0u32;
    let mut step_no = 0u32;
    let mut prev_model = String::new();
    let mut prev_system = String::new();
    let mut prev_injected = String::new();
    for n in nodes {
        if n.ts > 0 {
            if a.first_ts == 0 || n.ts < a.first_ts {
                a.first_ts = n.ts;
            }
            if n.ts > a.last_ts {
                a.last_ts = n.ts;
            }
        }
        match n.kind.as_str() {
            "context_window" if n.role == "user" => {
                turn += 1;
                step_no = 0;
                a.turns += 1;
                let t = n.tokens();
                *cats.entry("user").or_default() += t;
                a.events.push(json!({
                    "seq": n.seq, "at": iso_from_ms(n.ts), "atLabel": short_when(n.ts),
                    "kind": "user", "label": "User message", "detail": clip(&n.text(), 160),
                    "tokens": t, "tokensDisplay": compact(t as f64), "category": "user",
                }));
            }
            "context_window" if n.role == "assistant" => {
                a.answers += 1;
                let t = n.tokens();
                *cats.entry("assistant").or_default() += t;
            }
            "system" => {
                let text = n.text();
                let t = n.tokens();
                cats.insert("system", t);
                if text != prev_system {
                    let first = prev_system.is_empty();
                    prev_system = text.clone();
                    a.events.push(json!({
                        "seq": n.seq, "at": iso_from_ms(n.ts), "atLabel": short_when(n.ts),
                        "kind": "system", "label": if first { "System prompt" } else { "System prompt updated" },
                        "detail": clip(text.lines().next().unwrap_or(""), 160),
                        "tokens": t, "tokensDisplay": compact(t as f64), "category": "system",
                    }));
                }
            }
            "agent_prompt" => {
                let text = n.text();
                let t = n.tokens();
                cats.insert("injected", t);
                if text != prev_injected {
                    let first = prev_injected.is_empty();
                    prev_injected = text.clone();
                    a.events.push(json!({
                        "seq": n.seq, "at": iso_from_ms(n.ts), "atLabel": short_when(n.ts),
                        "kind": "inject", "label": if first { "Injected context" } else { "Re-injected context" },
                        "detail": clip(text.lines().next().unwrap_or(""), 160),
                        "tokens": t, "tokensDisplay": compact(t as f64), "category": "injected",
                    }));
                }
            }
            "reasoning" => {
                let t = n.tokens();
                a.reasoning_tokens += t;
                *cats.entry("assistant").or_default() += t;
            }
            "tool_call" => {
                a.tool_calls += 1;
                let t = n.tokens();
                *cats.entry("tool_calls").or_default() += t;
                let name = if n.tool_name.is_empty() {
                    n.payload.get("name").and_then(Value::as_str).unwrap_or("tool").to_string()
                } else {
                    n.tool_name.clone()
                };
                if !name.is_empty() {
                    tool_names.insert(name.clone());
                    let e = a.tool_names.entry(name.clone()).or_insert((0, n.ts));
                    e.0 += 1;
                    e.1 = e.1.max(n.ts);
                }
                if let Some(id) = n.payload.get("id").and_then(Value::as_str) {
                    open_calls.insert(id.to_string(), n.ts);
                }
                if let Some(cmd) = command_name_of(n) {
                    let e = a.commands.entry(cmd).or_insert((0, n.ts));
                    e.0 += 1;
                    e.1 = e.1.max(n.ts);
                }
                if let Some(skill) = skill_name_of(n) {
                    let e = a.skills.entry(skill).or_insert((0, n.ts));
                    e.0 += 1;
                    e.1 = e.1.max(n.ts);
                }
                if let Some((kind, path)) = file_activity_of(n) {
                    let e = a.files.entry(path).or_insert((0, n.ts, kind));
                    e.0 += 1;
                    e.1 = e.1.max(n.ts);
                }
            }
            "tool_result" => {
                let t = n.tokens();
                *cats.entry("tool_results").or_default() += t;
                let mut ms = n.duration_ms.max(0.0);
                if let Some(id) = n.payload.get("tool_call_id").and_then(Value::as_str) {
                    if let Some(start) = open_calls.remove(id) {
                        if ms <= 0.0 && n.ts > start {
                            ms = (n.ts - start) as f64;
                        }
                    }
                }
                if ms > 0.0 {
                    step_tool_ms += ms;
                    a.tool_ms += ms;
                }
                if let Some(skill) = skill_name_of(n) {
                    let e = a.skills.entry(skill).or_insert((0, n.ts));
                    e.0 += 1;
                    e.1 = e.1.max(n.ts);
                }
            }
            "error" | "stopped" | "approval" => {
                a.events.push(json!({
                    "seq": n.seq, "at": iso_from_ms(n.ts), "atLabel": short_when(n.ts),
                    "kind": n.kind, "label": match n.kind.as_str() {
                        "error" => "Error", "stopped" => "Stopped", _ => "Approval",
                    },
                    "detail": clip(&n.text(), 180),
                    "tokens": 0, "tokensDisplay": "", "category": n.kind,
                }));
            }
            k if k.contains("compact") || k.contains("prune") => {
                a.events.push(json!({
                    "seq": n.seq, "at": iso_from_ms(n.ts), "atLabel": short_when(n.ts),
                    "kind": if k.contains("compact") { "compact" } else { "prune" },
                    "label": if k.contains("compact") { "Compaction" } else { "Prune" },
                    "detail": clip(&n.text(), 180),
                    "tokens": n.tokens(), "tokensDisplay": compact(n.tokens() as f64),
                    "category": "injected",
                }));
            }
            "gen_info" => {
                step_no += 1;
                let tools = tool_names.len() as u64 * 120;
                cats.insert("tools", tools);
                a.input_tokens += n.prompt;
                a.output_tokens += n.completion;
                a.prompt_tokens += n.prompt;
                let total = if n.prompt + n.completion > 0 { n.prompt + n.completion } else { n.tokens() };
                a.total_tokens += total;
                a.cached_tokens += n.cached;
                let model = if n.model.is_empty() { "default".to_string() } else { n.model.clone() };
                let cost = cost_of(&model, n.prompt, n.completion, n.cached);
                a.cost += cost;
                let gen_ms = if n.gen_ms > 0.0 {
                    n.gen_ms
                } else if n.duration_ms > 0.0 {
                    n.duration_ms
                } else {
                    0.0
                };
                let model_ms = (gen_ms - step_tool_ms).max(0.0);
                a.model_ms += model_ms;
                if n.ttft > 0.0 {
                    a.ttft_sum += n.ttft;
                    a.ttft_n += 1;
                }
                let decode = (gen_ms - n.ttft).max(0.0);
                if decode > 0.0 && n.completion > 0 {
                    a.decode_ms += decode;
                    a.decode_tokens += n.completion;
                }
                let raw_total: u64 = cats.values().sum();
                let target = if n.prompt > 0 { n.prompt } else { raw_total };
                a.context_used = target;
                let scaled = if target > 0 { scale_cats(&cats, target) } else { cats.clone() };
                if !prev_model.is_empty() && prev_model != model {
                    a.events.push(json!({
                        "seq": n.seq, "at": iso_from_ms(n.ts), "atLabel": short_when(n.ts),
                        "kind": "model", "label": "Model switch",
                        "detail": format!("{prev_model} -> {model}"),
                        "tokens": 0, "tokensDisplay": "", "category": "model",
                    }));
                }
                prev_model = model.clone();
                a.steps.push(Step {
                    seq: n.seq,
                    ts: n.ts,
                    prompt: n.prompt,
                    completion: n.completion,
                    cached: n.cached,
                    ttft: n.ttft,
                    duration_ms: gen_ms,
                    model,
                    turn,
                    step: step_no,
                    tool_ms: step_tool_ms,
                    cost,
                    cats: scaled,
                });
                step_tool_ms = 0.0;
            }
            _ => {}
        }
    }
    if a.steps.is_empty() {
        cats.insert("tools", tool_names.len() as u64 * 120);
        let raw_total: u64 = cats.values().sum();
        a.context_used = raw_total;
        a.cats = cats;
    } else {
        a.cats = a.steps.last().map(|s| s.cats.clone()).unwrap_or(cats);
    }
    let mut active = 0.0f64;
    let mut prev_end = 0i64;
    for s in &a.steps {
        let started = s.ts - s.duration_ms as i64;
        if prev_end > 0 && started > prev_end {
            active += ((started - prev_end) as f64).min(300_000.0);
        }
        active += s.duration_ms;
        prev_end = s.ts;
    }
    a.active_ms = if active > 0.0 {
        active
    } else if a.last_ts > a.first_ts {
        (a.last_ts - a.first_ts) as f64
    } else {
        a.model_ms + a.tool_ms
    };
    a.events.sort_by_key(|e| e.get("seq").and_then(Value::as_i64).unwrap_or(0));
    if a.events.len() > 240 {
        let start = a.events.len() - 240;
        a.events = a.events.split_off(start);
    }
    a
}

fn parts_of(cats: &BTreeMap<&'static str, u64>, total_override: Option<u64>) -> (Vec<Value>, u64) {
    let total: u64 = total_override.unwrap_or_else(|| cats.values().sum());
    let denom = if total > 0 { total } else { 1 };
    let mut parts = Vec::new();
    let mut offset = 0.0f64;
    for (key, label, slot) in CATS {
        let v = *cats.get(key).unwrap_or(&0);
        if v == 0 {
            continue;
        }
        let frac = v as f64 / denom as f64;
        parts.push(json!({
            "key": key, "label": label, "slot": slot,
            "tokens": v, "tokensDisplay": compact(v as f64),
            "frac": frac, "offset": offset,
            "pct": pct(frac * 100.0),
        }));
        offset += frac;
    }
    (parts, total)
}

fn timing_of(a: &Analysis) -> Value {
    let active = a.active_ms.max(a.model_ms + a.tool_ms).max(1.0);
    let overhead = (a.active_ms - a.model_ms - a.tool_ms).max(0.0);
    let tps = if a.decode_ms > 0.0 { a.decode_tokens as f64 / (a.decode_ms / 1000.0) } else { 0.0 };
    let ttft = if a.ttft_n > 0 { a.ttft_sum / a.ttft_n as f64 } else { 0.0 };
    let segs = vec![
        json!({"key": "model", "label": "Model calls", "slot": "0", "value": a.model_ms, "display": duration(a.model_ms), "frac": a.model_ms / active, "pct": pct(a.model_ms / active * 100.0)}),
        json!({"key": "tools", "label": "Tool runs", "slot": "1", "value": a.tool_ms, "display": duration(a.tool_ms), "frac": a.tool_ms / active, "pct": pct(a.tool_ms / active * 100.0)}),
        json!({"key": "overhead", "label": "Overhead", "slot": "2", "value": overhead, "display": duration(overhead), "frac": overhead / active, "pct": pct(overhead / active * 100.0)}),
    ];
    json!({
        "activeMs": a.active_ms, "activeDisplay": duration(a.active_ms),
        "modelMs": a.model_ms, "toolMs": a.tool_ms, "overheadMs": overhead,
        "ttftMs": ttft, "ttftDisplay": if a.ttft_n > 0 { format!("{ttft:.0}ms") } else { "—".into() },
        "tps": tps, "tpsDisplay": if tps > 0.0 { format!("{tps:.0} tok/s") } else { "—".into() },
        "calls": a.steps.len() as u64, "steps": a.steps.len() as u64,
        "segments": segs,
        "activeSub": format!("{} model calls", commas_u(a.steps.len() as u64)),
    })
}

fn tally_json(map: &BTreeMap<String, (u64, i64)>, limit: usize) -> Vec<Value> {
    let mut rows: Vec<(&String, &(u64, i64))> = map.iter().collect();
    rows.sort_by(|a, b| b.1 .0.cmp(&a.1 .0).then_with(|| b.1 .1.cmp(&a.1 .1)));
    rows.into_iter()
        .take(limit)
        .enumerate()
        .map(|(i, (name, (count, at)))| {
            json!({
                "key": format!("tally-{i}-{name}"),
                "label": name,
                "count": count,
                "countDisplay": commas_u(*count),
                "last": iso_from_ms(*at),
                "lastDisplay": short_when(*at),
                "slot": (i % 6).to_string(),
                "value": commas_u(*count),
            })
        })
        .collect()
}

fn file_tally_json(map: &BTreeMap<String, (u64, i64, String)>, limit: usize) -> Vec<Value> {
    let mut rows: Vec<(&String, &(u64, i64, String))> = map.iter().collect();
    rows.sort_by(|a, b| b.1 .0.cmp(&a.1 .0).then_with(|| b.1 .1.cmp(&a.1 .1)));
    rows.into_iter()
        .take(limit)
        .enumerate()
        .map(|(i, (path, (count, at, kind)))| {
            json!({
                "key": format!("file-{i}-{path}"),
                "label": path,
                "kind": kind,
                "count": count,
                "countDisplay": commas_u(*count),
                "last": iso_from_ms(*at),
                "lastDisplay": short_when(*at),
                "slot": match kind.as_str() { "read" => "0", "write" => "1", "search" => "2", _ => "3" },
                "value": commas_u(*count),
            })
        })
        .collect()
}

fn node_category(n: &Node) -> Option<&'static str> {
    match n.kind.as_str() {
        "system" => Some("system"),
        "context_window" if n.role == "user" => Some("user"),
        "context_window" if n.role == "assistant" => Some("assistant"),
        "agent_prompt" => Some("injected"),
        "reasoning" => Some("assistant"),
        "tool_call" => Some("tool_calls"),
        "tool_result" => Some("tool_results"),
        _ => None,
    }
}

fn node_row(n: &Node, cat: &str, label: &str) -> Value {
    let text = n.text();
    let tokens = n.tokens();
    let ok = n
        .payload
        .get("ok")
        .and_then(Value::as_bool)
        .or_else(|| n.payload.get("success").and_then(Value::as_bool));
    let status = match n.kind.as_str() {
        "tool_result" => {
            if ok == Some(false) || n.payload.get("error").is_some() {
                "error"
            } else {
                "ok"
            }
        }
        _ => "",
    };
    json!({
        "key": format!("n{}-{cat}", n.seq),
        "seq": n.seq,
        "category": cat,
        "catLabel": cat_label(cat),
        "slot": cat_slot(cat),
        "kind": n.kind,
        "toolName": n.tool_name,
        "label": label,
        "tokens": tokens,
        "tokensDisplay": compact(tokens as f64),
        "preview": clip(&text, 2400),
        "lines": text.lines().count(),
        "status": status,
        "at": iso_from_ms(n.ts),
        "atLabel": short_when(n.ts),
        "durationDisplay": if n.duration_ms > 0.0 { duration(n.duration_ms) } else { String::new() },
    })
}

fn browser_items(nodes: &[Node], seq_limit: i64) -> Vec<Value> {
    let eligible: Vec<&Node> = nodes.iter().filter(|n| n.seq <= seq_limit && node_category(n).is_some()).collect();
    let last_system = eligible.iter().rev().find(|n| n.kind == "system").map(|n| n.seq).unwrap_or(-1);
    let last_injected = eligible.iter().rev().find(|n| n.kind == "agent_prompt").map(|n| n.seq).unwrap_or(-1);
    let mut items: Vec<Value> = Vec::new();
    for n in eligible {
        let cat = node_category(n).unwrap_or("assistant");
        if n.kind == "system" && n.seq != last_system {
            continue;
        }
        if n.kind == "agent_prompt" && n.seq != last_injected {
            continue;
        }
        let label = match n.kind.as_str() {
            "system" => "System prompt".to_string(),
            "agent_prompt" => "Injected context".to_string(),
            "context_window" if n.role == "user" => "User message".to_string(),
            "context_window" if n.role == "assistant" => "Assistant message".to_string(),
            "reasoning" => "Reasoning".to_string(),
            "tool_call" => format!("{} call", if n.tool_name.is_empty() { "tool" } else { &n.tool_name }),
            "tool_result" => format!("{} result", if n.tool_name.is_empty() { "tool" } else { &n.tool_name }),
            _ => n.kind.clone(),
        };
        items.push(node_row(n, cat, &label));
    }
    if items.len() > 260 {
        let start = items.len() - 260;
        items = items.split_off(start);
    }
    items
}

fn participants_of(c: &Connection, id: &str) -> Vec<Value> {
    rows(
        c,
        "SELECT handle, kind, COALESCE(display_name, ''), COALESCE(role, ''),
                COALESCE(agent_name, ''), COALESCE(model, '')
         FROM participants WHERE conversation_id = ?1 ORDER BY seat, id",
        [id],
        |r| {
            Ok(json!({
                "handle": r.get::<_, String>(0)?,
                "kind": r.get::<_, String>(1)?,
                "displayName": r.get::<_, String>(2)?,
                "role": r.get::<_, String>(3)?,
                "agentName": r.get::<_, String>(4)?,
                "model": r.get::<_, String>(5)?,
            }))
        },
    )
}

fn note_of() -> &'static str {
    if crate::aigw::url().is_none() {
        "AIGW_URL is not set for this server, so model pricing is unavailable and cost reads $0."
    } else {
        ""
    }
}

pub fn session(root: &Path, id: &str, selected_step: Option<i64>) -> Result<Value, ApiError> {
    crate::db::with(root, |c| -> Result<Value, ApiError> {
        let mut conv = rows(
            c,
            "SELECT id, COALESCE(title, ''), COALESCE(agent, ''), COALESCE(model, ''),
                    COALESCE(status, ''), COALESCE(context_window, 0), COALESCE(team, ''),
                    COALESCE(activity, ''), COALESCE(project, ''), COALESCE(project_root, ''),
                    COALESCE(sandbox, ''), COALESCE(created_at, ''), COALESCE(updated_at, ''),
                    COALESCE(turns, 0)
             FROM conversation WHERE id = ?1 OR substr(id, 1, 6) = ?2 LIMIT 1",
            rusqlite::params![id, id],
            |r| {
                Ok(json!({
                    "id": r.get::<_, String>(0)?,
                    "title": r.get::<_, String>(1)?,
                    "agent": r.get::<_, String>(2)?,
                    "model": r.get::<_, String>(3)?,
                    "status": r.get::<_, String>(4)?,
                    "contextWindow": r.get::<_, i64>(5)?.max(0) as u64,
                    "team": r.get::<_, String>(6)?,
                    "activity": r.get::<_, String>(7)?,
                    "project": r.get::<_, String>(8)?,
                    "projectRoot": r.get::<_, String>(9)?,
                    "sandbox": r.get::<_, String>(10)?,
                    "createdAt": r.get::<_, String>(11)?,
                    "updatedAt": r.get::<_, String>(12)?,
                    "turnsStored": r.get::<_, i64>(13)?,
                }))
            },
        );
        let session = conv.pop().ok_or_else(|| ApiError::not_found("session_not_found", format!("session '{id}' not found")))?;
        let real_id = session["id"].as_str().unwrap_or(id).to_string();
        let cw = session["contextWindow"].as_u64().unwrap_or(0);
        let nodes = load_nodes(c, &[real_id.clone()]).remove(&real_id).unwrap_or_default();
        let a = analyze(&nodes, cw);
        let participants = participants_of(c, &real_id);

        let last_seq = a.steps.last().map(|s| s.seq).unwrap_or(0);
        let selected_seq = selected_step
            .filter(|seq| a.steps.iter().any(|s| s.seq == *seq))
            .unwrap_or(last_seq);
        let selected_idx = a.steps.iter().position(|s| s.seq == selected_seq);
        let live = selected_idx.map(|i| i + 1 == a.steps.len()).unwrap_or(true);

        let _steps_n = a.steps.len().max(1);
        let max_step_total = a.steps.iter().map(|s| s.prompt.max(1)).max().unwrap_or(1);
        let timeline: Vec<Value> = a
            .steps
            .iter()
            .map(|s| {
                let (parts, total) = parts_of(&s.cats, Some(s.prompt));
                let cache_hit = if s.prompt > 0 { pct(s.cached as f64 / s.prompt as f64 * 100.0) } else { "—".into() };
                json!({
                    "seq": s.seq,
                    "key": format!("step-{}", s.seq),
                    "label": format!("T{}·S{}", s.turn, s.step),
                    "turn": s.turn,
                    "step": s.step,
                    "stepsInTurn": a.steps.iter().filter(|x| x.turn == s.turn).count(),
                    "at": iso_from_ms(s.ts),
                    "atLabel": short_when(s.ts),
                    "total": total,
                    "totalDisplay": compact(total as f64),
                    "barPct": if max_step_total > 0 { total as f64 / max_step_total as f64 * 100.0 } else { 0.0 },
                    "prompt": s.prompt,
                    "promptDisplay": compact(s.prompt as f64),
                    "output": s.completion,
                    "outputDisplay": compact(s.completion as f64),
                    "cached": s.cached,
                    "cacheHit": cache_hit,
                    "ttftMs": s.ttft,
                    "ttftDisplay": if s.ttft > 0.0 { format!("{:.0}ms", s.ttft) } else { "—".into() },
                    "durationMs": s.duration_ms,
                    "durationDisplay": duration(s.duration_ms),
                    "cost": s.cost,
                    "costDisplay": money(s.cost),
                    "model": s.model,
                    "parts": parts,
                })
            })
            .collect();

        let (current_parts, _current_total) = parts_of(&a.cats, Some(a.context_used));
        let cw = a.context_window;
        let used_pct = if cw > 0 { a.context_used as f64 / cw as f64 * 100.0 } else { 0.0 };
        let current = json!({
            "used": a.context_used,
            "usedDisplay": compact(a.context_used as f64),
            "window": cw,
            "windowDisplay": compact(cw as f64),
            "pct": pct(used_pct),
            "pctValue": used_pct,
            "parts": current_parts,
            "segments": current_parts,
        });

        let browser_steps: Vec<Value> = timeline
            .iter()
            .map(|s| json!({
                "seq": s["seq"], "label": s["label"], "atLabel": s["atLabel"],
                "totalDisplay": s["totalDisplay"], "promptDisplay": s["promptDisplay"],
                "selected": s["seq"].as_i64() == Some(selected_seq),
            }))
            .collect();
        let items = browser_items(&nodes, selected_seq);
        let selected_step_data = selected_idx.map(|i| &a.steps[i]);
        let selected_label = if selected_step.is_none() {
            "Live · Latest Request".to_string()
        } else if let Some(s) = selected_step_data {
            format!("Turn {} · Step {} of {}", s.turn, s.step, a.steps.iter().filter(|x| x.turn == s.turn).count())
        } else {
            "Live · Latest Request".to_string()
        };
        let cat_counts: BTreeMap<String, (u64, u64)> = {
            let mut m = BTreeMap::new();
            for it in &items {
                let cat = it["category"].as_str().unwrap_or("").to_string();
                let e = m.entry(cat).or_insert((0, 0));
                e.0 += 1;
                e.1 += it["tokens"].as_u64().unwrap_or(0);
            }
            m
        };
        let categories: Vec<Value> = CATS
            .iter()
            .filter_map(|(k, l, slot)| {
                let (n, t) = cat_counts.get(*k).copied().unwrap_or((0, 0));
                if n == 0 {
                    return None;
                }
                Some(json!({
                    "key": k, "label": l, "slot": slot,
                    "count": n, "countDisplay": commas_u(n),
                    "tokens": t, "tokensDisplay": compact(t as f64),
                }))
            })
            .collect();
        let browser = json!({
            "title": "Context Browser",
            "live": live,
            "selectedSeq": selected_seq,
            "selectedLabel": selected_label,
            "steps": browser_steps,
            "categories": categories,
            "items": items,
            "actualPrompt": if a.context_used > 0 { compact(a.context_used as f64) } else { "—".into() },
            "actualOutput": selected_step_data.map(|s| compact(s.completion as f64)).unwrap_or_else(|| "—".into()),
            "actualCache": selected_step_data
                .map(|s| if s.prompt > 0 { pct(s.cached as f64 / s.prompt as f64 * 100.0) } else { "—".into() })
                .unwrap_or_else(|| "—".into()),
            "dna": false,
        });

        let cache_hit = if a.prompt_tokens > 0 {
            pct(a.cached_tokens as f64 / a.prompt_tokens as f64 * 100.0)
        } else {
            "—".to_string()
        };
        let timing = timing_of(&a);
        let skill_loads = a.skills.values().map(|(n, _)| *n).sum::<u64>();
        let stats = json!({
            "turns": a.turns, "turnsDisplay": commas_u(a.turns),
            "steps": a.steps.len(), "stepsDisplay": commas_u(a.steps.len() as u64),
            "humanInputs": a.turns, "humanInputsDisplay": commas_u(a.turns),
            "toolCalls": a.tool_calls, "toolCallsDisplay": commas_u(a.tool_calls),
            "answers": a.answers, "answersDisplay": commas_u(a.answers),
            "reasoningTokens": a.reasoning_tokens, "reasoningDisplay": compact(a.reasoning_tokens as f64),
            "skillLoads": skill_loads, "skillLoadsDisplay": commas_u(skill_loads),
            "inputTokens": a.input_tokens, "inputDisplay": compact(a.input_tokens as f64),
            "outputTokens": a.output_tokens, "outputDisplay": compact(a.output_tokens as f64),
            "totalTokens": a.total_tokens, "totalDisplay": compact(a.total_tokens as f64),
            "cachedTokens": a.cached_tokens, "cachedDisplay": compact(a.cached_tokens as f64),
            "cacheHit": cache_hit,
            "cost": a.cost, "costDisplay": money(a.cost),
            "activeMs": a.active_ms, "activeDisplay": duration(a.active_ms),
            "ttftMs": timing["ttftMs"], "ttftDisplay": timing["ttftDisplay"],
            "tps": timing["tps"], "tpsDisplay": timing["tpsDisplay"],
            "toolMs": a.tool_ms, "toolDisplay": duration(a.tool_ms),
            "modelMs": a.model_ms, "modelDisplay": duration(a.model_ms),
            "overheadMs": timing["overheadMs"], "overheadDisplay": duration(timing["overheadMs"].as_f64().unwrap_or(0.0)),
            "participants": participants.len(),
        });

        let info = vec![
            json!({"label": "Session", "value": clip(session["title"].as_str().unwrap_or(""), 80), "mono": false}),
            json!({"label": "Agent", "value": session["agent"].as_str().unwrap_or(""), "mono": true}),
            json!({"label": "Model", "value": if session["model"].as_str().unwrap_or("").is_empty() { "default" } else { session["model"].as_str().unwrap_or("") }, "mono": true}),
            json!({"label": "Status", "value": session["status"].as_str().unwrap_or(""), "mono": false}),
            json!({"label": "Scope", "value": format!("{}/{}", session["team"].as_str().unwrap_or(""), session["activity"].as_str().unwrap_or("")), "mono": true}),
            json!({"label": "Project", "value": session["project"].as_str().unwrap_or(""), "mono": true}),
            json!({"label": "Created", "value": short_when(parse_ms(session["createdAt"].as_str().unwrap_or(""))), "mono": false}),
            json!({"label": "Updated", "value": short_when(parse_ms(session["updatedAt"].as_str().unwrap_or(""))), "mono": false}),
            json!({"label": "Context window", "value": compact(cw as f64), "mono": true}),
        ];

        Ok(json!({
            "ok": true,
            "session": session,
            "stats": stats,
            "current": current,
            "timeline": timeline,
            "browser": browser,
            "events": a.events,
            "timing": timing,
            "tallies": {
                "tools": {"title": "Tool Calls", "sub": "What ran, how often, and how recently", "rows": tally_json(&a.tool_names, 12)},
                "commands": {"title": "Command Executions", "sub": "Programs the agent leaned on", "rows": tally_json(&a.commands, 12)},
                "skills": {"title": "Skill Loads", "sub": "Skills injected or loaded", "rows": tally_json(&a.skills, 12)},
                "files": {"title": "File Activity", "sub": "Files read, written or searched", "rows": file_tally_json(&a.files, 20)},
            },
            "participants": participants,
            "info": info,
            "note": note_of(),
        }))
    })?
}

#[derive(Default)]
struct ToolPerf {
    calls: u64,
    failures: u64,
    total_ms: f64,
    failed_ms: f64,
    slow_ms: f64,
    slow_failures: u64,
    failed_slow: u64,
    slowest_ms: f64,
    slow_count: u64,
    last_ts: i64,
}

#[allow(clippy::too_many_arguments)]
fn record_perf(
    map: &mut BTreeMap<String, ToolPerf>,
    calls: &mut Vec<(i64, Value)>,
    name: &str,
    at_ts: i64,
    dur_ms: f64,
    has_result: bool,
    ok: bool,
    input: &str,
    output: &str,
    conv: &Conv,
) {
    if name.is_empty() {
        return;
    }
    let entry = map.entry(name.to_string()).or_default();
    entry.calls += 1;
    entry.total_ms += dur_ms;
    if !ok {
        entry.failures += 1;
        entry.failed_ms += dur_ms;
    }
    if dur_ms >= 10_000.0 {
        entry.slow_count += 1;
        entry.slow_ms += dur_ms;
        if !ok {
            entry.slow_failures += 1;
        }
        if !ok {
            entry.failed_slow += 1;
        }
    }
    if dur_ms > entry.slowest_ms {
        entry.slowest_ms = dur_ms;
    }
    entry.last_ts = entry.last_ts.max(at_ts);
    let rec = json!({
        "ts": at_ts,
        "key": format!("call-{}-{}", at_ts, calls.len()),
        "at": iso_from_ms(at_ts),
        "atLabel": short_when(at_ts),
        "name": name,
        "sessionId": conv.id,
        "sessionShort": conv.id.chars().take(6).collect::<String>(),
        "sessionTitle": if conv.title.is_empty() { "Untitled session" } else { &conv.title },
        "durationMs": dur_ms,
        "durationDisplay": if has_result { duration(dur_ms) } else { "—".into() },
        "status": if ok { "ok" } else { "error" },
        "input": clip(input, 1800),
        "output": clip(output, 1800),
    });
    calls.push((at_ts, rec));
}

fn perf_section(
    map: &BTreeMap<String, ToolPerf>,
    calls_in: Vec<(i64, Value)>,
    noun: &str,
    threshold: f64,
) -> Value {
    let mut rows: Vec<(&String, &ToolPerf)> = map.iter().collect();
    rows.sort_by(|a, b| {
        b.1.calls
            .cmp(&a.1.calls)
            .then_with(|| b.1.total_ms.total_cmp(&a.1.total_ms))
    });
    let total_calls: u64 = map.values().map(|p| p.calls).sum();
    let total_failures: u64 = map.values().map(|p| p.failures).sum();
    let total_ms: f64 = map.values().map(|p| p.total_ms).sum();
    let total_slow: u64 = map.values().map(|p| p.slow_count).sum();
    let make_summary = |calls: u64,
                        unique: usize,
                        failures: u64,
                        slow: u64,
                        total_ms: f64,
                        slow_ms: f64,
                        slow_failures: u64| {
        let avg = if calls > 0 { total_ms / calls as f64 } else { 0.0 };
        let rate = if calls > 0 {
            pct(failures as f64 / calls as f64 * 100.0)
        } else {
            "—".to_string()
        };
        json!({
            "totalCalls": calls,
            "totalCallsDisplay": commas_u(calls),
            "unique": unique,
            "uniqueDisplay": commas_u(unique as u64),
            "failures": failures,
            "failuresDisplay": commas_u(failures),
            "failureRate": rate,
            "totalMs": total_ms,
            "totalDisplay": duration(total_ms),
            "avgMs": avg,
            "avgDisplay": duration(avg),
            "slowCount": slow,
            "slowDisplay": commas_u(slow),
            "slowThreshold": threshold,
            "slowMs": slow_ms,
            "slowFailures": slow_failures,
        })
    };
    let fail_calls = total_failures;
    let fail_unique = map.values().filter(|p| p.failures > 0).count();
    let fail_ms: f64 = map.values().map(|p| p.failed_ms).sum();
    let fail_slow: u64 = map.values().map(|p| p.failed_slow).sum();
    let slow_calls = total_slow;
    let slow_unique = map.values().filter(|p| p.slow_count > 0).count();
    let slow_ms: f64 = map.values().map(|p| p.slow_ms).sum();
    let slow_failures: u64 = map.values().map(|p| p.slow_failures).sum();
    let functions: Vec<Value> = rows
        .iter()
        .enumerate()
        .map(|(i, (name, p))| {
            let avg = if p.calls > 0 { p.total_ms / p.calls as f64 } else { 0.0 };
            json!({
                "key": format!("fn-{i}"),
                "label": name,
                "slot": (i % 8).to_string(),
                "calls": p.calls,
                "callsDisplay": commas_u(p.calls),
                "failures": p.failures,
                "failuresDisplay": commas_u(p.failures),
                "failureRate": if p.calls > 0 { pct(p.failures as f64 / p.calls as f64 * 100.0) } else { "—".into() },
                "totalMs": p.total_ms,
                "totalDisplay": duration(p.total_ms),
                "avgMs": avg,
                "avgDisplay": duration(avg),
                "slowestMs": p.slowest_ms,
                "slowestDisplay": duration(p.slowest_ms),
                "slowCount": p.slow_count,
                "slowDisplay": commas_u(p.slow_count),
                "last": iso_from_ms(p.last_ts),
                "lastDisplay": short_when(p.last_ts),
            })
        })
        .collect();

    let most_failed = rows
        .iter()
        .filter(|(_, p)| p.failures > 0)
        .max_by(|a, b| {
            a.1.failures
                .cmp(&b.1.failures)
                .then_with(|| a.1.calls.cmp(&b.1.calls))
        })
        .map(|(name, p)| {
            json!({
                "name": name,
                "value": format!("{} failures", commas_u(p.failures)),
                "sub": format!("{} · {} calls", if p.calls > 0 { pct(p.failures as f64 / p.calls as f64 * 100.0) } else { "—".into() }, commas_u(p.calls)),
            })
        })
        .unwrap_or(Value::Null);
    let most_repeated = rows.first().map(|(name, p)| {
        json!({
            "name": name,
            "value": format!("{} calls", commas_u(p.calls)),
            "sub": format!("{} total", duration(p.total_ms)),
        })
    }).unwrap_or(Value::Null);

    let mut calls_sorted = calls_in;
    calls_sorted.sort_by(|a, b| b.0.cmp(&a.0));
    let slowest = calls_sorted
        .iter()
        .max_by(|a, b| {
            a.1["durationMs"].as_f64().unwrap_or(0.0).total_cmp(&b.1["durationMs"].as_f64().unwrap_or(0.0))
        })
        .map(|(_, c)| {
            json!({
                "name": c["name"],
                "value": c["durationDisplay"],
                "sub": format!(
                    "{} · {}",
                    c["status"].as_str().unwrap_or(""),
                    c["atLabel"].as_str().unwrap_or("")
                ),
                "detail": clip(c["input"].as_str().unwrap_or(""), 160),
            })
        })
        .unwrap_or(Value::Null);
    let calls: Vec<Value> = calls_sorted.into_iter().take(300).map(|(_, c)| {
        let mut obj = c;
        if let Some(o) = obj.as_object_mut() { o.remove("ts"); }
        obj
    }).collect();

    let mut summary = make_summary(
        total_calls,
        map.len(),
        total_failures,
        total_slow,
        total_ms,
        slow_ms,
        slow_failures,
    );
    summary["noun"] = json!(noun);
    let mut lenses = serde_json::Map::new();
    lenses.insert(
        "all".into(),
        make_summary(total_calls, map.len(), total_failures, total_slow, total_ms, slow_ms, slow_failures),
    );
    lenses.insert(
        "failures".into(),
        make_summary(fail_calls, fail_unique, fail_calls, fail_slow, fail_ms, 0.0, 0),
    );
    lenses.insert(
        "slow".into(),
        make_summary(slow_calls, slow_unique, slow_failures, slow_calls, slow_ms, slow_ms, slow_failures),
    );
    summary["lenses"] = Value::Object(lenses);

    json!({
        "noun": noun,
        "summary": summary,
        "attention": {
            "slowest": slowest,
            "mostFailed": most_failed,
            "mostRepeated": most_repeated,
            "mostBackgrounded": Value::Null,
        },
        "functions": functions,
        "calls": calls,
    })
}

#[derive(Clone)]
struct Conv {
    id: String,
    title: String,
    agent: String,
    model: String,
    status: String,
    context_window: u64,
    team: String,
    activity: String,
    project: String,
    created_ms: i64,
    updated_ms: i64,
}

fn days_of_range(range: &str) -> i64 {
    match range {
        "7d" => 7,
        "90d" => 90,
        "all" => 3650,
        _ => 30,
    }
}

fn bucket_label(day: chrono::NaiveDate) -> String {
    day.format("%b %-d").to_string()
}

pub fn global(root: &Path, range: &str, query: &str, group: &str, sort: &str, day: &str) -> Result<Value, ApiError> {
    crate::db::with(root, |c| -> Result<Value, ApiError> {
        let convs: Vec<Conv> = rows(
            c,
            "SELECT id, COALESCE(title, ''), COALESCE(agent, ''), COALESCE(model, ''),
                    COALESCE(status, ''), COALESCE(context_window, 0), COALESCE(team, ''),
                    COALESCE(activity, ''), COALESCE(project, ''),
                    COALESCE(created_at, ''), COALESCE(updated_at, '')
             FROM conversation ORDER BY updated_at DESC",
            [],
            |r| {
                Ok(Conv {
                    id: r.get(0)?,
                    title: r.get(1)?,
                    agent: r.get(2)?,
                    model: r.get(3)?,
                    status: r.get(4)?,
                    context_window: r.get::<_, i64>(5)?.max(0) as u64,
                    team: r.get(6)?,
                    activity: r.get(7)?,
                    project: r.get(8)?,
                    created_ms: parse_ms(&r.get::<_, String>(9)?),
                    updated_ms: parse_ms(&r.get::<_, String>(10)?),
                })
            },
        );
        let span = days_of_range(range);
        let now = Utc::now();
        let end_ms = now.timestamp_millis() + 1;
        let from_ms = end_ms - span * DAY_MS;
        let ids: Vec<String> = convs.iter().map(|x| x.id.clone()).collect();
        let mut nodes = load_nodes(c, &ids);

        let mut sessions: Vec<(Conv, Analysis)> = Vec::new();
        for conv in convs {
            let ns = nodes.remove(&conv.id).unwrap_or_default();
            let recent = conv.updated_ms >= from_ms
                || conv.created_ms >= from_ms
                || ns.iter().any(|n| n.ts >= from_ms);
            if !recent {
                continue;
            }
            let a = analyze(&ns, conv.context_window);
            sessions.push((conv, a));
        }

        let group_key = |conv: &Conv| -> String {
            if !conv.activity.is_empty() {
                conv.activity.clone()
            } else if !conv.team.is_empty() {
                conv.team.clone()
            } else {
                "ungrouped".to_string()
            }
        };
        let mut group_counts: BTreeMap<String, u64> = BTreeMap::new();
        for (conv, _) in &sessions {
            *group_counts.entry(group_key(conv)).or_default() += 1;
        }
        let groups: Vec<Value> = group_counts
            .iter()
            .map(|(k, v)| json!({"key": k, "label": k, "count": *v, "countDisplay": commas_u(*v)}))
            .collect();

        let needle = query.trim().to_ascii_lowercase();
        let mut selected: Vec<(Conv, Analysis)> = sessions
            .into_iter()
            .filter(|(conv, a)| {
                if !group.is_empty() && group_key(conv) != group {
                    return false;
                }
                if !needle.is_empty() {
                    let hay = format!(
                        "{} {} {} {} {} {}",
                        conv.title, conv.team, conv.activity, conv.project, conv.agent, conv.id
                    )
                    .to_ascii_lowercase();
                    if !hay.contains(&needle) {
                        return false;
                    }
                }
                if !day.is_empty() && !a.nodes.iter().any(|n| day_key(n.ts) == day) {
                    return false;
                }
                true
            })
            .collect();

        // Global KPI values over the selected sessions.
        let mut tokens_total = 0u64;
        let mut input_total = 0u64;
        let mut output_total = 0u64;
        let mut cached_total = 0u64;
        let mut prompt_total = 0u64;
        let mut cost_total = 0.0f64;
        let mut turns_total = 0u64;
        let mut steps_total = 0u64;
        let mut tool_calls_total = 0u64;
        let mut active_total = 0.0f64;
        let mut model_total = 0.0f64;
        let mut tool_total = 0.0f64;
        let mut ttft_sum = 0.0f64;
        let mut ttft_n = 0u64;
        let mut decode_ms = 0.0f64;
        let mut decode_tokens = 0u64;
        let mut cat_sum: BTreeMap<&'static str, u64> = CATS.iter().map(|(k, _, _)| (*k, 0u64)).collect();
        let mut day_tokens: BTreeMap<String, (u64, f64, HashSet<String>)> = BTreeMap::new();
        let mut tool_map: BTreeMap<String, (u64, i64)> = BTreeMap::new();
        let mut perf_map: BTreeMap<String, ToolPerf> = BTreeMap::new();
        let mut cmd_perf_map: BTreeMap<String, ToolPerf> = BTreeMap::new();
        let mut tool_calls_log: Vec<(i64, Value)> = Vec::new();
        let mut cmd_calls_log: Vec<(i64, Value)> = Vec::new();
        let mut cmd_map: BTreeMap<String, (u64, i64)> = BTreeMap::new();
        let mut skill_map: BTreeMap<String, (u64, i64)> = BTreeMap::new();

        for (conv, a) in &selected {
            tokens_total += a.total_tokens;
            input_total += a.input_tokens;
            output_total += a.output_tokens;
            cached_total += a.cached_tokens;
            prompt_total += a.prompt_tokens;
            cost_total += a.cost;
            turns_total += a.turns;
            steps_total += a.steps.len() as u64;
            tool_calls_total += a.tool_calls;
            active_total += a.active_ms;
            model_total += a.model_ms;
            tool_total += a.tool_ms;
            if a.ttft_n > 0 {
                ttft_sum += a.ttft_sum;
                ttft_n += a.ttft_n;
            }
            decode_ms += a.decode_ms;
            decode_tokens += a.decode_tokens;

            for s in &a.steps {
                if s.ts < from_ms || s.ts > end_ms {
                    continue;
                }
                if !day.is_empty() && day_key(s.ts) != day {
                    continue;
                }
                for (k, v) in &s.cats {
                    *cat_sum.entry(*k).or_default() += *v;
                }
                *cat_sum.entry("assistant").or_default() += s.completion;
                let dk = day_key(s.ts);
                let e = day_tokens.entry(dk).or_insert((0, 0.0, HashSet::new()));
                e.0 += s.prompt + s.completion;
                e.1 += s.cost;
                e.2.insert(conv.id.clone());
            }
            let mut results: HashMap<String, (bool, f64, i64, String)> = HashMap::new();
            for r in &a.nodes {
                if r.kind != "tool_result" {
                    continue;
                }
                if let Some(id) = r.payload.get("tool_call_id").and_then(Value::as_str) {
                    let explicit = r
                        .ok
                        .or_else(|| r.payload.get("ok").and_then(Value::as_bool))
                        .or_else(|| r.payload.get("ok").and_then(Value::as_i64).map(|v| v != 0));
                    let denied = r.payload.get("denied").and_then(Value::as_bool).unwrap_or(false);
                    let ok = !(explicit == Some(false) || denied);
                    let text = r
                        .payload
                        .get("text")
                        .and_then(Value::as_str)
                        .map(str::to_string)
                        .unwrap_or_else(|| r.text());
                    results.insert(id.to_string(), (ok, r.duration_ms.max(0.0), r.ts, text));
                }
            }
            for n in &a.nodes {
                if n.kind != "tool_call" || n.ts < from_ms || n.ts > end_ms {
                    continue;
                }
                if !day.is_empty() && day_key(n.ts) != day {
                    continue;
                }
                let name = if n.tool_name.is_empty() {
                    n.payload.get("name").and_then(Value::as_str).unwrap_or("tool").to_string()
                } else {
                    n.tool_name.clone()
                };
                if !name.is_empty() {
                    let e = tool_map.entry(name.clone()).or_insert((0, n.ts));
                    e.0 += 1;
                    e.1 = e.1.max(n.ts);
                    let call_id = n.payload.get("id").and_then(Value::as_str).unwrap_or("");
                    let res = results.get(call_id);
                    let (ok, dur, output) = if let Some((ok, d, rt, txt)) = res {
                        let dur = if *d > 0.0 {
                            *d
                        } else if *rt > n.ts {
                            (*rt - n.ts) as f64
                        } else {
                            0.0
                        };
                        (*ok, dur, txt.clone())
                    } else {
                        (true, 0.0, String::new())
                    };
                    let input = n
                        .payload
                        .get("args")
                        .map(|a| serde_json::to_string(a).unwrap_or_default())
                        .filter(|s| !s.is_empty())
                        .unwrap_or_else(|| n.text());
                    record_perf(
                        &mut perf_map,
                        &mut tool_calls_log,
                        &name,
                        n.ts,
                        dur,
                        res.is_some(),
                        ok,
                        &input,
                        &output,
                        conv,
                    );
                    if let Some(cmd) = command_name_of(n) {
                        let e = cmd_map.entry(cmd.clone()).or_insert((0, n.ts));
                        e.0 += 1;
                        e.1 = e.1.max(n.ts);
                        let cmd_input = n
                            .payload
                            .get("args")
                            .and_then(|a| {
                                a.get("command")
                                    .or_else(|| a.get("cmd"))
                                    .or_else(|| a.get("code"))
                            })
                            .and_then(Value::as_str)
                            .map(str::to_string)
                            .unwrap_or_else(|| input.clone());
                        record_perf(
                            &mut cmd_perf_map,
                            &mut cmd_calls_log,
                            &cmd,
                            n.ts,
                            dur,
                            res.is_some(),
                            ok,
                            &cmd_input,
                            &output,
                            conv,
                        );
                    }
                }
                if let Some(skill) = skill_name_of(n) {
                    let e = skill_map.entry(skill).or_insert((0, n.ts));
                    e.0 += 1;
                    e.1 = e.1.max(n.ts);
                }
            }
        }

        // Sort and map session cards.
        selected.sort_by(|(ca, aa), (cb, ab)| match sort {
            "tokens" => ab.total_tokens.cmp(&aa.total_tokens),
            "context" => ab.context_used.cmp(&aa.context_used),
            "name" => ca.title.to_ascii_lowercase().cmp(&cb.title.to_ascii_lowercase()),
            _ => cb.updated_ms.cmp(&ca.updated_ms),
        });
        let cards: Vec<Value> = selected
            .iter()
            .map(|(conv, a)| {
                let (parts, _) = parts_of(&a.cats, Some(a.context_used));
                let cw = a.context_window;
                let used_pct = if cw > 0 { a.context_used as f64 / cw as f64 * 100.0 } else { 0.0 };
                let cache_hit = if a.prompt_tokens > 0 {
                    pct(a.cached_tokens as f64 / a.prompt_tokens as f64 * 100.0)
                } else {
                    "—".to_string()
                };
                json!({
                    "key": conv.id,
                    "id": conv.id,
                    "shortId": conv.id.chars().take(6).collect::<String>(),
                    "title": if conv.title.is_empty() { "Untitled session" } else { &conv.title },
                    "team": conv.team,
                    "activity": conv.activity,
                    "group": group_key(conv),
                    "project": conv.project,
                    "agent": conv.agent,
                    "model": if conv.model.is_empty() { "default" } else { &conv.model },
                    "status": conv.status,
                    "updatedAt": iso_from_ms(conv.updated_ms),
                    "updatedLabel": short_when(conv.updated_ms),
                    "turns": a.turns, "turnsDisplay": commas_u(a.turns),
                    "steps": a.steps.len(), "stepsDisplay": commas_u(a.steps.len() as u64),
                    "tokens": a.total_tokens, "tokensDisplay": compact(a.total_tokens as f64),
                    "inputDisplay": compact(a.input_tokens as f64),
                    "outputDisplay": compact(a.output_tokens as f64),
                    "cost": a.cost, "costDisplay": money(a.cost),
                    "cacheHit": cache_hit,
                    "toolCalls": a.tool_calls, "toolCallsDisplay": commas_u(a.tool_calls),
                    "activeDisplay": duration(a.active_ms),
                    "contextUsed": a.context_used, "contextUsedDisplay": compact(a.context_used as f64),
                    "contextWindow": cw, "contextWindowDisplay": compact(cw as f64),
                    "contextPct": pct(used_pct),
                    "composition": parts,
                })
            })
            .collect();

        // Usage buckets over the selected range (weekly when > 30d).
        let today = Local::now().date_naive();
        let weekly = span > 30;
        let mut first = today - Duration::days(span - 1);
        if weekly {
            first -= Duration::days(first.weekday().num_days_from_monday() as i64);
        }
        let step_days = if weekly { 7 } else { 1 };
        let mut buckets: Vec<(chrono::NaiveDate, String, u64, f64, HashSet<String>)> = Vec::new();
        let mut d = first;
        while d <= today {
            buckets.push((d, bucket_label(d), 0, 0.0, HashSet::new()));
            d += Duration::days(step_days);
        }
        for (dk, (toks, cost, ids)) in &day_tokens {
            let Ok(nd) = chrono::NaiveDate::parse_from_str(dk, "%Y-%m-%d") else { continue };
            if let Some((_, _, t, c, s)) = buckets.iter_mut().rev().find(|(bd, _, _, _, _)| nd >= *bd) {
                *t += *toks;
                *c += *cost;
                for id in ids {
                    s.insert(id.clone());
                }
            }
        }
        let max_tokens = buckets.iter().map(|b| b.2).max().unwrap_or(0).max(1);
        let max_cost = buckets.iter().map(|b| b.3).fold(0.0f64, f64::max).max(0.000001);
        let usage_days: Vec<Value> = buckets
            .iter()
            .map(|(bd, label, toks, cost, ids)| {
                json!({
                    "key": bd.format("%Y-%m-%d").to_string(),
                    "label": label,
                    "tokens": toks,
                    "tokensDisplay": compact(*toks as f64),
                    "tokensFrac": *toks as f64 / max_tokens as f64,
                    "cost": cost,
                    "costDisplay": money(*cost),
                    "costFrac": cost / max_cost,
                    "sessions": ids.len(),
                })
            })
            .collect();

        // Heatmap: last 8 weeks.
        let start_day = today - Duration::days(55);
        let mut heat_days: Vec<Value> = Vec::new();
        let mut heat_months: Vec<Value> = Vec::new();
        let mut last_month = 0u32;
        let day_max = buckets_all_max(&day_tokens);
        let mut hd = start_day;
        while hd <= today {
            let idx = heat_days.len();
            if idx % 7 == 0 {
                let month = hd.month();
                if month != last_month {
                    heat_months.push(json!({
                        "key": format!("month-{}", heat_days.len() / 7),
                        "label": hd.format("%b").to_string(),
                        "col": heat_days.len() / 7,
                    }));
                    last_month = month;
                }
            }
            let key = hd.format("%Y-%m-%d").to_string();
            let (toks, cost, sessions_n) = day_tokens
                .get(&key)
                .map(|(t, c, ids)| (*t, *c, ids.len()))
                .unwrap_or((0, 0.0, 0));
            let level = if toks == 0 {
                0
            } else if day_max <= 1 {
                1
            } else {
                (((toks as f64 / day_max as f64) * 4.0).ceil() as u8).clamp(1, 4)
            };
            heat_days.push(json!({
                "key": key,
                "label": hd.format("%b %-d").to_string(),
                "weekday": hd.weekday().num_days_from_monday(),
                "tokens": toks,
                "tokensDisplay": compact(toks as f64),
                "cost": cost, "costDisplay": money(cost),
                "sessions": sessions_n,
                "level": level,
                "selected": !day.is_empty() && key == day,
            }));
            hd += Duration::days(1);
        }
        let heatmap_weeks = (heat_days.len() as f64 / 7.0).ceil() as u32;

        let (token_parts, token_total) = parts_of(&cat_sum, None);
        let active = active_total.max(model_total + tool_total).max(1.0);
        let overhead = (active - model_total - tool_total).max(0.0);
        let tps = if decode_ms > 0.0 { decode_tokens as f64 / (decode_ms / 1000.0) } else { 0.0 };
        let ttft = if ttft_n > 0 { ttft_sum / ttft_n as f64 } else { 0.0 };
        let cache_hit = if prompt_total > 0 {
            pct(cached_total as f64 / prompt_total as f64 * 100.0)
        } else {
            "—".to_string()
        };
        let timing = json!({
            "activeMs": active_total, "activeDisplay": duration(active_total),
            "modelMs": model_total, "modelDisplay": duration(model_total),
            "toolMs": tool_total, "toolDisplay": duration(tool_total),
            "overheadMs": overhead, "overheadDisplay": duration(overhead),
            "ttftMs": ttft, "ttftDisplay": if ttft_n > 0 { format!("{ttft:.0}ms") } else { "—".into() },
            "tps": tps, "tpsDisplay": if tps > 0.0 { format!("{tps:.0} tok/s") } else { "—".into() },
            "calls": steps_total,
            "segments": [
                {"key": "model", "label": "Model calls", "slot": "0", "value": model_total, "display": duration(model_total), "frac": model_total / active, "pct": pct(model_total / active * 100.0)},
                {"key": "tools", "label": "Tool runs", "slot": "1", "value": tool_total, "display": duration(tool_total), "frac": tool_total / active, "pct": pct(tool_total / active * 100.0)},
                {"key": "overhead", "label": "Overhead", "slot": "2", "value": overhead, "display": duration(overhead), "frac": overhead / active, "pct": pct(overhead / active * 100.0)},
            ],
        });

        let tool_perf = perf_section(&perf_map, tool_calls_log, "tools", 10_000.0);
        let command_perf = perf_section(&cmd_perf_map, cmd_calls_log, "programs", 10_000.0);

        let kpi = json!({
            "sessions": cards.len(),
            "sessionsDisplay": commas_u(cards.len() as u64),
            "sessionsSub": if day.is_empty() { format!("across {} groups", groups.len()) } else { format!("active on {day}") },
            "archived": 0,
            "tokens": tokens_total,
            "tokensDisplay": compact(tokens_total as f64),
            "turns": turns_total, "turnsDisplay": compact(turns_total as f64),
            "cost": cost_total, "costDisplay": money(cost_total),
            "cacheHit": cache_hit,
            "sessionsWithUsage": cards.len(),
            "toolCalls": tool_calls_total,
            "toolCallsDisplay": compact(tool_calls_total as f64),
            "toolSub": duration(tool_total),
            "activeDisplay": duration(active_total),
            "activeSub": format!("{} model calls", compact(steps_total as f64)),
            "inputDisplay": compact(input_total as f64),
            "outputDisplay": compact(output_total as f64),
            "cachedDisplay": compact(cached_total as f64),
        });

        Ok(json!({
            "ok": true,
            "range": range,
            "rangeLabel": match range { "7d" => "Last 7 days", "90d" => "Last 90 days", "all" => "All time", _ => "Last 30 days" },
            "note": note_of(),
            "kpi": kpi,
            "usage": {
                "title": match range { "7d" => "Last 7 Days", "90d" => "Last 90 Days", "all" => "All Time", _ => "Last 30 Days" },
                "sub": format!("{} {} across selected sessions", if weekly { "Weekly" } else { "Daily" }, if weekly { "buckets" } else { "buckets" }),
                "days": usage_days,
            },
            "heatmap": {
                "title": "Activity",
                "sub": "Last 8 weeks of daily spent tokens",
                "days": heat_days,
                "months": heat_months,
                "weeks": heatmap_weeks,
                "selected": day,
            },
            "tokens": {
                "title": "Token Stats",
                "sub": format!("{} tokens across the selected range", compact(token_total as f64)),
                "total": token_total,
                "totalDisplay": compact(token_total as f64),
                "parts": token_parts,
                "segments": token_parts,
            },
            "timing": timing,
            "tallies": {
                "tools": {"title": "Tool Calls", "sub": "What ran, how often, and how recently", "rows": tally_json(&tool_map, 18)},
                "commands": {"title": "Command Executions", "sub": "Programs the agent leaned on", "rows": tally_json(&cmd_map, 18)},
                "skills": {"title": "Skill Loads", "sub": "Skills injected or loaded", "rows": tally_json(&skill_map, 12)},
            },
            "toolPerf": tool_perf,
            "commandPerf": command_perf,
            "groups": groups,
            "sessions": cards,
            "query": query,
            "group": group,
            "sort": if sort.is_empty() { "recent" } else { sort },
            "day": day,
        }))
    })?
}

fn buckets_all_max(day_tokens: &BTreeMap<String, (u64, f64, HashSet<String>)>) -> u64 {
    day_tokens.values().map(|x| x.0).max().unwrap_or(0)
}

fn state_tone(state: &str) -> &'static str {
    match state {
        "success" | "complete" | "done" => "done",
        "running" | "blocking" | "blocked" | "provisioning" => "working",
        "failure" | "fail" | "error" | "aborted" => "error",
        _ => "idle",
    }
}

fn analysis_row(a: &Analysis) -> Value {
    let cache_hit = if a.prompt_tokens > 0 {
        pct(a.cached_tokens as f64 / a.prompt_tokens as f64 * 100.0)
    } else {
        "—".to_string()
    };
    json!({
        "tokens": a.total_tokens,
        "tokensDisplay": compact(a.total_tokens as f64),
        "cost": a.cost,
        "costDisplay": money(a.cost),
        "turns": a.turns,
        "turnsDisplay": commas_u(a.turns),
        "steps": a.steps.len(),
        "stepsDisplay": commas_u(a.steps.len() as u64),
        "toolCalls": a.tool_calls,
        "toolCallsDisplay": commas_u(a.tool_calls),
        "activeMs": a.active_ms,
        "activeDisplay": duration(a.active_ms),
        "cacheHit": cache_hit,
        "contextUsed": a.context_used,
        "contextUsedDisplay": compact(a.context_used as f64),
        "contextWindow": a.context_window,
        "contextPct": pct(if a.context_window > 0 { a.context_used as f64 / a.context_window as f64 * 100.0 } else { 0.0 }),
        "parts": parts_of(&a.cats, Some(a.context_used)).0,
    })
}

pub fn cycle(root: &Path, team: &str, slug: &str, id: i64) -> Result<Value, ApiError> {
    crate::db::with(root, |c| -> Result<Value, ApiError> {
        let runs = rows(
            c,
            "SELECT r.id, COALESCE(r.factory_id, ''), COALESCE(r.name, ''), r.number,
                    r.state, COALESCE(r.title, ''), COALESCE(r.error, ''),
                    COALESCE(r.created_by, ''), r.trigger_source, COALESCE(r.session_id, ''),
                    COALESCE(r.created_at, ''), COALESCE(r.started_at, ''),
                    COALESCE(r.ended_at, ''), COALESCE(r.env, '{}'),
                    COALESCE(f.slug, ''), COALESCE(f.team_id, '')
             FROM runs r LEFT JOIN factories f ON f.id = r.factory_id
             WHERE r.id = ?1 AND r.kind = 'cycle'",
            [id],
            |r| {
                Ok(json!({
                    "id": r.get::<_, i64>(0)?,
                    "factoryId": r.get::<_, String>(1)?,
                    "name": r.get::<_, String>(2)?,
                    "number": r.get::<_, i64>(3)?,
                    "state": r.get::<_, String>(4)?,
                    "title": r.get::<_, String>(5)?,
                    "error": r.get::<_, String>(6)?,
                    "createdBy": r.get::<_, String>(7)?,
                    "triggerSource": r.get::<_, String>(8)?,
                    "sessionId": r.get::<_, String>(9)?,
                    "createdAt": r.get::<_, String>(10)?,
                    "startedAt": r.get::<_, String>(11)?,
                    "endedAt": r.get::<_, String>(12)?,
                    "env": crate::db::parse_json(&r.get::<_, String>(13)?),
                    "factorySlug": r.get::<_, String>(14)?,
                }))
            },
        );
        let run = runs.first().cloned().ok_or_else(|| ApiError::not_found("cycle_not_found", format!("cycle '{id}' not found")))?;
        let _ = (team, slug);
        let stages: Vec<Value> = rows(
            c,
            "SELECT name, position, state, COALESCE(session_id, ''), COALESCE(sandbox_id, ''),
                    COALESCE(error, ''), COALESCE(started_at, ''), COALESCE(ended_at, '')
             FROM run_stages WHERE run_id = ?1 ORDER BY position, id",
            [id],
            |r| {
                Ok(json!({
                    "name": r.get::<_, String>(0)?,
                    "position": r.get::<_, i64>(1)?,
                    "state": r.get::<_, String>(2)?,
                    "sessionId": r.get::<_, String>(3)?,
                    "sandboxId": r.get::<_, String>(4)?,
                    "error": r.get::<_, String>(5)?,
                    "startedAt": r.get::<_, String>(6)?,
                    "endedAt": r.get::<_, String>(7)?,
                }))
            },
        );
        let tasks: Vec<Value> = rows(
            c,
            "SELECT id, stage_path, COALESCE(stage_title, ''), COALESCE(worker, ''),
                    COALESCE(prompt, ''), COALESCE(session_id, ''), state,
                    COALESCE(error, ''), created_at, COALESCE(started_at, ''),
                    COALESCE(ended_at, '')
             FROM run_tasks WHERE run_id = ?1 ORDER BY id",
            [id],
            |r| {
                Ok(json!({
                    "id": r.get::<_, i64>(0)?,
                    "stage": r.get::<_, String>(1)?,
                    "stageTitle": r.get::<_, String>(2)?,
                    "worker": r.get::<_, String>(3)?,
                    "prompt": r.get::<_, String>(4)?,
                    "sessionId": r.get::<_, String>(5)?,
                    "state": r.get::<_, String>(6)?,
                    "error": r.get::<_, String>(7)?,
                    "createdAt": r.get::<_, String>(8)?,
                    "startedAt": r.get::<_, String>(9)?,
                    "endedAt": r.get::<_, String>(10)?,
                }))
            },
        );
        let journal: Vec<Value> = rows(
            c,
            "SELECT id, COALESCE(stage_name, ''), kind, level, COALESCE(message, ''),
                    COALESCE(data, '{}'), COALESCE(created_at, '')
             FROM journal_entries WHERE run_id = ?1 ORDER BY id",
            [id],
            |r| {
                Ok(json!({
                    "id": r.get::<_, i64>(0)?,
                    "stage": r.get::<_, String>(1)?,
                    "kind": r.get::<_, String>(2)?,
                    "level": r.get::<_, String>(3)?,
                    "message": r.get::<_, String>(4)?,
                    "data": crate::db::parse_json(&r.get::<_, String>(5)?),
                    "createdAt": r.get::<_, String>(6)?,
                }))
            },
        );

        let mut coordinator_name = run["env"]
            .get("RUN_COORDINATOR")
            .and_then(Value::as_str)
            .filter(|x| !x.is_empty())
            .map(str::to_string)
            .unwrap_or_else(|| "foreman".to_string());
        let coordinator_fixed = run["env"]
            .get("RUN_COORDINATOR")
            .and_then(Value::as_str)
            .is_some_and(|x| !x.is_empty());
        for j in &journal {
            if j["kind"] == "note" {
                if let Some(m) = j["message"].as_str() {
                    if let Some(rest) = m.strip_prefix("coordinated by `") {
                        if let Some(name) = rest.split('`').next() {
                            if !name.is_empty() && !coordinator_fixed {
                                coordinator_name = name.to_string();
                            }
                        }
                    }
                }
            }
            if j["kind"] == "stage_start" {
                if let Some(w) = j["data"].get("worker").and_then(Value::as_str) {
                    if !w.is_empty() && !coordinator_fixed && coordinator_name == "foreman" {
                        coordinator_name = w.to_string();
                    }
                }
            }
        }

        let mut session_ids: Vec<String> = Vec::new();
        let add_id = |v: &str, ids: &mut Vec<String>| {
            if !v.is_empty() && !ids.iter().any(|x| x == v) {
                ids.push(v.to_string());
            }
        };
        add_id(run["sessionId"].as_str().unwrap_or(""), &mut session_ids);
        for t in &tasks {
            add_id(t["sessionId"].as_str().unwrap_or(""), &mut session_ids);
        }
        for s in &stages {
            add_id(s["sessionId"].as_str().unwrap_or(""), &mut session_ids);
        }
        for j in &journal {
            if let Some(s) = j["data"].get("session").and_then(Value::as_str) {
                add_id(s, &mut session_ids);
            }
        }
        let mut node_map = load_nodes(c, &session_ids);
        let mut analyses: HashMap<String, Analysis> = HashMap::new();
        for sid in &session_ids {
            let ns = node_map.remove(sid).unwrap_or_default();
            let cw = rows(
                c,
                "SELECT COALESCE(context_window, 0) FROM conversation WHERE id = ?1",
                [sid],
                |r| r.get::<_, i64>(0),
            )
            .first()
            .copied()
            .unwrap_or(0)
            .max(0) as u64;
            analyses.insert(sid.clone(), analyze(&ns, cw));
        }

        let coord_id = format!("coord-{id}");
        let coord_session = run["sessionId"].as_str().unwrap_or("").to_string();
        let coord_analysis = analyses.get(&coord_session);
        let mut agents: Vec<Value> = Vec::new();
        let mut agent_by_stage: HashMap<String, String> = HashMap::new();
        let mut agent_by_session: HashMap<String, String> = HashMap::new();
        let coord_row = coord_analysis.map(analysis_row).unwrap_or_else(|| json!({}));
        let mut total_tokens = coord_row["tokens"].as_u64().unwrap_or(0);
        let mut total_cost = coord_row["cost"].as_f64().unwrap_or(0.0);
        let mut total_active = coord_row["activeMs"].as_f64().unwrap_or(0.0);
        agents.push(json!({
            "id": coord_id, "name": coordinator_name, "role": "Coordinator", "stage": "coordinator",
            "stageTitle": "Coordinator", "state": run["state"], "stateTone": state_tone(run["state"].as_str().unwrap_or("")),
            "sessionId": coord_session, "model": if run["env"].get("RUN_MODEL").and_then(Value::as_str).unwrap_or("").is_empty() { "default" } else { run["env"].get("RUN_MODEL").and_then(Value::as_str).unwrap_or("") },
            "kind": "coordinator", "selected": true,
            "tokens": coord_row["tokens"], "tokensDisplay": coord_row["tokensDisplay"],
            "cost": coord_row["cost"], "costDisplay": coord_row["costDisplay"],
            "turnsDisplay": coord_row["turnsDisplay"], "stepsDisplay": coord_row["stepsDisplay"],
            "toolCallsDisplay": coord_row["toolCallsDisplay"], "activeDisplay": coord_row["activeDisplay"],
            "cacheHit": coord_row["cacheHit"], "contextPct": coord_row["contextPct"],
            "parts": coord_row["parts"],
        }));
        if !coord_session.is_empty() {
            agent_by_session.insert(coord_session.clone(), coord_id.clone());
        }

        let mut work_items: Vec<Value> = Vec::new();
        let mut interactions: Vec<Value> = Vec::new();
        let mut seen_edges: HashSet<String> = HashSet::new();
        let mut push_edge = |from: &str, to: &str, kind: &str, label: &str, detail: &str, at: &str, from_name: &str, to_name: &str, edges: &mut Vec<Value>| {
            let key = format!("{from}|{to}|{kind}|{label}|{at}");
            if seen_edges.contains(&key) {
                return;
            }
            seen_edges.insert(key);
            let ms = parse_ms(at);
            edges.push(json!({
                "key": format!("edge-{}", edges.len()),
                "from": from, "to": to,
                "fromName": from_name, "toName": to_name,
                "kind": kind, "label": label, "detail": clip(detail, 220),
                "at": at, "atLabel": short_when(ms),
                "status": "ok", "resultMessage": "",
            }));
        };

        if tasks.is_empty() {
            let mut prev_id = coord_id.clone();
            let mut prev_name = coordinator_name.clone();
            for (i, s) in stages.iter().enumerate() {
                let name = s["name"].as_str().unwrap_or("stage");
                let session_id = s["sessionId"].as_str().unwrap_or("");
                let a = analyses.get(session_id);
                let row = a.map(analysis_row).unwrap_or_else(|| json!({}));
                let worker = journal
                    .iter()
                    .find(|j| j["stage"] == *name && j["kind"] == "stage_start")
                    .and_then(|j| j["data"].get("worker").and_then(Value::as_str))
                    .unwrap_or(&coordinator_name)
                    .to_string();
                let aid = format!("stage-{i}-{name}");
                if !session_id.is_empty() {
                    agent_by_session.insert(session_id.to_string(), aid.clone());
                }
                agent_by_stage.insert(name.to_string(), aid.clone());
                let tokens = row["tokens"].as_u64().unwrap_or(0);
                total_tokens += tokens;
                total_cost += row["cost"].as_f64().unwrap_or(0.0);
                total_active += row["activeMs"].as_f64().unwrap_or(0.0);
                agents.push(json!({
                    "id": aid, "name": worker, "role": "Stage worker", "stage": name,
                    "stageTitle": name, "state": s["state"],
                    "stateTone": state_tone(s["state"].as_str().unwrap_or("")),
                    "sessionId": session_id,
                    "model": "default", "kind": "stage", "selected": false,
                    "tokens": row["tokens"], "tokensDisplay": row["tokensDisplay"],
                    "cost": row["cost"], "costDisplay": row["costDisplay"],
                    "turnsDisplay": row["turnsDisplay"], "stepsDisplay": row["stepsDisplay"],
                    "toolCallsDisplay": row["toolCallsDisplay"], "activeDisplay": row["activeDisplay"],
                    "cacheHit": row["cacheHit"], "contextPct": row["contextPct"],
                    "parts": row["parts"],
                }));
                let at = s["startedAt"].as_str().filter(|x| !x.is_empty())
                    .or_else(|| s["endedAt"].as_str().filter(|x| !x.is_empty()))
                    .unwrap_or(run["createdAt"].as_str().unwrap_or(""));
                push_edge(&prev_id, &aid, if i == 0 { "invoke" } else { "transition" }, &format!("{} → {}", prev_name, name), "", at, &prev_name, &worker, &mut interactions);
                let stage_dur = {
                    let st = parse_ms(s["startedAt"].as_str().unwrap_or(""));
                    let en = parse_ms(s["endedAt"].as_str().unwrap_or(""));
                    if st > 0 && en > st { duration((en - st) as f64) } else { String::new() }
                };
                work_items.push(json!({
                    "key": format!("stage-{i}-{name}"),
                    "id": i as i64,
                    "title": name, "stage": name, "stageTitle": name,
                    "worker": worker, "state": s["state"],
                    "stateTone": state_tone(s["state"].as_str().unwrap_or("")),
                    "sessionId": session_id, "prompt": "",
                    "startedAt": s["startedAt"], "startLabel": short_when(parse_ms(s["startedAt"].as_str().unwrap_or(""))),
                    "durationDisplay": stage_dur,
                }));
                prev_id = aid;
                prev_name = worker;
            }
        } else {
            for t in &tasks {
                let tid = t["id"].as_i64().unwrap_or(0);
                let sid = t["sessionId"].as_str().unwrap_or("");
                let a = analyses.get(sid);
                let row = a.map(analysis_row).unwrap_or_else(|| json!({}));
                let worker = if t["worker"].as_str().unwrap_or("").is_empty() {
                    t["stageTitle"].as_str().unwrap_or("worker").to_string()
                } else {
                    t["worker"].as_str().unwrap_or("").to_string()
                };
                let stage = t["stage"].as_str().unwrap_or("").to_string();
                let stage_title = if t["stageTitle"].as_str().unwrap_or("").is_empty() {
                    stage.clone()
                } else {
                    t["stageTitle"].as_str().unwrap_or("").to_string()
                };
                let aid = format!("task-{tid}");
                if !sid.is_empty() {
                    agent_by_session.insert(sid.to_string(), aid.clone());
                }
                agent_by_stage.insert(format!("{stage}:{tid}"), aid.clone());
                agent_by_stage.entry(stage.clone()).or_insert_with(|| aid.clone());
                let tokens = row["tokens"].as_u64().unwrap_or(0);
                total_tokens += tokens;
                total_cost += row["cost"].as_f64().unwrap_or(0.0);
                total_active += row["activeMs"].as_f64().unwrap_or(0.0);
                agents.push(json!({
                    "id": aid, "name": worker, "role": "Stage worker", "stage": stage,
                    "stageTitle": stage_title, "state": t["state"],
                    "stateTone": state_tone(t["state"].as_str().unwrap_or("")),
                    "sessionId": sid, "model": "default", "kind": "task", "selected": false,
                    "tokens": row["tokens"], "tokensDisplay": row["tokensDisplay"],
                    "cost": row["cost"], "costDisplay": row["costDisplay"],
                    "turnsDisplay": row["turnsDisplay"], "stepsDisplay": row["stepsDisplay"],
                    "toolCallsDisplay": row["toolCallsDisplay"], "activeDisplay": row["activeDisplay"],
                    "cacheHit": row["cacheHit"], "contextPct": row["contextPct"],
                    "parts": row["parts"],
                }));
                let at = t["createdAt"].as_str().filter(|x| !x.is_empty())
                    .or_else(|| t["startedAt"].as_str())
                    .unwrap_or("");
                push_edge(&coord_id, &aid, "invoke", &format!("{} → {}", coordinator_name, stage), t["prompt"].as_str().unwrap_or(""), at, &coordinator_name, &worker, &mut interactions);
                let task_dur = {
                    let st = parse_ms(t["startedAt"].as_str().unwrap_or(""));
                    let en = parse_ms(t["endedAt"].as_str().unwrap_or(""));
                    if st > 0 && en > st { duration((en - st) as f64) } else { String::new() }
                };
                work_items.push(json!({
                    "key": format!("task-{tid}"),
                    "id": tid,
                    "title": stage_title, "stage": stage, "stageTitle": stage_title,
                    "worker": worker, "state": t["state"],
                    "stateTone": state_tone(t["state"].as_str().unwrap_or("")),
                    "sessionId": sid, "prompt": clip(t["prompt"].as_str().unwrap_or(""), 240),
                    "startedAt": t["startedAt"], "startLabel": short_when(parse_ms(t["startedAt"].as_str().unwrap_or(""))),
                    "durationDisplay": task_dur,
                }));
            }
        }

        // Task messages / notifications back to the supervisor.
        let mut task_message_rows: Vec<Value> = Vec::new();
        if !session_ids.is_empty() {
            let list = json!(session_ids).to_string();
            for row in rows(
                c,
                "SELECT session_id, COALESCE(summary, ''), COALESCE(detail, ''), COALESCE(created_at, '')
                 FROM task_messages WHERE session_id IN (SELECT value FROM json_each(?1)) ORDER BY id",
                [&list],
                |r| {
                    Ok((
                        r.get::<_, String>(0)?,
                        r.get::<_, String>(1)?,
                        r.get::<_, String>(2)?,
                        r.get::<_, String>(3)?,
                    ))
                },
            ) {
                let (sid, summary, detail, at) = row;
                let from_id = agent_by_session.get(&sid).cloned().unwrap_or_else(|| coord_id.clone());
                let from_name = agents
                    .iter()
                    .find(|a| a["id"].as_str() == Some(from_id.as_str()))
                    .and_then(|a| a["name"].as_str())
                    .unwrap_or("worker")
                    .to_string();
                push_edge(&from_id, &coord_id, "notify", &format!("{} → {}", from_name, coordinator_name), &detail, &at, &from_name, &coordinator_name, &mut interactions);
                task_message_rows.push(json!({
                    "key": format!("msg-{}", task_message_rows.len()),
                    "sessionId": sid,
                    "fromName": from_name,
                    "summary": summary,
                    "detail": clip(&detail, 300),
                    "at": at, "atLabel": short_when(parse_ms(&at)),
                }));
            }
        }

        // Tool-call interactions inside agent sessions (worker -> worker / delegation).
        for agent in agents.clone() {
            let sid = agent["sessionId"].as_str().unwrap_or("");
            let Some(a) = analyses.get(sid) else { continue };
            let from_id = agent["id"].as_str().unwrap_or("").to_string();
            let from_name = agent["name"].as_str().unwrap_or("").to_string();
            let mut tool_results: HashMap<String, (bool, String)> = HashMap::new();
            for r in &a.nodes {
                if r.kind == "tool_result" {
                    if let Some(id) = r.payload.get("tool_call_id").and_then(Value::as_str) {
                        let ok = r
                            .payload
                            .get("ok")
                            .and_then(Value::as_bool)
                            .or_else(|| r.payload.get("ok").and_then(Value::as_i64).map(|v| v != 0))
                            .unwrap_or(true);
                        let text = r
                            .payload
                            .get("text")
                            .and_then(Value::as_str)
                            .map(str::to_string)
                            .unwrap_or_else(|| r.text());
                        tool_results.insert(id.to_string(), (ok, text));
                    }
                }
            }
            for n in &a.nodes {
                if n.kind != "tool_call" {
                    continue;
                }
                let name = n.tool_name.to_ascii_lowercase();
                if !(name.contains("transit")
                    || name.contains("notify")
                    || name.contains("subagent")
                    || name.contains("delegate")
                    || name.contains("team_task")
                    || name.contains("send_message")
                    || name.contains("worker"))
                {
                    continue;
                }
                let args = n.payload.get("args").cloned().unwrap_or(Value::Null);
                let target_name = args
                    .get("stage")
                    .or_else(|| args.get("worker"))
                    .or_else(|| args.get("agent"))
                    .or_else(|| args.get("to"))
                    .or_else(|| args.get("recipient"))
                    .or_else(|| args.get("name"))
                    .and_then(Value::as_str)
                    .unwrap_or("worker")
                    .to_string();
                let target_id = agents
                    .iter()
                    .find(|x| {
                        x["stage"].as_str() == Some(target_name.as_str())
                            || x["name"].as_str() == Some(target_name.as_str())
                    })
                    .and_then(|x| x["id"].as_str())
                    .unwrap_or(&coord_id)
                    .to_string();
                let kind = if name.contains("notify") || name.contains("send_message") {
                    "notify"
                } else if name.contains("subagent") || name.contains("delegate") || name.contains("worker") {
                    "delegate"
                } else {
                    "invoke"
                };
                let at = iso_from_ms(n.ts);
                let call_id = n.payload.get("id").and_then(Value::as_str).unwrap_or("");
                let (ok, result_text) = tool_results.get(call_id).cloned().unwrap_or((true, String::new()));
                let status = if ok { "ok" } else { "error" };
                let result_message = clip(&result_text, 1500);
                let target_lower = target_name.to_ascii_lowercase();
                let existing_idx = if kind == "notify" {
                    interactions.iter().position(|e| {
                        e["kind"].as_str() == Some("notify")
                            && e["from"].as_str() == Some(from_id.as_str())
                            && (parse_ms(e["at"].as_str().unwrap_or("")) - n.ts).abs() <= 7000
                    })
                } else if kind == "invoke" && name.contains("transit") {
                    let suffix = format!("→ {}", target_lower);
                    interactions.iter().position(|e| {
                        matches!(e["kind"].as_str(), Some("invoke" | "transition"))
                            && e["from"].as_str() == Some(from_id.as_str())
                            && e["label"].as_str().unwrap_or("").to_ascii_lowercase().trim_end().ends_with(&suffix)
                            && (parse_ms(e["at"].as_str().unwrap_or("")) - n.ts).abs() <= 7000
                    })
                } else {
                    None
                };
                if let Some(idx) = existing_idx {
                    if let Some(obj) = interactions[idx].as_object_mut() {
                        obj.insert("status".into(), json!(status));
                        obj.insert("resultMessage".into(), json!(result_message));
                    }
                    continue;
                }
                push_edge(&from_id, &target_id, kind, &format!("{} → {}", from_name, target_name), &format!("{} {}", n.tool_name, clip(&n.text(), 180)), &at, &from_name, &target_name, &mut interactions);
                if let Some(last) = interactions.last_mut() {
                    if let Some(obj) = last.as_object_mut() {
                        obj.insert("status".into(), json!(status));
                        obj.insert("resultMessage".into(), json!(result_message));
                    }
                }
            }
        }

        // Journal transitions (deduped by push_edge).
        for j in &journal {
            if j["kind"] != "note" {
                continue;
            }
            let msg = j["message"].as_str().unwrap_or("");
            if let Some(rest) = msg.strip_prefix("transition ") {
                let parts: Vec<&str> = rest.split(" → ").collect();
                if parts.len() >= 2 {
                    let from_stage = parts[0].trim_matches('`');
                    let to_raw = parts[1].split_whitespace().next().unwrap_or("").trim_matches('`');
                    let from_id = agent_by_stage.get(from_stage).cloned().unwrap_or_else(|| coord_id.clone());
                    let to_id = agent_by_stage.get(to_raw).cloned().unwrap_or_else(|| coord_id.clone());
                    let from_name = agents.iter().find(|a| a["id"].as_str() == Some(from_id.as_str())).and_then(|a| a["name"].as_str()).unwrap_or(coordinator_name.as_str()).to_string();
                    let to_name = agents.iter().find(|a| a["id"].as_str() == Some(to_id.as_str())).and_then(|a| a["name"].as_str()).unwrap_or(coordinator_name.as_str()).to_string();
                    let at = j["createdAt"].as_str().unwrap_or("");
                    push_edge(&from_id, &to_id, "transition", &format!("{} → {}", from_name, to_name), msg, at, &from_name, &to_name, &mut interactions);
                }
            }
        }

        // Sort interactions chronologically and derive elapsed time spent in
        // the source stage before each transition.
        interactions.sort_by_key(|e| parse_ms(e["at"].as_str().unwrap_or("")));
        let run_start = parse_ms(
            run["startedAt"].as_str().filter(|x| !x.is_empty())
                .or_else(|| run["createdAt"].as_str())
                .unwrap_or(""),
        );
        let mut start_by_agent: HashMap<String, i64> = HashMap::new();
        start_by_agent.insert(coord_id.clone(), run_start);
        for w in &work_items {
            let sid = w["sessionId"].as_str().unwrap_or("");
            if sid.is_empty() {
                continue;
            }
            if let Some(agent) = agents.iter().find(|a| a["sessionId"].as_str() == Some(sid)) {
                let aid = agent["id"].as_str().unwrap_or("").to_string();
                let st = parse_ms(w["startedAt"].as_str().filter(|x| !x.is_empty())
                    .or_else(|| w["startedAt"].as_str())
                    .unwrap_or(""));
                if !aid.is_empty() && st > 0 {
                    start_by_agent.insert(aid, st);
                }
            }
        }
        let mut prev_at = run_start;
        for edge in interactions.iter_mut() {
            let at = parse_ms(edge["at"].as_str().unwrap_or(""));
            let from_id = edge["from"].as_str().unwrap_or("");
            let start = start_by_agent.get(from_id).copied().filter(|x| *x > 0);
            let elapsed = if at > 0 {
                if let Some(start) = start {
                    (at - start).max(0) as f64
                } else if prev_at > 0 {
                    (at - prev_at).max(0) as f64
                } else {
                    0.0
                }
            } else {
                0.0
            };
            if let Some(obj) = edge.as_object_mut() {
                obj.insert("elapsedMs".into(), json!(elapsed));
                obj.insert("elapsedDisplay".into(), json!(if elapsed > 0.0 { duration(elapsed) } else { "0s".into() }));
            }
            if at > 0 {
                prev_at = at;
            }
        }

        // Recompute agent percentages after totals known.
        let denom = total_tokens.max(1) as f64;
        for agent in agents.iter_mut() {
            let t = agent["tokens"].as_u64().unwrap_or(0);
            agent["tokensPct"] = json!(pct(t as f64 / denom * 100.0));
            agent["tokensFrac"] = json!(t as f64 / denom);
        }

        let work_done = work_items
            .iter()
            .filter(|w| matches!(w["state"].as_str(), Some("success" | "complete" | "done")))
            .count();
        let work_running = work_items
            .iter()
            .filter(|w| matches!(w["state"].as_str(), Some("running" | "blocked" | "provisioning")))
            .count();
        let pending = work_items.len().saturating_sub(work_done + work_running);

        // Timeline across stage/task agents (chronological).
        let mut agent_sorted: Vec<&Value> = agents.iter().collect();
        agent_sorted.sort_by_key(|a| {
            work_items
                .iter()
                .find(|w| w["sessionId"].as_str() == a["sessionId"].as_str())
                .and_then(|w| w["startedAt"].as_str())
                .map(parse_ms)
                .unwrap_or(0)
        });
        let max_agent_tokens = agent_sorted
            .iter()
            .map(|a| a["tokens"].as_u64().unwrap_or(0))
            .max()
            .unwrap_or(1)
            .max(1);
        let timeline: Vec<Value> = agent_sorted
            .iter()
            .enumerate()
            .map(|(i, a)| {
                let parts = a["parts"].as_array().cloned().unwrap_or_default();
                let toks = a["tokens"].as_u64().unwrap_or(0);
                json!({
                    "seq": a["id"].clone(),
                    "key": a["id"].clone(),
                    "label": format!("{} · {}", a["name"].as_str().unwrap_or(""), a["stageTitle"].as_str().unwrap_or("")),
                    "sub": a["role"].as_str().unwrap_or(""),
                    "turn": i + 1, "step": 1,
                    "at": "", "atLabel": "",
                    "total": a["tokens"].as_u64().unwrap_or(0),
                    "totalDisplay": a["tokensDisplay"].as_str().unwrap_or("0"),
                    "barPct": toks as f64 / max_agent_tokens as f64 * 100.0,
                    "promptDisplay": a["tokensDisplay"].as_str().unwrap_or("0"), "outputDisplay": "",
                    "cacheHit": a["cacheHit"].as_str().unwrap_or("—"), "durationDisplay": a["activeDisplay"].as_str().unwrap_or("—"),
                    "costDisplay": a["costDisplay"].as_str().unwrap_or("$0"), "model": a["model"],
                    "atLabel": "",
                    "parts": parts,
                })
            })
            .collect();

        let elapsed = {
            let st = parse_ms(run["startedAt"].as_str().filter(|x| !x.is_empty()).unwrap_or(run["createdAt"].as_str().unwrap_or("")));
            let en = parse_ms(run["endedAt"].as_str().filter(|x| !x.is_empty()).unwrap_or(""));
            if st > 0 && en > st { duration((en - st) as f64) } else { "—".into() }
        };

        let mut events: Vec<Value> = journal
            .iter()
            .map(|j| {
                let ms = parse_ms(j["createdAt"].as_str().unwrap_or(""));
                json!({
                    "key": format!("ev-{}", j["id"]),
                    "id": j["id"],
                    "stage": j["stage"],
                    "kind": j["kind"],
                    "level": j["level"],
                    "label": match j["kind"].as_str().unwrap_or("") {
                        "stage_start" => "Stage started", "stage_end" => "Stage ended",
                        "step_start" => "Step started", "step_end" => "Step ended",
                        "tool" => "Tool", "llm" => "Model", "note" => "Note", "error" => "Error",
                        _ => j["kind"].as_str().unwrap_or("Event"),
                    },
                    "message": clip(j["message"].as_str().unwrap_or(""), 260),
                    "at": j["createdAt"], "atLabel": short_when(ms),
                    "tone": match j["level"].as_str().unwrap_or("") { "error" => "error", "warn" => "working", "debug" => "idle", _ => "done" },
                })
            })
            .collect();
        if events.len() > 180 {
            let start = events.len() - 180;
            events = events.split_off(start);
        }

        let coord = agents.first().cloned().unwrap_or(Value::Null);
        let summary = json!({
            "runId": run["id"],
            "number": run["number"],
            "title": if run["title"].as_str().unwrap_or("").is_empty() { format!("Cycle #{}", run["number"]) } else { run["title"].as_str().unwrap_or("").to_string() },
            "name": run["name"],
            "state": run["state"],
            "stateTone": state_tone(run["state"].as_str().unwrap_or("")),
            "error": run["error"],
            "triggerSource": run["triggerSource"],
            "createdBy": run["createdBy"],
            "createdAt": run["createdAt"],
            "startedAt": run["startedAt"],
            "endedAt": run["endedAt"],
            "elapsedDisplay": elapsed,
            "coordinator": coordinator_name,
            "coordinatorTokens": coord["tokensDisplay"],
            "coordinatorCost": coord["costDisplay"],
            "agents": agents.len(),
            "runningAgents": agents.iter().filter(|a| matches!(a["state"].as_str(), Some("running" | "blocked" | "provisioning"))).count(),
            "stages": stages.len(),
            "tasks": tasks.len(),
            "workTotal": work_items.len(),
            "workDone": work_done,
            "workRunning": work_running,
            "workPending": pending,
            "interactions": interactions.len(),
            "messages": task_message_rows.len(),
            "tokens": total_tokens,
            "tokensDisplay": compact(total_tokens as f64),
            "cost": total_cost,
            "costDisplay": money(total_cost),
            "activeDisplay": duration(total_active),
            "activeMs": total_active,
            "modelCalls": agents.iter().filter_map(|a| a["stepsDisplay"].as_str()).collect::<Vec<_>>().join(", "),
        });

        Ok(json!({
            "ok": true,
            "summary": summary,
            "selectedAgent": coord_id,
            "agents": agents,
            "interactions": interactions,
            "workItems": work_items,
            "notifications": task_message_rows,
            "timeline": timeline,
            "events": events,
            "stages": stages,
            "tasks": tasks,
            "info": [
                {"label": "Cycle", "value": format!("{} #{}", run["name"].as_str().unwrap_or(""), run["number"]), "mono": true},
                {"label": "State", "value": run["state"].as_str().unwrap_or(""), "mono": false},
                {"label": "Trigger", "value": run["triggerSource"].as_str().unwrap_or(""), "mono": true},
                {"label": "Created by", "value": run["createdBy"].as_str().unwrap_or(""), "mono": false},
                {"label": "Elapsed", "value": elapsed, "mono": true},
                {"label": "Started", "value": short_when(parse_ms(run["startedAt"].as_str().filter(|x| !x.is_empty()).unwrap_or(run["createdAt"].as_str().unwrap_or("")))), "mono": false},
                {"label": "Ended", "value": short_when(parse_ms(run["endedAt"].as_str().unwrap_or(""))), "mono": false},
                {"label": "Coordinator", "value": coordinator_name, "mono": true},
            ],
            "note": note_of(),
        }))
    })?
}
