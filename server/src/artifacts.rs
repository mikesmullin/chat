use std::collections::HashSet;
use std::path::{Path, PathBuf};

use rusqlite::Connection;
use serde_json::{json, Value};

pub fn artifacts_root(root: &Path) -> PathBuf {
    crate::paths::data_dir(root).join("artifacts")
}

fn safe_segment(s: &str) -> bool {
    !s.is_empty() && s != "." && s != ".." && !s.contains('/') && !s.contains('\\') && !s.contains('\0')
}

fn clean_name(name: &str) -> String {
    let base = name.rsplit(['/', '\\']).next().unwrap_or(name).trim();
    let mut out: String = base
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_') { c } else { '_' })
        .collect();
    while out.starts_with('.') {
        out.remove(0);
    }
    if out.is_empty() {
        out = "artifact".into();
    }
    out
}

fn kind_for(name: &str) -> (&'static str, &'static str) {
    let ext = name.rsplit('.').next().unwrap_or("").to_ascii_lowercase();
    match ext.as_str() {
        "png" => ("image", "image/png"),
        "jpg" | "jpeg" => ("image", "image/jpeg"),
        "gif" => ("image", "image/gif"),
        "webp" => ("image", "image/webp"),
        "svg" => ("image", "image/svg+xml"),
        "mp4" => ("video", "video/mp4"),
        "webm" => ("video", "video/webm"),
        "mov" => ("video", "video/quicktime"),
        "mkv" => ("video", "video/x-matroska"),
        "mp3" => ("audio", "audio/mpeg"),
        "wav" => ("audio", "audio/wav"),
        "ogg" => ("audio", "audio/ogg"),
        "m4a" => ("audio", "audio/mp4"),
        "md" | "txt" | "log" | "json" | "yaml" | "yml" | "csv" => ("text", "text/plain"),
        "pdf" => ("document", "application/pdf"),
        _ => ("file", "application/octet-stream"),
    }
}

fn cycle_id_for_session(c: &Connection, session: &str) -> Option<i64> {
    c.query_row(
        "SELECT r.id FROM runs r
         WHERE r.kind = 'cycle'
           AND (r.session_id = ?1
                OR EXISTS (SELECT 1 FROM run_tasks rt WHERE rt.run_id = r.id AND rt.session_id = ?1)
                OR EXISTS (SELECT 1 FROM run_stages rs WHERE rs.run_id = r.id AND rs.session_id = ?1))
         ORDER BY r.id DESC LIMIT 1",
        [session],
        |r| r.get(0),
    )
    .ok()
}

pub fn owner_for_session(c: &Connection, session: &str) -> (String, String) {
    if let Some(id) = cycle_id_for_session(c, session) {
        return ("cycle".to_string(), id.to_string());
    }
    ("session".to_string(), session.to_string())
}

fn owner_for_ns(c: &Connection, ns: &str) -> (String, String) {
    let numeric = ns.parse::<i64>().ok();
    if let Some(id) = numeric {
        let exists: bool = c
            .query_row("SELECT 1 FROM runs WHERE id = ?1", [id], |r| r.get::<_, i64>(0))
            .is_ok();
        if exists {
            return ("cycle".to_string(), ns.to_string());
        }
    }
    ("session".to_string(), ns.to_string())
}

pub fn ns_for_session(root: &Path, session: &str) -> String {
    let trimmed = session.trim();
    if trimmed.is_empty() {
        return "misc".into();
    }
    if let Ok(Some(id)) = crate::db::with(root, |c| cycle_id_for_session(c, trimmed)) {
        return id.to_string();
    }
    trimmed.to_string()
}

pub fn ensure_ns(root: &Path, ns: &str) -> Result<PathBuf, String> {
    if !safe_segment(ns) {
        return Err(format!("invalid artifact namespace '{ns}'"));
    }
    let dir = artifacts_root(root).join(ns);
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    Ok(dir)
}

fn walk(base: &Path, dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(rd) = std::fs::read_dir(dir) else { return };
    for entry in rd.flatten() {
        let path = entry.path();
        let name = entry.file_name().to_string_lossy().to_string();
        if name.starts_with('.') {
            continue;
        }
        if path.is_dir() {
            walk(base, &path, out);
        } else if path.is_file() {
            out.push(path.strip_prefix(base).unwrap_or(&path).to_path_buf());
        }
    }
}

