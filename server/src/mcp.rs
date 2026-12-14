// The harness's own operations, exposed as an MCP server over HTTP so another
// process (factory, pointed at HARNESS=http://host:port/mcp) can call them as
// tools instead of posting raw HTTP.
//
// Wire protocol: POST /mcp with {"id":N,"method":M,"params":P}; the reply is
// {"id":N,"result":R}. Each tool's schema, description and body live here, so
// the listing and the call can never disagree about what a tool is.

use std::sync::Arc;

use angela::http::{Request as ARequest, ResponseSink};
use rustex1_devserver::{Request, State, Stream};
use serde_json::{json, Value};

pub const PROTOCOL_VERSION: &str = "2024-11-05";

/// One tool: what it is called, what it does, its arguments, and the plain
/// function that runs it against the local angela store.
#[derive(Clone)]
pub struct Tool {
    pub name: &'static str,
    pub description: &'static str,
    pub schema: fn() -> Value,
    pub run: fn(&Value) -> Result<String, String>,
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

fn listing() -> Value {
    let list: Vec<Value> = tools()
        .iter()
        .map(|t| {
            json!({
                "name": t.name,
                "description": t.description,
                "inputSchema": (t.schema)(),
            })
        })
        .collect();
    json!({ "tools": list })
}

fn arg<'a>(args: &'a Value, name: &str) -> Option<&'a str> {
    args.get(name)
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
}

fn required(args: &Value, name: &str) -> Result<String, String> {
    arg(args, name)
        .map(str::to_string)
        .ok_or_else(|| format!("`{name}` is required"))
}

/// The schema shape every tool here shares: an object of named string fields.
fn schema(properties: Value, required: &[&str]) -> Value {
    json!({
        "type": "object",
        "properties": properties,
        "required": required,
        "additionalProperties": false,
    })
}

fn agent_upsert_schema() -> Value {
    schema(
        json!({
            "name": { "type": "string", "description": "The agent's name; it identifies the definition being saved." },
            "model": { "type": "string", "description": "Model reference for the agent (provider:alias)." },
            "soul": { "type": "string", "description": "The agent's soul — its system prompt." },
            "toolAcl": { "type": "object", "description": "Per-tool access: {tool name: none|always|ask}. Omitted tools default to none." }
        }),
        &["name"],
    )
}

fn session_create_schema() -> Value {
    schema(
        json!({
            "title": { "type": "string", "description": "Title for the new conversation." },
            "from": { "type": "string", "description": "Name of the user creating it; that user owns the session." }
        }),
        &[],
    )
}

fn chat_session_prompt_schema() -> Value {
    schema(
        json!({
            "sessionId": { "type": "string", "description": "The conversation the prompt is posted to." },
            "prompt": { "type": "string", "description": "The user message to append and answer." },
            "from": { "type": "string", "description": "Name of the user posting the prompt." },
            "agent": { "type": "string", "description": "Agent to seat (if not seated) and answer this turn." }
        }),
        &["sessionId", "prompt"],
    )
}

fn team_upsert_schema() -> Value {
    schema(
        json!({
            "name": { "type": "string", "description": "The team's name; it identifies the team being created or returned." }
        }),
        &["name"],
    )
}

fn session_read_schema() -> Value {
    schema(
        json!({
            "sessionId": { "type": "string", "description": "The conversation to read." }
        }),
        &["sessionId"],
    )
}

#[derive(Default)]
struct Collected {
    rows: Vec<Value>,
    reply: Option<Value>,
}

impl ResponseSink for Collected {
    fn json(&mut self, _status: u16, body: &Value) {
        self.reply = Some(body.clone());
    }

    fn begin_ndjson(&mut self) {}

    fn row(&mut self, value: &Value) -> bool {
        self.rows.push(value.clone());
        true
    }

    fn end(&mut self) {}
}

/// Hands each row to a collector instead of a socket.
fn dispatch(areq: &ARequest) -> Collected {
    let mut sink = Collected::default();
    crate::api::angela(0).dispatch(areq, &mut sink);
    sink
}

fn agent_upsert(args: &Value) -> Result<String, String> {
    let name = required(args, "name")?;
    let store = &crate::api::angela(0).state.store;
    let agents = store.agents();
    let existing = agents.get(&name);
    let mut def = existing.clone().unwrap_or_default();
    def.name = name.clone();
    if let Some(model) = arg(args, "model") {
        def.model = model.to_string();
    }
    if let Some(soul) = args.get("soul").and_then(Value::as_str) {
        def.soul = soul.to_string();
    }
    if let Some(acl) = args.get("toolAcl").and_then(Value::as_object) {
        def.aliases = serde_json::to_string(acl).unwrap_or_default();
    }
    let previous = existing.as_ref().map(|_| name.as_str());
    agents
        .save(&def, previous)
        .map(|_| json!({ "ok": true }).to_string())
        .map_err(|e| e.to_string())
}

fn session_create(args: &Value) -> Result<String, String> {
    let store = &crate::api::angela(0).state.store;
    let session = store
        .create(angela::session_store::NewSession {
            title: arg(args, "title").map(str::to_string),
            ..Default::default()
        })
        .map_err(|e| e.to_string())?;
    let id = session
        .get("id")
        .and_then(Value::as_str)
        .map(str::to_string)
        .ok_or_else(|| "the session was created without an id".to_string())?;
    if let Some(owner) = arg(args, "from").and_then(|name| store.identity().user_by_name(name)) {
        let _ = store
            .identity()
            .ensure_resource("session", &id, owner.id);
    }
    crate::events::bump_sessions();
    Ok(id)
}

