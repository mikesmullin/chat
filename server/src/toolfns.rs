use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

use angela::mcp::McpServer;

const TTL: Duration = Duration::from_secs(300);
const CONNECT_TIMEOUT: Duration = Duration::from_secs(6);

struct State {
    fetched_at: Option<Instant>,
    fns: Vec<(String, bool, Vec<String>)>,
}

static STATE: OnceLock<Mutex<State>> = OnceLock::new();

fn state() -> &'static Mutex<State> {
    STATE.get_or_init(|| Mutex::new(State { fetched_at: None, fns: Vec::new() }))
}

pub fn tool_fns() -> Vec<(String, bool, Vec<String>)> {
    {
        let g = state().lock().unwrap();
        if g.fetched_at.map(|t| t.elapsed() < TTL).unwrap_or(false) {
            return g.fns.clone();
        }
    }
    let fresh = compute();
    let mut g = state().lock().unwrap();
    g.fns = fresh;
    g.fetched_at = Some(Instant::now());
    g.fns.clone()
}

fn compute() -> Vec<(String, bool, Vec<String>)> {
    let mut out = vec![
        (angela::chat_tools::PREFIX.to_string(), false, chat_fns()),
        (
            angela::codemode::TOOL_NAME.to_string(),
            true,
            vec![angela::codemode::TOOL_NAME.to_string()],
        ),
        (angela::harness::SANDBOX_SERVER.to_string(), false, sandbox_fns()),
    ];
    out.extend(probe_presets());
    out.sort();
    out
}

fn chat_fns() -> Vec<String> {
    let mut fns = angela::chat_tools::names();
    fns.push(crate::vcs::agent_tool::TOOL_VCS_OPEN_PR.to_string());
    fns.push(crate::vcs::agent_tool::TOOL_VCS_PR_DETACH.to_string());
    fns.push(crate::inbox::agent_tool::TOOL_INBOX_ADD.to_string());
    fns.push(crate::inbox::agent_tool::TOOL_INBOX_TRANSIT.to_string());
    fns.sort();
    fns
}

fn sandbox_fns() -> Vec<String> {
    let mut fns = vec![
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
    .collect::<Vec<_>>();
    fns.sort();
    fns
}

fn probe_presets() -> Vec<(String, bool, Vec<String>)> {
    let root = crate::api::project_root();
    let mut names = angela::mcp_presets::names();
    names.sort();
    std::thread::scope(|scope| {
        let handles: Vec<_> = names
            .iter()
            .map(|name| {
                let root = root.clone();
                scope.spawn(move || {
                    let mut fns = match angela::mcp_presets::preset(name, &root)
                        .and_then(|spec| McpServer::connect(&spec, CONNECT_TIMEOUT).ok())
                    {
                        Some(srv) => srv
                            .tools
                            .iter()
                            .map(|t| angela::mcp_presets::prefixed_tool_name(name, &t.name))
                            .collect::<Vec<_>>(),
                        None => Vec::new(),
                    };
                    fns.sort();
                    (name.clone(), false, fns)
                })
            })
            .collect();
        let mut out: Vec<(String, bool, Vec<String>)> = Vec::new();
        for h in handles {
            if let Ok(v) = h.join() {
                out.push(v);
            }
        }
        out
    })
}
