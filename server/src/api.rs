use std::sync::Arc;

use angela::http::{Request as ARequest, ResponseSink};
use angela::serve::{AppState, Server as AngelaServer};
use rustex1_devserver::{Request, State, Stream};
use serde_json::Value;

pub fn project_root() -> std::path::PathBuf {
    match std::env::var("ANGELA_ROOT") {
        Ok(v) if !v.trim().is_empty() => std::path::PathBuf::from(v.trim()),
        _ => std::env::current_dir().unwrap_or_else(|_| ".".into()),
    }
}

pub(crate) fn angela(port: u16) -> &'static AngelaServer {
    use std::sync::OnceLock;
    static SERVER: OnceLock<AngelaServer> = OnceLock::new();
    SERVER.get_or_init(|| {
        let root = project_root();
        let mut state = AppState::new(&root, port).expect("angela state");
        state.prompt_sender = Some(Arc::new(|session: &str, content: String, agent: String, model: String| {
            crate::automations::submit_prompt(session, content, agent, model);
        }));
        state.seat_sender = Some(Arc::new(|_session: &str| {
            crate::events::bump_sessions();
        }));
        state.queue_sender = Some(Arc::new(|| {
            crate::events::bump_queues();
        }));
        let gate: angela::serve::McpGate = Arc::new(|session: &str, mcp: &mut Vec<String>| {
            let root = project_root();
            let scope = crate::db::with(&root, |c| {
                c.query_row(
                    "SELECT team, activity FROM conversation WHERE id = ?1",
                    [session],
                    |r| Ok((r.get::<_, Option<String>>(0)?, r.get::<_, Option<String>>(1)?)),
                )
                .ok()
            })
            .ok()
            .flatten();
            if let Some((Some(team), Some(activity))) = scope {
                if crate::scope::is_set(&team, &activity) {
                    let enabled = crate::mcps_yaml::enabled_for(&root, &team, &activity);
                    // Builtin sandbox server is not a configurable mcp.json entry;
                    // keep it so sandbox isolation keeps working.
                    mcp.retain(|n| n == "sandbox" || enabled.iter().any(|e| e == n));
                }
            }
        });
        angela::serve::MCP_GATE.get_or_init(|| gate.clone());
        state.mcp_gate = Some(gate);
        angela::sandbox::set_backend(Box::new(crate::sbox::SboxBackend {
            root: root.clone(),
        }));
        let root_check = root.clone();
        let root_delete = root.clone();
        angela::session_props::set_check(Arc::new(move |meta, def| {
            crate::hostgit::session_properties_ready(&root_check, meta, def)
        }));
        angela::session_props::set_on_deleted(Arc::new(move |sid| {
            crate::hostgit::reap_session_worktree(&root_delete, sid);
            crate::artifacts::cleanup_for_session(&root_delete, sid);
        }));
        eprintln!(
            "angela embedded · conversations in {}",
            angela::db::data_dir(&root).join("conversations.db").display()
        );
        AngelaServer::new(Arc::new(state))
    })
}

pub fn chat_messages(store: &angela::conv_store::ConvStore, id: &str) -> Vec<Value> {
    let mut messages = angela::serve::reconstruct_messages(store, id);
    let path = store.path(id);
    let order: std::collections::HashMap<_, _> = path.iter().enumerate().map(|(i, node)| (node.id.as_str(), i)).collect();
    for (index, node) in path.iter().enumerate() {
        if node.kind != "chat_status" { continue; }
        let Some(text) = node.payload.get("text").and_then(Value::as_str) else { continue; };
        let row = serde_json::json!({"id": node.id, "eventId": node.id, "kind": "system", "text": text, "ts": node.ts, "commandNotice": true, "visible": node.visible});
        let position = messages.iter().position(|row| row.get("eventId").and_then(Value::as_str).and_then(|id| order.get(id)).is_some_and(|next| *next > index)).unwrap_or(messages.len());
        messages.insert(position, row);
    }
    for message in &mut messages { crate::assistant_text::normalize_assistant_messages(message); }
    messages
}

struct DevSink<'s, 'a> {
    out: &'s mut Stream<'a>,
    streaming: bool,
    ended: bool,
    chat: bool,
    session_id: String,
    prompt: String,
    baseline: Vec<Value>,
    turn_id: Option<u64>,
    client: String,
    disconnected: bool,
    port: u16,
    assistant_filter: crate::assistant_text::StreamFilter,
    claim_owner: Option<i64>,
    claim_scope: Option<(String, String)>,
    viewer: Option<i64>,
}

/// Stamp a freshly-created session with its team->activity scope.
fn scopes_get(
    map: &std::collections::HashMap<String, (String, String)>,
    id: &str,
) -> Option<(String, String)> {
    map.get(id).cloned()
}

fn stamp_session_scope(sid: &str, team: &str, activity: &str) {
    let root = crate::api::project_root();
    let _ = crate::db::with(&root, |c| {
        c.execute(
            "UPDATE conversation SET team = ?1, activity = ?2 WHERE id = ?3",
            rusqlite::params![team, activity, sid],
        )
    });
}

impl DevSink<'_, '_> {
    fn publish_row(&mut self, value: &Value) {
        if self.chat {
            if let Some(id) = self.turn_id { crate::events::turn_row(id, value); }
        }
        if let (Some(owner), Some(sid)) = (
            self.claim_owner,
            value.get("sessionId").and_then(Value::as_str),
        ) {
            if value.get("type").and_then(Value::as_str) == Some("session") && !sid.is_empty() {
                let _ = angela(self.port)
                    .state
                    .store
                    .identity()
                    .ensure_resource("session", sid, owner);
                self.claim_owner = None;
            }
        }
        if !self.disconnected {
            let mut line = serde_json::to_vec(value).unwrap_or_else(|_| b"{}".to_vec());
            line.push(b'\n');
            self.disconnected = self.out.chunk(&line).is_err();
        }
    }
}

impl<'s, 'a> ResponseSink for DevSink<'s, 'a> {
    fn json(&mut self, status: u16, body: &Value) {
        let mut body = body.clone();
        let new_sid = body
            .get("session")
            .and_then(|s| s.get("id"))
            .and_then(Value::as_str)
            .or_else(|| body.get("id").and_then(Value::as_str));
        if let Some(sid) = new_sid.filter(|s| !s.is_empty()) {
            if let Some(owner) = self.claim_owner {
                let _ = angela(self.port)
                    .state
                    .store
                    .identity()
                    .ensure_resource("session", sid, owner);
                self.claim_owner = None;
            }
            if let Some((team, activity)) = self.claim_scope.take() {
                stamp_session_scope(sid, &team, &activity);
            }
        }
        if body.get("messages").and_then(Value::as_array).is_some() {
            if let Some(id) = body.pointer("/session/id").and_then(Value::as_str).map(str::to_owned) {
                let store = &angela(self.port).state.store;
                body["messages"] = Value::Array(chat_messages(store, &id));
                let compacted = store.with(|conn| conn.query_row(
                    "SELECT EXISTS(SELECT 1 FROM memory_view, json_each(memory_view.parts) AS part
                      WHERE conversation_id = ?1 AND json_extract(part.value, '$[0]') > 0)",
                    [&id], |row| row.get::<_, bool>(0),
                ));
                if let Ok(compacted) = compacted { body["compacted"] = Value::Bool(compacted); }
            }
        }
        if let Some(uid) = self.viewer {
            if let Some(rows) = body.get_mut("agents").and_then(Value::as_array_mut) {
                let names: Vec<String> = rows
                    .iter()
                    .filter_map(|a| a.get("name").and_then(Value::as_str).map(str::to_string))
                    .collect();
                let keep: std::collections::HashSet<String> = angela(self.port)
                    .state
                    .store
                    .identity()
                    .readable(uid, "agent", &names)
                    .into_iter()
                    .collect();
                rows.retain(|a| {
                    a.get("name")
                        .and_then(Value::as_str)
                        .is_some_and(|n| keep.contains(n))
                });
            }
        }
        crate::assistant_text::normalize_assistant_messages(&mut body);
        let _ = self.out.json(status, &body);
        self.ended = true;
    }

    fn begin_ndjson(&mut self) {
        let _ = self.out.start(
            200,
            &[
                ("content-type", "application/x-ndjson"),
                ("cache-control", "no-cache"),
            ],
        );
        self.streaming = true;
        if self.chat && !self.session_id.is_empty() {
            self.turn_id = Some(crate::events::begin_client_turn(&self.client, &self.session_id, std::mem::take(&mut self.baseline), self.prompt.clone()));
        }
    }

    fn row(&mut self, value: &Value) -> bool {
        if self.chat {
            if self.turn_id.is_none() && value.get("type").and_then(Value::as_str) == Some("session") {
                if let Some(id) = value.get("sessionId").and_then(Value::as_str) {
                    self.session_id = id.to_string();
                    let baseline = chat_messages(&angela(self.port).state.store, id);
                    self.turn_id = Some(crate::events::begin_client_turn(&self.client, id, baseline, self.prompt.clone()));
                }
            }
        }
        let rows = if self.chat { self.assistant_filter.process(value) } else { vec![value.clone()] };
        for row in rows { self.publish_row(&row); }
        self.chat || !self.disconnected
    }

    fn end(&mut self) {
        if self.ended {
            return;
        }
        self.ended = true;
        for row in self.assistant_filter.finish() { self.publish_row(&row); }
        if let Some(id) = self.turn_id { crate::events::end_turn(id); }
        if !self.disconnected { let _ = self.out.finish(); }
        if self.turn_id.is_some() { crate::events::bump_sessions(); }
    }
}

pub fn queues_topic(port: u16) -> Value {
    serde_json::json!({ "queues": angela::queue::snapshot_all(&angela(port).state.store) })
}

pub fn models() -> Value {
    // When AIGW_URL is set, the aigw catalog is the single source of models
    // (fresh fetch, stale cache on failure). Only when aigw is configured but
    // unreachable *and* nothing is cached do we fall back to the legacy list,
    // so the picker degrades instead of emptying.
    let mut body = if crate::aigw::url().is_some() {
        if let Some(v) = crate::aigw::catalog_or_stale() {
            v
        } else {
            legacy_models()
        }
    } else {
        legacy_models()
    };
    let specs = crate::aigw::specializations();
    if specs.as_object().map(|o| !o.is_empty()).unwrap_or(false) {
        body["specializations"] = specs;
    }
    body
}

fn legacy_models() -> Value {
    let raw = agl::config::read_user_default_model().unwrap_or_default();
    let default = match raw.split_once(':') {
        Some((p, m)) => format!("{}:{m}", agl::agent::normalize_gateway_provider(p)),
        None => raw,
    };
    let mut models = agl::agent::list_models();
    if !default.is_empty() && !models.contains(&default) { models.push(default.clone()); }
    serde_json::json!({"default_model": default, "models": models})
}

pub(crate) fn sessions(port: u16) -> Value {
    let mut data = angela(port).sessions_list_for_test();
    let path = angela::db::data_dir(&project_root()).join("conversations.db");
    if let Ok(conn) = rusqlite::Connection::open_with_flags(path, rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY) {
        add_latest_events(&mut data, &conn);
        add_token_counts(&mut data, &conn);
        add_seat_participants(&mut data, port);
        add_session_scopes(&mut data, &conn);
    }
    data
}


fn add_session_scopes(data: &mut Value, db: &rusqlite::Connection) {
    let Some(rows) = data.get_mut("sessions").and_then(Value::as_array_mut) else { return; };
    let Ok(mut query) = db.prepare_cached(
        "SELECT COALESCE(team, ''), COALESCE(activity, '') FROM conversation WHERE id = ?1"
    ) else { return; };
    for row in rows {
        let Some(id) = row.get("id").and_then(Value::as_str).map(str::to_string) else { continue; };
        if let Ok((team, activity)) = query.query_row([&id], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?))) {
            if let Some(obj) = row.as_object_mut() {
                obj.insert("team".into(), Value::String(team));
                obj.insert("activity".into(), Value::String(activity));
            }
        }
    }
}

fn add_seat_participants(data: &mut Value, port: u16) {
    let Some(rows) = data.get_mut("sessions").and_then(Value::as_array_mut) else { return; };
    let server = angela(port);
    let store = &server.state.store;
    let agents = store.agents();
    for row in rows {
        let Some(id) = row.get("id").and_then(Value::as_str).map(str::to_string) else { continue; };
        let list: Vec<Value> = store
            .participants(&id)
            .iter()
            .filter(|p| p.active)
            .map(|p| {
                let def = p.agent_name.as_deref().and_then(|n| agents.get(n));
                let full = p.to_json_with(def.as_ref());
                serde_json::json!({
                    "id": full["id"],
                    "handle": full["handle"],
                    "kind": full["kind"],
                    "agentName": full["agentName"],
                    "icon": full["icon"],
                    "accentColor": full["accentColor"],
                    "active": full["active"],
                })
            })
            .collect();
        if let Some(row) = row.as_object_mut() {
            row.insert("seats".into(), Value::from(list.len() as i64));
            row.insert("seatList".into(), Value::from(list));
        }
    }
}

fn add_latest_events(data: &mut Value, db: &rusqlite::Connection) {
    let Some(rows) = data.get_mut("sessions").and_then(Value::as_array_mut) else { return; };
    let Ok(mut query) = db.prepare_cached(
        "SELECT ts FROM nodes WHERE conversation_id = ?1 ORDER BY seq DESC LIMIT 1"
    ) else { return; };
    for row in rows {
        let Some(id) = row.get("id").and_then(Value::as_str) else { continue; };
        let time: Option<String> = rusqlite::OptionalExtension::optional(query.query_row([id], |r| r.get(0))).ok().flatten();
        if let (Some(time), Some(row)) = (time, row.as_object_mut()) {
            row.insert("lastEventAt".into(), Value::String(time));
        }
    }
}

fn add_token_counts(data: &mut Value, db: &rusqlite::Connection) {
    let Some(rows) = data.get_mut("sessions").and_then(Value::as_array_mut) else { return; };
    let Ok(mut query) = db.prepare_cached(
        "SELECT gen_total_tokens FROM nodes WHERE conversation_id = ?1 \
         AND kind = 'gen_info' AND gen_total_tokens IS NOT NULL \
         ORDER BY seq DESC LIMIT 1"
    ) else { return; };
    for row in rows {
        let Some(id) = row.get("id").and_then(Value::as_str) else { continue; };
        let total: Option<i64> = rusqlite::OptionalExtension::optional(query.query_row([id], |r| r.get(0))).ok().flatten();
        if let (Some(total), Some(row)) = (total, row.as_object_mut()) {
            row.insert("totalTokens".into(), Value::from(total));
        }
    }
}