fn chat_session_prompt(args: &Value) -> Result<String, String> {
    let session_id = required(args, "sessionId")?;
    let prompt = args
        .get("prompt")
        .and_then(Value::as_str)
        .map(str::to_string)
        .filter(|p| !p.trim().is_empty())
        .ok_or_else(|| "`prompt` is required".to_string())?;
    let agent = arg(args, "agent").map(str::to_string);
    let from = arg(args, "from").map(str::to_string);
    let store = &crate::api::angela(0).state.store;
    if store.load(&session_id).is_none() {
        return Err(format!("no session `{session_id}`"));
    }
    if let Some(name) = &agent {
        let def = store
            .agents()
            .list()
            .into_iter()
            .find(|d| d.name.eq_ignore_ascii_case(name))
            .ok_or_else(|| format!("no agent named `{name}`"))?;
        let handle = def.name.to_ascii_lowercase();
        let seated_p = store
            .participants(&session_id)
            .into_iter()
            .find(|p| p.is_agent() && p.active && p.handle == handle);
        match seated_p {
            Some(p) => {
                // A seat can pin a stale model; refresh it from the def so an
                // agent_upsert with a new model takes effect on the next turn.
                let mut patch = serde_json::Map::new();
                patch.insert("model".into(), json!(def.model));
                patch.insert("system_prompt".into(), json!(def.system_prompt()));
                store.update_participant(p.id, &patch);
            }
            None => {
                store
                    .invite_mentioned_agent(&session_id, &def)
                    .ok_or_else(|| format!("could not seat agent `{}`", def.name))?;
                crate::events::bump_sessions();
            }
        }
    }
    let body = json!({
        "sessionId": session_id,
        "content": prompt,
        "from": from,
        "agent": agent,
        "tabId": format!("mcp:{session_id}"),
    });
    let areq = ARequest {
        method: "POST".into(),
        path: "/api/chat".into(),
        query: String::new(),
        headers: Default::default(),
        body: serde_json::to_vec(&body).unwrap_or_default(),
    };
    let sink = dispatch(&areq);
    if let Some(reply) = &sink.reply {
        let error = reply
            .get("error")
            .and_then(Value::as_str)
            .unwrap_or("the turn was refused");
        return Err(error.to_string());
    }
    match sink
        .rows
        .iter()
        .rev()
        .find(|r| r.get("type").and_then(Value::as_str) == Some("done"))
    {
        Some(done) if done.get("ok").and_then(Value::as_bool).unwrap_or(false) => {
            Ok(json!({ "ok": true }).to_string())
        }
        Some(done) => Err(done
            .get("error")
            .and_then(Value::as_str)
            .unwrap_or("the turn did not complete")
            .to_string()),
        None => Err("the turn produced no completion".into()),
    }
}

fn team_upsert(args: &Value) -> Result<String, String> {
    let name = required(args, "name")?;
    let root = crate::api::project_root();
    let team = crate::db::with(&root, |c| {
        c.execute(
            "INSERT OR IGNORE INTO teams (name, created_at) VALUES (?1, ?2)",
            rusqlite::params![name, crate::db::now_iso()],
        )
        .map_err(|e| e.to_string())?;
        c.query_row(
            "SELECT id, name, created_at FROM teams WHERE name = ?1",
            [&name],
            |r| {
                Ok(json!({
                    "id": r.get::<_, i64>(0)?,
                    "name": r.get::<_, String>(1)?,
                    "createdAt": r.get::<_, String>(2)?,
                }))
            },
        )
        .map_err(|e| e.to_string())
    })??;
    Ok(json!({ "ok": true, "team": team }).to_string())
}

fn session_read(args: &Value) -> Result<String, String> {
    let session_id = required(args, "sessionId")?;
    let store = &crate::api::angela(0).state.store;
    if store.load(&session_id).is_none() {
        return Err(format!("no session `{session_id}`"));
    }
    let messages = crate::api::chat_messages(store, &session_id);
    serde_json::to_string(&json!({ "sessionId": session_id, "messages": messages }))
        .map_err(|e| e.to_string())
}

pub fn tools() -> Vec<Tool> {
    vec![
        Tool {
            name: "agent_upsert",
            description: "Create or update an agent definition: its name, its model and its soul (system prompt).",
            schema: agent_upsert_schema,
            run: agent_upsert,
        },
        Tool {
            name: "session_create",
            description: "Create a new conversation; returns its id.",
            schema: session_create_schema,
            run: session_create,
        },
        Tool {
            name: "chat_session_prompt",
            description: "Append a user prompt to a conversation and run an agent turn to answer it.",
            schema: chat_session_prompt_schema,
            run: chat_session_prompt,
        },
        Tool {
            name: "session_read",
            description: "Read a conversation's messages as JSON.",
            schema: session_read_schema,
            run: session_read,
        },
        Tool {
            name: "team_upsert",
            description: "Create a team by name, or return it when it already exists.",
            schema: team_upsert_schema,
            run: team_upsert,
        },
    ]
}

fn call(params: &Value) -> Value {
    let Some(name) = params.get("name").and_then(Value::as_str) else {
        return err("tools/call needs a `name`");
    };
    let args = params.get("arguments").cloned().unwrap_or_else(|| json!({}));
    let Some(tool) = tools().into_iter().find(|t| t.name == name) else {
        return err(format!("unknown tool `{name}`"));
    };
    wrap((tool.run)(&args))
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
