use std::path::Path;

use serde_json::{json, Value};
use sha2::{Digest, Sha256};

use crate::err::ApiError;

use super::{grammar, store};

pub fn sha256(text: &str) -> String {
    let mut h = Sha256::new();
    h.update(text.as_bytes());
    format!("{:x}", h.finalize())
}

fn walk(dir: &Path, prefix: &str, out: &mut Vec<(String, String)>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    let mut names: Vec<_> = entries.flatten().map(|e| e.path()).collect();
    names.sort();
    for path in names {
        let name = path.file_name().unwrap_or_default().to_string_lossy().to_string();
        if name.starts_with('.') || name == "target" || name == "node_modules" {
            continue;
        }
        let rel = if prefix.is_empty() {
            name.clone()
        } else {
            format!("{prefix}/{name}")
        };
        if path.is_dir() {
            walk(&path, &rel, out);
        } else {
            let (kind, _) = grammar::classify(&rel);
            if kind == "unrelated" {
                continue;
            }
            if let Ok(text) = std::fs::read_to_string(&path) {
                out.push((rel, text));
            }
        }
    }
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
    crate::db::with(root, |c| {
        store::team_by_slug(c, &slug)
            .map(|t| (t["id"].as_str().unwrap_or_default().to_string(), slug.clone()))
            .ok_or_else(|| ApiError::not_found("team_not_found", format!("team '{slug}' not found")))
    })?
}

fn validate_all(files: &[(String, String)]) -> Vec<grammar::Problem> {
    let mut problems = Vec::new();
    for (path, text) in files {
        problems.extend(grammar::validate_file(path, text));
    }
    problems
}

pub fn register(root: &Path, body: &Value) -> Result<Value, ApiError> {
    let (team_id, team_slug) = team_for(root, body)?;
    let source_kind = body
        .get("sourceKind")
        .and_then(Value::as_str)
        .unwrap_or(if body.get("path").is_some() { "path" } else { "inline" });
    let files: Vec<(String, String)> = if source_kind == "path" {
        let path = body
            .get("path")
            .and_then(Value::as_str)
            .ok_or_else(|| ApiError::validation("path sources need a 'path'"))?;
        let dir = Path::new(path);
        if !dir.join("factory.yaml").is_file() {
            return Err(ApiError::validation(format!(
                "'{path}' has no factory.yaml"
            )));
        }
        let mut out = Vec::new();
        walk(dir, "", &mut out);
        out
    } else {
        let text = body
            .get("text")
            .and_then(Value::as_str)
            .ok_or_else(|| ApiError::validation("inline sources need 'text'"))?;
        vec![("factory.yaml".to_string(), text.to_string())]
    };

    let problems = validate_all(&files);
    if !problems.is_empty() {
        return Err(ApiError::validation("factory definition does not validate").detail(json!({
            "problems": store::problems_json(&problems),
        })));
    }

    let factory_yaml = files
        .iter()
        .find(|(p, _)| p == "factory.yaml")
        .map(|(_, t)| t.clone())
        .unwrap_or_default();
    let doc = grammar::parse_factory_yaml(&factory_yaml)?;
    let name = doc
        .get("name")
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_string();
    if name.is_empty() {
        return Err(ApiError::validation("factory.yaml has no name"));
    }
    let slug = doc
        .get("slug")
        .and_then(Value::as_str)
        .map(str::to_string)
        .unwrap_or_else(|| store::slugify(&name));
    let description = doc
        .get("description")
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_string();
    let schema_version = doc
        .get("schemaVersion")
        .and_then(Value::as_str)
        .unwrap_or("v1alpha2")
        .to_string();
    let source_path = if source_kind == "path" {
        body.get("path").and_then(Value::as_str).map(str::to_string)
    } else {
        None
    };
    let sha = sha256(&factory_yaml);

    crate::db::with(root, |c| {
        if let Some(existing) = store::factory_by_slug(c, &team_slug, &slug) {
            let id = existing["id"].as_str().unwrap_or_default().to_string();
            store::update_factory_source(c, &id, &source_kind, source_path.as_deref())?;
            store::update_factory_sha(c, &id, &sha)?;
            let rows: Vec<(String, String, String)> = files
                .iter()
                .map(|(p, t)| (p.clone(), sha256(t), t.clone()))
                .collect();
            store::set_files(c, &id, &rows)?;
            return Ok(json!({ "factory": store::factory_by_slug(c, &team_slug, &slug) }));
        }
        let id = store::insert_factory(c, &team_id, &name, &slug, &description, source_kind, source_path.as_deref(), &sha, &schema_version)?;
        let rows: Vec<(String, String, String)> = files
            .iter()
            .map(|(p, t)| (p.clone(), sha256(t), t.clone()))
            .collect();
        store::set_files(c, &id, &rows)?;
        Ok(json!({ "factory": store::factory_by_slug(c, &team_slug, &slug) }))
    })?
}