pub fn apply_sandbox_scopes(
    root: &std::path::Path,
    rows: &mut Value,
    q_team: &str,
    q_activity: &str,
) {
    let Some(list) = rows.as_array_mut() else { return; };
    // Sandboxes belong to the scope of the session that owns them.
    let scopes: std::collections::HashMap<String, (String, String)> = crate::db::with(root, |c| {
        let mut map = std::collections::HashMap::new();
        if let Ok(mut st) = c.prepare("SELECT id, team, activity FROM conversation WHERE team IS NOT NULL AND activity IS NOT NULL") {
            if let Ok(it) = st.query_map([], |r| {
                Ok((
                    r.get::<_, String>(0)?,
                    r.get::<_, Option<String>>(1)?,
                    r.get::<_, Option<String>>(2)?,
                ))
            }) {
                for (id, t, a) in it.flatten() {
                    if let (Some(t), Some(a)) = (t, a) {
                        map.insert(id, (t, a));
                    }
                }
            }
        }
        map
    }).unwrap_or_default();
    // Job/cycle stage sandboxes are created outside a chat session, so
    // they have no session scope; derive their scope from the run's job.
    let run_scopes: std::collections::HashMap<String, (String, String)> = crate::db::with(root, |c| {
        let mut map = std::collections::HashMap::new();
        if let Ok(mut st) = c.prepare(
            "SELECT rs.sandbox_id, j.team, j.activity FROM run_stages rs \
             JOIN runs r ON r.id = rs.run_id JOIN jobs j ON j.id = r.job_id \
             WHERE rs.sandbox_id IS NOT NULL AND rs.sandbox_id != ''",
        ) {
            if let Ok(it) = st.query_map([], |r| {
                Ok((
                    r.get::<_, String>(0)?,
                    r.get::<_, String>(1)?,
                    r.get::<_, String>(2)?,
                ))
            }) {
                for (cid, t, a) in it.flatten() {
                    map.insert(cid, (t, a));
                }
            }
        }
        map
    }).unwrap_or_default();
    for row in list.iter_mut() {
        let sid = row.get("session").and_then(Value::as_str).unwrap_or("").to_string();
        let cid = row.get("id").and_then(Value::as_str).unwrap_or("").to_string();
        let sc = scopes_get(&scopes, &sid).or_else(|| run_scopes.get(&cid).cloned());
        if let Some(obj) = row.as_object_mut() {
            obj.insert("team".into(), serde_json::json!(sc.as_ref().map(|s| s.0.clone())));
            obj.insert("activity".into(), serde_json::json!(sc.as_ref().map(|s| s.1.clone())));
        }
    }
    if crate::scope::is_set(q_team, q_activity) {
        list.retain(|r| {
            r.get("team").and_then(Value::as_str) == Some(q_team)
                && r.get("activity").and_then(Value::as_str) == Some(q_activity)
        });
    }
}

pub fn attach_sandbox_scopes(root: &std::path::Path, rows: &mut Value) {
    apply_sandbox_scopes(root, rows, "", "");
}

pub fn jobs_topic(_port: u16) -> Value {
    let root = project_root();
    let mut jobs = crate::db::with(&root, |c| crate::jobs::store::list_jobs(c)).unwrap_or_default();
    for job in &mut jobs {
        let id = job.get("id").and_then(Value::as_i64).unwrap_or(0);
        let (enabled, next_run_at, last_run_at) =
            crate::db::with(&root, |c| crate::jobs::store::job_flags(c, id)).unwrap_or((true, 0, 0));
        let display = format!(
            "{}:{}",
            job.get("basedir").and_then(Value::as_str).unwrap_or_default(),
            job.get("name").and_then(Value::as_str).unwrap_or_default()
        );
        if let Some(obj) = job.as_object_mut() {
            obj.insert("enabled".into(), serde_json::json!(enabled));
            obj.insert("nextRunAt".into(), serde_json::json!(next_run_at));
            obj.insert("lastRunAt".into(), serde_json::json!(last_run_at));
            obj.insert("display".into(), serde_json::json!(display));
        }
    }
    let runs: Vec<Value> = crate::db::with(&root, |c| crate::jobs::store::list_runs(c, None, "all", 20))
        .unwrap_or_default()
        .into_iter()
        .map(crate::jobs::with_label)
        .collect();
    let queue = crate::jobs::queue::queue_view(&root).unwrap_or(serde_json::json!({}));
    serde_json::json!({ "jobs": jobs, "runs": runs, "queue": queue })
}

pub fn inbox_topic(_port: u16) -> Value {
    serde_json::json!({ "folders": [], "items": [] })
}

pub fn prs_topic(_port: u16) -> Value {
    let root = project_root();
    crate::db::with(&root, |c| {
        serde_json::json!({
            "repos": crate::vcs::store::list_repos(c),
            "worktrees": crate::vcs::store::list_worktrees(c),
            "prs": crate::vcs::store::list_all_prs(c, "all", 100),
        })
    })
    .unwrap_or(serde_json::json!({}))
}

fn delete_empty_session(db: &rusqlite::Connection, id: &str) -> rusqlite::Result<bool> {
    db.execute_batch("PRAGMA foreign_keys = ON")?;
    Ok(db.execute(
        "DELETE FROM conversation WHERE id = ?1 AND NOT EXISTS \
         (SELECT 1 FROM nodes WHERE conversation_id = ?1 AND NOT \
          (kind = 'session' AND COALESCE(json_extract(payload, '$.kind'), '') = 'created'))", [id]
    )? == 1)
}

fn actor_id(req: &Request) -> i64 {
    crate::auth::current_user(req).map(|u| u.id).unwrap_or(1)
}

fn admin_of(u: &angela::identity::User) -> bool {
    crate::teams::is_admin(&crate::api::project_root(), &u.name)
}

fn is_admin(req: &Request) -> bool {
    crate::auth::current_user(req).map(|u| admin_of(&u)).unwrap_or(true)
}

pub(crate) fn session_open_to(uid: Option<i64>, sid: &str, privilege: &str) -> bool {
    let Some(uid) = uid else {
        return true;
    };
    let server = angela(0);
    let ident = server.state.store.identity();
    if ident.user_by_id(uid).map(|u| admin_of(&u)).unwrap_or(false) {
        return true;
    }
    if ident.can(uid, "session", sid, privilege) {
        return true;
    }
    ident
        .user_by_id(uid)
        .map(|u| server.state.store.sessions_seating(&u.name).iter().any(|s| s == sid))
        .unwrap_or(false)
}

pub(crate) fn visible_session_ids(uid: Option<i64>, names: &[String]) -> Vec<String> {
    let Some(uid) = uid else {
        return names.to_vec();
    };
    let server = angela(0);
    let ident = server.state.store.identity();
    if ident.user_by_id(uid).map(|u| admin_of(&u)).unwrap_or(false) {
        return names.to_vec();
    }
    let allowed: std::collections::HashSet<String> =
        ident.readable(uid, "session", names).into_iter().collect();
    let seated: std::collections::HashSet<String> = ident
        .user_by_id(uid)
        .map(|u| server.state.store.sessions_seating(&u.name).into_iter().collect())
        .unwrap_or_default();
    names
        .iter()
        .filter(|n| allowed.contains(*n) || seated.contains(*n))
        .cloned()
        .collect()
}

fn sandbox_visible_with(
    ident: &angela::identity::Identity<'_>,
    viewer: Option<i64>,
    agent: &str,
) -> bool {
    let Some(uid) = viewer else {
        return true;
    };
    if ident.user_by_id(uid).map(|u| admin_of(&u)).unwrap_or(false) {
        return true;
    }
    !agent.is_empty() && ident.can(uid, "agent", agent, "edit")
}

pub(crate) fn sandbox_visible(viewer: Option<i64>, agent: &str) -> bool {
    let ident = angela(0).state.store.identity();
    sandbox_visible_with(&ident, viewer, agent)
}

fn visible_sandboxes(viewer: Option<i64>, rows: Value) -> Value {
    let ident = angela(0).state.store.identity();
    let Value::Array(list) = rows else {
        return rows;
    };
    Value::Array(
        list.into_iter()
            .filter(|r| {
                sandbox_visible_with(&ident, viewer, r.get("agent").and_then(Value::as_str).unwrap_or_default())
            })
            .collect(),
    )
}


fn project_scope_map(root: &std::path::Path) -> std::collections::HashMap<String, (String, String)> {
    crate::db::with(root, |c| {
        let mut map = std::collections::HashMap::new();
        if let Ok(mut st) = c.prepare("SELECT name, COALESCE(team, ''), COALESCE(activity, '') FROM projects") {
            if let Ok(rows) = st.query_map([], |r| {
                Ok((
                    r.get::<_, String>(0)?,
                    r.get::<_, String>(1)?,
                    r.get::<_, String>(2)?,
                ))
            }) {
                for (name, team, activity) in rows.flatten() {
                    map.insert(name, (team, activity));
                }
            }
        }
        map
    })
    .unwrap_or_default()
}

fn filter_projects_to_scope(root: &std::path::Path, body: &mut Value, team: &str, activity: &str) {
    if !crate::scope::is_set(team, activity) {
        return;
    }
    let scopes = project_scope_map(root);
    if let Some(rows) = body.get_mut("projects").and_then(Value::as_array_mut) {
        rows.retain(|row| {
            let name = row.get("name").and_then(Value::as_str).unwrap_or("");
            scopes
                .get(name)
                .is_some_and(|(t, a)| t == team && a == activity)
        });
    }
}


fn filter_projects_on_disk(root: &std::path::Path, body: &mut Value) {
    let names: std::collections::HashSet<String> = crate::projects_disk::load(root)
        .into_iter()
        .map(|p| p.name)
        .collect();
    if let Some(rows) = body.get_mut("projects").and_then(Value::as_array_mut) {
        rows.retain(|row| {
            row.get("name")
                .and_then(Value::as_str)
                .is_some_and(|n| names.contains(n))
        });
    }
}

fn set_project_scope(root: &std::path::Path, name: &str, team: &str, activity: &str) -> Result<(), String> {
    if name.is_empty() || !crate::scope::is_set(team, activity) {
        return Ok(());
    }
    let now = crate::db::now_iso();
    crate::db::with(root, |c| {
        let n = c
            .execute(
                "UPDATE projects SET team = ?2, activity = ?3 WHERE name = ?1",
                rusqlite::params![name, team, activity],
            )
            .map_err(|e| e.to_string())?;
        if n == 0 {
            c.execute(
                "INSERT INTO projects (name, created_at, settings, team, activity) VALUES (?1, ?2, '{}', ?3, ?4)",
                rusqlite::params![name, now, team, activity],
            )
            .map_err(|e| e.to_string())?;
        }
        Ok::<(), String>(())
    })?
}

pub(crate) fn session_scope(root: &std::path::Path, sid: &str) -> Option<(String, String)> {
    crate::db::with(root, |c| {
        c.query_row(
            "SELECT COALESCE(team, ''), COALESCE(activity, '') FROM conversation WHERE id = ?1",
            [sid],
            |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)),
        )
        .ok()
    })
    .ok()
    .flatten()
    .filter(|(t, a)| crate::scope::is_set(t, a))
}

fn visible_projects(req: &Request, store: &angela::conv_store::ConvStore) -> Value {
    let mut body = store.projects_detail();
    if let Some(user) = crate::auth::current_user(req) {
        if !admin_of(&user) {
            let all = store.list_meta();
            let names: Vec<String> = all.iter().filter_map(|v| v.get("id").and_then(Value::as_str).map(str::to_string)).collect();
            let visible: std::collections::HashSet<String> = visible_session_ids(Some(user.id), &names).into_iter().collect();
            let projects: Vec<String> = all.iter().filter(|v| v.get("id").and_then(Value::as_str).is_some_and(|id| visible.contains(id)))
                .filter_map(|v| v.get("project").and_then(Value::as_str).map(str::to_string)).collect();
            if let Some(rows) = body.get_mut("projects").and_then(Value::as_array_mut) {
                rows.retain(|row| {
                    let name = row.get("name").and_then(Value::as_str).unwrap_or("");
                    projects.iter().any(|p| p == name || p.strip_prefix(name).is_some_and(|rest| rest.starts_with('/')))
                });
                for row in rows {
                    let name = row.get("name").and_then(Value::as_str).unwrap_or("");
                    row["count"] = serde_json::json!(projects.iter().filter(|p| p.as_str() == name).count());
                }
            }
        }
    }
    body
}

fn actor_may(req: &Request, cap: &str) -> bool {
    match crate::auth::current_user(req) {
        Some(u) => angela(0).state.store.identity().has_capability(u.id, cap),
        None => true,
    }
}

fn required_capability(req: &Request) -> Option<&'static str> {
    if req.method == "GET" || req.method == "HEAD" {
        return None;
    }
    let p = req.path.as_str();
    if p == "/api/projects/settings" {
        return Some("project.create");
    }
    if p == "/api/session/new" {
        return Some("session.create");
    }
    if p == "/api/agents" || p.starts_with("/api/agents/")
        || p == "/api/workers" || p.starts_with("/api/workers/")
    {
        return Some("agent.create");
    }
    if p.starts_with("/api/automations/") {
        return Some("automation.create");
    }
    if p.starts_with("/api/crons/") || p.starts_with("/api/webhooks/") {
        return Some("automation.create");
    }
    if p.starts_with("/api/sessions/") && p.ends_with("/participants/ops") {
        return Some("session.invite");
    }
    if p.starts_with("/api/vcs/") {
        let action = p.trim_start_matches("/api/vcs/").trim_matches('/');
        return match action {
            "repo-add" | "repo-update" | "repo-remove" => Some("repo.manage"),
            "pr-create" | "pr-attach" | "pr-detach" => Some("pr.create"),
            "pr-review" => Some("pr.review"),
            "pr-merge" | "pr-cleanup" | "pr-delete" => Some("pr.merge"),
            _ => None,
        };
    }
    if p.starts_with("/api/jobs/") {
        let action = p.trim_start_matches("/api/jobs/").trim_matches('/');
        return match action {
            "job-register" | "job-delete" | "job-enable" => Some("job.manage"),
            "run-enqueue" | "run-answer" | "run-stop" => Some("job.trigger"),
            _ => None,
        };
    }
    if p == "/api/mcp/disconnect" || p == "/api/mcp/reconnect" {
        return Some("mcp.manage");
    }
    None
}

