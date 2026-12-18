use std::io::{Read, Write};
use std::net::TcpStream;
use std::path::Path;
use std::time::Duration;

use serde_json::{json, Value};

use angela::sandbox::SandboxRow;

fn base() -> (String, u16) {
    let host = std::env::var("SBOX_HOST").unwrap_or_else(|_| "127.0.0.1".into());
    let port = std::env::var("SBOX_PORT")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(3000u16);
    (host, port)
}

const CONNECT_TIMEOUT: Duration = Duration::from_secs(3);
const READ_TIMEOUT: Duration = Duration::from_secs(180);

pub(crate) fn request(method: &str, path: &str, body: Option<&Value>) -> Result<Value, String> {
    let (host, port) = base();
    let addr = format!("{host}:{port}");
    let sock = addr
        .parse()
        .map_err(|_| format!("bad sbox address: {addr}"))
        .and_then(|a| {
            TcpStream::connect_timeout(&a, CONNECT_TIMEOUT)
                .map_err(|e| format!("sbox is not reachable at {addr}: {e}"))
        })?;
    sock.set_read_timeout(Some(if method == "GET" { CONNECT_TIMEOUT } else { READ_TIMEOUT })).ok();
    sock.set_write_timeout(Some(CONNECT_TIMEOUT)).ok();
    let mut sock = sock;

    let payload = body.map(|b| b.to_string()).unwrap_or_default();
    let mut head = format!(
        "{method} {path} HTTP/1.1\r\nHost: {host}\r\nConnection: close\r\nAccept: application/json\r\n"
    );
    if body.is_some() {
        head.push_str("Content-Type: application/json\r\n");
        head.push_str(&format!("Content-Length: {}\r\n", payload.len()));
    }
    head.push_str("\r\n");
    sock.write_all(head.as_bytes()).map_err(|e| e.to_string())?;
    if !payload.is_empty() {
        sock.write_all(payload.as_bytes()).map_err(|e| e.to_string())?;
    }
    sock.flush().ok();

    let mut raw = Vec::new();
    sock.read_to_end(&mut raw).map_err(|e| e.to_string())?;
    let text = String::from_utf8_lossy(&raw).to_string();
    let Some(split) = text.find("\r\n\r\n") else {
        return Err("sbox sent a malformed response".into());
    };
    let (headers, rest) = text.split_at(split);
    let status: u16 = headers
        .lines()
        .next()
        .and_then(|l| l.split_whitespace().nth(1))
        .and_then(|c| c.parse().ok())
        .unwrap_or(0);
    let body_text = rest.trim_start_matches("\r\n\r\n").trim();
    let parsed: Value = serde_json::from_str(body_text).unwrap_or(Value::Null);

    if (200..300).contains(&status) {
        return Ok(parsed);
    }
    let msg = parsed
        .get("message")
        .and_then(Value::as_str)
        .or_else(|| parsed.get("error").and_then(Value::as_str))
        .or_else(|| {
            parsed
                .get("error")
                .and_then(|e| e.as_object())
                .and_then(|o| o.get("message"))
                .and_then(Value::as_str)
        })
        .map(str::to_string)
        .unwrap_or_else(|| format!("sbox returned HTTP {status}"));
    Err(msg)
}

const GPU_DRIVER_LIB_PREFIXES: &[&str] = &[
    "libcuda.so.",
    "libnvidia-nvvm",
    "libnvidia-ptxjitcompiler.so.",
    "libnvidia-ml.so.",
    "libnvidia-allocator.so.",
];

const MAX_GPU_LIBS: usize = 8;

fn is_soname(file: &str) -> bool {
    let Some((_, tail)) = file.split_once(".so.") else { return false };
    !tail.is_empty() && tail.chars().all(|c| c.is_ascii_digit())
}

