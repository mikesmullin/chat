use std::io::{IsTerminal, Write};
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use serde_json::{json, Value};

fn now_epoch() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_secs()
}

fn fmt_uptime(secs: u64) -> String {
    let d = secs / 86400;
    let h = (secs % 86400) / 3600;
    let m = (secs % 3600) / 60;
    let s = secs % 60;
    if d > 0 { format!("{d}d {h}h {m}m {s}s") }
    else if h > 0 { format!("{h}h {m}m {s}s") }
    else if m > 0 { format!("{m}m {s}s") }
    else { format!("{s}s") }
}

/// 24-bit ANSI styling for CLI output. Every code is an empty string when
/// color is off (the stream is not a TTY, or NO_COLOR is set), so the
/// format strings read the same either way.
struct Style {
    bold: &'static str,
    dim: &'static str,
    green: &'static str,
    sky: &'static str,
    red: &'static str,
    amber: &'static str,
    off: &'static str,
}

fn color_on(stream: &impl IsTerminal) -> bool {
    stream.is_terminal() && !std::env::var_os("NO_COLOR").is_some_and(|v| !v.is_empty())
}

impl Style {
    fn for_stdout() -> Self {
        Self::new(color_on(&std::io::stdout()))
    }
    fn for_stderr() -> Self {
        Self::new(color_on(&std::io::stderr()))
    }
    fn new(color: bool) -> Self {
        Self {
            bold: if color { "\x1b[1m" } else { "" },
            dim: if color { "\x1b[2m" } else { "" },
            green: if color { "\x1b[38;2;74;222;128m" } else { "" },  // #4ade80
            sky: if color { "\x1b[38;2;56;189;248m" } else { "" },    // #38bdf8
            red: if color { "\x1b[38;2;248;113;113m" } else { "" },   // #f87171
            amber: if color { "\x1b[38;2;251;191;36m" } else { "" },  // #fbbf24
            off: if color { "\x1b[0m" } else { "" },
        }
    }
}

/// Print a red `fatal:` line to stderr.
pub(crate) fn fatal(msg: impl std::fmt::Display) {
    let s = Style::for_stderr();
    eprintln!("{}fatal:{} {msg}", s.red, s.off);
}

pub fn print_help() {
    let s = Style::for_stdout();
    let line = |color: &str, text: &str| println!("{}{}{}", color, text, s.off);
    println!("{}{}💬 chat{}", s.bold, s.sky, s.off);
    println!();
    line(s.green, "usage:");
    line(s.sky, "  chat                                  print this help");
    line(s.sky, "  chat init [--bin] [--team <team> --activity <activity>]");
    line(s.sky, "                                create the data dir (.factory) and config;");
    line(s.sky, "                                --team/--activity define a scope in teams.yaml");
    line(s.sky, "  chat server start [-fg] [--nolock]   start the server (background by default)");
    line(s.sky, "  chat server stop [--nolock]          stop the running server");
    line(s.sky, "  chat server status [--nolock]        show server status");
    line(s.sky, "  chat get <resource|all> [-o fmt]      print resource tables (md, json, yaml)");
    line(s.sky, "  chat describe <resource> <id>         print an individual resource as YAML");
    println!();
    line(s.green, "options:");
    line(s.amber, "  --root <dir>    data root (default: .factory under cwd or $ANGELA_ROOT)");
    line(s.amber, "  --bin           with `chat init`, also lay down .factory/bin/chat");
    line(s.amber, "  -fg, --fg       run the server in the foreground");
    line(s.amber, "  --nolock        skip the .lock file entirely (for systemd/supervised units)");
    line(s.amber, "  -h, --help      print this help");
    println!();
    line(s.green, "resources:");
    line(s.green, "  chats, users, agents, sandboxes, repos, worktrees, pullreqs, crons, webhooks,");
    line(s.green, "  queues, jobs, blueprints, cycles, workers, judges, si, benches, mcps");
}

pub fn lock_path(data: &Path) -> PathBuf {
    data.join(".lock")
}

fn read_lock(data: &Path) -> Option<(i64, u64)> {
    let text = std::fs::read_to_string(lock_path(data)).ok()?;
    let doc = crate::jobs::yaml::parse(&text).ok()?;
    let pid = doc.get("pid").and_then(Value::as_u64)? as i64;
    let started = doc.get("started_at").and_then(Value::as_u64)?;
    Some((pid, started))
}

fn pid_alive(pid: i64) -> bool {
    Path::new(&format!("/proc/{pid}")).exists()
}