/// Point an existing factory at a definition directory. The slug is kept (the
/// path is the factory's storage, not its identity), the tree is re-walked and
/// re-validated, and the files table is replaced with what is on disk.
pub fn set_path(root: &Path, body: &Value) -> Result<Value, ApiError> {
    let (team_id, team_slug) = team_for(root, body)?;
    let slug = body
        .get("slug")
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_string();
    let path = body
        .get("path")
        .and_then(Value::as_str)
        .unwrap_or_default()
        .trim()
        .to_string();
    if path.is_empty() {
        return Err(ApiError::validation("a factory path is required"));
    }
    let dir = Path::new(&path);
    if !dir.join("factory.yaml").is_file() {
        return Err(ApiError::validation(format!("'{path}' has no factory.yaml")));
    }
    let mut files: Vec<(String, String)> = Vec::new();
    walk(dir, "", &mut files);
    let problems = validate_all(&files);
    if !problems.is_empty() {
        return Err(ApiError::validation("that directory's definition does not validate")
            .detail(json!({ "problems": store::problems_json(&problems) })));
    }
    let factory_yaml = files
        .iter()
        .find(|(p, _)| p == "factory.yaml")
        .map(|(_, t)| t.clone())
        .unwrap_or_default();
    let sha = sha256(&factory_yaml);
    crate::db::with(root, |c| -> Result<Value, ApiError> {
        let existing = store::factory_by_slug(c, &team_slug, &slug)
            .ok_or_else(|| ApiError::not_found("factory_not_found", format!("factory '{slug}' not found")))?;
        let id = existing["id"].as_str().unwrap_or_default().to_string();
        let _ = team_id;
        store::update_factory_source(c, &id, "path", Some(&path))
            .map_err(|e| ApiError::new(500, "db", e))?;
        store::update_factory_sha(c, &id, &sha).map_err(|e| ApiError::new(500, "db", e))?;
        let rows: Vec<(String, String, String)> = files
            .iter()
            .map(|(p, t)| (p.clone(), sha256(t), t.clone()))
            .collect();
        store::set_files(c, &id, &rows).map_err(|e| ApiError::new(500, "db", e))?;
        Ok(json!({ "factory": store::factory_by_slug(c, &team_slug, &slug) }))
    })?
}

pub fn list(root: &Path, team: &str, actor: Option<&str>) -> Result<Value, ApiError> {
    crate::db::with(root, |c| {
        let team_slug = if team.is_empty() { None } else { Some(team) };
        let factories: Vec<Value> = store::list_factories(c, team_slug)
            .into_iter()
            .filter(|f| match actor {
                // Unscoped listings only ever show teams the caller belongs to.
                Some(user) if team.is_empty() => store::team_by_slug(
                    c,
                    f["teamSlug"].as_str().unwrap_or_default(),
                )
                .map(|t| {
                    let id = t["id"].as_str().unwrap_or_default();
                    store::members(c, id).iter().any(|m| m["user"].as_str() == Some(user))
                })
                .unwrap_or(false),
                _ => true,
            })
            .collect();
        Ok(json!({ "factories": factories, "count": factories.len() }))
    })?
}