fn percent_decode(s: &str) -> String {
    let bytes = s.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            if let Ok(b) = u8::from_str_radix(&s[i + 1..i + 3], 16) {
                out.push(b);
                i += 3;
                continue;
            }
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn query_str(req: &Request, key: &str) -> String {
    let prefix = format!("{key}=");
    for pair in req.query.split('&') {
        if let Some(v) = pair.strip_prefix(&prefix) {
            return percent_decode(v);
        }
    }
    String::new()
}

fn query_int(req: &Request, key: &str) -> Option<i64> {
    query_str(req, key).parse().ok()
}

fn acl_rows(
    ident: &angela::identity::Identity<'_>,
    kind: &str,
    name: &str,
) -> (Vec<Value>, Option<i64>) {
    let (owner, rows) = ident.grants_on(kind, name);
    (rows, owner)
}

fn validate_workspace_root(raw: &str) -> Result<std::path::PathBuf, String> {
    let t = raw.trim();
    if t.is_empty() {
        return Err("workspace root must not be empty".into());
    }
    if !t.starts_with('/') {
        return Err(format!("workspace root must be absolute: {t}"));
    }
    if t.contains(':') || t.contains(',') {
        return Err(
            "workspace root cannot contain ':' or ',' — a mount spec is delimited by both".into(),
        );
    }
    let p = std::path::PathBuf::from(t);
    if !p.is_dir() {
        return Err(format!("workspace root is not a directory: {t}"));
    }
    Ok(p)
}

#[derive(Default)]
struct CaptureSink {
    status: u16,
    body: Value,
}

impl ResponseSink for CaptureSink {
    fn json(&mut self, status: u16, body: &Value) {
        self.status = status;
        self.body = body.clone();
    }
    fn begin_ndjson(&mut self) {}
    fn row(&mut self, _value: &Value) -> bool { false }
    fn end(&mut self) {}
}

fn agent_request(req: &Request, body: Vec<u8>) -> ARequest {
    ARequest {
        method: req.method.clone(),
        path: req.path.clone(),
        query: req.query.clone(),
        headers: req
            .headers
            .iter()
            .map(|(k, v)| (k.to_ascii_lowercase(), v.clone()))
            .collect(),
        body,
    }
}

fn agent_kind_route(path: &str) -> Option<(&'static str, Option<String>)> {
    for (base, kind) in [("/api/agents", crate::agents_files::KIND_AGENT), ("/api/workers", crate::agents_files::KIND_WORKER)] {
        if path == base {
            return Some((kind, None));
        }
        if let Some(tail) = path.strip_prefix(base).and_then(|t| t.strip_prefix('/')) {
            if !tail.is_empty() && !tail.contains('/') {
                return Some((kind, Some(percent_decode(tail))));
            }
        }
    }
    None
}

fn shape_agent_body(body: &mut Value, catalog: &crate::toolfns::Catalog) {
    if let Some(agent) = body.get_mut("agent") {
        crate::tool_acl::shape_agent(agent, catalog);
    }
    if let Some(agents) = body.get_mut("agents").and_then(Value::as_array_mut) {
        for agent in agents {
            crate::tool_acl::shape_agent(agent, catalog);
        }
    }
}

fn is_session_prefix(raw: &str) -> bool {
    let raw = raw.trim();
    raw.len() >= 4 && raw.len() < 32 && raw.chars().all(|c| c.is_ascii_hexdigit())
}

fn resolve_session_ref(root: &std::path::Path, raw: &str) -> String {
    let raw = raw.trim();
    if raw.is_empty() {
        return String::new();
    }
    let aliased = crate::db::with(root, |c| {
        c.query_row("SELECT new_id FROM session_id_alias WHERE old_id = ?1", [raw], |r| r.get::<_, String>(0))
            .ok()
    })
    .ok()
    .flatten();
    if let Some(new_id) = aliased {
        return new_id;
    }
    if !is_session_prefix(raw) {
        return raw.to_string();
    }
    crate::db::with(root, |c| {
        if c.query_row("SELECT 1 FROM conversation WHERE id = ?1", [raw], |_| Ok(())).is_ok() {
            return raw.to_string();
        }
        let pat = format!("{raw}%");
        let ids: Vec<String> = c
            .prepare("SELECT id FROM conversation WHERE id LIKE ?1 LIMIT 2")
            .and_then(|mut st| {
                st.query_map([&pat], |r| r.get::<_, String>(0))
                    .map(|it| it.flatten().collect())
            })
            .unwrap_or_default();
        if ids.len() == 1 {
            ids[0].clone()
        } else {
            raw.to_string()
        }
    })
    .unwrap_or_else(|_| raw.to_string())
}

fn normalize_request_sessions(req: &Request) -> Request {
    let root = project_root();
    let mut out = req.clone();
    if let Some(rest) = out.path.strip_prefix("/api/sessions/") {
        let (id, tail) = match rest.split_once('/') {
            Some((id, tail)) => (id, Some(tail)),
            None => (rest, None),
        };
        let full = resolve_session_ref(&root, id);
        if full != id {
            out.path = match tail {
                Some(tail) => format!("/api/sessions/{full}/{tail}"),
                None => format!("/api/sessions/{full}"),
            };
        }
    }
    if !out.query.is_empty() {
        let run = out.path.starts_with("/api/factory/blueprint");
        let pairs: Vec<String> = out
            .query
            .split('&')
            .map(|pair| {
                let Some((key, value)) = pair.split_once('=') else {
                    return pair.to_string();
                };
                if key != "session" && key != "sessionId" && !(run && key == "run") {
                    return pair.to_string();
                }
                let full = resolve_session_ref(&root, value);
                if full == value {
                    pair.to_string()
                } else {
                    format!("{key}={full}")
                }
            })
            .collect();
        out.query = pairs.join("&");
    }
    let json_body = out.path == "/api/chat"
        || out.path.starts_with("/api/factory/")
        || out.path.starts_with("/api/session/")
        || out.path.starts_with("/api/sessions/");
    if json_body && !out.body.is_empty() {
        if let Ok(mut value) = serde_json::from_slice::<Value>(&out.body) {
            let mut changed = false;
            if let Some(obj) = value.as_object_mut() {
                let mut keys = vec!["sessionId", "session"];
                if out.path == "/api/session/delete-if-empty" {
                    keys.push("id");
                }
                for key in keys {
                    if let Some(raw) = obj.get(key).and_then(Value::as_str) {
                        let full = resolve_session_ref(&root, raw);
                        if full != raw {
                            obj.insert(key.to_string(), Value::String(full));
                            changed = true;
                        }
                    }
                }
            }
            if changed {
                if let Ok(bytes) = serde_json::to_vec(&value) {
                    out.body = bytes;
                }
            }
        }
    }
    out
}

pub fn handle_api(state: &Arc<State>, req: &Request, out: &mut Stream<'_>) {
    let req = &normalize_request_sessions(req);
    let mut pre_processed_body: Option<Vec<u8>> = None;
    if req.path == "/api/icons" && req.method == "GET" {
        let _ = out.json(200, &serde_json::json!({ "icons": crate::icons::names() }));
        return;
    }
    if req.path == "/api/pats" && req.method == "GET" {
        let Some(u) = crate::auth::current_user(req) else {
            let _ = out.json(401, &serde_json::json!({"ok": false, "error": "login required"}));
            return;
        };
        let root = project_root();
        match crate::pats::list(&root, u.id) {
            Ok(pats) => {
                let _ = out.json(200, &serde_json::json!({"ok": true, "pats": pats}));
            }
            Err(e) => {
                let _ = out.json(400, &serde_json::json!({"ok": false, "error": e}));
            }
        }
        return;
    }
    if req.path == "/api/pats" && req.method == "POST" {
        let Some(u) = crate::auth::current_user(req) else {
            let _ = out.json(401, &serde_json::json!({"ok": false, "error": "login required"}));
            return;
        };
        let body: Value = serde_json::from_slice(&req.body).unwrap_or(Value::Null);
        let alias = body.get("alias").and_then(Value::as_str).unwrap_or("");
        let weeks = body.get("weeks").and_then(Value::as_i64).unwrap_or(0);
        let root = project_root();
        match crate::pats::create(&root, u.id, alias, weeks) {
            Ok((token, pat)) => {
                let _ = out.json(200, &serde_json::json!({"ok": true, "token": token, "pat": pat}));
            }
            Err(e) => {
                let _ = out.json(400, &serde_json::json!({"ok": false, "error": e}));
            }
        }
        return;
    }
    if req.path == "/api/pats/revoke" && req.method == "POST" {
        let Some(u) = crate::auth::current_user(req) else {
            let _ = out.json(401, &serde_json::json!({"ok": false, "error": "login required"}));
            return;
        };
        let body: Value = serde_json::from_slice(&req.body).unwrap_or(Value::Null);
        let id = body.get("id").and_then(Value::as_i64).unwrap_or(0);
        let root = project_root();
        match crate::pats::revoke(&root, u.id, id) {
            Ok(()) => {
                let _ = out.json(200, &serde_json::json!({"ok": true}));
            }
            Err(e) => {
                let _ = out.json(400, &serde_json::json!({"ok": false, "error": e}));
            }
        }
        return;
    }
    if req.path == "/api/me" && req.method == "GET" {
        let ident = angela(state.config.port).state.store.identity();
        let body = match crate::auth::current_session(req) {
            Some((u, dev)) => {
                let real = crate::auth::real_actor(&ident, &u, &dev);
                let caps: Vec<String> = if admin_of(&u) {
                    angela::identity::CAPABILITIES.iter().map(|s| s.to_string()).collect()
                } else {
                    ident.capabilities(u.id)
                };
                serde_json::json!({
                    "user": { "id": u.id, "name": u.name, "displayName": u.display_name,
                              "admin": admin_of(&u), "disabled": u.disabled },
                    "capabilities": caps,
                    "masquerade": crate::auth::is_masked(&u, &dev),
                    "realName": real.name,
                    "shields": if crate::auth::instance().shields_down() { "down" } else { "up" },
                    // CHAT_SHIELDS set at boot means shields-down is intentional
                    // and permanent; the app stops the pulse animation then.
                    "shields_static": std::env::var_os("CHAT_SHIELDS").is_some(),
                })
            }
            None => serde_json::json!({ "user": null }),
        };
        let _ = out.json(200, &body);
        return;
    }
    if req.path == "/api/admin/audit" && req.method == "GET" {
        if !is_admin(req) {
            let _ = out.json(403, &serde_json::json!({"ok": false, "error": "admin only"}));
            return;
        }
        let n = query_int(req, "n").filter(|n| *n > 0).unwrap_or(100).min(1000) as usize;
        let entries = angela(state.config.port).state.store.identity().audit_tail(n);
        let _ = out.json(200, &serde_json::json!({"ok": true, "audit": entries}));
        return;
    }
    if req.path == "/api/admin/perimeter" && req.method == "GET" {
        if !is_admin(req) {
            let _ = out.json(403, &serde_json::json!({"ok": false, "error": "admin only"}));
            return;
        }
        let p = crate::auth::instance();
        let _ = out.json(200, &serde_json::json!({
            "ok": true,
            "shields": if p.shields_down() { "down" } else { "up" },
            "bans": p.bans(),
            "kernelFirewall": p.firewall_ok(),
        }));
        return;
    }
    if req.path == "/api/admin/shields" && req.method == "POST" {
        if !is_admin(req) {
            let _ = out.json(403, &serde_json::json!({"ok": false, "error": "admin only"}));
            return;
        }
        let body: Value = serde_json::from_slice(&req.body).unwrap_or(Value::Null);
        let down = body.get("down").and_then(Value::as_bool).unwrap_or(false);
        crate::auth::instance().set_shields_down(down);
        crate::events::publish_shields();
        let _ = out.json(200, &serde_json::json!({
            "ok": true,
            "shields": if down { "down" } else { "up" },
        }));
        return;
    }
    if req.path == "/api/admin/bans" {
        if !is_admin(req) {
            let _ = out.json(403, &serde_json::json!({"ok": false, "error": "admin only"}));
            return;
        }
        let p = crate::auth::instance();
        if req.method == "GET" {
            let _ = out.json(200, &serde_json::json!({"ok": true, "bans": p.bans()}));
        } else {
            let body: Value = serde_json::from_slice(&req.body).unwrap_or(Value::Null);
            let ip = body.get("ip").and_then(Value::as_str).unwrap_or("").trim().to_string();
            let action = body.get("action").and_then(Value::as_str).unwrap_or("unban");
            if ip.is_empty() || ip.parse::<std::net::IpAddr>().is_err() {
                let _ = out.json(400, &serde_json::json!({"ok": false, "error": "a valid IP address is required"}));
                return;
            }
            match action {
                "ban" => p.ban(&ip),
                _ => p.unban(&ip),
            }
            let _ = out.json(200, &serde_json::json!({"ok": true, "bans": p.bans()}));
        }
        return;
    }
    if req.path == "/api/users" && req.method == "GET" {
        let ident = angela(state.config.port).state.store.identity();
        let admin_view = is_admin(req);
        let me = actor_id(req);
        let users: Vec<Value> = ident
            .list_users()
            .into_iter()
            .map(|u| {
                let mut row = serde_json::json!({
                    "id": u.id, "name": u.name, "displayName": u.display_name,
                    "handle": angela::conv_store::handle_from(&u.name).to_ascii_lowercase(),
                    "admin": admin_of(&u), "disabled": u.disabled,
                });
                if admin_view || u.id == me {
                    row["capabilities"] = serde_json::json!(ident.capabilities(u.id));
                }
                row
            })
            .collect();
        let _ = out.json(200, &serde_json::json!({"ok": true, "users": users}));
        return;
    }
    if req.path == "/api/users/capabilities" && req.method == "POST" {
        if !is_admin(req) {
            let _ = out.json(403, &serde_json::json!({"ok": false, "error": "admin only"}));
            return;
        }
        let body: Value = serde_json::from_slice(&req.body).unwrap_or(Value::Null);
        let ident = angela(state.config.port).state.store.identity();
        let user_id = body.get("userId").and_then(Value::as_i64).unwrap_or(0);
        let cap = body.get("capability").and_then(Value::as_str).unwrap_or("");
        let grant = body.get("grant").and_then(Value::as_bool).unwrap_or(true);
        let r = if grant {
            ident.grant_capability(user_id, cap).map(|_| true)
        } else {
            ident.revoke_capability(user_id, cap);
            Ok(true)
        };
        let _ = out.json(
            if r.is_ok() { 200 } else { 400 },
            &serde_json::json!({"ok": r.is_ok(), "error": r.err().unwrap_or_default()}),
        );
        return;
    }
    if req.path == "/api/users/allowlist" && req.method == "POST" {
        if !is_admin(req) {
            let _ = out.json(403, &serde_json::json!({"ok": false, "error": "admin only"}));
            return;
        }
        let body: Value = serde_json::from_slice(&req.body).unwrap_or(Value::Null);
        let ident = angela(state.config.port).state.store.identity();
        let user_id = body.get("userId").and_then(Value::as_i64).unwrap_or(0);
        let kind = body.get("kind").and_then(Value::as_str).unwrap_or("");
        let patterns: Vec<String> = body
            .get("patterns")
            .and_then(Value::as_array)
            .map(|a| {
                a.iter()
                    .filter_map(|x| x.as_str().map(str::to_string))
                    .collect()
            })
            .unwrap_or_default();
        let r = ident.set_allowlist(user_id, kind, &patterns);
        let _ = out.json(
            if r.is_ok() { 200 } else { 400 },
            &serde_json::json!({"ok": r.is_ok(), "error": r.err().unwrap_or_default()}),
        );
        return;
    }
    if req.path == "/api/devices" && req.method == "GET" {
        let ident = angela(state.config.port).state.store.identity();
        let target = if is_admin(req) {
            query_int(req, "userId").or_else(|| crate::auth::current_user(req).map(|u| u.id))
        } else {
            crate::auth::current_user(req).map(|u| u.id)
        };
        let devices: Vec<Value> = target
            .map(|uid| {
                ident
                    .list_devices(uid)
                    .into_iter()
                    .filter(|d| {
                        !d.fingerprint.starts_with("masquerade:by:") && d.ip != "masquerade"
                    })
                    .map(|d| serde_json::json!({
                        "id": d.id, "fingerprint": d.fingerprint,
                        "userAgent": d.user_agent, "ip": d.ip, "createdAt": d.created_at,
                        "lastSeenAt": d.last_seen_at, "revoked": d.revoked,
                    }))
                    .collect()
            })
            .unwrap_or_default();
        let _ = out.json(200, &serde_json::json!({"ok": true, "devices": devices}));
        return;
    }
    if req.path == "/api/devices/revoke" && req.method == "POST" {
        let body: Value = serde_json::from_slice(&req.body).unwrap_or(Value::Null);
        let ident = angela(state.config.port).state.store.identity();
        let device_id = body.get("deviceId").and_then(Value::as_i64).unwrap_or(0);
        let scope = if is_admin(req) { 0 } else {
            crate::auth::current_user(req).map(|u| u.id).unwrap_or(-1)
        };
        let r = ident.revoke_device(scope, device_id);
        let _ = out.json(
            if r.is_ok() { 200 } else { 400 },
            &serde_json::json!({"ok": r.is_ok(), "error": r.err().unwrap_or_default()}),
        );
        return;
    }
    if req.path == "/api/acl" && req.method == "GET" {
        let ident = angela(state.config.port).state.store.identity();
        let (kind, name) = (query_str(req, "kind"), query_str(req, "name"));
        let actor_id = actor_id(req);
        if !ident.can(actor_id, &kind, &name, "grant") && !ident.can(actor_id, &kind, &name, "read") {
            let _ = out.json(403, &serde_json::json!({"ok": false, "error": "no such resource"}));
            return;
        }
        let (grants, owner) = acl_rows(&ident, &kind, &name);
        let _ = out.json(200, &serde_json::json!({
            "ok": true, "kind": kind, "name": name, "ownerId": owner, "grants": grants,
        }));
        return;
    }
    if req.path == "/api/acl/grant" && req.method == "POST" {
        let body: Value = serde_json::from_slice(&req.body).unwrap_or(Value::Null);
        let ident = angela(state.config.port).state.store.identity();
        let s = |k: &str| body.get(k).and_then(Value::as_str).unwrap_or("").to_string();
        let grantee = body.get("grantee").and_then(Value::as_i64).unwrap_or(0);
        let grantee = if grantee > 0 {
            grantee
        } else {
            ident.user_by_name(&s("grantee")).map(|u| u.id).unwrap_or(0)
        };
        let with_grant = body.get("withGrant").and_then(Value::as_bool).unwrap_or(false);
        if ident.resource(&s("kind"), &s("name")).is_none() && actor_id(req) == 1 {
            let _ = ident.ensure_resource(&s("kind"), &s("name"), 1);
        }
        let r = ident.grant(grantee, &s("kind"), &s("name"), &s("privilege"), actor_id(req), with_grant);
        if r.is_ok() && s("kind") == "session" && matches!(s("privilege").as_str(), "read" | "post" | "seat") {
            let name = s("grantee");
            let handle = name.to_lowercase().replace(' ', "-");
            let _ = angela(state.config.port).state.store.add_participant(
                &s("name"),
                "user",
                &handle,
                Some(&name),
                None,
                None,
                "",
                None,
                None,
            );
        }
        let _ = out.json(
            if r.is_ok() { 200 } else { 403 },
            &serde_json::json!({"ok": r.is_ok(), "error": r.err().unwrap_or_default()}),
        );
        return;
    }
    if req.path == "/api/acl/revoke" && req.method == "POST" {
        let body: Value = serde_json::from_slice(&req.body).unwrap_or(Value::Null);
        let ident = angela(state.config.port).state.store.identity();
        let s = |k: &str| body.get(k).and_then(Value::as_str).unwrap_or("").to_string();
        let grantee = body.get("grantee").and_then(Value::as_i64).unwrap_or(0);
        let grantee = if grantee > 0 {
            grantee
        } else {
            ident.user_by_name(&s("grantee")).map(|u| u.id).unwrap_or(0)
        };
        let r = ident.revoke_grant(actor_id(req), &s("kind"), &s("name"), grantee, &s("privilege"));
        let _ = out.json(
            if r.is_ok() { 200 } else { 403 },
            &serde_json::json!({"ok": r.is_ok(), "error": r.err().unwrap_or_default()}),
        );
        return;
    }

    if req.path == "/api/upload" && req.method == "POST" {
        let name = query_str(req, "name");
        let ext = name.rsplit('.').next().unwrap_or("").to_lowercase();
        if !matches!(ext.as_str(), "png" | "jpg" | "jpeg" | "gif" | "webp") || req.body.is_empty() {
            let _ = out.json(
                400,
                &serde_json::json!({"ok": false, "error": "images only (png/jpg/gif/webp)"}),
            );
            return;
        }
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos();
        let file = format!("{nanos:x}.{ext}");
        let dir = crate::artifacts::artifacts_root(&project_root());
        let _ = std::fs::create_dir_all(&dir);
        match std::fs::write(dir.join(&file), &req.body) {
            Ok(()) => {
                let _ = out.json(200, &serde_json::json!({"ok": true, "url": format!("/artifacts/{file}")}));
            }
            Err(e) => {
                let _ = out.json(500, &serde_json::json!({"ok": false, "error": e.to_string()}));
            }
        }
        return;
    }
    // Scope-configured assets for the slack tool card: the path lives in the
    // scope's mcp.yaml (spec.slack.avatar, relative to the data dir) so a
    // deployment can swap the avatar without a rebuild.
    if req.method == "GET" && req.path == "/api/slack/avatar" {
        let (q_team, q_activity) = crate::scope::from_query(&req.query);
        if q_team.is_empty() || q_activity.is_empty() {
            let _ = out.start(400, &[("content-type", "text/plain")]);
            let _ = out.chunk(b"team and activity required");
            return;
        }
        let root = project_root();
        let dir = crate::paths::data_dir(&root);
        let yaml_path = dir.join(format!("teams/{}/{}/mcp.yaml", q_team, q_activity));
        let rel = std::fs::read_to_string(&yaml_path)
            .ok()
            .and_then(|t| {
                if let Ok(docs) = crate::jobs::yaml::parse_documents(&t) {
                    for doc in docs {
                        if let Some(avatar) =
                            doc.pointer("/spec/slack/avatar").and_then(Value::as_str)
                        {
                            return Some(avatar.to_string());
                        }
                    }
                }
                None
            });
        let served = rel
            .as_ref()
            .and_then(|r| crate::artifacts::read_under(&dir, r).map(|data| (r.clone(), data)));
        match served {
            Some((r, data)) => {
                let ext = r.rsplit('.').next().unwrap_or("").to_lowercase();
                let ctype = match ext.as_str() {
                    "png" => "image/png",
                    "jpg" | "jpeg" => "image/jpeg",
                    "gif" => "image/gif",
                    "webp" => "image/webp",
                    "svg" => "image/svg+xml",
                    _ => "application/octet-stream",
                };
                let _ = out.start(200, &[("content-type", ctype), ("cache-control", "no-cache")]);
                let _ = out.chunk(&data);
            }
            None => {
                let _ = out.start(404, &[("content-type", "text/plain")]);
                let _ = out.chunk(b"no avatar configured");
            }
        }
        return;
    }
    if req.method == "GET" && (req.path.starts_with("/artifacts/") || req.path.starts_with("/media/")) {
        let rel = if let Some(rest) = req.path.strip_prefix("/artifacts/") {
            rest
        } else {
            req.path.trim_start_matches("/media/")
        };
        let path = crate::artifacts::artifacts_root(&project_root());
        let bytes = crate::artifacts::read_under(&path, rel);
        match bytes {
            Some(data) => {
                let ext = rel.rsplit('.').next().unwrap_or("").to_lowercase();
                let ctype = match ext.as_str() {
                    "png" => "image/png",
                    "jpg" | "jpeg" => "image/jpeg",
                    "gif" => "image/gif",
                    "webp" => "image/webp",
                    "svg" => "image/svg+xml",
                    "mp4" => "video/mp4",
                    "webm" => "video/webm",
                    "mov" => "video/quicktime",
                    "mp3" => "audio/mpeg",
                    "wav" => "audio/wav",
                    "ogg" => "audio/ogg",
                    "m4a" => "audio/mp4",
                    "pdf" => "application/pdf",
                    "txt" | "md" | "log" | "json" | "yaml" | "yml" | "csv" => "text/plain; charset=utf-8",
                    _ => "application/octet-stream",
                };
                let _ = out.start(200, &[("content-type", ctype), ("cache-control", "public, max-age=31536000, immutable")]);
                let _ = out.chunk(&data);
            }
            None => {
                let _ = out.start(404, &[("content-type", "text/plain")]);
            }
        }
        return;
    }

    if let Some(cap) = required_capability(req) {
        if !actor_may(req, cap) {
            let _ = out.json(403, &serde_json::json!({
                "ok": false,
                "error": format!("your account may not use `{cap}` (ask the admin)"),
            }));
            return;
        }
    }

    if req.path == "/api/sandbox-definitions" && req.method == "GET" {
        let _ = out.json(200, &serde_json::json!({"sandboxes": crate::sbox::definitions(&project_root(), &query_str(req, "team"), &query_str(req, "activity"))}));
        return;
    }

    if req.path == "/api/agent-tools" && req.method == "GET" {
        let catalog = crate::toolfns::catalog(&angela(state.config.port).state);
        let _ = out.json(200, &catalog.to_json());
        return;
    }

    if let Some((kind, path_name)) = agent_kind_route(&req.path) {
        let root = project_root();
        let catalog = crate::toolfns::catalog(&angela(state.config.port).state);
        let qteam = query_str(req, "team");
        let qactivity = query_str(req, "activity");

        if req.method == "GET" {
            if let Some(name) = path_name {
                let found = crate::agents_files::find_in(&root, kind, &qteam, &name)
                    .or_else(|| crate::agents_files::find_in(&root, kind, &qactivity, &name))
                    .or_else(|| crate::agents_files::find(&root, kind, &name));
                match found {
                    Some(r) => {
                        let mut agent = crate::agents_files::resource_to_agent_json(&r);
                        crate::tool_acl::shape_agent(&mut agent, &catalog);
                        let _ = out.json(200, &serde_json::json!({ "agent": agent }));
                    }
                    None => {
                        let _ = out.json(404, &serde_json::json!({
                            "error": format!("no {} named {name:?}", kind.to_lowercase())
                        }));
                    }
                }
                return;
            }
            let all_kinds = query_str(req, "kind") == "all"
                || query_str(req, "includeWorkers") == "1"
                || query_str(req, "include") == "workers";
            let kinds: Vec<&str> = if kind == crate::agents_files::KIND_WORKER {
                vec![crate::agents_files::KIND_WORKER]
            } else if all_kinds {
                vec![crate::agents_files::KIND_AGENT, crate::agents_files::KIND_WORKER]
            } else {
                vec![crate::agents_files::KIND_AGENT]
            };
            let mut agents: Vec<Value> = Vec::new();
            for k in kinds {
                for r in crate::agents_files::list_for(&root, k, &qteam, &qactivity) {
                    let mut agent = crate::agents_files::resource_to_agent_json(&r);
                    if let Some(name) = agent.get("sandbox").and_then(Value::as_str) {
                        if let Ok(image) = crate::sbox::definition_image(&root, &crate::agents_files::resource_scope(&r).0, &crate::agents_files::resource_scope(&r).1, name) {
                            agent["sandboxImage"] = Value::String(image);
                        }
                    }
                    crate::tool_acl::shape_agent(&mut agent, &catalog);
                    agents.push(agent);
                }
            }
            agents.sort_by(|a, b| {
                let an = a.get("name").and_then(Value::as_str).unwrap_or("");
                let bn = b.get("name").and_then(Value::as_str).unwrap_or("");
                an.cmp(bn)
            });
            let mut mcp_presets = angela::mcp_presets::names();
            mcp_presets.push(angela::chat_tools::PREFIX.to_string());
            mcp_presets.push(angela::harness::SANDBOX_SERVER.to_string());
            mcp_presets.sort();
            mcp_presets.dedup();
            let _ = out.json(200, &serde_json::json!({
                "projectRoot": root.to_string_lossy(),
                "agents": agents,
                "engagements": angela::agent_loader::ENGAGEMENTS,
                "isolations": ["host", "sandbox"],
                "mcpPresets": mcp_presets,
            }));
            return;
        }

        if req.method == "DELETE" {
            let Some(name) = path_name else {
                let _ = out.json(400, &serde_json::json!({ "error": "an agent name is required" }));
                return;
            };
            let found = crate::agents_files::find_in(&root, kind, &qteam, &name)
                .or_else(|| crate::agents_files::find(&root, kind, &name));
            let Some(r) = found else {
                let _ = out.json(404, &serde_json::json!({
                    "error": format!("no {} named {name:?}", kind.to_lowercase())
                }));
                return;
            };
            let (team, activity) = crate::agents_files::resource_scope(&r);
            let seated = angela(state.config.port)
                .state
                .store
                .agents()
                .delete(&name)
                .unwrap_or(0);
            crate::agents_files::remove_for(&root, kind, &team, &activity, &name);
            let _ = out.json(200, &serde_json::json!({ "ok": true, "name": name, "seated": seated }));
            return;
        }

        if req.method == "POST" {
            let mut value: Value = serde_json::from_slice(&req.body).unwrap_or(Value::Null);
            let Some(obj) = value.as_object_mut() else {
                let _ = out.json(400, &serde_json::json!({ "error": "request body must be an object" }));
                return;
            };
            let body_name = obj
                .get("name")
                .and_then(Value::as_str)
                .unwrap_or("")
                .trim()
                .to_string();
            let target_name = path_name.clone().unwrap_or_else(|| body_name.clone());
            if target_name.is_empty() {
                let _ = out.json(400, &serde_json::json!({ "error": "an agent needs a name" }));
                return;
            }
            let existing = if path_name.is_some() {
                crate::agents_files::find_in(&root, kind, &qteam, &target_name)
                    .or_else(|| crate::agents_files::find(&root, kind, &target_name))
            } else {
                None
            };
            if path_name.is_some() && existing.is_none() {
                let _ = out.json(404, &serde_json::json!({
                    "error": format!("no {} named {target_name:?}", kind.to_lowercase())
                }));
                return;
            }
            if path_name.is_none() {
                let other_kind = if kind == crate::agents_files::KIND_AGENT {
                    crate::agents_files::KIND_WORKER
                } else {
                    crate::agents_files::KIND_AGENT
                };
                if crate::agents_files::find(&root, kind, &target_name).is_some()
                    || crate::agents_files::find(&root, other_kind, &target_name).is_some()
                {
                    let _ = out.json(400, &serde_json::json!({
                        "error": format!("an agent named \"{target_name}\" already exists")
                    }));
                    return;
                }
            }
            let (default_team, default_activity) = crate::teams::scope_pairs(&root)
                .into_iter()
                .next()
                .unwrap_or_else(|| ("home".into(), "random".into()));
            let (existing_team, existing_activity, old_name) = match &existing {
                Some(r) => {
                    let (t, a) = crate::agents_files::resource_scope(r);
                    (t, a, crate::agents_files::resource_name(r))
                }
                None => (String::new(), String::new(), target_name.clone()),
            };
            let body_team = obj.get("team").and_then(Value::as_str).unwrap_or("").trim().to_string();
            let body_activity = obj.get("activity").and_then(Value::as_str).unwrap_or("").trim().to_string();
            let team = if !qteam.is_empty() { qteam.clone() }
                else if !body_team.is_empty() { body_team }
                else if !existing_team.is_empty() { existing_team.clone() }
                else { default_team };
            let activity = if !qactivity.is_empty() { qactivity.clone() }
                else if !body_activity.is_empty() { body_activity }
                else if !existing_activity.is_empty() { existing_activity.clone() }
                else { default_activity };

            if let Some(sandbox) = obj.get("sandbox").and_then(Value::as_str).filter(|s| !s.trim().is_empty()) {
                if let Err(error) = crate::sbox::definition_image(&root, &team, &activity, sandbox) {
                    let _ = out.json(400, &serde_json::json!({"error": error}));
                    return;
                }
            }
            let acl = obj
                .remove("toolAcl")
                .or_else(|| obj.remove("tools"))
                .unwrap_or(Value::Null);
            let acl = if acl.is_null() { Value::Object(Default::default()) } else { acl };
            if !obj.contains_key("bash_allowlist") {
                if let Some(bash) = existing
                    .as_ref()
                    .and_then(|r| r.doc.get("spec"))
                    .and_then(|s| s.get("bash_allowlist"))
                {
                    obj.insert("bash_allowlist".into(), bash.clone());
                }
            }
            if let Err(error) = crate::tool_acl::apply_payload(obj, &acl) {
                let _ = out.json(400, &serde_json::json!({ "ok": false, "error": error }));
                return;
            }
            let requested_tools = acl
                .as_object()
                .map(|m| Value::Object(m.clone()))
                .unwrap_or_else(|| Value::Object(Default::default()));
            obj.insert("team".into(), serde_json::json!(team));
            obj.insert("activity".into(), serde_json::json!(activity));
            let body = serde_json::to_vec(&value).unwrap_or_default();
            let dispatch_path = if existing.is_some() {
                format!("/api/agents/{old_name}")
            } else {
                "/api/agents".to_string()
            };
            let mut ar = agent_request(req, body);
            ar.path = dispatch_path;
            let mut capture = CaptureSink::default();
            angela(state.config.port).dispatch(&ar, &mut capture);
            if capture.status == 200 {
                shape_agent_body(&mut capture.body, &catalog);
                let saved = capture
                    .body
                    .pointer("/agent/name")
                    .and_then(Value::as_str)
                    .unwrap_or("")
                    .trim()
                    .to_string();
                if !saved.is_empty() {
                    if let Some(agent) = capture.body.get("agent").cloned() {
                        let mut agent = agent;
                        if let Some(obj) = agent.as_object_mut() {
                            obj.insert("toolAcl".into(), requested_tools.clone());
                        }
                        let description = agent
                            .get("description")
                            .and_then(Value::as_str)
                            .unwrap_or("")
                            .to_string();
                        let existing_spec = existing
                            .as_ref()
                            .and_then(|r| r.doc.get("spec"))
                            .and_then(Value::as_object);
                        crate::agents_files::write_from_agent_json(
                            &root,
                            kind,
                            &team,
                            &activity,
                            &saved,
                            &description,
                            &agent,
                            existing_spec,
                        );
                    }
                    if existing.is_some()
                        && (old_name != saved
                            || existing_team != team
                            || existing_activity != activity)
                    {
                        crate::agents_files::remove_for(
                            &root,
                            kind,
                            &existing_team,
                            &existing_activity,
                            &old_name,
                        );
                    }
                    let _ = crate::db::with(&root, |c| {
                        c.execute(
                            "UPDATE agents SET kind = ?2, team = ?3, activity = ?4 WHERE name = ?1",
                            rusqlite::params![saved, kind, team, activity],
                        )
                    });
                }
            }
            let _ = out.json(capture.status, &capture.body);
            return;
        }

        let _ = out.json(405, &serde_json::json!({ "error": "method not allowed" }));
        return;
    }

    if req.path.starts_with("/api/vcs/") {
        let root = project_root();
        let action = req
            .path
            .trim_start_matches("/api/vcs/")
            .trim_matches('/')
            .to_string();
        if req.method == "GET" && action == "pr-diff" {
            let repo = query_str(req, "repo");
            let number = query_str(req, "number");
            let result = crate::db::with(&root, |c| {
                let r = crate::vcs::store::repo_by_name(c, &repo).ok_or_else(|| {
                    crate::err::ApiError::not_found(
                        "repo_not_found",
                        format!("repo '{repo}' not found"),
                    )
                })?;
                let path = std::path::PathBuf::from(
                    r.get("path").and_then(Value::as_str).unwrap_or_default(),
                );
                crate::vcs::diff::pr_diff(c, &path, &repo, &number)
            })
            .map_err(crate::err::ApiError::internal)
            .and_then(|r| r);
            match result {
                Ok(bytes) => {
                    let _ = out.start(
                        200,
                        &[("content-type", "text/plain; charset=utf-8"), ("cache-control", "no-store")],
                    );
                    let _ = out.chunk(&bytes);
                    let _ = out.finish();
                }
                Err(e) => {
                    let _ = out.json(e.status, &e.to_json());
                }
            }
            return;
        }
        if req.method == "GET" && action == "pr-attachment" {
            let id: i64 = query_str(req, "id").parse().unwrap_or(0);
            let result = crate::db::with(&root, |c| {
                crate::vcs::attachments::read_attachment(&root, c, id)
            })
            .map_err(crate::err::ApiError::internal)
            .and_then(|r| r);
            match result {
                Ok((name, bytes)) => {
                    let ctype = if name.ends_with(".mp4") {
                        "video/mp4"
                    } else if name.ends_with(".webm") {
                        "video/webm"
                    } else if name.ends_with(".png") {
                        "image/png"
                    } else if name.ends_with(".jpg") || name.ends_with(".jpeg") {
                        "image/jpeg"
                    } else if name.ends_with(".md") {
                        "text/markdown"
                    } else {
                        "application/octet-stream"
                    };
                    let _ = out.start(200, &[("content-type", ctype), ("cache-control", "no-store")]);
                    let _ = out.chunk(&bytes);
                    let _ = out.finish();
                }
                Err(e) => {
                    let _ = out.json(e.status, &e.to_json());
                }
            }
            return;
        }
        let body: Value = serde_json::from_slice(&req.body).unwrap_or(Value::Null);
        let actor = crate::auth::current_user(req).map(|u| u.name.clone());
        match crate::vcs::handle(
            &root,
            &req.method,
            &action,
            &req.query,
            &body,
            &req.body,
            actor.as_deref(),
        ) {
            Ok((status, value)) => {
                let _ = out.json(status, &value);
            }
            Err(e) => {
                let _ = out.json(e.status, &e.to_json());
            }
        }
        return;
    }

    if req.path.starts_with("/api/jobs/") {
        let root = project_root();
        let action = req
            .path
            .trim_start_matches("/api/jobs/")
            .trim_matches('/')
            .to_string();
        let body: Value = serde_json::from_slice(&req.body).unwrap_or(Value::Null);
        match crate::jobs::handle(&root, &req.method, &action, &req.query, &body) {
            Ok((status, value)) => {
                let _ = out.json(status, &value);
            }
            Err(e) => {
                let _ = out.json(e.status, &e.to_json());
            }
        }
        return;
    }

    if req.path.starts_with("/api/factory/") {
        let root = project_root();
        let action = req
            .path
            .trim_start_matches("/api/factory/")
            .trim_matches('/')
            .to_string();
        let body: Value = serde_json::from_slice(&req.body).unwrap_or(Value::Null);
        let actor = crate::auth::current_user(req).map(|u| u.name.clone());
        match crate::factory::handle(&root, &req.method, &action, &req.query, &body, actor.as_deref()) {
            Ok((status, value)) => {
                let _ = out.json(status, &value);
            }
            Err(e) => {
                let _ = out.json(e.status, &e.to_json());
            }
        }
        return;
    }

    if req.path.starts_with("/wh/") {
        let root = project_root();
        let rest = req.path.trim_start_matches("/wh/").trim_matches('/');
        let mut parts = rest.splitn(2, '/');
        let team = parts.next().unwrap_or_default().to_string();
        let name = parts.next().unwrap_or_default().to_string();
        let reply = match crate::factory::intake::deliver(&root, &team, &name, &req.method, &req.headers, &req.query, &req.body) {
            r if r.status == 404 => crate::automations::deliver_webhook(&root, &team, &name, &req.method, &req.headers, &req.query, &req.body).unwrap_or(r),
            r => r,
        };
        let mut headers: Vec<(&str, &str)> = vec![("content-type", "application/json")];
        headers.extend(reply.headers.iter().map(|(k, v)| (k.as_str(), v.as_str())));
        let _ = out.start(reply.status, &headers);
        let _ = out.chunk(reply.body.to_string().as_bytes());
        let _ = out.finish();
        return;
    }

    if req.path == "/api/asks" && req.method == "GET" {
        let _ = out.json(200, &serde_json::json!({ "asks": crate::ask::list(&project_root(), &query_str(req, "session")) }));
        return;
    }
    if req.method == "POST" && req.path.starts_with("/api/asks/") && req.path.ends_with("/answer") {
        let id = req.path.trim_start_matches("/api/asks/").trim_end_matches("/answer").to_string();
        let body: Value = serde_json::from_slice(&req.body).unwrap_or(Value::Null);
        let by = crate::auth::current_user(req).map(|u| u.name.clone()).unwrap_or_else(|| "operator".into());
        match crate::ask::answer(&project_root(), &id, &body, &by) {
            Ok(v) => {
                let _ = out.json(200, &v);
            }
            Err(e) => {
                let _ = out.json(e.status, &e.to_json());
            }
        }
        return;
    }

    if req.method == "POST" && req.path == "/api/session/new" {
        if let Some(user) = crate::auth::current_user(req) {
            if !admin_of(&user) {
                let body: Value = serde_json::from_slice(&req.body).unwrap_or(Value::Null);
                let project = body.get("project").and_then(Value::as_str).unwrap_or("").trim();
                if !project.is_empty() {
                    let store = &angela(state.config.port).state.store;
                    let allowed = angela::projects::normalize(project).ok().is_some_and(|name| {
                        visible_projects(req, store)["projects"].as_array().is_some_and(|rows| rows.iter().any(|row| row.get("name").and_then(Value::as_str) == Some(name.as_str())))
                    });
                    if !allowed {
                        let _ = out.json(403, &serde_json::json!({"ok": false, "error": "no such project"}));
                        return;
                    }
                }
            }
        }
    }

    if req.method == "POST" && req.path == "/api/chat" {
        let body: Value = serde_json::from_slice(&req.body).unwrap_or(Value::Null);
        if let Some(sid) = body.get("sessionId").and_then(Value::as_str).filter(|s| !s.is_empty()) {
            if let Some(u) = crate::auth::current_user(req) {
                if !session_open_to(Some(u.id), sid, "post") {
                    let _ = out.json(403, &serde_json::json!({
                        "ok": false, "error": "you may not post in this conversation",
                    }));
                    return;
                }
            }
        }
    }
    if req.method == "POST"
        && req.path.starts_with("/api/sessions/")
        && req.path.ends_with("/participants/ops")
    {
        if let Some(u) = crate::auth::current_user(req) {
            let id = req
                .path
                .trim_start_matches("/api/sessions/")
                .split('/')
                .next()
                .unwrap_or("");
            if !id.is_empty() && !session_open_to(Some(u.id), id, "seat") {
                let _ = out.json(403, &serde_json::json!({
                    "ok": false, "error": "you may not seat participants in this conversation",
                }));
                return;
            }
        }
    }
    if req.method == "GET" && req.path.starts_with("/api/sessions/") {
        let id = req
            .path
            .trim_start_matches("/api/sessions/")
            .split('/')
            .next()
            .unwrap_or("");
        if !id.is_empty() && id != "new" {
            let (q_team, q_activity) = crate::scope::from_query(&req.query);
            if crate::scope::is_set(&q_team, &q_activity) {
                let sc = session_scope(&project_root(), id);
                if sc.as_ref().map(|(t, a)| t != &q_team || a != &q_activity).unwrap_or(true) {
                    let _ = out.json(403, &serde_json::json!({
                        "ok": false, "error": "no such conversation",
                    }));
                    return;
                }
            }
        }
        if let Some(u) = crate::auth::current_user(req) {
            if !id.is_empty() && id != "new" && !session_open_to(Some(u.id), id, "read") {
                let _ = out.json(403, &serde_json::json!({
                    "ok": false, "error": "no such conversation",
                }));
                return;
            }
        }
    }

    if req.path == "/api/session/read" && req.method == "POST" {
        let Some(user) = crate::auth::current_user(req) else {
            let _ = out.json(401, &serde_json::json!({"ok": false}));
            return;
        };
        let body: Value = serde_json::from_slice(&req.body).unwrap_or(Value::Null);
        let id = body.get("sessionId").and_then(Value::as_str).unwrap_or("");
        if id.is_empty() || angela(state.config.port).state.store.load(id).is_none()
            || !session_open_to(Some(user.id), id, "read") {
            let _ = out.json(403, &serde_json::json!({"ok": false}));
            return;
        }
        let turns = body.get("turnIds").and_then(Value::as_array).map(|ids| {
            ids.iter().take(256).filter_map(Value::as_str)
                .filter(|id| id.len() <= 32).map(str::to_string).collect()
        }).unwrap_or_default();
        crate::events::session_read(user.id, id, turns);
        let _ = out.json(200, &serde_json::json!({"ok": true}));
        return;
    }
    if req.path == "/api/session/status" && req.method == "POST" {
        let body: Value = serde_json::from_slice(&req.body).unwrap_or(Value::Null);
        let id = body.get("sessionId").and_then(Value::as_str).unwrap_or("");
        let text = body.get("text").and_then(Value::as_str).unwrap_or("");
        let store = &angela(state.config.port).state.store;
        if id.is_empty() || text.trim().is_empty() || store.load(id).is_none() {
            let _ = out.json(400, &serde_json::json!({"ok": false, "error": "Invalid session or status"}));
            return;
        }
        match store.append_event(id, angela::session_store::NewEvent::new("chat_status", serde_json::json!({"text": text}))) {
            Ok(event) => { let _ = out.json(200, &serde_json::json!({"ok": true, "eventId": event.event_id, "ts": event.ts})); }
            Err(_) => { let _ = out.json(500, &serde_json::json!({"ok": false, "error": "Could not save status"})); }
        }
        return;
    }
    if req.path == "/api/session/delete-if-empty" && req.method == "POST" {
        let body: Value = serde_json::from_slice(&req.body).unwrap_or(Value::Null);
        let id = body.get("id").and_then(Value::as_str).unwrap_or_default();
        if id.is_empty() || id.contains("..") || id.contains('/') || id.contains('\\') {
            let _ = out.json(400, &serde_json::json!({"ok": false}));
            return;
        }
        let result = crate::events::if_session_idle(id, || {
            let path = angela::db::data_dir(&project_root()).join("conversations.db");
            let db = rusqlite::Connection::open_with_flags(path, rusqlite::OpenFlags::SQLITE_OPEN_READ_WRITE)?;
            db.busy_timeout(std::time::Duration::from_secs(2))?;
            delete_empty_session(&db, id)
        });
        match result {
            Some(Ok(true)) => {
                crate::hostgit::reap_session_worktree(&project_root(), id);
                let server = angela(state.config.port);
                server.state.store.delete(id);
                server.state.tabs.forget_session(id);
                server.state.cancels.forget(id);
                server.state.approvals.forget(id);
                let _ = out.json(200, &serde_json::json!({"ok": true, "deleted": true}));
            }
            Some(Err(_)) => { let _ = out.json(500, &serde_json::json!({"ok": false})); }
            _ => { let _ = out.json(200, &serde_json::json!({"ok": true, "deleted": false})); }
        }
        return;
    }
    if req.path == "/api/workspace/ensure-dir" && req.method == "POST" {
        let body: Value = serde_json::from_slice(&req.body).unwrap_or(Value::Null);
        let path = body.get("path").and_then(Value::as_str).unwrap_or_default().trim().to_string();
        if path.is_empty() || !path.starts_with('/') || path.contains("..") {
            let _ = out.json(400, &serde_json::json!({"ok": false, "error": "workspace root must be an absolute path"}));
            return;
        }
        match std::fs::create_dir_all(&path) {
            Ok(()) => { let _ = out.json(200, &serde_json::json!({"ok": true})); }
            Err(e) => { let _ = out.json(500, &serde_json::json!({"ok": false, "error": e.to_string()})); }
        }
        return;
    }
    if req.path == "/api/workspace/git-init" && req.method == "POST" {
        let body: Value = serde_json::from_slice(&req.body).unwrap_or(Value::Null);
        let path = body.get("path").and_then(Value::as_str).unwrap_or_default().trim().to_string();
        if path.is_empty() || !path.starts_with('/') || path.contains("..") {
            let _ = out.json(400, &serde_json::json!({"ok": false, "error": "workspace root must be an absolute path"}));
            return;
        }
        if std::path::Path::new(&path).join(".git").exists() {
            let _ = out.json(200, &serde_json::json!({"ok": true, "initialized": false}));
            return;
        }
        std::fs::create_dir_all(&path).ok();
        match std::process::Command::new("git").args(["init", &path]).output() {
            Ok(o) if o.status.success() => { let _ = out.json(200, &serde_json::json!({"ok": true, "initialized": true})); }
            _ => { let _ = out.json(500, &serde_json::json!({"ok": false, "error": "git init failed"})); }
        }
        return;
    }
    if req.path == "/api/workspace/state" && req.method == "POST" {
        let body: Value = serde_json::from_slice(&req.body).unwrap_or(Value::Null);
        let path = body.get("path").and_then(Value::as_str).unwrap_or_default().trim().to_string();
        if path.is_empty() || !path.starts_with('/') || path.contains("..") {
            let _ = out.json(400, &serde_json::json!({"ok": false, "error": "workspace root must be an absolute path"}));
            return;
        }
        let dir_exists = std::path::Path::new(&path).is_dir();
        let repo_exists = std::path::Path::new(&path).join(".git").exists();
        let _ = out.json(200, &serde_json::json!({"ok": true, "dirExists": dir_exists, "repoExists": repo_exists}));
        return;
    }
    if req.path == "/api/sessions" && req.method == "GET" {
        let mut body = sessions(state.config.port);
        // Scope filter: ?team=&activity= restricts the listing to the sessions
        // that belong to that team->activity (conversation rows carry team/activity).
        let mut q_team = String::new();
        let mut q_activity = String::new();
        for pair in req.query.split('&') {
            let mut it = pair.splitn(2, '=');
            if let (Some(k), Some(v)) = (it.next(), it.next()) {
                if k == "team" {
                    q_team = v.to_string();
                } else if k == "activity" {
                    q_activity = v.to_string();
                }
            }
        }
        if !q_team.is_empty() && !q_activity.is_empty() {
            let db = angela::db::data_dir(&project_root()).join("conversations.db");
            if let Ok(conn) = rusqlite::Connection::open_with_flags(
                db,
                rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY,
            ) {
                if let Ok(mut st) = conn.prepare("SELECT id FROM conversation WHERE team = ?1 AND activity = ?2") {
                    let ids: std::collections::HashSet<String> = st
                        .query_map(rusqlite::params![q_team, q_activity], |r| r.get::<_, String>(0))
                        .into_iter()
                        .flatten()
                        .filter_map(|r| r.ok())
                        .collect();
                    if let Some(rows) = body.get_mut("sessions").and_then(Value::as_array_mut) {
                        rows.retain(|s| {
                            s.get("id")
                                .and_then(Value::as_str)
                                .is_some_and(|id| ids.contains(id))
                        });
                    }
                }
            }
        }
        if let Some(u) = crate::auth::current_user(req) {
            if !admin_of(&u) {
                if let Some(rows) = body.get_mut("sessions").and_then(Value::as_array_mut) {
                    let names: Vec<String> = rows
                        .iter()
                        .filter_map(|s| s.get("id").and_then(Value::as_str).map(str::to_string))
                        .collect();
                    let keep: std::collections::HashSet<String> =
                        visible_session_ids(Some(u.id), &names).into_iter().collect();
                    let mut keep = keep;
                    // Webhooks are a shared resource: sessions born from a
                    // webhook run are visible to everyone in the team->activity
                    // scope that produced them.
                    if !q_team.is_empty() && !q_activity.is_empty() {
                        let db = angela::db::data_dir(&project_root()).join("conversations.db");
                        if let Ok(conn) = rusqlite::Connection::open_with_flags(
                            db,
                            rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY,
                        ) {
                            if let Ok(mut st) = conn.prepare(
                                "SELECT DISTINCT session_id FROM webhook_log_entries
                                 WHERE team = ?1 AND activity = ?2
                                   AND session_id IS NOT NULL",
                            ) {
                            if let Ok(rows) = st.query_map(
                                rusqlite::params![q_team, q_activity],
                                |r| r.get::<_, String>(0),
                            ) {
                                for id in rows.filter_map(|r| r.ok()) {
                                    keep.insert(id);
                                }
                            }
                            }
                        }
                    }
                    rows.retain(|s| {
                        s.get("id")
                            .and_then(Value::as_str)
                            .is_some_and(|id| keep.contains(id))
                    });
                }
            }
        }
        let _ = out.json(200, &body);
        return;
    }
    if req.path == "/api/events" && req.method == "GET" {
        crate::events::stream(out, crate::auth::current_user(req).map(|u| u.id), &req.query);
        return;
    }
    if req.path == "/api/models" {
        let body = models();
        crate::events::publish_models(body.clone());
        let _ = out.json(200, &body);
        return;
    }
    if req.path == "/api/teams" && req.method == "GET" {
        match crate::teams::list(&project_root()) {
            Ok(body) => { let _ = out.json(200, &body); }
            Err(error) => { let _ = out.json(500, &serde_json::json!({"ok": false, "error": error})); }
        }
        return;
    }
    if req.path == "/api/teams" && req.method == "POST" {
        let body: Value = serde_json::from_slice(&req.body).unwrap_or(Value::Null);
        let name = body.get("name").and_then(Value::as_str).unwrap_or("");
        match crate::teams::upsert_team(&project_root(), name) {
            Ok(team) => { let _ = out.json(200, &serde_json::json!({"ok": true, "team": team})); }
            Err(error) => { let _ = out.json(400, &serde_json::json!({"ok": false, "error": error})); }
        }
        return;
    }
    if req.path == "/api/activities" && req.method == "POST" {
        let body: Value = serde_json::from_slice(&req.body).unwrap_or(Value::Null);
        let team = body.get("team").and_then(Value::as_str).unwrap_or("");
        let name = body.get("name").and_then(Value::as_str).unwrap_or("");
        match crate::teams::upsert_activity(&project_root(), team, name) {
            Ok(activity) => { let _ = out.json(200, &serde_json::json!({"ok": true, "activity": activity})); }
            Err(error) => { let _ = out.json(400, &serde_json::json!({"ok": false, "error": error})); }
        }
        return;
    }
    if req.path == "/api/aigw/state" && req.method == "GET" {
        let _ = out.json(200, &crate::aigw::state());
        return;
    }
    if req.path == "/api/sandbox-status" && req.method == "GET" {
        let id = crate::vcs::query_value(&req.query, "id");
        let state = match crate::sbox::rows() {
            Ok(rows) => rows
                .into_iter()
                .find(|r| r.id == id)
                .map(|r| r.state)
                .unwrap_or_else(|| "deleted".to_string()),
            Err(_) => "unknown".to_string(),
        };
        let _ = out.json(200, &serde_json::json!({ "id": id, "state": state }));
        return;
    }
    if req.path == "/api/targets" && req.method == "GET" {
        let root = project_root();
        let mut body = crate::hostgit::everything(&root);
        let store = &angela(state.config.port).state.store;
        let (sandboxes, up) = match angela::sandbox::list_for_menu(store) {
            Ok(rows) => (rows, true),
            Err(_) => (serde_json::json!([]), false),
        };
        if let Value::Object(m) = &mut body {
            let viewer = crate::auth::current_user(req).map(|u| u.id);
            let mut sandboxes = visible_sandboxes(viewer, sandboxes);
            let (q_team, q_activity) = crate::scope::from_query(&req.query);
            apply_sandbox_scopes(&root, &mut sandboxes, &q_team, &q_activity);
            m.insert("sandboxes".into(), sandboxes);
            m.insert("sboxUp".into(), serde_json::json!(up));
            let (q_team, q_activity) = crate::scope::from_query(&req.query);
            if crate::scope::is_set(&q_team, &q_activity) {
                let (repos, worktrees) = crate::db::with(&root, |c| {
                    (
                        crate::vcs::store::list_repos_scoped(c, &q_team, &q_activity),
                        crate::vcs::store::list_worktrees_scoped(c, &q_team, &q_activity),
                    )
                })
                .unwrap_or_default();
                let repo_ids: std::collections::HashSet<String> = repos
                    .iter()
                    .filter_map(|r| r.get("id").and_then(Value::as_str).map(str::to_string))
                    .collect();
                let repo_paths: std::collections::HashSet<String> = repos
                    .iter()
                    .filter_map(|r| r.get("path").and_then(Value::as_str).map(str::to_string))
                    .collect();
                let wt_paths: std::collections::HashSet<String> = worktrees
                    .iter()
                    .filter_map(|w| w.get("path").and_then(Value::as_str).map(str::to_string))
                    .collect();
                if let Some(rows) = m.get_mut("repos").and_then(Value::as_array_mut) {
                    rows.retain(|r| {
                        let id = r.get("id").and_then(Value::as_str).unwrap_or("");
                        let path = r.get("path").and_then(Value::as_str).unwrap_or("");
                        repo_ids.contains(id) || repo_paths.contains(path)
                    });
                }
                if let Some(rows) = m.get_mut("repoBranches").and_then(Value::as_array_mut) {
                    rows.retain(|b| {
                        b.get("id")
                            .and_then(Value::as_str)
                            .and_then(|id| id.split_once(':').map(|(repo, _)| repo.to_string()))
                            .is_some_and(|repo| repo_ids.contains(&repo))
                    });
                }
                if let Some(rows) = m.get_mut("worktrees").and_then(Value::as_array_mut) {
                    rows.retain(|w| w.get("path").and_then(Value::as_str).is_some_and(|p| wt_paths.contains(p)));
                }
            }
        }
        let _ = out.json(200, &body);
        return;
    }
    if req.path.starts_with("/api/targets/") && req.method == "POST" {
        let root = project_root();
        let body: Value = serde_json::from_slice(&req.body).unwrap_or(Value::Null);
        let f = |k: &str| {
            body.get(k)
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_string()
        };
        let flag = |k: &str, dflt: bool| body.get(k).and_then(Value::as_bool).unwrap_or(dflt);
        let action = req.path.trim_start_matches("/api/targets/").trim_matches('/');
        let (mut scope_team, mut scope_activity) = crate::scope::from_body(&body);
        if !crate::scope::is_set(&scope_team, &scope_activity) {
            let (qt, qa) = crate::scope::from_query(&req.query);
            scope_team = qt;
            scope_activity = qa;
        }
        if action == "sandbox-remove" {
            let viewer = crate::auth::current_user(req).map(|u| u.id);
            let id = f("id");
            let agent = angela(state.config.port)
                .state
                .store
                .sandbox_rows()
                .into_iter()
                .find(|(_, _, cid)| *cid == id)
                .map(|(_, agent, _)| agent)
                .unwrap_or_default();
            if !sandbox_visible(viewer, &agent) {
                let _ = out.json(
                    403,
                    &serde_json::json!({"ok": false, "error": "you may not destroy this sandbox"}),
                );
                return;
            }
        }
        let result: Result<Value, String> = match action {
            "repo-add" => crate::hostgit::add_repo(&root, &f("path")),
            "repo-remove" => crate::hostgit::remove_repo(&root, &f("id")),
            "branch-add" => {
                crate::hostgit::add_branch(&root, &f("repoId"), &f("name"), &f("from"))
            }
            "worktree-add" => {
                crate::hostgit::add_worktree(&root, &f("repoId"), &f("branch"), flag("create", false))
            }
            "worktree-remove" => crate::hostgit::remove_worktree(&root, &f("id")),
            "sandbox-remove" => crate::sbox::destroy(&root, &f("id")).map(|_| serde_json::json!({})),
            other => Err(format!("unknown target action: {other}")),
        };
        match result {
            Ok(mut v) => {
                if action == "repo-add" {
                    if let Some(id) = v.get("id").and_then(Value::as_str) {
                        if crate::scope::is_set(&scope_team, &scope_activity) {
                            let _ = crate::db::with(&root, |c| {
                                c.execute(
                                    "UPDATE repos SET team = ?2, activity = ?3 WHERE id = ?1",
                                    rusqlite::params![id, scope_team, scope_activity],
                                )
                            });
                        }
                    }
                }
                if let Value::Object(map) = &mut v {
                    map.insert("ok".into(), serde_json::json!(true));
                    if let Value::Object(all) = crate::hostgit::everything(&root) {
                        for (k, val) in all {
                            map.insert(k, val);
                        }
                    }
                    let store = &angela(state.config.port).state.store;
                    if let Ok(rows) = angela::sandbox::list_for_menu(store) {
                        let viewer = crate::auth::current_user(req).map(|u| u.id);
                        let mut rows = visible_sandboxes(viewer, rows);
                        apply_sandbox_scopes(&root, &mut rows, &scope_team, &scope_activity);
                        map.insert("sandboxes".into(), rows);
                        map.insert("sboxUp".into(), serde_json::json!(true));
                    }
                }
                let _ = out.json(200, &v);
            }
            Err(e) => {
                let _ = out.json(400, &serde_json::json!({"ok": false, "error": e}));
            }
        }
        return;
    }

    if req.method == "GET" && req.path == "/api/crons" {
        let root = project_root();
        let (q_team, q_activity) = crate::scope::from_query(&req.query);
        let mut rows: Vec<Value> = Vec::new();
        for r in crate::resources::kind(&root, "Cron") {
            let team = crate::resources::meta(&r.doc, "team").map(str::to_string).or_else(|| r.team.clone()).unwrap_or_default();
            let activity = crate::resources::meta(&r.doc, "activity").map(str::to_string).or_else(|| r.slot.clone()).unwrap_or_default();
            if crate::scope::is_set(&q_team, &q_activity) && (team != q_team || activity != q_activity) {
                continue;
            }
            let name = crate::resources::name_of(&r.doc, &r.stem());
            let description = crate::resources::meta(&r.doc, "description").map(str::to_string).unwrap_or_default();
            let spec = r.doc.get("spec").and_then(Value::as_object).cloned().unwrap_or_default();
            let schedule = spec.get("schedule").or_else(|| spec.get("cron"))
                .and_then(Value::as_str).map(str::to_string)
                .or_else(|| spec.get("triggers").and_then(Value::as_array).into_iter().flatten().find_map(|t| t.pointer("/schedule/cron").and_then(Value::as_str).map(str::to_string)))
                .unwrap_or_default();
            let mut row = spec.clone();
            row.insert("id".into(), serde_json::json!(name));
            row.insert("name".into(), serde_json::json!(name));
            row.insert("displayName".into(), serde_json::json!(if description.is_empty() { name.clone() } else { description.clone() }));
            row.insert("description".into(), serde_json::json!(description));
            row.insert("team".into(), serde_json::json!(team));
            row.insert("activity".into(), serde_json::json!(activity));
            row.insert("path".into(), serde_json::json!(r.path.to_string_lossy()));
            row.insert("enabled".into(), serde_json::json!(spec.get("enabled").and_then(Value::as_bool).unwrap_or(true)));
            row.insert("cron".into(), serde_json::json!(schedule));
            row.insert("triggerLabels".into(), serde_json::json!(if schedule.is_empty() { Vec::<String>::new() } else { vec![format!("Schedule: {schedule}")] }));
            row.insert("triggerDetail".into(), serde_json::json!(if schedule.is_empty() { String::new() } else { format!("Schedule: {schedule}") }));
            rows.push(Value::Object(row));
        }
        let _ = out.json(200, &serde_json::json!({ "crons": rows }));
        return;
    }
    if req.method == "GET" && req.path == "/api/webhooks" {
        let root = project_root();
        let (q_team, q_activity) = crate::scope::from_query(&req.query);
        let mut rows: Vec<Value> = Vec::new();
        for r in crate::resources::kind(&root, "Webhook") {
            let team = crate::resources::meta(&r.doc, "team").map(str::to_string).or_else(|| r.team.clone()).unwrap_or_default();
            let activity = crate::resources::meta(&r.doc, "activity").map(str::to_string).or_else(|| r.slot.clone()).unwrap_or_default();
            if crate::scope::is_set(&q_team, &q_activity) && (team != q_team || activity != q_activity) {
                continue;
            }
            let name = crate::resources::name_of(&r.doc, &r.stem());
            let spec = r.doc.get("spec").and_then(Value::as_object).cloned().unwrap_or_default();
            let enabled = crate::resources::field(&r.doc, "enabled").and_then(Value::as_bool).unwrap_or(true);
            let secret = crate::resources::field(&r.doc, "secretName").and_then(Value::as_str).unwrap_or_default().to_string();
            let mut row = spec.clone();
            row.insert("name".into(), serde_json::json!(name));
            row.insert("team".into(), serde_json::json!(team));
            row.insert("activity".into(), serde_json::json!(activity));
            row.insert("enabled".into(), serde_json::json!(enabled));
            row.insert("secretName".into(), serde_json::json!(secret));
            row.insert("authMode".into(), serde_json::json!(if secret.is_empty() { "anonymous" } else { "token" }));
            row.insert("path".into(), serde_json::json!(r.path.to_string_lossy()));
            row.insert("url".into(), serde_json::json!(format!("/wh/{}/{}", team, name)));
            row.insert("deliveries".into(), serde_json::json!(0));
            row.insert("boundTo".into(), serde_json::json!(""));
            rows.push(Value::Object(row));
        }
        let _ = out.json(200, &serde_json::json!({ "webhooks": rows }));
        return;
    }
    if req.path.starts_with("/api/crons/") || req.path.starts_with("/api/webhooks/") {
        let root = project_root();
        let (base, tail) = if let Some(t) = req.path.strip_prefix("/api/crons/") {
            ("crons", t)
        } else {
            ("webhooks", req.path.strip_prefix("/api/webhooks/").unwrap_or(""))
        };
        let kind = if base == "crons" { "Cron" } else { "Webhook" };
        let action = percent_decode(tail.trim_matches('/'));
        let (q_team, q_activity) = crate::scope::from_query(&req.query);
        let body: Value = serde_json::from_slice(&req.body).unwrap_or(Value::Null);
        let field = |k: &str| body.get(k).and_then(Value::as_str).unwrap_or_default().trim().to_string();
        if req.method == "GET" {
            if action.is_empty() {
                let _ = out.json(404, &serde_json::json!({"error": "resource name required"}));
                return;
            }
            let found = crate::resources::kind(&root, kind).into_iter().find(|r| {
                let (t, a) = crate::agents_files::resource_scope(r);
                crate::resources::name_of(&r.doc, &r.stem()) == action
                    && (q_team.is_empty() || t == q_team)
                    && (q_activity.is_empty() || a == q_activity)
            });
            match found {
                Some(r) => {
                    let text = std::fs::read_to_string(&r.path).unwrap_or_default();
                    let (team, activity) = crate::agents_files::resource_scope(&r);
                    let rel = r.path.strip_prefix(crate::paths::data_dir(&root)).map(|p| p.to_string_lossy().to_string()).unwrap_or_else(|_| r.path.to_string_lossy().to_string());
                    let _ = out.json(200, &serde_json::json!({
                        "name": action, "team": team, "activity": activity,
                        "path": rel, "text": text,
                    }));
                }
                None => {
                    let _ = out.json(404, &serde_json::json!({"error": format!("no {kind} named {action}")}));
                }
            }
            return;
        }
        if req.method == "POST" && action == "save" {
            let text = field("text");
            let original = field("original");
            let parsed = match crate::jobs::yaml::parse(&text) {
                Ok(v) => v,
                Err(e) => {
                    let _ = out.json(400, &serde_json::json!({"ok": false, "error": format!("YAML parse error: {e}")}));
                    return;
                }
            };
            let Some(obj) = parsed.as_object() else {
                let _ = out.json(400, &serde_json::json!({"ok": false, "error": "document must be a YAML mapping"}));
                return;
            };
            if obj.get("apiVersion").and_then(Value::as_str) != Some(crate::resources::API_VERSION) {
                let _ = out.json(400, &serde_json::json!({"ok": false, "error": format!("apiVersion must be '{}'", crate::resources::API_VERSION)}));
                return;
            }
            if obj.get("kind").and_then(Value::as_str) != Some(kind) {
                let _ = out.json(400, &serde_json::json!({"ok": false, "error": format!("kind must be '{kind}'")}));
                return;
            }
            let meta = obj.get("metadata").and_then(Value::as_object);
            let name = meta.and_then(|m| m.get("name")).and_then(Value::as_str).unwrap_or(&original).trim().to_string();
            let team = meta.and_then(|m| m.get("team")).and_then(Value::as_str).map(str::to_string).filter(|s| !s.trim().is_empty()).unwrap_or_else(|| if !q_team.is_empty() { q_team.clone() } else { field("team") });
            let activity = meta.and_then(|m| m.get("activity")).and_then(Value::as_str).map(str::to_string).filter(|s| !s.trim().is_empty()).unwrap_or_else(|| if !q_activity.is_empty() { q_activity.clone() } else { field("activity") });
            if name.is_empty() || team.is_empty() || activity.is_empty() {
                let _ = out.json(400, &serde_json::json!({"ok": false, "error": "metadata.name, metadata.team and metadata.activity are required"}));
                return;
            }
            let dir = crate::paths::data_dir(&root).join("teams").join(&team).join(&activity).join(base);
            if let Err(e) = std::fs::create_dir_all(&dir) {
                let _ = out.json(500, &serde_json::json!({"ok": false, "error": e.to_string()}));
                return;
            }
            let path = dir.join(format!("{name}.yaml"));
            if let Err(e) = std::fs::write(&path, &text) {
                let _ = out.json(500, &serde_json::json!({"ok": false, "error": e.to_string()}));
                return;
            }
            if !original.is_empty() && original != name {
                let _ = std::fs::remove_file(dir.join(format!("{original}.yaml")));
            }
            crate::events::bump_jobs();
            let rel = path.strip_prefix(crate::paths::data_dir(&root)).map(|p| p.to_string_lossy().to_string()).unwrap_or_else(|_| path.to_string_lossy().to_string());
            let _ = out.json(200, &serde_json::json!({
                "ok": true, "name": name, "team": team, "activity": activity, "path": rel, "text": text,
            }));
            return;
        }
        let _ = out.json(405, &serde_json::json!({"error": "method not allowed"}));
        return;
    }
    if req.path == "/api/automations" && req.method == "GET" {
        let (q_team, q_activity) = crate::scope::from_query(&req.query);
        let mut body = crate::automations::list_scoped(&project_root(), &q_team, &q_activity);
        if let Some(u) = crate::auth::current_user(req) {
            if !admin_of(&u) {
                let ident = angela(state.config.port).state.store.identity();
                if let Some(rows) = body.get_mut("automations").and_then(Value::as_array_mut) {
                    let names: Vec<String> = rows
                        .iter()
                        .filter_map(|a| a.get("name").and_then(Value::as_str).map(str::to_string))
                        .collect();
                    let keep: std::collections::HashSet<String> =
                        ident.readable(u.id, "automation", &names).into_iter().collect();
                    rows.retain(|a| {
                        a.get("name")
                            .and_then(Value::as_str)
                            .is_some_and(|n| keep.contains(n))
                    });
                }
            }
        }
        let _ = out.json(200, &body);
        return;
    }
    if req.path.starts_with("/api/automations/") && req.method == "POST" {
        let root = project_root();
        let mut body: Value = serde_json::from_slice(&req.body).unwrap_or(Value::Null);
        let (qt, qa) = crate::scope::from_query(&req.query);
        if crate::scope::is_set(&qt, &qa) {
            if let Some(obj) = body.as_object_mut() {
                obj.entry("team").or_insert_with(|| serde_json::json!(qt));
                obj.entry("activity").or_insert_with(|| serde_json::json!(qa));
            }
        }
        let f = |k: &str| {
            body.get(k)
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_string()
        };
        let action = req.path.trim_start_matches("/api/automations/").trim_matches('/');
        let result: Result<Value, String> = match action {
            "automation-save" => crate::automations::upsert(&root, &body).map(|id| serde_json::json!({ "id": id })),
            "automation-simulate" => crate::automations::simulate(&root, &body),
            "automation-remove" => crate::automations::remove(&root, &f("id")).map(|_| serde_json::json!({})),
            "automation-toggle" => crate::automations::set_enabled(
                &root,
                &f("id"),
                body.get("enabled").and_then(Value::as_bool).unwrap_or(true),
            )
            .map(|_| serde_json::json!({})),
            other => Err(format!("unknown automation action: {other}")),
        };
        match result {
            Ok(mut v) => {
                if let Value::Object(map) = &mut v {
                    map.insert("ok".into(), serde_json::json!(true));
                    if let Value::Object(list) = crate::automations::list(&root) {
                        for (k, val) in list {
                            map.insert(k, val);
                        }
                    }
                }
                let _ = out.json(200, &v);
            }
            Err(e) => {
                let _ = out.json(400, &serde_json::json!({"ok": false, "error": e}));
            }
        }
        return;
    }

    if req.method == "GET" && req.path.starts_with("/api/sessions/") && req.path.ends_with("/effective") {
        let id = req.path.trim_start_matches("/api/sessions/").trim_end_matches("/effective");
        if let Some(u) = crate::auth::current_user(req) {
            if !session_open_to(Some(u.id), id, "read") {
                let _ = out.json(403, &serde_json::json!({"ok": false, "error": "not allowed"}));
                return;
            }
        }
        match angela(state.config.port).state.store.effective_session(id) {
            Some(value) => { let _ = out.json(200, &value); },
            None => { let _ = out.json(404, &serde_json::json!({"ok": false, "error": "not found"})); },
        }
        return;
    }

    if req.path.starts_with("/api/projects") {
        let root = project_root();
        let _ = crate::projects_disk::sync(&root);
        let Ok(store) = angela::conv_store::ConvStore::new(root.clone()) else {
            let _ = out.json(500, &serde_json::json!({"error": "no conversation store"}));
            return;
        };
        if req.method == "GET" {
            let mut body = visible_projects(req, &store);
            let (q_team, q_activity) = crate::scope::from_query(&req.query);
            filter_projects_to_scope(&root, &mut body, &q_team, &q_activity);
            let _ = out.json(200, &body);
            return;
        }
        if req.method != "POST" {
            let _ = out.json(405, &serde_json::json!({"error": "use GET or POST"}));
            return;
        }
        let body: Value = serde_json::from_slice(&req.body).unwrap_or(Value::Null);
        let field = |k: &str| {
            body.get(k)
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_string()
        };
        let action = req
            .path
            .trim_start_matches("/api/projects")
            .trim_matches('/')
            .to_string();
        let (mut scope_team, mut scope_activity) = crate::scope::from_body(&body);
        if !crate::scope::is_set(&scope_team, &scope_activity) {
            let (qt, qa) = crate::scope::from_query(&req.query);
            scope_team = qt;
            scope_activity = qa;
        }
        let target_project = field("name");
        if crate::scope::is_set(&scope_team, &scope_activity)
            && matches!(action.as_str(), "settings" | "rename" | "delete" | "assign")
        {
            let check_name = if action == "rename" { field("from") } else if action == "assign" { field("project") } else { target_project.clone() };
            if !check_name.is_empty() {
                let scopes = project_scope_map(&root);
                if let Some((t, a)) = scopes.get(&check_name) {
                    if !t.is_empty() && !a.is_empty() && (t != &scope_team || a != &scope_activity) {
                        let _ = out.json(403, &serde_json::json!({"ok": false, "error": "that project belongs to another team->activity"}));
                        return;
                    }
                }
            }
        }
        if action == "assign" && crate::scope::is_set(&scope_team, &scope_activity) {
            let sid = field("sessionId");
            let proj = field("project");
            if !proj.is_empty() {
                if let Some((t, a)) = session_scope(&root, &sid) {
                    let scopes = project_scope_map(&root);
                    if let Some((pt, pa)) = scopes.get(&proj) {
                        if !pt.is_empty() && !pa.is_empty() && (pt != &t || pa != &a) {
                            let _ = out.json(400, &serde_json::json!({"ok": false, "error": "that project belongs to another team->activity"}));
                            return;
                        }
                    }
                    scope_team = t;
                    scope_activity = a;
                }
            }
        }
        let _before_rename_scope = if action == "rename" {
            project_scope_map(&root).get(&field("from")).cloned()
        } else {
            None
        };
        let result: Result<Value, String> = match action.as_str() {
            "" | "create" => angela::projects::normalize(&field("name")).and_then(|n| {
                crate::projects_disk::create(&root, &scope_team, &scope_activity, &n)?;
                crate::projects_disk::sync(&root)?;
                Ok(serde_json::json!({"name": n, "select": n, "selectKind": "project"}))
            }),
            "settings" => {
                if let Some(user) = crate::auth::current_user(req) {
                    if !admin_of(&user) {
                        let name = field("name");
                        let affected: Vec<Value> = store.list_meta().into_iter().filter(|s| {
                            let project = s.get("project").and_then(Value::as_str).unwrap_or("");
                            project == name || project.strip_prefix(&name).is_some_and(|rest| rest.starts_with('/'))
                        }).collect();
                        let ident = store.identity();
                        if affected.is_empty() || affected.iter().any(|s| !s.get("id").and_then(Value::as_str).is_some_and(|id| ident.can(user.id, "session", id, "edit"))) {
                            let _ = out.json(403, &serde_json::json!({"ok": false, "error": "group settings require edit access to every affected session"}));
                            return;
                        }
                    }
                }
                let patch = body.get("patch").cloned().unwrap_or(Value::Null);
                let validate = (|| -> Result<(), String> {
                    let obj = patch.as_object().ok_or("settings must be an object")?;
                    for key in ["purpose", "notes", "routing", "workspaceRoot", "soul", "lead"] {
                        if obj.get(key).is_some_and(|v| !v.is_null() && !v.is_string()) { return Err(format!("{key} must be text")); }
                    }
                    if let Some(parts) = obj.get("participants").filter(|v| !v.is_null()) {
                        let list = parts.as_array().ok_or("participants must be a list")?;
                        let ident = store.identity();
                        let users = ident.list_users();
                        let mut seen = std::collections::HashSet::new();
                        for row in list {
                            let kind = row.get("kind").and_then(Value::as_str).unwrap_or("agent");
                            let handle = row
                                .get("handle")
                                .or_else(|| row.get("name"))
                                .and_then(Value::as_str)
                                .map(str::trim)
                                .map(|s| s.trim_start_matches('@'))
                                .filter(|s| !s.is_empty())
                                .ok_or("participant handle must be text")?;
                            if !["agent", "user"].contains(&kind) {
                                return Err(format!("unknown participant kind: {kind}"));
                            }
                            if !seen.insert((kind.to_string(), handle.to_ascii_lowercase())) {
                                return Err(format!("duplicate participant: {handle}"));
                            }
                            if kind == "agent" {
                                if !store.agents().list().iter().any(|d| d.name.eq_ignore_ascii_case(handle)) {
                                    return Err(format!("unknown agent: {handle}"));
                                }
                            } else {
                                let h = angela::conv_store::handle_from(handle);
                                if !users.iter().any(|u| !u.disabled && (u.name.eq_ignore_ascii_case(handle) || angela::conv_store::handle_from(&u.name).eq_ignore_ascii_case(&h))) {
                                    return Err(format!("unknown user: {handle}"));
                                }
                            }
                        }
                    }
                    if let Some(value) = obj.get("routing").and_then(Value::as_str) {
                        if !["everyone", "lead"].contains(&value) { return Err("routing must be everyone or lead".into()); }
                    }
                    if obj.get("memoryHigh").is_some_and(|v| !v.is_null() && v.as_u64().is_none()) { return Err("memory budget must be a non-negative integer".into()); }
                    if let Some(ws) = obj.get("workspaceRoot").and_then(Value::as_str).filter(|v| !v.trim().is_empty()) {
                        validate_workspace_root(ws)?;
                    }
                    if let Some(wt) = obj.get("worktree").filter(|v| !v.is_null()) {
                        let wt = wt.as_object().ok_or("worktree must be an object")?;
                        if wt.keys().any(|k| !["repoId", "branchPattern", "pathPattern"].contains(&k.as_str())) { return Err("invalid worktree setting".into()); }
                        if wt.values().any(|v| !v.is_string()) { return Err("worktree settings must be text".into()); }
                        if wt.get("repoId").and_then(Value::as_str).unwrap_or("").is_empty() || wt.get("branchPattern").and_then(Value::as_str).unwrap_or("").is_empty() { return Err("worktree requires a repo and branch pattern".into()); }
                    }
                    Ok(())
                })();
                validate.and_then(|()| {
                    let name = field("name");
                    let props = store.set_project_props(&name, &patch)?;
                    crate::projects_disk::set_settings(&root, &name, &props)?;
                    crate::projects_disk::sync(&root)?;
                    Ok(serde_json::json!({"props": props}))
                })
            },
            "rename" => (|| -> Result<Value, String> {
                let from = field("from");
                let to = field("to");
                crate::projects_disk::rename(&root, &from, &to)?;
                let n = store.rename_project(&from, &to)?;
                crate::projects_disk::sync(&root)?;
                Ok(serde_json::json!({"name": n}))
            })(),
            "delete" => (|| -> Result<Value, String> {
                let name = field("name");
                crate::projects_disk::remove(&root, &name)?;
                let n = store.delete_project(&name)?;
                crate::projects_disk::sync(&root)?;
                Ok(serde_json::json!({"unfiled": n}))
            })(),
            "assign" => (|| -> Result<Value, String> {
                let session = field("sessionId");
                let project = field("project");
                let n = store.assign_project(&session, &project)?;
                if !n.is_empty() {
                    crate::projects_disk::create(&root, &scope_team, &scope_activity, &n)?;
                    crate::projects_disk::sync(&root)?;
                }
                Ok(serde_json::json!({"project": n}))
            })(),
            other => Err(format!("unknown project action: {other}")),
        };
        match result {
            Ok(mut v) => {
                if let Value::Object(map) = &mut v {
                    map.insert("ok".into(), serde_json::json!(true));
                    let mut listed = visible_projects(req, &store);
                    filter_projects_to_scope(&root, &mut listed, &scope_team, &scope_activity);
                    filter_projects_on_disk(&root, &mut listed);
                    if let Some(Value::Array(list)) = listed.get("projects") {
                        map.insert("projects".into(), Value::Array(list.clone()));
                    }
                }
                let _ = out.json(200, &v);
            }
            Err(e) => {
                let _ = out.json(400, &serde_json::json!({"ok": false, "error": e}));
            }
        }
        return;
    }

    if req.method == "POST"
        && req.path.starts_with("/api/sessions/")
        && req.path.ends_with("/settings")
    {
        let rest = &req.path["/api/sessions/".len()..];
        let (id, sub) = match rest.split_once('/') {
            Some((id, sub)) => (id, sub),
            None => (rest, ""),
        };
        if !id.is_empty() && sub == "settings" {
            let root = project_root();
            let mut body: Value = serde_json::from_slice(&req.body).unwrap_or(Value::Null);
            if let Some(v) = body.get("phrases") {
                if !v.is_null() {
                    let ok = v
                        .as_array()
                        .is_some_and(|rows| rows.iter().all(|row| row.is_string()));
                    if !ok {
                        let _ = out.json(400, &serde_json::json!({"ok": false, "error": "phrases must be a list of strings"}));
                        return;
                    }
                }
            }
            if body.get("workspaceRoot").is_some() {
                let ws = body
                    .get("workspaceRoot")
                    .and_then(Value::as_str)
                    .unwrap_or_default()
                    .trim()
                    .to_string();
                if ws.is_empty() {
                    body["workspaceRoot"] = Value::Null;
                } else {
                    if let Err(e) = validate_workspace_root(&ws) {
                        let _ = out.json(400, &serde_json::json!({"ok": false, "error": e}));
                        return;
                    }
                    body["workspaceRoot"] = Value::String(ws);
                }
            }
            if let Some(wt) = body.get("worktree").and_then(Value::as_object).cloned() {
                let repo_id = wt.get("repoId").and_then(Value::as_str).unwrap_or_default().trim().to_string();
                let branch_pattern = wt.get("branchPattern").and_then(Value::as_str).unwrap_or_default().trim().to_string();
                let path_pattern = wt.get("pathPattern").and_then(Value::as_str).unwrap_or_default().trim().to_string();
                if !repo_id.is_empty() && !branch_pattern.is_empty() {
                    let store = &angela(state.config.port).state.store;
                    let Some(current_session) = store.load(id) else {
                        let _ = out.json(404, &serde_json::json!({"ok": false, "error": "not found"}));
                        return;
                    };
                    let current = current_session.get("worktree").cloned();
                    let keep = current.as_ref().map(|c| {
                        let obj = c.as_object();
                        obj.is_some_and(|o| {
                            o.get("provisioned").and_then(Value::as_bool).unwrap_or(false)
                                && o.get("repoId").and_then(Value::as_str) == Some(repo_id.as_str())
                                && o.get("branchPattern").and_then(Value::as_str).unwrap_or("") == branch_pattern
                                && o.get("pathPattern").and_then(Value::as_str).unwrap_or("") == path_pattern
                                && o.get("path").and_then(Value::as_str)
                                    .map(|p| std::path::Path::new(p).is_dir())
                                    .unwrap_or(false)
                        })
                    }).unwrap_or(false);
                    let resolved = if keep {
                        current.unwrap()
                    } else {
                        match crate::hostgit::provision_session_worktree(&root, id, &repo_id, &branch_pattern, &path_pattern) {
                            Ok(r) => r,
                            Err(e) => {
                                let _ = out.json(400, &serde_json::json!({"ok": false, "error": e}));
                                return;
                            }
                        }
                    };
                    body["worktree"] = resolved;
                } else {
                    body["worktree"] = Value::Null;
                    if angela(state.config.port).state.store.load(id).and_then(|s| s.get("worktree").cloned()).is_some_and(|w| !w.is_null()) {
                        crate::hostgit::reap_session_worktree(&root, id);
                    }
                }
            } else if body.get("worktree").is_some_and(|w| w.is_null()) {
                if angela(state.config.port).state.store.load(id).and_then(|s| s.get("worktree").cloned()).is_some_and(|w| !w.is_null()) {
                    crate::hostgit::reap_session_worktree(&root, id);
                }
            }
            pre_processed_body = Some(serde_json::to_vec(&body).unwrap_or_default());
        }
    }

    if req.method == "DELETE" && req.path.starts_with("/api/sessions/") {
        let rest = &req.path["/api/sessions/".len()..];
        if !rest.is_empty() && !rest.contains('/') {
            crate::hostgit::reap_session_worktree(&project_root(), rest);
        }
    }
    if req.method == "DELETE" && req.path == "/api/sessions" {
        crate::hostgit::reap_all_session_worktrees(&project_root());
    }

    if req.method == "GET"
        && req.path.starts_with("/api/browser/")
        && req.path.ends_with("/viewer")
    {
        let rest = &req.path["/api/browser/".len()..];
        let (id, sub) = match rest.split_once('/') {
            Some((id, sub)) => (id, sub),
            None => (rest, ""),
        };
        if !id.is_empty() && sub == "viewer" {
            let origin = query_str(req, "origin");
            match crate::sbox::viewer_url(id, &origin) {
                Ok(v) => {
                    let _ = out.json(200, &v);
                }
                Err(e) => {
                    let _ = out.json(502, &serde_json::json!({"ok": false, "error": e}));
                }
            }
            return;
        }
    }

    if req.method == "GET" && req.path == "/api/mcp" {
        let port = state.config.port;
        let (q_team, q_activity) = crate::scope::from_query(&req.query);
        let scoped = crate::scope::is_set(&q_team, &q_activity);
        let enabled_list = if scoped {
            crate::mcps_yaml::enabled_for(&project_root(), &q_team, &q_activity)
        } else {
            Vec::new()
        };
        let servers: Vec<serde_json::Value> = angela::mcp_presets::all()
            .into_iter()
            .map(|s| {
                // Enabled is per team->activity: a scope with no mcps.yaml entry
                // (including a brand-new team) has EVERY server disabled. The
                // unscoped listing is disabled too — the UI always resolves a scope.
                let enabled = scoped && enabled_list.iter().any(|n| n == &s.name);
                serde_json::json!({
                    "name": s.name,
                    "description": s.description,
                    "disabled": s.disabled,
                    "connected": angela(port).state.mcp.is_connected(&s.name),
                    "enabled": enabled,
                })
            })
            .collect();
        let _ = out.json(200, &serde_json::json!({ "servers": servers }));
        return;
    }
    if req.method == "POST" && req.path == "/api/mcp/scope" {
        let body: Value = serde_json::from_slice(&req.body).unwrap_or(Value::Null);
        let name = body.get("name").and_then(Value::as_str).unwrap_or("");
        let team = body.get("team").and_then(Value::as_str).unwrap_or("");
        let activity = body.get("activity").and_then(Value::as_str).unwrap_or("");
        let enabled = body.get("enabled").and_then(Value::as_bool).unwrap_or(true);
        match crate::mcps_yaml::set_enabled(&project_root(), team, activity, name, enabled) {
            Ok(()) => { let _ = out.json(200, &serde_json::json!({ "ok": true })); }
            Err(e) => { let _ = out.json(400, &serde_json::json!({ "ok": false, "error": e })); }
        }
        return;
    }
    if req.method == "POST"
        && (req.path == "/api/mcp/disconnect" || req.path == "/api/mcp/reconnect")
    {
        let body: Value = serde_json::from_slice(&req.body).unwrap_or(Value::Null);
        let name = body.get("name").and_then(Value::as_str).unwrap_or("").to_string();
        let presets = angela::mcp_presets::all();
        let Some(info) = presets.iter().find(|s| s.name == name) else {
            let _ = out.json(404, &serde_json::json!({ "ok": false, "error": format!("no MCP server `{name}`") }));
            return;
        };
        let pool = &angela(state.config.port).state.mcp;
        let result = if req.path == "/api/mcp/reconnect" {
            if info.disabled {
                Err(format!("MCP `{name}` is disabled in mcp.json — enable it there, then reconnect"))
            } else {
                pool.disconnect(&name);
                pool.connect_preset(&name, &project_root())
                    .map_err(|e| format!("{e}. Check the command in mcp.json and make sure no other program is already running it, then reconnect"))
            }
        } else {
            pool.disconnect(&name);
            Ok(())
        };
        crate::toolfns::invalidate();
        match result {
            Ok(()) => {
                let _ = out.json(200, &serde_json::json!({ "ok": true }));
            }
            Err(e) => {
                let _ = out.json(502, &serde_json::json!({ "ok": false, "error": e }));
            }
        }
        return;
    }

    let mut areq = ARequest {
        method: req.method.clone(),
        path: req.path.clone(),
        query: req.query.clone(),
        headers: req
            .headers
            .iter()
            .map(|(k, v)| (k.to_ascii_lowercase(), v.clone()))
            .collect(),
        body: pre_processed_body.clone().unwrap_or_else(|| req.body.clone()),
    };
    let chat = req.method == "POST" && req.path == "/api/chat";
    let mut body: Value = if chat { serde_json::from_slice(&req.body).unwrap_or(Value::Null) } else { Value::Null };
    if chat {
        if let Some(u) = crate::auth::current_user(req) {
            if let Some(obj) = body.as_object_mut() {
                obj.insert("from".into(), Value::String(u.name));
            }
            areq.body = serde_json::to_vec(&body).unwrap_or_default();
        }
    }
    let session_id = body.get("sessionId").and_then(Value::as_str).unwrap_or_default().to_string();
    let prompt = body.get("content").and_then(Value::as_str).unwrap_or_default().to_string();
    let baseline = if chat && !session_id.is_empty() {
        chat_messages(&angela(state.config.port).state.store, &session_id)
    } else { Vec::new() };
    let mut sink = DevSink {
        out, streaming: false, ended: false, chat, session_id, prompt, baseline,
        client: crate::vcs::query_value(&req.query, "client"),
        turn_id: None, disconnected: false, port: state.config.port,
        assistant_filter: crate::assistant_text::StreamFilter::default(),
        claim_owner: if req.path == "/api/session/new"
            || (chat && body.get("sessionId").and_then(Value::as_str).unwrap_or("").is_empty())
        {
            Some(actor_id(req))
        } else {
            None
        },
        claim_scope: if req.path == "/api/session/new" {
            let parsed: Value = serde_json::from_slice(&req.body).unwrap_or(Value::Null);
            let team = parsed.get("team").and_then(Value::as_str).unwrap_or("").trim().to_string();
            let activity = parsed.get("activity").and_then(Value::as_str).unwrap_or("").trim().to_string();
            if team.is_empty() || activity.is_empty() {
                None
            } else {
                Some((team, activity))
            }
        } else {
            None
        },
        viewer: crate::auth::current_user(req).map(|u| u.id),
    };
    angela(state.config.port).dispatch(&areq, &mut sink);
    sink.end();
}
