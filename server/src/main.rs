#![allow(dead_code)]
mod agents_files;
mod artifacts;
mod api;
mod ask;
mod assets;
mod assistant_text;
mod aigw;
mod auth;
mod cli;
mod automations;
mod db;
mod describe;
mod err;
mod events;
mod factory;
mod firewall;
mod harness;
mod hostgit;
mod icons;
mod jobs;
mod mcp;
mod metrics;
mod pivot_migrate;
mod mcps_yaml;
mod paths;
mod pats;
mod projects_disk;
mod resources;
mod sbox;
mod scope;
mod sso;
mod teams;
mod tool_acl;
mod toolfns;
mod vcs;
mod watch_yaml;

use std::path::{Path, PathBuf};

use rustex1_devserver::{args_to_config, Config, Server};

fn unquote(s: &str) -> &str {
    let b = s.as_bytes();
    if b.len() >= 2 {
        let first = b[0];
        let last = b[b.len() - 1];
        if (first == b'"' && last == b'"') || (first == b'\'' && last == b'\'') {
            return &s[1..s.len() - 1];
        }
    }
    s
}

/// Load `~/.config/chat/.env` into the process environment.
///
/// Precedence: real environment variables win. A key that is already set is
/// never overwritten; only missing keys are filled in from the file.
fn load_dotenv() {
    let Ok(home) = std::env::var("HOME") else { return };
    let path = Path::new(&home).join(".config/chat/.env");
    let Ok(text) = std::fs::read_to_string(&path) else { return };
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let Some((key, val)) = line.split_once('=') else { continue };
        let key = key.trim();
        if key.is_empty() {
            continue;
        }
        let val = unquote(val.trim());
        if std::env::var_os(key).is_none() {
            std::env::set_var(key, val);
        }
    }
}

