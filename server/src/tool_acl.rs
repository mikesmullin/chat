use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

use serde_json::{json, Map, Value};

use crate::toolfns::Catalog;

pub const NONE: &str = angela::agent_loader::ACL_NONE;
pub const ALWAYS: &str = angela::agent_loader::ACL_ALWAYS;
pub const ASK: &str = angela::agent_loader::ACL_ASK;

const NONE_SENTINEL: &str = "__none__";
const ASK_MARKER: &str = angela::agent_loader::ACL_ASK_MARKER;

fn valid_acl(value: &str) -> bool {
    matches!(value, NONE | ALWAYS | ASK)
}

fn acl_map(aliases: &str) -> Option<Map<String, Value>> {
    let parsed: Value = serde_json::from_str(aliases.trim()).ok()?;
    let obj = parsed.as_object()?;
    let mut out = Map::new();
    for (name, value) in obj {
        let acl = value.as_str()?;
        if name.trim().is_empty() || !valid_acl(acl) {
            return None;
        }
        out.insert(name.clone(), json!(acl));
    }
    Some(out)
}

fn list_of(value: &Value) -> Vec<String> {
    value
        .as_array()
        .map(|rows| {
            rows.iter()
                .filter_map(|v| v.as_str())
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
                .collect()
        })
        .unwrap_or_default()
}

fn allow_text(value: &Value) -> String {
    value.as_str().unwrap_or_default().to_string()
}

fn mcp_groups() -> Vec<String> {
    static CACHE: OnceLock<Mutex<(Instant, Vec<String>)>> = OnceLock::new();
    let cell = CACHE.get_or_init(|| Mutex::new((Instant::now(), Vec::new())));
    let mut cached = cell.lock().unwrap();
    if !cached.1.is_empty() && cached.0.elapsed() < Duration::from_secs(30) {
        return cached.1.clone();
    }
    let mut names = angela::mcp_presets::names();
    names.push(angela::harness::SANDBOX_SERVER.to_string());
    names.sort();
    names.dedup();
    *cached = (Instant::now(), names.clone());
    names
}

fn is_mcp_group(group: &str) -> bool {
    mcp_groups().iter().any(|name| name == group)
}

fn server_from_tool(tool: &str) -> Option<String> {
    let (prefix, _) = tool.split_once("__")?;
    mcp_groups()
        .into_iter()
        .find(|name| angela::mcp_presets::tool_prefix(name) == prefix)
}

fn tools_acl_map(agent: &Value) -> Option<Map<String, Value>> {
    let obj = agent.get("tools")?.as_object()?;
    let mut out = Map::new();
    for (name, value) in obj {
        let acl = value.as_str()?;
        if name.trim().is_empty() || !valid_acl(acl) {
            return None;
        }
        out.insert(name.clone(), json!(acl));
    }
    Some(out)
}

pub fn effective(agent: &Value, catalog: &Catalog) -> Map<String, Value> {
    if let Some(map) = tools_acl_map(agent) {
        return map;
    }
    let aliases = agent
        .get("aliases")
        .and_then(Value::as_str)
        .unwrap_or_default();
    if let Some(map) = acl_map(aliases) {
        return map;
    }

    let servers = list_of(agent.get("mcp").unwrap_or(&Value::Null));
    let enabled = agent.get("toolsEnabled").and_then(Value::as_array);
    let allow = allow_text(agent.get("allowlist").unwrap_or(&Value::Null));
    let mut out = Map::new();
    for group in &catalog.groups {
        if is_mcp_group(&group.group) && !servers.iter().any(|s| s == &group.group) {
            continue;
        }
        for tool in &group.tools {
            if let Some(list) = enabled {
                if !list.iter().any(|n| n.as_str() == Some(tool.name.as_str())) {
                    continue;
                }
            }
            let acl = if angela::allowlist::matches_tool(&allow, &tool.name) {
                ALWAYS
            } else {
                ASK
            };
            out.insert(tool.name.clone(), json!(acl));
        }
    }
    out
}

pub fn has_acl(agent: &Value) -> bool {
    tools_acl_map(agent).is_some()
        || agent
            .get("aliases")
            .and_then(Value::as_str)
            .and_then(|text| acl_map(text))
            .is_some()
}

