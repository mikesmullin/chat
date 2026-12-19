use serde_json::{json, Value};

/// The one tool a self-improvement pass files its findings with. The failing
/// judgements it analyses are already embedded in its user prompt, so the pass
/// needs no read tools — only this one.
pub const TOOL_SUGGEST: &str = "chat__si_suggest";

pub const SUGGEST_DESC: &str = "File a self-improvement suggestion for this factory: the `problem` you found in the failing judgements, and the concrete `solution`. It lands in the review inbox on the Self-improvement page, where a person approves or rejects it.";

/// The factory this session works for. A self-improvement pass is launched as
/// a session attached to the factory, so the tool resolves scope from the
/// calling session and never takes a factory argument from the model.
fn scope(session: &str) -> Result<(String, String), String> {
    let root = crate::api::project_root();
    let found = crate::db::with(&root, |c| {
        c.query_row(
            "SELECT f.team_id, f.slug FROM session_factory sf
             JOIN factories f ON f.id = sf.factory_id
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

pub fn suggest_schema() -> Value {
    json!({
        "type": "object",
        "properties": {
            "problem": { "type": "string", "description": "the problem you found, naming the failing judgements behind it" },
            "solution": { "type": "string", "description": "the concrete change that fixes it" }
        },
        "required": ["problem", "solution"]
    })
}

pub fn si_suggest(args: &Value, session: &str) -> Value {
    let root = crate::api::project_root();
    let problem = arg_str(args, "problem");
    let solution = arg_str(args, "solution");
    crate::mcp::wrap(
        scope(session)
            .and_then(|(team, factory)| {
                super::suggests(&root, &team, &factory, &problem, &solution, session)
                    .map_err(|e| e.message)
            })
            .map(|v| json!({ "ok": true, "suggestion": v }).to_string()),
    )
}

pub fn tools() -> Vec<crate::mcp::Tool> {
    vec![crate::mcp::Tool {
        name: TOOL_SUGGEST,
        description: SUGGEST_DESC,
        schema: suggest_schema,
        run: si_suggest,
    }]
}

/// This tool is the factory's own loop, not arbitrary computer use: it is
/// scoped to the caller's factory (never a factory argument) and a filed
/// suggestion is inert until a person approves it. It therefore skips the
/// per-call approval prompt — a pass that had to be clicked through would
/// never run unattended — while still honouring a stop.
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