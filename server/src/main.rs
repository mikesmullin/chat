mod api;
mod ask;
mod assistant_text;
mod aigw;
mod auth;
mod automations;
mod db;
mod err;
mod events;
mod factory;
mod firewall;
mod harness;
mod jobs;
mod mcp;
mod paths;
mod pats;
mod toolfns;

use std::path::{Path, PathBuf};

use include_dir::{include_dir, Dir, DirEntry};
use rustex1_devserver::{args_to_config, Config, Server};
use sha2::{Digest, Sha256};

use paths::DEFAULT_DATA_DIRNAME;

static WEB: Dir<'static> = include_dir!("$CARGO_MANIFEST_DIR/../web");
static KIT_WEB: Dir<'static> = include_dir!("$CARGO_MANIFEST_DIR/../vendor/rustex1/kit/web");
static RUSTEX1_JSON: &[u8] = include_bytes!("../../rustex1.json");

const INIT_PORT: u16 = 3031;

fn arg_value<'a>(args: &'a [String], flag: &str) -> Option<&'a str> {
    let i = args.iter().position(|a| a == flag)?;
    args.get(i + 1).map(String::as_str).filter(|v| !v.trim().is_empty())
}

fn strip_arg(args: &[String], flag: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut skip = false;
    for a in args {
        if skip {
            skip = false;
            continue;
        }
        if a == flag {
            skip = true;
            continue;
        }
        out.push(a.clone());
    }
    out
}

fn cli_port(args: &[String]) -> Option<u16> {
    let mut port = None;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--port" => {
                if let Some(p) = args.get(i + 1).and_then(|v| v.parse().ok()) {
                    port = Some(p);
                }
                i += 1;
            }
            other => {
                if let Ok(p) = other.parse::<u16>() {
                    port = Some(p);
                }
            }
        }
        i += 1;
    }
    port
}

fn file_port(dir: &Path) -> Option<u16> {
    let text = std::fs::read_to_string(dir.join("config.toml")).ok()?;
    for line in text.lines() {
        let line = line.trim();
        if line.starts_with('#') {
            continue;
        }
        let (key, value) = line.split_once('=')?;
        if key.trim() != "port" {
            continue;
        }
        let value = value.trim().trim_matches('"').trim_matches('\'');
        if let Ok(p) = value.parse() {
            return Some(p);
        }
    }
    None
}

fn collect(dir: &Dir<'static>, prefix: &str, out: &mut Vec<(String, &'static [u8])>) {
    for entry in dir.entries() {
        match entry {
            DirEntry::File(f) => out.push((format!("{prefix}/{}", f.path().display()), f.contents())),
            DirEntry::Dir(d) => collect(d, prefix, out),
        }
    }
}

fn embedded() -> Vec<(String, &'static [u8])> {
    let mut out = Vec::new();
    collect(&WEB, "web", &mut out);
    collect(&KIT_WEB, "kit/web", &mut out);
    out.push(("rustex1.json".to_string(), RUSTEX1_JSON));
    out
}

