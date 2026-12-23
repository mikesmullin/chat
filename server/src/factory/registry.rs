use std::path::Path;

use serde_json::{json, Value};
use sha2::{Digest, Sha256};

use crate::err::ApiError;

use super::{defs, grammar, store};

pub fn sha256(text: &str) -> String {
    let mut h = Sha256::new();
    h.update(text.as_bytes());
    format!("{:x}", h.finalize())
}

fn team_for(root: &Path, body: &Value) -> Result<(String, String), ApiError> {
    let slug = body
        .get("team")
        .and_then(Value::as_str)
        .or_else(|| body.get("teamSlug").and_then(Value::as_str))
        .unwrap_or_default()
        .to_string();
    if slug.is_empty() {
        return Err(ApiError::validation("factory actions require a team"));
    }
    store::team_by_slug(root, &slug)
        .map(|t| (t["id"].as_str().unwrap_or_default().to_string(), slug.clone()))
        .ok_or_else(|| ApiError::not_found("team_not_found", format!("team '{slug}' not found")))
}

fn problems_error(message: &str, problems: &[grammar::Problem]) -> ApiError {
    ApiError::validation(message.to_string()).detail(json!({ "problems": store::problems_json(problems) }))
}

fn alias_of(doc: &Value) -> String {
    doc.get("alias").and_then(Value::as_str).unwrap_or_default().trim().to_string()
}

fn alias_taken(root: &Path, team_slug: &str, alias: &str, except_slug: &str) -> Option<String> {
    if alias.is_empty() {
        return None;
    }
    defs::all(root)
        .into_iter()
        .filter(|f| f.team == team_slug && f.slug != except_slug)
        .find(|f| alias_of(&defs::committed(&f.dir).factory()) == alias)
        .map(|f| f.slug)
}

fn checked_tree(root: &Path, team_slug: &str, dir: &Path, except_slug: &str) -> Result<(defs::Tree, Value), ApiError> {
    if !crate::resources::dir_has_kind(dir, "Blueprint") && !crate::resources::dir_has_kind(dir, "Factory") {
        return Err(ApiError::validation(format!("'{}' has no kind: Blueprint document", dir.display())));
    }
    let tree = defs::working(dir);
    let problems = defs::validate_for(root, team_slug, &tree);
    if !problems.is_empty() {
        return Err(problems_error("factory definition does not validate", &problems));
    }
    let doc = tree.factory();
    let alias = alias_of(&doc);
    if let Some(other) = alias_taken(root, team_slug, &alias, except_slug) {
        return Err(problems_error(
            "factory definition does not validate",
            &[grammar::Problem::new("factory.yaml", format!("alias '{alias}' is already used by factory '{other}' in this team"))],
        ));
    }
    Ok((tree, doc))
}

pub fn register(root: &Path, body: &Value) -> Result<Value, ApiError> {
    let (team_id, team_slug) = team_for(root, body)?;
    let dir = match body.get("path").and_then(Value::as_str).filter(|p| !p.trim().is_empty()) {
        Some(p) => std::path::PathBuf::from(p.trim()),
        None => {
            let text = body
                .get("text")
                .and_then(Value::as_str)
                .ok_or_else(|| ApiError::validation("a factory needs a 'path' to its definition folder, or 'text' for a new factory.yaml"))?;
            let doc = grammar::parse_factory_yaml(text)?;
            let name = doc.get("name").and_then(Value::as_str).unwrap_or_default();
            let activity = body.get("activity").and_then(Value::as_str).unwrap_or(&store::slugify(&name)).to_string();
            let dir = defs::factories_root(root).join(&team_slug).join(&activity);
            std::fs::create_dir_all(&dir).map_err(|e| ApiError::internal(e.to_string()))?;
            std::fs::write(dir.join("factory.yaml"), text).map_err(|e| ApiError::internal(e.to_string()))?;
            dir
        }
    };
    let name_doc = grammar::parse_factory_yaml(&std::fs::read_to_string(dir.join("factory.yaml")).unwrap_or_default())?;
    let name = name_doc.get("name").and_then(Value::as_str).unwrap_or_default().to_string();
    if name.is_empty() {
        return Err(ApiError::validation("factory.yaml has no name"));
    }
    let slug = store::slugify(&name);
    let (_tree, doc) = checked_tree(root, &team_slug, &dir, &slug)?;
    defs::ensure_repo(&dir).map_err(ApiError::internal)?;
    let description = doc.get("description").and_then(Value::as_str).unwrap_or_default().to_string();
    let schema_version = doc.get("schemaVersion").and_then(Value::as_str).unwrap_or("v1alpha2").to_string();
    let path = dir.to_string_lossy().to_string();
    let sha = defs::head(&dir).unwrap_or_default();
    let factory = crate::db::with(root, |c| -> Result<Value, ApiError> {
        if let Some(existing) = store::factory_by_slug(c, &team_slug, &slug) {
            let id = existing["id"].as_str().unwrap_or_default().to_string();
            store::update_factory_source(c, &id, "path", Some(&path))?;
            store::update_factory_sha(c, &id, &sha)?;
        } else {
            store::insert_factory(c, &team_id, &name, &slug, &description, "path", Some(&path), &sha, &schema_version)?;
        }
        Ok(store::factory_by_slug(c, &team_slug, &slug).unwrap_or(Value::Null))
    })??;
    crate::factory::intake::schedule_all(root);
    Ok(json!({ "factory": factory }))
}

pub fn set_path(root: &Path, body: &Value) -> Result<Value, ApiError> {
    let (_team_id, team_slug) = team_for(root, body)?;
    let slug = body.get("slug").and_then(Value::as_str).unwrap_or_default().to_string();
    let path = body.get("path").and_then(Value::as_str).unwrap_or_default().trim().to_string();
    if path.is_empty() {
        return Err(ApiError::validation("a factory path is required"));
    }
    let dir = Path::new(&path);
    checked_tree(root, &team_slug, dir, &slug)?;
    defs::ensure_repo(dir).map_err(ApiError::internal)?;
    let sha = defs::head(dir).unwrap_or_default();
    let factory = crate::db::with(root, |c| -> Result<Value, ApiError> {
        let existing = store::factory_by_slug(c, &team_slug, &slug)
            .ok_or_else(|| ApiError::not_found("factory_not_found", format!("factory '{slug}' not found")))?;
        let id = existing["id"].as_str().unwrap_or_default().to_string();
        store::update_factory_source(c, &id, "path", Some(&path)).map_err(ApiError::internal)?;
        store::update_factory_sha(c, &id, &sha).map_err(ApiError::internal)?;
        Ok(store::factory_by_slug(c, &team_slug, &slug).unwrap_or(Value::Null))
    })??;
    crate::factory::intake::schedule_all(root);
    Ok(json!({ "factory": factory }))
}

pub fn list_matching(root: &Path, team: &str, actor: Option<&str>, search: &str) -> Result<Value, ApiError> {
    let needle = search.trim().to_ascii_lowercase();
    crate::db::with(root, |c| {
        let team_slug = if team.is_empty() { None } else { Some(team) };
        let factories: Vec<Value> = store::list_factories(c, team_slug)
            .into_iter()
            .filter(|f| match actor {
                Some(user) if team.is_empty() => store::team_by_slug(root, f["teamSlug"].as_str().unwrap_or_default())
                    .map(|t| store::is_member(c, t["id"].as_str().unwrap_or_default(), user))
                    .unwrap_or(false),
                _ => true,
            })
            .map(|mut f| {
                let dir = std::path::PathBuf::from(f["sourcePath"].as_str().unwrap_or_default());
                let alias = alias_of(&defs::committed(&dir).factory());
                f["alias"] = json!(alias);
                f
            })
            .filter(|f| {
                needle.is_empty()
                    || [f["name"].as_str(), f["slug"].as_str(), f["alias"].as_str()]
                        .iter()
                        .flatten()
                        .any(|v| v.to_ascii_lowercase().contains(&needle))
            })
            .collect();
        Ok(json!({ "factories": factories, "count": factories.len() }))
    })?
}

