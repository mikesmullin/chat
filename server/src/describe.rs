use std::collections::BTreeMap;
use std::path::Path;
use std::sync::Arc;

use angela::http::{Request as ARequest, ResponseSink};
use serde_json::{json, Map, Value};

pub fn describe(root: &Path, resource: &str, id: &str) -> Result<Option<String>, String> {
    let Some(kind) = canonical(resource) else { return Ok(None) };
    match kind {
        "chat" => chat_detail(root, id),
        "user" => user_detail(root, id),
        "agent" => raw_resource(root, "Agent", id),
        "worker" => worker_detail(root, id),
        "sandbox" => sandbox_detail(root, id),
        "repo" => repo_detail(root, id),
        "worktree" => worktree_detail(root, id),
        "pullreq" => pr_detail(root, id),
        "cron" => cron_detail(root, id),
        "webhook" => webhook_detail(root, id),
        "queue" => queue_detail(root, id),
        "job" => job_detail(root, id),
        "blueprint" => blueprint_detail(root, id),
        "judge" => judge_detail(root, id),
        "si" => si_detail(root, id),
        "bench" => bench_detail(root, id),
        "mcp" => mcp_detail(root, id),
        "cycle" => Ok(None),
        _ => Ok(None),
    }
}

fn canonical(resource: &str) -> Option<&'static str> {
    match resource.to_lowercase().as_str() {
        "chat" | "chats" | "c" => Some("chat"),
        "user" | "users" | "u" => Some("user"),
        "agent" | "agents" | "a" => Some("agent"),
        "sandbox" | "sandboxes" | "sbox" => Some("sandbox"),
        "repo" | "repos" | "r" => Some("repo"),
        "worktree" | "worktrees" | "wt" => Some("worktree"),
        "pullreq" | "pullreqs" | "pr" => Some("pullreq"),
        "cron" | "crons" | "cr" => Some("cron"),
        "webhook" | "webhooks" | "wh" => Some("webhook"),
        "queue" | "queues" | "q" => Some("queue"),
        "job" | "jobs" | "j" => Some("job"),
        "blueprint" | "blueprints" | "bp" => Some("blueprint"),
        "cycle" | "cycles" | "cy" => Some("cycle"),
        "worker" | "workers" | "w" => Some("worker"),
        "judge" | "judges" | "s" => Some("judge"),
        "si" => Some("si"),
        "bench" | "benches" | "b" => Some("bench"),
        "mcp" | "mcps" => Some("mcp"),
        _ => None,
    }
}

fn yaml(value: &Value) -> Result<String, String> {
    serde_yaml::to_string(value).map_err(|e| e.to_string())
}

fn encode(value: &str) -> String {
    let mut out = String::new();
    for byte in value.bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.' | b'~') {
            out.push(byte as char);
        } else {
            out.push_str(&format!("%{byte:02X}"));
        }
    }
    out
}

fn query(params: &[(&str, &str)]) -> String {
    params
        .iter()
        .map(|(key, value)| format!("{}={}", encode(key), encode(value)))
        .collect::<Vec<_>>()
        .join("&")
}

fn cell(value: rusqlite::types::ValueRef<'_>) -> Value {
    match value {
        rusqlite::types::ValueRef::Null => Value::Null,
        rusqlite::types::ValueRef::Integer(v) => json!(v),
        rusqlite::types::ValueRef::Real(v) => json!(v),
        rusqlite::types::ValueRef::Text(v) => json!(String::from_utf8_lossy(v).to_string()),
        rusqlite::types::ValueRef::Blob(v) => json!(String::from_utf8_lossy(v).to_string()),
    }
}

fn row_value(row: &rusqlite::Row<'_>, names: &[String]) -> rusqlite::Result<Value> {
    let mut out = Map::new();
    for (index, name) in names.iter().enumerate() {
        out.insert(name.clone(), cell(row.get_ref(index)?));
    }
    Ok(Value::Object(out))
}

