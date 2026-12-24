use std::path::{Path, PathBuf};

use rusqlite::Connection;
use serde_json::Value;

const RESERVED: &[&str] = &[
    "bin", "artifacts", "agents", "jobs", "automations", "webhooks", "worktrees", "projects",
];

fn reserved(name: &str) -> bool {
    name.starts_with('.') || RESERVED.contains(&name)
}

fn data_dir(root: &Path) -> PathBuf {
    angela::db::data_dir(root)
}

pub fn yaml_path(root: &Path) -> PathBuf {
    data_dir(root).join("repos.yaml")
}

pub fn scope_path(root: &Path, team: &str, activity: &str) -> PathBuf {
    data_dir(root).join("teams").join(team).join(activity).join("repos.yaml")
}

#[derive(Clone, Debug)]
pub struct RepoDef {
    pub team: String,
    pub activity: String,
    pub name: String,
    pub path: String,
    pub description: String,
    pub default_branch: String,
}

fn scalar(s: &str) -> String {
    let reserved_words = ["true", "false", "null", "~", "yes", "no", "on", "off"];
    let needs_quote = s.is_empty()
        || s.trim() != s
        || s.chars().any(|c| ":#{}[],&*!|>'\"%@`".contains(c))
        || s.contains(": ")
        || s.contains(" #")
        || reserved_words.contains(&s.to_ascii_lowercase().as_str());
    if needs_quote {
        serde_json::to_string(s).unwrap_or_else(|_| format!("\"{s}\""))
    } else {
        s.to_string()
    }
}

fn field(item: &Value, key: &str) -> String {
    item.get(key)
        .and_then(Value::as_str)
        .unwrap_or("")
        .trim()
        .to_string()
}

fn parse_items(doc: &Value, team: &str, activity: &str) -> Vec<RepoDef> {
    let Some(items) = doc.as_array() else { return Vec::new() };
    items
        .iter()
        .filter_map(|it| {
            let name = field(it, "name");
            let path = field(it, "path");
            if name.is_empty() || path.is_empty() {
                return None;
            }
            let default_branch = {
                let b = field(it, "default_branch");
                if b.is_empty() { "main".to_string() } else { b }
            };
            let scope_team = if team.is_empty() { field(it, "team") } else { team.to_string() };
            let scope_activity = if activity.is_empty() { field(it, "activity") } else { activity.to_string() };
            Some(RepoDef {
                team: scope_team,
                activity: scope_activity,
                name,
                path,
                description: field(it, "description"),
                default_branch,
            })
        })
        .collect()
}

fn scope_files(root: &Path) -> Vec<(String, String, PathBuf)> {
    let base = data_dir(root).join("teams");
    let mut out = Vec::new();
    let Ok(teams) = std::fs::read_dir(&base) else { return out };
    for tentry in teams.flatten() {
        let tpath = tentry.path();
        if !tpath.is_dir() { continue; }
        let team = tpath.file_name().and_then(|n| n.to_str()).unwrap_or_default().to_string();
        if reserved(&team) { continue; }
        let Ok(acts) = std::fs::read_dir(&tpath) else { continue };
        for aentry in acts.flatten() {
            let apath = aentry.path();
            if !apath.is_dir() { continue; }
            let activity = apath.file_name().and_then(|n| n.to_str()).unwrap_or_default().to_string();
            if reserved(&activity) { continue; }
            let path = apath.join("repos.yaml");
            if path.is_file() {
                out.push((team.clone(), activity, path));
            }
        }
    }
    out
}

pub fn load(root: &Path) -> Vec<RepoDef> {
    let mut out = Vec::new();
    for r in crate::resources::kind(root, "Repo") {
        let path_scope = r.scope();
        let team = crate::resources::meta(&r.doc, "team")
            .map(str::to_string)
            .unwrap_or_else(|| path_scope.as_ref().map(|s| s.0.clone()).unwrap_or_default());
        let activity = crate::resources::meta(&r.doc, "activity")
            .map(str::to_string)
            .unwrap_or_else(|| path_scope.as_ref().map(|s| s.1.clone()).unwrap_or_default());
        if team.is_empty() || activity.is_empty() {
            continue;
        }
        let mut add_item = |it: &Value, fallback_name: &str| {
            let name = {
                let n = field(it, "name");
                if n.is_empty() { fallback_name.to_string() } else { n }
            };
            let path = field(it, "path");
            if name.is_empty() || path.is_empty() {
                return;
            }
            let branch = {
                let b = field(it, "branch");
                if b.is_empty() {
                    let old = field(it, "default_branch");
                    if old.is_empty() { "main".to_string() } else { old }
                } else {
                    b
                }
            };
            out.push(RepoDef {
                team: team.clone(),
                activity: activity.clone(),
                name,
                path,
                description: field(it, "description"),
                default_branch: branch,
            });
        };
        if let Some(items) = crate::resources::field(&r.doc, "repositories")
            .or_else(|| r.doc.get("repos"))
            .and_then(Value::as_array)
        {
            let stem = r.stem();
            for it in items {
                add_item(it, &stem);
            }
        } else if r.doc.get("name").is_some() || r.doc.get("path").is_some() {
            let stem = r.stem();
            add_item(&r.doc, &stem);
        }
    }
    if out.is_empty() {
        let path = yaml_path(root);
        let Ok(text) = std::fs::read_to_string(&path) else { return out };
        let doc = crate::jobs::yaml::parse(&text).unwrap_or(Value::Null);
        return parse_items(&doc, "", "");
    }
    out
}