fn gpu_setup() -> (Vec<String>, Vec<(String, String)>) {
    for dir in ["/etc/cdi", "/usr/share/cdi", "/var/run/cdi"] {
        if let Ok(rd) = std::fs::read_dir(dir) {
            for e in rd.flatten() {
                let name = e.file_name().to_string_lossy().to_lowercase();
                if name.contains("nvidia") {
                    return (vec!["nvidia.com/gpu".to_string()], Vec::new());
                }
            }
        }
    }
    let mut devices = Vec::new();
    if let Ok(rd) = std::fs::read_dir("/dev") {
        let mut names: Vec<String> = rd
            .flatten()
            .map(|e| e.file_name().to_string_lossy().into_owned())
            .filter(|n| n.starts_with("nvidia"))
            .collect();
        names.sort();
        for n in names {
            let p = format!("/dev/{n}");
            if std::fs::OpenOptions::new().read(true).write(true).open(&p).is_ok() {
                devices.push(p);
            }
        }
    }
    if devices.is_empty() {
        return (devices, Vec::new());
    }
    let mut libs: Vec<(String, String)> = Vec::new();
    for dir in ["/usr/lib", "/usr/lib64", "/usr/lib/x86_64-linux-gnu"] {
        if libs.len() >= MAX_GPU_LIBS {
            break;
        }
        let Ok(rd) = std::fs::read_dir(dir) else { continue };
        let mut names: Vec<String> = rd
            .flatten()
            .map(|e| e.file_name().to_string_lossy().into_owned())
            .filter(|n| {
                is_soname(n)
                    && GPU_DRIVER_LIB_PREFIXES
                        .iter()
                        .any(|p| n.starts_with(p))
            })
            .collect();
        names.sort();
        for n in names {
            if libs.len() >= MAX_GPU_LIBS {
                break;
            }
            let guest = format!("/usr/local/lib/{n}");
            if libs.iter().any(|(_, g)| *g == guest) {
                continue;
            }
            libs.push((format!("{dir}/{n}"), guest));
        }
    }
    (devices, libs)
}

pub fn create(
    root: &Path,
    image: &str,
    worktree_path: &str,
    repo_git_dir: &str,
) -> Result<String, String> {
    create_with_artifacts(root, image, worktree_path, repo_git_dir, None)
}

pub fn create_with_artifacts(
    root: &Path,
    image: &str,
    worktree_path: &str,
    repo_git_dir: &str,
    ns: Option<&str>,
) -> Result<String, String> {
    let payload = json!({ "image": image, "network": true, "resources": { "cpus": 0 } });

    let mut volumes: Vec<Value> = Vec::new();
    if let Some(ns) = ns.filter(|n| !n.trim().is_empty()) {
        if let Ok(dir) = crate::artifacts::ensure_ns(root, ns) {
            volumes.push(json!({
                "type": "bind",
                "path": dir.to_string_lossy(),
                "mount": "/artifacts",
                "mode": "rw",
            }));
        }
    }
    if !worktree_path.trim().is_empty() {
        if !Path::new(worktree_path).is_dir() {
            return Err(format!("worktree path is not a directory: {worktree_path}"));
        }
        volumes.push(json!({
            "type": "bind",
            "path": worktree_path,
            "mount": angela::harness::SANDBOX_MOUNT,
            "mode": "rw",
        }));
    }
    if !repo_git_dir.trim().is_empty() {
        if !Path::new(repo_git_dir).is_dir() {
            return Err(format!("repo git dir is not a directory: {repo_git_dir}"));
        }
        volumes.push(json!({
            "type": "bind",
            "path": repo_git_dir,
            "mount": repo_git_dir,
            "mode": "rw",
        }));
    }

    let (devices, gpu_libs) = gpu_setup();
    for (host, guest) in &gpu_libs {
        volumes.push(json!({
            "type": "bind",
            "path": host,
            "mount": guest,
            "mode": "ro",
        }));
    }
    let had_devices = !devices.is_empty();
    let create_with = |devices: Value, volumes: Value| -> Result<String, String> {
        let mut p = payload.clone();
        if !devices.is_null() {
            p["devices"] = devices;
        }
        p["volumes"] = if volumes.is_null() { json!([]) } else { volumes };
        let created = request("POST", "/api/orchestration/sandboxes", Some(&p))?;
        created
            .get("id")
            .and_then(Value::as_str)
            .filter(|id| !id.is_empty())
            .map(str::to_string)
            .ok_or_else(|| "sbox returned no id".to_string())
    };
    let dev_json = if had_devices { json!(devices) } else { Value::Null };
    let vol_json = if volumes.is_empty() { Value::Null } else { json!(volumes) };
    let id = match create_with(dev_json, vol_json) {
        Ok(id) => id,
        Err(first) if had_devices => {
            let plain: Vec<Value> = volumes
                .iter()
                .filter(|v| {
                    !v.get("mount")
                        .and_then(Value::as_str)
                        .is_some_and(|m| m.starts_with("/usr/local/lib/"))
                })
                .cloned()
                .collect();
            let plain = if plain.is_empty() { Value::Null } else { json!(plain) };
            create_with(Value::Null, plain)
                .map_err(|e| format!("{first} (and without GPU devices: {e})"))?
        }
        Err(e) => return Err(e),
    };

    let _ = root;
    Ok(id)
}

