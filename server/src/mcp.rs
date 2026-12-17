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

pub fn with_session(schema: &Value) -> Value {
    let mut v = schema.clone();
    let Some(obj) = v.as_object_mut() else { return v };
    let props = obj.entry("properties").or_insert_with(|| json!({}));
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

fn listing() -> Value {
    let list: Vec<Value> = tools()
        .iter()
        .map(|t| {
            let needs_session = !harness_tool(t.name);
            json!({
                "name": t.name,
                "description": t.description,
                "inputSchema": if needs_session { with_session(&(t.schema)()) } else { (t.schema)() },
            })
        })
        .collect();
    json!({ "tools": list })
}

fn harness_tool(name: &str) -> bool {
    matches!(
        name,
        "agent_upsert"
            | "session_create"
            | "chat_session_prompt"
            | "stage_activity"
            | "session_read"
            | "session_sandboxes_stop"
            | "team_upsert"
            | "activity_upsert"
    )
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
            "toolAcl": { "type": "object", "description": "Per-tool access: {tool name: none|always|ask}. Omitted tools default to none." },
            "isolation": { "type": "string", "description": "host or sandbox." },
            "containerFile": { "type": "string", "description": "Sandbox Containerfile host path (required when isolation is sandbox and unset)." }
        }),
        &["name"],
    )
}

