use std::collections::BTreeMap;
use std::path::Path;

use serde_json::{json, Map, Value};

use super::defs::{self, Factory, Tree};
use super::plan;
use crate::err::ApiError;

pub struct Request {
    pub prompt: String,
    pub title: String,
    pub params: Map<String, Value>,
    pub stage: String,
    pub source: String,
    pub created_by: String,
    pub payload: Value,
    pub requester: String,
    pub note: String,
}

impl Request {
    pub fn from_body(body: &Value, source: &str, actor: Option<&str>) -> Request {
        let s = |k: &str| body.get(k).and_then(Value::as_str).unwrap_or_default().trim().to_string();
        Request {
            prompt: s("prompt"),
            title: s("title"),
            params: body.get("params").and_then(Value::as_object).cloned().unwrap_or_default(),
            stage: s("stage"),
            source: source.to_string(),
            created_by: actor.map(str::to_string).filter(|a| !a.is_empty()).unwrap_or_else(|| s("createdBy")),
            payload: body.get("payload").cloned().unwrap_or(Value::Null),
            requester: s("requester"),
            note: s("note"),
        }
    }
}

pub fn job_name(f: &Factory) -> String {
    format!("factory:{}/{}", f.team, f.slug)
}

fn anchor_job(c: &rusqlite::Connection, f: &Factory) -> Result<i64, ApiError> {
    let name = job_name(f);
    if let Some(job) = crate::jobs::store::job_by_name(c, &name) {
        return Ok(job["id"].as_i64().unwrap_or(0));
    }
    let now = crate::db::now_iso();
    c.execute(
        "INSERT INTO jobs (name, description, basedir, env, definition, source_kind, source_path, source_sha, enabled, created_at, updated_at)
         VALUES (?1, ?2, '', '{}', '{}', 'path', ?3, '', 0, ?4, ?4)",
        rusqlite::params![name, format!("Runs of the {} factory blueprint", f.slug), f.dir.join("factory.yaml").to_string_lossy(), now],
    )
    .map_err(|e| ApiError::internal(e.to_string()))?;
    Ok(c.last_insert_rowid())
}

fn scalar_text(v: &Value) -> String {
    match v {
        Value::String(s) => s.clone(),
        Value::Null => String::new(),
        other => other.to_string(),
    }
}

pub fn resolve_params(doc: &Value, given: &Map<String, Value>) -> Result<BTreeMap<String, String>, ApiError> {
    let declared = doc.pointer("/x-chat/params").and_then(Value::as_object).cloned().unwrap_or_default();
    let mut out = BTreeMap::new();
    let mut problems = Vec::new();
    for key in given.keys() {
        if !declared.contains_key(key) {
            problems.push(json!({ "path": format!("params.{key}"), "message": "not a declared parameter (factory.yaml x-chat.params)" }));
        }
    }
    for (name, spec) in &declared {
        let value = given
            .get(name)
            .map(scalar_text)
            .filter(|v| !v.is_empty())
            .or_else(|| spec.get("default").map(scalar_text));
        match value {
            Some(v) => {
                if let Some(choices) = spec.get("choices").and_then(Value::as_array) {
                    if !choices.iter().any(|c| scalar_text(c) == v) {
                        problems.push(json!({ "path": format!("params.{name}"), "message": format!("'{v}' is not one of the declared choices") }));
                    }
                }
                out.insert(name.clone(), v);
            }
            None if spec.get("required").and_then(Value::as_bool).unwrap_or(false) => {
                problems.push(json!({ "path": format!("params.{name}"), "message": "is required" }));
            }
            None => {}
        }
    }
    if !problems.is_empty() {
        return Err(ApiError::validation("run parameters do not validate").detail(json!({ "problems": problems })));
    }
    Ok(out)
}

