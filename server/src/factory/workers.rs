use serde_json::{json, Map, Value};

use super::defs::{self, Factory};
use super::plan;
use crate::agents_files;
use crate::err::ApiError;

fn tools_of(doc: &Value) -> Map<String, Value> {
    agents_files::tools_map_from_doc(doc)
}

fn spec_of(doc: &Value) -> &Value {
    doc.get("spec").unwrap_or(doc)
}

pub fn list(f: &Factory) -> Value {
    let root = crate::api::project_root();
    let tree = defs::committed(&f.dir);
    let doc = tree.factory();
    let defaults = doc
        .get("workerDefaults")
        .or_else(|| doc.get("agentDefaults"))
        .cloned()
        .unwrap_or(Value::Null);
    let mut used: Vec<String> = Vec::new();
    if let Some(bp) = plan::blueprint(&doc) {
        used.push(bp.worker.clone());
        used.extend(bp.leaves().iter().map(|s| s.worker.clone()));
    }
    let mut resources = crate::resources::kind(&root, agents_files::KIND_WORKER);
    resources.retain(|r| agents_files::resource_scope(r).0 == f.team);
    resources.sort_by_key(|r| agents_files::resource_name(r));
    let rows: Vec<Value> = resources
        .into_iter()
        .map(|r| {
            let name = agents_files::resource_name(&r);
            let spec = spec_of(&r.doc);
            let model = spec
                .get("model")
                .and_then(Value::as_str)
                .map(|m| (m.to_string(), false))
                .or_else(|| defaults.get("model").and_then(Value::as_str).map(|m| (m.to_string(), true)))
                .unwrap_or_default();
            let activity = agents_files::resource_scope(&r).1;
            let data_dir = crate::paths::data_dir(&root);
            let rel = r
                .path
                .strip_prefix(&data_dir)
                .map(|p| p.to_string_lossy().to_string())
                .unwrap_or_else(|_| r.path.to_string_lossy().to_string());
            json!({
                "name": name,
                "activity": activity,
                "agent": super::run::qualified(f, &name),
                "path": rel,
                "description": agents_files::resource_description(&r),
                "workerRole": spec.get("workerRole").and_then(Value::as_str).unwrap_or("custom"),
                "model": model.0,
                "modelInherited": model.1,
                "runner": spec.get("runner").or_else(|| defaults.get("runner")).and_then(Value::as_str).unwrap_or_default(),
                "isolation": spec.get("isolation").or_else(|| defaults.get("isolation")).and_then(Value::as_str).unwrap_or_default(),
                "toolAcl": tools_of(&r.doc),
                "containerFile": spec.get("containerFile").and_then(Value::as_str).unwrap_or_default(),
                "secrets": spec.get("secrets").cloned().unwrap_or(json!([])),
                "icon": spec.get("icon").and_then(Value::as_str).unwrap_or_default(),
                "accentColor": spec.get("accentColor").and_then(Value::as_str).unwrap_or_default(),
                "prompt": spec.get("system").or_else(|| spec.get("soul")).and_then(Value::as_str).unwrap_or_default(),
                "inBlueprint": used.contains(&name),
            })
        })
        .collect();
    json!({ "workers": rows, "count": rows.len(), "sha": tree.sha })
}

pub fn save(f: &Factory, body: &Value, _actor: &str) -> Result<Value, ApiError> {
    let raw = body
        .get("name")
        .and_then(Value::as_str)
        .unwrap_or_default()
        .trim()
        .to_ascii_lowercase()
        .replace(' ', "-");
    if raw.is_empty() || !raw.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_') {
        return Err(ApiError::validation("a worker name uses letters, digits, - and _"));
    }
    let root = crate::api::project_root();
    let existing = agents_files::find_in(&root, agents_files::KIND_WORKER, &f.team, &raw);
    let default_scope = crate::teams::scope_pairs(&root)
        .into_iter()
        .find(|(team, _)| *team == f.team)
        .or_else(|| crate::teams::scope_pairs(&root).into_iter().next())
        .unwrap_or_else(|| ("home".into(), "random".into()));
    let (team, activity) = match &existing {
        Some(r) => agents_files::resource_scope(r),
        None => (
            body.get("team").and_then(Value::as_str).filter(|s| !s.is_empty()).unwrap_or(&f.team).to_string(),
            body.get("activity")
                .and_then(Value::as_str)
                .filter(|s| !s.is_empty())
                .map(str::to_string)
                .unwrap_or(default_scope.1),
        ),
    };

    let mut agent = Map::new();
    for key in [
        "description", "model", "reasoning", "runner", "icon", "accentColor",
        "workerRole", "isolation", "containerFile", "secrets", "engagement", "goals",
        "memory", "maxTurns", "models", "env",
    ] {
        if let Some(v) = body.get(key) {
            if !v.is_null() {
                agent.insert(key.to_string(), v.clone());
            }
        }
    }
    if let Some(prompt) = body.get("prompt").and_then(Value::as_str) {
        agent.insert("system".into(), json!(prompt));
    }
    if let Some(acl) = body.get("toolAcl").or_else(|| body.get("tools")) {
        agent.insert("toolAcl".into(), acl.clone());
    }
    if let Some(desc) = agent.get("description").and_then(Value::as_str) {
        let _ = desc;
    }
    let description = body.get("description").and_then(Value::as_str).unwrap_or("");
    let existing_spec = existing
        .as_ref()
        .and_then(|r| r.doc.get("spec"))
        .and_then(Value::as_object);
    let value = Value::Object(agent);
    let path = agents_files::write_from_agent_json(
        &root,
        agents_files::KIND_WORKER,
        &team,
        &activity,
        &raw,
        description,
        &value,
        existing_spec,
    )
    .ok_or_else(|| ApiError::internal("could not write worker file"))?;
    agents_files::sync_from_disk(&root);
    let data_dir = crate::paths::data_dir(&root);
    let rel = path
        .strip_prefix(&data_dir)
        .map(|p| p.to_string_lossy().to_string())
        .unwrap_or_else(|_| path.to_string_lossy().to_string());
    Ok(json!({ "name": raw, "path": rel, "ok": true }))
}

pub fn delete(f: &Factory, name: &str, _actor: &str) -> Result<Value, ApiError> {
    if name.is_empty() {
        return Err(ApiError::not_found("worker_not_found", "worker name is required"));
    }
    let root = crate::api::project_root();
    let Some(r) = agents_files::find_in(&root, agents_files::KIND_WORKER, &f.team, name) else {
        return Err(ApiError::not_found(
            "worker_not_found",
            format!("worker '{name}' not found"),
        ));
    };
    let (team, activity) = agents_files::resource_scope(&r);
    agents_files::remove_for(&root, agents_files::KIND_WORKER, &team, &activity, name);
    let _ = crate::api::angela(0).state.store.agents().delete(name);
    Ok(json!({ "deleted": name, "ok": true }))
}
