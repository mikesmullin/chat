use std::path::Path;

use rusqlite::OptionalExtension;
use serde_json::{json, Value};

use super::plan::{Scope, Stage};

pub const TOOL_TRANSIT: &str = "factory__transit_blueprint";
pub const TOOL_NOTIFY: &str = "factory__notify_supervisor";
pub const TOOL_OUTCOME: &str = "factory__stage_outcome";
pub const END: &str = "end";

pub enum Role {
    Coordinator(i64),
    Task,
    None,
}

pub fn role(root: &Path, session: &str) -> Role {
    crate::db::with(root, |c| {
        if let Some((task, run)) = c
            .query_row("SELECT id, run_id FROM run_tasks WHERE session_id = ?1", [session], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, i64>(1)?)))
            .optional()
            .ok()
            .flatten()
        {
            let _ = (task, run);
            return Role::Task;
        }
        let run = c
            .query_row("SELECT id, env FROM runs WHERE session_id = ?1", [session], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?)))
            .optional()
            .ok()
            .flatten();
        match run {
            Some((id, env)) if serde_json::from_str::<Value>(&env).ok().and_then(|e| e.get("RUN_ROUTING").and_then(Value::as_str).map(str::to_string)).as_deref() == Some("coordinator") => Role::Coordinator(id),
            _ => Role::None,
        }
    })
    .unwrap_or(Role::None)
}

pub fn title_of(stage: &Stage) -> String {
    stage.raw.get("displayName").and_then(Value::as_str).map(str::to_string).unwrap_or_else(|| {
        let mut c = stage.name.chars();
        c.next().map(|f| f.to_uppercase().collect::<String>() + c.as_str()).unwrap_or_default()
    })
}

pub fn stage_at<'a>(scope: &'a Scope, path: &str) -> Option<&'a Stage> {
    let names = scope.path_to(path)?;
    let mut here = scope;
    let mut found = None;
    for (i, name) in names.iter().enumerate() {
        let stage = here.stages.get(name)?;
        if i + 1 < names.len() {
            here = stage.scope.as_ref()?;
        }
        found = Some(stage);
    }
    found
}

#[derive(Clone, Debug)]
pub struct Option_ {
    pub path: String,
    pub title: String,
    pub worker: String,
    pub when: String,
}

fn parent_of(path: &str) -> String {
    path.rsplit_once('/').map(|(p, _)| p.to_string()).unwrap_or_default()
}

fn expand(bp: &Scope, scope_path: &str, target: &str, when: &str, out: &mut Vec<Option_>, depth: usize) {
    if depth > 16 {
        return;
    }
    if target == END || target.is_empty() {
        if scope_path.is_empty() {
            out.push(Option_ { path: END.into(), title: "End".into(), worker: String::new(), when: when.to_string() });
        } else if let Some(stage) = stage_at(bp, scope_path) {
            let parent = parent_of(scope_path);
            let edges = if stage.to.is_empty() { vec![super::plan::Edge { to: END.into(), when: String::new() }] } else { stage.to.clone() };
            for e in edges {
                let w = [when, e.when.as_str()].iter().filter(|s| !s.is_empty()).cloned().collect::<Vec<_>>().join("; ");
                expand(bp, &parent, &e.to, &w, out, depth + 1);
            }
        }
        return;
    }
    let path = if scope_path.is_empty() { target.to_string() } else { format!("{scope_path}/{target}") };
    let Some(stage) = stage_at(bp, &path) else { return };
    match &stage.scope {
        Some(child) => {
            for e in &child.start {
                let w = [when, e.when.as_str()].iter().filter(|s| !s.is_empty()).cloned().collect::<Vec<_>>().join("; ");
                expand(bp, &path, &e.to, &w, out, depth + 1);
            }
        }
        None => out.push(Option_ { path: path.clone(), title: title_of(stage), worker: stage.worker.clone(), when: when.to_string() }),
    }
}