pub fn dispatch(root: &Path, f: &Factory, req: &Request) -> Result<Value, ApiError> {
    let tree = defs::committed(&f.dir);
    let doc = tree.factory();
    let bp = plan::blueprint(&doc).ok_or_else(|| ApiError::validation(format!("factory '{}' has no blueprint to run", f.slug)))?;
    if !req.stage.is_empty() && bp.path_to(&req.stage).is_none() {
        return Err(ApiError::validation(format!("stage '{}' is not in the blueprint", req.stage)));
    }
    let params = resolve_params(&doc, &req.params)?;
    let mut env: BTreeMap<String, String> = doc
        .pointer("/x-chat/env")
        .and_then(Value::as_object)
        .map(|m| m.iter().map(|(k, v)| (k.clone(), scalar_text(v))).collect())
        .unwrap_or_default();
    env.extend(params.clone());
    let title = if !req.title.is_empty() {
        req.title.clone()
    } else if !req.prompt.is_empty() {
        let first = req.prompt.lines().next().unwrap_or_default();
        first.chars().take(80).collect()
    } else {
        format!("{} run", doc.get("name").and_then(Value::as_str).unwrap_or(&f.slug))
    };
    env.insert("RUN_REQUEST".into(), req.prompt.clone());
    let coordinated = doc.pointer("/x-chat/routing").and_then(Value::as_str) != Some("deterministic");
    env.insert("RUN_ROUTING".into(), if coordinated { "coordinator" } else { "deterministic" }.into());
    if !req.requester.is_empty() {
        env.insert("RUN_REQUESTER".into(), req.requester.clone());
    }
    if !req.note.is_empty() {
        env.insert("RUN_REQUEST_NOTE".into(), req.note.clone());
    }
    env.insert("RUN_TITLE".into(), title.clone());
    if !req.stage.is_empty() {
        env.insert("START_STAGE".into(), req.stage.clone());
    }
    let source = match req.source.as_str() {
        "manual" | "webhook" | "cron" | "agent" | "trigger" => req.source.clone(),
        _ => "manual".to_string(),
    };
    let payload = json!({ "params": params, "request": req.prompt, "stage": req.stage, "event": req.payload });
    let created = crate::db::with(root, |c| -> Result<Value, ApiError> {
        let job_id = anchor_job(c, f)?;
        let name = job_name(f);
        let number = crate::jobs::store::next_run_number(c, job_id);
        let queue = crate::jobs::store::insert_queue_item(c, job_id, &source, &payload.to_string()).map_err(ApiError::internal)?;
        let env_text = serde_json::to_string(&env).unwrap_or_else(|_| "{}".into());
        let run_id = crate::jobs::store::insert_run(c, job_id, &name, number, queue, &source, &env_text, None, None)
            .map_err(ApiError::internal)?;
        crate::jobs::store::set_run_factory(c, run_id, &f.id, &tree.sha, &req.created_by, &title).map_err(ApiError::internal)?;
        crate::jobs::store::set_run_state(c, run_id, "queued", None, false, false).map_err(ApiError::internal)?;
        Ok(json!({ "runId": run_id, "number": number, "factory": f.slug, "title": title, "definitionSha": tree.sha, "params": params }))
    })??;
    let run_id = created["runId"].as_i64().unwrap_or(0);
    let mut created = created;
    match open_run_session(root, f, run_id, &title, req, &params, coordinated) {
        Some(session) => {
            created["sessionId"] = json!(session);
            let _ = crate::db::with(root, |c| {
                crate::jobs::store::set_run_state(c, run_id, "queued", None, false, false)
            });
        }
        None => {
            let _ = crate::db::with(root, |c| {
                crate::jobs::store::set_run_state(
                    c,
                    run_id,
                    "failure",
                    Some("no harness session could be created"),
                    false,
                    true,
                )
            });
        }
    }
    crate::events::bump_jobs();
    Ok(created)
}

/// Create the run's session in the harness, which then owns it; the run uses
/// the id its MCP tool hands back.
fn remote_session(title: &str, from: &str, project: Option<&str>) -> Option<String> {
    match crate::harness::create_session(title, from, project, None) {
        Ok(id) => Some(id),
        Err(e) => {
            eprintln!("factory: harness did not create a session: {e}");
            None
        }
    }
}

