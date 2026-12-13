pub mod agent_tool;
pub mod pump;

use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};

use rusqlite::{params, OptionalExtension};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};

use crate::err::ApiError;

pub const STATE_IDLE: i64 = 0;
pub const STATE_RUNNING: i64 = 1;
pub const STATE_SUCCESS: i64 = 2;
pub const STATE_FAIL: i64 = 3;

fn new_token() -> String {
    static SEQ: AtomicU64 = AtomicU64::new(0);
    let n = SEQ.fetch_add(1, Ordering::Relaxed);
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    let mut h = Sha256::new();
    h.update(format!("{nanos}-{nanos}-{n}-{}", std::process::id()));
    format!("{:x}", h.finalize())
}

const FOLDER_COLS: &str =
    "name, project, concurrency, interaction, ingest_token, created_at, updated_at";

fn folder_row(c: &rusqlite::Connection, name: &str) -> Result<Value, ApiError> {
    let row = c
        .query_row(
            &format!("SELECT {FOLDER_COLS} FROM inbox_folders WHERE name = ?1"),
            params![name],
            |r| {
                Ok((
                    r.get::<_, String>(0)?,
                    r.get::<_, String>(1)?,
                    r.get::<_, i64>(2)?,
                    r.get::<_, String>(3)?,
                    r.get::<_, String>(4)?,
                    r.get::<_, String>(5)?,
                    r.get::<_, String>(6)?,
                ))
            },
        )
        .optional()
        .map_err(|e| ApiError::internal(e.to_string()))?
        .ok_or_else(|| {
            ApiError::not_found("folder_not_found", format!("inbox folder '{name}' not found"))
        })?;
    Ok(json!({
        "name": row.0,
        "project": row.1,
        "concurrency": row.2,
        "interaction": row.3,
        "ingestToken": row.4,
        "createdAt": row.5,
        "updatedAt": row.6,
        "counts": folder_counts(c, name),
    }))
}

fn folder_counts(c: &rusqlite::Connection, name: &str) -> Value {
    let mut counts = json!({"idle": 0, "running": 0, "success": 0, "fail": 0});
    if let Ok(mut st) = c.prepare(
        "SELECT state, COUNT(*) FROM inbox_items WHERE inbox_folder = ?1 GROUP BY state",
    ) {
        if let Ok(rows) = st.query_map(params![name], |r| {
            Ok((r.get::<_, i64>(0)?, r.get::<_, i64>(1)?))
        }) {
            for pair in rows.flatten() {
                match pair.0 {
                    STATE_IDLE => counts["idle"] = json!(pair.1),
                    STATE_RUNNING => counts["running"] = json!(pair.1),
                    STATE_SUCCESS => counts["success"] = json!(pair.1),
                    _ => counts["fail"] = json!(pair.1),
                }
            }
        }
    }
    counts
}

fn interaction_of(c: &rusqlite::Connection, folder: &str) -> Result<String, ApiError> {
    c.query_row(
        "SELECT interaction FROM inbox_folders WHERE name = ?1",
        params![folder],
        |r| r.get::<_, String>(0),
    )
    .optional()
    .map_err(|e| ApiError::internal(e.to_string()))?
    .ok_or_else(|| {
        ApiError::not_found("folder_not_found", format!("inbox folder '{folder}' not found"))
    })
}

fn project_of(c: &rusqlite::Connection, folder: &str) -> Result<String, ApiError> {
    c.query_row(
        "SELECT project FROM inbox_folders WHERE name = ?1",
        params![folder],
        |r| r.get::<_, String>(0),
    )
    .optional()
    .map_err(|e| ApiError::internal(e.to_string()))?
    .ok_or_else(|| {
        ApiError::not_found("folder_not_found", format!("inbox folder '{folder}' not found"))
    })
}

const ITEM_COLS: &str =
    "id, inbox_folder, body, state, queued_at, session_id, error, created_at, updated_at";

fn item_row(row: &rusqlite::Row) -> rusqlite::Result<Value> {
    Ok(json!({
        "id": row.get::<_, i64>(0)?,
        "folder": row.get::<_, String>(1)?,
        "body": row.get::<_, String>(2)?,
        "state": row.get::<_, i64>(3)?,
        "queuedAt": row.get::<_, Option<String>>(4)?,
        "sessionId": row.get::<_, String>(5)?,
        "error": row.get::<_, String>(6)?,
        "createdAt": row.get::<_, String>(7)?,
        "updatedAt": row.get::<_, String>(8)?,
    }))
}