pub fn get(root: &Path, team: &str, slug: &str) -> Result<Value, ApiError> {
    crate::db::with(root, |c| {
        let factory = store::factory_by_slug(c, team, slug)
            .ok_or_else(|| ApiError::not_found("factory_not_found", format!("factory '{slug}' not found")))?;
        let id = factory["id"].as_str().unwrap_or_default().to_string();
        Ok(json!({ "factory": factory, "files": store::file_list(c, &id) }))
    })?
}

pub fn remove(root: &Path, body: &Value) -> Result<Value, ApiError> {
    let (team_id, team_slug) = team_for(root, body)?;
    let slug = body
        .get("slug")
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_string();
    crate::db::with(root, |c| {
        let id = store::factory_id(c, &team_slug, &slug)
            .ok_or_else(|| ApiError::not_found("factory_not_found", format!("factory '{slug}' not found")))?;
        let _ = team_id;
        store::delete_factory(c, &id)?;
        Ok(json!({ "deleted": slug }))
    })?
}

pub fn set_enabled(root: &Path, body: &Value) -> Result<Value, ApiError> {
    let (_team_id, team_slug) = team_for(root, body)?;
    let slug = body
        .get("slug")
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_string();
    let enabled = body
        .get("enabled")
        .and_then(Value::as_bool)
        .unwrap_or(true);
    crate::db::with(root, |c| {
        let id = store::factory_id(c, &team_slug, &slug)
            .ok_or_else(|| ApiError::not_found("factory_not_found", format!("factory '{slug}' not found")))?;
        store::set_factory_enabled(c, &id, enabled)?;
        Ok(json!({ "factory": store::factory_by_slug(c, &team_slug, &slug) }))
    })?
}

pub fn files(root: &Path, team: &str, slug: &str) -> Result<Value, ApiError> {
    crate::db::with(root, |c| {
        let factory = store::factory_by_slug(c, team, slug)
            .ok_or_else(|| ApiError::not_found("factory_not_found", format!("factory '{slug}' not found")))?;
        let id = factory["id"].as_str().unwrap_or_default().to_string();
        let kind = factory["sourceKind"].as_str().unwrap_or("inline");
        let mut out: Vec<Value> = Vec::new();
        if kind == "path" {
            let dir = factory["sourcePath"].as_str().unwrap_or_default();
            let mut disk: Vec<(String, String)> = Vec::new();
            if !dir.is_empty() {
                walk(Path::new(dir), "", &mut disk);
            }
            for (path, text) in disk {
                out.push(json!({ "path": path, "sha": sha256(&text), "content": text }));
            }
        } else {
            out = store::file_list(c, &id);
        }
        Ok(json!({ "factory": factory, "files": out }))
    })?
}

pub fn read_file(root: &Path, team: &str, slug: &str, path: &str) -> Result<Value, ApiError> {
    crate::db::with(root, |c| {
        let factory = store::factory_by_slug(c, team, slug)
            .ok_or_else(|| ApiError::not_found("factory_not_found", format!("factory '{slug}' not found")))?;
        let id = factory["id"].as_str().unwrap_or_default().to_string();
        let kind = factory["sourceKind"].as_str().unwrap_or("inline");
        if kind == "path" {
            let dir = factory["sourcePath"].as_str().unwrap_or_default();
            let full = Path::new(dir).join(path);
            if let Ok(text) = std::fs::read_to_string(&full) {
                return Ok(json!({ "path": path, "sha": sha256(&text), "content": text }));
            }
        }
        store::get_file(c, &id, path)
            .ok_or_else(|| ApiError::not_found("file_not_found", format!("'{path}' not found")))
    })?
}