/// Upsert this factory's worker defs into the harness so the session's
/// participants exist as harness agents (shown on its Agents page).
fn upsert_agents(f: &Factory) {
    let workers = super::workers::list(f);
    for w in workers["workers"].as_array().into_iter().flatten() {
        let name = w.get("name").and_then(Value::as_str).unwrap_or_default();
        if name.is_empty() {
            continue;
        }
        let model = w.get("model").and_then(Value::as_str).unwrap_or_default();
        let soul = w.get("prompt").and_then(Value::as_str).unwrap_or_default();
        // Appropriate tools for a factory worker: the factory's own loop tools
        let mut tool_acl = json!({
            "factory__transit_blueprint": "always",
            "factory__notify_supervisor": "always",
            "factory__stage_outcome": "always",
        });
        if w.get("workerRole").and_then(Value::as_str) == Some("foreman") {
            tool_acl["chat__ask"] = json!("always");
        }
        if let (Some(extra), Some(obj)) = (w.get("toolAcl").and_then(Value::as_object), tool_acl.as_object_mut()) {
            for (k, v) in extra {
                obj.insert(k.clone(), v.clone());
            }
        }
        if w.get("workerRole").and_then(Value::as_str) != Some("foreman") {
            if let Some(obj) = tool_acl.as_object_mut() {
                obj.remove("chat__ask");
            }
        }
        let isolation = w.get("isolation").and_then(Value::as_str).unwrap_or_default();
        let containerfile = w.get("containerFile").and_then(Value::as_str).unwrap_or_default();
        if let Err(e) = crate::harness::upsert_agent(name, model, soul, &tool_acl, isolation, containerfile) {
            eprintln!("factory: harness upsert agent {name}: {e}");
        }
    }
}

/// Upsert this factory's team in the harness, with the acting user as a
/// member, so the run's session is visible to them there. Returns the team name
/// the harness now knows it by.
fn upsert_team(root: &Path, f: &Factory, member: &str) -> String {
    let name = crate::db::with(root, |c| {
        super::store::team_by_slug(c, &f.team)
            .and_then(|t| t["name"].as_str().map(str::to_string))
    })
    .ok()
    .flatten()
    .unwrap_or_else(|| f.team.clone());
    if let Err(e) = crate::harness::team_upsert(&name, member) {
        eprintln!("factory: harness upsert team {name}: {e}");
    }
    name
}

/// Upsert the activity the run's sessions group under in harness: a factory's
/// slug is its activity label there. A harness without the tool yet logs and
/// carries on; the run does not depend on the grouping existing.
fn upsert_activity(team: &str, slug: &str) {
    if let Err(e) = crate::harness::activity_upsert(team, slug) {
        eprintln!("factory: harness upsert activity {team}/{slug}: {e}");
    }
}

fn open_run_session(root: &Path, f: &Factory, run_id: i64, title: &str, req: &Request, _params: &BTreeMap<String, String>, _coordinated: bool) -> Option<String> {
    let from = if !req.requester.is_empty() {
        req.requester.clone()
    } else if req.created_by.is_empty() || req.created_by.starts_with("automation:") {
        req.source.clone()
    } else {
        req.created_by.clone()
    };
    if crate::harness::endpoint().is_none() {
        eprintln!("factory: no harness configured — set CHAT (or HARNESS_MCP) to the chat server's base URL; a run cannot open a session without it");
        return None;
    }
    upsert_agents(f);
    let team = upsert_team(root, f, &from);
    upsert_activity(&team, &f.slug);
    let project = super::defs::committed(&f.dir)
        .factory()
        .get("harnessProject")
        .and_then(Value::as_str)
        .map(str::to_string);
    let session = remote_session(title, &from, project.as_deref())?;
    crate::db::with(root, |c| {
        let _ = super::store::attach_session(c, &f.id, &f.team_id, &session);
        let _ = crate::jobs::store::set_run_session(c, run_id, &session);
    })
    .ok()?;
    Some(session)
}

