//! Agents and Workers live as `kind: Agent` / `kind: Worker` YAML resources on
//! disk under `.factory/teams/<team>/<activity>/{agents,workers}/<name>.yaml`.
//! SQLite's `agents` table is only a cache of those files.

use std::path::{Path, PathBuf};

use serde_json::{json, Map, Value};

pub const KIND_AGENT: &str = "Agent";
pub const KIND_WORKER: &str = "Worker";
pub const KINDS: &[&str] = &[KIND_AGENT, KIND_WORKER];

const LEGACY_EXPORT_KEY: &str = "agents_exported";

pub fn normalize_kind(raw: &str) -> &'static str {
    match raw.trim().to_ascii_lowercase().as_str() {
        "worker" | "workers" => KIND_WORKER,
        _ => KIND_AGENT,
    }
}

pub fn dir_name(kind: &str) -> &'static str {
    if kind == KIND_WORKER { "workers" } else { "agents" }
}

pub fn kind_dir(root: &Path, kind: &str, team: &str, activity: &str) -> PathBuf {
    crate::paths::data_dir(root)
        .join("teams")
        .join(team)
        .join(activity)
        .join(dir_name(kind))
}

pub fn resource_scope(r: &crate::resources::Resource) -> (String, String) {
    let team = crate::resources::meta(&r.doc, "team")
        .map(str::to_string)
        .or_else(|| r.scope().map(|s| s.0))
        .unwrap_or_default();
    let activity = crate::resources::meta(&r.doc, "activity")
        .map(str::to_string)
        .or_else(|| r.scope().map(|s| s.1))
        .unwrap_or_default();
    (team, activity)
}

pub fn resource_name(r: &crate::resources::Resource) -> String {
    crate::resources::meta(&r.doc, "name")
        .map(str::to_string)
        .unwrap_or_else(|| r.stem())
}

pub fn resource_description(r: &crate::resources::Resource) -> String {
    crate::resources::meta(&r.doc, "description")
        .map(str::to_string)
        .or_else(|| {
            crate::resources::field(&r.doc, "description")
                .and_then(Value::as_str)
                .map(str::to_string)
        })
        .unwrap_or_default()
}

pub fn list_for(root: &Path, kind: &str, team: &str, activity: &str) -> Vec<crate::resources::Resource> {
    crate::resources::kind(root, kind)
        .into_iter()
        .filter(|r| {
            let (t, a) = resource_scope(r);
            (team.is_empty() || t == team) && (activity.is_empty() || a == activity)
        })
        .collect()
}

pub fn find_in(root: &Path, kind: &str, team: &str, name: &str) -> Option<crate::resources::Resource> {
    crate::resources::kind(root, kind).into_iter().find(|r| {
        let (t, _) = resource_scope(r);
        resource_name(r) == name && (team.is_empty() || t == team)
    })
}

pub fn find(root: &Path, kind: &str, name: &str) -> Option<crate::resources::Resource> {
    find_in(root, kind, "", name)
}

fn valid_acl(value: &str) -> bool {
    matches!(value, "none" | "always" | "ask")
}

pub fn is_terminal_tool(name: &str) -> bool {
    let lower = name.to_ascii_lowercase();
    lower.starts_with("terminal") || lower.starts_with("term_")
        || lower.ends_with("__bash") || lower.ends_with("__exec")
}

pub fn server_for_tool(name: &str) -> Option<String> {
    let (prefix, _) = name.split_once("__")?;
    let mut groups = angela::mcp_presets::names();
    groups.push(angela::harness::SANDBOX_SERVER.to_string());
    groups
        .into_iter()
        .find(|s| angela::mcp_presets::tool_prefix(s) == prefix)
}

fn bash_patterns(value: Option<&Value>) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    if let Some(list) = value.and_then(Value::as_array) {
        for v in list.iter().filter_map(Value::as_str) {
            let p = v.trim().to_string();
            if !p.is_empty() && !out.contains(&p) {
                out.push(p);
            }
        }
    } else if let Some(text) = value.and_then(Value::as_str) {
        for line in text.lines() {
            let p = line.trim().trim_start_matches('-').trim().trim_matches('"').trim_matches('\'').to_string();
            if !p.is_empty() && !out.contains(&p) {
                out.push(p);
            }
        }
    }
    out
}