fn item_by_id(c: &rusqlite::Connection, id: i64) -> Result<Value, ApiError> {
    c.query_row(
        &format!("SELECT {ITEM_COLS} FROM inbox_items WHERE id = ?1"),
        params![id],
        item_row,
    )
    .optional()
    .map_err(|e| ApiError::internal(e.to_string()))?
    .ok_or_else(|| ApiError::not_found("item_not_found", format!("inbox item {id} not found")))
}

/// Folders with per-state counts. The SSE topic and `GET inbox` share this.
pub fn list_folders(root: &Path) -> Result<Vec<Value>, ApiError> {
    crate::db::with(root, |c| {
        let names: Vec<String> = {
            let mut st = c
                .prepare("SELECT name FROM inbox_folders ORDER BY name")
                .map_err(|e| ApiError::internal(e.to_string()))?;
            let rows = st
                .query_map([], |r| r.get::<_, String>(0))
                .map_err(|e| ApiError::internal(e.to_string()))?;
            rows.flatten().collect()
        };
        let mut out = Vec::new();
        for name in &names {
            out.push(folder_row(c, name)?);
        }
        Ok(out)
    })
    .map_err(|e| ApiError::internal(e))?
}

pub fn list_items(root: &Path, folder: Option<&str>, limit: i64) -> Result<Vec<Value>, ApiError> {
    let limit = limit.clamp(1, 500);
    crate::db::with(root, |c| {
        let sql = match folder {
            Some(_) => format!(
                "SELECT {ITEM_COLS} FROM inbox_items WHERE inbox_folder = ?1 ORDER BY id DESC LIMIT ?2"
            ),
            None =>
                format!("SELECT {ITEM_COLS} FROM inbox_items ORDER BY id DESC LIMIT ?1"),
        };
        let mut st = c
            .prepare(&sql)
            .map_err(|e| ApiError::internal(e.to_string()))?;
        let rows = match folder {
            Some(f) => st
                .query_map(params![f, limit], item_row)
                .map_err(|e| ApiError::internal(e.to_string()))?,
            None => st
                .query_map(params![limit], item_row)
                .map_err(|e| ApiError::internal(e.to_string()))?,
        };
        Ok(rows.flatten().collect())
    })
    .map_err(|e| ApiError::internal(e))?
}

/// A project is valid for dispatch when it is set and still exists.
/// Folders with a missing/dangling project stay editable, but nothing
/// transitions from idle to running (r6 gate).
pub fn project_ok(root: &Path, project: &str) -> bool {
    let name = project.trim();
    !name.is_empty()
        && crate::db::with(root, |c| {
            c.query_row("SELECT 1 FROM projects WHERE name = ?1", params![name], |_| Ok(()))
                .is_ok()
        })
        .unwrap_or(false)
}

/// Add an item. Automatic folders enqueue on arrival (`queued_at = now`);
/// manual folders land idle and wait for a Play click.
pub fn add_item(root: &Path, folder: &str, body: &str) -> Result<Value, ApiError> {
    let name = folder.trim();
    if name.is_empty() {
        return Err(ApiError::validation("an inbox folder name is required"));
    }
    let text = body.trim();
    if text.is_empty() {
        return Err(ApiError::validation("an inbox item needs some text"));
    }
    crate::db::with(root, |c| {
        let interaction = interaction_of(c, name)?;
        let queued = interaction == "automatic";
        let now = crate::db::now_iso();
        let queued_at = if queued { Some(now.as_str()) } else { None };
        c.execute(
            "INSERT INTO inbox_items (inbox_folder, body, state, queued_at, created_at, updated_at)
             VALUES (?1, ?2, 0, ?3, ?4, ?4)",
            params![name, text, queued_at, now],
        )
        .map_err(|e| ApiError::internal(e.to_string()))?;
        item_by_id(c, c.last_insert_rowid())
    })
    .map_err(|e| ApiError::internal(e))?
}

