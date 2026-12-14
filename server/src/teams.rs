use std::path::Path;

use rusqlite::Connection;
use serde_json::{json, Value};

/// The team slug convention: the name, trimmed and lowercased. Team names are
/// the identity team_upsert keys on, so the slug never needs its own column.
pub fn slug_of(name: &str) -> String {
    name.trim().to_lowercase()
}

/// Best-effort mirror to factory's MCP tools. A missing or slow factory must
/// never fail the local write: the harness is the source of truth here.
fn replicate(tool: &'static str, args: Value) {
    let Ok(url) = std::env::var("FACTORY") else { return; };
    let url = url.trim().to_string();
    if url.is_empty() {
        return;
    }
    std::thread::spawn(move || {
        let timeout = std::time::Duration::from_secs(3);
        match angela::mcp::connect_http("factory", &url, timeout) {
            Ok(server) => {
                if let Err(e) = server.call_tool(tool, &args, timeout) {
                    eprintln!("factory {tool} replication failed: {e}");
                }
            }
            Err(e) => eprintln!("factory {tool} replication skipped: {e}"),
        }
    });
}

fn activity_rows(c: &Connection, team_id: i64) -> Result<Vec<Value>, String> {
    let mut st = c
        .prepare("SELECT id, name, slug FROM activities WHERE team_id = ?1 ORDER BY name")
        .map_err(|e| e.to_string())?;
    let rows = st
        .query_map([team_id], |r| {
            Ok(json!({
                "id": r.get::<_, i64>(0)?,
                "name": r.get::<_, String>(1)?,
                "slug": r.get::<_, String>(2)?,
            }))
        })
        .map_err(|e| e.to_string())?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| e.to_string())?;
    Ok(rows)
}

fn team_row(c: &Connection, id: i64, name: &str) -> Result<Value, String> {
    Ok(json!({
        "id": id,
        "name": name,
        "slug": slug_of(name),
        "activities": activity_rows(c, id)?,
    }))
}

fn find_team(c: &Connection, team: &str) -> Result<(i64, String), String> {
    let want = team.trim();
    if want.is_empty() {
        return Err("`team` is required".into());
    }
    let mut st = c
        .prepare("SELECT id, name FROM teams ORDER BY name")
        .map_err(|e| e.to_string())?;
    let rows: Vec<(i64, String)> = st
        .query_map([], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?)))
        .map_err(|e| e.to_string())?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| e.to_string())?;
    rows.into_iter()
        .find(|(_, name)| name.eq_ignore_ascii_case(want) || slug_of(name).eq_ignore_ascii_case(want))
        .ok_or_else(|| format!("no team `{team}`"))
}

pub fn list(root: &Path) -> Result<Value, String> {
    let teams = crate::db::with(root, |c| -> Result<Vec<Value>, String> {
        let mut st = c
            .prepare("SELECT id, name FROM teams ORDER BY name")
            .map_err(|e| e.to_string())?;
        let rows: Vec<(i64, String)> = st
            .query_map([], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?)))
            .map_err(|e| e.to_string())?
            .collect::<Result<Vec<_>, _>>()
            .map_err(|e| e.to_string())?;
        rows.into_iter()
            .map(|(id, name)| team_row(c, id, &name))
            .collect()
    })??;
    Ok(json!({ "teams": teams }))
}

pub fn upsert_team(root: &Path, name: &str) -> Result<Value, String> {
    let name = name.trim();
    if name.is_empty() {
        return Err("`name` is required".into());
    }
    let (team, created) = crate::db::with(root, |c| -> Result<(Value, bool), String> {
        let created = c
            .execute(
                "INSERT OR IGNORE INTO teams (name, created_at) VALUES (?1, ?2)",
                rusqlite::params![name, crate::db::now_iso()],
            )
            .map_err(|e| e.to_string())?
            > 0;
        let (id, stored) = c
            .query_row(
                "SELECT id, name FROM teams WHERE name = ?1",
                [name],
                |r| Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?)),
            )
            .map_err(|e| e.to_string())?;
        Ok((team_row(c, id, &stored)?, created))
    })??;
    if created {
        replicate("team_upsert", json!({ "name": name }));
    }
    Ok(team)
}

pub fn upsert_activity(root: &Path, team: &str, name: &str) -> Result<Value, String> {
    let name = name.trim();
    if name.is_empty() {
        return Err("`name` is required".into());
    }
    let slug = slug_of(name);
    let (activity, team_name, created) =
        crate::db::with(root, |c| -> Result<(Value, String, bool), String> {
            let (team_id, team_name) = find_team(c, team)?;
            let created = c
                .execute(
                    "INSERT OR IGNORE INTO activities (team_id, name, slug, created_at) VALUES (?1, ?2, ?3, ?4)",
                    rusqlite::params![team_id, name, slug, crate::db::now_iso()],
                )
                .map_err(|e| e.to_string())?
                > 0;
            if !created {
                c.execute(
                    "UPDATE activities SET name = ?1 WHERE team_id = ?2 AND slug = ?3",
                    rusqlite::params![name, team_id, slug],
                )
                .map_err(|e| e.to_string())?;
            }
            let (id, stored) = c
                .query_row(
                    "SELECT id, name FROM activities WHERE team_id = ?1 AND slug = ?2",
                    rusqlite::params![team_id, slug],
                    |r| Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?)),
                )
                .map_err(|e| e.to_string())?;
            Ok((
                json!({
                    "id": id,
                    "teamId": team_id,
                    "name": stored,
                    "slug": slug,
                }),
                team_name,
                created,
            ))
        })??;
    if created {
        replicate(
            "activity_upsert",
            json!({ "team": team_name, "name": activity["name"] }),
        );
    }
    Ok(activity)
}