pub fn options(bp: &Scope, from: &str) -> Vec<Option_> {
    let mut out = Vec::new();
    if from.is_empty() {
        for e in &bp.start {
            expand(bp, "", &e.to, &e.when, &mut out, 0);
        }
    } else if let Some(stage) = stage_at(bp, from) {
        let parent = parent_of(from);
        let edges = if stage.to.is_empty() { vec![super::plan::Edge { to: END.into(), when: String::new() }] } else { stage.to.clone() };
        for e in edges {
            expand(bp, &parent, &e.to, &e.when, &mut out, 0);
        }
        if stage.scope.is_none() {
            out.push(Option_ { path: from.to_string(), title: title_of(stage), worker: stage.worker.clone(), when: "retry this stage".into() });
        }
    }
    out
}

pub fn options_text(opts: &[Option_]) -> String {
    opts.iter()
        .map(|o| {
            let who = if o.worker.is_empty() { String::new() } else { format!(" (worker `{}`)", o.worker) };
            let when = if o.when.is_empty() { String::new() } else { format!(" — when: {}", o.when) };
            format!("- `{}`{who}{when}", o.path)
        })
        .collect::<Vec<_>>()
        .join("\n")
}

pub struct RunCtx {
    pub run: Value,
    pub factory: super::defs::Factory,
    pub tree: super::defs::Tree,
    pub bp: Scope,
}

pub fn run_ctx(root: &Path, run_id: i64) -> Option<RunCtx> {
    let run = crate::db::with(root, |c| crate::jobs::store::run_by_id(c, run_id)).ok().flatten()?;
    let factory = super::defs::by_id(root, run["factoryId"].as_str()?)?;
    let tree = super::defs::at(&factory.dir, run["definitionSha"].as_str().unwrap_or_default());
    let bp = super::plan::blueprint(&tree.factory())?;
    Some(RunCtx { run, factory, tree, bp })
}

pub fn position(root: &Path, run_id: i64) -> String {
    crate::db::with(root, |c| {
        c.query_row("SELECT stage_path FROM run_tasks WHERE run_id = ?1 AND stage_path <> 'end' ORDER BY id DESC LIMIT 1", [run_id], |r| r.get::<_, String>(0))
            .optional()
            .ok()
            .flatten()
            .unwrap_or_default()
    })
    .unwrap_or_default()
}

fn task_row(r: &rusqlite::Row) -> rusqlite::Result<Value> {
    Ok(json!({
        "id": r.get::<_, i64>(0)?,
        "runId": r.get::<_, i64>(1)?,
        "stage": r.get::<_, String>(2)?,
        "stageTitle": r.get::<_, String>(3)?,
        "worker": r.get::<_, String>(4)?,
        "prompt": r.get::<_, String>(5)?,
        "sessionId": r.get::<_, Option<String>>(6)?,
        "state": r.get::<_, String>(7)?,
        "error": r.get::<_, Option<String>>(8)?,
        "createdAt": r.get::<_, String>(9)?,
        "startedAt": r.get::<_, Option<String>>(10)?,
        "endedAt": r.get::<_, Option<String>>(11)?,
    }))
}

const TASK_COLS: &str = "id, run_id, stage_path, stage_title, worker, prompt, session_id, state, error, created_at, started_at, ended_at";

pub fn tasks(root: &Path, run_id: i64) -> Vec<Value> {
    crate::db::with(root, |c| {
        c.prepare(&format!("SELECT {TASK_COLS} FROM run_tasks WHERE run_id = ?1 ORDER BY id"))
            .and_then(|mut st| st.query_map([run_id], task_row).map(|it| it.flatten().collect()))
            .unwrap_or_default()
    })
    .unwrap_or_default()
}

pub fn pending(root: &Path, run_id: i64) -> Option<Value> {
    crate::db::with(root, |c| c.query_row(&format!("SELECT {TASK_COLS} FROM run_tasks WHERE run_id = ?1 AND state = 'idle' ORDER BY id DESC LIMIT 1"), [run_id], task_row).optional().ok().flatten())
        .ok()
        .flatten()
}

pub fn set_task(root: &Path, id: i64, state: &str, error: Option<&str>, started: bool, ended: bool) {
    let now = crate::db::now_iso();
    let _ = crate::db::with(root, |c| {
        c.execute(
            "UPDATE run_tasks SET state = ?2, error = COALESCE(?3, error),
               started_at = CASE WHEN ?4 THEN ?5 ELSE started_at END,
               ended_at = CASE WHEN ?6 THEN ?5 ELSE ended_at END
             WHERE id = ?1",
            rusqlite::params![id, state, error, started, now, ended],
        )
    });
    crate::events::bump_jobs();
    crate::events::bump_sessions();
}

