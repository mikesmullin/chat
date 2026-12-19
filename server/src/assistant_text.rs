use regex::Regex;
use serde_json::{Value, json};
use std::sync::OnceLock;

fn marker() -> &'static Regex {
    static MARKER: OnceLock<Regex> = OnceLock::new();
    MARKER.get_or_init(|| Regex::new(r"^(?:[01]?[0-9]|2[0-3]):[0-5][0-9]|^\[[^\[\]\r\n]{1,64}\]").unwrap())
}

fn could_be_marker(s: &str) -> bool {
    if let Some(rest) = s.strip_prefix('[') {
        return !rest.contains(['[', ']', '\n', '\r']) && rest.chars().count() <= 64;
    }
    let bytes = s.as_bytes();
    match bytes {
        [] => true,
        [a] => a.is_ascii_digit() && *a <= b'2',
        [a, b] => (a.is_ascii_digit() && b.is_ascii_digit() && (*a < b'2' || (*a == b'2' && *b <= b'3'))) || (a.is_ascii_digit() && *b == b':'),
        [a, b, c] => (a.is_ascii_digit() && *b == b':' && (b'0'..=b'5').contains(c)) || (a.is_ascii_digit() && b.is_ascii_digit() && *c == b':' && (*a < b'2' || (*a == b'2' && *b <= b'3'))),
        [a, b, c, d] => a.is_ascii_digit() && b.is_ascii_digit() && *c == b':' && (b'0'..=b'5').contains(d) && (*a < b'2' || (*a == b'2' && *b <= b'3')),
        _ => false,
    }
}

fn clean(text: &str, finished: bool) -> Option<String> {
    let mut rest = text;
    let mut removed = false;
    loop {
        let trimmed = rest.trim_start_matches(char::is_whitespace);
        if trimmed.is_empty() {
            return if finished { Some(if removed { String::new() } else { text.to_string() }) } else if text.len() > 256 { Some(text.to_string()) } else { None };
        }
        if let Some(found) = marker().find(trimmed) {
            let after = &trimmed[found.end()..];
            if after.is_empty() && !finished { return None; }
            if !after.is_empty() && !after.starts_with(char::is_whitespace) {
                return Some(if removed { rest.trim_start_matches(char::is_whitespace).to_string() } else { text.to_string() });
            }
            removed = true;
            rest = after;
        } else if !finished && could_be_marker(trimmed) && text.len() <= 256 {
            return None;
        } else {
            return Some(if removed { trimmed.to_string() } else { text.to_string() });
        }
    }
}

pub fn normalize_assistant_messages(value: &mut Value) {
    match value {
        Value::Object(obj) => {
            if obj.get("kind").and_then(Value::as_str) == Some("assistant") {
                if let Some(Value::String(text)) = obj.get_mut("text") {
                    *text = clean(text, true).unwrap_or_default();
                }
            }
            for value in obj.values_mut() { normalize_assistant_messages(value); }
        }
        Value::Array(values) => for value in values { normalize_assistant_messages(value); },
        _ => {}
    }
}

#[derive(Default)]
pub struct StreamFilter {
    pending: String,
    template: Option<Value>,
    decided: bool,
    chunk: Option<Value>,
    last_sent: Option<std::time::Instant>,
}
impl StreamFilter {
    pub fn finish(&mut self) -> impl Iterator<Item = Value> {
        self.last_sent = None;
        self.chunk.take().into_iter().chain(self.finish_marker())
    }

    fn finish_marker(&mut self) -> Option<Value> {
        let mut delta = self.template.take()?;
        let text = clean(&self.pending, true).unwrap_or_default();
        self.pending.clear();
        self.decided = false;
        if text.is_empty() { return None; }
        delta["text"] = Value::String(text);
        Some(delta)
    }

    pub fn process(&mut self, row: &Value) -> Vec<Value> {
        let mut out = Vec::new();
        for next in self.normalize(row) {
            if !matches!(next["type"].as_str(), Some("assistant_delta" | "reasoning_delta"))
                || !next["text"].is_string()
            {
                out.extend(self.chunk.take());
                self.last_sent = None;
                out.push(next);
                continue;
            }
            if let Some(chunk) = self.chunk.as_mut() {
                let same = chunk.as_object().unwrap().len() == next.as_object().unwrap().len()
                    && chunk.as_object().unwrap().iter().all(|(k, v)| k == "text" || next.get(k) == Some(v));
                if same {
                    if let Value::String(text) = &mut chunk["text"] {
                        text.push_str(next["text"].as_str().unwrap());
                    }
                } else {
                    out.extend(self.chunk.replace(next));
                    self.last_sent = None;
                }
            } else {
                self.chunk = Some(next);
            }
            if self.last_sent.is_none_or(|at| at.elapsed() >= std::time::Duration::from_millis(900)) {
                out.extend(self.chunk.take());
                self.last_sent = Some(std::time::Instant::now());
            }
        }
        out
    }

    fn normalize(&mut self, row: &Value) -> Vec<Value> {
        let kind = row.get("type").and_then(Value::as_str).unwrap_or("");
        if kind == "assistant_delta" {
            if self.decided { return vec![row.clone()]; }
            self.pending.push_str(row.get("text").and_then(Value::as_str).unwrap_or(""));
            self.template = Some(row.clone());
            if let Some(text) = clean(&self.pending, false) {
                self.pending.clear();
                self.decided = true;
                let mut output = self.template.take().unwrap_or_else(|| json!({"type":"assistant_delta"}));
                output["text"] = Value::String(text);
                return vec![output];
            }
            return vec![];
        }
        let assistant_card = kind == "card" && row.pointer("/card/kind").and_then(Value::as_str) == Some("assistant");
        let boundary = assistant_card || kind == "done" || (kind == "card" && row.pointer("/card/kind").and_then(Value::as_str).is_some_and(|k| k == "tool_call" || k == "tool_result"));
        let mut out = Vec::new();
        if boundary {
            if let Some(delta) = self.finish_marker() { out.push(delta); }
            self.pending.clear();
            self.decided = false;
        }
        let mut row = row.clone();
        if assistant_card { normalize_assistant_messages(&mut row); }
        out.push(row);
        out
    }
}