pub fn save(root: &Path, repos: &[RepoDef]) -> Result<(), String> {
    let mut groups: std::collections::BTreeMap<(String, String), Vec<RepoDef>> = std::collections::BTreeMap::new();
    for r in repos {
        if r.team.is_empty() || r.activity.is_empty() {
            continue;
        }
        groups.entry((r.team.clone(), r.activity.clone())).or_default().push(r.clone());
    }
    for (team, activity, _) in scope_files(root) {
        groups.entry((team, activity)).or_default();
    }
    for ((team, activity), rows) in groups {
        write_scope(root, &team, &activity, &rows)?;
    }
    Ok(())
}

pub fn ensure(root: &Path, def: RepoDef) -> Result<(), String> {
    let mut repos = load(root);
    if let Some(existing) = repos
        .iter_mut()
        .find(|r| r.team == def.team && r.activity == def.activity && r.name == def.name)
    {
        *existing = def;
    } else {
        repos.push(def);
    }
    save(root, &repos)
}

pub fn remove(root: &Path, team: &str, activity: &str, name: &str) -> Result<(), String> {
    let mut repos = load(root);
    repos.retain(|r| !(r.team == team && r.activity == activity && r.name == name));
    save(root, &repos)
}

pub fn update(
    root: &Path,
    team: &str,
    activity: &str,
    name: &str,
    description: Option<&str>,
    default_branch: Option<&str>,
) -> Result<(), String> {
    let mut repos = load(root);
    for r in &mut repos {
        if r.team == team && r.activity == activity && r.name == name {
            if let Some(d) = description {
                r.description = d.to_string();
            }
            if let Some(b) = default_branch {
                if !b.trim().is_empty() {
                    r.default_branch = b.trim().to_string();
                }
            }
        }
    }
    save(root, &repos)
}

pub fn sync(c: &Connection, root: &Path) {
    let files = scope_files(root);
    if files.is_empty() && !yaml_path(root).exists() {
        return;
    }
    let defs = load(root);
    let now = crate::db::now_iso();
    let mut keep: Vec<String> = Vec::new();
    for d in &defs {
        let existing_id: Option<String> = c
            .query_row(
                "SELECT id FROM repos WHERE team = ?1 AND activity = ?2 AND name = ?3",
                rusqlite::params![d.team, d.activity, d.name],
                |r| r.get(0),
            )
            .ok();
        let id = existing_id.unwrap_or_else(|| {
            let base = crate::vcs::id_for("r", &d.path);
            let taken: bool = c
                .query_row("SELECT 1 FROM repos WHERE id = ?1", [&base], |_| Ok(true))
                .unwrap_or(false);
            if taken {
                crate::vcs::id_for("r", &format!("{}/{}/{}", d.team, d.activity, d.path))
            } else {
                base
            }
        });
        keep.push(id.clone());
        let _ = c.execute(
            "INSERT INTO repos (id, team, activity, name, path, description, default_branch, settings, created_at, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, '{}', ?8, ?8)
             ON CONFLICT(id) DO UPDATE SET
               team = excluded.team, activity = excluded.activity, name = excluded.name,
               path = excluded.path, description = excluded.description,
               default_branch = excluded.default_branch, updated_at = excluded.updated_at",
            rusqlite::params![id, d.team, d.activity, d.name, d.path, d.description, d.default_branch, now],
        );
    }
    if keep.is_empty() {
        let _ = c.execute("DELETE FROM repos", []);
    } else {
        let ph: Vec<String> = keep.iter().map(|_| "?".to_string()).collect();
        let sql = format!("DELETE FROM repos WHERE id NOT IN ({})", ph.join(","));
        let _ = c.execute(&sql, rusqlite::params_from_iter(keep.iter()));
    }
}fn write_scope(root: &Path, team: &str, activity: &str, repos: &[RepoDef]) -> Result<(), String> {
    let path = scope_path(root, team, activity);
    if repos.is_empty() {
        let _ = std::fs::remove_file(&path);
        return Ok(());
    }
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    }
    let mut out = String::from("apiVersion: chat/v1\nkind: Repo\nmetadata:\n");
    out.push_str(&format!("  team: {}\n", scalar(team)));
    out.push_str(&format!("  activity: {}\n", scalar(activity)));
    out.push_str("spec:\n  repositories:\n");
    for r in repos {
        out.push_str(&format!("    - name: {}\n", scalar(&r.name)));
        out.push_str(&format!("      path: {}\n", scalar(&r.path)));
        if !r.description.is_empty() {
            out.push_str(&format!("      description: {}\n", scalar(&r.description)));
        }
        if r.default_branch != "main" {
            out.push_str(&format!("      branch: {}\n", scalar(&r.default_branch)));
        }
    }
    std::fs::write(&path, out).map_err(|e| e.to_string())
}


