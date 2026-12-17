use std::collections::BTreeMap;
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, Instant};

use angela::mcp::McpServer;
use angela::serve::AppState;
use serde_json::{json, Value};

const TTL: Duration = Duration::from_secs(300);
const CONNECT_TIMEOUT: Duration = Duration::from_secs(6);

#[derive(Clone)]
pub struct ToolInfo {
    pub name: String,
    pub description: String,
    pub params: Value,
}

#[derive(Clone)]
pub struct Group {
    pub group: String,
    pub tools: Vec<ToolInfo>,
}

impl Group {
    pub fn to_json(&self) -> Value {
        let tools: Vec<Value> = self
            .tools
            .iter()
            .map(|t| {
                json!({
                    "name": t.name,
                    "description": t.description,
                    "params": t.params,
                })
            })
            .collect();
        json!({ "group": self.group, "tools": tools })
    }
}

#[derive(Clone, Default)]
pub struct Catalog {
    pub groups: Vec<Group>,
}

impl Catalog {
    pub fn to_json(&self) -> Value {
        json!({ "groups": self.groups.iter().map(Group::to_json).collect::<Vec<_>>() })
    }
}

struct State {
    fetched_at: Option<Instant>,
    catalog: Catalog,
}

static STATE: OnceLock<Mutex<State>> = OnceLock::new();

fn state() -> &'static Mutex<State> {
    STATE.get_or_init(|| {
        Mutex::new(State {
            fetched_at: None,
            catalog: Catalog::default(),
        })
    })
}

pub fn invalidate() {
    if let Some(cell) = STATE.get() {
        if let Ok(mut g) = cell.lock() {
            g.fetched_at = None;
            g.catalog = Catalog::default();
        }
    }
}

pub fn catalog(app: &Arc<AppState>) -> Catalog {
    {
        let g = state().lock().unwrap();
        if g.fetched_at.map(|t| t.elapsed() < TTL).unwrap_or(false) {
            return g.catalog.clone();
        }
    }
    let fresh = compute(app);
    let mut g = state().lock().unwrap();
    g.catalog = fresh;
    g.fetched_at = Some(Instant::now());
    g.catalog.clone()
}

fn rank(group: &str) -> u8 {
    match group {
        "chat" => 0,
        "codemode" => 1,
        "sandbox" => 2,
        "factory" => 3,
        _ => 4,
    }
}

fn builtin_groups(state: &Arc<AppState>) -> BTreeMap<String, Vec<ToolInfo>> {
    let mut out: BTreeMap<String, Vec<ToolInfo>> = BTreeMap::new();
    let agent = agl::agent::Agent::factory(agl::agent::Factory {
        model: Some("default".into()),
        proxy: Some("http://127.0.0.1:9".into()),
        ..Default::default()
    });
    let Ok(mut agent) = agent else { return out };
    let approvals = Arc::new(angela::approvals::Approvals::new());
    let stop = angela::cancel::Cancel::never();
    angela::chat_tools::register(
        &mut agent,
        state,
        None,
        "*",
        "",
        Arc::clone(&approvals),
        Arc::clone(&stop),
        None,
    );
    angela::codemode::register(&mut agent, None, "*", "", approvals, stop, None);
    for (name, tool) in &agent.tools {
        let group = if name == angela::codemode::TOOL_NAME {
            "codemode"
        } else if name.starts_with(&format!("{}__", angela::chat_tools::PREFIX)) {
            "chat"
        } else if name.starts_with(&format!("{}__", angela::harness::SANDBOX_SERVER)) {
            "sandbox"
        } else {
            "factory"
        };
        out.entry(group.to_string()).or_default().push(ToolInfo {
            name: name.clone(),
            description: tool.spec.description.clone(),
            params: json!({
                "type": "object",
                "properties": tool.spec.properties,
                "required": tool.spec.required,
            }),
        });
    }
    for tool in crate::factory::tasks::tools() {
        out.entry("factory".to_string()).or_default().push(ToolInfo {
            name: tool.name.to_string(),
            description: tool.description.to_string(),
            params: (tool.schema)(),
        });
    }
    out
}

fn sandbox_group() -> Group {
    let mut tools: Vec<ToolInfo> = sandbox_fns()
        .into_iter()
        .map(|name| ToolInfo {
            description: "A file or shell tool inside the session's sandbox. \
                          It is only available when the agent's isolation is `sandbox`."
                .to_string(),
            params: json!({ "type": "object", "properties": {} }),
            name,
        })
        .collect();
    tools.sort_by(|a, b| a.name.cmp(&b.name));
    Group {
        group: angela::harness::SANDBOX_SERVER.to_string(),
        tools,
    }
}

fn sandbox_fns() -> Vec<String> {
    vec![
        "sandbox__bash",
        "sandbox__read",
        "sandbox__write",
        "sandbox__browser_status",
        "sandbox__browser_open",
        "sandbox__browser_navigate",
        "sandbox__browser_dialog",
        "sandbox__browser_resize",
        "sandbox__browser_snapshot",
        "sandbox__browser_act",
        "sandbox__browser_evaluate",
        "sandbox__browser_wait_for",
        "sandbox__browser_recording_start",
        "sandbox__browser_recording_stop",
        "sandbox__browser_list",
        "sandbox__browser_close",
        "sandbox__browser_fullscreen",
        "sandbox__browser_narrate",
    ]
    .into_iter()
    .map(str::to_string)
    .collect()
}

fn compute(state: &Arc<AppState>) -> Catalog {
    let mut groups = builtin_groups(state);
    let sandbox = sandbox_group();
    groups
        .entry(sandbox.group.clone())
        .or_insert_with(|| sandbox.tools.clone());
    let mut list: Vec<Group> = groups
        .into_iter()
        .map(|(group, mut tools)| {
            tools.sort_by(|a, b| a.name.cmp(&b.name));
            tools.dedup_by(|a, b| a.name == b.name);
            Group { group, tools }
        })
        .filter(|g| !g.tools.is_empty())
        .collect();
    list.extend(probe_presets(state));
    list.sort_by(|a, b| {
        (rank(&a.group), a.group.as_str()).cmp(&(rank(&b.group), b.group.as_str()))
    });
    Catalog { groups: list }
}

fn probe_presets(app: &Arc<AppState>) -> Vec<Group> {
    let root = crate::api::project_root();
    let mut names = angela::mcp_presets::names();
    names.sort();
    std::thread::scope(|scope| {
        let handles: Vec<_> = names
            .iter()
            .map(|name| {
                let root = root.clone();
                let name_for_pool = name.clone();
                let pooled = app.mcp.connected_server(&name_for_pool);
                scope.spawn(move || {
                    let server = match pooled {
                        Some(srv) => Some(srv),
                        None => angela::mcp_presets::preset(name, &root)
                            .and_then(|spec| McpServer::connect(&spec, CONNECT_TIMEOUT).ok()),
                    };
                    let tools = match server {
                        Some(srv) => srv
                            .tools
                            .iter()
                            .map(|t| ToolInfo {
                                name: angela::mcp_presets::prefixed_tool_name(name, &t.name),
                                description: t.description.clone(),
                                params: t.input_schema.clone(),
                            })
                            .collect::<Vec<_>>(),
                        None => Vec::new(),
                    };
                    Group {
                        group: name.clone(),
                        tools,
                    }
                })
            })
            .collect();
        let mut out = Vec::new();
        for h in handles {
            if let Ok(v) = h.join() {
                out.push(v);
            }
        }
        out.retain(|g| !g.tools.is_empty());
        out
    })
}
