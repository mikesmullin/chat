use std::path::Path;

use rusqlite::Connection;
use serde_json::{json, Value};

use super::grammar::Problem;

pub fn new_id() -> String {
    format!(
        "f{:x}-{:x}",
        chrono::Utc::now().timestamp_millis(),
        rand_suffix()
    )
}

fn rand_suffix() -> u32 {
    static SEQ: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
    SEQ.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
}

pub fn slugify(name: &str) -> String {
    let mut out = String::new();
    for c in name.chars() {
        if c.is_ascii_alphanumeric() {
            out.push(c.to_ascii_lowercase());
        } else if (c == ' ' || c == '_' || c == '-') && !out.ends_with('-') {
            out.push('-');
        }
    }
    if out.is_empty() {
        out = "factory".to_string();
    }
    out
}

/// Teams come from `teams.yaml` (the source of truth), sorted by name.
pub fn list_teams(root: &Path) -> Vec<Value> {
    let mut teams = super::teams_yaml::load(root);
    teams.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
    teams.iter().map(super::teams_yaml::team_json).collect()
}

pub fn team_by_slug(root: &Path, slug: &str) -> Option<Value> {
    super::teams_yaml::find(root, slug).map(|t| super::teams_yaml::team_json(&t))
}

/// Append the team to `teams.yaml` and mirror it into the `teams` cache table.
pub fn insert_team(root: &Path, c: &Connection, name: &str) -> Result<Value, String> {
    super::teams_yaml::ensure_team(root, name)?;
    super::teams_yaml::sync(c, root);
    super::teams_yaml::find(root, &slugify(name))
        .map(|t| super::teams_yaml::team_json(&t))
        .ok_or_else(|| "team insert failed".to_string())
}

pub fn add_member(_c: &Connection, team_id: &str, user: &str, role: &str) -> Result<(), String> {
    crate::teams::add_member(&crate::api::project_root(), team_id, user, role)
}

pub fn remove_member(_c: &Connection, team_id: &str, user: &str) -> Result<(), String> {
    crate::teams::remove_member(&crate::api::project_root(), team_id, user)
}

pub fn is_member(_c: &Connection, team_id: &str, user: &str) -> bool {
    crate::teams::members_of(&crate::api::project_root(), team_id)
        .iter()
        .any(|(u, _)| u.eq_ignore_ascii_case(user))
}

pub fn members(_c: &Connection, team_id: &str) -> Vec<Value> {
    crate::teams::members_of(&crate::api::project_root(), team_id)
        .into_iter()
        .map(|(user, role)| json!({ "user": user, "role": role }))
        .collect()
}

pub fn list_factories(c: &Connection, team_slug: Option<&str>) -> Vec<Value> {
    let mut sql = String::from(
        "SELECT f.id, f.team_id, f.team_id, f.name, f.slug, f.description, f.source_kind,
                COALESCE(f.source_path,''), f.source_sha, f.schema_version, f.enabled,
                f.created_at, f.updated_at
         FROM factories f",
    );
    if team_slug.is_some() {
        sql.push_str(" WHERE f.team_id = ?1");
    }
    sql.push_str(" ORDER BY f.team_id, f.name");
    let mut stmt = c.prepare(&sql).unwrap();
    let rows = if let Some(slug) = team_slug {
        stmt.query_map([slug], row_factory).unwrap()
    } else {
        stmt.query_map([], row_factory).unwrap()
    };
    rows.flatten().collect()
}

fn row_factory(r: &rusqlite::Row) -> rusqlite::Result<Value> {
    Ok(json!({
        "id": r.get::<_, String>(0)?,
        "teamId": r.get::<_, String>(1)?,
        "teamSlug": r.get::<_, String>(2)?,
        "name": r.get::<_, String>(3)?,
        "slug": r.get::<_, String>(4)?,
        "description": r.get::<_, String>(5)?,
        "sourceKind": r.get::<_, String>(6)?,
        "sourcePath": r.get::<_, String>(7)?,
        "sourceSha": r.get::<_, String>(8)?,
        "schemaVersion": r.get::<_, String>(9)?,
        "enabled": r.get::<_, i64>(10)? != 0,
        "createdAt": r.get::<_, String>(11)?,
        "updatedAt": r.get::<_, String>(12)?,
    }))
}

pub fn factory_by_slug(c: &Connection, team_slug: &str, slug: &str) -> Option<Value> {
    c.query_row(
        "SELECT f.id, f.team_id, f.team_id, f.name, f.slug, f.description, f.source_kind,
                COALESCE(f.source_path,''), f.source_sha, f.schema_version, f.enabled,
                f.created_at, f.updated_at
         FROM factories f
         WHERE f.team_id = ?1 AND f.slug = ?2",
        rusqlite::params![team_slug, slug],
        row_factory,
    )
    .ok()
}

pub fn factory_by_id(c: &Connection, id: &str) -> Option<Value> {
    c.query_row(
        "SELECT f.id, f.team_id, f.team_id, f.name, f.slug, f.description, f.source_kind,
                COALESCE(f.source_path,''), f.source_sha, f.schema_version, f.enabled,
                f.created_at, f.updated_at
         FROM factories f
         WHERE f.id = ?1",
        [id],
        row_factory,
    )
    .ok()
}

pub fn factory_id(c: &Connection, team_slug: &str, slug: &str) -> Option<String> {
    c.query_row(
        "SELECT f.id FROM factories f WHERE f.team_id = ?1 AND f.slug = ?2",
        rusqlite::params![team_slug, slug],
        |r| r.get::<_, String>(0),
    )
    .ok()
}