fn url_encode_path(rel: &str) -> String {
    rel.split('/')
        .map(|seg| {
            seg.bytes()
                .map(|b| match b {
                    b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => (b as char).to_string(),
                    other => format!("%{other:02X}"),
                })
                .collect::<String>()
        })
        .collect::<Vec<_>>()
        .join("/")
}

fn insert_row(
    root: &Path,
    owner_kind: &str,
    owner_id: &str,
    session_id: &str,
    rel: &str,
    source: &str,
    created_at: &str,
) {
    let full = artifacts_root(root).join(rel);
    let Ok(meta) = std::fs::metadata(&full) else { return };
    let name = rel.rsplit('/').next().unwrap_or(rel);
    let (kind, mime) = kind_for(name);
    let _ = crate::db::with(root, |c| {
        c.execute(
            "INSERT INTO artifacts (owner_kind, owner_id, session_id, kind, name, mime, size, path, source, created_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)
             ON CONFLICT(path) DO UPDATE SET
               owner_kind = excluded.owner_kind, owner_id = excluded.owner_id,
               session_id = excluded.session_id, kind = excluded.kind, name = excluded.name,
               mime = excluded.mime, size = excluded.size, source = excluded.source",
            rusqlite::params![
                owner_kind,
                owner_id,
                session_id,
                kind,
                name,
                mime,
                meta.len() as i64,
                rel,
                source,
                created_at
            ],
        )
        .map(|_| ())
        .map_err(|e| e.to_string())
    });
}

pub fn register_rel(root: &Path, session: &str, rel: &str, source: &str) {
    let rel = rel.trim_start_matches('/');
    if rel.is_empty() {
        return;
    }
    let (kind, id) = crate::db::with(root, |c| owner_for_session(c, session))
        .ok()
        .unwrap_or_else(|| ("session".to_string(), session.to_string()));
    let now = crate::db::now_iso();
    insert_row(root, &kind, &id, session, rel, source, &now);
}

fn sync_owner_dir(root: &Path, kind: &str, id: &str) {
    if !safe_segment(id) {
        return;
    }
    let base = artifacts_root(root).join(id);
    if !base.is_dir() {
        return;
    }
    let mut rels = Vec::new();
    walk(&base, &base, &mut rels);
    let existing: HashSet<String> = crate::db::with(root, |c| {
        let mut set = HashSet::new();
        if let Ok(mut stmt) = c.prepare("SELECT path FROM artifacts WHERE owner_kind = ?1 AND owner_id = ?2") {
            if let Ok(iter) = stmt.query_map([kind, id], |r| r.get::<_, String>(0)) {
                for p in iter.flatten() {
                    set.insert(p);
                }
            }
        }
        set
    })
    .unwrap_or_default();
    for rel in rels {
        let rel_str = format!("{id}/{}", rel.to_string_lossy().replace('\\', "/"));
        if existing.contains(&rel_str) {
            continue;
        }
        let full = base.join(&rel);
        let created = std::fs::metadata(&full)
            .ok()
            .and_then(|m| m.modified().ok())
            .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
            .map(|d| d.as_secs() as i64)
            .and_then(|s| chrono::DateTime::from_timestamp(s, 0))
            .map(|t| t.to_rfc3339())
            .unwrap_or_else(crate::db::now_iso);
        insert_row(root, kind, id, "", &rel_str, "filesystem", &created);
    }
}

pub fn sync_from_disk(root: &Path) {
    let base = artifacts_root(root);
    let Ok(rd) = std::fs::read_dir(&base) else { return };
    for entry in rd.flatten() {
        if !entry.path().is_dir() {
            continue;
        }
        let ns = entry.file_name().to_string_lossy().to_string();
        if ns.starts_with('.') || !safe_segment(&ns) {
            continue;
        }
        let (kind, id) = crate::db::with(root, |c| owner_for_ns(c, &ns))
            .ok()
            .unwrap_or_else(|| ("session".to_string(), ns.clone()));
        sync_owner_dir(root, &kind, &id);
    }
}