fn select_one(root: &Path, table: &str, column: &str, id: &str) -> Option<Value> {
    let sql = format!("SELECT * FROM {table} WHERE {column} = ?1");
    crate::db::with(root, |c| {
        let mut stmt = c.prepare(&sql).ok()?;
        let names = stmt.column_names().into_iter().map(str::to_string).collect::<Vec<_>>();
        stmt.query_row([id], |row| row_value(row, &names)).ok()
    })
    .ok()
    .flatten()
}

fn select_all(root: &Path, table: &str, column: &str, id: &str) -> Vec<Value> {
    let sql = format!("SELECT * FROM {table} WHERE {column} = ?1");
    crate::db::with(root, |c| -> Option<Vec<Value>> {
        let mut stmt = c.prepare(&sql).ok()?;
        let names = stmt.column_names().into_iter().map(str::to_string).collect::<Vec<_>>();
        let rows = stmt.query_map([id], |row| row_value(row, &names)).ok()?;
        Some(rows.flatten().collect())
    })
    .ok()
    .flatten()
    .unwrap_or_default()
}

fn find_resource(root: &Path, kind: &str, id: &str) -> Option<crate::resources::Resource> {
    crate::resources::kind(root, kind).into_iter().find(|resource| {
        crate::resources::name_of(&resource.doc, &resource.stem()) == id
            || resource.stem() == id
            || resource.doc.get("id").and_then(Value::as_str) == Some(id)
            || resource.doc.get("name").and_then(Value::as_str) == Some(id)
            || resource.path.to_string_lossy() == id
    })
}

fn raw_yaml(resource: &crate::resources::Resource) -> String {
    let text = std::fs::read_to_string(&resource.path).unwrap_or_default();
    let single = crate::jobs::yaml::parse_documents(&text)
        .map(|docs| docs.len() == 1)
        .unwrap_or(false);
    let marked = text.lines().any(|line| line.starts_with("---") || line.starts_with("..."));
    if single && !marked && !text.is_empty() {
        text
    } else {
        crate::resources::doc_yaml(&resource.doc)
    }
}

fn raw_resource(root: &Path, kind: &str, id: &str) -> Result<Option<String>, String> {
    let Some(resource) = find_resource(root, kind, id) else { return Ok(None) };
    Ok(Some(raw_yaml(&resource)))
}

#[derive(Default)]
struct Capture {
    status: u16,
    body: Value,
    rows: Vec<Value>,
}

impl ResponseSink for Capture {
    fn json(&mut self, status: u16, body: &Value) {
        self.status = status;
        self.body = body.clone();
    }
    fn begin_ndjson(&mut self) {
        self.status = 200;
    }
    fn row(&mut self, value: &Value) -> bool {
        self.rows.push(value.clone());
        true
    }
    fn end(&mut self) {
        if self.body.is_null() && !self.rows.is_empty() {
            self.body = Value::Array(self.rows.clone());
        }
    }
}

fn angela_get(server: &angela::serve::Server, path: &str, query: &str) -> Result<Value, String> {
    let request = ARequest {
        method: "GET".to_string(),
        path: path.to_string(),
        query: query.to_string(),
        headers: BTreeMap::new(),
        body: Vec::new(),
    };
    let mut capture = Capture::default();
    server.dispatch(&request, &mut capture);
    if (200..300).contains(&capture.status) {
        Ok(capture.body)
    } else {
        Err(format!("{} {}", capture.status, capture.body))
    }
}

fn chat_detail(root: &Path, id: &str) -> Result<Option<String>, String> {
    let state = angela::serve::AppState::new(root, 0).map_err(|e| e.to_string())?;
    let server = angela::serve::Server::new(Arc::new(state));
    let id = encode(id);
    let session = angela_get(&server, &format!("/api/sessions/{id}"), "")?;
    let view = angela_get(&server, &format!("/api/sessions/{id}/view"), "")?;
    let tree = angela_get(&server, &format!("/api/sessions/{id}/tree"), "")?;
    Ok(Some(yaml(&json!({"session": session, "view": view, "tree": tree}))?))
}