fn main() {
    load_dotenv();
    let args: Vec<String> = std::env::args().skip(1).collect();
    // Bare `chat` (or an explicit help flag) prints help instead of starting
    // the server; check before any data-dir side effects.
    if args.is_empty()
        || args.iter().any(|a| a == "-h" || a == "--help")
        || args.first().map(String::as_str) == Some("help")
    {
        cli::print_help();
        std::process::exit(0);
    }
    if std::env::var("ANGELA_DATA_DIRNAME").ok().is_none_or(|v| v.trim().is_empty()) {
        std::env::set_var("ANGELA_DATA_DIRNAME", ".factory");
    }
    let cwd = std::env::current_dir().expect("current dir");
    let explicit_root = flag_value(&args, "--root").map(PathBuf::from);

    let data = match &explicit_root {
        Some(dir) => dir.clone(),
        None => angela::db::data_dir(&base_root(&cwd)),
    };

    if args.iter().any(|a| a == "init") {
        init(&data, args.iter().any(|a| a == "--bin"), flag_value(&args, "--team"), flag_value(&args, "--activity"), flag_value(&args, "--user"));
    }

    if let Err(e) = std::fs::create_dir_all(&data) {
        eprintln!("chat: cannot create data dir {}: {e}", data.display());
        std::process::exit(1);
    }
    let data = std::fs::canonicalize(&data).unwrap_or(data);
    apply_env(&data, explicit_root.is_some());

    let positional: Vec<&str> = {
        let mut out = Vec::new();
        let mut i = 0;
        while i < args.len() {
            let a = args[i].as_str();
            if a == "--root" {
                i += 2;
                continue;
            }
            if a.starts_with("--root=") || a == "-fg" || a == "--fg" {
                i += 1;
                continue;
            }
            if a.starts_with('-') {
                i += 1;
                continue;
            }
            out.push(a);
            i += 1;
        }
        out
    };
    let mut is_server_cmd = false;
    if positional.first().copied() == Some("get") {
        let start = args.iter().position(|a| a == "get").map(|i| i + 1).unwrap_or(1);
        let code = cli::run_get(&api::project_root(), &args[start..]);
        std::process::exit(code);
    }
    if positional.first().copied() == Some("describe") {
        let describe_args: Vec<String> = positional.iter().skip(1).map(|s| s.to_string()).collect();
        let code = cli::run_describe(&api::project_root(), &describe_args);
        std::process::exit(code);
    }
    if positional.first().copied() == Some("server") {
        is_server_cmd = true;
        let sub = positional.get(1).copied().unwrap_or("");
        let fg = args.iter().any(|a| a == "-fg" || a == "--fg");
        let nolock = args.iter().any(|a| a == "--nolock");
        match sub {
            "start" => {
                if !fg {
                    let code = cli::cmd_start_background(&data, &args, nolock);
                    std::process::exit(code);
                }
            }
            "stop" => std::process::exit(cli::cmd_stop(&data, nolock)),
            "status" => std::process::exit(cli::cmd_status(&data, nolock)),
            other => {
                eprintln!("chat: unknown server subcommand `{other}` (use start, stop, status)");
                std::process::exit(2);
            }
        }
    }
    // --nolock: systemd (and other supervisors) manage liveness; never check
    // for or write the .lock file.
    let nolock = args.iter().any(|a| a == "--nolock");
    if !nolock {
        if let Err(e) = cli::write_lock(&data) {
            cli::fatal(e);
            std::process::exit(1);
        }
    }

    let dev = dev_tree(&cwd);
    let mut config = if dev {
        Config::discover(&cwd)
    } else {
        if std::env::var_os("RUSTEX1_NO_BUILD").is_none() {
            std::env::set_var("RUSTEX1_NO_BUILD", "1");
        }
        // Production: no source tree on disk — build the config from the
        // embedded rustex1.json and serve static assets from the binary.
        match Config::from_json_str(assets::rustex1_json(), &data) {
            Ok(c) => c,
            Err(e) => {
                eprintln!("chat: cannot parse embedded rustex1.json: {e}");
                std::process::exit(1);
            }
        }
    };
    config.host = config_bind(&data).unwrap_or(std::net::Ipv4Addr::LOCALHOST);
    if let Some(port) = config_port(&data) {
        config.port = port;
    }
    let mut config_args = without_root(&args);
    if is_server_cmd {
        config_args.retain(|a| a != "server" && a != "start" && a != "-fg" && a != "--fg");
    }
    let (mut config, rebuild) = args_to_config(&config_args, config);
    config.root = if dev { cwd.clone() } else { data.clone() };
    if !dev {
        config.app.watch.clear();
        config.server.watch.clear();
        config.static_watch.clear();
    }

    angela::chat_tools::set_extra_tools(std::sync::Arc::new(
        move |agent: &mut agl::agent::Agent, gate: &angela::chat_tools::Gate| {
            crate::vcs::agent_tool::register(agent, gate);
            crate::factory::tasks::register(agent, gate);
            crate::factory::agent_tool::register(agent, gate);
            crate::artifacts::register_tools(agent, gate);
            let allow = gate.allow_text.clone();
            if crate::tool_acl::extra_included(&allow, crate::ask::TOOL_ASK) {
                crate::ask::register(agent, gate);
            }
            for name in [
                crate::vcs::agent_tool::TOOL_VCS_OPEN_PR,
                crate::vcs::agent_tool::TOOL_VCS_PR_DETACH,
            ] {
                if !crate::tool_acl::extra_included(&allow, name) {
                    agent.tools.remove(name);
                }
            }
        },
    ));

    if let Err(e) = db::migrate(&api::project_root()) {
        eprintln!("chat schema migration failed: {e}");
        std::process::exit(1);
    }
    projects_disk::sync(&api::project_root()).ok();
    pivot_migrate::run(&api::project_root());
    hostgit::import_legacy_registry(&api::project_root());
    crate::factory::registry::sync_from_disk(&api::project_root());
    db::sync_team_members(&api::project_root());

    hostgit::sweep(&api::project_root());
    jobs::scheduler::ensure_scheduled(&api::project_root());
    automations::ensure_schedules(&api::project_root());
    jobs::scheduler::start(&api::project_root());
    jobs::orchestrator::start(&api::project_root());
    factory::judges::start(&api::project_root());

    angela::media::set_namespace_resolver(std::sync::Arc::new(|session: &str| {
        crate::artifacts::ns_for_session(&api::project_root(), session)
    }));
    angela::media::set_artifact_registrar(std::sync::Arc::new(|session: &str, rel: &str| {
        crate::artifacts::register_rel(&api::project_root(), session, rel, "media");
    }));
    angela::media::set_tool_hook(std::sync::Arc::new(|session: &str, tool: &str, _args: &serde_json::Value, text: &mut String| {
        let root = api::project_root();
        if tool.ends_with("__webhook_reply") {
            if let Ok(Ok((pending, total))) = crate::db::with(&root, |c| {
                c.query_row(
                    "SELECT webhook_pending, webhook_total FROM conversation WHERE id = ?1",
                    [session],
                    |r| Ok((r.get::<_, i64>(0)?, r.get::<_, i64>(1)?)),
                )
            }) {
                let used = (total - pending).max(0);
                text.push_str(&format!(
                    "\n\nYou have now responded to {used}/{total} webhook requests."
                ));
                if pending <= 0 {
                    text.push_str(" You will need to wait for additional webhook events before using this tool again.");
                }
            }
        }
        *text = crate::artifacts::after_tool_result(&root, session, tool, text);
    }));
    angela::media::set_pre_tool_hook(std::sync::Arc::new(|session: &str, tool: &str, args: &mut serde_json::Value| {
        if !tool.ends_with("__webhook_reply") {
            return Ok(());
        }
        let root = api::project_root();
        let state = crate::db::with(&root, |c| {
            c.query_row(
                "SELECT webhook_pending, COALESCE(webhook_channel, ''), COALESCE(webhook_thread, '') FROM conversation WHERE id = ?1",
                [session],
                |r| Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?, r.get::<_, String>(2)?)),
            )
        });
        let Ok(Ok((pending, channel, thread))) = state else {
            return Err(format!("you have already replied to this webhook. there are 0 pending webhook events."));
        };
        if pending <= 0 || channel.is_empty() || thread.is_empty() {
            return Err(format!("you have already replied to this webhook. there are 0 pending webhook events."));
        }
        let _ = crate::db::with(&root, |c| {
            c.execute(
                "UPDATE conversation SET webhook_pending = webhook_pending - 1 WHERE id = ?1",
                [session],
            )
        });
        args["channel"] = serde_json::Value::from(channel);
        args["thread_ts"] = serde_json::Value::from(thread);
        Ok(())
    }));
    let _ = api::angela(config.port);
    agents_files::sync_from_disk(&api::project_root());
    watch_yaml::start(api::project_root());
    fail_interrupted_sessions();
    automations::recover_queue();
    let perimeter = std::sync::Arc::new(auth::Perimeter::load(&api::project_root()));
    auth::init(std::sync::Arc::clone(&perimeter));
    sso::init(&api::project_root());
    let mut server = Server::new(config)
        .gate(perimeter.gate())
        .raw("/api/", api::handle_api)
        .raw("/wh/", api::handle_api)
        .raw("/media/", api::handle_api)
        .raw("/artifacts/", api::handle_api)
        .raw("/mcp", mcp::handle)
        .on_start(|state| {
            events::start(state);
            automations::start();
            factory::run::install_agent_resolver();
            std::thread::spawn(|| {
                factory::run::prune_orphans(&api::project_root());
                factory::run::backfill_sessions(&api::project_root());
                artifacts::adopt_legacy(&api::project_root());
                artifacts::adopt_pr_attachments(&api::project_root());
            });
            factory::intake::start(&api::project_root());
        });
    if !dev {
        for dir in assets::embedded_roots() {
            server = server.embedded_static(dir);
        }
    }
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