/// Position of an idle item in its folder's dispatch order (1-based).
fn queue_position(
    c: &rusqlite::Connection,
    folder: &str,
    interaction: &str,
    id: i64,
) -> Result<i64, ApiError> {
    let queued_filter = if interaction == "automatic" {
        ""
    } else {
        " AND queued_at IS NOT NULL"
    };
    let sql = format!(
        "SELECT position FROM (
            SELECT id, ROW_NUMBER() OVER (ORDER BY COALESCE(queued_at, created_at), id) AS position
            FROM inbox_items
            WHERE inbox_folder = ?1 AND state = 0{queued_filter}
         ) WHERE id = ?2"
    );
    let mut st = c
        .prepare(&sql)
        .map_err(|e| ApiError::internal(e.to_string()))?;
    let position = st
        .query_row(params![folder, id], |r| r.get::<_, i64>(0))
        .optional()
        .map_err(|e| ApiError::internal(e.to_string()))?;
    position.ok_or_else(|| ApiError::internal("item vanished from its own queue"))
}

/// Play is a queue request, not a launch (C-1): it requires `state = idle`
/// (C-4, else `item_not_idle`), validates the project (r6), and is a no-op
/// that keeps its place when the item is already queued.
pub fn play_item(root: &Path, folder: &str, id: i64) -> Result<Value, ApiError> {
    let folder = folder.trim();
    crate::db::with(root, |c| {
        let item = item_by_id(c, id)?;
        let state = item.get("state").and_then(Value::as_i64).unwrap_or(-1);
        if state != STATE_IDLE {
            return Err(ApiError::conflict(
                "item_not_idle",
                "only idle items can be played — edit it back to idle first",
            ));
        }
        let owner = item
            .get("folder")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string();
        if owner != folder {
            return Err(ApiError::not_found(
                "item_not_found",
                format!("inbox item {id} not found"),
            ));
        }
        let interaction = interaction_of(c, &owner)?;
        let project = project_of(c, &owner)?;
        if !project_ok(root, &project) {
            return Err(ApiError::conflict(
                "project_missing",
                format!("inbox folder '{owner}' has no valid project — assign one before playing"),
            ));
        }
        let already = item
            .get("queuedAt")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string();
        if already.is_empty() {
            let now = crate::db::now_iso();
            c.execute(
                "UPDATE inbox_items SET queued_at = ?1, updated_at = ?1 WHERE id = ?2",
                params![now, id],
            )
            .map_err(|e| ApiError::internal(e.to_string()))?;
        }
        let position = queue_position(c, &owner, &interaction, id)?;
        Ok(json!({
            "ok": true,
            "queued": true,
            "position": position,
            "requeued": already.is_empty(),
        }))
    })
    .map_err(|e| ApiError::internal(e))?
}

/// Human override from the item edit form. Setting the state to idle clears
/// the session assignment; manual folders then wait for a new Play,
/// automatic folders are requeued immediately (C-4 ordering).
pub fn update_item(
    root: &Path,
    id: i64,
    body: Option<&str>,
    state: Option<i64>,
) -> Result<Value, ApiError> {
    crate::db::with(root, |c| {
        let item = item_by_id(c, id)?;
        if let Some(text) = body {
            let text = text.trim();
            if text.is_empty() {
                return Err(ApiError::validation("an inbox item needs some text"));
            }
            c.execute(
                "UPDATE inbox_items SET body = ?1, updated_at = ?2 WHERE id = ?3",
                params![text, crate::db::now_iso(), id],
            )
            .map_err(|e| ApiError::internal(e.to_string()))?;
        }
        if let Some(next) = state {
            let folder = item
                .get("folder")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_string();
            let interaction = interaction_of(c, &folder)?;
            let now = crate::db::now_iso();
            if next == STATE_IDLE {
                let queued_at = if interaction == "automatic" {
                    Some(now.as_str())
                } else {
                    None
                };
                c.execute(
                    "UPDATE inbox_items SET state = 0, session_id = '', queued_at = ?1, updated_at = ?2 WHERE id = ?3",
                    params![queued_at, now, id],
                )
                .map_err(|e| ApiError::internal(e.to_string()))?;
            } else {
                c.execute(
                    "UPDATE inbox_items SET state = ?1, updated_at = ?2 WHERE id = ?3",
                    params![next, now, id],
                )
                .map_err(|e| ApiError::internal(e.to_string()))?;
            }
        }
        item_by_id(c, id)
    })
    .map_err(|e| ApiError::internal(e))?
}