pub fn get(root: &Path, team: &str, slug: &str) -> Result<Value, ApiError> {
    let f = defs::resolve(root, team, slug)?;
    let tree = defs::committed(&f.dir);
    let factory = crate::db::with(root, |c| store::factory_by_slug(c, team, slug))?.unwrap_or(Value::Null);
    let files: Vec<Value> = tree.files.keys().map(|p| json!({ "path": p, "kind": grammar::classify(p).0 })).collect();
    Ok(json!({ "factory": factory, "sha": tree.sha, "files": files, "alias": alias_of(&tree.factory()) }))
}

pub fn remove(root: &Path, body: &Value) -> Result<Value, ApiError> {
    let (_team_id, team_slug) = team_for(root, body)?;
    let slug = body.get("slug").and_then(Value::as_str).unwrap_or_default().to_string();
    let run_ids: Vec<i64> = crate::db::with(root, |c| -> Result<Vec<i64>, ApiError> {
        let id = store::factory_id(c, &team_slug, &slug)
            .ok_or_else(|| ApiError::not_found("factory_not_found", format!("factory '{slug}' not found")))?;
        let ids: Vec<i64> = c
            .prepare("SELECT id FROM runs WHERE factory_id = ?1")
            .and_then(|mut st| st.query_map([&id], |r| r.get::<_, i64>(0)).map(|it| it.flatten().collect()))
            .unwrap_or_default();
        store::delete_factory(c, &id)?;
        Ok(ids)
    })??;
    crate::artifacts::cleanup_runs(root, &run_ids);
    Ok(json!({ "deleted": slug }))
}

pub fn set_enabled(root: &Path, body: &Value) -> Result<Value, ApiError> {
    let (_team_id, team_slug) = team_for(root, body)?;
    let slug = body.get("slug").and_then(Value::as_str).unwrap_or_default().to_string();
    let enabled = body.get("enabled").and_then(Value::as_bool).unwrap_or(true);
    crate::db::with(root, |c| {
        let id = store::factory_id(c, &team_slug, &slug)
            .ok_or_else(|| ApiError::not_found("factory_not_found", format!("factory '{slug}' not found")))?;
        store::set_factory_enabled(c, &id, enabled)?;
        Ok(json!({ "factory": store::factory_by_slug(c, &team_slug, &slug) }))
    })?
}

pub fn files(root: &Path, team: &str, slug: &str) -> Result<Value, ApiError> {
    let f = defs::resolve(root, team, slug)?;
    let tree = defs::working(&f.dir);
    let dirty = defs::dirty(&f.dir);
    let problems = defs::validate_for(root, team, &tree);
    let factory = crate::db::with(root, |c| store::factory_by_slug(c, team, slug))?.unwrap_or(Value::Null);
    let out: Vec<Value> = tree
        .files
        .iter()
        .map(|(path, text)| {
            json!({
                "path": path,
                "sha": sha256(text),
                "content": text,
                "kind": grammar::classify(path).0,
                "dirty": dirty.iter().any(|d| d == path),
                "problems": problems.iter().filter(|p| p.path == *path).map(|p| p.message.clone()).collect::<Vec<_>>(),
            })
        })
        .collect();
    let deleted: Vec<&String> = dirty.iter().filter(|d| !tree.files.contains_key(*d)).collect();
    Ok(json!({
        "factory": factory,
        "files": out,
        "head": defs::head(&f.dir),
        "dirty": dirty,
        "deleted": deleted,
        "problems": store::problems_json(&problems),
    }))
}

pub fn read_file(root: &Path, team: &str, slug: &str, path: &str) -> Result<Value, ApiError> {
    let f = defs::resolve(root, team, slug)?;
    let rel = defs::safe_rel(path)?;
    let text = std::fs::read_to_string(f.dir.join(&rel))
        .map_err(|_| ApiError::not_found("file_not_found", format!("'{path}' not found")))?;
    Ok(json!({ "path": rel, "sha": sha256(&text), "content": text }))
}

pub fn write_file(root: &Path, body: &Value) -> Result<Value, ApiError> {
    let (_team_id, team_slug) = team_for(root, body)?;
    let slug = body.get("slug").and_then(Value::as_str).unwrap_or_default().to_string();
    let path = body.get("path").and_then(Value::as_str).unwrap_or_default().to_string();
    let content = body.get("content").and_then(Value::as_str).unwrap_or_default().to_string();
    let f = defs::resolve(root, &team_slug, &slug)?;
    if grammar::classify(&path).0 == "unrelated" {
        return Err(ApiError::validation(format!("'{path}' is not a definition file path")));
    }
    defs::write(&f.dir, &path, &content)?;
    let tree = defs::working(&f.dir);
    let problems = defs::validate_for(root, &team_slug, &tree);
    Ok(json!({
        "path": path,
        "sha": sha256(&content),
        "saved": true,
        "committed": false,
        "problems": store::problems_json(&problems),
    }))
}

pub fn delete_file(root: &Path, body: &Value) -> Result<Value, ApiError> {
    let (_team_id, team_slug) = team_for(root, body)?;
    let slug = body.get("slug").and_then(Value::as_str).unwrap_or_default().to_string();
    let path = body.get("path").and_then(Value::as_str).unwrap_or_default().to_string();
    let f = defs::resolve(root, &team_slug, &slug)?;
    defs::remove(&f.dir, &path)?;
    Ok(json!({ "deleted": path }))
}

pub fn commit(root: &Path, body: &Value, actor: &str) -> Result<Value, ApiError> {
    let (_team_id, team_slug) = team_for(root, body)?;
    let slug = body.get("slug").and_then(Value::as_str).unwrap_or_default().to_string();
    let message = body.get("message").and_then(Value::as_str).unwrap_or_default().trim().to_string();
    if message.is_empty() {
        return Err(ApiError::validation("a commit message is required"));
    }
    let push = body.get("push").and_then(Value::as_bool).unwrap_or(false);
    let f = defs::resolve(root, &team_slug, &slug)?;
    checked_tree(root, &team_slug, &f.dir, &slug)?;
    defs::ensure_repo(&f.dir).map_err(ApiError::internal)?;
    let out = defs::commit(&f.dir, &message, actor, push).map_err(ApiError::validation)?;
    let sha = defs::head(&f.dir).unwrap_or_default();
    let _ = crate::db::with(root, |c| store::update_factory_sha(c, &f.id, &sha));
    crate::factory::intake::schedule_all(root);
    Ok(out)
}

pub fn discard(root: &Path, body: &Value) -> Result<Value, ApiError> {
    let (_team_id, team_slug) = team_for(root, body)?;
    let slug = body.get("slug").and_then(Value::as_str).unwrap_or_default().to_string();
    let f = defs::resolve(root, &team_slug, &slug)?;
    let committed = defs::committed(&f.dir);
    let working = defs::working(&f.dir);
    for p in working.files.keys() {
        if !committed.files.contains_key(p) {
            defs::remove(&f.dir, p)?;
        }
    }
    for (p, t) in committed.files.iter() {
        if working.get(p) != Some(t.as_str()) {
            defs::write(&f.dir, p, t)?;
        }
    }
    Ok(json!({ "discarded": true, "head": defs::head(&f.dir) }))
}

