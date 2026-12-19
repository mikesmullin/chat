use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use serde_json::{json, Map, Value};

const SETTING_KEYS: &[&str] = &[
    "purpose",
    "notes",
    "routing",
    "memoryHigh",
    "workspaceRoot",
    "worktree",
    "soul",
    "participants",
    "lead",
];

#[derive(Clone)]
pub struct ProjectDef {
    pub team: String,
    pub activity: String,
    pub name: String,
    pub settings: Map<String, Value>,
}

fn data_dir(root: &Path) -> PathBuf {
    angela::db::data_dir(root)
}

fn scope_file(root: &Path, team: &str, activity: &str) -> PathBuf {
    data_dir(root).join("teams").join(team).join(activity).join("projects.yaml")
}

fn settings_of(obj: &Map<String, Value>) -> Map<String, Value> {
    let mut settings = obj
        .get("settings")
        .and_then(Value::as_object)
        .cloned()
        .unwrap_or_default();
    if !obj.contains_key("soul") {
        if let Some(legacy) = obj.get("soulAppendage").filter(|v| !v.is_null()) {
            settings.insert("soul".into(), legacy.clone());
        }
    }
    for key in SETTING_KEYS {
        let v = obj.get(*key).or_else(|| settings.get(*key));
        if let Some(v) = v.filter(|v| !v.is_null()) {
            if v.as_str().is_some_and(|s| s.trim().is_empty()) {
                continue;
            }
            if v.as_array().is_some_and(|a| a.is_empty()) {
                continue;
            }
            if v.as_object().is_some_and(|o| o.is_empty()) {
                continue;
            }
            settings.insert((*key).to_string(), v.clone());
        }
    }
    settings.remove("leadReasoning");
    let legacy_agents = obj
        .get("agents")
        .or_else(|| settings.get("agents"))
        .and_then(Value::as_array)
        .cloned();
    if let Some(agents) = legacy_agents {
        if !settings.contains_key("participants") {
            let mut list = Vec::new();
            for a in agents {
                let name = a.as_str().map(str::trim).unwrap_or("").trim_start_matches('@');
                if !name.is_empty() {
                    list.push(json!({"kind": "agent", "handle": name}));
                }
            }
            if !list.is_empty() {
                settings.insert("participants".to_string(), Value::Array(list));
            }
        }
    }
    settings.remove("agents");
    settings
}

pub fn load(root: &Path) -> Vec<ProjectDef> {
    let mut out = Vec::new();
    for r in crate::resources::kind(root, "Project") {
        let path_scope = r.scope();
        let team = crate::resources::meta(&r.doc, "team")
            .map(str::to_string)
            .or_else(|| path_scope.as_ref().map(|s| s.0.clone()))
            .unwrap_or_default();
        let activity = crate::resources::meta(&r.doc, "activity")
            .map(str::to_string)
            .or_else(|| path_scope.as_ref().map(|s| s.1.clone()))
            .unwrap_or_default();
        if team.is_empty() || activity.is_empty() { continue; }
        let spec = r.doc.get("spec").and_then(Value::as_object);
        let bundled = spec
            .and_then(|m| m.get("projects"))
            .or_else(|| r.doc.get("projects"));
        if let Some(rows) = bundled.and_then(Value::as_array) {
            for row in rows {
                let Some(obj) = row.as_object() else { continue };
                let name = obj
                    .get("name")
                    .and_then(Value::as_str)
                    .map(str::trim)
                    .filter(|n| !n.is_empty())
                    .map(str::to_string);
                let Some(name) = name else { continue };
                let row_team = crate::resources::meta(row, "team")
                    .map(str::to_string)
                    .unwrap_or_else(|| team.clone());
                let row_activity = crate::resources::meta(row, "activity")
                    .map(str::to_string)
                    .unwrap_or_else(|| activity.clone());
                out.push(ProjectDef {
                    team: row_team,
                    activity: row_activity,
                    name,
                    settings: settings_of(obj),
                });
            }
            continue;
        }
        let name = crate::resources::name_of(&r.doc, &r.stem());
        let settings = spec.map(settings_of)
            .or_else(|| r.doc.as_object().map(settings_of))
            .unwrap_or_default();
        out.push(ProjectDef { team, activity, name, settings });
    }
    out
}