pub(crate) fn viewer_url(id: &str, origin: &str) -> Result<Value, String> {
    let path = if origin.is_empty() {
        format!("/api/containers/{id}/viewer")
    } else {
        let encoded: String = origin
            .bytes()
            .map(|b| match b {
                b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                    (b as char).to_string()
                }
                other => format!("%{other:02X}"),
            })
            .collect();
        format!("/api/containers/{id}/viewer?origin={encoded}")
    };
    request("GET", &path, None)
}

pub fn state(id: &str) -> Option<String> {
    let v = request("GET", &format!("/api/orchestration/sandboxes/{id}"), None).ok()?;
    v.get("state").and_then(Value::as_str).map(str::to_string)
}

pub fn rows() -> Result<Vec<SandboxRow>, String> {
    let v = request("GET", "/api/orchestration/sandboxes", None)?;
    let list = v.get("sandboxes").and_then(Value::as_array).cloned().unwrap_or_default();
    Ok(list
        .iter()
        .map(|s| SandboxRow {
            id: s.get("id").and_then(Value::as_str).unwrap_or_default().to_string(),
            image: s.get("image").and_then(Value::as_str).unwrap_or("unknown").to_string(),
            state: s.get("state").and_then(Value::as_str).unwrap_or("unknown").to_string(),
            created_at: s
                .get("createdAt")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_string(),
        })
        .collect())
}

pub fn destroy(_root: &Path, id: &str) -> Result<(), String> {
    if id.trim().is_empty() {
        return Err("which sandbox?".into());
    }
    request("DELETE", &format!("/api/orchestration/sandboxes/{id}"), None)?;
    Ok(())
}

pub struct SboxBackend {
    pub root: std::path::PathBuf,
}

pub(crate) fn runtime_bin() -> String {
    for bin in ["container", "podman", "docker"] {
        let found = std::env::var("PATH")
            .unwrap_or_default()
            .split(':')
            .filter(|d| !d.is_empty())
            .any(|d| std::fs::metadata(format!("{d}/{bin}")).is_ok());
        if found {
            return bin.to_string();
        }
    }
    "podman".to_string()
}

pub fn exec_command(container: &str, guest: &[String]) -> std::process::Command {
    let mut command = std::process::Command::new(runtime_bin());
    command.args(["exec", "-i", container]);
    command.args(guest);
    command
}

pub fn read_file(container: &str, path: &str) -> Result<Vec<u8>, String> {
    let guest = vec!["cat".to_string(), "--".to_string(), path.to_string()];
    let out = exec_command(container, &guest)
        .output()
        .map_err(|e| format!("could not run container exec: {e}"))?;
    if !out.status.success() {
        return Err(format!(
            "could not read {path} from sandbox: {}",
            String::from_utf8_lossy(&out.stderr).trim()
        ));
    }
    Ok(out.stdout)
}