fn allow_text_from(tools: &Map<String, Value>, bash: &[String]) -> String {
    let mut lines: Vec<String> = Vec::new();
    let mut keys: Vec<&String> = tools.keys().collect();
    keys.sort();
    for name in keys {
        let access = tools.get(name).and_then(Value::as_str).unwrap_or("ask");
        if access == "none" {
            continue;
        }
        if is_terminal_tool(name) && !bash.is_empty() {
            for pat in bash {
                lines.push(format!("{name}:{pat}"));
            }
        } else if access == "always" {
            lines.push(name.clone());
        } else {
            lines.push(format!("# include: {name}"));
        }
    }
    lines.join("\n")
}

fn servers_for_tools(tools: &Map<String, Value>) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for (name, access) in tools {
        if access.as_str() == Some("none") {
            continue;
        }
        if let Some(server) = server_for_tool(name) {
            if !out.contains(&server) {
                out.push(server);
            }
        }
    }
    out.sort();
    out
}

fn tool_map(value: &Value) -> Option<Map<String, Value>> {
    let obj = value.as_object()?;
    let mut out = Map::new();
    let mut keys: Vec<&String> = obj.keys().collect();
    keys.sort();
    for key in keys {
        let raw = obj.get(key).and_then(Value::as_str)?;
        let access = raw.trim().to_ascii_lowercase();
        if !valid_acl(&access) {
            return None;
        }
        out.insert(key.clone(), Value::String(access));
    }
    Some(out)
}

pub fn tools_map_from_doc(doc: &Value) -> Map<String, Value> {
    let spec = doc.get("spec").unwrap_or(doc);
    spec.get("tools")
        .or_else(|| spec.get("toolAcl"))
        .or_else(|| doc.get("tools"))
        .and_then(tool_map)
        .unwrap_or_default()
}

/// Build the internal angela agent JSON from a `kind: Agent|Worker` resource.
pub fn resource_to_agent_json(r: &crate::resources::Resource) -> Value {
    let (team, activity) = resource_scope(r);
    let name = resource_name(r);
    let description = resource_description(r);
    let mut spec: Map<String, Value> = r
        .doc
        .get("spec")
        .and_then(Value::as_object)
        .cloned()
        .unwrap_or_else(|| {
            let mut m = r.doc.as_object().cloned().unwrap_or_default();
            for k in ["apiVersion", "kind", "metadata", "team", "activity", "name", "description"] {
                m.remove(k);
            }
            m
        });

    let tools_value = spec
        .remove("tools")
        .or_else(|| spec.remove("toolAcl"))
        .or_else(|| r.doc.get("tools").cloned());
    let bash = bash_patterns(
        spec.remove("bash_allowlist")
            .or_else(|| r.doc.get("bash_allowlist").cloned())
            .as_ref(),
    );
    spec.remove("policyMode");
    if let Some(v) = spec.remove("reasoningEffort") {
        spec.entry("reasoning".to_string()).or_insert(v);
    }
    // The on-disk resource stores the system prompt as `system`; the UI and
    // angela's agent JSON speak `soul`.
    if !spec.contains_key("soul") {
        if let Some(system) = spec.get("system").and_then(Value::as_str) {
            spec.insert("soul".into(), Value::String(system.to_string()));
        }
    }

    if let Some(tools) = tools_value.as_ref().and_then(tool_map) {
        spec.remove("allowlist");
        spec.remove("toolsEnabled");
        spec.remove("aliases");
        let explicit_mcp = spec.remove("mcp");
        let mut active = Map::new();
        for (k, v) in &tools {
            if v.as_str() != Some("none") {
                active.insert(k.clone(), v.clone());
            }
        }
        spec.insert("tools".into(), Value::Object(active));
        let enabled: Vec<Value> = tools
            .iter()
            .filter(|(_, v)| v.as_str() != Some("none"))
            .map(|(k, _)| Value::String(k.clone()))
            .collect();
        if enabled.is_empty() {
            spec.insert("toolsEnabled".into(), json!(["__none__"]));
        } else {
            spec.insert("toolsEnabled".into(), Value::Array(enabled));
        }
        spec.insert("allowlist".into(), Value::String(allow_text_from(&tools, &bash)));
        let mut servers = servers_for_tools(&tools);
        if let Some(existing) = explicit_mcp.as_ref().and_then(Value::as_array) {
            for s in existing.iter().filter_map(Value::as_str) {
                if !servers.iter().any(|x| x == s) {
                    servers.push(s.to_string());
                }
            }
            servers.sort();
        }
        if !servers.is_empty() {
            spec.insert("mcp".into(), json!(servers));
        }
    }

    let mut out = Value::Object(spec);
    if let Some(obj) = out.as_object_mut() {
        obj.insert("name".into(), json!(name));
        if !description.is_empty() {
            obj.insert("description".into(), json!(description));
        }
        if obj.get("icon").and_then(Value::as_str).map(str::trim).unwrap_or_default().is_empty() {
            obj.insert("icon".into(), json!("robot"));
        }
        obj.insert("team".into(), json!(team));
        obj.insert("activity".into(), json!(activity));
        obj.insert("kind".into(), json!(r.kind));
        obj.insert("path".into(), json!(r.path.to_string_lossy()));
    }
    out
}

