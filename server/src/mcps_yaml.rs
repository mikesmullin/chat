use std::path::{Path, PathBuf};

use serde_json::Value;

/// Per-scope MCP enablement lives in `.factory/teams/<team>/<activity>/mcp.yaml`
/// (one `McpScope` doc per scope). The global catalog of available servers stays
/// in `mcp.json`; this file only records which of them are enabled for a scope.
pub fn scope_path(root: &Path, team: &str, activity: &str) -> PathBuf {
    angela::db::data_dir(root)
        .join("teams")
        .join(team)
        .join(activity)
        .join("mcp.yaml")
}

#[derive(Clone, Debug)]
pub struct ScopeMcps {
    pub team: String,
    pub activity: String,
    pub enabled: Vec<String>,
}

fn scalar(s: &str) -> String {
    let reserved = ["true", "false", "null", "~", "yes", "no", "on", "off"];
    let needs_quote = s.is_empty()
        || s.trim() != s
        || s.chars().any(|c| ":#{}[],&*!|>'\"%@`".contains(c))
        || s.contains(": ")
        || s.contains(" #")
        || reserved.contains(&s.to_ascii_lowercase().as_str());
    if needs_quote {
        serde_json::to_string(s).unwrap_or_else(|_| format!("\"{s}\""))
    } else {
        s.to_string()
    }
}

fn parse_enabled(doc: &Value) -> Vec<String> {
    crate::resources::field(doc, "enabled")
        .and_then(Value::as_array)
        .map(|a| {
            a.iter()
                .filter_map(|v| v.as_str())
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
                .collect()
        })
        .unwrap_or_default()
}

fn is_scope(doc: &Value) -> bool {
    doc.get("apiVersion").and_then(Value::as_str) == Some(crate::resources::API_VERSION)
        && doc.get("kind").and_then(Value::as_str) == Some("McpScope")
}

/// One-time migration: convert the legacy single `.factory/mcps.yaml`
/// (multi-doc `McpScope` stream) into per-scope `teams/<team>/<activity>/mcp.yaml`
/// files, then remove the legacy file. Idempotent — a no-op once the file is gone.
fn migrate_legacy(root: &Path) {
    let legacy = angela::db::data_dir(root).join("mcps.yaml");
    let Ok(text) = std::fs::read_to_string(&legacy) else { return };
    let Ok(docs) = crate::jobs::yaml::parse_documents(&text) else {
        eprintln!("mcps: could not parse legacy {}", legacy.display());
        return;
    };
    for doc in docs {
        if !is_scope(&doc) {
            continue;
        }
        let team = crate::resources::meta(&doc, "team").unwrap_or("").to_string();
        let activity = crate::resources::meta(&doc, "activity").unwrap_or("").to_string();
        if team.is_empty() || activity.is_empty() {
            continue;
        }
        let _ = write_scope(root, &team, &activity, &parse_enabled(&doc));
    }
    let _ = std::fs::remove_file(&legacy);
}

fn write_scope(root: &Path, team: &str, activity: &str, enabled: &[String]) -> Result<(), String> {
    let path = scope_path(root, team, activity);
    if let Some(dir) = path.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    let mut out = String::from("# MCP servers enabled for this team->activity scope.\n");
    out.push_str("apiVersion: chat/v1\nkind: McpScope\nmetadata:\n");
    out.push_str(&format!("  team: {}\n  activity: {}\n", scalar(team), scalar(activity)));
    out.push_str("spec:\n  enabled:\n");
    for name in enabled {
        out.push_str(&format!("    - {}\n", scalar(name)));
    }
    std::fs::write(&path, out).map_err(|e| e.to_string())
}

/// Every scope that has an `mcp.yaml`, across all team->activity dirs.
pub fn load(root: &Path) -> Vec<ScopeMcps> {
    migrate_legacy(root);
    let mut out = Vec::new();
    let teams_dir = angela::db::data_dir(root).join("teams");
    let Ok(teams) = std::fs::read_dir(&teams_dir) else { return out };
    for t in teams.flatten() {
        if !t.path().is_dir() {
            continue;
        }
        let team = t.file_name().to_string_lossy().to_string();
        let Ok(acts) = std::fs::read_dir(t.path()) else { continue };
        for a in acts.flatten() {
            if !a.path().is_dir() {
                continue;
            }
            let activity = a.file_name().to_string_lossy().to_string();
            let Ok(text) = std::fs::read_to_string(a.path().join("mcp.yaml")) else { continue };
            let Ok(docs) = crate::jobs::yaml::parse_documents(&text) else {
                eprintln!("mcps: could not parse {}", a.path().join("mcp.yaml").display());
                continue;
            };
            for doc in docs {
                if is_scope(&doc) {
                    out.push(ScopeMcps {
                        team: team.clone(),
                        activity: activity.clone(),
                        enabled: parse_enabled(&doc),
                    });
                }
            }
        }
    }
    out
}

/// The MCP servers enabled for a scope. A scope with no `mcp.yaml` has none.
pub fn enabled_for(root: &Path, team: &str, activity: &str) -> Vec<String> {
    migrate_legacy(root);
    let Ok(text) = std::fs::read_to_string(scope_path(root, team, activity)) else {
        return Vec::new();
    };
    let Ok(docs) = crate::jobs::yaml::parse_documents(&text) else {
        return Vec::new();
    };
    for doc in docs {
        if is_scope(&doc) {
            return parse_enabled(&doc);
        }
    }
    Vec::new()
}

/// Enable or disable one MCP for a scope, writing that scope's `mcp.yaml`.
pub fn set_enabled(root: &Path, team: &str, activity: &str, name: &str, enabled: bool) -> Result<(), String> {
    let team = team.trim();
    let activity = activity.trim();
    let name = name.trim();
    if team.is_empty() || activity.is_empty() || name.is_empty() {
        return Err("team, activity and name are required".into());
    }
    let mut list = enabled_for(root, team, activity);
    if enabled {
        if !list.iter().any(|n| n == name) {
            list.push(name.to_string());
        }
    } else {
        list.retain(|n| n != name);
    }
    write_scope(root, team, activity, &list)
}