pub fn outcome(root: &Path, session: &str) -> Option<(String, String)> {
    crate::db::with(root, |c| {
        c.query_row("SELECT state, COALESCE(error, '') FROM session_outcomes WHERE session_id = ?1", [session], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)))
            .optional()
            .ok()
            .flatten()
    })
    .ok()
    .flatten()
}

pub fn clear_outcome(root: &Path, session: &str) {
    let _ = crate::db::with(root, |c| c.execute("DELETE FROM session_outcomes WHERE session_id = ?1", [session]));
}

pub fn take_messages(root: &Path, session: &str) -> Vec<Value> {
    crate::db::with(root, |c| {
        let rows: Vec<Value> = c
            .prepare("SELECT summary, detail FROM task_messages WHERE session_id = ?1 AND delivered = 0 ORDER BY id")
            .and_then(|mut st| st.query_map([session], |r| Ok(json!({ "summary": r.get::<_, String>(0)?, "detail": r.get::<_, String>(1)? }))).map(|it| it.flatten().collect()))
            .unwrap_or_default();
        let _ = c.execute("UPDATE task_messages SET delivered = 1 WHERE session_id = ?1", [session]);
        rows
    })
    .unwrap_or_default()
}

pub fn task_guide(stage_title: &str, run_title: &str) -> String {
    format!(
        "## Your role: the worker for one stage of a factory run\n\
         You are working the **{stage_title}** stage of the run \"{run_title}\". Your supervisor — the run's coordinating worker — \
         launched you with a brief; the stage's own instructions follow it.\n\
         - Do this stage's work and nothing beyond it.\n\
         - Report what you found or produced with `{TOOL_NOTIFY}(summary, detail)`: `summary` is a short title \
           (\"Triage findings\"), `detail` one to three plain sentences. Report at least once, before you finish.\n\
         - You cannot ask the operator yourself. If a human decision is needed, put the question in your report and finish; \
           your supervisor will ask.\n\
         - Finish by calling `{TOOL_OUTCOME}(success, err)`: `success: true` when the stage's work is done, \
           `false` with a one-line reason when it cannot be. Nothing you write after that is read."
    )
}

pub fn coordinator_guide(ctx: &RunCtx) -> String {
    let doc = ctx.tree.factory();
    let name = doc.get("name").and_then(Value::as_str).unwrap_or(&ctx.factory.slug).to_string();
    let mut stages = String::new();
    for s in ctx.bp.leaves() {
        if s.scope.is_some() {
            stages.push_str(&format!("- `{}` — {} (a scope that groups the stages below it)\n", s.path, title_of(s)));
            continue;
        }
        let brief = super::plan::prompt_text(&ctx.tree, &s.raw).lines().find(|l| !l.trim().is_empty()).unwrap_or_default().trim().to_string();
        stages.push_str(&format!("- `{}` — {}, worked by `{}`. {}\n", s.path, title_of(s), s.worker, brief));
    }
    let mut transitions = String::new();
    fn walk(scope: &Scope, out: &mut String) {
        let here = if scope.path.is_empty() { "start".to_string() } else { format!("{}/start", scope.path) };
        for e in &scope.start {
            out.push_str(&format!("- {here} → {}{}\n", e.to, if e.when.is_empty() { String::new() } else { format!(" (when: {})", e.when) }));
        }
        for s in scope.stages.values() {
            for e in &s.to {
                out.push_str(&format!("- {} → {}{}\n", s.path, e.to, if e.when.is_empty() { String::new() } else { format!(" (when: {})", e.when) }));
            }
            if let Some(child) = &s.scope {
                walk(child, out);
            }
        }
    }
    walk(&ctx.bp, &mut transitions);
    format!(
        "## Your role: the coordinating worker of the \"{name}\" factory\n\
         You route each run through the blueprint below, one stage at a time. You never do a stage's work yourself.\n\
         - On a new request: acknowledge it in one short sentence (for example \"I'll route this through the blueprint, \
           starting with triage.\") and call `{TOOL_TRANSIT}` for the first stage.\n\
         - `{TOOL_TRANSIT}(stage, prompt)` launches the stage's worker in its own session and ends your turn. `stage` is a \
           stage path from the list you are given; `prompt` is the worker's brief: a short imperative title of the work \
           (\"Add Klarna as a payment method\"), followed by the findings and decisions it needs from earlier stages.\n\
         - When a stage finishes you receive its outcome and its worker's messages. Choose the next transition whose \
           condition matches what the worker reported. Retrying the same stage is allowed when it failed for a reason \
           you can fix in the brief.\n\
         - If a worker reports that a human decision is needed, ask the operator with `chat__ask` (2-4 short options; \
           mark the one you recommend with `recommended`, never in the label text) before the next transition, and pass \
           the answer on in the next brief.\n\
         - When the blueprint reaches its end, call `{TOOL_TRANSIT}` with stage `end` — that completes the run — after one \
           sentence saying what was delivered.\n\
         - If the run cannot continue, call `{TOOL_OUTCOME}(success=false, err)` to fail it.\n\n\
         ### Stages\n{stages}\n### Transitions\n{transitions}"
    )
}

