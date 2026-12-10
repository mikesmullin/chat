use std::path::Path;

use rusqlite::Connection;
use serde_json::{json, Value};

use crate::err::ApiError;

use super::store;

fn new_id() -> String {
    format!(
        "si-{:x}-{:x}",
        chrono::Utc::now().timestamp_millis(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.subsec_nanos())
            .unwrap_or(0)
    )
}

fn row(r: &rusqlite::Row) -> rusqlite::Result<Value> {
    Ok(json!({
        "id": r.get::<_, String>(0)?,
        "scorer": r.get::<_, String>(1)?,
        "title": r.get::<_, String>(2)?,
        "body": r.get::<_, String>(3)?,
        "target": r.get::<_, String>(4)?,
        "fails": r.get::<_, i64>(5)?,
        "runSession": r.get::<_, String>(6)?,
        "status": r.get::<_, String>(7)?,
        "createdAt": r.get::<_, String>(8)?,
    }))
}

const COLS: &str = "id, scorer_slug, title, body, target, fails, run_session, status, created_at";

pub fn rows(c: &Connection, factory_id: &str, status: Option<&str>) -> Vec<Value> {
    let sql = format!(
        "SELECT {COLS} FROM improvement_suggestions WHERE factory_id = ?1
         AND (?2 = '' OR status = ?2) ORDER BY created_at DESC"
    );
    let Ok(mut stmt) = c.prepare(&sql) else {
        return Vec::new();
    };
    let Ok(iter) = stmt.query_map(rusqlite::params![factory_id, status.unwrap_or("")], row) else {
        return Vec::new();
    };
    iter.flatten().collect()
}

pub fn counts(c: &Connection, factory_id: &str) -> Value {
    let mut out = json!({ "review": 0, "approved": 0, "rejected": 0, "total": 0 });
    let Ok(mut stmt) = c.prepare(
        "SELECT status, COUNT(*) FROM improvement_suggestions WHERE factory_id = ?1 GROUP BY status",
    ) else {
        return out;
    };
    let Ok(iter) = stmt.query_map([factory_id], |r| {
        Ok((r.get::<_, String>(0)?, r.get::<_, i64>(1)?))
    }) else {
        return out;
    };
    let mut total = 0;
    for (status, n) in iter.flatten() {
        if let Some(obj) = out.as_object_mut() {
            obj.insert(status, json!(n));
            total += n;
        }
    }
    if let Some(obj) = out.as_object_mut() {
        obj.insert("total".into(), json!(total));
    }
    out
}

pub fn insert(
    c: &Connection,
    factory_id: &str,
    scorer: &str,
    title: &str,
    body: &str,
    target: &str,
    run_session: &str,
    fails: i64,
) -> Result<Value, String> {
    let title = title.trim();
    if title.is_empty() {
        return Err("a suggestion needs a title".into());
    }
    let target = match target.trim() {
        "definition" => "definition",
        _ => "code",
    };
    let id = new_id();
    c.execute(
        "INSERT INTO improvement_suggestions
           (id, factory_id, scorer_slug, title, body, target, fails, run_session, status, created_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, 'review', ?9)",
        rusqlite::params![
            id,
            factory_id,
            scorer.trim(),
            title,
            body.trim(),
            target,
            fails,
            run_session,
            crate::db::now_iso()
        ],
    )
    .map_err(|e| e.to_string())?;
    c.query_row(
        &format!("SELECT {COLS} FROM improvement_suggestions WHERE id = ?1"),
        [&id],
        row,
    )
    .map_err(|e| e.to_string())
}

pub fn set_status(c: &Connection, id: &str, status: &str) -> Result<Value, String> {
    let status = match status.trim() {
        "approved" | "rejected" | "review" => status.trim(),
        other => return Err(format!("unknown suggestion status `{other}`")),
    };
    let n = c
        .execute(
            "UPDATE improvement_suggestions SET status = ?2 WHERE id = ?1",
            rusqlite::params![id, status],
        )
        .map_err(|e| e.to_string())?;
    if n == 0 {
        return Err(format!("no suggestion `{id}`"));
    }
    c.query_row(
        &format!("SELECT {COLS} FROM improvement_suggestions WHERE id = ?1"),
        [id],
        row,
    )
    .map_err(|e| e.to_string())
}

pub fn list(root: &Path, team: &str, slug: &str, status: &str) -> Result<Value, ApiError> {
    crate::db::with(root, |c| {
        let factory_id = store::factory_id(c, team, slug).ok_or_else(|| {
            ApiError::not_found("factory_not_found", format!("factory '{slug}' not found"))
        })?;
        let rows = rows(c, &factory_id, if status.is_empty() { None } else { Some(status) });
        Ok(json!({
            "suggestions": rows,
            "counts": counts(c, &factory_id),
            "count": rows.len(),
        }))
    })?
}

pub fn review(root: &Path, team: &str, slug: &str, id: &str, status: &str) -> Result<Value, ApiError> {
    crate::db::with(root, |c| {
        let factory_id = store::factory_id(c, team, slug).ok_or_else(|| {
            ApiError::not_found("factory_not_found", format!("factory '{slug}' not found"))
        })?;
        let row = set_status(c, id, status).map_err(ApiError::validation)?;
        Ok(json!({
            "suggestion": row,
            "suggestions": rows(c, &factory_id, None),
            "counts": counts(c, &factory_id),
        }))
    })?
}