/// The port the server will bind: CLI `--port` (or a bare number) wins,
/// then `config.yaml` in the data dir, then the embedded rustex1.json
/// default. Mirrors the resolution order in main.rs + devserver's
/// `args_to_config`.
fn effective_port(data: &Path, args: &[String]) -> u16 {
    let mut i = 0;
    while i < args.len() {
        let a = args[i].as_str();
        if a == "--port" {
            if let Some(p) = args.get(i + 1).and_then(|v| v.parse::<u16>().ok()) {
                return p;
            }
            i += 2;
            continue;
        }
        if a == "--host" || a == "--root" {
            i += 2;
            continue;
        }
        if let Some(v) = a.strip_prefix("--port=") {
            if let Ok(p) = v.parse::<u16>() {
                return p;
            }
            i += 1;
            continue;
        }
        if !a.starts_with('-') {
            if let Ok(p) = a.parse::<u16>() {
                return p;
            }
        }
        i += 1;
    }
    crate::config_port(data).unwrap_or_else(default_port)
}

fn default_port() -> u16 {
    serde_json::from_str::<Value>(crate::assets::rustex1_json())
        .ok()
        .and_then(|v| v.get("port").and_then(Value::as_u64).and_then(|p| u16::try_from(p).ok()))
        .unwrap_or(3020)
}

/// The host to advertise in the URL: CLI `--host`, then `bind:` in
/// `.factory/config.yaml`, else 127.0.0.1.
fn url_host(data: &Path, args: &[String]) -> String {
    let mut i = 0;
    while i < args.len() {
        let a = args[i].as_str();
        if a == "--host" {
            if let Some(v) = args.get(i + 1) {
                return v.to_string();
            }
            return "127.0.0.1".into();
        }
        if let Some(v) = a.strip_prefix("--host=") {
            return v.to_string();
        }
        i += 1;
    }
    if let Some(bind) = crate::config_bind(data) {
        return bind.to_string();
    }
    "127.0.0.1".into()
}

fn clickable_host(h: &str) -> String {
    if h == "0.0.0.0" {
        "127.0.0.1".into()
    } else {
        h.to_string()
    }
}

/// One probe: does the port accept connections yet?
fn port_open(host: &str, port: u16) -> bool {
    let Ok(addr) = format!("{host}:{port}").parse::<std::net::SocketAddr>() else {
        return false;
    };
    std::net::TcpStream::connect_timeout(&addr, std::time::Duration::from_millis(250)).is_ok()
}

pub fn check_lock_free(data: &Path) -> Result<(), String> {
    let path = lock_path(data);
    if !path.exists() {
        return Ok(());
    }
    if let Some((pid, started)) = read_lock(data) {
        let up = fmt_uptime(now_epoch().saturating_sub(started));
        Err(format!(
            "chat server is already running (pid {pid}, uptime {up}, started_at {started}); kill the prior process before trying again"
        ))
    } else {
        Err(format!(
            "lock file {} already exists; remove it or kill the prior process before trying again",
            path.display()
        ))
    }
}

pub fn write_lock(data: &Path) -> Result<(), String> {
    check_lock_free(data)?;
    std::fs::create_dir_all(data).map_err(|e| e.to_string())?;
    let pid = std::process::id();
    let started = now_epoch();
    let text = format!("pid: {pid}\nstarted_at: {started}\n");
    let mut f = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(lock_path(data))
        .map_err(|e| {
            if e.kind() == std::io::ErrorKind::AlreadyExists {
                check_lock_free(data).err().unwrap_or_else(|| "lock file already exists".into())
            } else {
                format!("cannot write {}: {e}", lock_path(data).display())
            }
        })?;
    f.write_all(text.as_bytes()).map_err(|e| e.to_string())
}

pub fn remove_lock(data: &Path) {
    let _ = std::fs::remove_file(lock_path(data));
}

pub fn cmd_status(data: &Path, nolock: bool) -> i32 {
    let s = Style::for_stdout();
    if nolock {
        // No lock to consult — the supervisor (systemd) owns liveness.
        println!("{}chat server status is managed by the supervisor (--nolock){}", s.dim, s.off);
        return 0;
    }
    let Some((pid, started)) = read_lock(data) else {
        println!("{}chat server is not running{} (no lock file)", s.dim, s.off);
        return 1;
    };
    if !pid_alive(pid) {
        println!("{}chat server is not running{} (stale lock pid {pid}, started_at {started}; run `chat server stop` to clean up)", s.amber, s.off);
        return 1;
    }
    let up = fmt_uptime(now_epoch().saturating_sub(started));
    println!("{}{}running{}", s.bold, s.green, s.off);
    println!("{}pid:{} {pid}", s.dim, s.off);
    println!("{}started_at:{} {started}", s.dim, s.off);
    println!("{}uptime:{} {up}", s.dim, s.off);
    0
}

