use std::path::{Path, PathBuf};

use serde_json::Value;

/// `mcps.yaml` records which MCP servers are enabled for each
/// team->activity scope. Inclusion in the list means enabled. MCP definitions
/// and connected state stay global (`mcp.json` / the running MCP pool).
pub fn yaml_path(root: &Path) -> PathBuf {
    angela::db::data_dir(root).join("mcps.yaml")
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

fn field(item: &Value, key: &str) -> String {
    item.get(key).and_then(Value::as_str).unwrap_or("").trim().to_string()
}

pub fn load(root: &Path) -> Vec<ScopeMcps> {
    let Ok(text) = std::fs::read_to_string(yaml_path(root)) else {
        return Vec::new();
    };
    let Ok(docs) = crate::jobs::yaml::parse_documents(&text) else {
        eprintln!("mcps: could not parse {}", yaml_path(root).display());
        return Vec::new();
    };
    let mut out = Vec::new();
    for doc in docs {
        if doc.get("apiVersion").and_then(Value::as_str) != Some(crate::resources::API_VERSION) {
            continue;
        }
        if doc.get("kind").and_then(Value::as_str) != Some("McpScope") {
            continue;
        }
        let it = &doc;
        let team = crate::resources::meta(it, "team").unwrap_or("").to_string();
        let activity = crate::resources::meta(it, "activity").unwrap_or("").to_string();
        if team.is_empty() || activity.is_empty() {
            continue;
        }
        let enabled = crate::resources::field(it, "enabled")
            .and_then(Value::as_array)
            .map(|a| {
                a.iter()
                    .filter_map(|v| v.as_str())
                    .map(|s| s.trim().to_string())
                    .filter(|s| !s.is_empty())
                    .collect()
            })
            .unwrap_or_default();
        out.push(ScopeMcps { team, activity, enabled });
    }
    out
}

pub fn save(root: &Path, scopes: &[ScopeMcps]) -> Result<(), String> {
    let mut out = String::from(
        "# MCP servers enabled per team->activity. Listing a server here means it is\n\
         # enabled for that scope (connected state stays global in mcp.json).\n",
    );
    for (idx, s) in scopes.iter().enumerate() {
        if idx > 0 {
            out.push_str("---\n");
        }
        out.push_str("apiVersion: chat/v1\nkind: McpScope\nmetadata:\n");
        out.push_str(&format!("  team: {}\n", scalar(&s.team)));
        out.push_str(&format!("  activity: {}\n", scalar(&s.activity)));
        out.push_str("spec:\n  enabled:\n");
        for name in &s.enabled {
            out.push_str(&format!("    - {}\n", scalar(name)));
        }
    }
    let path = yaml_path(root);
    if let Some(dir) = path.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    std::fs::write(&path, out).map_err(|e| e.to_string())
}

/// The MCP servers enabled for a scope. A scope absent from the file has none.
pub fn enabled_for(root: &Path, team: &str, activity: &str) -> Vec<String> {
    load(root)
        .into_iter()
        .find(|s| s.team == team && s.activity == activity)
        .map(|s| s.enabled)
        .unwrap_or_default()
}

/// Enable or disable one MCP for a scope, writing mcps.yaml.
pub fn set_enabled(root: &Path, team: &str, activity: &str, name: &str, enabled: bool) -> Result<(), String> {
    let team = team.trim();
    let activity = activity.trim();
    let name = name.trim();
    if team.is_empty() || activity.is_empty() || name.is_empty() {
        return Err("team, activity and name are required".into());
    }
    let mut scopes = load(root);
    let idx = match scopes.iter().position(|s| s.team == team && s.activity == activity) {
        Some(i) => i,
        None => {
            scopes.push(ScopeMcps {
                team: team.to_string(),
                activity: activity.to_string(),
                enabled: Vec::new(),
            });
            scopes.len() - 1
        }
    };
    let list = &mut scopes[idx].enabled;
    if enabled {
        if !list.iter().any(|n| n == name) {
            list.push(name.to_string());
        }
    } else {
        list.retain(|n| n != name);
    }
    save(root, &scopes)
}
