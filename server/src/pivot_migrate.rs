use std::collections::HashMap;
use std::path::Path;

use serde_json::{json, Map, Value};

const MARK_KEY: &str = "pivot_v1";

fn empty(v: Option<&Value>) -> bool {
    match v {
        None | Some(Value::Null) => true,
        Some(Value::String(s)) => s.trim().is_empty(),
        Some(Value::Array(a)) => a.is_empty(),
        Some(Value::Object(o)) => o.is_empty(),
        _ => false,
    }
}

fn ancestors(name: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut path = String::new();
    for part in name.split('/') {
        if !path.is_empty() {
            path.push('/');
        }
        path.push_str(part);
        out.push(path.clone());
    }
    out
}

fn normalize_projects(root: &Path) {
    let mut defs = crate::projects_disk::load(root);
    let index: HashMap<(String, String, String), Map<String, Value>> = defs
        .iter()
        .map(|d| ((d.team.clone(), d.activity.clone(), d.name.clone()), d.settings.clone()))
        .collect();
    for def in &mut defs {
        let chain = ancestors(&def.name);
        let mut merged = Map::new();
        for anc in &chain {
            if let Some(props) = index.get(&(def.team.clone(), def.activity.clone(), anc.clone())) {
                for (k, v) in props {
                    if !v.is_null() {
                        merged.insert(k.clone(), v.clone());
                    }
                }
            }
        }
        for (k, v) in &def.settings {
            if !v.is_null() {
                merged.insert(k.clone(), v.clone());
            }
        }
        // Legacy agents -> unified participants template.
        if empty(merged.get("participants")) {
            if let Some(agents) = merged.get("agents").and_then(Value::as_array) {
                let list: Vec<Value> = agents
                    .iter()
                    .filter_map(Value::as_str)
                    .map(|s| s.trim().trim_start_matches('@'))
                    .filter(|s| !s.is_empty())
                    .map(|s| json!({ "kind": "agent", "handle": s }))
                    .collect();
                if !list.is_empty() {
                    merged.insert("participants".into(), Value::Array(list));
                }
            }
        }
        merged.remove("agents");
        merged.remove("leadReasoning");
        let routing = merged
            .get("routing")
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|s| matches!(*s, "everyone" | "lead"))
            .unwrap_or("everyone");
        merged.insert("routing".into(), json!(routing));
        def.settings = merged;
    }
    let _ = crate::projects_disk::save(root, &defs);
    let _ = crate::projects_disk::sync(root);
}

fn migrate_sessions(root: &Path) {
    let _ = crate::db::with(root, |c| {
        let marker: Option<String> = c
            .query_row("SELECT value FROM chat_state WHERE key = ?1", [MARK_KEY], |r| {
                r.get::<_, String>(0)
            })
            .ok();
        if marker.is_some() {
            return;
        }
        {
            let mut props: HashMap<String, Value> = HashMap::new();
            if let Ok(mut st) = c.prepare("SELECT name, settings FROM projects") {
                if let Ok(rows) = st.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?))) {
                    for (name, settings) in rows.flatten() {
                        if let Ok(v) = serde_json::from_str::<Value>(&settings) {
                            props.insert(name, v);
                        }
                    }
                }
            }
            let rows: Vec<(String, Option<String>, Option<String>, Option<String>, Option<String>, Option<String>, Option<i64>, Option<String>, Option<String>, Option<String>)> = {
                let mut out = Vec::new();
                if let Ok(mut st) = c.prepare(
                    "SELECT id, project, routing, lead, purpose, notes, memory_high, workspace_root, soul_appendage, worktree FROM conversation",
                ) {
                    if let Ok(it) = st.query_map([], |r| {
                        Ok((
                            r.get::<_, String>(0)?,
                            r.get::<_, Option<String>>(1)?,
                            r.get::<_, Option<String>>(2)?,
                            r.get::<_, Option<String>>(3)?,
                            r.get::<_, Option<String>>(4)?,
                            r.get::<_, Option<String>>(5)?,
                            r.get::<_, Option<i64>>(6)?,
                            r.get::<_, Option<String>>(7)?,
                            r.get::<_, Option<String>>(8)?,
                            r.get::<_, Option<String>>(9)?,
                        ))
                    }) {
                        for row in it.flatten() {
                            out.push(row);
                        }
                    }
                }
                out
            };
            for (id, project, routing, lead, purpose, notes, memory_high, workspace_root, soul_appendage, worktree) in rows {
                let group = project.as_deref().and_then(|p| props.get(p));
                let gp = |key: &str| group.and_then(|v| v.get(key));
                let routing = routing
                    .map(|s| s.trim().to_string())
                    .filter(|s| !s.is_empty())
                    .or_else(|| {
                        gp("routing")
                            .and_then(Value::as_str)
                            .map(str::trim)
                            .filter(|s| !s.is_empty())
                            .map(str::to_string)
                    })
                    .unwrap_or_else(|| "everyone".to_string());
                let routing = if matches!(routing.as_str(), "everyone" | "lead") {
                    routing
                } else {
                    "everyone".to_string()
                };
                let lead = if routing == "lead" {
                    lead.filter(|s| !s.trim().is_empty()).or_else(|| {
                        gp("lead").and_then(Value::as_str).map(str::to_string)
                    })
                } else {
                    lead.filter(|s| !s.trim().is_empty())
                };
                let purpose = purpose
                    .filter(|s| !s.trim().is_empty())
                    .or_else(|| gp("purpose").and_then(Value::as_str).map(str::to_string));
                let notes = notes
                    .filter(|s| !s.trim().is_empty())
                    .or_else(|| gp("notes").and_then(Value::as_str).map(str::to_string));
                let soul = soul_appendage
                    .filter(|s| !s.trim().is_empty())
                    .or_else(|| gp("soul").and_then(Value::as_str).map(str::to_string));
                let memory = memory_high.or_else(|| gp("memoryHigh").and_then(Value::as_i64));
                let workspace = workspace_root
                    .filter(|s| !s.trim().is_empty())
                    .or_else(|| gp("workspaceRoot").and_then(Value::as_str).map(str::to_string));
                let worktree = worktree
                    .filter(|s| !s.trim().is_empty() && s.trim() != "null")
                    .or_else(|| {
                        gp("worktree").filter(|v| v.is_object()).map(|v| v.to_string())
                    });
                let _ = c.execute(
                    "UPDATE conversation SET routing = ?2, lead = ?3, purpose = ?4, notes = ?5, soul_appendage = ?6, memory_high = ?7, workspace_root = ?8, worktree = ?9 WHERE id = ?1",
                    rusqlite::params![id, routing, lead, purpose, notes, soul, memory, workspace, worktree],
                );
            }
            let _ = c.execute(
                "INSERT INTO chat_state (key, value) VALUES (?1, ?2) ON CONFLICT(key) DO UPDATE SET value = excluded.value",
                rusqlite::params![MARK_KEY, crate::db::now_iso()],
            );
        }
    });
}

pub fn run(root: &Path) {
    normalize_projects(root);
    migrate_sessions(root);
}