pub fn cmd_stop(data: &Path, nolock: bool) -> i32 {
    let s = Style::for_stdout();
    if nolock {
        println!("{}chat server stop is the supervisor's job (--nolock): use systemctl stop{}", s.dim, s.off);
        return 0;
    }
    let Some((pid, started)) = read_lock(data) else {
        println!("{}chat server is not running{}", s.dim, s.off);
        return 0;
    };
    if !pid_alive(pid) {
        remove_lock(data);
        println!("{}chat server is not running{} (removed stale lock pid {pid}, started_at {started})", s.amber, s.off);
        return 0;
    }
    let _ = std::process::Command::new("kill").arg(pid.to_string()).status();
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(8);
    while std::time::Instant::now() < deadline {
        if !pid_alive(pid) {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(100));
    }
    if pid_alive(pid) {
        let _ = std::process::Command::new("kill").arg("-9").arg(pid.to_string()).status();
        std::thread::sleep(std::time::Duration::from_millis(200));
    }
    remove_lock(data);
    println!("{}{}stopped chat server{} {}(pid {pid}){}", s.bold, s.green, s.off, s.dim, s.off);
    0
}

pub fn cmd_start_background(data: &Path, args: &[String], nolock: bool) -> i32 {
    let style = Style::for_stdout();
    let es = Style::for_stderr();
    // First line: the data dir this invocation resolved to, so it is
    // obvious which .factory/ is in use even if startup is slow or fails.
    println!("👀 read {}{}{}", style.bold, data.display(), style.off);
    if !nolock {
        if let Err(e) = check_lock_free(data) {
            eprintln!("{}fatal:{} {e}", es.red, es.off);
            return 1;
        }
    }
    let exe = match std::env::current_exe() {
        Ok(e) => e,
        Err(e) => {
            eprintln!("{}fatal:{} cannot find current executable: {e}", es.red, es.off);
            return 1;
        }
    };
    let mut child_args: Vec<String> = args.iter().filter(|a| *a != "-fg" && *a != "--fg").cloned().collect();
    child_args.push("-fg".to_string());
    let log_path = data.join("chat.log");
    let log = std::fs::OpenOptions::new().create(true).append(true).open(&log_path).ok();
    let mut cmd = std::process::Command::new(exe);
    cmd.args(&child_args).stdin(std::process::Stdio::null());
    if let Some(log) = log {
        if let Ok(err) = log.try_clone() {
            cmd.stdout(std::process::Stdio::from(log)).stderr(std::process::Stdio::from(err));
        }
    } else {
        cmd.stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null());
    }
    let mut child = match cmd.spawn() {
        Ok(c) => c,
        Err(e) => {
            eprintln!("{}fatal:{} cannot start server: {e}", es.red, es.off);
            return 1;
        }
    };
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(15);
    while std::time::Instant::now() < deadline {
        // With --nolock there is no lock file to signal readiness; probe the
        // port directly (the child inherits --nolock, so it skips the lock).
        let ready = if nolock {
            child.try_wait().ok().flatten().is_none()
                && port_open(&clickable_host(&url_host(data, args)), effective_port(data, args))
        } else {
            read_lock(data).is_some()
        };
        if ready {
            let pid = if nolock { child.id() as i64 } else { read_lock(data).map(|(p, _)| p).unwrap_or(0) };
            let port = effective_port(data, args);
            let host = url_host(data, args);
            let probe_host = clickable_host(&host);
            // The lock is written before the listener binds; wait for the
            // port to accept so the advertised URL works when clicked.
            let listen_deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
            while std::time::Instant::now() < listen_deadline && !port_open(&probe_host, port) {
                if let Ok(Some(status)) = child.try_wait() {
                    eprintln!("{}fatal:{} chat server exited during startup ({status})", es.red, es.off);
                    return 1;
                }
                std::thread::sleep(std::time::Duration::from_millis(100));
            }
            println!("🏭 {}{}factory online{} {}(pid {pid}){}", style.bold, style.green, style.off, style.dim, style.off);
            println!("🌐 listening on {}{}http://{}:{}/{}", style.bold, style.sky, host, port, style.off);
            return 0;
        }
        if let Ok(Some(status)) = child.try_wait() {
            eprintln!("{}fatal:{} chat server exited during startup ({status})", es.red, es.off);
            return 1;
        }
        std::thread::sleep(std::time::Duration::from_millis(100));
    }
    if nolock {
        eprintln!("{}fatal:{} chat server did not open its port within 15s", es.red, es.off);
    } else {
        eprintln!("{}fatal:{} chat server did not create a lock file within 15s", es.red, es.off);
    }
    1
}

fn parse_output(args: &[String]) -> Result<(Vec<String>, String), String> {
    let mut rest = Vec::new();
    let mut format = "md".to_string();
    let mut i = 0;
    while i < args.len() {
        let a = args[i].as_str();
        if a == "-o" || a == "--output" {
            let Some(v) = args.get(i + 1) else { return Err(format!("{a} needs a value (md, json, yaml)")); };
            format = v.trim().to_lowercase();
            i += 2;
            continue;
        }
        if let Some(v) = a.strip_prefix("-o=").or_else(|| a.strip_prefix("--output=")) {
            format = v.trim().to_lowercase();
            i += 1;
            continue;
        }
        if let Some(v) = a.strip_prefix("-o") {
            if !v.is_empty() {
                format = v.trim().to_lowercase();
                i += 1;
                continue;
            }
        }
        rest.push(args[i].clone());
        i += 1;
    }
    if !matches!(format.as_str(), "md" | "json" | "yaml") {
        return Err(format!("unsupported output format '{format}' (use md, json or yaml)"));
    }
    Ok((rest, format))
}

