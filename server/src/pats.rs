// Personal access tokens: bearer credentials a script or another service uses
// in place of a device cookie. Only the hash is stored; the plaintext is
// returned once, when the token is created.

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;

use rusqlite::Connection;
use rustex1_devserver::{Request, State, Stream};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};

static TOKEN_SEQ: AtomicU64 = AtomicU64::new(0);

pub fn hash(token: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(token.as_bytes());
    format!("{:x}", hasher.finalize())
}

fn random_bytes(len: usize) -> Vec<u8> {
    use std::io::Read;
    let mut buf = vec![0u8; len];
    if let Ok(mut f) = std::fs::File::open("/dev/urandom") {
        if f.read_exact(&mut buf).is_ok() {
            return buf;
        }
    }
    let seed = format!(
        "{}-{}-{}",
        std::process::id(),
        chrono::Utc::now().timestamp_nanos_opt().unwrap_or(0),
        TOKEN_SEQ.fetch_add(1, Ordering::Relaxed)
    );
    let digest = hash(&seed);
    let bytes = digest.as_bytes();
    for (i, slot) in buf.iter_mut().enumerate() {
        *slot = bytes[i % bytes.len()];
    }
    buf
}

fn new_token() -> String {
    let hex: String = random_bytes(24).iter().map(|b| format!("{b:02x}")).collect();
    format!("pat_{hex}")
}

/// The user a bearer token stands for: not revoked, and unexpired (a NULL
/// expiry never expires).
pub fn user_id_for_token(token: &str) -> Option<i64> {
    if token.is_empty() {
        return None;
    }
    let hash = hash(token);
    let now = crate::db::now_iso();
    crate::db::with(&crate::api::project_root(), |c| {
        c.query_row(
            "SELECT user_id FROM pats
              WHERE token_hash = ?1 AND revoked = 0
                AND (expires_at IS NULL OR expires_at > ?2)",
            rusqlite::params![hash, now],
            |r| r.get::<_, i64>(0),
        )
        .ok()
    })
    .ok()
    .flatten()
}

fn row_json(alias: String, id: i64, created_at: String, expires_at: Option<String>, revoked: i64) -> Value {
    json!({
        "id": id,
        "alias": alias,
        "createdAt": created_at,
        "expiresAt": expires_at,
        "revoked": revoked != 0,
    })
}

fn list(c: &Connection, user_id: i64) -> Vec<Value> {
    let Ok(mut stmt) = c.prepare(
        "SELECT id, alias, created_at, expires_at, revoked FROM pats
          WHERE user_id = ?1 ORDER BY created_at DESC, id DESC",
    ) else {
        return Vec::new();
    };
    let rows = stmt.query_map([user_id], |r| {
        Ok(row_json(
            r.get::<_, String>(1)?,
            r.get::<_, i64>(0)?,
            r.get::<_, String>(2)?,
            r.get::<_, Option<String>>(3)?,
            r.get::<_, i64>(4)?,
        ))
    });
    match rows {
        Ok(rows) => rows.flatten().collect(),
        Err(_) => Vec::new(),
    }
}

fn create(user_id: i64, alias: &str, weeks: i64) -> Result<(String, Value), String> {
    let now = chrono::Utc::now();
    let expires_at = if weeks > 0 {
        Some((now + chrono::Duration::weeks(weeks)).to_rfc3339_opts(chrono::SecondsFormat::Millis, true))
    } else {
        None
    };
    let created_at = crate::db::now_iso();
    let token = new_token();
    let token_hash = hash(&token);
    let id = crate::db::with(&crate::api::project_root(), |c| {
        c.execute(
            "INSERT INTO pats (user_id, alias, token_hash, expires_at, revoked, created_at)
             VALUES (?1, ?2, ?3, ?4, 0, ?5)",
            rusqlite::params![user_id, alias, token_hash, expires_at, created_at],
        )
        .map(|_| c.last_insert_rowid())
    })?
    .map_err(|e| e.to_string())?;
    Ok((token, row_json(alias.to_string(), id, created_at, expires_at, 0)))
}

fn revoke(user_id: i64, id: i64) -> Result<bool, String> {
    let changed = crate::db::with(&crate::api::project_root(), |c| {
        c.execute(
            "UPDATE pats SET revoked = 1 WHERE id = ?1 AND user_id = ?2",
            rusqlite::params![id, user_id],
        )
    })?
    .map_err(|e| e.to_string())?;
    Ok(changed > 0)
}

pub fn handle(_state: &Arc<State>, req: &Request, out: &mut Stream<'_>) {
    let Some(user) = crate::auth::current_user(req) else {
        let _ = out.json(401, &json!({ "ok": false, "error": "login required" }));
        return;
    };
    match (req.method.as_str(), req.path.as_str()) {
        ("GET", "/api/pats") => {
            let pats = crate::db::with(&crate::api::project_root(), |c| list(c, user.id))
                .unwrap_or_default();
            let _ = out.json(200, &json!({ "ok": true, "pats": pats, "count": pats.len() }));
        }
        ("POST", "/api/pats") => {
            let body: Value = serde_json::from_slice(&req.body).unwrap_or(Value::Null);
            let alias = body.get("alias").and_then(Value::as_str).unwrap_or("").trim();
            if alias.is_empty() {
                let _ = out.json(400, &json!({ "ok": false, "error": "a token needs an alias" }));
                return;
            }
            let weeks = body.get("weeks").and_then(Value::as_i64).unwrap_or(0).max(0);
            match create(user.id, alias, weeks) {
                Ok((token, pat)) => {
                    let _ = out.json(200, &json!({ "ok": true, "token": token, "pat": pat }));
                }
                Err(e) => {
                    let _ = out.json(400, &json!({ "ok": false, "error": e }));
                }
            }
        }
        ("POST", "/api/pats/revoke") => {
            let body: Value = serde_json::from_slice(&req.body).unwrap_or(Value::Null);
            let id = body.get("id").and_then(Value::as_i64).unwrap_or(0);
            match revoke(user.id, id) {
                Ok(true) => {
                    let _ = out.json(200, &json!({ "ok": true }));
                }
                Ok(false) => {
                    let _ = out.json(404, &json!({ "ok": false, "error": "no such token" }));
                }
                Err(e) => {
                    let _ = out.json(400, &json!({ "ok": false, "error": e }));
                }
            }
        }
        _ => {
            let _ = out.json(405, &json!({ "ok": false, "error": "method not allowed" }));
        }
    }
}