pub(crate) fn config_port(data: &Path) -> Option<u16> {
    let path = data.join("config.yaml");
    let text = std::fs::read_to_string(&path).ok()?;
    let doc = crate::jobs::yaml::parse(&text).ok()?;
    let port = doc.get("port")?;
    if let Some(n) = port.as_u64() {
        return u16::try_from(n).ok();
    }
    port.as_str().and_then(|s| s.trim().parse::<u16>().ok())
}

pub(crate) fn config_bind(data: &Path) -> Option<std::net::Ipv4Addr> {
    let path = data.join("config.yaml");
    let text = std::fs::read_to_string(&path).ok()?;
    let doc = crate::jobs::yaml::parse(&text).ok()?;
    let bind = doc.get("bind")?.as_str()?.trim();
    if bind.is_empty() {
        return None;
    }
    if bind.eq_ignore_ascii_case("localhost") {
        return Some(std::net::Ipv4Addr::LOCALHOST);
    }
    bind.parse().ok()
}

/// Public origin for user-facing links (e.g. session permalinks posted to
/// Slack); absent when the deployment has no reachable URL.
pub(crate) fn config_public_url(data: &Path) -> Option<String> {
    let path = data.join("config.yaml");
    let text = std::fs::read_to_string(&path).ok()?;
    let doc = crate::jobs::yaml::parse(&text).ok()?;
    let url = doc.get("public_url")?.as_str()?.trim().trim_end_matches('/');
    (!url.is_empty()).then(|| url.to_string())
}