pub fn request_from(run: &Value) -> String {
    let by = run["createdBy"].as_str().unwrap_or_default();
    if by.is_empty() || by.starts_with("automation:") {
        run["triggerSource"].as_str().unwrap_or("manual").to_string()
    } else {
        by.to_string()
    }
}

pub fn stage_mark(path: &str) -> String {
    format!("{{{{stage:{path}}}}}")
}

pub const SEND_MARK: &str = "{{icon:paper-plane-tilt}}";

pub fn narrate(root: &Path, run_id: i64, from: &str, text: &str) {
    let session = crate::db::with(root, |c| {
        crate::jobs::store::run_by_id(c, run_id).and_then(|r| r["sessionId"].as_str().map(str::to_string))
    })
    .ok()
    .flatten();
    let Some(session) = session else { return };
    post(&session, "assistant", from, text);
}

pub fn refresh(session: &str) {
    let store = &crate::api::angela(0).state.store;
    let baseline = crate::api::chat_messages(store, session);
    let turn = crate::events::begin_turn(session, baseline, String::new());
    crate::events::turn_row(turn, &json!({ "type": "done", "ok": true, "sessionId": session }));
    crate::events::bump_sessions();
}

pub fn post_tool(session: &str, from: &str, name: &str, text: &str) {
    let store = &crate::api::angela(0).state.store;
    let baseline = crate::api::chat_messages(store, session);
    let Ok(event) = store.append_event(
        session,
        angela::session_store::NewEvent::new("tool_result", json!({ "name": name, "text": text, "ok": true, "from": from })),
    ) else {
        return;
    };
    let turn = crate::events::begin_turn(session, baseline, String::new());
    crate::events::turn_row(
        turn,
        &json!({ "type": "card", "card": { "kind": "tool_result", "name": name, "text": text, "ok": true, "eventId": event.event_id, "handle": from, "visible": true } }),
    );
    crate::events::turn_row(turn, &json!({ "type": "done", "ok": true, "sessionId": session }));
}

pub fn post(session: &str, role: &str, from: &str, text: &str) {
    let store = &crate::api::angela(0).state.store;
    let baseline = crate::api::chat_messages(store, session);
    let Ok(event) = store.append_event(
        session,
        angela::session_store::NewEvent::new("context_window", json!({ "role": role, "content": text, "from": from })),
    ) else {
        return;
    };
    let turn = crate::events::begin_turn(session, baseline, String::new());
    crate::events::turn_row(
        turn,
        &json!({ "type": "card", "card": { "kind": if role == "user" { "user" } else { "assistant" }, "id": event.event_id, "eventId": event.event_id, "text": text, "from": from, "visible": true } }),
    );
    crate::events::turn_row(turn, &json!({ "type": "done", "ok": true, "sessionId": session }));
}

pub fn qualified(f: &Factory, worker: &str) -> String {
    format!("{}.{}.{}", f.team, f.slug, worker)
}

fn list_of(v: Option<&Value>) -> Vec<String> {
    v.and_then(Value::as_array)
        .map(|a| a.iter().filter_map(Value::as_str).map(str::to_string).collect())
        .unwrap_or_default()
}

pub fn worker_def(tree: &Tree, qualified_name: &str, worker: &str) -> Option<angela::agent_loader::AgentDef> {
    let (_, text) = plan::worker_file(tree, worker)?;
    let (front, body) = defs::split_frontmatter(text);
    let doc = tree.factory();
    let defaults = doc.get("workerDefaults").or_else(|| doc.get("agentDefaults")).cloned().unwrap_or(Value::Null);
    let model_of = |v: &Value| -> Option<String> {
        v.get("model")
            .and_then(Value::as_str)
            .or_else(|| v.pointer("/harness/model").and_then(Value::as_str))
            .map(str::to_string)
            .filter(|m| !m.is_empty() && m != "auto" && m != "default")
    };
    let mut def = angela::agent_loader::default_agent();
    def.name = qualified_name.to_string();
    def.description = front.get("description").and_then(Value::as_str).unwrap_or_default().to_string();
    def.model = model_of(&front).or_else(|| model_of(&defaults)).unwrap_or_default();
    def.soul = body;
    def.goals = String::new();
    def.mcp = list_of(plan::chat_ext(&front, "mcp"));
    def.tools_enabled = Some(list_of(plan::chat_ext(&front, "tools")));
    def.allowlist = list_of(plan::chat_ext(&front, "allowlist")).join(",");
    def.accent_color = front.get("accentColor").and_then(Value::as_str).map(str::to_string);
    def.icon = front.get("icon").and_then(Value::as_str).map(str::to_string);
    def.id = None;
    def.file = None;
    Some(def)
}