/// Build the canonical YAML document for a `kind: Agent|Worker` resource from
/// the agent JSON used by the UI / angela cache.
pub fn doc_from_agent_json(
    kind: &str,
    team: &str,
    activity: &str,
    name: &str,
    description: &str,
    agent: &Value,
    existing_spec: Option<&Map<String, Value>>,
) -> Value {
    let kind = normalize_kind(kind);
    let mut spec: Map<String, Value> = existing_spec.cloned().unwrap_or_default();
    // These are derived / legacy keys; rebuild them below.
    for key in [
        "apiVersion", "kind", "metadata", "team", "activity", "name", "description",
        "tools", "toolAcl", "allowlist", "policyMode", "toolsEnabled", "aliases",
        "soul", "system", "reasoningEffort",
    ] {
        spec.remove(key);
    }

    if let Some(obj) = agent.as_object() {
        for (k, v) in obj {
            if matches!(
                k.as_str(),
                "id" | "agentFile" | "agentfile" | "apiVersion" | "kind" | "metadata"
                    | "team" | "activity" | "name" | "description" | "toolAcl" | "tools"
                    | "allowlist" | "policyMode" | "toolsEnabled" | "aliases" | "soul"
                    | "system" | "mcp" | "path"
            ) {
                continue;
            }
            if v.is_null() {
                spec.remove(k);
            } else {
                spec.insert(k.clone(), v.clone());
            }
        }
        let system = obj
            .get("soul")
            .and_then(Value::as_str)
            .or_else(|| obj.get("system").and_then(Value::as_str))
            .unwrap_or_default();
        if !system.trim().is_empty() {
            spec.insert("system".into(), Value::String(system.to_string()));
        }
    }

    let tools_value = agent
        .get("toolAcl")
        .or_else(|| agent.get("tools"));
    if let Some(tools) = tools_value.and_then(tool_map) {
        let mut active = Map::new();
        for (k, v) in &tools {
            if v.as_str() != Some("none") {
                active.insert(k.clone(), v.clone());
            }
        }
        // Persist the explicit acl even when every tool is "none": an empty
        // map means "no tools", while a missing key would reload as the
        // catalog defaults (everything ask).
        spec.insert("tools".into(), Value::Object(active.clone()));
        if !active.is_empty() {
            let mut servers = servers_for_tools(&active);
            if let Some(existing) = existing_spec
                .and_then(|s| s.get("mcp"))
                .and_then(Value::as_array)
            {
                for s in existing.iter().filter_map(Value::as_str) {
                    if !servers.iter().any(|x| x == s) {
                        servers.push(s.to_string());
                    }
                }
                servers.sort();
            }
            if !servers.is_empty() {
                spec.insert("mcp".into(), json!(servers));
            } else {
                spec.remove("mcp");
            }
        } else {
            spec.remove("mcp");
        }
    }

    let mut metadata = json!({"team": team, "activity": activity, "name": name});
    if !description.trim().is_empty() {
        metadata["description"] = Value::String(description.trim().to_string());
    }
    json!({
        "apiVersion": crate::resources::API_VERSION,
        "kind": kind,
        "metadata": metadata,
        "spec": Value::Object(spec),
    })
}