pub fn runs(root: &Path, team: &str, slug: &str) -> Result<Value, ApiError> {
    super::run::prune_orphans(root);
    crate::db::with(root, |c| {
        let factory = store::factory_by_slug(c, team, slug)
            .ok_or_else(|| ApiError::not_found("factory_not_found", format!("factory '{slug}' not found")))?;
        let id = factory["id"].as_str().unwrap_or_default().to_string();
        let mut rows: Vec<Value> = crate::jobs::store::factory_runs(c, &id, 200)
            .into_iter()
            .map(|r| {
                let rid = r["id"].as_i64().unwrap_or(0);
                let stages = crate::jobs::store::stage_rows(c, rid);
                let task_current: String = c
                    .query_row(
                        "SELECT stage_path FROM run_tasks WHERE run_id = ?1 AND state = 'running' ORDER BY id DESC LIMIT 1",
                        rusqlite::params![rid],
                        |r| r.get::<_, String>(0),
                    )
                    .unwrap_or_default();
                let current = if !task_current.is_empty() {
                    task_current
                } else {
                    stages
                        .iter()
                        .filter(|s| matches!(s["state"].as_str(), Some("running" | "blocked" | "provisioning")))
                        .map(|s| s["name"].as_str().unwrap_or_default().to_string())
                        .next()
                        .unwrap_or_default()
                };
                let mut sessions: Vec<String> = stages.iter().filter_map(|s| s["sessionId"].as_str().map(str::to_string)).collect();
                let run_session = r["sessionId"].as_str().unwrap_or_default().to_string();
                if !run_session.is_empty() {
                    sessions.push(run_session.clone());
                }
                let phase = match r["state"].as_str().unwrap_or_default() {
                    "blocked" => "blocked",
                    "success" => "complete",
                    "failure" | "aborted" => "failed",
                    _ => "running",
                };
                json!({
                    "kind": "run",
                    "key": format!("run:{}", r["id"]),
                    "phase": phase,
                    "runId": r["id"],
                    "number": r["number"],
                    "title": r["title"].as_str().filter(|t| !t.is_empty()).map(str::to_string).unwrap_or_else(|| format!("Run #{}", r["number"])),
                    "prompt": r["env"].get("RUN_REQUEST").and_then(Value::as_str).unwrap_or(""),
                    "status": r["state"],
                    "runState": r["state"],
                    "source": r["triggerSource"],
                    "createdBy": r["createdBy"],
                    "definitionSha": r["definitionSha"],
                    "currentStage": current,
                    "sessionId": run_session,
                    "sessions": sessions,
                    "createdAt": r["createdAt"],
                    "updatedAt": r["updatedAt"],
                    "jobName": r["jobName"],
                    "runNumber": r["number"],
                })
            })
            .collect();
        let owned: std::collections::HashSet<String> = rows
            .iter()
            .filter_map(|r| r["sessionId"].as_str().map(str::to_string))
            .collect();
        let mut tasks: std::collections::HashSet<String> = rows
            .iter()
            .flat_map(|r| r["sessions"].as_array().cloned().unwrap_or_default())
            .filter_map(|s| s.as_str().map(str::to_string))
            .collect();
        if let Ok(mut st) = c.prepare("SELECT session_id FROM run_tasks WHERE session_id IS NOT NULL") {
            if let Ok(it) = st.query_map([], |r| r.get::<_, String>(0)) {
                tasks.extend(it.flatten());
            }
        }
        rows.extend(
            store::runs_for_factory(c, &id)
                .into_iter()
                .filter(|s| {
                    let sid = s["sessionId"].as_str().unwrap_or_default();
                    if owned.contains(sid) {
                        return false;
                    }
                    tasks.contains(sid)
                        || store::session_kind(s["storedTitle"].as_str().unwrap_or_default()).is_some()
                })
                .map(|mut s| {
                    let phase = match s["status"].as_str().unwrap_or_default() {
                        "running" | "tool_call" | "queued" => "running",
                        "error" => "failed",
                        _ => "complete",
                    };
                    s["kind"] = json!("session");
                    s["task"] = json!(tasks.contains(s["sessionId"].as_str().unwrap_or_default()));
                    if let Some(kind) = store::session_kind(s["storedTitle"].as_str().unwrap_or_default()) {
                        s["sessionKind"] = json!(kind);
                    }
                    s["key"] = json!(format!("session:{}", s["sessionId"].as_str().unwrap_or_default()));
                    s["phase"] = json!(phase);
                    s
                }),
        );
        rows.sort_by(|a, b| b["updatedAt"].as_str().cmp(&a["updatedAt"].as_str()));
        Ok(json!({ "runs": rows, "count": rows.len() }))
    })?
}

pub fn attach(root: &Path, body: &Value) -> Result<Value, ApiError> {
    let (team_id, team_slug) = team_for(root, body)?;
    let slug = body.get("slug").and_then(Value::as_str).unwrap_or_default().to_string();
    let session = body.get("session").and_then(Value::as_str).unwrap_or_default().to_string();
    if session.is_empty() {
        return Err(ApiError::validation("session-attach needs a session"));
    }
    crate::db::with(root, |c| {
        let factory = store::factory_by_slug(c, &team_slug, &slug)
            .ok_or_else(|| ApiError::not_found("factory_not_found", format!("factory '{slug}' not found")))?;
        let id = factory["id"].as_str().unwrap_or_default().to_string();
        store::attach_session(c, &id, &team_id, &session)?;
        Ok(json!({ "attached": session, "factory": slug }))
    })?
}

/// One node of a blueprint, at any nesting depth.
struct StageNode {
    path: String,
    id: String,
    title: String,
    worker: String,
    prompt: String,
    prompt_text: String,
    gates: Vec<Value>,
    scope: bool,
    nested: i64,
    reserved: bool,
}

fn reserved_node(prefix: &str, kind: &str, worker: &str) -> StageNode {
    StageNode {
        path: if prefix.is_empty() {
            kind.to_string()
        } else {
            format!("{prefix}/{kind}")
        },
        id: kind.to_string(),
        title: if kind == "start" { "Start" } else { "End" }.to_string(),
        worker: worker.to_string(),
        prompt: String::new(),
        prompt_text: String::new(),
        gates: Vec::new(),
        scope: false,
        nested: 0,
        reserved: true,
    }
}

/// `to:` targets resolve inside the stage's own scope first, then at the top.
fn resolve_target(from_path: &str, target: &str, known: &[StageNode]) -> String {
    let scope = match from_path.rsplit_once('/') {
        Some((s, _)) => s,
        None => "",
    };
    if !scope.is_empty() {
        let local = format!("{scope}/{target}");
        if known.iter().any(|n| n.path == local) {
            return local;
        }
    }
    if known.iter().any(|n| n.path == target) {
        return target.to_string();
    }
    if !scope.is_empty() {
        return format!("{scope}/{target}");
    }
    target.to_string()
}

fn push_targets(entry: &Value, from: &str, known: &[StageNode], out: &mut Vec<Value>) {
    match entry {
        Value::String(target) => out.push(json!({
            "from": from,
            "to": resolve_target(from, target, known),
            "when": "",
        })),
        Value::Array(list) => {
            for e in list {
                if let Some(target) = e.get("stage").and_then(Value::as_str) {
                    out.push(json!({
                        "from": from,
                        "to": resolve_target(from, target, known),
                        "when": e.get("when").and_then(Value::as_str).unwrap_or_default(),
                    }));
                }
            }
        }
        _ => {}
    }
}

/// Walk every scope: it contributes its reserved `Start`/`End`, its stages, and
/// then recurses into inline scopes.
fn collect_stages(tree: &defs::Tree, stages: &Value, prefix: &str, worker: &str, out: &mut Vec<StageNode>) {
    out.push(reserved_node(prefix, "start", worker));
    out.push(reserved_node(prefix, "end", worker));
    let Some(map) = stages.as_object() else { return };
    let mut names: Vec<&String> = map.keys().collect();
    names.sort();
    for name in names {
        let stage = &map[name];
        let path = if prefix.is_empty() {
            name.clone()
        } else {
            format!("{prefix}/{name}")
        };
        let nested = stage.get("stages").and_then(Value::as_object);
        let gates: Vec<Value> = stage
            .get("gates")
            .and_then(Value::as_object)
            .map(|g| g.keys().map(|k| json!(k)).collect())
            .unwrap_or_default();
        let stage_worker = stage
            .get("worker")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_string();
        out.push(StageNode {
            path: path.clone(),
            id: name.clone(),
            title: stage
                .get("displayName")
                .and_then(Value::as_str)
                .unwrap_or(name)
                .to_string(),
            worker: stage_worker.clone(),
            prompt: match stage.get("prompt") {
                Some(Value::String(p)) => p.clone(),
                Some(Value::Object(m)) => m.get("file").and_then(Value::as_str).unwrap_or_default().to_string(),
                _ => String::new(),
            },
            prompt_text: super::plan::prompt_text(tree, stage),
            gates,
            scope: nested.is_some(),
            nested: nested.map(|m| m.len() as i64).unwrap_or(0),
            reserved: false,
        });
        if let Some(nested) = nested {
            collect_stages(tree, &Value::Object(nested.clone()), &path, &stage_worker, out);
        }
    }
}

