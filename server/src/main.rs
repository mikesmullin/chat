mod api;
mod ask;
mod assets;
mod assistant_text;
mod aigw;
mod auth;
mod automations;
mod db;
mod err;
mod events;
mod firewall;
mod hostgit;
mod inbox;
mod jobs;
mod mcp;
mod pats;
mod sbox;
mod teams;
mod tool_acl;
mod toolfns;
mod vcs;

use std::path::{Path, PathBuf};

use rustex1_devserver::{args_to_config, Config, Server};

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let cwd = std::env::current_dir().expect("current dir");
    let explicit_root = flag_value(&args, "--root").map(PathBuf::from);

    let data = match &explicit_root {
        Some(dir) => dir.clone(),
        None => angela::db::data_dir(&base_root(&cwd)),
    };

    if args.iter().any(|a| a == "init") {
        init(&data);
    }

    if let Err(e) = std::fs::create_dir_all(&data) {
        eprintln!("chat: cannot create data dir {}: {e}", data.display());
        std::process::exit(1);
    }
    let data = std::fs::canonicalize(&data).unwrap_or(data);
    apply_env(&data, explicit_root.is_some());

    let dev = dev_tree(&cwd);
    let asset_root = if dev {
        cwd.clone()
    } else {
        if std::env::var_os("RUSTEX1_NO_BUILD").is_none() {
            std::env::set_var("RUSTEX1_NO_BUILD", "1");
        }
        assets::root(&data)
    };

    let mut config = Config::discover(&asset_root);
    if let Some(port) = config_port(&data) {
        config.port = port;
    }
    let (mut config, rebuild) = args_to_config(&without_root(&args), config);
    config.root = asset_root;
    if !dev {
        config.app.watch.clear();
        config.server.watch.clear();
    }

    const MCP_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(20);

    let factory = std::env::var("FACTORY")
        .ok()
        .map(|u| u.trim().to_string())
        .filter(|u| !u.is_empty())
        .and_then(|url| {
            // Factory may still be booting; retry briefly instead of giving up.
            for _ in 0..30 {
                match angela::mcp::connect_http("factory", &url, MCP_TIMEOUT) {
                    Ok(server) => {
                        eprintln!(
                            "FACTORY MCP connected ({url}): tools={:?}",
                            server.tools.iter().map(|t| t.name.as_str()).collect::<Vec<_>>()
                        );
                        return Some(server);
                    }
                    Err(_) => std::thread::sleep(std::time::Duration::from_secs(1)),
                }
            }
            eprintln!("FACTORY MCP connect failed ({url}): timed out after retries");
            None
        });

    angela::chat_tools::set_extra_tools(std::sync::Arc::new(
        move |agent: &mut agl::agent::Agent, gate: &angela::chat_tools::Gate| {
            crate::vcs::agent_tool::register(agent, gate);
            crate::inbox::agent_tool::register(agent, gate);
            let allow = gate.allow_text.clone();
            if crate::tool_acl::extra_included(&allow, crate::ask::TOOL_ASK) {
                crate::ask::register(agent, gate);
            }
            for name in [
                crate::vcs::agent_tool::TOOL_VCS_OPEN_PR,
                crate::vcs::agent_tool::TOOL_VCS_PR_DETACH,
                crate::inbox::agent_tool::TOOL_INBOX_ADD,
                crate::inbox::agent_tool::TOOL_INBOX_TRANSIT,
            ] {
                if !crate::tool_acl::extra_included(&allow, name) {
                    agent.tools.remove(name);
                }
            }
            if let Some(server) = &factory {
                for tool in &server.tools {
                    if !crate::tool_acl::extra_included(&allow, &tool.name) {
                        continue;
                    }
                    let server = std::sync::Arc::clone(server);
                    let call_name = tool.name.clone();
                    let stop = std::sync::Arc::clone(&gate.stop);
                    let session_id = gate.session.clone();
                    // Factory's MCP tools take a `session` argument the agent
                    // should not have to supply: hide it from the schema the
                    // model sees and inject the current session at call time.
                    let mut schema = tool.input_schema.clone();
                    if let Some(obj) = schema.as_object_mut() {
                        if let Some(props) = obj.get_mut("properties").and_then(|v| v.as_object_mut()) {
                            props.remove("session");
                        }
                        if let Some(req) = obj.get_mut("required").and_then(|v| v.as_array_mut()) {
                            req.retain(|v| v.as_str() != Some("session"));
                        }
                    }
                    let _ = angela::chat_tools::gate_tool(
                        agent,
                        &tool.name,
                        &tool.description,
                        &schema,
                        gate,
                        Box::new(move |args: &serde_json::Value| {
                            let mut args = args.clone();
                            if let Some(obj) = args.as_object_mut() {
                                obj.entry("session")
                                    .or_insert_with(|| serde_json::Value::String(session_id.clone()));
                            }
                            server.call_tool_cancellable(&call_name, &args, MCP_TIMEOUT, &stop)
                        }),
                    );
                }
            }
        },
    ));

    if let Err(e) = db::migrate(&api::project_root()) {
        eprintln!("chat schema migration failed: {e}");
        std::process::exit(1);
    }
    hostgit::import_legacy_registry(&api::project_root());

    hostgit::sweep(&api::project_root());
    jobs::scheduler::ensure_scheduled(&api::project_root());
    jobs::scheduler::start(&api::project_root());
    jobs::orchestrator::start(&api::project_root());
    inbox::pump::start(&api::project_root());

    let _ = api::angela(config.port);
    fail_interrupted_sessions();
    automations::recover_queue();
    let perimeter = std::sync::Arc::new(auth::Perimeter::load(&api::project_root()));
    auth::init(std::sync::Arc::clone(&perimeter));
    let mut server = Server::new(config)
        .gate(perimeter.gate())
        .raw("/api/", api::handle_api)
        .raw("/media/", api::handle_api)
        .raw("/mcp", mcp::handle)
        .on_start(|state| {
            events::start(state);
            automations::start();
        });
    if rebuild {
        server = server.rebuild_on_start();
    }
    server.run();
}