fn device_json(device: angela::identity::Device) -> Value {
    json!({
        "id": device.id,
        "userId": device.user_id,
        "tokenHint": device.token_hint,
        "fingerprint": device.fingerprint,
        "userAgent": device.user_agent,
        "ip": device.ip,
        "createdAt": device.created_at,
        "lastSeenAt": device.last_seen_at,
        "revoked": device.revoked,
    })
}

fn user_detail(root: &Path, id: &str) -> Result<Option<String>, String> {
    let state = angela::serve::AppState::new(root, 0).map_err(|e| e.to_string())?;
    let ident = state.store.identity();
    let user = id
        .parse::<i64>()
        .ok()
        .and_then(|numeric| ident.user_by_id(numeric))
        .or_else(|| ident.user_by_name(id));
    let Some(user) = user else { return Ok(None) };
    let angela::identity::User { id, name, display_name, kind, disabled } = user;
    let admin = id == 1;
    let devices = ident.list_devices(id).into_iter().map(device_json).collect::<Vec<_>>();
    let pats = crate::pats::list(root, id).unwrap_or_default();
    Ok(Some(yaml(&json!({
        "id": id,
        "name": name,
        "displayName": display_name,
        "kind": kind,
        "admin": admin,
        "disabled": disabled,
        "capabilities": ident.capabilities(id),
        "devices": devices,
        "pats": pats,
    }))?))
}

fn sandbox_detail(root: &Path, id: &str) -> Result<Option<String>, String> {
    let sandbox = select_one(root, "session_sandbox", "container_id", id)
        .or_else(|| select_one(root, "session_sandbox", "session_id", id));
    let Some(sandbox) = sandbox else { return Ok(None) };
    let session = sandbox.get("session_id").and_then(Value::as_str).unwrap_or_default();
    let conversation = select_one(root, "conversation", "id", session);
    Ok(Some(yaml(&json!({"sandbox": sandbox, "conversation": conversation}))?))
}

fn repo_detail(root: &Path, id: &str) -> Result<Option<String>, String> {
    let repo = crate::db::with(root, |c| {
        crate::vcs::store::repo_by_id(c, id)
            .or_else(|| crate::vcs::store::repo_by_name(c, id))
            .or_else(|| crate::vcs::store::list_repos(c).into_iter().find(|repo| repo.get("path").and_then(Value::as_str) == Some(id)))
    })
    .ok()
    .flatten();
    let Some(repo) = repo else { return Ok(None) };
    let repo_id = repo.get("id").and_then(Value::as_str).unwrap_or_default().to_string();
    let repo_name = repo.get("name").and_then(Value::as_str).unwrap_or_default().to_string();
    let worktrees = crate::db::with(root, |c| {
        crate::vcs::store::list_worktrees(c)
            .into_iter()
            .filter(|worktree| worktree.get("repoId").and_then(Value::as_str) == Some(repo_id.as_str()))
            .collect::<Vec<_>>()
    })
    .unwrap_or_default();
    let pull_requests = crate::db::with(root, |c| {
        crate::vcs::store::list_all_prs(c, "all", 200)
            .into_iter()
            .filter(|pr| pr.get("repoId").and_then(Value::as_str) == Some(repo_id.as_str()))
            .collect::<Vec<_>>()
    })
    .unwrap_or_default();
    let branches = vcs_get(root, "branches", "", &json!({"repo": repo_name}))?;
    Ok(Some(yaml(&json!({
        "repo": repo,
        "worktrees": worktrees,
        "pullRequests": pull_requests,
        "branches": branches.get("branches").cloned().unwrap_or_default(),
    }))?))
}