pub fn write_file(root: &Path, body: &Value) -> Result<Value, ApiError> {
    let (_team_id, team_slug) = team_for(root, body)?;
    let slug = body
        .get("slug")
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_string();
    let path = body
        .get("path")
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_string();
    let content = body
        .get("content")
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_string();
    let problems = grammar::validate_file(&path, &content);
    if !problems.is_empty() {
        return Err(ApiError::validation("file does not validate").detail(json!({
            "problems": store::problems_json(&problems),
        })));
    }
    crate::db::with(root, |c| {
        let factory = store::factory_by_slug(c, &team_slug, &slug)
            .ok_or_else(|| ApiError::not_found("factory_not_found", format!("factory '{slug}' not found")))?;
        let id = factory["id"].as_str().unwrap_or_default().to_string();
        let kind = factory["sourceKind"].as_str().unwrap_or("inline");
        if kind == "path" {
            let dir = factory["sourcePath"].as_str().unwrap_or_default();
            let full = Path::new(dir).join(&path);
            if let Some(parent) = full.parent() {
                let _ = std::fs::create_dir_all(parent);
            }
            std::fs::write(&full, &content).map_err(|e| ApiError::internal(e.to_string()))?;
        }
        let sha = sha256(&content);
        if kind == "path" {
            let mut disk: Vec<(String, String)> = Vec::new();
            let dir = factory["sourcePath"].as_str().unwrap_or_default();
            if !dir.is_empty() {
                walk(Path::new(dir), "", &mut disk);
            }
            let all: Vec<(String, String, String)> = disk
                .iter()
                .map(|(p, t)| (p.clone(), sha256(t), t.clone()))
                .collect();
            store::set_files(c, &id, &all)?;
        } else {
            store::set_file(c, &id, &path, &sha, &content)?;
        }
        Ok(json!({ "path": path, "sha": sha }))
    })?
}

pub fn add_webhook(root: &Path, body: &Value) -> Result<Value, ApiError> {
    let (_team_id, team_slug) = team_for(root, body)?;
    let slug = body
        .get("slug")
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_string();
    let name = body
        .get("name")
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_string();
    if name.is_empty() {
        return Err(ApiError::validation("webhook needs a name"));
    }
    let auth_mode = body
        .get("authMode")
        .and_then(Value::as_str)
        .unwrap_or("token")
        .to_string();
    let secret_value = body
        .get("secretValue")
        .and_then(Value::as_str)
        .map(str::to_string)
        .unwrap_or_else(|| format!("wh-{}", sha256(&format!("{team_slug}/{name}")).get(..24).unwrap_or_default().to_string()));
    crate::db::with(root, |c| {
        let factory_id = store::factory_id(c, &team_slug, &slug)
            .ok_or_else(|| ApiError::not_found("factory_not_found", format!("factory '{slug}' not found")))?;
        let hook = store::insert_webhook(
            c,
            &factory_id,
            &name,
            &auth_mode,
            body.get("signatureScheme").and_then(Value::as_str).unwrap_or_default(),
            body.get("secretName").and_then(Value::as_str).unwrap_or_default(),
            body.get("deliveryIdHeader").and_then(Value::as_str).unwrap_or_default(),
            &secret_value,
        )?;
        Ok(json!({ "webhook": hook }))
    })?
}

pub fn set_webhook_enabled(root: &Path, body: &Value) -> Result<Value, ApiError> {
    let (_team_id, team_slug) = team_for(root, body)?;
    let slug = body.get("slug").and_then(Value::as_str).unwrap_or_default().to_string();
    let name = body.get("name").and_then(Value::as_str).unwrap_or_default().to_string();
    let enabled = body.get("enabled").and_then(Value::as_bool).unwrap_or(true);
    crate::db::with(root, |c| {
        let factory_id = store::factory_id(c, &team_slug, &slug)
            .ok_or_else(|| ApiError::not_found("factory_not_found", format!("factory '{slug}' not found")))?;
        let hook = store::webhook_by_name(c, &factory_id, &name)
            .ok_or_else(|| ApiError::not_found("webhook_not_found", format!("webhook '{name}' not found")))?;
        let id = hook["id"].as_str().unwrap_or_default().to_string();
        c.execute(
            "UPDATE webhooks SET enabled = ?2, updated_at = ?3 WHERE id = ?1",
            rusqlite::params![id, enabled as i64, crate::db::now_iso()],
        )
        .map_err(|e| ApiError::internal(e.to_string()))?;
        Ok(json!({ "enabled": enabled }))
    })?
}