pub fn write_file(container: &str, path: &str, bytes: &[u8]) -> Result<(), String> {
    use std::io::Write;
    let script = "mkdir -p -- \"$(dirname -- \"$1\")\" && cat > \"$1\"";
    let guest = vec![
        "sh".to_string(),
        "-c".to_string(),
        script.to_string(),
        "sh".to_string(),
        path.to_string(),
    ];
    let mut child = exec_command(container, &guest)
        .stdin(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .map_err(|e| format!("could not run container exec: {e}"))?;
    if let Some(mut stdin) = child.stdin.take() {
        stdin.write_all(bytes).map_err(|e| e.to_string())?;
    }
    let out = child.wait_with_output().map_err(|e| e.to_string())?;
    if !out.status.success() {
        return Err(format!(
            "could not write {path} into sandbox: {}",
            String::from_utf8_lossy(&out.stderr).trim()
        ));
    }
    Ok(())
}

pub fn definitions(root: &std::path::Path, team: &str, activity: &str) -> Vec<serde_json::Value> {
    if !crate::scope::is_set(team, activity) { return Vec::new(); }
    crate::resources::kind(root, "Sandbox").into_iter().filter_map(|r| {
        let dir = crate::paths::data_dir(root).join("teams").join(team).join(activity).join("sandboxes");
        if r.path.parent()? != dir { return None; }
        let name = crate::resources::meta(&r.doc, "name")?;
        let image = crate::resources::field(&r.doc, "image")?.as_str()?.trim();
        if image.is_empty() { return None; }
        Some(json!({"name": name, "image": image}))
    }).collect()
}

pub(crate) fn definition_image(root: &std::path::Path, team: &str, activity: &str, name: &str) -> Result<String, String> {
    let matches: Vec<_> = definitions(root, team, activity).into_iter().filter(|v| v["name"].as_str() == Some(name)).collect();
    match matches.as_slice() {
        [row] => Ok(row["image"].as_str().unwrap_or_default().to_string()),
        [] => Err(format!("sandbox definition {name:?} was not found in {team}/{activity}")),
        _ => Err(format!("sandbox definition {name:?} is duplicated in {team}/{activity}")),
    }
}

impl angela::sandbox::Backend for SboxBackend {
    fn create(&self, image: &str, worktree_path: &str, repo_git_dir: &str) -> Result<String, String> {
        create(&self.root, image, worktree_path, repo_git_dir)
    }
    fn create_for(&self, image: &str, worktree_path: &str, repo_git_dir: &str, session: &str) -> Result<String, String> {
        let ns = crate::artifacts::ns_for_session(&self.root, session);
        let (team, activity) = crate::api::session_scope(&self.root, session)
            .ok_or_else(|| format!("session {session:?} has no team and activity for sandbox {image:?}"))?;
        create_with_artifacts(&self.root, &definition_image(&self.root, &team, &activity, image)?, worktree_path, repo_git_dir, Some(&ns))
    }
    fn prepare_worktree(&self, id: &str) -> Result<(), String> {
        let output = std::process::Command::new(runtime_bin())
            .args(["exec", id, "sudo", "git", "config", "--system", "--replace-all", "safe.directory", "/work", "^/work$"])
            .output().map_err(|e| format!("could not configure sandbox Git: {e}"))?;
        if output.status.success() { Ok(()) } else {
            Err(format!("could not configure sandbox Git: {}", String::from_utf8_lossy(&output.stderr).trim()))
        }
    }
    fn state(&self, id: &str) -> Option<String> {
        state(id)
    }
    fn destroy(&self, id: &str) -> Result<(), String> {
        destroy(&self.root, id)
    }
    fn list(&self) -> Result<Vec<SandboxRow>, String> {
        rows()
    }
    fn exec_argv(&self, container: &str, guest: &[String], env: &[(String, String)]) -> Vec<String> {
        let mut argv = vec![runtime_bin(), "exec".into(), "-i".into()];
        for (k, v) in env {
            argv.push("-e".into());
            argv.push(format!("{k}={v}"));
        }
        argv.push(container.to_string());
        argv.extend(guest.iter().cloned());
        argv
    }
}