/// Edges for one scope: out of its `Start` (the scope's `start.to`, or the
/// blueprint's own `start` at the root), the stages' own `to`, and out of the
/// scope's `End` through the scope stage's `to`. A scope is a container, so it
/// is never routed *through* — its End carries the exit.
fn scope_edges(
    stages: &Value,
    prefix: &str,
    start_entry: Option<&Value>,
    scope_stage: Option<&Value>,
    known: &[StageNode],
    out: &mut Vec<Value>,
) {
    let start_path = if prefix.is_empty() {
        "start".to_string()
    } else {
        format!("{prefix}/start")
    };
    let end_path = if prefix.is_empty() {
        "end".to_string()
    } else {
        format!("{prefix}/end")
    };
    if let Some(entry) = start_entry {
        let to = entry.get("to").unwrap_or(entry);
        push_targets(to, &start_path, known, out);
    }
    if let Some(scope_stage) = scope_stage {
        // Entering the scope means entering its own Start…
        out.push(json!({ "from": prefix, "to": start_path, "when": "" }));
        // …and leaving it means its End takes the scope's `to`.
        if let Some(to) = scope_stage.get("to") {
            push_targets(to, &end_path, known, out);
        }
    }
    let Some(map) = stages.as_object() else { return };
    let mut names: Vec<&String> = map.keys().collect();
    names.sort();
    for name in names {
        let stage = &map[name];
        let path = if prefix.is_empty() {
            name.clone()
        } else {
            format!("{prefix}/{name}")
        };
        let is_scope = stage.get("stages").is_some();
        if !is_scope {
            if let Some(to) = stage.get("to") {
                push_targets(to, &path, known, out);
            }
        }
        if let Some(nested) = stage.get("stages") {
            scope_edges(
                nested,
                &path,
                stage.get("start"),
                Some(stage),
                known,
                out,
            );
        }
    }
}

/// Runs that passed through a stage. `run_stages` keys stages by their leaf
/// name (the scheduler flattens scopes), so the join is on the leaf.
fn stage_runs(root: &Path, factory_id: &str, stage: &str) -> (i64, Vec<Value>) {
    crate::db::with(root, |c| {
        let Ok(mut stmt) = c.prepare(
            "SELECT rs.state, COALESCE(rs.started_at, ''), r.id, r.number, COALESCE(r.title, r.name),
                    COALESCE(NULLIF(r.session_id, ''), cv.id, ''), COALESCE(cv.title, '')
             FROM run_stages rs
             JOIN runs r ON r.id = rs.run_id
             LEFT JOIN conversation cv ON cv.id = rs.session_id
             WHERE rs.name = ?1 AND r.factory_id = ?2
             ORDER BY COALESCE(rs.started_at, '') DESC",
        ) else {
            return (0, Vec::new());
        };
        let rows: Vec<Value> = stmt
            .query_map(rusqlite::params![stage, factory_id], |row| {
                let number: Option<i64> = row.get(3)?;
                let run_title: String = row.get(4)?;
                Ok(json!({
                    "state": row.get::<_, String>(0)?,
                    "startedAt": row.get::<_, String>(1)?,
                    "runId": row.get::<_, i64>(2)?,
                    "number": number,
                    "job": run_title,
                    "sessionId": row.get::<_, String>(5)?,
                    "title": format!("{run_title} #{}", number.unwrap_or(0)),
                }))
            })
            .map(|it| it.flatten().collect::<Vec<Value>>())
            .unwrap_or_default();
        let total = rows.len() as i64;
        (total, rows.into_iter().take(6).collect())
    })
    .unwrap_or((0, Vec::new()))
}

pub fn graph_state(root: &Path, team: &str, slug: &str, state: Option<&Value>) -> Result<Value, ApiError> {
    let f = defs::resolve(root, team, slug)?;
    let file = f.dir.join("state.json");
    if let Some(value) = state {
        if !value.is_object() {
            return Err(ApiError::validation("graph state must be an object"));
        }
        let content = serde_json::to_string_pretty(value).map_err(|e| ApiError::internal(e.to_string()))?;
        std::fs::write(&file, &content).map_err(|e| ApiError::internal(e.to_string()))?;
        return Ok(value.clone());
    }
    Ok(std::fs::read_to_string(&file).ok().and_then(|s| serde_json::from_str(&s).ok()).unwrap_or(json!({})))
}

pub fn run_stage_states(root: &Path, run_id: i64) -> std::collections::HashMap<String, String> {
    let mut out = std::collections::HashMap::new();
    let rows = crate::db::with(root, |c| crate::jobs::store::stage_rows(c, run_id)).unwrap_or_default();
    let mut latest: std::collections::HashMap<String, (i64, String)> = std::collections::HashMap::new();
    for row in rows {
        let name = row["name"].as_str().unwrap_or_default().to_string();
        if name.is_empty() {
            continue;
        }
        let state = row["state"].as_str().unwrap_or("idle").to_string();
        let pos = row["position"].as_i64().unwrap_or(0);
        let rank = match state.as_str() {
            "success" => 3,
            "failure" | "fail" => 2,
            "blocked" => 1,
            _ => 0,
        };
        let entry = latest.entry(name).or_insert((-1, "idle".to_string()));
        if pos >= entry.0 || rank > 0 {
            *entry = (pos, state);
        }
    }
    for (name, (_, state)) in latest {
        out.insert(name.clone(), state);
    }
    out
}

pub fn stage_task_sessions(tasks: &[Value], path: &str) -> Vec<Value> {
    tasks.iter().filter(|task| task["stage"].as_str() == Some(path))
        .filter(|task| task["sessionId"].as_str().is_some_and(|s| !s.is_empty()))
        .map(|task| json!({
            "runId": task["runId"], "sessionId": task["sessionId"],
            "title": task["stageTitle"], "state": task["state"],
            "startedAt": task["startedAt"]
        })).collect()
}

pub fn question_node(root: &Path, run_id: i64, session: &str, tasks: &[Value]) -> Option<String> {
    let ask_session: Option<String> = crate::db::with(root, |c| {
        c.query_row(
            "SELECT session_id FROM asks WHERE status = 'pending' AND (run_id = ?1 OR session_id = ?2 OR session_id IN (SELECT session_id FROM run_tasks WHERE run_id = ?1)) ORDER BY created_at DESC LIMIT 1",
            rusqlite::params![run_id, session],
            |r| r.get::<_, String>(0),
        )
        .ok()
    })
    .ok()
    .flatten();
    let ask_session = ask_session?;
    if ask_session == session {
        return Some("start".to_string());
    }
    if let Some(task) = tasks.iter().rev().find(|task| task["sessionId"].as_str() == Some(ask_session.as_str())) {
        let stage = task["stage"].as_str().unwrap_or_default();
        if !stage.is_empty() {
            return Some(stage.to_string());
        }
    }
    let stage = crate::db::with(root, |c| {
        c.query_row(
            "SELECT name FROM run_stages WHERE run_id = ?1 AND session_id = ?2 LIMIT 1",
            rusqlite::params![run_id, ask_session],
            |r| r.get::<_, String>(0),
        )
        .ok()
    })
    .ok()
    .flatten();
    stage.or_else(|| Some("start".to_string()))
}