pub fn write_from_agent_json(
    root: &Path,
    kind: &str,
    team: &str,
    activity: &str,
    name: &str,
    description: &str,
    agent: &Value,
    existing_spec: Option<&Map<String, Value>>,
) -> Option<PathBuf> {
    let kind = normalize_kind(kind);
    if team.is_empty() || activity.is_empty() || name.trim().is_empty() {
        return None;
    }
    let doc = doc_from_agent_json(kind, team, activity, name, description, agent, existing_spec);
    let dir = kind_dir(root, kind, team, activity);
    std::fs::create_dir_all(&dir).ok()?;
    let path = dir.join(format!("{name}.yaml"));
    let text = serde_yaml::to_string(&doc).ok()?;
    std::fs::write(&path, text).ok()?;
    Some(path)
}

pub fn remove_resource(root: &Path, kind: &str, name: &str) {
    let kind = normalize_kind(kind);
    if name.is_empty() {
        return;
    }
    for (team, activity) in crate::teams::scope_pairs(root) {
        for ext in ["yaml", "yml"] {
            let _ = std::fs::remove_file(kind_dir(root, kind, &team, &activity).join(format!("{name}.{ext}")));
        }
    }
}

pub fn remove_for(root: &Path, kind: &str, team: &str, activity: &str, name: &str) {
    let kind = normalize_kind(kind);
    if name.is_empty() {
        return;
    }
    if !team.is_empty() && !activity.is_empty() {
        for ext in ["yaml", "yml"] {
            let _ = std::fs::remove_file(kind_dir(root, kind, team, activity).join(format!("{name}.{ext}")));
        }
    } else {
        remove_resource(root, kind, name);
    }
}

pub fn def_from_resource(
    r: &crate::resources::Resource,
    name_override: Option<&str>,
) -> angela::agent_loader::AgentDef {
    let mut doc = resource_to_agent_json(r);
    let fallback = resource_name(r);
    let name = name_override
        .map(str::to_string)
        .filter(|n| !n.trim().is_empty())
        .unwrap_or(fallback);
    if let Some(obj) = doc.as_object_mut() {
        obj.insert("name".into(), json!(name));
    }
    angela::agent_loader::from_json(&name, &doc, Some(r.path.to_string_lossy().into_owned()))
}

fn state_get(root: &Path, key: &str) -> Option<String> {
    crate::db::with(root, |c| {
        c.query_row("SELECT value FROM chat_state WHERE key = ?1", [key], |r| r.get::<_, String>(0))
            .ok()
    })
    .ok()
    .flatten()
}

fn state_set(root: &Path, key: &str, value: &str) {
    let _ = crate::db::with(root, |c| {
        c.execute(
            "INSERT INTO chat_state (key, value) VALUES (?1, ?2) ON CONFLICT(key) DO UPDATE SET value = excluded.value",
            rusqlite::params![key, value],
        )
    });
}