pub fn list_owner_conn(c: &Connection, kind: &str, id: &str) -> Vec<Value> {
    let mut out = Vec::new();
    let Ok(mut stmt) = c.prepare(
        "SELECT id, owner_kind, owner_id, session_id, kind, name, mime, size, path, source, created_at
         FROM artifacts WHERE owner_kind = ?1 AND owner_id = ?2 ORDER BY created_at DESC, id DESC",
    ) else {
        return out;
    };
    if let Ok(iter) = stmt.query_map([kind, id], |r| {
        let path: String = r.get(8)?;
        let name: String = r.get(5)?;
        Ok(json!({
            "id": r.get::<_, i64>(0)?,
            "ownerKind": r.get::<_, String>(1)?,
            "ownerId": r.get::<_, String>(2)?,
            "sessionId": r.get::<_, String>(3)?,
            "kind": r.get::<_, String>(4)?,
            "name": name,
            "mime": r.get::<_, String>(6)?,
            "size": r.get::<_, i64>(7)?,
            "path": path,
            "key": path,
            "url": format!("/artifacts/{}", url_encode_path(&path)),
            "source": r.get::<_, String>(9)?,
            "createdAt": r.get::<_, String>(10)?,
            "modifiedAt": r.get::<_, String>(10)?,
        }))
    }) {
        for row in iter.flatten() {
            out.push(row);
        }
    }
    out
}

pub fn list_for_session_conn(c: &Connection, session: &str) -> Vec<Value> {
    let (kind, id) = owner_for_session(c, session);
    list_owner_conn(c, &kind, &id)
}

pub fn list_for_session(root: &Path, session: &str) -> Vec<Value> {
    let (kind, id) = crate::db::with(root, |c| owner_for_session(c, session))
        .ok()
        .unwrap_or_else(|| ("session".to_string(), session.to_string()));
    sync_owner_dir(root, &kind, &id);
    crate::db::with(root, |c| list_owner_conn(c, &kind, &id))
        .unwrap_or_default()
}

pub fn read_under(base: &Path, rel: &str) -> Option<Vec<u8>> {
    let rel = rel.trim_start_matches('/');
    if rel.is_empty() {
        return None;
    }
    let mut path = base.to_path_buf();
    for seg in rel.split('/') {
        if !safe_segment(seg) {
            return None;
        }
        path.push(seg);
    }
    if let Ok(bytes) = std::fs::read(&path) {
        return Some(bytes);
    }
    if !rel.contains('/') {
        if let Ok(rd) = std::fs::read_dir(base) {
            for entry in rd.flatten() {
                if entry.path().is_dir() {
                    let candidate = entry.path().join(rel);
                    if let Ok(bytes) = std::fs::read(candidate) {
                        return Some(bytes);
                    }
                }
            }
        }
    }
    None
}

pub fn save_bytes(root: &Path, ns: &str, filename: &str, data: &[u8]) -> Result<Value, String> {
    let dir = ensure_ns(root, ns)?;
    let name = clean_name(filename);
    let mut target = dir.join(&name);
    if target.exists() {
        let (stem, ext) = match name.rsplit_once('.') {
            Some((s, e)) => (s.to_string(), format!(".{e}")),
            None => (name.clone(), String::new()),
        };
        let mut n = 1;
        loop {
            let candidate = dir.join(format!("{stem}-{n}{ext}"));
            if !candidate.exists() {
                target = candidate;
                break;
            }
            n += 1;
        }
    }
    std::fs::write(&target, data).map_err(|e| e.to_string())?;
    let final_name = target.file_name().and_then(|n| n.to_str()).unwrap_or(&name).to_string();
    Ok(json!({
        "ok": true,
        "artifact": format!("{ns}/{final_name}"),
        "name": final_name,
        "url": format!("/artifacts/{ns}/{}", url_encode_path(&final_name)),
        "bytes": data.len(),
    }))
}