fn worktree_detail(root: &Path, id: &str) -> Result<Option<String>, String> {
    let worktree = crate::db::with(root, |c| {
        crate::vcs::store::list_worktrees(c)
            .into_iter()
            .find(|worktree| {
                worktree.get("id").and_then(Value::as_str) == Some(id)
                    || worktree.get("path").and_then(Value::as_str) == Some(id)
            })
    })
    .ok()
    .flatten();
    let Some(worktree) = worktree else { return Ok(None) };
    let repo_id = worktree.get("repoId").and_then(Value::as_str).unwrap_or_default();
    let repo = crate::db::with(root, |c| crate::vcs::store::repo_by_id(c, repo_id)).ok().flatten();
    let session_id = worktree.get("sessionId").and_then(Value::as_str).unwrap_or_default();
    let session = select_one(root, "conversation", "id", session_id);
    Ok(Some(yaml(&json!({"worktree": worktree, "repo": repo, "session": session}))?))
}

fn pr_identity(root: &Path, id: &str) -> Option<(String, i64)> {
    crate::db::with(root, |c| {
        if let Ok(primary) = id.parse::<i64>() {
            if let Some(pr) = crate::vcs::store::get_pr_by_id(c, primary) {
                let repo = pr.get("repo").and_then(Value::as_str)?.to_string();
                let number = pr.get("number")?.as_i64()?;
                return Some((repo, number));
            }
            if let Some(pr) = crate::vcs::store::list_all_prs(c, "all", 200)
                .into_iter()
                .find(|pr| pr.get("number").and_then(Value::as_i64) == Some(primary))
            {
                let repo = pr.get("repo")?.as_str()?.to_string();
                let number = pr.get("number")?.as_i64()?;
                return Some((repo, number));
            }
        }
        let (repo, number) = id.rsplit_once(':').or_else(|| id.rsplit_once('/'))?;
        let number = number.parse::<i64>().ok()?;
        Some((repo.to_string(), number))
    })
    .ok()
    .flatten()
}

fn pr_detail(root: &Path, id: &str) -> Result<Option<String>, String> {
    let Some((repo, number)) = pr_identity(root, id) else { return Ok(None) };
    let body = json!({"repo": repo, "number": number.to_string()});
    let mut detail = vcs_get(root, "pr", "", &body)?;
    let repo_row = crate::db::with(root, |c| crate::vcs::store::repo_by_name(c, &repo)).ok().flatten();
    if let Some(path) = repo_row.as_ref().and_then(|repo| repo.get("path")).and_then(Value::as_str) {
        let number_text = number.to_string();
        let diff = crate::db::with(root, |c| {
            crate::vcs::diff::pr_diff(c, Path::new(path), &repo, &number_text)
        })
        .ok()
        .and_then(|result| result.ok())
        .map(|bytes| String::from_utf8_lossy(&bytes).to_string());
        if let Some(diff) = diff {
            detail["diff"] = json!(diff);
        }
    }
    Ok(Some(yaml(&detail)?))
}

fn cron_detail(root: &Path, id: &str) -> Result<Option<String>, String> {
    let list = crate::automations::list(root);
    if let Some(automation) = list.get("automations").and_then(Value::as_array).into_iter().flatten().find(|automation| {
        let matches = automation.get("id").and_then(Value::as_str) == Some(id)
            || automation.get("name").and_then(Value::as_str) == Some(id);
        let scheduled = automation.get("triggers").and_then(Value::as_array).into_iter().flatten().any(|trigger| {
            trigger.get("provider").and_then(Value::as_str) == Some("schedule")
        });
        matches && scheduled
    }) {
        return Ok(Some(yaml(automation)?));
    }
    raw_resource(root, "Cron", id)
}

fn webhook_detail(root: &Path, id: &str) -> Result<Option<String>, String> {
    if let Some(yaml) = raw_resource(root, "Webhook", id)? {
        return Ok(Some(yaml));
    }
    let list = crate::automations::list(root);
    if let Some(automation) = list.get("automations").and_then(Value::as_array).into_iter().flatten().find(|automation| {
        let matches = automation.get("id").and_then(Value::as_str) == Some(id)
            || automation.get("name").and_then(Value::as_str) == Some(id);
        let webhook = automation.get("triggers").and_then(Value::as_array).into_iter().flatten().any(|trigger| {
            trigger.get("provider").and_then(Value::as_str) == Some("webhook")
        });
        matches && webhook
    }) {
        return Ok(Some(yaml(automation)?));
    }
    Ok(None)
}