pub fn delete_item(root: &Path, id: i64) -> Result<Value, ApiError> {
    let removed = crate::db::with(root, |c| {
        c.execute("DELETE FROM inbox_items WHERE id = ?1", params![id])
            .map_err(|e| ApiError::internal(e.to_string()))
    })
    .map_err(|e| ApiError::internal(e))??;
    if removed == 0 {
        return Err(ApiError::not_found(
            "item_not_found",
            format!("inbox item {id} not found"),
        ));
    }
    Ok(json!({ "ok": true, "deleted": id }))
}

pub fn create_folder(
    root: &Path,
    name: &str,
    project: &str,
    interaction: &str,
    concurrency: i64,
) -> Result<Value, ApiError> {
    let name = name.trim();
    if name.is_empty() {
        return Err(ApiError::validation("an inbox folder name is required"));
    }
    let interaction = match interaction.trim() {
        "automatic" => "automatic",
        _ => "manual",
    };
    let concurrency = concurrency.clamp(1, 64);
    let token = new_token();
    crate::db::with(root, |c| {
        let now = crate::db::now_iso();
        c.execute(
            "INSERT INTO inbox_folders (name, project, concurrency, interaction, ingest_token, created_at, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?6)",
            params![name, project.trim(), concurrency, interaction, token, now],
        )
        .map_err(|e| {
            if e.to_string().contains("UNIQUE") {
                ApiError::conflict(
                    "folder_exists",
                    format!("inbox folder '{name}' already exists"),
                )
            } else {
                ApiError::internal(e.to_string())
            }
        })?;
        folder_row(c, name)
    })
    .map_err(|e| ApiError::internal(e))?
}

pub fn update_folder(
    root: &Path,
    name: &str,
    project: Option<&str>,
    interaction: Option<&str>,
    concurrency: Option<i64>,
) -> Result<Value, ApiError> {
    let name = name.trim();
    crate::db::with(root, |c| {
        let exists: bool = c
            .query_row(
                "SELECT COUNT(*) FROM inbox_folders WHERE name = ?1",
                params![name],
                |r| r.get::<_, i64>(0),
            )
            .map(|n| n > 0)
            .map_err(|e| ApiError::internal(e.to_string()))?;
        if !exists {
            return Err(ApiError::not_found(
                "folder_not_found",
                format!("inbox folder '{name}' not found"),
            ));
        }
        let now = crate::db::now_iso();
        if let Some(project) = project {
            c.execute(
                "UPDATE inbox_folders SET project = ?1, updated_at = ?2 WHERE name = ?3",
                params![project.trim(), now, name],
            )
            .map_err(|e| ApiError::internal(e.to_string()))?;
        }
        if let Some(interaction) = interaction {
            let interaction = match interaction.trim() {
                "automatic" => "automatic",
                _ => "manual",
            };
            c.execute(
                "UPDATE inbox_folders SET interaction = ?1, updated_at = ?2 WHERE name = ?3",
                params![interaction, now, name],
            )
            .map_err(|e| ApiError::internal(e.to_string()))?;
        }
        if let Some(concurrency) = concurrency {
            c.execute(
                "UPDATE inbox_folders SET concurrency = ?1, updated_at = ?2 WHERE name = ?3",
                params![concurrency.clamp(1, 64), now, name],
            )
            .map_err(|e| ApiError::internal(e.to_string()))?;
        }
        folder_row(c, name)
    })
    .map_err(|e| ApiError::internal(e))?
}

pub fn delete_folder(root: &Path, name: &str) -> Result<Value, ApiError> {
    let removed = crate::db::with(root, |c| {
        c.execute("DELETE FROM inbox_folders WHERE name = ?1", params![name])
            .map_err(|e| ApiError::internal(e.to_string()))
    })
    .map_err(|e| ApiError::internal(e))??;
    if removed == 0 {
        return Err(ApiError::not_found(
            "folder_not_found",
            format!("inbox folder '{name}' not found"),
        ));
    }
    Ok(json!({ "ok": true, "deleted": name }))
}