fn cell(v: &Value) -> String {
    let s = match v {
        Value::Null => String::new(),
        Value::String(s) => s.clone(),
        Value::Bool(b) => b.to_string(),
        Value::Number(n) => n.to_string(),
        other => serde_json::to_string(other).unwrap_or_default(),
    };
    s.replace('|', "\\|").replace(['\n', '\r'], " ")
}

fn table(style: &Style, rows: &[Value]) -> String {
    let mut cols: Vec<String> = Vec::new();
    for row in rows {
        if let Some(obj) = row.as_object() {
            for k in obj.keys() {
                if !cols.contains(k) {
                    cols.push(k.clone());
                }
            }
        }
    }
    if cols.is_empty() {
        return "(no rows)\n".to_string();
    }
    let data: Vec<Vec<String>> = rows
        .iter()
        .map(|row| cols.iter().map(|c| cell(row.get(c).unwrap_or(&Value::Null))).collect())
        .collect();
    let mut widths: Vec<usize> = cols.iter().map(|c| c.chars().count()).collect();
    for row in &data {
        for (i, c) in row.iter().enumerate() {
            widths[i] = widths[i].max(c.chars().count());
        }
    }
    let line = |cells: &[String]| -> String {
        let mut out = String::new();
        for (i, c) in cells.iter().enumerate() {
            if i > 0 { out.push_str(" | "); }
            out.push_str(c);
            let pad = widths[i].saturating_sub(c.chars().count());
            for _ in 0..pad { out.push(' '); }
        }
        out.push('\n');
        out
    };
    let mut out = format!("{}{}{}", style.bold, line(&cols), style.off);
    let sep: Vec<String> = widths.iter().map(|w| "-".repeat(*w)).collect();
    out.push_str(&line(&sep));
    for row in &data {
        out.push_str(&line(row));
    }
    out
}

fn render_rows(style: &Style, title: &str, rows: &[Value], format: &str) -> String {
    match format {
        "json" => serde_json::to_string_pretty(rows).unwrap_or_else(|_| "[]".into()) + "\n",
        "yaml" => serde_yaml::to_string(rows).unwrap_or_else(|_| "[]\n".into()),
        _ => {
            if title.is_empty() {
                table(style, rows)
            } else {
                format!("{}# {title}{}\n\n{}", style.bold, style.off, table(style, rows))
            }
        }
    }
}

fn query(root: &Path, sql: &str, mapper: fn(&rusqlite::Row) -> rusqlite::Result<Value>) -> Vec<Value> {
    crate::db::with(root, |c| {
        let Ok(mut st) = c.prepare(sql) else { return Vec::new() };
        let Ok(rows) = st.query_map([], mapper) else { return Vec::new() };
        rows.flatten().collect::<Vec<Value>>()
    })
    .unwrap_or_default()
}

fn rows_chats(root: &Path) -> Vec<Value> {
    query(root, "SELECT id, COALESCE(title,''), COALESCE(project,''), COALESCE(team,''), COALESCE(activity,''), COALESCE(agent,''), COALESCE(model,''), COALESCE(status,''), COALESCE(updated_at,'') FROM conversation ORDER BY updated_at DESC", |r| {
        Ok(json!({"id": r.get::<_, String>(0)?, "title": r.get::<_, String>(1)?, "project": r.get::<_, String>(2)?, "team": r.get::<_, String>(3)?, "activity": r.get::<_, String>(4)?, "agent": r.get::<_, String>(5)?, "model": r.get::<_, String>(6)?, "status": r.get::<_, String>(7)?, "updated_at": r.get::<_, String>(8)?}))
    })
}

fn rows_users(root: &Path) -> Vec<Value> {
    query(root, "SELECT id, name, COALESCE(display_name,''), kind, disabled FROM principal WHERE kind = 'user' ORDER BY id", |r| {
        let id = r.get::<_, i64>(0)?;
        Ok(json!({"id": id, "name": r.get::<_, String>(1)?, "display_name": r.get::<_, String>(2)?, "kind": r.get::<_, String>(3)?, "admin": id == 1, "disabled": r.get::<_, i64>(4)? != 0}))
    })
}

fn rows_agents(root: &Path) -> Vec<Value> {
    query(root, "SELECT name, COALESCE(team,''), COALESCE(activity,''), COALESCE(model,''), COALESCE(description,'') FROM agents WHERE COALESCE(kind,'Agent') = 'Agent' ORDER BY name", |r| {
        Ok(json!({"name": r.get::<_, String>(0)?, "team": r.get::<_, String>(1)?, "activity": r.get::<_, String>(2)?, "model": r.get::<_, String>(3)?, "description": r.get::<_, String>(4)?}))
    })
}