pub fn install_agent_resolver() {
    angela::agent_store::set_external_agents(|name| {
        let mut parts = name.splitn(3, '.');
        let (team, slug, worker) = (parts.next()?, parts.next()?, parts.next()?);
        let root = crate::api::project_root();
        let f = defs::resolve(&root, team, slug).ok()?;
        let tree = defs::committed(&f.dir);
        worker_def(&tree, name, worker)
    });
}

pub fn last_reply(root: &Path, session: &str) -> String {
    crate::db::with(root, |c| {
        c.query_row(
            "SELECT content FROM nodes WHERE conversation_id = ?1 AND role = 'assistant' AND COALESCE(content, '') <> '' ORDER BY seq DESC LIMIT 1",
            [session],
            |r| r.get::<_, String>(0),
        )
        .unwrap_or_default()
    })
    .unwrap_or_default()
}

pub fn instruction(prompt: &str, stage: &plan::Stage, env: &BTreeMap<String, String>, params: &[String], earlier: &[(String, String)]) -> String {
    let mut out = prompt.trim().to_string();
    out.push_str("\n\n## This run\n");
    let request = env.get("RUN_REQUEST").cloned().unwrap_or_default();
    if !request.is_empty() {
        out.push_str(&format!("Request: {request}\n"));
    } else if let Some(t) = env.get("RUN_TITLE") {
        out.push_str(&format!("Run: {t}\n"));
    }
    let shown: Vec<String> = params
        .iter()
        .filter_map(|k| env.get(k).map(|v| format!("- {k} = {v}")))
        .collect();
    if !shown.is_empty() {
        out.push_str("Parameters:\n");
        out.push_str(&shown.join("\n"));
        out.push('\n');
    }
    for (key, label) in [("inputs", "Inputs"), ("outputs", "Produce")] {
        if let Some(text) = stage.raw.get(key) {
            let t = match text {
                Value::String(s) => s.clone(),
                other => other.to_string(),
            };
            out.push_str(&format!("{label}: {t}\n"));
        }
    }
    if !earlier.is_empty() {
        out.push_str("\n## Earlier stages\n");
        for (name, text) in earlier.iter().rev().take(6).rev() {
            let clipped: String = text.chars().take(600).collect();
            out.push_str(&format!("- {name}: {}\n", clipped.trim()));
        }
    }
    out
}

fn excerpt(lines: &[String]) -> String {
    let text = lines.join("\n");
    let text = text.trim();
    if text.chars().count() <= 400 {
        text.to_string()
    } else {
        format!("{}…", text.chars().take(400).collect::<String>())
    }
}

pub fn backfill_sessions(root: &Path) {
    let pending: Vec<(i64, String, String, String, Value)> = crate::db::with(root, |c| {
        c.prepare(
            "SELECT id, COALESCE(factory_id, ''), COALESCE(title, job_name), state, env FROM runs
             WHERE factory_id IS NOT NULL AND (session_id IS NULL OR session_id = '') ORDER BY id",
        )
        .and_then(|mut st| {
            st.query_map([], |r| {
                Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, crate::db::parse_json(&r.get::<_, String>(4)?)))
            })
            .map(|it| it.flatten().collect())
        })
        .unwrap_or_default()
    })
    .unwrap_or_default();
    for (run_id, factory_id, title, state, env) in pending {
        if let Err(e) = backfill_one(root, run_id, &factory_id, &title, &state, &env) {
            eprintln!("run {run_id}: no run session: {e}");
        }
    }
}