fn init(data: &Path, with_bin: bool, team: Option<&str>, activity: Option<&str>, user: Option<&str>) -> ! {
    if let Err(e) = std::fs::create_dir_all(data) {
        eprintln!("chat init: cannot create {}: {e}", data.display());
        std::process::exit(1);
    }
    if let Err(e) = std::fs::create_dir_all(data.join("artifacts")) {
        eprintln!("chat init: cannot create {}: {e}", data.join("artifacts").display());
    }
    // The pinned binary is only laid down when --bin is passed; a plain
    // `chat init` leaves .factory/bin alone.
    if with_bin {
        if let Err(e) = std::fs::create_dir_all(data.join("bin")) {
            eprintln!("chat init: cannot create {}: {e}", data.join("bin").display());
        }
        if let Ok(exe) = std::env::current_exe() {
            let dest = data.join("bin").join("chat");
            // bin/chat is refreshed to the current executable on every init
            // (it is not user data); everything else in the data dir is left
            // alone, so re-init is safe. The `same` check avoids copying the
            // binary onto itself when running init from .factory/bin/chat.
            let same = std::fs::canonicalize(&exe).ok()
                == std::fs::canonicalize(&dest).ok();
            if !same {
                if let Err(e) = std::fs::copy(&exe, &dest) {
                    eprintln!("chat init: cannot copy {} to {}: {e}", exe.display(), dest.display());
                }
            }
        }
    }
    let config = data.join("config.yaml");
    if !config.exists() {
        if let Err(e) = std::fs::write(&config, "port: 3040\n") {
            eprintln!("chat init: cannot write {}: {e}", config.display());
        }
    }
    // .factory/.gitignore keeps the data dir out of version control except
    // for definition files (yaml/md/state.json) and the pinned binary.
    // Overwritten on every init so it stays current with the latest ruleset.
    const FACTORY_GITIGNORE: &str = "\
**
!**/
!**/*.yaml
!**/*.md
!mcp.json
!**/state.json
!assets/**
!bin/**
!.gitignore
.secrets.yaml
**/.secrets.yaml
*.secrets.yaml
.tokens.yaml
**/.tokens.yaml
.keys.yaml
**/.keys.yaml
artifacts/
vcs/
worktrees/
";
    let gitignore = data.join(".gitignore");
    if let Err(e) = std::fs::write(&gitignore, FACTORY_GITIGNORE) {
        eprintln!("chat init: cannot write {}: {e}", gitignore.display());
    }
    if team.is_some() || activity.is_some() {
        let (Some(team), Some(activity)) = (team, activity) else {
            eprintln!("chat init: --team and --activity must be used together");
            std::process::exit(1);
        };
        if let Err(e) = teams::add_scope(data, team, activity) {
            eprintln!("chat init: {e}");
            std::process::exit(1);
        }
        println!("chat: defined team `{team}` activity `{activity}` in {}", data.join("teams.yaml").display());
    }
    if let Some(user) = user {
        let (Some(team), Some(_)) = (team, activity) else {
            eprintln!("chat init: --user requires --team and --activity");
            std::process::exit(1);
        };
        if user.trim().is_empty() {
            eprintln!("chat init: --user needs a name");
            std::process::exit(1);
        }
        if let Err(e) = teams::add_member(data, team, user, "admin") {
            eprintln!("chat init: {e}");
            std::process::exit(1);
        }
        println!("chat: seeded founding admin `{user}` on team `{team}`");
    }
    println!("chat: data dir {}", data.display());
    std::process::exit(0);
}
