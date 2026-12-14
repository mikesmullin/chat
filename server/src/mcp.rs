// The factory's own agent tools, exposed as an MCP server over HTTP so another
// process (harness, mounted with FACTORY=http://host:port/mcp) can call them.
//
// Wire protocol: POST /mcp with {"id":N,"method":M,"params":P}; the reply is
// {"id":N,"result":R}. Each tool's schema, description and body are owned by
// the module that implements it (factory/tasks.rs, factory/agent_tool.rs) and
// listed here, so the agent-facing registration and this endpoint can never
// disagree about what a tool is.

use std::sync::Arc;

use rustex1_devserver::{Request, State, Stream};
use serde_json::{json, Value};

pub const PROTOCOL_VERSION: &str = "2024-11-05";

/// One tool: what it is called, what it does, its arguments, and the plain
/// function that runs it against a session.
#[derive(Clone)]
pub struct Tool {
    pub name: &'static str,
    pub description: &'static str,
    pub schema: fn() -> Value,
    pub run: fn(&Value, &str) -> Value,
}

/// A tool result: text on success, text plus `isError` on failure.
pub fn ok(text: impl Into<String>) -> Value {
    json!({ "content": [{ "type": "text", "text": text.into() }] })
}

pub fn err(text: impl Into<String>) -> Value {
    json!({ "content": [{ "type": "text", "text": text.into() }], "isError": true })
}

pub fn wrap(result: Result<String, String>) -> Value {
    match result {
        Ok(text) => ok(text),
        Err(text) => err(text),
    }
}

/// The text of a tool result, as the in-process tool closures return it.
pub fn as_result(result: &Value) -> Result<String, String> {
    let text = result
        .get("content")
        .and_then(Value::as_array)
        .map(|items| {
            items
                .iter()
                .filter_map(|item| item.get("text").and_then(Value::as_str))
                .collect::<Vec<_>>()
                .join("\n")
        })
        .unwrap_or_default();
    if result.get("isError").and_then(Value::as_bool).unwrap_or(false) {
        Err(text)
    } else {
        Ok(text)
    }
}

/// The schema as MCP sees it: the tool's own arguments plus the `session` the
/// call acts for, which the transport cannot infer.
fn with_session(schema: &Value) -> Value {
    let mut v = schema.clone();
    let Some(obj) = v.as_object_mut() else { return v };
    let props = obj
        .entry("properties")
        .or_insert_with(|| json!({}));
    if let Some(props) = props.as_object_mut() {
        props.insert(
            "session".into(),
            json!({
                "type": "string",
                "description": "The session this tool acts for (its factory-run or agent session id)."
            }),
        );
    }
    let required = obj.entry("required").or_insert_with(|| json!([]));
    if let Some(list) = required.as_array_mut() {
        if !list.iter().any(|v| v.as_str() == Some("session")) {
            list.push(json!("session"));
        }
    }
    v
}

fn arg(args: &Value, key: &str) -> String {
    args.get(key)
        .and_then(Value::as_str)
        .unwrap_or_default()
        .trim()
        .to_string()
}

/// The team a `name` belongs to, created when it does not exist yet. Grouping
/// tools address teams by name, the vocabulary their caller (the harness) uses.
fn ensure_team(c: &rusqlite::Connection, name: &str) -> Result<Value, String> {
    match crate::factory::store::team_by_name(c, name) {
        Some(team) => Ok(team),
        None => crate::factory::store::insert_team(c, name, &crate::factory::store::slugify(name)),
    }
}

fn team_upsert_schema() -> Value {
    json!({
        "type": "object",
        "properties": {
            "name": { "type": "string", "description": "The team's name; it identifies the team being created or returned." },
            "member": { "type": "string", "description": "A user to add as a member of the team." }
        },
        "required": ["name"]
    })
}

fn activity_upsert_schema() -> Value {
    json!({
        "type": "object",
        "properties": {
            "team": { "type": "string", "description": "The team the activity groups." },
            "name": { "type": "string", "description": "The activity's label." }
        },
        "required": ["team", "name"]
    })
}