pub fn delete_webhook(root: &Path, body: &Value) -> Result<Value, ApiError> {
    let (_team_id, team_slug) = team_for(root, body)?;
    let slug = body.get("slug").and_then(Value::as_str).unwrap_or_default().to_string();
    let name = body.get("name").and_then(Value::as_str).unwrap_or_default().to_string();
    crate::db::with(root, |c| {
        let factory_id = store::factory_id(c, &team_slug, &slug)
            .ok_or_else(|| ApiError::not_found("factory_not_found", format!("factory '{slug}' not found")))?;
        let hook = store::webhook_by_name(c, &factory_id, &name)
            .ok_or_else(|| ApiError::not_found("webhook_not_found", format!("webhook '{name}' not found")))?;
        let id = hook["id"].as_str().unwrap_or_default().to_string();
        store::delete_webhook(c, &id)?;
        Ok(json!({ "deleted": name }))
    })?
}

pub fn runs(root: &Path, team: &str, slug: &str) -> Result<Value, ApiError> {
    crate::db::with(root, |c| {
        let factory = store::factory_by_slug(c, team, slug)
            .ok_or_else(|| ApiError::not_found("factory_not_found", format!("factory '{slug}' not found")))?;
        let id = factory["id"].as_str().unwrap_or_default().to_string();
        let runs = store::runs_for_factory(c, &id);
        Ok(json!({ "runs": runs, "count": runs.len() }))
    })?
}