/// Queue the blueprint's final task. Transiting to `end` from a coordinator
/// call and the auto-end rule both come through here, so the run completes one
/// way: this row, then the pending-`end` handling in the coordinator loop.
pub fn end_task(root: &Path, run_id: i64, prompt: &str) -> Result<(), String> {
    crate::db::with(root, |c| {
        c.execute(
            "INSERT INTO run_tasks (run_id, stage_path, stage_title, prompt, state, created_at) VALUES (?1, 'end', 'End', ?2, 'idle', ?3)",
            rusqlite::params![run_id, prompt, crate::db::now_iso()],
        )
        .map_err(|e| e.to_string())
        .map(|_| ())
    })??;
    crate::events::bump_jobs();
    Ok(())
}

pub fn stage_session(ctx: &RunCtx, title: &str, worker: &str) -> Result<String, String> {
    if crate::harness::endpoint().is_some() {
        let project = ctx.tree.factory().get("harnessProject").and_then(Value::as_str).map(str::to_string);
        crate::harness::create_session(title, &super::run::request_from(&ctx.run), project.as_deref(), ctx.run["sessionId"].as_str(), Some(&ctx.factory.team), Some(&ctx.factory.slug))
    } else {
        let agent = super::run::qualified(&ctx.factory, worker);
        let session = crate::jobs::drivers::seated_session(&agent, worker, title)?;
        let mut meta = serde_json::Map::new();
        meta.insert("soulAppendage".into(), json!(task_guide(worker, ctx.run["title"].as_str().unwrap_or("Run"))));
        crate::api::angela(0).state.store.update_meta(&session, meta);
        Ok(session)
    }
}