fn queue_detail(root: &Path, id: &str) -> Result<Option<String>, String> {
    let item = select_one(root, "queue_items", "id", id);
    let Some(item) = item else { return Ok(None) };
    let conversation_id = item.get("conversation_id").and_then(Value::as_str).unwrap_or_default();
    let conversation = select_one(root, "conversation", "id", conversation_id);
    let store = angela::conv_store::ConvStore::new(root).map_err(|e| e.to_string())?;
    let queue = angela::queue::snapshot(&store, conversation_id);
    Ok(Some(yaml(&json!({"item": item, "conversation": conversation, "queue": queue}))?))
}

fn jobs_get(root: &Path, action: &str, query: &str) -> Result<Value, String> {
    crate::jobs::handle(root, "GET", action, query, &Value::Null)
        .map(|(_, value)| value)
        .map_err(|error| error.message)
}

fn job_detail(root: &Path, id: &str) -> Result<Option<String>, String> {
    let name = if let Ok(numeric) = id.parse::<i64>() {
        let name = crate::db::with(root, |c| crate::jobs::store::job_by_id(c, numeric))
            .ok()
            .flatten()
            .and_then(|job| job.get("name").and_then(Value::as_str).map(str::to_string));
        match name {
            Some(name) => name,
            None => {
                let run = jobs_get(root, "run", &query(&[("id", id), ("journal", "100")]))?;
                return Ok(Some(yaml(&run)?));
            }
        }
    } else {
        id.to_string()
    };
    let job = jobs_get(root, "job", &query(&[("name", &name)]))?;
    let definition = jobs_get(root, "jobfile", &query(&[("name", &name)]))?;
    let runs = jobs_get(root, "runs", &query(&[("job", &name), ("state", "all"), ("limit", "100")]))?;
    Ok(Some(yaml(&json!({
        "job": job.get("job").cloned().unwrap_or(Value::Null),
        "definition": definition,
        "runs": runs.get("runs").cloned().unwrap_or_default(),
    }))?))
}

fn vcs_get(root: &Path, action: &str, query: &str, body: &Value) -> Result<Value, String> {
    crate::vcs::handle(root, "GET", action, query, body, &[], None)
        .map(|(_, value)| value)
        .map_err(|error| error.message)
}

fn factory_get(root: &Path, action: &str, query: &str) -> Result<Value, String> {
    crate::factory::handle(root, "GET", action, query, &Value::Null, None)
        .map(|(_, value)| value)
        .map_err(|error| error.message)
}

fn factories(root: &Path) -> Vec<Value> {
    crate::db::with(root, |c| crate::factory::store::list_factories(c, None)).unwrap_or_default()
}

fn factory_for_id(root: &Path, id: &str) -> Option<Value> {
    factories(root).into_iter().find(|factory| {
        factory.get("id").and_then(Value::as_str) == Some(id)
            || factory.get("slug").and_then(Value::as_str) == Some(id)
            || factory.get("name").and_then(Value::as_str) == Some(id)
    })
}

fn factory_query(factory: &Value) -> String {
    query(&[
        ("team", factory.get("teamId").and_then(Value::as_str).unwrap_or_default()),
        ("slug", factory.get("slug").and_then(Value::as_str).unwrap_or_default()),
    ])
}

fn blueprint_detail(root: &Path, id: &str) -> Result<Option<String>, String> {
    let Some(factory) = factory_for_id(root, id) else { return Ok(None) };
    let view = factory_get(root, "blueprint", &factory_query(&factory))?;
    Ok(Some(yaml(&view)?))
}

fn judge_detail(root: &Path, id: &str) -> Result<Option<String>, String> {
    for factory in factories(root) {
        let scope = query(&[
            ("team", factory.get("teamId").and_then(Value::as_str).unwrap_or_default()),
            ("slug", factory.get("slug").and_then(Value::as_str).unwrap_or_default()),
            ("judge", id),
        ]);
        if let Ok(detail) = factory_get(root, "judge", &scope) {
            return Ok(Some(yaml(&detail)?));
        }
    }
    Ok(None)
}