fn session_create_schema() -> Value {
    schema(
        json!({
            "title": { "type": "string", "description": "Title for the new conversation." },
            "from": { "type": "string", "description": "Name of the user creating it; that user owns the session." },
            "project": { "type": "string", "description": "Optional project group to file the session under (enables its worktree/sandbox config)." },
            "worktreeFrom": { "type": "string", "description": "Optional session whose worktree this one shares instead of getting its own (needs `project`)." }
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
            "agent": { "type": "string", "description": "Agent to seat (if not seated) and answer this turn." },
            "direct": { "type": "boolean", "description": "Answer as a direct reply to the named agent's last assistant message in this conversation. Falls back to a normal turn when that agent has no assistant message yet." }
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

fn activity_upsert_schema() -> Value {
    schema(
        json!({
            "team": { "type": "string", "description": "The team to put this activity under, by name or slug." },
            "name": { "type": "string", "description": "The activity's name; it identifies the activity under the team." }
        }),
        &["team", "name"],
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

fn stage_activity_schema() -> Value {
    schema(json!({ "sessionId": {"type":"string"}, "stage": {"type":["object", "null"]} }), &["sessionId", "stage"])
}

pub(crate) fn stage_activity(args: &Value) -> Result<String, String> {
    let id = required(args, "sessionId")?;
    crate::events::stage_activity(&id, args.get("stage").cloned().unwrap_or(Value::Null));
    Ok(json!({"ok":true}).to_string())
}

#[derive(Default)]
struct Collected {
    rows: Vec<Value>,
    reply: Option<Value>,
    turn_id: Option<u64>,
    assistant_filter: crate::assistant_text::StreamFilter,
}

impl ResponseSink for Collected {
    fn json(&mut self, _status: u16, body: &Value) {
        self.reply = Some(body.clone());
    }

    fn begin_ndjson(&mut self) {}

    fn row(&mut self, value: &Value) -> bool {
        self.rows.push(value.clone());
        if let Some(id) = self.turn_id {
            for row in self.assistant_filter.process(value) { crate::events::turn_row(id, &row); }
        }
        true
    }

    fn end(&mut self) {
        if let Some(id) = self.turn_id.take() {
            if let Some(row) = self.assistant_filter.finish() { crate::events::turn_row(id, &row); }
            crate::events::end_turn(id);
        }
    }
}

pub(crate) fn agent_upsert(args: &Value) -> Result<String, String> {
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
    if let Some(acl) = args.get("toolAcl") {
        crate::tool_acl::apply_to_def(&mut def, acl).map_err(|e| e.to_string())?;
    }
    if let Some(iso) = arg(args, "isolation").filter(|v| *v == "host" || *v == "sandbox") {
        def.isolation = iso.to_string();
    }
    if let Some(cf) = arg(args, "containerFile").filter(|v| !v.trim().is_empty()) {
        def.containerfile = cf.to_string();
    }
    let previous = existing.as_ref().map(|_| name.as_str());
    agents
        .save(&def, previous)
        .map_err(|e| e.to_string())?;
    // Disk is authoritative: persist the definition back to its YAML file.
    let root = crate::api::project_root();
    let (kind, team, activity, existing_spec) =
        if let Some(r) = crate::agents_files::find(&root, crate::agents_files::KIND_AGENT, &name) {
            let (t, a) = crate::agents_files::resource_scope(&r);
            let spec = r.doc.get("spec").and_then(Value::as_object).cloned();
            (crate::agents_files::KIND_AGENT, t, a, spec)
        } else if let Some(r) = crate::agents_files::find(&root, crate::agents_files::KIND_WORKER, &name) {
            let (t, a) = crate::agents_files::resource_scope(&r);
            let spec = r.doc.get("spec").and_then(Value::as_object).cloned();
            (crate::agents_files::KIND_WORKER, t, a, spec)
        } else {
            let (t, a) = crate::teams::scope_pairs(&root)
                .into_iter()
                .next()
                .unwrap_or_else(|| ("home".into(), "random".into()));
            (crate::agents_files::KIND_AGENT, t, a, None)
        };
    let mut agent = def.to_json();
    if let Some(acl) = agent.get("aliases").and_then(Value::as_str) {
        if let Ok(map) = serde_json::from_str::<Value>(acl) {
            if map.is_object() {
                if let Some(obj) = agent.as_object_mut() {
                    obj.insert("toolAcl".into(), map);
                }
            }
        }
    }
    crate::agents_files::write_from_agent_json(
        &root,
        kind,
        &team,
        &activity,
        &name,
        &def.description,
        &agent,
        existing_spec.as_ref(),
    )
    .ok_or_else(|| "could not write agent file".to_string())?;
    crate::agents_files::sync_from_disk(&root);
    Ok(json!({ "ok": true }).to_string())
}

pub(crate) fn session_create(args: &Value) -> Result<String, String> {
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
    if let Some(project) = arg(args, "project").filter(|p| !p.trim().is_empty()) {
        store.assign_project(&id, project).map_err(|e| e.to_string())?;
        if let Some(owner) = arg(args, "worktreeFrom").filter(|o| !o.trim().is_empty()) {
            crate::hostgit::share_session_worktree(&crate::api::project_root(), store, owner, &id)?;
        }
    }
    // Stamp the session's team->activity scope when the caller (factory run)
    // supplies it, so the session lists under that scope.
    if let (Some(team), Some(activity)) = (arg(args, "team"), arg(args, "activity")) {
        let root = crate::api::project_root();
        let _ = crate::db::with(&root, |c| {
            c.execute(
                "UPDATE conversation SET team = ?1, activity = ?2 WHERE id = ?3",
                rusqlite::params![team, activity, id],
            )
        });
    }
    crate::events::bump_sessions();
    Ok(id)
}

pub(crate) fn chat_session_prompt(args: &Value) -> Result<String, String> {
    let session_id = required(args, "sessionId")?;
    let prompt = args
        .get("prompt")
        .and_then(Value::as_str)
        .map(str::to_string)
        .filter(|p| !p.trim().is_empty())
        .ok_or_else(|| "`prompt` is required".to_string())?;
    let agent = arg(args, "agent").map(str::to_string);
    let from = arg(args, "from").map(str::to_string);
    let direct = args.get("direct").and_then(Value::as_bool).unwrap_or(false);
    let store = &crate::api::angela(0).state.store;
    if store.load(&session_id).is_none() {
        return Err(format!("no session `{session_id}`"));
    }
    let mut direct_reply_to: Option<String> = None;
    if let Some(name) = &agent {
        let def = store
            .agents()
            .list()
            .into_iter()
            .find(|d| d.name.eq_ignore_ascii_case(name))
            .ok_or_else(|| format!("no agent named `{name}`"))?;
        let handle = def.name.to_ascii_lowercase();
        if direct {
            direct_reply_to = crate::api::chat_messages(store, &session_id)
                .into_iter()
                .rev()
                .find(|row| {
                    row.get("kind").and_then(Value::as_str) == Some("assistant")
                        && row.get("handle").and_then(Value::as_str) == Some(handle.as_str())
                })
                .and_then(|row| row.get("eventId").and_then(Value::as_str).map(str::to_string));
        }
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
    let mut body = json!({
        "sessionId": session_id,
        "content": prompt,
        "from": from,
        "agent": agent,
        "tabId": format!("mcp:{session_id}"),
    });
    if let Some(event) = direct_reply_to {
        body["directReply"] = json!(true);
        body["directReplyTo"] = json!(event);
    }
    let areq = ARequest {
        method: "POST".into(),
        path: "/api/chat".into(),
        query: String::new(),
        headers: Default::default(),
        body: serde_json::to_vec(&body).unwrap_or_default(),
    };
    let baseline = crate::api::chat_messages(store, &session_id);
    let turn_id = crate::events::begin_turn(&session_id, baseline, prompt);
    let mut sink = Collected { turn_id: Some(turn_id), ..Default::default() };
    crate::api::angela(0).dispatch(&areq, &mut sink);
    sink.end();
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

pub(crate) fn team_upsert(args: &Value) -> Result<String, String> {
    let name = required(args, "name")?;
    let team = crate::teams::upsert_team(&crate::api::project_root(), &name)?;
    Ok(json!({ "ok": true, "team": team }).to_string())
}

pub(crate) fn activity_upsert(args: &Value) -> Result<String, String> {
    let team = required(args, "team")?;
    let name = required(args, "name")?;
    let activity = crate::teams::upsert_activity(&crate::api::project_root(), &team, &name)?;
    Ok(json!({ "ok": true, "activity": activity }).to_string())
}

pub(crate) fn session_read(args: &Value) -> Result<String, String> {
    let session_id = required(args, "sessionId")?;
    let store = &crate::api::angela(0).state.store;
    if store.load(&session_id).is_none() {
        return Err(format!("no session `{session_id}`"));
    }
    let messages = crate::api::chat_messages(store, &session_id);
    serde_json::to_string(&json!({ "sessionId": session_id, "messages": messages }))
        .map_err(|e| e.to_string())
}

fn session_sandboxes_stop_schema() -> Value {
    schema(
        json!({
            "sessionId": { "type": "string", "description": "The conversation whose sandboxes to shut down." }
        }),
        &["sessionId"],
    )
}

pub(crate) fn session_sandboxes_stop(args: &Value) -> Result<String, String> {
    let session_id = required(args, "sessionId")?;
    let store = &crate::api::angela(0).state.store;
    if store.load(&session_id).is_none() {
        return Err(format!("no session `{session_id}`"));
    }
    let stopped = angela::sandbox::destroy_for_session(store, &session_id);
    serde_json::to_string(&json!({ "sessionId": session_id, "stopped": stopped })).map_err(|e| e.to_string())
}

fn run_agent_upsert(a: &Value, _s: &str) -> Value { wrap(agent_upsert(a)) }
fn run_session_create(a: &Value, _s: &str) -> Value { wrap(session_create(a)) }
fn run_chat_session_prompt(a: &Value, _s: &str) -> Value { wrap(chat_session_prompt(a)) }
fn run_stage_activity(a: &Value, _s: &str) -> Value { wrap(stage_activity(a)) }
fn run_session_read(a: &Value, _s: &str) -> Value { wrap(session_read(a)) }
fn run_session_sandboxes_stop(a: &Value, _s: &str) -> Value { wrap(session_sandboxes_stop(a)) }
fn run_team_upsert(a: &Value, _s: &str) -> Value { wrap(team_upsert(a)) }
fn run_activity_upsert(a: &Value, _s: &str) -> Value { wrap(activity_upsert(a)) }

pub fn tools() -> Vec<Tool> {
    let mut out = vec![
        Tool {
            name: "agent_upsert",
            description: "Create or update an agent definition: its name, its model and its soul (system prompt).",
            schema: agent_upsert_schema,
            run: run_agent_upsert,
        },
        Tool {
            name: "session_create",
            description: "Create a new conversation; returns its id.",
            schema: session_create_schema,
            run: run_session_create,
        },
        Tool {
            name: "chat_session_prompt",
            description: "Append a user prompt to a conversation and run an agent turn to answer it. With `direct`, answer as a direct reply to the named agent's last assistant message.",
            schema: chat_session_prompt_schema,
            run: run_chat_session_prompt,
        },
        Tool {
            name: "stage_activity",
            description: "Publish the stage currently running for a coordinator session.",
            schema: stage_activity_schema,
            run: run_stage_activity,
        },
        Tool {
            name: "session_read",
            description: "Read a conversation's messages as JSON.",
            schema: session_read_schema,
            run: run_session_read,
        },
        Tool {
            name: "session_sandboxes_stop",
            description: "Shut down every sandbox a conversation is running; returns how many were stopped.",
            schema: session_sandboxes_stop_schema,
            run: run_session_sandboxes_stop,
        },
        Tool {
            name: "team_upsert",
            description: "Create a team by name, or return it when it already exists.",
            schema: team_upsert_schema,
            run: run_team_upsert,
        },
        Tool {
            name: "activity_upsert",
            description: "Create an activity under a team, or return it when it already exists.",
            schema: activity_upsert_schema,
            run: run_activity_upsert,
        },
    ];
    out.extend(crate::factory::tasks::tools());
    out.extend(crate::factory::agent_tool::tools());
    out
}

fn call(params: &Value) -> Value {
    let Some(name) = params.get("name").and_then(Value::as_str) else {
        return err("tools/call needs a `name`");
    };
    let args = params.get("arguments").cloned().unwrap_or_else(|| json!({}));
    let Some(tool) = tools().into_iter().find(|t| t.name == name) else {
        return err(format!("unknown tool `{name}`"));
    };
    let session = args
        .get("session")
        .and_then(Value::as_str)
        .map(str::trim)
        .unwrap_or_default()
        .to_string();
    (tool.run)(&args, &session)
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