pub fn blueprint_view(root: &Path, team: &str, slug: &str, run_session: Option<&str>) -> Result<Value, ApiError> {
    let mut view = blueprint(root, team, slug)?;
    let harness_url = crate::harness::endpoint()
        .and_then(|url| url.strip_suffix("/mcp").map(str::to_string))
        .unwrap_or_default();
    view["harnessUrl"] = json!(harness_url.trim_end_matches('/'));
    let Some(run_ref) = run_session.filter(|s| !s.is_empty()) else {
        view["run"] = Value::Null;
        return Ok(view);
    };
    let run = crate::db::with(root, |c| {
        if let Some(run) = crate::jobs::store::run_for_session(c, run_ref) {
            return Some(run);
        }
        run_ref.parse::<i64>().ok().and_then(|id| crate::jobs::store::run_by_id(c, id))
    })
    .ok()
    .flatten();
    let Some(run) = run else {
        view["run"] = Value::Null;
        return Ok(view);
    };
    let run_id = run["id"].as_i64().unwrap_or(0);
    let session = run["sessionId"].as_str().filter(|s| !s.is_empty()).unwrap_or(run_ref).to_string();
    let states = run_stage_states(root, run_id);
    let tasks = super::tasks::tasks(root, run_id);
    let ask_stage = question_node(root, run_id, &session, &tasks);
    let mut running_task: Option<Value> = None;
    let mut latest_task: std::collections::HashMap<String, Value> = std::collections::HashMap::new();
    for task in &tasks {
        let path = task["stage"].as_str().unwrap_or_default().to_string();
        if path.is_empty() {
            continue;
        }
        latest_task.insert(path.rsplit('/').next().unwrap_or(&path).to_string(), task.clone());
        if task["state"] == "running" {
            running_task = Some(task.clone());
        }
    }
    if let Some(nodes) = view.get_mut("nodes").and_then(Value::as_array_mut) {
        for node in nodes.iter_mut() {
            let path = node["path"].as_str().unwrap_or_default().to_string();
            let leaf = path.rsplit('/').next().unwrap_or(&path).to_string();
            let sessions = stage_task_sessions(&tasks, &path);
            node["runCount"] = json!(sessions.len());
            node["runs"] = json!(sessions);
            let state = node["reserved"].as_bool().unwrap_or(false)
                .then(|| {
                    if leaf == "end" && run["state"] == "success" { Some("success".to_string()) } else { None }
                })
                .flatten()
                .or_else(|| states.get(&path).cloned())
                .or_else(|| states.get(&leaf).cloned());
            node["state"] = match &state {
                Some(s) => json!(s),
                None if path.starts_with("start") => json!("success"),
                None => json!("idle"),
            };
            let task = latest_task.get(&leaf);
            node["retryable"] = json!(task.is_some() && leaf != "end");
            node["lastPrompt"] = task.map(|t| t["prompt"].clone()).unwrap_or(Value::Null);
            node["taskId"] = task.map(|t| t["id"].clone()).unwrap_or(Value::Null);
            node["question"] = json!(ask_stage.as_deref().is_some_and(|s| s == path || s.rsplit('/').next() == Some(leaf.as_str())));
        }
    }
    view["run"] = json!({
        "id": run_id,
        "number": run["number"],
        "title": run["title"],
        "state": run["state"],
        "error": run["error"],
        "runId": run_id,
        "sessionId": session,
        "live": matches!(run["state"].as_str(), Some("queued" | "running" | "blocked" | "posting" | "stopping")),
        "currentStage": running_task.as_ref().and_then(|t| t["stage"].as_str()).map(str::to_string),
        "askStage": ask_stage,
        "request": run["env"].get("RUN_REQUEST").and_then(Value::as_str).unwrap_or(""),
        "startedAt": run["startedAt"],
    });
    Ok(view)
}

pub fn blueprint(root: &Path, team: &str, slug: &str) -> Result<Value, ApiError> {
    let f = defs::resolve(root, team, slug)?;
    let tree = defs::committed(&f.dir);
    let factory_id = f.id.clone();
    let doc = tree.factory();
    let blueprint = doc.get("blueprint").cloned().unwrap_or(Value::Null);
    let stages = blueprint.get("stages").cloned().unwrap_or(Value::Null);

    let mut known: Vec<StageNode> = Vec::new();
    let root_worker = blueprint
        .get("worker")
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_string();
    collect_stages(&tree, &stages, "", &root_worker, &mut known);
    let mut edges: Vec<Value> = Vec::new();
    let root_start = blueprint.get("start").cloned();
    scope_edges(&stages, "", root_start.as_ref(), None, &known, &mut edges);
    let start = "start".to_string();

    let nodes: Vec<Value> = known
        .iter()
        .map(|n| {
            let (run_count, runs) = if n.scope || n.reserved {
                (0, Vec::new())
            } else {
                stage_runs(root, &factory_id, &n.id)
            };
            json!({
                "id": n.id,
                "path": n.path,
                "title": n.title,
                "worker": n.worker,
                "prompt": n.prompt,
                "promptText": n.prompt_text.clone(),
                "gates": n.gates,
                "scope": n.scope,
                "reserved": n.reserved,
                "nested": n.nested,
                "runCount": run_count,
                "runs": runs,
            })
        })
        .collect();

    // Edges carry their endpoints' display titles so the inspector does not
    // have to guess scope-qualified names.
    let title_of = |path: &str| -> String {
        known
            .iter()
            .find(|n| n.path == path)
            .map(|n| n.title.clone())
            .unwrap_or_else(|| path.to_string())
    };
    let edges: Vec<Value> = edges
        .into_iter()
        .map(|e| {
            let from = e["from"].as_str().unwrap_or_default();
            let to = e["to"].as_str().unwrap_or_default();
            json!({
                "from": from,
                "to": to,
                "when": e["when"],
                "fromTitle": title_of(from),
                "toTitle": title_of(to),
                "fromScope": from.rsplit_once('/').map(|(s, _)| s.to_string()).unwrap_or_default(),
                "toScope": to.rsplit_once('/').map(|(s, _)| s.to_string()).unwrap_or_default(),
            })
        })
        .collect();

    let workers: Vec<Value> = {
        let mut seen: Vec<String> = Vec::new();
        for n in &known {
            if !n.worker.is_empty() && !seen.contains(&n.worker) {
                seen.push(n.worker.clone());
            }
        }
        seen.into_iter().map(Value::String).collect()
    };
    let mut worker_styles = serde_json::Map::new();
    for worker in &workers {
        let Some(worker) = worker.as_str() else { continue };
        if worker.is_empty() || !worker.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_') { continue; }
        let style_doc = crate::agents_files::worker_for_team(root, team, worker).map(|r| r.doc);
        if let Some(doc) = style_doc.as_ref() {
            let spec = doc.get("spec").unwrap_or(doc);
            let mut style = serde_json::Map::new();
            for field in ["accentColor", "icon"] {
                if let Some(value) = spec.get(field).and_then(Value::as_str) {
                    style.insert(field.to_string(), json!(value));
                }
            }
            if !style.is_empty() { worker_styles.insert(worker.to_string(), Value::Object(style)); }
        }
    }
    let run_total: i64 = nodes
        .iter()
        .filter_map(|n| n["runCount"].as_i64())
        .sum();

    Ok(json!({
        "nodes": nodes,
        "graphState": graph_state(root, team, slug, None)?,
        "edges": edges,
        "start": start,
        "workers": workers,
        "workerStyles": worker_styles,
        "runCount": run_total,
        "gatedRuns": 0,
    }))
}

/// Runners are the definition's sandbox classes: a runner names the container
/// image (and shape) a stage's run is instantiated from.
pub fn runners(root: &Path, team: &str, slug: &str) -> Result<Value, ApiError> {
    let f = defs::resolve(root, team, slug)?;
    let files = defs::committed(&f.dir).list();
        let mut out: Vec<Value> = Vec::new();
    for (path, text) in files {
        let name = match path.strip_prefix("runners/") {
            Some(rest) if rest.ends_with(".yaml") && !rest.contains('/') => {
                rest.trim_end_matches(".yaml").to_string()
            }
            _ => continue,
        };
        let doc = crate::jobs::yaml::parse(&text).unwrap_or(Value::Null);
        let image = doc
            .pointer("/platform/linux/dockerImage")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_string();
        let os = doc
            .pointer("/platform/os")
            .and_then(Value::as_str)
            .unwrap_or_default();
        let arch = doc
            .pointer("/platform/arch")
            .and_then(Value::as_str)
            .unwrap_or_default();
        out.push(json!({
            "name": name,
            "path": path,
            "description": doc.get("description").and_then(Value::as_str).unwrap_or_default(),
            "image": image,
            "os": os,
            "arch": arch,
            "shape": doc.get("instanceShape").cloned().unwrap_or(Value::Null),
        }));
    }
    out.sort_by(|a, b| a["name"].as_str().cmp(&b["name"].as_str()));
    Ok(json!({ "runners": out, "count": out.len() }))
}

pub fn list_webhooks(root: &Path, team: &str, slug: &str) -> Result<Value, ApiError> {
    let f = defs::resolve(root, team, slug)?;
    Ok(super::intake::list_webhooks(root, &f))
}