fn si_detail(root: &Path, id: &str) -> Result<Option<String>, String> {
    let Some(suggestion) = select_one(root, "improvement_suggestions", "id", id) else { return Ok(None) };
    let factory_id = suggestion.get("factory_id").and_then(Value::as_str).unwrap_or_default();
    let factory = crate::db::with(root, |c| crate::factory::store::factory_by_id(c, factory_id)).ok().flatten();
    Ok(Some(yaml(&json!({"suggestion": suggestion, "factory": factory}))?))
}

fn bench_detail(root: &Path, id: &str) -> Result<Option<String>, String> {
    for factory in factories(root) {
        let scope = query(&[
            ("team", factory.get("teamId").and_then(Value::as_str).unwrap_or_default()),
            ("slug", factory.get("slug").and_then(Value::as_str).unwrap_or_default()),
            ("benchmark", id),
        ]);
        if let Ok(detail) = factory_get(root, "benchmark", &scope) {
            return Ok(Some(yaml(&detail)?));
        }
    }
    let Some(run) = select_one(root, "benchmark_runs", "id", id) else { return Ok(None) };
    let factory_id = run.get("factory_id").and_then(Value::as_str).unwrap_or_default();
    let benchmark = run.get("suite_slug").and_then(Value::as_str).unwrap_or_default();
    let factory = crate::db::with(root, |c| crate::factory::store::factory_by_id(c, factory_id)).ok().flatten();
    if let Some(factory) = factory {
        let scope = query(&[
            ("team", factory.get("teamId").and_then(Value::as_str).unwrap_or_default()),
            ("slug", factory.get("slug").and_then(Value::as_str).unwrap_or_default()),
            ("benchmark", benchmark),
        ]);
        if let Ok(mut detail) = factory_get(root, "benchmark", &scope) {
            detail["selectedRun"] = run.clone();
            return Ok(Some(yaml(&detail)?));
        }
        return Ok(Some(yaml(&json!({"run": run, "factory": factory}))?));
    }
    Ok(Some(yaml(&json!({"run": run}))?))
}

fn mcp_detail(root: &Path, id: &str) -> Result<Option<String>, String> {
    let info = angela::mcp_presets::all().into_iter().find(|info| info.name == id).map(|info| {
        json!({"name": info.name, "description": info.description, "disabled": info.disabled})
    });
    let scopes = crate::mcps_yaml::load(root)
        .into_iter()
        .filter(|scope| scope.enabled.iter().any(|name| name == id))
        .map(|scope| json!({"team": scope.team, "activity": scope.activity}))
        .collect::<Vec<_>>();
    let definition = std::fs::read_to_string(angela::mcp_presets::config_path())
        .ok()
        .and_then(|text| serde_json::from_str::<Value>(&text).ok())
        .and_then(|doc| doc.get("mcpServers").and_then(|servers| servers.get(id)).cloned());
    if info.is_none() && definition.is_none() && scopes.is_empty() {
        return Ok(None);
    }
    Ok(Some(yaml(&json!({"name": id, "info": info, "definition": definition, "scopes": scopes}))?))
}

fn worker_detail(root: &Path, id: &str) -> Result<Option<String>, String> {
    if let Some(yaml) = raw_resource(root, "Worker", id)? {
        return Ok(Some(yaml));
    }
    for factory in factories(root) {
        let response = factory_get(root, "workers", &factory_query(&factory))?;
        if let Some(worker) = response.get("workers").and_then(Value::as_array).into_iter().flatten().find(|worker| {
            worker.get("name").and_then(Value::as_str) == Some(id)
                || worker.get("id").and_then(Value::as_str) == Some(id)
        }) {
            return Ok(Some(yaml(worker)?));
        }
    }
    Ok(None)
}