fn transit(root: &Path, run_id: i64, args: &Value) -> Result<String, String> {
    let ctx = run_ctx(root, run_id).ok_or("the run is gone")?;
    let state = ctx.run["state"].as_str().unwrap_or_default();
    if !crate::jobs::store::active_run_states().contains(&state) {
        return Err(format!("the run is {state}; it takes no more transitions"));
    }
    if pending(root, run_id).is_some() {
        return Err("a transition is already pending; wait for its outcome".into());
    }
    let wanted = args.get("stage").and_then(Value::as_str).unwrap_or_default().trim().trim_matches('`').to_string();
    let prompt = args.get("prompt").and_then(Value::as_str).unwrap_or_default().trim().to_string();
    let from = position(root, run_id);
    let opts = options(&ctx.bp, &from);
    let lower = wanted.to_ascii_lowercase();
    let pick = opts.iter().find(|o| o.path.eq_ignore_ascii_case(&wanted))
        .or_else(|| opts.iter().find(|o| o.title.eq_ignore_ascii_case(&wanted)))
        .or_else(|| opts.iter().find(|o| o.path.rsplit('/').next().is_some_and(|leaf| leaf.eq_ignore_ascii_case(&lower))))
        .cloned()
        .ok_or_else(|| format!("`{wanted}` is not a transition from {}. Choose one of:\n{}", if from.is_empty() { "the start".to_string() } else { format!("`{from}`") }, options_text(&opts)))?;
    let now = crate::db::now_iso();
    if pick.path == END {
        end_task(root, run_id, &prompt)?;
        return Ok(json!({ "end": true, "note": "The run will complete now." }).to_string());
    }
    if prompt.is_empty() {
        return Err("give the worker a `prompt` (its brief)".into());
    }
    let title = format!("{} · {}", ctx.run["title"].as_str().unwrap_or("Run"), pick.title);
    let session = stage_session(&ctx, &title, &pick.worker)?;
    let _ = crate::db::with(root, |c| super::store::attach_session(c, &ctx.factory.id, &ctx.factory.team_id, &session));
    let id = crate::db::with(root, |c| {
        c.execute(
            "INSERT INTO run_tasks (run_id, stage_path, stage_title, worker, prompt, session_id, state, created_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, 'idle', ?7)",
            rusqlite::params![run_id, pick.path, pick.title, pick.worker, prompt, session, now],
        )
        .map(|_| c.last_insert_rowid())
    })
    .map_err(|e| e.to_string())?
    .map_err(|e| e.to_string())?;
    crate::events::bump_jobs();
    Ok(json!({
        "task": { "id": id, "sessionId": session, "stage": pick.path, "stageTitle": pick.title, "worker": pick.worker, "prompt": prompt },
        "note": "The worker is launched. Your turn ends here; you will be told when the stage finishes.",
    })
    .to_string())
}

fn record_outcome(root: &Path, session: &str, args: &Value) -> Result<String, String> {
    let success = args.get("success").and_then(Value::as_bool).ok_or("`success` must be true or false")?;
    let err = args.get("err").and_then(Value::as_str).unwrap_or_default().trim().to_string();
    if !success && err.is_empty() {
        return Err("give a one-line reason in `err` when success is false".into());
    }
    let state = if success { "success" } else { "fail" };
    crate::db::with(root, |c| {
        c.execute(
            "INSERT INTO session_outcomes (session_id, state, error, at) VALUES (?1, ?2, ?3, ?4)
             ON CONFLICT (session_id) DO UPDATE SET state = excluded.state, error = excluded.error, at = excluded.at",
            rusqlite::params![session, state, if err.is_empty() { None } else { Some(err.clone()) }, crate::db::now_iso()],
        )
    })
    .map_err(|e| e.to_string())?
    .map_err(|e| e.to_string())?;
    crate::events::bump_sessions();
    Ok(format!("Outcome recorded: {state}. Your turn ends here."))
}

fn notify(root: &Path, session: &str, args: &Value) -> Result<String, String> {
    let summary = args.get("summary").and_then(Value::as_str).map(str::trim).filter(|s| !s.is_empty()).ok_or("`summary` is required")?;
    let detail = args.get("detail").and_then(Value::as_str).unwrap_or_default().trim();
    crate::db::with(root, |c| {
        c.execute(
            "INSERT INTO task_messages (session_id, summary, detail, created_at) VALUES (?1, ?2, ?3, ?4)",
            rusqlite::params![session, summary, detail, crate::db::now_iso()],
        )
    })
    .map_err(|e| e.to_string())?
    .map_err(|e| e.to_string())?;
    Ok("Delivered to your supervisor.".into())
}

pub const TRANSIT_DESC: &str = "Launch the worker for the next blueprint stage, with its brief. Ends your turn; you are told when the stage finishes. Use stage `end` to complete the run.";
pub const NOTIFY_DESC: &str = "Send a message to your supervisor (the run's coordinating worker): a short summary title and a one-to-three sentence detail.";
pub const OUTCOME_DESC: &str = "Finish your work with its outcome: success=true when done; success=false with a one-line `err` when it cannot be done. Ends your turn.";

pub fn transit_schema() -> Value {
    json!({
        "type": "object",
        "properties": {
            "stage": { "type": "string", "description": "The stage path to transit to, or `end`." },
            "prompt": { "type": "string", "description": "The worker's brief: a short imperative title, then the findings and decisions it needs." }
        },
        "required": ["stage", "prompt"]
    })
}