fn fail_interrupted_sessions() {
    let store = &api::angela(0).state.store;
    let ids: Vec<String> = store.with(|c| {
        c.prepare("SELECT id FROM conversation WHERE status = 'running'")
            .and_then(|mut st| st.query_map([], |r| r.get::<_, String>(0)).map(|it| it.flatten().collect()))
            .unwrap_or_default()
    });
    if ids.is_empty() {
        return;
    }
    eprintln!("sessions: failing {} turn(s) interrupted by restart", ids.len());
    for id in ids {
        store.set_status(&id, "error");
        let _ = store.append_event(
            &id,
            angela::session_store::NewEvent::new("error", serde_json::json!({ "message": "This turn was interrupted by a server restart and will not complete." })),
        );
    }
}

fn base_root(cwd: &Path) -> PathBuf {
    match std::env::var("ANGELA_ROOT") {
        Ok(v) if !v.trim().is_empty() => PathBuf::from(v.trim()),
        _ => cwd.to_path_buf(),
    }
}

fn apply_env(data: &Path, explicit: bool) {
    let parent = data.parent().filter(|p| !p.as_os_str().is_empty());
    if let Some(parent) = parent {
        if explicit || std::env::var_os("ANGELA_ROOT").is_none() {
            std::env::set_var("ANGELA_ROOT", parent);
        }
    }
    if let Some(name) = data.file_name() {
        if explicit || std::env::var_os("ANGELA_DATA_DIRNAME").is_none() {
            std::env::set_var("ANGELA_DATA_DIRNAME", name);
        }
    }
}

fn flag_value<'a>(args: &'a [String], flag: &str) -> Option<&'a str> {
    let mut i = 0;
    while i < args.len() {
        let arg = args[i].as_str();
        if arg == flag {
            return args.get(i + 1).map(String::as_str);
        }
        if let Some(v) = arg.strip_prefix(flag).and_then(|rest| rest.strip_prefix('=')) {
            return Some(v);
        }
        i += 1;
    }
    None
}

fn without_root(args: &[String]) -> Vec<String> {
    let mut out = Vec::with_capacity(args.len());
    let mut i = 0;
    while i < args.len() {
        let arg = args[i].as_str();
        if arg == "--root" {
            i += 2;
            continue;
        }
        if arg.starts_with("--root=") {
            i += 1;
            continue;
        }
        out.push(args[i].clone());
        i += 1;
    }
    out
}

fn dev_tree(cwd: &Path) -> bool {
    cwd.join("Cargo.toml").is_file()
        && cwd.join("rustex1.json").is_file()
        && cwd.join("web").join("index.html").is_file()
}

fn config_port(data: &Path) -> Option<u16> {
    let text = std::fs::read_to_string(data.join("config.toml")).ok()?;
    for line in text.lines() {
        let line = line.split('#').next().unwrap_or("").trim();
        let Some((key, value)) = line.split_once('=') else { continue; };
        if key.trim() != "port" {
            continue;
        }
        let value = value.trim().trim_matches(|c| c == '"' || c == '\'');
        if let Ok(port) = value.parse::<u16>() {
            return Some(port);
        }
    }
    None
}

fn init(data: &Path) -> ! {
    if let Err(e) = std::fs::create_dir_all(data) {
        eprintln!("chat init: cannot create {}: {e}", data.display());
        std::process::exit(1);
    }
    for sub in ["bin", "media"] {
        if let Err(e) = std::fs::create_dir_all(data.join(sub)) {
            eprintln!("chat init: cannot create {}: {e}", data.join(sub).display());
        }
    }
    if let Ok(exe) = std::env::current_exe() {
        let dest = data.join("bin").join("chat");
        let same = std::fs::canonicalize(&exe).ok()
            == std::fs::canonicalize(&dest).ok();
        if !same {
            if let Err(e) = std::fs::copy(&exe, &dest) {
                eprintln!("chat init: cannot copy {} to {}: {e}", exe.display(), dest.display());
            }
        }
    }
    let config = data.join("config.toml");
    if !config.exists() {
        if let Err(e) = std::fs::write(&config, "port = 3040\n") {
            eprintln!("chat init: cannot write {}: {e}", config.display());
        }
    }
    println!("chat: data dir {}", data.display());
    std::process::exit(0);
}