pub fn needs_catalog(body: &Value) -> bool {
    body.get("agent")
        .map(|agent| !has_acl(agent))
        .unwrap_or(false)
        || body
            .get("agents")
            .and_then(Value::as_array)
            .map(|rows| rows.iter().any(|agent| !has_acl(agent)))
            .unwrap_or(false)
}

pub fn shape_agent(agent: &mut Value, catalog: &Catalog) {
    let Some(obj) = agent.as_object_mut() else {
        return;
    };
    let mut acl = effective(&Value::Object(obj.clone()), catalog);
    acl.retain(|_, v| v.as_str() != Some(NONE));
    obj.insert("toolAcl".into(), Value::Object(acl));
    for key in ["mcp", "allowlist", "toolsEnabled", "aliases", "tools", "bash_allowlist"] {
        obj.remove(key);
    }
}

pub fn apply_payload(payload: &mut Map<String, Value>, acl: &Value) -> Result<(), String> {
    let Some(input) = acl.as_object() else {
        return Err("toolAcl must be an object of tool -> none|always|ask".into());
    };

    let mut stored = Map::new();
    let mut included: Vec<String> = Vec::new();
    for (name, value) in input {
        let name = name.trim();
        if name.is_empty() {
            continue;
        }
        let value = value
            .as_str()
            .ok_or_else(|| format!("toolAcl[{name:?}] must be none, always or ask"))?;
        if !valid_acl(value) {
            return Err(format!(
                "toolAcl[{name:?}] must be none, always or ask (got {value:?})"
            ));
        }
        stored.insert(name.to_string(), json!(value));
        if value != NONE {
            included.push(name.to_string());
        }
    }

    let mut servers: Vec<String> = Vec::new();
    for name in &included {
        if let Some(server) = server_from_tool(name) {
            if !servers.contains(&server) {
                servers.push(server);
            }
        }
    }
    servers.sort();

    if included.is_empty() {
        payload.insert("toolsEnabled".into(), json!([NONE_SENTINEL]));
    } else {
        included.sort();
        payload.insert("toolsEnabled".into(), json!(included));
    }

    let bash: Vec<String> = payload
        .get("bash_allowlist")
        .and_then(Value::as_array)
        .map(|rows| {
            rows.iter()
                .filter_map(Value::as_str)
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
                .collect()
        })
        .unwrap_or_default();
    let mut lines: Vec<String> = Vec::new();
    let mut keys: Vec<&String> = stored.keys().collect();
    keys.sort();
    for name in keys {
        let value = stored.get(name).and_then(Value::as_str).unwrap_or(NONE);
        if value == NONE {
            continue;
        }
        if crate::agents_files::is_terminal_tool(name) && !bash.is_empty() {
            for pat in &bash {
                lines.push(format!("{name}:{pat}"));
            }
        } else if value == ALWAYS {
            lines.push(name.clone());
        } else {
            lines.push(format!("{ASK_MARKER}{name}"));
        }
    }
    payload.insert("allowlist".into(), json!(lines.join("\n")));
    payload.insert("mcp".into(), json!(servers));
    payload.insert("aliases".into(), json!(""));
    Ok(())
}

pub fn apply_to_def(def: &mut angela::agent_loader::AgentDef, acl: &Value) -> Result<(), String> {
    let mut payload = Map::new();
    apply_payload(&mut payload, acl)?;
    if let Some(v) = payload.get("mcp") {
        def.mcp = list_of(v);
    }
    if let Some(v) = payload.get("toolsEnabled") {
        def.tools_enabled = Some(list_of(v));
    }
    if let Some(v) = payload.get("allowlist").and_then(Value::as_str) {
        def.allowlist = v.to_string();
    }
    if let Some(v) = payload.get("aliases").and_then(Value::as_str) {
        def.aliases = v.to_string();
    }
    Ok(())
}

pub fn extra_included(allow_text: &str, name: &str) -> bool {
    for raw in allow_text.lines() {
        let line = raw.trim();
        if line.is_empty() {
            continue;
        }
        if let Some(rest) = line.strip_prefix(ASK_MARKER) {
            if rest.trim() == name {
                return true;
            }
            continue;
        }
        if line.starts_with('#') {
            continue;
        }
        if angela::allowlist::matches_tool(line, name) {
            return true;
        }
    }
    false
}
