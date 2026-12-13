use serde_json::{json, Value};

pub const TOOL_SCORERS: &str = "chat__factory_scorers";
pub const TOOL_SESSIONS: &str = "chat__scoring_sessions";
pub const TOOL_SESSION_READ: &str = "chat__scoring_session_read";
pub const TOOL_SUGGEST: &str = "chat__self_improvement_suggest";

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

/// These four tools are the factory's own loop, not arbitrary computer use: they
/// are scoped to the caller's factory (never a factory argument) and a filed
/// suggestion is inert until a person approves it. They therefore skip the
/// per-call approval prompt — a pass that had to be clicked through four times
/// would never run unattended — while still honouring a stop.
fn tool(
    agent: &mut agl::agent::Agent,
    name: &str,
    description: &str,
    schema: &Value,
    gate: &angela::chat_tools::Gate,
    body: Box<dyn Fn(&Value) -> Result<String, String> + Send + Sync>,
) {
    let stop = std::sync::Arc::clone(&gate.stop);
    let (properties, required) = angela::mcp::schema_parts(schema);
    let _ = agent.tool(name, description, properties, required, move |args: &Value| {
        if stop.stopped() {
            return Err("stopped".into());
        }
        body(args)
    });
}

fn arg_str(args: &Value, key: &str) -> String {
    args.get(key)
        .and_then(Value::as_str)
        .unwrap_or_default()
        .trim()
        .to_string()
}

pub fn register(agent: &mut agl::agent::Agent, gate: &angela::chat_tools::Gate) {
    let session = gate.session.clone();

    let s = session.clone();
    tool(
        agent,
        TOOL_SCORERS,
        "List this factory's scorers with their verdict counts and pass rates. \
         Use it to see which checks are failing.",
        &json!({ "type": "object", "properties": {} }),
        &gate,
        Box::new(move |_args: &Value| {
            let (team, factory) = scope(&s)?;
            let root = crate::api::project_root();
            let v = super::scorers::list(&root, &team, &factory).map_err(|e| e.message)?;
            Ok(v.to_string())
        }),
    );

    let s = session.clone();
    tool(
        agent,
        TOOL_SESSIONS,
        "List recent scoring sessions (verdicts) for this factory: scorer, \
         judged run, score, classification, pass/fail. Pass `failing_only: true` \
         to see only runs that scored below their scorer's passing threshold.",
        &json!({
            "type": "object",
            "properties": {
                "scorer": { "type": "string", "description": "limit to one scorer slug" },
                "failing_only": { "type": "boolean", "description": "only failed verdicts" },
                "limit": { "type": "number", "description": "how many rows (default 20, max 50)" }
            }
        }),
        &gate,
        Box::new(move |args: &Value| {
            let (team, factory) = scope(&s)?;
            let root = crate::api::project_root();
            let limit = args
                .get("limit")
                .and_then(Value::as_f64)
                .unwrap_or(20.0) as usize;
            let v = super::scorers::recent(
                &root,
                &team,
                &factory,
                &arg_str(args, "scorer"),
                args.get("failing_only").and_then(Value::as_bool).unwrap_or(false),
                limit,
            )
            .map_err(|e| e.message)?;
            Ok(v.to_string())
        }),
    );

    let s = session.clone();
    tool(
        agent,
        TOOL_SESSION_READ,
        "Read one scoring session in full: every verdict on that run plus the \
         tail of the run's transcript, so you can see what the worker actually \
         did before proposing a change.",
        &json!({
            "type": "object",
            "properties": {
                "source_session": {
                    "type": "string",
                    "description": "the judged run's session id (from chat__scoring_sessions)"
                }
            },
            "required": ["source_session"]
        }),
        &gate,
        Box::new(move |args: &Value| {
            let source = arg_str(args, "source_session");
            if source.is_empty() {
                return Err("source_session is required".into());
            }
            let (team, factory) = scope(&s)?;
            let root = crate::api::project_root();
            let v = super::scorers::read(&root, &team, &factory, &source)
                .map_err(|e| e.message)?;
            Ok(v.to_string())
        }),
    );

    let s = session.clone();
    tool(
        agent,
        TOOL_SUGGEST,
        "File a self-improvement suggestion against this factory. It lands in \
         the review inbox and a person approves or rejects it. `target` is \
         `code` (a change to the application) or `definition` (a change to the \
         factory's own definition files).",
        &json!({
            "type": "object",
            "properties": {
                "title": { "type": "string", "description": "one line, imperative" },
                "body": { "type": "string", "description": "what to change and why, citing the failing runs" },
                "scorer": { "type": "string", "description": "the scorer whose failures motivated it" },
                "target": { "type": "string", "enum": ["code", "definition"] },
                "fails": { "type": "number", "description": "how many failing runs it addresses" }
            },
            "required": ["title", "body"]
        }),
        &gate,
        Box::new(move |args: &Value| {
            let (team, factory) = scope(&s)?;
            let root = crate::api::project_root();
            let target = arg_str(args, "target");
            let fails = args.get("fails").and_then(Value::as_f64).unwrap_or(0.0) as i64;
            let v = super::suggests(
                &root,
                &team,
                &factory,
                &arg_str(args, "scorer"),
                &arg_str(args, "title"),
                &arg_str(args, "body"),
                &target,
                &s,
                fails,
            )
            .map_err(|e| e.message)?;
            Ok(json!({ "ok": true, "suggestion": v }).to_string())
        }),
    );
}