fn cleanup_owner(root: &Path, kind: &str, id: &str) {
    if !safe_segment(id) {
        return;
    }
    let _ = crate::db::with(root, |c| {
        c.execute(
            "DELETE FROM artifacts WHERE owner_kind = ?1 AND owner_id = ?2",
            rusqlite::params![kind, id],
        )
        .map(|_| ())
        .map_err(|e| e.to_string())
    });
    let dir = artifacts_root(root).join(id);
    let _ = std::fs::remove_dir_all(dir);
}

pub fn cleanup_for_session(root: &Path, session: &str) {
    let sid = session.trim();
    if sid.is_empty() {
        return;
    }
    let (kind, id) = crate::db::with(root, |c| owner_for_session(c, sid))
        .ok()
        .unwrap_or_else(|| ("session".to_string(), sid.to_string()));
    if kind == "session" && id == sid {
        cleanup_owner(root, "session", sid);
    }
}

pub fn cleanup_run(root: &Path, run_id: i64) {
    cleanup_owner(root, "cycle", &run_id.to_string());
}

pub fn cleanup_runs(root: &Path, run_ids: &[i64]) {
    for id in run_ids {
        cleanup_run(root, *id);
    }
}

pub fn container_for_session(root: &Path, session: &str) -> Option<String> {
    crate::db::with(root, |c| {
        c.query_row(
            "SELECT container_id FROM session_sandbox WHERE session_id = ?1 AND container_id != '' ORDER BY created_at DESC LIMIT 1",
            [session],
            |r| r.get::<_, String>(0),
        )
        .ok()
        .or_else(|| {
            c.query_row(
                "SELECT sandbox_id FROM run_stages WHERE session_id = ?1 AND sandbox_id IS NOT NULL AND sandbox_id != '' ORDER BY id DESC LIMIT 1",
                [session],
                |r| r.get::<_, String>(0),
            )
            .ok()
        })
    })
    .ok()
    .flatten()
}

pub fn upload_from_container(root: &Path, session: &str, local_file: &str) -> Result<Value, String> {
    let local = local_file.trim();
    if local.is_empty() {
        return Err("local_file is required".into());
    }
    let path = if local.starts_with('/') { local.to_string() } else { format!("/work/{local}") };
    let container = container_for_session(root, session)
        .ok_or_else(|| "this session has no sandbox container".to_string())?;
    let bytes = crate::sbox::read_file(&container, &path)?;
    let ns = ns_for_session(root, session);
    let name = path.rsplit('/').next().unwrap_or("artifact");
    let mut saved = save_bytes(root, &ns, name, &bytes)?;
    if let Some(art) = saved["artifact"].as_str() {
        register_rel(root, session, art, "chat__upload_artifact");
        saved["id"] = crate::db::with(root, |c| {
            c.query_row("SELECT id FROM artifacts WHERE path = ?1", [art], |r| r.get::<_, i64>(0)).unwrap_or(0)
        })
        .ok()
        .map(Value::from)
        .unwrap_or(Value::Null);
    }
    saved["containerPath"] = json!(path);
    Ok(saved)
}

pub fn download_artifact(root: &Path, session: &str, remote_file: &str, local_file: &str) -> Result<Value, String> {
    let remote = remote_file.trim().trim_start_matches('/');
    let local = local_file.trim();
    if remote.is_empty() || local.is_empty() {
        return Err("remote_file and local_file are required".into());
    }
    let ns = ns_for_session(root, session);
    let remote = remote
        .strip_prefix("artifacts/")
        .map(str::to_string)
        .unwrap_or_else(|| remote.to_string());
    let remote = remote
        .strip_prefix(&format!("{ns}/"))
        .map(str::to_string)
        .unwrap_or(remote);
    let bytes = read_under(&artifacts_root(root).join(&ns), &remote)
        .or_else(|| read_under(&artifacts_root(root), &remote))
        .ok_or_else(|| format!("artifact '{remote}' was not found in namespace {ns}"))?;
    let container = container_for_session(root, session)
        .ok_or_else(|| "this session has no sandbox container".to_string())?;
    let target = if local.starts_with('/') { local.to_string() } else { format!("/work/{local}") };
    crate::sbox::write_file(&container, &target, &bytes)?;
    Ok(json!({ "ok": true, "remote": remote, "local": target, "bytes": bytes.len() }))
}