fn rows_sandboxes(root: &Path) -> Vec<Value> {
    query(root, "SELECT ss.session_id, ss.agent_name, ss.container_id, COALESCE(c.team,''), COALESCE(c.activity,''), COALESCE(ss.created_at,'') FROM session_sandbox ss LEFT JOIN conversation c ON c.id = ss.session_id ORDER BY ss.created_at DESC", |r| {
        Ok(json!({"session": r.get::<_, String>(0)?, "agent": r.get::<_, String>(1)?, "container": r.get::<_, String>(2)?, "team": r.get::<_, String>(3)?, "activity": r.get::<_, String>(4)?, "created_at": r.get::<_, String>(5)?}))
    })
}

fn rows_repos(root: &Path) -> Vec<Value> {
    query(root, "SELECT id, name, path, COALESCE(team,''), COALESCE(activity,''), COALESCE(default_branch,'') FROM repos ORDER BY name", |r| {
        Ok(json!({"id": r.get::<_, String>(0)?, "name": r.get::<_, String>(1)?, "path": r.get::<_, String>(2)?, "team": r.get::<_, String>(3)?, "activity": r.get::<_, String>(4)?, "branch": r.get::<_, String>(5)?}))
    })
}

fn rows_worktrees(root: &Path) -> Vec<Value> {
    query(root, "SELECT id, repo_id, branch, path, COALESCE(session_id,''), COALESCE(created_at,'') FROM worktrees ORDER BY created_at", |r| {
        Ok(json!({"id": r.get::<_, String>(0)?, "repo": r.get::<_, String>(1)?, "branch": r.get::<_, String>(2)?, "path": r.get::<_, String>(3)?, "session": r.get::<_, String>(4)?, "created_at": r.get::<_, String>(5)?}))
    })
}

fn rows_pullreqs(root: &Path) -> Vec<Value> {
    query(root, "SELECT p.id, COALESCE(r.name,''), p.number, p.title, p.state, COALESCE(p.author,''), COALESCE(r.team,''), COALESCE(r.activity,''), COALESCE(p.updated_at,'') FROM prs p LEFT JOIN repos r ON r.id = p.repo_id ORDER BY p.updated_at DESC", |r| {
        Ok(json!({"id": r.get::<_, i64>(0)?, "repo": r.get::<_, String>(1)?, "number": r.get::<_, i64>(2)?, "title": r.get::<_, String>(3)?, "state": r.get::<_, String>(4)?, "author": r.get::<_, String>(5)?, "team": r.get::<_, String>(6)?, "activity": r.get::<_, String>(7)?, "updated_at": r.get::<_, String>(8)?}))
    })
}

fn rows_crons(root: &Path) -> Vec<Value> {
    let mut out = Vec::new();
    let list = crate::automations::list(root);
    for a in list.get("automations").and_then(Value::as_array).into_iter().flatten() {
        let cron = a.get("triggers").and_then(Value::as_array).into_iter().flatten().find_map(|t| {
            if t.get("provider").and_then(Value::as_str) == Some("schedule") {
                t.pointer("/schedule/cron").and_then(Value::as_str).map(str::to_string)
            } else { None }
        });
        if let Some(cron) = cron {
            out.push(json!({
                "id": a.get("id").cloned().unwrap_or(Value::Null),
                "name": a.get("name").cloned().unwrap_or(Value::Null),
                "team": a.get("team").cloned().unwrap_or(Value::Null),
                "activity": a.get("activity").cloned().unwrap_or(Value::Null),
                "cron": cron,
                "enabled": a.get("enabled").cloned().unwrap_or(json!(true)),
                "target": a.get("job").and_then(Value::as_str).map(|j| format!("job:{j}")).or_else(|| a.get("project").and_then(Value::as_str).map(|p| format!("project:{p}"))).unwrap_or_default(),
            }));
        }
    }
    out
}

fn rows_webhooks(root: &Path) -> Vec<Value> {
    let mut out = Vec::new();
    for r in crate::resources::kind(root, "Webhook") {
        let name = r.doc.get("name").and_then(Value::as_str).map(str::to_string).unwrap_or_else(|| r.stem());
        out.push(json!({
            "name": name,
            "team": r.team.clone().unwrap_or_default(),
            "path_scope": r.slot.clone().unwrap_or_default(),
            "secret": r.doc.get("secretName").and_then(Value::as_str).unwrap_or(""),
            "enabled": r.doc.get("enabled").and_then(Value::as_bool).unwrap_or(true),
        }));
    }
    out
}

fn rows_queues(_root: &Path) -> Vec<Value> {
    Vec::new()
}

