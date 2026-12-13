use std::path::Path;

use rusqlite::{params, OptionalExtension};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};

pub const PREFIX: &str = "pat_";

pub fn hash(token: &str) -> String {
    let mut h = Sha256::new();
    h.update(token.trim().as_bytes());
    format!("{:x}", h.finalize())
}

fn random_token() -> String {
    use std::io::Read;
    let mut buf = [0u8; 32];
    if let Ok(mut f) = std::fs::File::open("/dev/urandom") {
        let _ = f.read_exact(&mut buf);
    }
    let hex: String = buf.iter().map(|b| format!("{b:02x}")).collect();
    format!("{PREFIX}{hex}")
}

fn row_json(r: &rusqlite::Row<'_>) -> rusqlite::Result<Value> {
    Ok(json!({
        "id": r.get::<_, i64>(0)?,
        "alias": r.get::<_, String>(1)?,
        "createdAt": r.get::<_, String>(2)?,
        "expiresAt": r.get::<_, Option<String>>(3)?,
        "revoked": r.get::<_, i64>(4)? != 0,
    }))
}

pub fn user_for_token(root: &Path, token: &str) -> Option<i64> {
    let token = token.trim();
    if token.is_empty() {
        return None;
    }
    let now = crate::db::now_iso();
    crate::db::with(root, |c| {
        c.query_row(
            "SELECT user_id FROM pats
             WHERE token_hash = ?1 AND revoked = 0
               AND (expires_at IS NULL OR expires_at > ?2)",
            params![hash(token), now],
            |r| r.get::<_, i64>(0),
        )
        .optional()
        .unwrap_or(None)
    })
    .ok()
    .flatten()
}

pub fn list(root: &Path, user_id: i64) -> Result<Vec<Value>, String> {
    crate::db::with(root, |c| {
        let mut st = c
            .prepare(
                "SELECT id, alias, created_at, expires_at, revoked FROM pats
                 WHERE user_id = ?1 ORDER BY id DESC",
            )
            .map_err(|e| e.to_string())?;
        let rows = st
            .query_map([user_id], row_json)
            .map_err(|e| e.to_string())?;
        rows.collect::<rusqlite::Result<Vec<Value>>>()
            .map_err(|e| e.to_string())
    })?
}

pub fn create(
    root: &Path,
    user_id: i64,
    alias: &str,
    weeks: i64,
) -> Result<(String, Value), String> {
    let alias = alias.trim();
    if alias.is_empty() {
        return Err("an alias is required".into());
    }
    let weeks = weeks.clamp(0, 520);
    let expires_at = if weeks > 0 {
        Some(
            (chrono::Utc::now() + chrono::Duration::weeks(weeks))
                .to_rfc3339_opts(chrono::SecondsFormat::Millis, true),
        )
    } else {
        None
    };
    let token = random_token();
    let created_at = crate::db::now_iso();
    let id = crate::db::with(root, |c| {
        c.execute(
            "INSERT INTO pats (user_id, alias, token_hash, expires_at, revoked, created_at)
             VALUES (?1, ?2, ?3, ?4, 0, ?5)",
            params![user_id, alias, hash(&token), expires_at, created_at],
        )
        .map(|_| c.last_insert_rowid())
        .map_err(|e| e.to_string())
    })??;
    Ok((
        token,
        json!({
            "id": id,
            "alias": alias,
            "createdAt": created_at,
            "expiresAt": expires_at,
            "revoked": false,
        }),
    ))
}

pub fn revoke(root: &Path, user_id: i64, id: i64) -> Result<(), String> {
    crate::db::with(root, |c| {
        c.execute(
            "UPDATE pats SET revoked = 1 WHERE id = ?1 AND user_id = ?2",
            params![id, user_id],
        )
        .map(|_| ())
        .map_err(|e| e.to_string())
    })??;
    Ok(())
}