pub fn after_tool_result(root: &Path, session: &str, tool: &str, text: &str) -> String {
    if !tool.contains("browser_recording") {
        return text.to_string();
    }
    let container = container_for_session(root, session);
    let Some(container) = container else { return text.to_string() };
    let ns = ns_for_session(root, session);
    let mut extra = Vec::new();
    for raw in text.split(|c: char| c.is_whitespace() || matches!(c, '"' | '\'' | '`' | ',' | '}' | ')' | '(' | ';' )) {
        let token = raw.trim_matches(|c: char| !c.is_ascii_graphic());
        if !token.starts_with("/work/") {
            continue;
        }
        let lower = token.to_ascii_lowercase();
        if ![".mp4", ".webm", ".mov", ".mkv", ".gif", ".png", ".jpg", ".jpeg", ".webp"]
            .iter()
            .any(|ext| lower.ends_with(ext))
        {
            continue;
        }
        let name = token.rsplit('/').next().unwrap_or("artifact");
        if let Ok(bytes) = crate::sbox::read_file(&container, token) {
            if let Ok(saved) = save_bytes(root, &ns, name, &bytes) {
                if let Some(art) = saved["artifact"].as_str() {
                    register_rel(root, session, art, tool);
                    extra.push(art.to_string());
                }
            }
        }
    }
    if extra.is_empty() {
        return text.to_string();
    }
    extra.sort();
    extra.dedup();
    let mut out = text.to_string();
    for art in extra {
        let name = art.rsplit('/').next().unwrap_or(&art);
        out.push_str(&format!("\nartifact saved: /artifacts/{art} ({name})"));
    }
    out
}