fn backfill_one(root: &Path, run_id: i64, factory_id: &str, title: &str, state: &str, env: &Value) -> Result<(), String> {
    let f = defs::by_id(root, factory_id).ok_or("factory not found")?;
    let coordinator = defs::committed(&f.dir)
        .factory()
        .pointer("/blueprint/worker")
        .and_then(Value::as_str)
        .unwrap_or("coordinator")
        .to_string();
    let journal: Vec<(String, String, String, Value, String)> = crate::db::with(root, |c| {
        c.prepare("SELECT COALESCE(stage_name, ''), kind, message, data, created_at FROM journal_entries WHERE run_id = ?1 ORDER BY id")
            .and_then(|mut st| {
                st.query_map([run_id], |r| {
                    Ok((r.get(0)?, r.get(1)?, r.get(2)?, crate::db::parse_json(&r.get::<_, String>(3)?), r.get(4)?))
                })
                .map(|it| it.flatten().collect())
            })
            .unwrap_or_default()
    })?;
    let store = &crate::api::angela(0).state.store;
    let created = store
        .create(angela::session_store::NewSession { title: Some(title.to_string()), ..Default::default() })
        .map_err(|e| e.to_string())?;
    let session = created.get("id").and_then(Value::as_str).ok_or("no session id")?.to_string();
    let say = |role: &str, from: &str, text: &str, at: &str| {
        let mut ev = angela::session_store::NewEvent::new("context_window", json!({ "role": role, "content": text, "from": from }));
        if !at.is_empty() {
            ev.ts = Some(at.to_string());
        }
        let _ = store.append_event(&session, ev);
    };
    let request = env.get("RUN_REQUEST").and_then(Value::as_str).filter(|s| !s.trim().is_empty()).unwrap_or(title);
    let first_at = journal.first().map(|j| j.4.clone()).unwrap_or_default();
    say("user", "operator", request, &first_at);
    let mut buffer: Vec<String> = Vec::new();
    let mut worker_session: Option<String> = None;
    let mut last_output = String::new();
    for (stage, kind, message, data, at) in &journal {
        match kind.as_str() {
            "stage_start" => {
                buffer.clear();
                worker_session = None;
            }
            "note" if stage.is_empty() && message.starts_with("transition ") => {
                say("assistant", &coordinator, &format!("{SEND_MARK} {}", message.trim_start_matches("transition ")), at);
            }
            "note" | "error" => buffer.push(message.clone()),
            "llm" => {
                if let Some(s) = data.get("session").and_then(Value::as_str) {
                    worker_session = Some(s.to_string());
                    buffer.clear();
                }
                buffer.push(message.clone());
            }
            "qa" => {
                if let Some(answer) = data.get("answer").and_then(Value::as_str) {
                    say("user", data.get("responder").and_then(Value::as_str).unwrap_or("operator"), answer, at);
                } else {
                    say("assistant", &coordinator, &format!("⏸ **Waiting on you** — {message}"), at);
                }
            }
            "stage_end" if !data.get("scope").and_then(Value::as_bool).unwrap_or(false) && !stage.is_empty() => {
                let st = data.get("state").and_then(Value::as_str).unwrap_or("success");
                let glyph = match st { "success" => "✓", "aborted" => "■", _ => "✗" };
                let visit = data.get("visit").and_then(Value::as_i64).map(|v| format!(" · visit {v}")).unwrap_or_default();
                let mut note = match &worker_session {
                    Some(sid) => format!("Launched worker for {} **{stage}** — [open its session](/runs/{sid})", stage_mark(stage)),
                    None => format!("{} **{stage}**", stage_mark(stage)),
                };
                note.push_str(&format!("\n\n{glyph} {st}{visit}"));
                let ex = excerpt(&buffer);
                if !ex.is_empty() {
                    note.push_str(&format!("\n\n```\n{ex}\n```"));
                    last_output = ex;
                }
                say("assistant", &coordinator, &note, at);
                buffer.clear();
            }
            _ => {}
        }
    }
    let end_at = journal.last().map(|j| j.4.clone()).unwrap_or_default();
    let verdict = match state {
        "success" => format!("Run **complete**.{}", if last_output.is_empty() { String::new() } else { format!("\n\n{last_output}") }),
        "failure" => "Run **failed**.".to_string(),
        "aborted" => "Run stopped.".to_string(),
        other => format!("Run is **{other}**."),
    };
    say("assistant", &coordinator, &verdict, &end_at);
    crate::db::with(root, |c| {
        let _ = super::store::attach_session(c, &f.id, &f.team_id, &session);
        crate::jobs::store::set_run_session(c, run_id, &session)
    })??;
    Ok(())
}