pub fn attach(root: &Path, body: &Value) -> Result<Value, ApiError> {
    let (team_id, team_slug) = team_for(root, body)?;
    let slug = body
        .get("slug")
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_string();
    let session = body
        .get("session")
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_string();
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
fn collect_stages(stages: &Value, prefix: &str, worker: &str, out: &mut Vec<StageNode>) {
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
            prompt: stage
                .get("prompt")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_string(),
            gates,
            scope: nested.is_some(),
            nested: nested.map(|m| m.len() as i64).unwrap_or(0),
            reserved: false,
        });
        if let Some(nested) = nested {
            collect_stages(&Value::Object(nested.clone()), &path, &stage_worker, out);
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
fn stage_runs(root: &Path, factory_id: &str, factory_dir: &str, stage: &str) -> (i64, Vec<Value>) {
    // Only runs of jobs whose jobfile lives inside this factory's directory:
    // a stage name alone is not ownership, and showing another factory's runs
    // here would be a lie.
    crate::db::with(root, |c| {
        let prefix = if factory_dir.is_empty() {
            String::new()
        } else {
            format!("{}/", factory_dir.trim_end_matches('/'))
        };
        let mut stmt = match c.prepare(
            "SELECT rs.state, COALESCE(rs.started_at, ''), r.id, r.number, r.job_name,
                    COALESCE(cv.id, ''), COALESCE(cv.title, '')
             FROM run_stages rs
             JOIN runs r ON r.id = rs.run_id
             LEFT JOIN conversation cv ON cv.id = rs.session_id
             WHERE rs.name = ?1
               AND (?2 = '' OR EXISTS (SELECT 1 FROM jobs j
                                       WHERE j.name = r.job_name
                                         AND j.source_path LIKE ?2 || '%'))
             ORDER BY COALESCE(rs.started_at, '') DESC",
        ) {
            Ok(stmt) => stmt,
            Err(_) => return (0, Vec::new()),
        };
        let rows: Vec<Value> = stmt
            .query_map(rusqlite::params![stage, prefix], |row| {
                let job: String = row.get(4)?;
                let number: Option<i64> = row.get(3)?;
                let session: String = row.get(5)?;
                let title: String = row.get(6)?;
                let title = if title.trim().is_empty() {
                    format!("{job} #{}", number.unwrap_or(0))
                } else {
                    title
                };
                Ok(json!({
                    "state": row.get::<_, String>(0)?,
                    "startedAt": row.get::<_, String>(1)?,
                    "runId": row.get::<_, i64>(2)?,
                    "number": number,
                    "job": job,
                    "sessionId": session,
                    "title": title,
                }))
            })
            .map(|it| it.flatten().collect::<Vec<Value>>())
            .unwrap_or_default();
        let _ = factory_id;
        let total = rows.len() as i64;
        (total, rows.into_iter().take(6).collect())
    })
    .unwrap_or((0, Vec::new()))
}

pub fn graph_state(root: &Path, team: &str, slug: &str, state: Option<&Value>) -> Result<Value, ApiError> {
    crate::db::with(root, |c| -> Result<Value, ApiError> {
        let factory = store::factory_by_slug(c, team, slug)
            .ok_or_else(|| ApiError::not_found("factory_not_found", format!("factory '{slug}' not found")))?;
        let id = factory["id"].as_str().unwrap_or_default();
        let dir = factory["sourcePath"].as_str().unwrap_or_default();
        let path_backed = factory["sourceKind"].as_str() == Some("path") && !dir.is_empty();
        if let Some(value) = state {
            if !value.is_object() { return Err(ApiError::validation("graph state must be an object")); }
            let content = serde_json::to_string_pretty(value).map_err(|e| ApiError::internal(e.to_string()))?;
            if path_backed {
                std::fs::write(Path::new(dir).join("state.json"), &content).map_err(|e| ApiError::internal(e.to_string()))?;
            } else {
                store::set_file(c, id, "state.json", &sha256(&content), &content).map_err(ApiError::internal)?;
            }
            return Ok(value.clone());
        }
        let content = if path_backed {
            std::fs::read_to_string(Path::new(dir).join("state.json")).ok()
        } else {
            store::get_file(c, id, "state.json").and_then(|f| f["content"].as_str().map(str::to_string))
        };
        Ok(content.and_then(|s| serde_json::from_str(&s).ok()).unwrap_or(json!({})))
    })?
}

fn prompt_text(root: &Path, factory_id: &str, factory_dir: &str, prompt: &str) -> String {
    if prompt.is_empty() { return String::new(); }
    let is_file = !prompt.chars().any(char::is_whitespace)
        && (prompt.ends_with(".md") || prompt.ends_with(".txt"));
    if !is_file { return prompt.to_string(); }
    let path = Path::new(prompt);
    let safe = path.components().all(|part| matches!(part, std::path::Component::Normal(_) | std::path::Component::CurDir));
    if safe {
        let content = if factory_dir.is_empty() {
            crate::db::with(root, |c| store::get_file(c, factory_id, prompt)).ok().flatten()
                .and_then(|v| v["content"].as_str().map(str::to_string))
        } else {
            let dir = Path::new(factory_dir).canonicalize();
            let file = Path::new(factory_dir).join(path).canonicalize();
            match (dir, file) {
                (Ok(dir), Ok(file)) if file.starts_with(&dir) => std::fs::read_to_string(file).ok(),
                _ => None,
            }
        };
        if let Some(text) = content { return text; }
    }
    format!("Unable to read prompt file: {prompt}")
}

pub fn blueprint(root: &Path, team: &str, slug: &str) -> Result<Value, ApiError> {
    let file = crate::db::with(root, |c| -> Result<Option<(String, String, String)>, ApiError> {
        let factory = store::factory_by_slug(c, team, slug)
            .ok_or_else(|| ApiError::not_found("factory_not_found", format!("factory '{slug}' not found")))?;
        let id = factory["id"].as_str().unwrap_or_default().to_string();
        let kind = factory["sourceKind"].as_str().unwrap_or("inline").to_string();
        let text = if kind == "path" {
            let dir = factory["sourcePath"].as_str().unwrap_or_default().to_string();
            std::fs::read_to_string(Path::new(&dir).join("factory.yaml")).ok()
        } else {
            store::get_file(c, &id, "factory.yaml")
                .map(|f| f["content"].as_str().unwrap_or_default().to_string())
        };
        let dir = factory["sourcePath"].as_str().unwrap_or_default().to_string();
        Ok(text.map(|t| (id, dir, t)))
    })??;
    let Some((factory_id, factory_dir, text)) = file else {
        return Ok(json!({ "nodes": [], "edges": [], "start": "", "runs": 0 }));
    };
    let doc = crate::jobs::yaml::parse(&text).map_err(ApiError::validation)?;
    let blueprint = doc.get("blueprint").cloned().unwrap_or(Value::Null);
    let stages = blueprint.get("stages").cloned().unwrap_or(Value::Null);

    let mut known: Vec<StageNode> = Vec::new();
    let root_worker = blueprint
        .get("worker")
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_string();
    collect_stages(&stages, "", &root_worker, &mut known);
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
                stage_runs(root, &factory_id, &factory_dir, &n.id)
            };
            json!({
                "id": n.id,
                "path": n.path,
                "title": n.title,
                "worker": n.worker,
                "prompt": n.prompt,
                "promptText": prompt_text(root, &factory_id, &factory_dir, &n.prompt),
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
        let path = format!("agents/{worker}/agent.md");
        let content = if factory_dir.is_empty() {
            crate::db::with(root, |c| store::get_file(c, &factory_id, &path))?
                .and_then(|v| v["content"].as_str().map(str::to_string))
        } else {
            std::fs::read_to_string(Path::new(&factory_dir).join(&path)).ok()
        };
        if let Some(doc) = content.as_deref().and_then(grammar::parse_frontmatter) {
            let mut style = serde_json::Map::new();
            for field in ["accentColor", "icon"] {
                if let Some(value) = doc.get(field).and_then(Value::as_str) {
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
    crate::db::with(root, |c| {
        let factory = store::factory_by_slug(c, team, slug)
            .ok_or_else(|| ApiError::not_found("factory_not_found", format!("factory '{slug}' not found")))?;
        let id = factory["id"].as_str().unwrap_or_default().to_string();
        let kind = factory["sourceKind"].as_str().unwrap_or("inline");
        let mut files: Vec<(String, String)> = Vec::new();
        if kind == "path" {
            let dir = factory["sourcePath"].as_str().unwrap_or_default();
            if !dir.is_empty() {
                walk(Path::new(dir), "", &mut files);
            }
        } else {
            for f in store::file_list(c, &id) {
                let path = f["path"].as_str().unwrap_or_default().to_string();
                if let Some(content) = store::get_file(c, &id, &path) {
                    files.push((path, content["content"].as_str().unwrap_or_default().to_string()));
                }
            }
        }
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
    })?
}

pub fn list_webhooks(root: &Path, team: &str, slug: &str) -> Result<Value, ApiError> {
    crate::db::with(root, |c| {
        let factory_id = store::factory_id(c, team, slug)
            .ok_or_else(|| ApiError::not_found("factory_not_found", format!("factory '{slug}' not found")))?;
        let bound: Vec<(String, String)> = crate::automations::list(root)
            .get("automations")
            .and_then(Value::as_array)
            .map(|rows| {
                rows.iter()
                    .filter_map(|a| {
                        let hook = a.get("webhook").and_then(Value::as_str)?.to_string();
                        if hook.is_empty() {
                            return None;
                        }
                        let name = a.get("name").and_then(Value::as_str).unwrap_or_default().to_string();
                        Some((hook, name))
                    })
                    .collect()
            })
            .unwrap_or_default();
        let hooks: Vec<Value> = store::webhooks(c, &factory_id)
            .into_iter()
            .map(|mut h| {
                let name = h.get("name").and_then(Value::as_str).unwrap_or_default();
                let automation = bound
                    .iter()
                    .find(|(hook, _)| hook == &name)
                    .map(|(_, a)| a.clone())
                    .unwrap_or_default();
                if let Some(obj) = h.as_object_mut() {
                    obj.insert("boundTo".into(), json!(automation));
                }
                h
            })
            .collect();
        Ok(json!({ "webhooks": hooks, "count": hooks.len() }))
    })?
}