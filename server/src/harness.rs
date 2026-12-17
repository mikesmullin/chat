// In-process shim for the factory modules that used to call the harness over
// MCP. The merge puts both sides in one process, so each shim is a direct call
// into the harness functions.

use serde_json::{json, Value};

/// Always true now: the two halves live in one process.
pub fn endpoint() -> Option<String> {
    Some("in-process".to_string())
}

pub fn call(tool: &str, args: &Value) -> Result<String, String> {
    match tool {
        "session_sandboxes_stop" => crate::mcp::session_sandboxes_stop(args),
        "stage_activity" => crate::mcp::stage_activity(args),
        "agent_upsert" => crate::mcp::agent_upsert(args),
        "team_upsert" => crate::mcp::team_upsert(args),
        "activity_upsert" => crate::mcp::activity_upsert(args),
        "session_create" => crate::mcp::session_create(args),
        "chat_session_prompt" => crate::mcp::chat_session_prompt(args),
        "session_read" => crate::mcp::session_read(args),
        other => Err(format!("unknown harness tool `{other}`")),
    }
}

pub fn upsert_agent(
    name: &str,
    model: &str,
    soul: &str,
    tool_acl: &Value,
    isolation: &str,
    containerfile: &str,
) -> Result<String, String> {
    let mut body = json!({ "name": name, "model": model, "soul": soul, "toolAcl": tool_acl });
    if !isolation.trim().is_empty() {
        body["isolation"] = json!(isolation);
    }
    if !containerfile.trim().is_empty() {
        body["containerFile"] = json!(containerfile);
    }
    crate::mcp::agent_upsert(&body)
}

pub fn team_upsert(name: &str, member: &str) -> Result<String, String> {
    crate::teams::upsert_team_member(&crate::api::project_root(), name, member)?;
    crate::mcp::team_upsert(&json!({ "name": name }))
}

pub fn activity_upsert(team: &str, name: &str) -> Result<String, String> {
    crate::mcp::activity_upsert(&json!({ "team": team, "name": name }))
}

pub fn create_session(
    title: &str,
    from: &str,
    project: Option<&str>,
    worktree_from: Option<&str>,
    team: Option<&str>,
    activity: Option<&str>,
) -> Result<String, String> {
    let mut args = json!({ "title": title, "from": from });
    if let Some(p) = project.filter(|p| !p.trim().is_empty()) {
        args["project"] = json!(p);
    }
    if let Some(owner) = worktree_from.filter(|o| !o.trim().is_empty()) {
        args["worktreeFrom"] = json!(owner);
    }
    if let Some(t) = team.filter(|t| !t.trim().is_empty()) {
        args["team"] = json!(t);
    }
    if let Some(a) = activity.filter(|a| !a.trim().is_empty()) {
        args["activity"] = json!(a);
    }
    crate::mcp::session_create(&args)
}

pub fn prompt_session(session_id: &str, prompt: &str, from: &str, agent: &str) -> Result<String, String> {
    crate::mcp::chat_session_prompt(&json!({
        "sessionId": session_id,
        "prompt": prompt,
        "from": from,
        "agent": agent,
        "direct": true
    }))
}

pub fn read_session(session_id: &str) -> Result<Value, String> {
    let text = crate::mcp::session_read(&json!({ "sessionId": session_id }))?;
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