pub fn notify_schema() -> Value {
    json!({
        "type": "object",
        "properties": {
            "summary": { "type": "string", "description": "A short title, e.g. \"Triage findings\"." },
            "detail": { "type": "string", "description": "One to three plain sentences." }
        },
        "required": ["summary", "detail"]
    })
}

pub fn outcome_schema() -> Value {
    json!({
        "type": "object",
        "properties": {
            "success": { "type": "boolean" },
            "err": { "type": "string", "description": "Why it failed (required when success is false)." }
        },
        "required": ["success"]
    })
}

/// Route the run one stage on, as the coordinator.
pub fn transit_blueprint(args: &Value, session: &str) -> Value {
    let root = crate::api::project_root();
    let run_id = match role(&root, session) {
        Role::Coordinator(id) => id,
        _ => return crate::mcp::err("error: only the run's coordinating worker transitions stages"),
    };
    crate::mcp::wrap(transit(&root, run_id, args).map_err(|e| format!("error: {e}")))
}

/// Message the run's coordinator, as a stage worker.
pub fn notify_supervisor(args: &Value, session: &str) -> Value {
    crate::mcp::wrap(notify(&crate::api::project_root(), session, args).map_err(|e| format!("error: {e}")))
}

/// Record this session's outcome, as a stage worker or the coordinator.
pub fn stage_outcome(args: &Value, session: &str) -> Value {
    crate::mcp::wrap(record_outcome(&crate::api::project_root(), session, args).map_err(|e| format!("error: {e}")))
}

pub fn tools() -> Vec<crate::mcp::Tool> {
    vec![
        crate::mcp::Tool { name: TOOL_TRANSIT, description: TRANSIT_DESC, schema: transit_schema, run: transit_blueprint },
        crate::mcp::Tool { name: TOOL_NOTIFY, description: NOTIFY_DESC, schema: notify_schema, run: notify_supervisor },
        crate::mcp::Tool { name: TOOL_OUTCOME, description: OUTCOME_DESC, schema: outcome_schema, run: stage_outcome },
    ]
}

pub fn register(agent: &mut agl::agent::Agent, gate: &angela::chat_tools::Gate) {
    let root = crate::api::project_root();
    let session = gate.session.clone();
    match role(&root, &session) {
        Role::Coordinator(_) => {
            crate::ask::register(agent, gate);
            let s = session.clone();
            let _ = angela::chat_tools::deferred_tool(
                agent,
                TOOL_TRANSIT,
                TRANSIT_DESC,
                &transit_schema(),
                gate,
                Box::new(move |args: &Value| crate::mcp::as_result(&transit_blueprint(args, &s))),
            );
            register_outcome(agent, gate, &session);
        }
        Role::Task => {
            let s = session.clone();
            let stop = gate.stop.clone();
            let _ = angela::chat_tools::gate_tool(
                agent,
                TOOL_NOTIFY,
                NOTIFY_DESC,
                &notify_schema(),
                gate,
                Box::new(move |args: &Value| {
                    if stop.stopped() {
                        return Err("stopped".into());
                    }
                    crate::mcp::as_result(&notify_supervisor(args, &s))
                }),
            );
            register_outcome(agent, gate, &session);
        }
        Role::None => {}
    }
}

fn register_outcome(agent: &mut agl::agent::Agent, gate: &angela::chat_tools::Gate, session: &str) {
    let s = session.to_string();
    let _ = angela::chat_tools::deferred_tool(
        agent,
        TOOL_OUTCOME,
        OUTCOME_DESC,
        &outcome_schema(),
        gate,
        Box::new(move |args: &Value| crate::mcp::as_result(&stage_outcome(args, &s))),
    );
}

pub fn fsm(root: &Path, session: &str, status: &str, approvals_pending: bool) -> &'static str {
    if approvals_pending || crate::ask::pending_for(root, session).is_some() {
        return "blocked";
    }
    if status == "running" {
        return "running";
    }
    match outcome(root, session).map(|(s, _)| s) {
        Some(s) if s == "success" => "success",
        Some(_) => "fail",
        None if status == "error" => "fail",
        None => "idle",
    }
}