fn scalar_text(v: &Value) -> String {
    match v {
        Value::Null => "null".into(),
        Value::Bool(b) => b.to_string(),
        Value::Number(n) => n.to_string(),
        Value::String(s) => {
            if s.is_empty() {
                return "''".into();
            }
            let plain = !s.contains(['\n', ':', '#', '"', '\'', '[', ']', ',', '&', '*', '!', '|', '>', '%', '@', '`'])
                && !s.starts_with([' ', '-', '?', '&', '*', '!', '|', '>', '%', '@', '`'])
                && !s.ends_with(' ')
                && !matches!(s.as_str(), "true" | "false" | "null" | "yes" | "no" | "on" | "off" | "~")
                && s.parse::<f64>().is_err();
            if plain {
                s.clone()
            } else {
                serde_json::to_string(s).unwrap_or_default()
            }
        }
        other => other.to_string(),
    }
}

fn emit_map(out: &mut String, map: &Map<String, Value>, indent: usize) {
    let pad = " ".repeat(indent);
    for (key, value) in map {
        match value {
            Value::Object(child) => {
                out.push_str(&format!("{pad}{key}:\n"));
                emit_map(out, child, indent + 2);
            }
            Value::Array(rows) if !rows.is_empty() && rows.iter().all(|v| v.is_object()) => {
                out.push_str(&format!("{pad}{key}:\n"));
                for row in rows {
                    if let Some(obj) = row.as_object() {
                        emit_item(out, obj, indent);
                    }
                }
            }
            Value::Array(rows) if !rows.is_empty() => {
                out.push_str(&format!("{pad}{key}:\n"));
                for row in rows {
                    out.push_str(&format!("{pad}- {}\n", scalar_text(row)));
                }
            }
            other => {
                out.push_str(&format!("{pad}{key}: {}\n", scalar_text(other)));
            }
        }
    }
}

fn emit_item(out: &mut String, obj: &Map<String, Value>, indent: usize) {
    let pad = " ".repeat(indent);
    let mut first = true;
    for (key, value) in obj {
        let lead = if first { format!("{pad}- ") } else { format!("{pad}  ") };
        first = false;
        match value {
            Value::Object(child) => {
                out.push_str(&format!("{lead}{key}:\n"));
                emit_map(out, child, indent + 4);
            }
            Value::Array(rows) if !rows.is_empty() && rows.iter().all(|v| v.is_object()) => {
                out.push_str(&format!("{lead}{key}:\n"));
                for row in rows {
                    if let Some(o) = row.as_object() {
                        emit_item(out, o, indent + 2);
                    }
                }
            }
            Value::Array(rows) if !rows.is_empty() => {
                out.push_str(&format!("{lead}{key}:\n"));
                for row in rows {
                    out.push_str(&format!("{pad}  - {}\n", scalar_text(row)));
                }
            }
            other => {
                out.push_str(&format!("{lead}{key}: {}\n", scalar_text(other)));
            }
        }
    }
}

fn write_scope(root: &Path, team: &str, activity: &str, defs: &[ProjectDef]) -> Result<(), String> {
    let path = scope_file(root, team, activity);
    if defs.is_empty() {
        let _ = std::fs::remove_file(&path);
        return Ok(());
    }
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    }
    let mut rows: Vec<Value> = Vec::new();
    for d in defs {
        let mut row = Map::new();
        row.insert("name".into(), json!(d.name));
        for key in SETTING_KEYS {
            if let Some(v) = d.settings.get(*key) {
                row.insert((*key).to_string(), v.clone());
            }
        }
        rows.push(Value::Object(row));
    }
    let mut out = String::from("apiVersion: chat/v1\nkind: Project\nmetadata:\n");
    out.push_str(&format!("  team: {}\n", scalar_text(&json!(team))));
    out.push_str(&format!("  activity: {}\n", scalar_text(&json!(activity))));
    out.push_str("spec:\n  projects:\n");
    for row in &rows {
        if let Some(obj) = row.as_object() {
            emit_item(&mut out, obj, 2);
        }
    }
    std::fs::write(&path, out).map_err(|e| e.to_string())
}