fn asset_stamp(files: &[(String, &'static [u8])]) -> String {
    let mut h = Sha256::new();
    for (path, bytes) in files {
        h.update(path.as_bytes());
        h.update((bytes.len() as u64).to_le_bytes());
        h.update(bytes);
    }
    format!("{:x}", h.finalize())[..16].to_string()
}

fn extract_assets(data: &Path) -> PathBuf {
    let files = embedded();
    let stamp = asset_stamp(&files);
    let base = data.join(".assets");
    let root = base.join(&stamp);
    for rel in ["app", "server", "vendor/rustex1/kit", "vendor/rustex1/devserver"] {
        let _ = std::fs::create_dir_all(root.join(rel));
    }
    if root.join("rustex1.json").is_file() {
        return root;
    }
    if let Err(e) = std::fs::create_dir_all(&root) {
        eprintln!("factory: cannot create asset dir {}: {e}", root.display());
        std::process::exit(1);
    }
    for (rel, bytes) in &files {
        let path = root.join(rel);
        if let Some(parent) = path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        if let Err(e) = std::fs::write(&path, bytes) {
            eprintln!("factory: cannot write {}: {e}", path.display());
            std::process::exit(1);
        }
    }
    if let Ok(entries) = std::fs::read_dir(&base) {
        for entry in entries.flatten() {
            if entry.path() != root {
                let _ = std::fs::remove_dir_all(entry.path());
            }
        }
    }
    eprintln!("factory: extracted assets to {}", root.display());
    root
}

fn init_data_dir(args: &[String]) -> PathBuf {
    let cwd = std::env::current_dir().expect("current dir");
    resolve_data_dir(&cwd, arg_value(args, "--root"))
}

fn resolve_data_dir(cwd: &Path, flag: Option<&str>) -> PathBuf {
    match flag {
        Some(v) => {
            let dir = cwd.join(v.trim());
            if let Some(name) = dir.file_name().and_then(|n| n.to_str()) {
                if name != paths::data_dirname() {
                    std::env::set_var("ANGELA_DATA_DIRNAME", name);
                }
            }
            dir
        }
        None => paths::data_dir(cwd),
    }
}

fn copy_exe(data: &Path) {
    let Ok(exe) = std::env::current_exe() else { return };
    let dest = data.join("bin").join("factory");
    if exe.canonicalize().ok().is_some_and(|src| dest.canonicalize().ok().as_ref() == Some(&src)) {
        return;
    }
    if let Err(e) = std::fs::create_dir_all(data.join("bin")) {
        eprintln!("factory: cannot create bin dir: {e}");
        return;
    }
    match std::fs::copy(&exe, &dest) {
        Ok(_) => eprintln!("factory: installed {}", dest.display()),
        Err(e) => eprintln!("factory: cannot copy {} to {}: {e}", exe.display(), dest.display()),
    }
}

const SCAFFOLD_FACTORY: &str = r#"schemaVersion: v1alpha2
name: games
description: A minimal factory to start from.
repositories: []
blueprint:
  worker: echo
  start:
    to: play
  stages:
    play:
      worker: echo
      prompt: "Do what the request asks, report the outcome, then hand the run to end."
      to: end
"#;

const SCAFFOLD_WORKER: &str = r#"---
model: openrouter:deepseek
workerRole: foreman
description: Echoes the request back and reports the outcome.
---
You are **echo**, the only worker of this factory. Read the run's request,
do the work it asks for, report what you did, and then record the run's
outcome with the stage-outcome tool.
"#;

fn write_if_missing(path: &Path, text: &str) {
    if path.is_file() {
        return;
    }
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    match std::fs::write(path, text) {
        Ok(()) => eprintln!("factory: wrote {}", path.display()),
        Err(e) => eprintln!("factory: cannot write {}: {e}", path.display()),
    }
}

fn init(args: &[String]) {
    let data = init_data_dir(args);
    if let Err(e) = std::fs::create_dir_all(&data) {
        eprintln!("factory: cannot create data dir {}: {e}", data.display());
        std::process::exit(1);
    }
    copy_exe(&data);
    write_if_missing(&data.join("config.toml"), &format!("port = {INIT_PORT}\n"));
    let games = data.join("home").join("games");
    write_if_missing(&games.join("factory.yaml"), SCAFFOLD_FACTORY);
    write_if_missing(&games.join("workers").join("echo").join("worker.md"), SCAFFOLD_WORKER);
    eprintln!("factory: initialised in {}", data.display());
}

/// Clicking a run should land on its chat session, which lives in harness.
/// Redirect /sessions/<id> here to {CHAT}/sessions/<id>.
fn session_redirect(
    _state: &std::sync::Arc<rustex1_devserver::State>,
    req: &rustex1_devserver::Request,
    out: &mut rustex1_devserver::Stream<'_>,
) {
    let base = std::env::var("CHAT").unwrap_or_default();
    let base = base.trim().trim_end_matches('/').to_string();
    let rest = req.path.trim_start_matches("/sessions/").trim_matches('/');
    if !base.is_empty() && !rest.is_empty() {
        let loc = format!("{base}/sessions/{rest}");
        let _ = out.start(302, &[("location", loc.as_str())]);
        let _ = out.finish();
    } else {
        let _ = out.json(404, &serde_json::json!({ "error": "no harness (CHAT) configured" }));
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.first().map(String::as_str) == Some("init") {
        init(&args[1..]);
        return;
    }

    if std::env::var("ANGELA_DATA_DIRNAME").ok().is_none_or(|v| v.trim().is_empty()) {
        std::env::set_var("ANGELA_DATA_DIRNAME", DEFAULT_DATA_DIRNAME);
    }
    if std::env::var_os("RUSTEX1_NO_BUILD").is_none() {
        std::env::set_var("RUSTEX1_NO_BUILD", "1");
    }

    let cwd = std::env::current_dir().expect("current dir");
    let data = resolve_data_dir(&cwd, arg_value(&args, "--root"));
    if let Err(e) = std::fs::create_dir_all(&data) {
        eprintln!("factory: cannot create data dir {}: {e}", data.display());
        std::process::exit(1);
    }
    let root = data.parent().map(Path::to_path_buf).unwrap_or_else(|| cwd.clone());
    std::env::set_var("ANGELA_ROOT", &root);
    eprintln!("factory: data in {}", data.display());

    let assets = extract_assets(&data);
    let args = strip_arg(&args, "--root");
    let (mut config, rebuild) = args_to_config(&args, Config::discover(&assets));
    if cli_port(&args).is_none() {
        if let Some(port) = file_port(&data) {
            config.port = port;
        }
    }

    angela::chat_tools::set_extra_tools(std::sync::Arc::new(
        |agent: &mut agl::agent::Agent, gate: &angela::chat_tools::Gate| {
            crate::factory::tasks::register(agent, gate);
            crate::factory::agent_tool::register(agent, gate);
        },
    ));

    if let Err(e) = db::migrate(&api::project_root()) {
        eprintln!("chat schema migration failed: {e}");
        std::process::exit(1);
    }
    jobs::scheduler::ensure_scheduled(&api::project_root());
    jobs::scheduler::start(&api::project_root());
    jobs::orchestrator::start(&api::project_root());
    factory::scorers::start(&api::project_root());

    let _ = api::angela(config.port);
    db::normalize_team_members(&api::project_root());
    automations::recover_queue();
    let perimeter = std::sync::Arc::new(auth::Perimeter::load(&root));
    auth::init(std::sync::Arc::clone(&perimeter));
    let mut server = Server::new(config)
        .gate(perimeter.gate())
        .raw("/api/", api::handle_api)
        .raw("/media/", api::handle_api)
        .raw("/wh/", api::handle_api)
        .raw("/mcp", mcp::handle)
        .raw("/sessions/", session_redirect)
        .on_start(|state| {
            events::start(state);
            automations::start();
            factory::run::install_agent_resolver();
            std::thread::spawn(|| {
                factory::run::prune_orphans(&api::project_root());
                factory::run::backfill_sessions(&api::project_root());
            });
            factory::intake::start(&api::project_root());
        });
    if rebuild {
        server = server.rebuild_on_start();
    }
    server.run();
}