fn team_upsert(args: &Value, _session: &str) -> Value {
    let name = arg(args, "name");
    if name.is_empty() {
        return err("`name` is required");
    }
    let member = arg(args, "member");
    let root = crate::api::project_root();
    let result = crate::db::with(&root, |c| -> Result<Value, String> {
        let team = ensure_team(c, &name)?;
        if !member.is_empty() {
            crate::factory::store::add_member(c, team["id"].as_str().unwrap_or_default(), &member, "member")?;
        }
        Ok(json!({ "ok": true, "team": team }))
    })
    .and_then(|r| r);
    match result {
        Ok(value) => ok(value.to_string()),
        Err(e) => err(format!("team_upsert: {e}")),
    }
}

fn activity_upsert(args: &Value, _session: &str) -> Value {
    let team_name = arg(args, "team");
    let name = arg(args, "name");
    if team_name.is_empty() {
        return err("`team` is required");
    }
    if name.is_empty() {
        return err("`name` is required");
    }
    let root = crate::api::project_root();
    let result = crate::db::with(&root, |c| -> Result<Value, String> {
        let team = ensure_team(c, &team_name)?;
        Ok(json!({ "ok": true, "team": team, "activity": name }))
    })
    .and_then(|r| r);
    match result {
        Ok(value) => ok(value.to_string()),
        Err(e) => err(format!("activity_upsert: {e}")),
    }
}

/// Tools that act on the factory's organisation rather than on a session: a
/// caller has no `session` to give them.
fn org_tools() -> Vec<Tool> {
    vec![
        Tool {
            name: "team_upsert",
            description: "Create the named team or return it, and add a member to it.",
            schema: team_upsert_schema,
            run: team_upsert,
        },
        Tool {
            name: "activity_upsert",
            description: "Create the named team or return it, and record an activity grouping label in it. An activity is only a grouping, not a runnable factory.",
            schema: activity_upsert_schema,
            run: activity_upsert,
        },
    ]
}

pub fn tools() -> Vec<Tool> {
    let mut out = crate::factory::tasks::tools();
    out.extend(crate::factory::agent_tool::tools());
    out.extend(org_tools());
    out
}

pub fn listing() -> Value {
    let org: Vec<&'static str> = org_tools().iter().map(|t| t.name).collect();
    let list: Vec<Value> = tools()
        .iter()
        .map(|t| {
            json!({
                "name": t.name,
                "description": t.description,
                "inputSchema": if org.contains(&t.name) { (t.schema)() } else { with_session(&(t.schema)()) },
            })
        })
        .collect();
    json!({ "tools": list })
}

fn session_of(args: &Value) -> Result<String, String> {
    args.get("session")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string)
        .ok_or_else(|| {
            "this tool needs a `session` argument: the id of the session it acts for".to_string()
        })
}

fn call(params: &Value) -> Value {
    let Some(name) = params.get("name").and_then(Value::as_str) else {
        return err("tools/call needs a `name`");
    };
    let args = params.get("arguments").cloned().unwrap_or_else(|| json!({}));
    let Some(tool) = tools().into_iter().find(|t| t.name == name) else {
        return err(format!("unknown tool `{name}`"));
    };
    if org_tools().iter().any(|t| t.name == name) {
        return (tool.run)(&args, "");
    }
    match session_of(&args) {
        Ok(session) => (tool.run)(&args, &session),
        Err(e) => err(e),
    }
}

pub fn handle(_state: &Arc<State>, req: &Request, out: &mut Stream<'_>) {
    if req.method != "POST" {
        let _ = out.json(405, &json!({ "error": "POST a JSON-RPC body to /mcp" }));
        return;
    }
    let body: Value = serde_json::from_slice(&req.body).unwrap_or(Value::Null);
    let id = body.get("id").cloned().unwrap_or(Value::Null);
    let method = body.get("method").and_then(Value::as_str).unwrap_or_default();
    let params = body.get("params").cloned().unwrap_or(Value::Null);
    let reply = match method {
        "initialize" => json!({
            "id": id,
            "result": { "protocolVersion": PROTOCOL_VERSION, "capabilities": {} }
        }),
        "tools/list" => json!({ "id": id, "result": listing() }),
        "tools/call" => json!({ "id": id, "result": call(&params) }),
        "ping" => json!({ "id": id, "result": {} }),
        // Notifications carry no id and expect no reply body; acknowledged so
        // a client that waits for one is not left hanging.
        "notifications/initialized" | "notifications/cancelled" => {
            json!({ "id": id, "result": {} })
        }
        other => json!({
            "id": id,
            "error": { "code": -32601, "message": format!("unknown method `{other}`") }
        }),
    };
    let _ = out.json(200, &reply);
}