pub fn run_detail(root: &Path, team: &str, session: &str) -> Result<Value, ApiError> {
    let (run, stages, journal) = crate::db::with(root, |c| -> Result<(Value, Vec<Value>, Vec<(String, String, String, Value)>), ApiError> {
        let Some(run) = crate::jobs::store::run_for_session(c, session) else {
            return Ok((Value::Null, Vec::new(), Vec::new()));
        };
        let id = run["id"].as_i64().unwrap_or(0);
        let stages = crate::jobs::store::stage_rows(c, id);
        let mut stmt = c
            .prepare(
                "SELECT COALESCE(stage_name, ''), kind, created_at, data FROM journal_entries
                 WHERE run_id = ?1 AND kind IN ('stage_start', 'stage_end', 'llm') ORDER BY id",
            )
            .map_err(|e| ApiError::internal(e.to_string()))?;
        let journal = stmt
            .query_map([id], |r| {
                Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?, r.get::<_, String>(2)?, crate::db::parse_json(&r.get::<_, String>(3)?)))
            })
            .map(|it| it.flatten().collect())
            .unwrap_or_default();
        Ok((run, stages, journal))
    })??;
    if run.is_null() {
        let files = crate::artifacts::list_for_session(root, session);
        let prs: Vec<Value> = crate::db::with(root, |c| {
            let mut out = Vec::new();
            let author = format!("agent:{session}");
            let Ok(mut stmt) = c.prepare(
                "SELECT COALESCE(r.name, ''), p.number, p.title, p.state, p.source_branch
                 FROM prs p LEFT JOIN repos r ON r.id = p.repo_id
                 WHERE p.author = ?1 ORDER BY p.number",
            ) else {
                return out;
            };
            if let Ok(iter) = stmt.query_map([&author], |row| {
                Ok(json!({
                    "repo": row.get::<_, String>(0)?,
                    "number": row.get::<_, i64>(1)?,
                    "title": row.get::<_, String>(2)?,
                    "state": row.get::<_, String>(3)?,
                    "branch": row.get::<_, String>(4)?,
                }))
            }) {
                for row in iter.flatten() {
                    out.push(row);
                }
            }
            out
        })
        .unwrap_or_default();
        return Ok(json!({
            "run": null,
            "artifacts": { "prs": prs, "sessions": [], "files": files },
        }));
    }
    let mut open: std::collections::HashMap<String, Value> = std::collections::HashMap::new();
    let mut visits: Vec<Value> = Vec::new();
    for (stage, kind, at, data) in journal {
        match kind.as_str() {
            "stage_start" => {
                open.insert(stage.clone(), json!({
                    "stage": stage,
                    "path": data.get("path").cloned().unwrap_or_else(|| json!(stage)),
                    "worker": data.get("worker").cloned().unwrap_or(Value::Null),
                    "visit": data.get("visit").cloned().unwrap_or(json!(1)),
                    "scope": data.get("scope").and_then(Value::as_bool).unwrap_or(false),
                    "start": at,
                    "end": Value::Null,
                    "state": "running",
                    "session": data.get("session").cloned().unwrap_or(Value::Null),
                }));
            }
            "llm" => {
                if let (Some(v), Some(s)) = (open.get_mut(&stage), data.get("session")) {
                    v["session"] = s.clone();
                }
            }
            _ => {
                if let Some(mut v) = open.remove(&stage) {
                    v["end"] = json!(at);
                    v["state"] = data.get("state").cloned().unwrap_or(json!("success"));
                    visits.push(v);
                }
            }
        }
    }
    visits.extend(open.into_values());
    visits.sort_by(|a, b| a["start"].as_str().cmp(&b["start"].as_str()));
    let run_session = run["sessionId"].as_str().unwrap_or_default().to_string();
    let mut sessions: Vec<String> = visits.iter().filter_map(|v| v["session"].as_str().map(str::to_string)).collect();
    if !run_session.is_empty() {
        sessions.insert(0, run_session.clone());
    }
    let tasks = super::tasks::tasks(root, run["id"].as_i64().unwrap_or(0));
    for stage in &stages {
        if let Some(sid) = stage["sessionId"].as_str().filter(|s| !s.is_empty()) {
            if !sessions.iter().any(|s| s == sid) {
                sessions.push(sid.to_string());
            }
        }
    }
    for task in &tasks {
        if let Some(sid) = task["sessionId"].as_str().filter(|s| !s.is_empty()) {
            if !sessions.iter().any(|s| s == sid) {
                sessions.push(sid.to_string());
            }
        }
    }
    let usage: Vec<Value> = crate::db::with(root, |c| {
        let mut rows = Vec::new();
        for sid in &sessions {
            let mut stmt = match c.prepare(
                "SELECT COALESCE(json_extract(payload, '$.model'), ''), COALESCE(SUM(gen_prompt_tokens), 0), COALESCE(SUM(gen_completion_tokens), 0), COALESCE(SUM(COALESCE(json_extract(payload, '$.cached_tokens'), 0)), 0)
                 FROM nodes WHERE conversation_id = ?1 AND (gen_prompt_tokens IS NOT NULL OR gen_completion_tokens IS NOT NULL)
                 GROUP BY 1",
            ) {
                Ok(s) => s,
                Err(_) => continue,
            };
            let it = stmt
                .query_map([sid], |r| Ok((r.get::<_, String>(0)?, r.get::<_, i64>(1)?, r.get::<_, i64>(2)?, r.get::<_, i64>(3)?)))
                .map(|it| it.flatten().collect::<Vec<_>>())
                .unwrap_or_default();
            rows.extend(it);
        }
        let mut by_model: std::collections::BTreeMap<String, (i64, i64, i64)> = std::collections::BTreeMap::new();
        for (m, i, o, c) in rows {
            let e = by_model.entry(m).or_default();
            e.0 += i;
            e.1 += o;
            e.2 += c;
        }
        by_model
            .into_iter()
            .map(|(model, (i, o, cached))| {
                let cost = crate::aigw::price_of(&model).cost(i as u64, o as u64, 0);
                json!({ "model": model, "inputTokens": i, "outputTokens": o, "cachedTokens": cached, "cost": cost })
            })
            .collect()
    })
    .unwrap_or_default();
    let cost: f64 = usage.iter().filter_map(|u| u["cost"].as_f64()).sum();
    let sum_tokens = |key: &str| -> i64 { usage.iter().filter_map(|u| u[key].as_i64()).sum() };
    let input_tokens = sum_tokens("inputTokens");
    let output_tokens = sum_tokens("outputTokens");
    let cached_tokens = sum_tokens("cachedTokens");
    let session_usage = |sid: &str| -> Vec<Value> {
        crate::db::with(root, |c| {
            let mut out = Vec::new();
            let Ok(mut stmt) = c.prepare(
                "SELECT COALESCE(json_extract(payload, '$.model'), ''), COALESCE(SUM(gen_prompt_tokens), 0), COALESCE(SUM(gen_completion_tokens), 0), COALESCE(SUM(COALESCE(json_extract(payload, '$.cached_tokens'), 0)), 0)
                 FROM nodes WHERE conversation_id = ?1 AND (gen_prompt_tokens IS NOT NULL OR gen_completion_tokens IS NOT NULL)
                 GROUP BY 1",
            ) else {
                return out;
            };
            if let Ok(it) = stmt.query_map([sid], |r| Ok((r.get::<_, String>(0)?, r.get::<_, i64>(1)?, r.get::<_, i64>(2)?, r.get::<_, i64>(3)?))) {
                for (model, i, o, cached) in it.flatten() {
                    let cost = crate::aigw::price_of(&model).cost(i as u64, o as u64, 0);
                    out.push(json!({ "model": model, "inputTokens": i, "outputTokens": o, "cachedTokens": cached, "cost": cost }));
                }
            }
            out
        })
        .unwrap_or_default()
    };
    for v in visits.iter_mut() {
        if let Some(sid) = v["session"].as_str().filter(|s| !s.is_empty()).map(str::to_string) {
            v["usage"] = json!(session_usage(&sid));
        }
    }
    let mut prs: Vec<Value> = stages
        .iter()
        .flat_map(|s| s["artifacts"].as_array().cloned().unwrap_or_default())
        .collect();
    let tool_prs: Vec<Value> = crate::db::with(root, |c| {
        let mut out = Vec::new();
        for sid in &sessions {
            let author = format!("agent:{sid}");
            let mut stmt = match c.prepare(
                "SELECT COALESCE(r.name, ''), p.number, p.title, p.state, p.source_branch
                 FROM prs p LEFT JOIN repos r ON r.id = p.repo_id
                 WHERE p.author = ?1 ORDER BY p.number",
            ) {
                Ok(stmt) => stmt,
                Err(_) => continue,
            };
            let rows = stmt.query_map([&author], |row| {
                Ok(json!({
                    "repo": row.get::<_, String>(0)?,
                    "number": row.get::<_, i64>(1)?,
                    "title": row.get::<_, String>(2)?,
                    "state": row.get::<_, String>(3)?,
                    "branch": row.get::<_, String>(4)?,
                }))
            });
            if let Ok(rows) = rows {
                out.extend(rows.flatten());
            }
        }
        out
    })
    .unwrap_or_default();
    for pr in tool_prs {
        let key = (pr["repo"].as_str().unwrap_or_default().to_string(), pr["number"].as_i64().unwrap_or(0));
        if !prs.iter().any(|p| p["repo"].as_str().unwrap_or_default() == key.0 && p["number"].as_i64().unwrap_or(0) == key.1) {
            prs.push(pr);
        }
    }
    for pr in &mut prs {
        if pr.get("branch").and_then(Value::as_str).unwrap_or("").is_empty() {
            let repo = pr["repo"].as_str().unwrap_or_default().to_string();
            let number = pr["number"].as_i64().unwrap_or(0);
            let branch: String = crate::db::with(root, |c| {
                c.query_row(
                    "SELECT COALESCE(p.source_branch, '') FROM prs p LEFT JOIN repos r ON r.id = p.repo_id WHERE COALESCE(r.name, '') = ?1 AND p.number = ?2 LIMIT 1",
                    rusqlite::params![repo, number],
                    |r| r.get::<_, String>(0),
                ).unwrap_or_default()
            }).ok().unwrap_or_default();
            pr["branch"] = json!(branch);
        }
    }
    let factory = run["factoryId"].as_str().and_then(|id| super::defs::by_id(root, id));
    if factory.as_ref().map(|f| f.team.as_str()) != Some(team) {
        return Err(ApiError::new(403, "forbidden", format!("that run does not belong to team '{team}'")));
    }
    let tree = factory.as_ref().map(|f| super::defs::at(&f.dir, run["definitionSha"].as_str().unwrap_or_default()));
    let doc = tree.as_ref().map(|t| t.factory()).unwrap_or(Value::Null);
    let coordinator = doc.pointer("/blueprint/worker").and_then(Value::as_str).unwrap_or_default().to_string();
    let run_start = run["startedAt"].as_str().or_else(|| run["createdAt"].as_str()).unwrap_or_default().to_string();
    if !coordinator.is_empty() && !run_start.is_empty() {
        let state = match run["state"].as_str().unwrap_or("running") {
            "success" | "failure" | "aborted" | "blocked" => run["state"].clone(),
            _ => json!("running"),
        };
        visits.insert(0, json!({
            "stage": "run",
            "path": "run",
            "worker": coordinator,
            "visit": 1,
            "scope": false,
            "coordinator": true,
            "start": run_start,
            "end": run["endedAt"].clone(),
            "state": state,
            "session": if run_session.is_empty() { Value::Null } else { json!(run_session) },
            "usage": if run_session.is_empty() { json!([]) } else { json!(session_usage(&run_session)) },
        }));
    }
    let defaults = doc.get("workerDefaults").or_else(|| doc.get("agentDefaults")).cloned().unwrap_or(Value::Null);
    let runner_name = defaults.get("runner").and_then(Value::as_str).unwrap_or_default().to_string();
    let runner = tree
        .as_ref()
        .and_then(|t| t.get(&format!("runners/{runner_name}.yaml")))
        .and_then(|text| crate::jobs::yaml::parse(text).ok())
        .unwrap_or(Value::Null);
    let declared: Vec<String> = doc.get("params").or_else(|| doc.pointer("/x-chat/params")).and_then(Value::as_object).map(|m| m.keys().cloned().collect()).unwrap_or_default();
    let env = run["env"].clone();
    let params: serde_json::Map<String, Value> = declared.iter().filter_map(|k| env.get(k).map(|v| (k.clone(), v.clone()))).collect();
    let ms = |a: &Value| a.as_str().and_then(|s| chrono::DateTime::parse_from_rfc3339(s).ok()).map(|d| d.timestamp_millis());
    let runtime_ms = match (ms(&run["startedAt"]), ms(&run["endedAt"])) {
        (Some(a), Some(b)) => Some(b - a),
        (Some(a), None) => Some(chrono::Utc::now().timestamp_millis() - a),
        _ => None,
    };
    let factory_id = run["factoryId"].as_str().unwrap_or_default();
    let mut judgements: Vec<Value> = crate::db::with(root, |c| {
        let ids = json!(&sessions).to_string();
        let mut out = Vec::new();
        let Ok(mut stmt) = c.prepare(
            "SELECT v.id, v.judge_slug, v.source_session, v.judging_session, v.result,
                    v.score, v.classification, v.passed, v.cost_usd, v.duration_ms, v.created_at,
                    COALESCE((SELECT c.title FROM conversation c WHERE c.id = v.source_session), ''),
                    COALESCE((SELECT rt.worker FROM run_tasks rt WHERE rt.session_id = v.source_session AND rt.worker != '' LIMIT 1),
                             (SELECT p.handle FROM participants p WHERE p.conversation_id = v.source_session AND p.kind = 'agent' ORDER BY p.id LIMIT 1), '')
             FROM judgements v
             WHERE v.factory_id = ?1 AND v.source_session IN (SELECT value FROM json_each(?2))
             ORDER BY v.created_at DESC",
        ) else { return out; };
        if let Ok(it) = stmt.query_map(rusqlite::params![factory_id, ids], |r| {
            Ok(json!({
                "id": r.get::<_, i64>(0)?,
                "judgeSlug": r.get::<_, String>(1)?,
                "sourceSession": r.get::<_, String>(2)?,
                "judgingSession": r.get::<_, String>(3)?,
                "result": r.get::<_, String>(4)?,
                "score": r.get::<_, f64>(5)?,
                "classification": r.get::<_, String>(6)?,
                "passed": r.get::<_, i64>(7)? != 0,
                "cost": r.get::<_, f64>(8)?,
                "durationMs": r.get::<_, i64>(9)?,
                "createdAt": r.get::<_, String>(10)?,
                "sourceTitle": r.get::<_, String>(11)?,
                "worker": r.get::<_, String>(12)?,
            }))
        }) {
            out = it.flatten().collect();
        }
        out
    })
    .unwrap_or_default();
    let judge_rows = tree
        .as_ref()
        .map(|t| super::judges::defined(t, factory_id))
        .unwrap_or_default();
    for s in &mut judgements {
        let slug = s["judgeSlug"].as_str().unwrap_or_default().to_string();
        let raw = s["classification"].as_str().unwrap_or_default().to_string();
        let label_desc = judge_rows
            .iter()
            .find(|row| row["slug"].as_str() == Some(slug.as_str()))
            .map(|row| {
                s["judgeName"] = json!(row["name"].as_str().unwrap_or(&slug));
                s["judgeDescription"] = json!(row["description"].as_str().unwrap_or_default());
                row["labels"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .find(|l| l["value"].as_str() == Some(raw.as_str()))
                    .and_then(|l| l["description"].as_str())
                    .unwrap_or_default()
                    .to_string()
            })
            .unwrap_or_else(|| {
                s["judgeName"] = json!(slug);
                s["judgeDescription"] = json!("");
                String::new()
            });
        let spaced = raw.replace('_', " ");
        let mut chars = spaced.chars();
        let title = match chars.next() {
            Some(c) => c.to_uppercase().collect::<String>() + chars.as_str(),
            None => String::new(),
        };
        s["classificationTitle"] = json!(title);
        s["labelDescription"] = json!(label_desc);
        s["key"] = json!(s["id"]);
    }
    let stage_blueprint = doc.get("blueprint").cloned().unwrap_or(Value::Null);
    let stage_defs = stage_blueprint.get("stages").cloned().unwrap_or(Value::Null);
    let stage_root_worker = stage_blueprint
        .get("worker")
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_string();
    let mut stage_known: Vec<StageNode> = Vec::new();
    if let Some(t) = tree.as_ref() {
        collect_stages(t, &stage_defs, "", &stage_root_worker, &mut stage_known);
    }
    let mut stage_paths: Vec<String> = stage_known
        .iter()
        .filter(|n| !n.reserved)
        .map(|n| n.path.clone())
        .collect();
    stage_paths.sort();
    stage_paths.dedup();
    let stage_look = |path: &str, title: &str| -> (String, String) {
        let node = stage_known
            .iter()
            .find(|n| n.path == path || n.id == path)
            .or_else(|| stage_known.iter().find(|n| n.title.eq_ignore_ascii_case(title)));
        let Some(node) = node else {
            return ("cube".to_string(), "var(--gray-dim)".to_string());
        };
        let kind = path.rsplit('/').next().unwrap_or(path);
        let icon = if node.reserved && kind == "start" {
            "chat"
        } else if node.reserved && kind == "end" {
            "check-circle"
        } else {
            "cube"
        };
        let color = if node.reserved {
            "var(--gray-dim)".to_string()
        } else {
            let index = stage_paths.iter().position(|p| p == &node.path).unwrap_or(0);
            rainbow_hex(index as f64 / stage_paths.len().max(1) as f64)
        };
        (icon.to_string(), color)
    };
    let artifact_sessions: Vec<Value> = {
        let visible: Vec<String> = sessions
            .iter()
            .skip(if run_session.is_empty() { 0 } else { 1 })
            .cloned()
            .collect();
        crate::db::with(root, |c| {
            let mut out = Vec::new();
            for sid in visible {
                let (title, status, at): (String, String, String) = c
                    .query_row(
                        "SELECT COALESCE(title, ''), COALESCE(status, ''), COALESCE(NULLIF(updated_at, ''), created_at, '') FROM conversation WHERE id = ?1",
                        [&sid],
                        |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
                    )
                    .unwrap_or_default();
                let worker: String = c
                    .query_row(
                        "SELECT handle FROM participants WHERE conversation_id = ?1 AND kind = 'agent' ORDER BY id LIMIT 1",
                        [&sid],
                        |r| r.get(0),
                    )
                    .unwrap_or_default();
                let prompt: String = c
                    .query_row(
                        "SELECT COALESCE(NULLIF(content, ''), json_extract(payload, '$.content'), '')
                         FROM nodes
                         WHERE conversation_id = ?1 AND (role = 'user' OR kind = 'context_window')
                           AND COALESCE(content, json_extract(payload, '$.content'), '') <> ''
                         ORDER BY seq ASC LIMIT 1",
                        [&sid],
                        |r| r.get(0),
                    )
                    .unwrap_or_default();
                let (stage, stage_path): (String, String) = c
                    .query_row(
                        "SELECT COALESCE(NULLIF(stage_title, ''), stage_path), stage_path FROM run_tasks
                         WHERE session_id = ?1 AND run_id = ?2 ORDER BY id DESC LIMIT 1",
                        rusqlite::params![&sid, run["id"].as_i64().unwrap_or(0)],
                        |r| Ok((r.get(0)?, r.get(1)?)),
                    )
                    .unwrap_or_default();
                let (stage_icon, stage_color) = if stage_path.is_empty() {
                    (String::new(), String::new())
                } else {
                    stage_look(&stage_path, &stage)
                };
                let short_id: String = sid.chars().take(8).collect();
                let tone = match status.as_str() {
                    "ready" | "success" => "done",
                    "error" => "error",
                    "running" | "queued" => "working",
                    "blocked" => "blocked",
                    _ => "idle",
                };
                out.push(json!({
                    "key": sid,
                    "id": sid,
                    "shortId": short_id,
                    "title": title,
                    "status": status,
                    "tone": tone,
                    "worker": worker,
                    "stage": stage,
                    "stageIcon": stage_icon,
                    "stageColor": stage_color,
                    "prompt": prompt,
                    "at": at,
                }));
            }
            out
        })
        .unwrap_or_default()
    };
    Ok(json!({
        "run": {
            "id": run["id"], "number": run["number"], "title": run["title"], "state": run["state"],
            "sessionId": run_session, "error": run["error"],
            "createdAt": run["createdAt"], "startedAt": run["startedAt"], "endedAt": run["endedAt"],
        },
        "viewing": if session == run_session { "run" } else { "worker" },
        "tasks": tasks,
        "timeline": visits,
        "judgements": judgements,
        "artifacts": { "prs": prs, "sessions": artifact_sessions, "files": crate::artifacts::list_for_session(root, session) },
        "metadata": {
            "id": run["id"],
            "factory": factory.as_ref().map(|f| f.slug.clone()),
            "team": factory.as_ref().map(|f| f.team.clone()),
            "definitionSha": run["definitionSha"],
            "source": run["triggerSource"],
            "createdBy": run["createdBy"],
            "requester": env.get("RUN_REQUESTER").cloned().unwrap_or(Value::Null),
            "requestNote": env.get("RUN_REQUEST_NOTE").cloned().unwrap_or(Value::Null),
            "routing": env.get("RUN_ROUTING").cloned().unwrap_or(Value::Null),
            "coordinator": doc.pointer("/blueprint/worker").cloned().unwrap_or(Value::Null),
            "params": params,
            "runner": {
                "name": runner_name,
                "image": runner.pointer("/platform/linux/dockerImage").cloned().unwrap_or(Value::Null),
                "shape": runner.get("instanceShape").cloned().unwrap_or(Value::Null),
            },
            "harness": "angela",
            "models": usage,
            "cost": cost,
            "inputTokens": input_tokens,
            "outputTokens": output_tokens,
            "cachedTokens": cached_tokens,
            "runtimeMs": runtime_ms,
            "createdAt": run["createdAt"],
        },
    }))
}