/// One-time promotion of legacy sqlite-only agents to disk YAML files.
fn export_legacy_sqlite_agents(root: &Path, catalog: &crate::toolfns::Catalog) {
    let store = &crate::api::angela(0).state.store;
    let agents = store.agents().list();
    if agents.is_empty() {
        return;
    }
    let default_scope = crate::teams::scope_pairs(root)
        .into_iter()
        .next()
        .unwrap_or_else(|| ("home".into(), "random".into()));
    for def in agents {
        let name = def.name.clone();
        if find(root, KIND_AGENT, &name).is_some() || find(root, KIND_WORKER, &name).is_some() {
            continue;
        }
        let (team, activity) = crate::db::with(root, |c| {
            c.query_row(
                "SELECT COALESCE(team, ''), COALESCE(activity, '') FROM agents WHERE name = ?1",
                [&name],
                |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)),
            )
            .ok()
        })
        .ok()
        .flatten()
        .filter(|(t, a)| !t.is_empty() && !a.is_empty())
        .unwrap_or_else(|| default_scope.clone());
        let mut agent = def.to_json();
        let acl = crate::tool_acl::effective(&agent, catalog);
        if let Some(obj) = agent.as_object_mut() {
            obj.insert("toolAcl".into(), Value::Object(acl));
        }
        let mut bash: Vec<String> = Vec::new();
        for raw in def.allowlist.lines() {
            let line = raw.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let Some((tool, pat)) = line.split_once(':') else { continue };
            let tool = tool.trim();
            let pat = pat.trim();
            if !is_terminal_tool(tool) || pat.is_empty() {
                continue;
            }
            if !bash.contains(&pat.to_string()) {
                bash.push(pat.to_string());
            }
        }
        let mut spec_extra = Map::new();
        if !bash.is_empty() {
            spec_extra.insert("bash_allowlist".into(), json!(bash));
        }
        let legacy_mcp: Vec<String> = def.mcp.clone();
        if !legacy_mcp.is_empty() {
            spec_extra.insert("mcp".into(), json!(legacy_mcp));
        }
        let existing_spec = if spec_extra.is_empty() { None } else { Some(spec_extra) };
        if write_from_agent_json(
            root,
            KIND_AGENT,
            &team,
            &activity,
            &name,
            &def.description,
            &agent,
            existing_spec.as_ref(),
        )
        .is_none()
        {
            eprintln!("agents: could not export legacy agent {name} to disk");
        }
    }
}

pub fn sync_from_disk(root: &Path) {
    let server = crate::api::angela(0);
    let catalog = crate::toolfns::catalog(&server.state);
    if state_get(root, LEGACY_EXPORT_KEY).is_none() {
        export_legacy_sqlite_agents(root, &catalog);
        state_set(root, LEGACY_EXPORT_KEY, &crate::db::now_iso());
    }

    let store = &server.state.store;
    let mut seen: Vec<String> = Vec::new();
    for kind in KINDS {
        for r in crate::resources::kind(root, *kind) {
            let (team, activity) = resource_scope(&r);
            if team.is_empty() || activity.is_empty() {
                continue;
            }
            let name = resource_name(&r);
            if name.is_empty() {
                continue;
            }
            let def = def_from_resource(&r, None);
            let existing = store.agents().get(&name);
            let previous = existing.as_ref().map(|_| name.as_str());
            if let Err(err) = store.agents().save(&def, previous) {
                eprintln!("agents: could not cache {} from {}: {err}", name, r.path.display());
                continue;
            }
            let _ = crate::db::with(root, |c| {
                c.execute(
                    "UPDATE agents SET kind = ?2, team = ?3, activity = ?4 WHERE name = ?1",
                    rusqlite::params![name, kind, team, activity],
                )
            });
            if !seen.contains(&name) {
                seen.push(name);
            }
        }
    }

    // Disk is authoritative: drop cache rows that no longer have a file.
    let cached: Vec<String> = crate::db::with(root, |c| {
        let mut st = c.prepare("SELECT name FROM agents").ok()?;
        let rows = st
            .query_map([], |r| r.get::<_, String>(0))
            .ok()?
            .filter_map(|r| r.ok())
            .collect::<Vec<_>>();
        Some(rows)
    })
    .ok()
    .flatten()
    .unwrap_or_default();
    for name in cached {
        if !seen.contains(&name) && !name.contains('.') {
            let _ = store.agents().delete(&name);
        }
    }
}

/// Find a Worker definition for a team (any activity), used by Factory
/// blueprint/automation resolution.
pub fn worker_for_team(root: &Path, team: &str, name: &str) -> Option<crate::resources::Resource> {
    find_in(root, KIND_WORKER, team, name)
}

pub fn worker_def_for_team(
    root: &Path,
    team: &str,
    name: &str,
    qualified_name: &str,
) -> Option<angela::agent_loader::AgentDef> {
    let r = worker_for_team(root, team, name)?;
    Some(def_from_resource(&r, Some(qualified_name)))
}