fn rows_jobs(root: &Path) -> Vec<Value> {
    query(root, "SELECT id, name, COALESCE(team,''), COALESCE(activity,''), COALESCE(basedir,''), COALESCE(source_path,''), enabled FROM jobs ORDER BY name", |r| {
        Ok(json!({"id": r.get::<_, i64>(0)?, "name": r.get::<_, String>(1)?, "team": r.get::<_, String>(2)?, "activity": r.get::<_, String>(3)?, "basedir": r.get::<_, String>(4)?, "source": r.get::<_, String>(5)?, "enabled": r.get::<_, i64>(6)? != 0}))
    })
}

fn rows_blueprints(root: &Path) -> Vec<Value> {
    let mut out = Vec::new();
    for f in crate::factory::defs::all(root) {
        let tree = crate::factory::defs::committed(&f.dir);
        let doc = tree.factory();
        let bp = crate::factory::plan::blueprint(&doc);
        out.push(json!({
            "team": f.team,
            "factory": f.slug,
            "name": doc.get("name").and_then(Value::as_str).unwrap_or(&f.slug),
            "worker": bp.as_ref().map(|b| b.worker.clone()).unwrap_or_default(),
            "stages": bp.as_ref().map(|b| b.leaves().len()).unwrap_or(0),
            "path": f.dir.to_string_lossy(),
        }));
    }
    out
}

fn rows_cycles(root: &Path) -> Vec<Value> {
    query(root, "SELECT id, name, COALESCE(factory_id,''), number, state, trigger_source, COALESCE(created_at,''), COALESCE(ended_at,'') FROM runs WHERE kind='cycle' ORDER BY id DESC", |r| {
        Ok(json!({"id": r.get::<_, i64>(0)?, "name": r.get::<_, String>(1)?, "factory": r.get::<_, String>(2)?, "number": r.get::<_, i64>(3)?, "state": r.get::<_, String>(4)?, "trigger": r.get::<_, String>(5)?, "created_at": r.get::<_, String>(6)?, "ended_at": r.get::<_, String>(7)?}))
    })
}

fn rows_workers(root: &Path) -> Vec<Value> {
    let mut out = Vec::new();
    for r in crate::resources::kind(root, crate::agents_files::KIND_WORKER) {
        let (team, activity) = crate::agents_files::resource_scope(&r);
        let spec = r.doc.get("spec").unwrap_or(&r.doc);
        out.push(json!({
            "team": team,
            "activity": activity,
            "worker": crate::agents_files::resource_name(&r),
            "role": spec.get("workerRole").and_then(Value::as_str).unwrap_or("custom"),
            "model": spec.get("model").and_then(Value::as_str).unwrap_or(""),
            "description": crate::agents_files::resource_description(&r),
        }));
    }
    out
}

fn rows_judges(root: &Path) -> Vec<Value> {
    let mut out = Vec::new();
    for f in crate::factory::defs::all(root) {
        let tree = crate::factory::defs::committed(&f.dir);
        for (path, text) in tree.files.iter() {
            let (kind, name) = crate::factory::grammar::classify(path);
            if kind != "judge" { continue; }
            let (front, _body) = crate::factory::defs::split_frontmatter(text);
            out.push(json!({
                "team": f.team,
                "factory": f.slug,
                "judge": name,
                "name": front.get("name").and_then(Value::as_str).unwrap_or(&name),
                "passingScore": front.get("passingScore").cloned().unwrap_or(Value::Null),
                "path": path,
            }));
        }
    }
    out
}

fn rows_si(root: &Path) -> Vec<Value> {
    query(root, "SELECT id, factory_id, judge_slug, title, target, status, COALESCE(created_at,'') FROM improvement_suggestions ORDER BY created_at DESC", |r| {
        Ok(json!({"id": r.get::<_, String>(0)?, "factory": r.get::<_, String>(1)?, "judge": r.get::<_, String>(2)?, "title": r.get::<_, String>(3)?, "target": r.get::<_, String>(4)?, "status": r.get::<_, String>(5)?, "created_at": r.get::<_, String>(6)?}))
    })
}

fn rows_benches(root: &Path) -> Vec<Value> {
    query(root, "SELECT id, factory_id, suite_slug, state, tasks_count, COALESCE(summary,''), COALESCE(started_at,''), COALESCE(finished_at,'') FROM benchmark_runs ORDER BY started_at DESC", |r| {
        Ok(json!({"id": r.get::<_, String>(0)?, "factory": r.get::<_, String>(1)?, "benchmark": r.get::<_, String>(2)?, "state": r.get::<_, String>(3)?, "trials": r.get::<_, i64>(4)?, "summary": r.get::<_, String>(5)?, "started_at": r.get::<_, String>(6)?, "finished_at": r.get::<_, String>(7)?}))
    })
}