pub fn rotate_token(root: &Path, name: &str) -> Result<Value, ApiError> {
    let token = new_token();
    let updated = crate::db::with(root, |c| {
        c.execute(
            "UPDATE inbox_folders SET ingest_token = ?1, updated_at = ?2 WHERE name = ?3",
            params![token, crate::db::now_iso(), name],
        )
        .map_err(|e| ApiError::internal(e.to_string()))
    })
    .map_err(|e| ApiError::internal(e))?;
    let updated = updated?;
    if updated == 0 {
        return Err(ApiError::not_found(
            "folder_not_found",
            format!("inbox folder '{name}' not found"),
        ));
    }
    crate::db::with(root, |c| folder_row(c, name)).map_err(|e| ApiError::internal(e))?
}

/// Webhook ingest: the per-folder bearer token is the only credential
/// (OQ-4). The item follows the same arrival rule as `item-add`.
pub fn ingest(root: &Path, body: &Value, token: &str) -> Result<(u16, Value), ApiError> {
    let folder = body
        .get("folder")
        .and_then(Value::as_str)
        .unwrap_or("")
        .trim()
        .to_string();
    let text = body.get("body").and_then(Value::as_str).unwrap_or("");
    if folder.is_empty() {
        return Err(ApiError::validation("an inbox folder is required"));
    }
    let expected = crate::db::with(root, |c| {
        c.query_row(
            "SELECT ingest_token FROM inbox_folders WHERE name = ?1",
            params![folder],
            |r| r.get::<_, String>(0),
        )
        .optional()
        .map_err(|e| ApiError::internal(e.to_string()))?
        .ok_or_else(|| {
            ApiError::not_found(
                "folder_not_found",
                format!("inbox folder '{folder}' not found"),
            )
        })
    })
    .map_err(|e| ApiError::internal(e))?;
    let expected = expected?;
    if token.is_empty() || token != expected {
        return Err(ApiError::new(401, "bad_token", "invalid inbox ingest token"));
    }
    let item = add_item(root, &folder, text)?;
    crate::events::bump_inbox();
    Ok((200, json!({ "ok": true, "item": item })))
}

/// `chat__inbox_transit`: the item is resolved from the calling session —
/// never from an argument (OQ-9). Zero or multiple matches are errors.
pub fn transit_for_session(root: &Path, session: &str, next: i64) -> Result<Value, ApiError> {
    crate::db::with(root, |c| {
        let mut st = c
            .prepare(&format!(
                "SELECT {ITEM_COLS} FROM inbox_items WHERE session_id = ?1 AND state = 1"
            ))
            .map_err(|e| ApiError::internal(e.to_string()))?;
        let rows = st
            .query_map(params![session], item_row)
            .map_err(|e| ApiError::internal(e.to_string()))?;
        let rows: Vec<Value> = rows.flatten().collect();
        match rows.len() {
            0 => Err(ApiError::conflict(
                "no_item_assigned",
                "no inbox item is assigned to this session",
            )),
            1 => {
                let item = &rows[0];
                let id = item.get("id").and_then(Value::as_i64).unwrap_or(0);
                let folder = item
                    .get("folder")
                    .and_then(Value::as_str)
                    .unwrap_or("")
                    .to_string();
                let interaction = interaction_of(c, &folder)?;
                let now = crate::db::now_iso();
                if next == STATE_IDLE {
                    let queued_at = if interaction == "automatic" {
                        Some(now.as_str())
                    } else {
                        None
                    };
                    c.execute(
                        "UPDATE inbox_items SET state = 0, session_id = '', queued_at = ?1, updated_at = ?2 WHERE id = ?3",
                        params![queued_at, now, id],
                    )
                    .map_err(|e| ApiError::internal(e.to_string()))?;
                } else {
                    c.execute(
                        "UPDATE inbox_items SET state = ?1, updated_at = ?2 WHERE id = ?3",
                        params![next, now, id],
                    )
                    .map_err(|e| ApiError::internal(e.to_string()))?;
                }
                item_by_id(c, id)
            }
            _ => Err(ApiError::conflict(
                "multiple_items_assigned",
                "this session is assigned to more than one inbox item",
            )),
        }
    })
    .map_err(|e| ApiError::internal(e))?
}