pub fn sync_from_disk(root: &Path) {
    let base = defs::factories_root(root);
    let Ok(teams) = std::fs::read_dir(&base) else { return };
    for tentry in teams.flatten() {
        let tpath = tentry.path();
        if !tpath.is_dir() { continue; }
        let tname = tpath.file_name().and_then(|n| n.to_str()).unwrap_or_default().to_string();
        if tname.starts_with('.') { continue; }
        let team_slug = super::teams_yaml::find(root, &tname)
            .map(|t| store::slugify(&t.name))
            .unwrap_or_else(|| store::slugify(&tname));
        let Ok(entries) = std::fs::read_dir(&tpath) else { continue };
        for fentry in entries.flatten() {
            let dir = fentry.path();
            // One factory per activity: its factory.yaml lives directly in
            // teams/<team>/<activity>/.
            if !dir.is_dir() || !dir.join("factory.yaml").is_file() { continue; }
            let tree = defs::committed(&dir);
            let doc = tree.factory();
            let name = doc.get("name").and_then(Value::as_str).unwrap_or_default().trim().to_string();
            let dir_name = dir.file_name().and_then(|n| n.to_str()).unwrap_or_default().to_string();
            let name = if name.is_empty() { dir_name.clone() } else { name };
            let slug = store::slugify(&name);
            let description = doc.get("description").and_then(Value::as_str).unwrap_or_default().to_string();
            let schema_version = doc.get("schemaVersion").and_then(Value::as_str).unwrap_or("v1alpha2").to_string();
            let path = dir.to_string_lossy().to_string();
            let sha = defs::head(&dir).unwrap_or_default();
            let _ = crate::db::with(root, |c| -> Result<(), String> {
                if let Some(existing) = store::factory_by_slug(c, &team_slug, &slug) {
                    let id = existing["id"].as_str().unwrap_or_default().to_string();
                    store::update_factory_source(c, &id, "path", Some(&path))?;
                    store::update_factory_sha(c, &id, &sha)?;
                } else {
                    store::insert_factory(c, &team_slug, &name, &slug, &description, "path", Some(&path), &sha, &schema_version)?;
                }
                Ok(())
            });
        }
    }
}

fn rainbow_hex(t: f64) -> String {
    const CH_A: f64 = -0.14861;
    const CH_B: f64 = 1.78277;
    const CH_C: f64 = -0.29227;
    const CH_D: f64 = -0.90649;
    const CH_E: f64 = 1.97294;
    let t = if t < 0.0 || t > 1.0 { t - t.floor() } else { t };
    let ts = (t - 0.5).abs();
    let h = (360.0 * t - 100.0 + 120.0).to_radians();
    let s = 1.5 - 1.5 * ts;
    let l = 0.8 - 0.9 * ts;
    let a = s * l * (1.0 - l);
    let (cosh, sinh) = (h.cos(), h.sin());
    let px = |v: f64| (v.max(0.0).min(1.0) * 255.0).round() as u8;
    format!(
        "#{:02x}{:02x}{:02x}",
        px(l + a * (CH_A * cosh + CH_B * sinh)),
        px(l + a * (CH_C * cosh + CH_D * sinh)),
        px(l + a * (CH_E * cosh)),
    )
}