fn rows_mcps(root: &Path) -> Vec<Value> {
    let mut out = Vec::new();
    for s in crate::mcps_yaml::load(root) {
        if s.enabled.is_empty() {
            out.push(json!({"team": s.team, "activity": s.activity, "mcp": ""}));
        } else {
            for name in s.enabled {
                out.push(json!({"team": s.team, "activity": s.activity, "mcp": name}));
            }
        }
    }
    out
}

fn resource_rows(root: &Path, resource: &str) -> Option<(&'static str, Vec<Value>)> {
    let r = resource.trim().to_lowercase();
    let out = match r.as_str() {
        "chat" | "chats" | "c" => ("chats", rows_chats(root)),
        "user" | "users" | "u" => ("users", rows_users(root)),
        "agent" | "agents" | "a" => ("agents", rows_agents(root)),
        "sandbox" | "sandboxes" | "sbox" => ("sandboxes", rows_sandboxes(root)),
        "repo" | "repos" | "r" => ("repos", rows_repos(root)),
        "worktree" | "worktrees" | "wt" => ("worktrees", rows_worktrees(root)),
        "pullreq" | "pullreqs" | "pr" => ("pullreqs", rows_pullreqs(root)),
        "cron" | "crons" | "cr" => ("crons", rows_crons(root)),
        "webhook" | "webhooks" | "wh" => ("webhooks", rows_webhooks(root)),
        "queue" | "queues" | "q" => ("queues", rows_queues(root)),
        "job" | "jobs" | "j" => ("jobs", rows_jobs(root)),
        "blueprint" | "blueprints" | "bp" => ("blueprints", rows_blueprints(root)),
        "cycle" | "cycles" | "cy" => ("cycles", rows_cycles(root)),
        "worker" | "workers" | "w" => ("workers", rows_workers(root)),
        "judge" | "judges" | "s" => ("judges", rows_judges(root)),
        "si" => ("si", rows_si(root)),
        "bench" | "benches" | "b" => ("benches", rows_benches(root)),
        "mcp" | "mcps" => ("mcps", rows_mcps(root)),
        _ => return None,
    };
    Some(out)
}

fn append_described(out: &mut String, resource: &crate::resources::Resource) {
    let raw = std::fs::read_to_string(&resource.path)
        .ok()
        .filter(|text| {
            !text.is_empty()
                && !text.lines().any(|line| line.starts_with("---") || line.starts_with("..."))
                && crate::jobs::yaml::parse_documents(text)
                    .map(|docs| docs.len() == 1)
                    .unwrap_or(false)
        });
    let yaml = raw.unwrap_or_else(|| crate::resources::doc_yaml(&resource.doc));
    if !out.is_empty() {
        out.push_str("---\n");
    }
    out.push_str(&yaml);
    if !out.ends_with('\n') {
        out.push('\n');
    }
}

fn describe_yaml(root: &Path, kind: Option<&str>) -> String {
    let mut out = String::new();
    for resource in crate::resources::scan(root) {
        if kind.is_some_and(|wanted| resource.kind != wanted) {
            continue;
        }
        append_described(&mut out, &resource);
    }
    out
}

fn describe_cycle(root: &Path, args: &[String]) -> i32 {
    if args.len() != 1 {
        eprintln!("usage: chat describe cycle <id>");
        return 2;
    }
    let id = match args[0].parse::<i64>() {
        Ok(id) => id,
        Err(_) => {
            eprintln!("chat describe: invalid cycle id `{}`", args[0]);
            return 2;
        }
    };
    let resolved = crate::db::with(root, |c| {
        c.query_row(
            "SELECT r.session_id, f.team_id, f.slug FROM runs r JOIN session_factory sf ON sf.session_id = r.session_id JOIN factories f ON f.id = sf.factory_id WHERE r.id = ?1 AND r.kind = 'cycle'",
            [id],
            |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?, r.get::<_, String>(2)?)),
        )
        .ok()
    })
    .ok()
    .flatten();
    let Some((session, team, slug)) = resolved else {
        eprintln!("chat describe: cycle {id} not found");
        return 1;
    };
    let mut detail = match crate::factory::registry::run_detail(root, &team, &session) {
        Ok(detail) => detail,
        Err(error) => {
            eprintln!("chat describe: {}", error.message);
            return 1;
        }
    };
    if detail.get("run").map(Value::is_null).unwrap_or(true) {
        eprintln!("chat describe: cycle {id} not found");
        return 1;
    }
    detail["factory"] = json!({"team": team, "slug": slug});
    match serde_yaml::to_string(&detail) {
        Ok(yaml) => {
            print!("{yaml}");
            0
        }
        Err(error) => {
            eprintln!("chat describe: cannot serialize cycle {id}: {error}");
            1
        }
    }
}

fn value_id(value: &Value) -> Option<String> {
    match value {
        Value::String(value) => Some(value.clone()),
        Value::Number(value) => Some(value.to_string()),
        _ => None,
    }
}

