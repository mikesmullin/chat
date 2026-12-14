use serde_json::{json, Value};

use super::defs::{self, Factory};
use super::plan;
use crate::err::ApiError;

fn layout_path(tree: &defs::Tree, name: &str) -> String {
    if let Some((p, _)) = plan::worker_file(tree, name) {
        return p;
    }
    let ofs = tree.factory().get("schemaVersion").and_then(Value::as_str) == Some("0.1")
        || tree.files.keys().any(|p| p.starts_with("workers/"));
    if ofs {
        format!("workers/{name}/worker.md")
    } else {
        format!("agents/{name}/agent.md")
    }
}

pub fn list(f: &Factory) -> Value {
    let tree = defs::committed(&f.dir);
    let doc = tree.factory();
    let defaults = doc.get("workerDefaults").or_else(|| doc.get("agentDefaults")).cloned().unwrap_or(Value::Null);
    let mut used: Vec<String> = Vec::new();
    if let Some(bp) = plan::blueprint(&doc) {
        used.push(bp.worker.clone());
        used.extend(bp.leaves().iter().map(|s| s.worker.clone()));
    }
    let rows: Vec<Value> = plan::workers(&tree)
        .into_iter()
        .map(|(name, path, front, body)| {
            let model = front
                .get("model")
                .and_then(Value::as_str)
                .map(|m| (m.to_string(), false))
                .or_else(|| defaults.get("model").and_then(Value::as_str).map(|m| (m.to_string(), true)))
                .unwrap_or_default();
            json!({
                "name": name,
                "agent": super::run::qualified(f, &name),
                "path": path,
                "description": front.get("description").and_then(Value::as_str).unwrap_or_default(),
                "workerRole": front.get("workerRole").and_then(Value::as_str).unwrap_or("custom"),
                "model": model.0,
                "modelInherited": model.1,
                "runner": front.get("runner").or_else(|| defaults.get("runner")).and_then(Value::as_str).unwrap_or_default(),
                "isolation": front.pointer("/x-chat/isolation").or_else(|| front.get("isolation")).or_else(|| defaults.get("isolation")).and_then(Value::as_str).unwrap_or_default(),
                "toolAcl": front.pointer("/x-chat/toolAcl").or_else(|| front.get("toolAcl")).cloned().unwrap_or(json!({})),
                "containerFile": front.pointer("/x-chat/containerFile").or_else(|| front.get("containerFile")).and_then(Value::as_str).unwrap_or_default(),
                "secrets": front.get("secrets").cloned().unwrap_or(json!([])),
                "icon": front.get("icon").and_then(Value::as_str).unwrap_or_default(),
                "accentColor": front.get("accentColor").and_then(Value::as_str).unwrap_or_default(),
                "prompt": body,
                "inBlueprint": used.contains(&name),
            })
        })
        .collect();
    json!({ "workers": rows, "count": rows.len(), "sha": tree.sha })
}

pub fn save(f: &Factory, body: &Value, actor: &str) -> Result<Value, ApiError> {
    let raw = body.get("name").and_then(Value::as_str).unwrap_or_default().trim().to_ascii_lowercase().replace(' ', "-");
    if raw.is_empty() || !raw.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_') {
        return Err(ApiError::validation("a worker name uses letters, digits, - and _"));
    }
    let tree = defs::committed(&f.dir);
    let path = layout_path(&tree, &raw);
    let (mut front, old_body) = tree.get(&path).map(defs::split_frontmatter).unwrap_or_else(|| (json!({}), String::new()));
    let obj = front.as_object_mut().ok_or_else(|| ApiError::validation("worker frontmatter is not a mapping"))?;
    for key in ["description", "model", "runner", "icon", "accentColor", "workerRole"] {
        if let Some(v) = body.get(key).and_then(Value::as_str) {
            if v.trim().is_empty() {
                obj.remove(key);
            } else {
                obj.insert(key.to_string(), json!(v.trim()));
            }
        }
    }
    if let Some(list) = body.get("secrets").and_then(Value::as_array) {
        obj.insert("secrets".into(), Value::Array(list.clone()));
    }
    let prompt = body.get("prompt").and_then(Value::as_str).map(str::to_string).unwrap_or(old_body);
    let verb = if tree.get(&path).is_some() { "update" } else { "create" };
    let out = defs::write_and_commit(&f.dir, &[(path.clone(), Some(defs::markdown(&front, &prompt)))], &format!("worker: {verb} {raw}"), actor)?;
    Ok(json!({ "name": raw, "path": path, "commit": out }))
}

pub fn delete(f: &Factory, name: &str, actor: &str) -> Result<Value, ApiError> {
    let tree = defs::committed(&f.dir);
    let (path, _) = plan::worker_file(&tree, name).ok_or_else(|| ApiError::not_found("worker_not_found", format!("worker '{name}' not found")))?;
    let out = defs::write_and_commit(&f.dir, &[(path, None)], &format!("worker: delete {name}"), actor)?;
    Ok(json!({ "deleted": name, "commit": out }))
}
