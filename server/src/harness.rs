// The harness this factory runs its coordinating sessions in, spoken to over
// MCP: `HARNESS_MCP` when it is set, otherwise `CHAT` plus `/mcp`. The client
// is angela's, so a tool call here is the same wire call the harness answers.

use std::time::Duration;

use serde_json::{json, Value};

const CALL_TIMEOUT: Duration = Duration::from_secs(60);
const PROMPT_TIMEOUT: Duration = Duration::from_secs(30 * 60);

/// The harness MCP endpoint: `HARNESS_MCP`, else `CHAT` with `/mcp` appended.
pub fn endpoint() -> Option<String> {
    let trimmed = |u: String| u.trim().trim_end_matches('/').to_string();
    let explicit = std::env::var("HARNESS_MCP").ok().map(trimmed).filter(|u| !u.is_empty());
    explicit.or_else(|| {
        std::env::var("CHAT")
            .ok()
            .map(trimmed)
            .filter(|u| !u.is_empty())
            .map(|u| format!("{u}/mcp"))
    })
}

/// The bearer the harness expects from this factory, from `CHAT_TOKEN`.
fn bearer() -> Option<String> {
    std::env::var("CHAT_TOKEN")
        .ok()
        .map(|t| t.trim().to_string())
        .filter(|t| !t.is_empty())
}

fn call_with(tool: &str, args: &Value, timeout: Duration) -> Result<String, String> {
    let url = endpoint().ok_or_else(|| "no harness endpoint: set HARNESS_MCP or CHAT".to_string())?;
    let body = json!({ "id": 1, "method": "tools/call", "params": { "name": tool, "arguments": args } });
    let client = reqwest::blocking::Client::builder()
        .timeout(timeout)
        .build()
        .map_err(|e| format!("harness MCP `{tool}` at {url}: {e}"))?;
    let mut request = client.post(&url).json(&body);
    if let Some(token) = bearer() {
        request = request.header("Authorization", format!("Bearer {token}"));
    }
    let reply = request
        .send()
        .map_err(|e| format!("harness MCP `{tool}` at {url}: {e}"))?;
    let status = reply.status();
    let value: Value = reply.json().unwrap_or(Value::Null);
    if let Some(err) = value.get("error") {
        return Err(format!(
            "harness MCP `{tool}` at {url}: {}",
            err.get("message").and_then(Value::as_str).unwrap_or("error")
        ));
    }
    if !status.is_success() {
        return Err(format!("harness MCP `{tool}` at {url}: HTTP {status}"));
    }
    let result = value.get("result").cloned().unwrap_or(Value::Null);
    let text = result
        .get("content")
        .and_then(Value::as_array)
        .map(|items| {
            items
                .iter()
                .filter_map(|i| i.get("text").and_then(Value::as_str))
                .collect::<Vec<_>>()
                .join("\n")
        })
        .unwrap_or_default();
    if result.get("isError").and_then(Value::as_bool).unwrap_or(false) {
        return Err(text);
    }
    Ok(text)
}

pub fn call(tool: &str, args: &Value) -> Result<String, String> {
    call_with(tool, args, CALL_TIMEOUT)
}

pub fn upsert_agent(name: &str, model: &str, soul: &str, tool_acl: &Value, isolation: &str, containerfile: &str) -> Result<String, String> {
    let mut body = json!({ "name": name, "model": model, "soul": soul, "toolAcl": tool_acl });
    if !isolation.trim().is_empty() {
        body["isolation"] = json!(isolation);
    }
    if !containerfile.trim().is_empty() {
        body["containerFile"] = json!(containerfile);
    }
    call("agent_upsert", &body)
}

/// Create or update the team in the harness and ensure the acting user is one
/// of its members, so sessions this factory opens are visible to them there.
pub fn team_upsert(name: &str, member: &str) -> Result<String, String> {
    call("team_upsert", &json!({ "name": name, "member": member }))
}

/// Upsert the activity grouping a factory's sessions belong to under `team`.
/// The harness labels its second navigation level "activity"; a factory's slug
/// is the label it replicates.
pub fn activity_upsert(team: &str, name: &str) -> Result<String, String> {
    call("activity_upsert", &json!({ "team": team, "name": name }))
}

pub fn create_session(title: &str, from: &str, project: Option<&str>, worktree_from: Option<&str>) -> Result<String, String> {
    let mut args = json!({ "title": title, "from": from });
    if let Some(p) = project.filter(|p| !p.trim().is_empty()) {
        args["project"] = json!(p);
    }
    if let Some(owner) = worktree_from.filter(|o| !o.trim().is_empty()) {
        args["worktreeFrom"] = json!(owner);
    }
    let text = call("session_create", &args)?;
    parse_id(&text).ok_or_else(|| format!("the harness returned no session id: {text}"))
}

pub fn prompt_session(session_id: &str, prompt: &str, from: &str, agent: &str) -> Result<String, String> {
    call_with(
        "chat_session_prompt",
        &json!({ "sessionId": session_id, "prompt": prompt, "from": from, "agent": agent, "direct": true }),
        PROMPT_TIMEOUT,
    )
}

pub fn read_session(session_id: &str) -> Result<Value, String> {
    let text = call("session_read", &json!({ "sessionId": session_id }))?;
    Ok(serde_json::from_str(text.trim()).unwrap_or(Value::String(text)))
}

pub fn session_errored(session_id: &str) -> bool {
    let Ok(value) = read_session(session_id) else {
        return false;
    };
    let status = value
        .get("status")
        .and_then(Value::as_str)
        .or_else(|| value.pointer("/session/status").and_then(Value::as_str));
    status == Some("error")
}

/// The finish reason of the session's last assistant message, as the harness
/// records it: `Some("stop")` when the last turn ended cleanly, a tool/limit
/// reason otherwise.
pub fn finish_reason(session_id: &str) -> Option<String> {
    let value = read_session(session_id).ok()?;
    let messages = value.get("messages").and_then(Value::as_array)?;
    messages.iter().rev().find_map(|m| {
        if m.get("kind").and_then(Value::as_str) != Some("assistant") {
            return None;
        }
        m.get("finishReason")
            .and_then(Value::as_str)
            .or_else(|| m.pointer("/telemetry/finish_reason").and_then(Value::as_str))
            .map(str::to_string)
            .filter(|s| !s.is_empty())
    })
}

fn parse_id(text: &str) -> Option<String> {
    if let Ok(value) = serde_json::from_str::<Value>(text.trim()) {
        if let Some(id) = id_in(&value) {
            return Some(id);
        }
    }
    let shaped = regex::Regex::new(r"\d{4}-\d{2}-\d{2}T\d{2}-\d{2}-\d{2}_[0-9a-z]+").ok();
    if let Some(found) = shaped.and_then(|re| re.find(text).map(|m| m.as_str().to_string())) {
        return Some(found);
    }
    let line = text.trim();
    if !line.is_empty() && !line.contains(char::is_whitespace) && line.len() <= 120 {
        return Some(line.to_string());
    }
    None
}

fn id_in(value: &Value) -> Option<String> {
    match value {
        Value::Object(map) => {
            for key in ["sessionId", "id"] {
                if let Some(text) = map.get(key).and_then(Value::as_str) {
                    let text = text.trim();
                    if !text.is_empty() {
                        return Some(text.to_string());
                    }
                }
            }
            map.values().find_map(id_in)
        }
        Value::Array(items) => items.iter().find_map(id_in),
        _ => None,
    }
}