fn row_matches(row: &Value, id: &str) -> bool {
    const KEYS: &[&str] = &[
        "id", "name", "worker", "session", "container", "repo", "path", "slug",
        "suite", "mcp", "judge", "sessionId", "containerId", "repoId", "factory", "number",
    ];
    KEYS.iter().any(|key| row.get(*key).and_then(value_id).as_deref() == Some(id))
}

fn fallback_describe(root: &Path, resource: &str, id: &str) -> Result<(), String> {
    let Some((_, rows)) = resource_rows(root, resource) else {
        return Err(format!("unknown resource `{resource}`"));
    };
    let matches = rows.into_iter().filter(|row| row_matches(row, id)).collect::<Vec<_>>();
    if matches.is_empty() {
        return Err(format!("{resource} '{id}' not found"));
    }
    let value = if matches.len() == 1 { matches[0].clone() } else { Value::Array(matches) };
    let yaml = serde_yaml::to_string(&value).map_err(|error| error.to_string())?;
    print!("{yaml}");
    Ok(())
}

pub fn run_describe(root: &Path, args: &[String]) -> i32 {
    if args.first().is_some_and(|arg| arg.eq_ignore_ascii_case("cycle") || arg.eq_ignore_ascii_case("cycles")) {
        return describe_cycle(root, &args[1..]);
    }
    if args.len() == 2 {
        match crate::describe::describe(root, &args[0], &args[1]) {
            Ok(Some(yaml)) => {
                print!("{yaml}");
                return 0;
            }
            Ok(None) => {}
            Err(error) => {
                eprintln!("chat describe: {error}");
                return 1;
            }
        }
        if let Err(error) = fallback_describe(root, &args[0], &args[1]) {
            eprintln!("chat describe: {error}");
            return 1;
        }
        return 0;
    }
    if args.len() != 1 {
        eprintln!("usage: chat describe <blueprint|all|cycle <id>|<resource> <id>");
        return 2;
    }
    let resource = args[0].to_lowercase();
    let kind = match resource.as_str() {
        "blueprint" | "blueprints" => Some("Blueprint"),
        "all" => None,
        _ => {
            eprintln!("chat describe: unknown resource `{}` (use blueprint, all, or cycle <id>)", args[0]);
            return 2;
        }
    };
    let yaml = describe_yaml(root, kind);
    if yaml.is_empty() {
        if kind.is_some() {
            eprintln!("chat describe: no Blueprint resources found");
            return 1;
        }
        return 0;
    }
    print!("{yaml}");
    0
}

pub fn run_get(root: &Path, args: &[String]) -> i32 {
    let s = Style::for_stdout();
    let es = Style::for_stderr();
    let (rest, format) = match parse_output(args) {
        Ok(v) => v,
        Err(e) => {
            eprintln!("{}chat get:{} {e}", es.red, es.off);
            return 2;
        }
    };
    let Some(resource) = rest.first() else {
        eprintln!("usage: chat get <resource> [-o md|json|yaml]");
        return 2;
    };
    if resource == "all" {
        let names = [
            ("chats", rows_chats(root)),
            ("users", rows_users(root)),
            ("agents", rows_agents(root)),
            ("sandboxes", rows_sandboxes(root)),
            ("repos", rows_repos(root)),
            ("worktrees", rows_worktrees(root)),
            ("pullreqs", rows_pullreqs(root)),
            ("crons", rows_crons(root)),
            ("webhooks", rows_webhooks(root)),
            ("queues", rows_queues(root)),
            ("jobs", rows_jobs(root)),
            ("blueprints", rows_blueprints(root)),
            ("cycles", rows_cycles(root)),
            ("workers", rows_workers(root)),
            ("judges", rows_judges(root)),
            ("si", rows_si(root)),
            ("benches", rows_benches(root)),
            ("mcps", rows_mcps(root)),
        ];
        match format.as_str() {
            "json" => {
                let mut map = serde_json::Map::new();
                for (k, v) in names { map.insert(k.to_string(), Value::Array(v)); }
                println!("{}", serde_json::to_string_pretty(&Value::Object(map)).unwrap_or_default());
            }
            "yaml" => {
                let mut map = serde_json::Map::new();
                for (k, v) in names { map.insert(k.to_string(), Value::Array(v)); }
                print!("{}", serde_yaml::to_string(&Value::Object(map)).unwrap_or_default());
            }
            _ => {
                for (k, v) in names {
                    print!("{}", render_rows(&s, k, &v, "md"));
                    println!();
                }
            }
        }
        return 0;
    }
    match resource_rows(root, resource) {
        Some((name, rows)) => {
            match format.as_str() {
                "json" => println!("{}", render_rows(&s, name, &rows, "json").trim_end()),
                "yaml" => print!("{}", render_rows(&s, name, &rows, "yaml")),
                _ => print!("{}", render_rows(&s, name, &rows, "md")),
            }
            0
        }
        None => {
            eprintln!("{}chat get:{} unknown resource `{resource}`", es.red, es.off);
            2
        }
    }
}