pub fn stop_for_session(root: &Path, session: &str) {
    let run = crate::db::with(root, |c| {
        c.query_row("SELECT id, state FROM runs WHERE session_id = ?1", [session], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?)))
            .ok()
    })
    .ok()
    .flatten();
    if let Some((id, state)) = run {
        if crate::jobs::store::active_run_states().contains(&state.as_str()) {
            let _ = crate::jobs::orchestrator::stop(root, id, true);
        }
    }
}

/// Delete a run's record (stages and journal go with it via FK cascade).
/// An active run is stopped first so the orchestrator stops writing to a row
/// that is about to disappear. Scoped to the factory: a run id from another
/// factory is a 404, not a delete.
pub fn delete(root: &Path, team: &str, slug: &str, body: &Value) -> Result<Value, ApiError> {
    let run_id = body
        .get("runId")
        .or_else(|| body.get("id"))
        .and_then(Value::as_i64)
        .unwrap_or(0);
    if run_id <= 0 {
        return Err(ApiError::validation("run-delete needs a runId"));
    }
    let state: String = crate::db::with(root, |c| {
        let factory_id = super::store::factory_id(c, team, slug)
            .ok_or_else(|| ApiError::not_found("factory_not_found", format!("factory '{slug}' not found")))?;
        c.query_row(
            "SELECT state FROM runs WHERE id = ?1 AND factory_id = ?2",
            rusqlite::params![run_id, factory_id],
            |r| r.get::<_, String>(0),
        )
        .map_err(|_| ApiError::not_found("run_not_found", format!("run {run_id} not found")))
    })??;
    if crate::jobs::store::active_run_states().contains(&state.as_str()) {
        let _ = crate::jobs::orchestrator::stop(root, run_id, true);
    }
    crate::db::with(root, |c| {
        let factory_id = super::store::factory_id(c, team, slug)
            .ok_or_else(|| ApiError::not_found("factory_not_found", format!("factory '{slug}' not found")))?;
        let n = c
            .execute(
                "DELETE FROM runs WHERE id = ?1 AND factory_id = ?2",
                rusqlite::params![run_id, factory_id],
            )
            .map_err(|e| ApiError::internal(e.to_string()))?;
        if n == 0 {
            return Err(ApiError::not_found("run_not_found", format!("run {run_id} not found")));
        }
        Ok(json!({ "deleted": run_id }))
    })?
}

pub fn prune_orphans(root: &Path) {
    // When a harness is configured, sessions live in harness, not the local
    // conversation table — pruning on local absence would delete every
    // remote-sessioned run.
    if crate::harness::endpoint().is_some() {
        return;
    }
    let _ = crate::db::with(root, |c| {
        let _ = c.execute(
            "DELETE FROM runs WHERE session_id IS NOT NULL AND session_id <> ''
               AND NOT EXISTS (SELECT 1 FROM conversation cv WHERE cv.id = runs.session_id)",
            [],
        );
        let _ = c.execute(
            "DELETE FROM session_factory WHERE NOT EXISTS (SELECT 1 FROM conversation cv WHERE cv.id = session_factory.session_id)",
            [],
        );
    });
}