pub fn adopt_legacy(root: &Path) {
    let dir = artifacts_root(root);
    if !dir.is_dir() {
        return;
    }
    let rows: Vec<(String, String)> = crate::db::with(root, |c| {
        let mut out = Vec::new();
        let Ok(mut stmt) = c.prepare(
            "SELECT DISTINCT conversation_id, COALESCE(payload, '') || ' ' || COALESCE(content, '') FROM nodes
             WHERE COALESCE(payload, '') LIKE '%/media/%' OR COALESCE(content, '') LIKE '%/media/%'",
        ) else {
            return out;
        };
        if let Ok(iter) = stmt.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?))) {
            for row in iter.flatten() {
                out.push(row);
            }
        }
        out
    })
    .unwrap_or_default();
    let mut refs: std::collections::BTreeMap<String, Vec<String>> = std::collections::BTreeMap::new();
    for (session, text) in rows {
        if session.trim().is_empty() {
            continue;
        }
        let ns = ns_for_session(root, &session);
        let mut rest = text.as_str();
        while let Some(pos) = rest.find("/media/") {
            rest = &rest[pos + "/media/".len()..];
            let end = rest
                .find(|c: char| !(c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_')))
                .unwrap_or(rest.len());
            let name = &rest[..end];
            if !name.is_empty() && safe_segment(name) {
                let entry = refs.entry(name.to_string()).or_default();
                if !entry.iter().any(|n| n == &ns) {
                    entry.push(ns.clone());
                }
            }
        }
    }
    for (name, nss) in refs {
        let src = dir.join(&name);
        let has_any = nss.iter().any(|ns| dir.join(ns).join(&name).is_file());
        if src.is_file() && !has_any {
            if let Ok(first_dir) = ensure_ns(root, &nss[0]) {
                let dst = first_dir.join(&name);
                if std::fs::rename(&src, &dst).is_err() {
                    let _ = std::fs::copy(&src, &dst);
                }
            }
        }
        let donor = nss
            .iter()
            .map(|ns| dir.join(ns).join(&name))
            .find(|p| p.is_file());
        if let Some(donor) = donor {
            for ns in &nss {
                let dst = dir.join(ns).join(&name);
                if !dst.exists() {
                    if let Ok(ns_dir) = ensure_ns(root, ns) {
                        let _ = std::fs::copy(&donor, ns_dir.join(&name));
                    }
                }
            }
            if src.is_file() {
                let _ = std::fs::remove_file(&src);
            }
        }
    }
    sync_from_disk(root);
}

pub fn register_tools(agent: &mut agl::agent::Agent, gate: &angela::chat_tools::Gate) {
    let _ = angela::chat_tools::gate_tool(
        agent,
        "chat__upload_artifact",
        "Copy a file from inside the session's sandbox to the host artifacts store and register it with this chat session or cycle. \
         `local_file` is an absolute path inside the sandbox (e.g. /work/demo.mp4) or a path relative to /work. Returns the artifact id, name and web URL.",
        &json!({
            "type": "object",
            "properties": {
                "local_file": { "type": "string", "description": "path to the file inside the sandbox" }
            },
            "required": ["local_file"]
        }),
        gate,
        {
            let session = gate.session.clone();
            Box::new(move |args: &Value| {
                let root = crate::api::project_root();
                let file = args.get("local_file").and_then(Value::as_str).unwrap_or_default();
                upload_from_container(&root, &session, file)
                    .map(|v| v.to_string())
                    .map_err(|e| format!("upload_artifact failed: {e}"))
            })
        },
    );
    let _ = angela::chat_tools::gate_tool(
        agent,
        "chat__download_artifact",
        "Copy a registered artifact from the host artifacts store into the session's sandbox. \
         `remote_file` is the artifact name relative to this session's artifacts directory (e.g. demo.mp4). \
         `local_file` is the destination path inside the sandbox (relative paths resolve under /work).",
        &json!({
            "type": "object",
            "properties": {
                "remote_file": { "type": "string", "description": "artifact path relative to the session's artifacts directory" },
                "local_file": { "type": "string", "description": "destination path inside the sandbox" }
            },
            "required": ["remote_file", "local_file"]
        }),
        gate,
        {
            let session = gate.session.clone();
            Box::new(move |args: &Value| {
                let root = crate::api::project_root();
                let remote = args.get("remote_file").and_then(Value::as_str).unwrap_or_default();
                let local = args.get("local_file").and_then(Value::as_str).unwrap_or_default();
                download_artifact(&root, &session, remote, local)
                    .map(|v| v.to_string())
                    .map_err(|e| format!("download_artifact failed: {e}"))
            })
        },
    );
}

pub fn adopt_pr_attachments(root: &Path) {
    let rows: Vec<(i64, String, String, String, String, String)> = crate::db::with(root, |c| {
        let mut out = Vec::new();
        let Ok(mut stmt) = c.prepare(
            "SELECT pa.pr_id, pa.name, pa.path, COALESCE(p.author, '')
             FROM pr_attachments pa JOIN prs p ON p.id = pa.pr_id",
        ) else {
            return out;
        };
        if let Ok(iter) = stmt.query_map([], |r| {
            Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?, r.get::<_, String>(2)?, r.get::<_, String>(3)?))
        }) {
            for (pr_id, name, path, author) in iter.flatten() {
                let Some(session) = author.strip_prefix("agent:") else { continue };
                if session.trim().is_empty() {
                    continue;
                }
                let (kind, owner_id) = owner_for_session(c, session);
                out.push((pr_id, name, path, session.to_string(), kind, owner_id));
            }
        }
        out
    })
    .unwrap_or_default();
    let current_vcs = crate::paths::data_dir(root).join("vcs").join("attachments");
    for (pr_id, name, stored, session, kind, owner_id) in rows {
        let Ok(ns_dir) = ensure_ns(root, &owner_id) else { continue };
        let dst = ns_dir.join(clean_name(&name));
        let rel = format!("{owner_id}/{}", clean_name(&name));
        if !dst.exists() {
            let mut candidates = vec![PathBuf::from(&stored)];
            candidates.push(current_vcs.join(pr_id.to_string()).join(&name));
            if let Some(found) = candidates.into_iter().find(|p| p.is_file()) {
                if std::fs::copy(&found, &dst).is_err() {
                    continue;
                }
            } else {
                continue;
            }
        }
        let now = crate::db::now_iso();
        insert_row(root, &kind, &owner_id, &session, &rel, "pr_attachment", &now);
    }
}
