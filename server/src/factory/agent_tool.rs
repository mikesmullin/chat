use serde_json::{json, Value};

pub const TOOL_SCORERS: &str = "factory__factory_scorers";
pub const TOOL_SESSIONS: &str = "factory__scoring_sessions";
pub const TOOL_SESSION_READ: &str = "factory__scoring_session_read";
pub const TOOL_SUGGEST: &str = "factory__self_improvement_suggest";

pub const SCORERS_DESC: &str = "List this factory's scorers with their verdict counts and pass rates. Use it to see which checks are failing.";
pub const SESSIONS_DESC: &str = "List recent scoring sessions (verdicts) for this factory: scorer, judged run, score, classification, pass/fail. Pass `failing_only: true` to see only runs that scored below their scorer's passing threshold.";
pub const SESSION_READ_DESC: &str = "Read one scoring session in full: every verdict on that run plus the tail of the run's transcript, so you can see what the worker actually did before proposing a change.";
pub const SUGGEST_DESC: &str = "File a self-improvement suggestion against this factory. It lands in the review inbox and a person approves or rejects it. `target` is `code` (a change to the application) or `definition` (a change to the factory's own definition files).";

/// The factory this session works for. A self-improvement pass is launched as a
/// session attached to the factory, so every tool here resolves scope from the
/// calling session and never takes a factory argument from the model.
fn scope(session: &str) -> Result<(String, String), String> {
    let root = crate::api::project_root();
    let found = crate::db::with(&root, |c| {
        c.query_row(
            "SELECT t.slug, f.slug FROM session_factory sf
             JOIN factories f ON f.id = sf.factory_id
             JOIN teams t ON t.id = sf.team_id
             WHERE sf.session_id = ?1",
            [session],
            |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)),
        )
        .ok()
    })
    .map_err(|e| e)?;
    found.ok_or_else(|| {
        "this session is not attached to a factory — the self-improvement tools \
         only work inside a factory run"
            .to_string()
    })
}

fn arg_str(args: &Value, key: &str) -> String {
    args.get(key)
        .and_then(Value::as_str)
        .unwrap_or_default()
        .trim()
        .to_string()
}

pub fn scorers_schema() -> Value {
    json!({ "type": "object", "properties": {} })
}

pub fn sessions_schema() -> Value {
    json!({
        "type": "object",
        "properties": {
            "scorer": { "type": "string", "description": "limit to one scorer slug" },
            "failing_only": { "type": "boolean", "description": "only failed verdicts" },
            "limit": { "type": "number", "description": "how many rows (default 20, max 50)" }
        }
    })
}

pub fn session_read_schema() -> Value {
    json!({
        "type": "object",
        "properties": {
            "source_session": {
                "type": "string",
                "description": "the judged run's session id (from factory__scoring_sessions)"
            }
        },
        "required": ["source_session"]
    })
}

pub fn suggest_schema() -> Value {
    json!({
        "type": "object",
        "properties": {
            "title": { "type": "string", "description": "one line, imperative" },
            "body": { "type": "string", "description": "what to change and why, citing the failing runs" },
            "scorer": { "type": "string", "description": "the scorer whose failures motivated it" },
            "target": { "type": "string", "enum": ["code", "definition"] },
            "fails": { "type": "number", "description": "how many failing runs it addresses" }
        },
        "required": ["title", "body"]
    })
}

pub fn factory_scorers(_args: &Value, session: &str) -> Value {
    let root = crate::api::project_root();
    crate::mcp::wrap(
        scope(session)
            .and_then(|(team, factory)| super::scorers::list(&root, &team, &factory).map_err(|e| e.message))
            .map(|v| v.to_string()),
    )
}

pub fn scoring_sessions(args: &Value, session: &str) -> Value {
    let root = crate::api::project_root();
    let limit = args.get("limit").and_then(Value::as_f64).unwrap_or(20.0) as usize;
    let scorer = arg_str(args, "scorer");
    let failing_only = args.get("failing_only").and_then(Value::as_bool).unwrap_or(false);
    crate::mcp::wrap(
        scope(session)
            .and_then(|(team, factory)| {
                super::scorers::recent(&root, &team, &factory, &scorer, failing_only, limit).map_err(|e| e.message)
            })
            .map(|v| v.to_string()),
    )
}

pub fn scoring_session_read(args: &Value, session: &str) -> Value {
    let source = arg_str(args, "source_session");
    if source.is_empty() {
        return crate::mcp::err("source_session is required");
    }
    let root = crate::api::project_root();
    crate::mcp::wrap(
        scope(session)
            .and_then(|(team, factory)| super::scorers::read(&root, &team, &factory, &source).map_err(|e| e.message))
            .map(|v| v.to_string()),
    )
}

pub fn self_improvement_suggest(args: &Value, session: &str) -> Value {
    let root = crate::api::project_root();
    let target = arg_str(args, "target");
    let scorer = arg_str(args, "scorer");
    let title = arg_str(args, "title");
    let body = arg_str(args, "body");
    let fails = args.get("fails").and_then(Value::as_f64).unwrap_or(0.0) as i64;
    crate::mcp::wrap(
        scope(session)
            .and_then(|(team, factory)| {
                super::suggests(&root, &team, &factory, &scorer, &title, &body, &target, session, fails)
                    .map_err(|e| e.message)
            })
            .map(|v| json!({ "ok": true, "suggestion": v }).to_string()),
    )
}

pub fn tools() -> Vec<crate::mcp::Tool> {
    vec![
        crate::mcp::Tool { name: TOOL_SCORERS, description: SCORERS_DESC, schema: scorers_schema, run: factory_scorers },
        crate::mcp::Tool { name: TOOL_SESSIONS, description: SESSIONS_DESC, schema: sessions_schema, run: scoring_sessions },
        crate::mcp::Tool { name: TOOL_SESSION_READ, description: SESSION_READ_DESC, schema: session_read_schema, run: scoring_session_read },
        crate::mcp::Tool { name: TOOL_SUGGEST, description: SUGGEST_DESC, schema: suggest_schema, run: self_improvement_suggest },
    ]
}

/// These four tools are the factory's own loop, not arbitrary computer use: they
/// are scoped to the caller's factory (never a factory argument) and a filed
/// suggestion is inert until a person approves it. They therefore skip the
/// per-call approval prompt — a pass that had to be clicked through four times
/// would never run unattended — while still honouring a stop.
pub fn register(agent: &mut agl::agent::Agent, gate: &angela::chat_tools::Gate) {
    let session = gate.session.clone();
    for spec in tools() {
        let stop = std::sync::Arc::clone(&gate.stop);
        let s = session.clone();
        let run = spec.run;
        let (properties, required) = angela::mcp::schema_parts(&(spec.schema)());
        let _ = agent.tool(spec.name, spec.description, properties, required, move |args: &Value| {
            if stop.stopped() {
                return Err("stopped".into());
            }
            crate::mcp::as_result(&run(args, &s))
        });
    }
}