fn existing_scope_files(root: &Path) -> Vec<(String, String)> {
    let base = data_dir(root).join("teams");
    let mut out = Vec::new();
    let Ok(teams) = std::fs::read_dir(&base) else { return out };
    for t in teams.flatten() {
        let tp = t.path();
        if !tp.is_dir() { continue; }
        let team = tp.file_name().and_then(|n| n.to_str()).unwrap_or_default().to_string();
        if team.starts_with('.') { continue; }
        let Ok(acts) = std::fs::read_dir(&tp) else { continue };
        for a in acts.flatten() {
            let ap = a.path();
            if !ap.is_dir() { continue; }
            let activity = ap.file_name().and_then(|n| n.to_str()).unwrap_or_default().to_string();
            if activity.starts_with('.') { continue; }
            if ap.join("projects.yaml").is_file() {
                out.push((team.clone(), activity));
            }
        }
    }
    out
}

pub fn save(root: &Path, defs: &[ProjectDef]) -> Result<(), String> {
    let mut groups: BTreeMap<(String, String), Vec<ProjectDef>> = BTreeMap::new();
    for d in defs {
        groups.entry((d.team.clone(), d.activity.clone())).or_default().push(d.clone());
    }
    for key in existing_scope_files(root) {
        groups.entry(key).or_default();
    }
    for ((team, activity), rows) in groups {
        write_scope(root, &team, &activity, &rows)?;
    }
    Ok(())
}

pub fn sync(root: &Path) -> Result<(), String> {
    let defs = load(root);
    crate::db::with(root, |c| {
        c.execute("DELETE FROM projects", []).map_err(|e| e.to_string())?;
        let now = crate::db::now_iso();
        for d in &defs {
            let settings = Value::Object(d.settings.clone()).to_string();
            c.execute(
                "INSERT OR REPLACE INTO projects (name, created_at, settings, team, activity) VALUES (?1, ?2, ?3, ?4, ?5)",
                rusqlite::params![d.name, now, settings, d.team, d.activity],
            )
            .map_err(|e| e.to_string())?;
        }
        Ok::<(), String>(())
    })?
}

pub fn find(root: &Path, name: &str) -> Option<ProjectDef> {
    load(root).into_iter().find(|p| p.name == name)
}

pub fn exists_in_other_scope(root: &Path, name: &str, team: &str, activity: &str) -> bool {
    load(root)
        .into_iter()
        .any(|p| p.name == name && (p.team != team || p.activity != activity))
}

pub fn create(root: &Path, team: &str, activity: &str, name: &str) -> Result<(), String> {
    if exists_in_other_scope(root, name, team, activity) {
        return Err("that project belongs to another team->activity".into());
    }
    let mut defs = load(root);
    if let Some(existing) = defs.iter_mut().find(|p| p.name == name) {
        existing.team = team.to_string();
        existing.activity = activity.to_string();
    } else {
        defs.push(ProjectDef {
            team: team.to_string(),
            activity: activity.to_string(),
            name: name.to_string(),
            settings: Map::new(),
        });
    }
    save(root, &defs)
}

pub fn set_settings(root: &Path, name: &str, settings: &Value) -> Result<(), String> {
    let mut defs = load(root);
    let Some(p) = defs.iter_mut().find(|p| p.name == name) else {
        return Err(format!("no project named `{name}` on disk"));
    };
    p.settings = settings.as_object().cloned().unwrap_or_default();
    save(root, &defs)
}

pub fn rename(root: &Path, from: &str, to: &str) -> Result<(), String> {
    let mut defs = load(root);
    if defs.iter().any(|p| p.name == to && p.name != from) {
        return Err(format!("a project named `{to}` already exists"));
    }
    let Some(p) = defs.iter_mut().find(|p| p.name == from) else {
        return Err(format!("no project named `{from}` on disk"));
    };
    p.name = to.to_string();
    save(root, &defs)
}

pub fn remove(root: &Path, name: &str) -> Result<(), String> {
    let mut defs = load(root);
    let before = defs.len();
    defs.retain(|p| p.name != name);
    if defs.len() == before {
        return Err(format!("no project named `{name}` on disk"));
    }
    save(root, &defs)
}