pub fn insert_factory(
    c: &Connection,
    team_id: &str,
    name: &str,
    slug: &str,
    description: &str,
    source_kind: &str,
    source_path: Option<&str>,
    source_sha: &str,
    schema_version: &str,
) -> Result<String, String> {
    let now = crate::db::now_iso();
    let id = new_id();
    c.execute(
        "INSERT INTO factories (id, team_id, name, slug, description, source_kind, source_path,
                                source_sha, schema_version, enabled, created_at, updated_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, 1, ?10, ?10)",
        rusqlite::params![
            id,
            team_id,
            name,
            slug,
            description,
            source_kind,
            source_path,
            source_sha,
            schema_version,
            now
        ],
    )
    .map_err(|e| e.to_string())?;
    Ok(id)
}

pub fn update_factory_source(
    c: &Connection,
    id: &str,
    source_kind: &str,
    source_path: Option<&str>,
) -> Result<(), String> {
    c.execute(
        "UPDATE factories SET source_kind = ?2, source_path = ?3, updated_at = ?4 WHERE id = ?1",
        rusqlite::params![id, source_kind, source_path, crate::db::now_iso()],
    )
    .map_err(|e| e.to_string())?;
    Ok(())
}

pub fn update_factory_sha(c: &Connection, id: &str, sha: &str) -> Result<(), String> {
    c.execute(
        "UPDATE factories SET source_sha = ?2, updated_at = ?3 WHERE id = ?1",
        rusqlite::params![id, sha, crate::db::now_iso()],
    )
    .map_err(|e| e.to_string())?;
    Ok(())
}

pub fn set_factory_enabled(c: &Connection, id: &str, enabled: bool) -> Result<(), String> {
    c.execute(
        "UPDATE factories SET enabled = ?2, updated_at = ?3 WHERE id = ?1",
        rusqlite::params![id, enabled as i64, crate::db::now_iso()],
    )
    .map_err(|e| e.to_string())?;
    Ok(())
}

pub fn delete_factory(c: &Connection, id: &str) -> Result<(), String> {
    c.execute("DELETE FROM factories WHERE id = ?1", [id])
        .map_err(|e| e.to_string())?;
    Ok(())
}

pub fn attach_session(c: &Connection, factory_id: &str, team_id: &str, session_id: &str) -> Result<(), String> {
    c.execute(
        "INSERT INTO session_factory (session_id, factory_id, team_id, created_at)
         VALUES (?1, ?2, ?3, ?4)
         ON CONFLICT (session_id) DO UPDATE SET factory_id = excluded.factory_id, team_id = excluded.team_id",
        rusqlite::params![session_id, factory_id, team_id, crate::db::now_iso()],
    )
    .map_err(|e| e.to_string())?;
    Ok(())
}

pub fn session_kind(title: &str) -> Option<&'static str> {
    if title.starts_with("Self-improvement:") {
        Some("improvement")
    } else if title.starts_with("Benchmark:") {
        Some("benchmark")
    } else if title.starts_with("Scorer:") {
        Some("scorer")
    } else {
        None
    }
}

pub fn runs_for_factory(c: &Connection, factory_id: &str) -> Vec<Value> {
    let mut stmt = c
        .prepare(
            "SELECT c.id, COALESCE(c.title, ''), c.status, c.created_at, c.updated_at, COALESCE(c.agent, ''),
                    r.id, r.state, r.name, r.number, rs.started_at,
                    COALESCE((SELECT n.content FROM nodes n
                              WHERE n.conversation_id = c.id AND n.role = 'user'
                              ORDER BY n.seq LIMIT 1), '')
             FROM session_factory sf
             JOIN conversation c ON c.id = sf.session_id
             LEFT JOIN run_stages rs ON rs.session_id = c.id
             LEFT JOIN runs r ON r.id = rs.run_id
             WHERE sf.factory_id = ?1
             ORDER BY c.updated_at DESC",
        )
        .unwrap();
    let rows = stmt
        .query_map([factory_id], |r| {
            let title = r.get::<_, String>(1)?;
            let excerpt = r.get::<_, String>(11)?;
            let shown = if title.ends_with('\u{2026}') && !excerpt.is_empty() {
                excerpt.split_whitespace().collect::<Vec<_>>().join(" ")
            } else if title.is_empty() {
                if excerpt.is_empty() {
                    "New run".to_string()
                } else {
                    excerpt.split_whitespace().collect::<Vec<_>>().join(" ")
                }
            } else {
                title.clone()
            };
            Ok(json!({
                "sessionId": r.get::<_, String>(0)?,
                "title": shown,
                "storedTitle": title,
                "excerpt": excerpt,
                "status": r.get::<_, String>(2)?,
                "createdAt": r.get::<_, String>(3)?,
                "updatedAt": r.get::<_, String>(4)?,
                "agent": r.get::<_, String>(5)?,
                "runId": r.get::<_, Option<i64>>(6)?,
                "runState": r.get::<_, Option<String>>(7)?.unwrap_or_default(),
                "jobName": r.get::<_, Option<String>>(8)?.unwrap_or_default(),
                "runNumber": r.get::<_, Option<i64>>(9)?,
                "stageStarted": r.get::<_, Option<String>>(10)?,
            }))
        })
        .unwrap();
    rows.flatten().collect()
}

pub fn problems_json(problems: &[Problem]) -> Vec<Value> {
    problems.iter().map(|p| p.json()).collect()
}