pub fn handle(
    root: &Path,
    method: &str,
    action: &str,
    query: &str,
    body: &Value,
) -> Result<(u16, Value), ApiError> {
    if method == "GET" {
        let value = match action {
            "inbox" => json!({ "folders": list_folders(root)? }),
            "items" => {
                let folder = super::vcs::query_value(query, "folder");
                let limit: i64 = super::vcs::query_value(query, "limit")
                    .parse()
                    .unwrap_or(200);
                let items = list_items(
                    root,
                    if folder.is_empty() { None } else { Some(folder.as_str()) },
                    limit,
                )?;
                json!({ "count": items.len(), "items": items })
            }
            _ => {
                return Err(ApiError::not_found(
                    "not_found",
                    format!("unknown inbox action {action}"),
                ))
            }
        };
        return Ok((200, value));
    }

    let value = match action {
        "folder-create" => {
            let s = |k: &str| body.get(k).and_then(Value::as_str).unwrap_or("").to_string();
            let concurrency = body
                .get("concurrency")
                .and_then(Value::as_i64)
                .unwrap_or(1);
            let folder = create_folder(root, &s("name"), &s("project"), &s("interaction"), concurrency)?;
            json!({ "ok": true, "folder": folder })
        }
        "folder-update" => {
            let name = body.get("name").and_then(Value::as_str).unwrap_or("").to_string();
            let project = body.get("project").and_then(Value::as_str).map(str::to_string);
            let interaction = body
                .get("interaction")
                .and_then(Value::as_str)
                .map(str::to_string);
            let concurrency = body.get("concurrency").and_then(Value::as_i64);
            let folder =
                update_folder(root, &name, project.as_deref(), interaction.as_deref(), concurrency)?;
            json!({ "ok": true, "folder": folder })
        }
        "folder-delete" => {
            let name = body.get("name").and_then(Value::as_str).unwrap_or("").to_string();
            delete_folder(root, &name)?
        }
        "folder-token" => {
            let name = body.get("name").and_then(Value::as_str).unwrap_or("").to_string();
            let folder = rotate_token(root, &name)?;
            json!({ "ok": true, "folder": folder })
        }
        "item-add" => {
            let folder = body.get("folder").and_then(Value::as_str).unwrap_or("").to_string();
            let text = body.get("body").and_then(Value::as_str).unwrap_or("");
            let item = add_item(root, &folder, text)?;
            json!({ "ok": true, "item": item })
        }
        "item-play" => {
            let folder = body.get("folder").and_then(Value::as_str).unwrap_or("").to_string();
            let id = body
                .get("id")
                .and_then(Value::as_i64)
                .or_else(|| body.get("id").and_then(Value::as_str).and_then(|s| s.parse().ok()))
                .unwrap_or(0);
            if id <= 0 {
                return Err(ApiError::validation("an item id is required"));
            }
            play_item(root, &folder, id)?
        }
        "item-update" => {
            let id = body
                .get("id")
                .and_then(Value::as_i64)
                .or_else(|| body.get("id").and_then(Value::as_str).and_then(|s| s.parse().ok()))
                .unwrap_or(0);
            if id <= 0 {
                return Err(ApiError::validation("an item id is required"));
            }
            let text = body.get("body").and_then(Value::as_str).map(str::to_string);
            let state = match body.get("state") {
                Some(Value::Number(n)) => n.as_i64(),
                Some(Value::String(s)) => match s.as_str() {
                    "idle" => Some(STATE_IDLE),
                    "running" => Some(STATE_RUNNING),
                    "success" => Some(STATE_SUCCESS),
                    "fail" => Some(STATE_FAIL),
                    _ => None,
                },
                _ => None,
            };
            if body.get("state").is_some() && state.is_none() {
                return Err(ApiError::validation(
                    "state must be idle, running, success or fail",
                ));
            }
            let item = update_item(root, id, text.as_deref(), state)?;
            json!({ "ok": true, "item": item })
        }
        "item-delete" => {
            let id = body
                .get("id")
                .and_then(Value::as_i64)
                .or_else(|| body.get("id").and_then(Value::as_str).and_then(|s| s.parse().ok()))
                .unwrap_or(0);
            if id <= 0 {
                return Err(ApiError::validation("an item id is required"));
            }
            delete_item(root, id)?
        }
        _ => {
            return Err(ApiError::not_found(
                "not_found",
                format!("unknown inbox action {action}"),
            ))
        }
    };
    crate::events::bump_inbox();
    Ok((200, value))
}