use rusqlite::{params, Connection, OptionalExtension};
use serde_json::{json, Value};

use crate::db::now_iso;

pub fn insert_job(
    c: &Connection,
    team: &str,
    activity: &str,
    name: &str,
    description: &str,
    basedir: &str,
    env: &str,
    definition: &str,
    source_path: &str,
    source_sha: &str,
) -> Result<i64, String> {
    let now = now_iso();
    c.execute(
        "INSERT INTO jobs (team, activity, name, description, basedir, env, definition, source_path, source_sha, created_at, updated_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?10)",
        params![team, activity, name, description, basedir, env, definition, source_path, source_sha, now],
    )
    .map_err(|e| e.to_string())?;
    Ok(c.last_insert_rowid())
}

pub fn update_job(
    c: &Connection,
    id: i64,
    team: &str,
    activity: &str,
    name: &str,
    description: &str,
    basedir: &str,
    env: &str,
    definition: &str,
    source_path: &str,
    source_sha: &str,
) -> Result<(), String> {
    let now = now_iso();
    c.execute(
        "UPDATE jobs SET team = ?2, activity = ?3, name = ?4, description = ?5, basedir = ?6, env = ?7, definition = ?8, source_path = ?9, source_sha = ?10, updated_at = ?11 WHERE id = ?1",
        params![id, team, activity, name, description, basedir, env, definition, source_path, source_sha, now],
    )
    .map(|_| ())
    .map_err(|e| e.to_string())
}

fn job_row(row: &rusqlite::Row) -> rusqlite::Result<Value> {
    Ok(json!({
        "id": row.get::<_, i64>(0)?,
        "team": row.get::<_, String>(1)?,
        "activity": row.get::<_, String>(2)?,
        "name": row.get::<_, String>(3)?,
        "description": row.get::<_, String>(4)?,
        "basedir": row.get::<_, String>(5)?,
        "env": crate::db::parse_json(&row.get::<_, String>(6)?),
        "definition": crate::db::parse_json(&row.get::<_, String>(7)?),
        "sourceKind": "path",
        "sourcePath": row.get::<_, String>(8)?,
        "sourceSha": row.get::<_, String>(9)?,
        "enabled": row.get::<_, i64>(10)? != 0,
        "createdAt": row.get::<_, String>(11)?,
        "updatedAt": row.get::<_, String>(12)?,
    }))
}

pub fn job_flags(c: &Connection, id: i64) -> (bool, i64, i64) {
    c.query_row("SELECT enabled FROM jobs WHERE id = ?1", [id], |r| r.get::<_, i64>(0))
        .map(|e| (e != 0, 0, 0))
        .unwrap_or((true, 0, 0))
}

pub fn set_job_flags(c: &Connection, id: i64, enabled: bool, _next_run_at: i64) -> Result<(), String> {
    c.execute(
        "UPDATE jobs SET enabled = ?2 WHERE id = ?1",
        params![id, if enabled { 1 } else { 0 }],
    )
    .map(|_| ())
    .map_err(|e| e.to_string())
}

pub fn list_jobs(c: &Connection) -> Vec<Value> {
    c.prepare("SELECT id, team, activity, name, description, basedir, env, definition, source_path, source_sha, enabled, created_at, updated_at FROM jobs ORDER BY basedir, name")
        .map(|mut st| st.query_map([], job_row).map(|it| it.flatten().collect()).unwrap_or_default())
        .unwrap_or_default()
}

pub fn list_jobs_scoped(c: &Connection, team: &str, activity: &str) -> Vec<Value> {
    c.prepare("SELECT id, team, activity, name, description, basedir, env, definition, source_path, source_sha, enabled, created_at, updated_at FROM jobs WHERE team = ?1 AND activity = ?2 ORDER BY basedir, name")
        .map(|mut st| st.query_map(params![team, activity], job_row).map(|it| it.flatten().collect()).unwrap_or_default())
        .unwrap_or_default()
}

pub fn job_by_name(c: &Connection, name: &str) -> Option<Value> {
    c.query_row(
        "SELECT id, team, activity, name, description, basedir, env, definition, source_path, source_sha, enabled, created_at, updated_at FROM jobs WHERE name = ?1 ORDER BY id LIMIT 1",
        [name],
        job_row,
    )
    .optional()
    .ok()
    .flatten()
}

pub fn job_by_id(c: &Connection, id: i64) -> Option<Value> {
    c.query_row(
        "SELECT id, team, activity, name, description, basedir, env, definition, source_path, source_sha, enabled, created_at, updated_at FROM jobs WHERE id = ?1",
        [id],
        job_row,
    )
    .optional()
    .ok()
    .flatten()
}

pub fn delete_job(c: &Connection, id: i64) -> Result<usize, String> {
    c.execute("DELETE FROM jobs WHERE id = ?1", [id])
        .map_err(|e| e.to_string())
}

pub fn next_run_number(c: &Connection, job_id: i64) -> i64 {
    c.query_row(
        "SELECT COALESCE(MAX(number), 0) + 1 FROM runs WHERE job_id = ?1",
        [job_id],
        |r| r.get(0),
    )
    .unwrap_or(1)
}

pub fn next_cycle_number(c: &Connection, factory_id: &str) -> i64 {
    c.query_row(
        "SELECT COALESCE(MAX(number), 0) + 1 FROM runs WHERE factory_id = ?1",
        [factory_id],
        |r| r.get(0),
    )
    .unwrap_or(1)
}

pub fn dedupe_seen(c: &Connection, job_id: Option<i64>, factory_id: Option<&str>, dedupe_key: &str) -> bool {
    let n: i64 = if let Some(job) = job_id {
        c.query_row(
            "SELECT COUNT(*) FROM run_queue_items WHERE job_id = ?1 AND dedupe_key = ?2",
            params![job, dedupe_key],
            |r| r.get(0),
        )
        .unwrap_or(0)
    } else if let Some(fid) = factory_id {
        c.query_row(
            "SELECT COUNT(*) FROM run_queue_items WHERE factory_id = ?1 AND dedupe_key = ?2",
            params![fid, dedupe_key],
            |r| r.get(0),
        )
        .unwrap_or(0)
    } else {
        0
    };
    n > 0
}

pub fn insert_queue_item(
    c: &Connection,
    job_id: i64,
    source: &str,
    payload: &str,
) -> Result<i64, String> {
    insert_job_queue_item(c, job_id, source, payload, None)
}

pub fn insert_job_queue_item(
    c: &Connection,
    job_id: i64,
    source: &str,
    payload: &str,
    dedupe_key: Option<&str>,
) -> Result<i64, String> {
    let now = now_iso();
    let source = normalize_source(source);
    c.execute(
        "INSERT INTO run_queue_items (kind, job_id, factory_id, source, dedupe_key, payload, state, created_at, updated_at)
         VALUES ('job', ?1, NULL, ?2, ?3, ?4, 'queued', ?5, ?5)",
        params![job_id, source, dedupe_key, payload, now],
    )
    .map_err(|e| e.to_string())?;
    Ok(c.last_insert_rowid())
}

pub fn insert_cycle_queue_item(
    c: &Connection,
    factory_id: &str,
    source: &str,
    payload: &str,
    dedupe_key: Option<&str>,
) -> Result<i64, String> {
    let now = now_iso();
    let source = normalize_source(source);
    c.execute(
        "INSERT INTO run_queue_items (kind, job_id, factory_id, source, dedupe_key, payload, state, created_at, updated_at)
         VALUES ('cycle', NULL, ?1, ?2, ?3, ?4, 'queued', ?5, ?5)",
        params![factory_id, source, dedupe_key, payload, now],
    )
    .map_err(|e| e.to_string())?;
    Ok(c.last_insert_rowid())
}

fn normalize_source(source: &str) -> &str {
    match source {
        "manual" | "webhook" | "cron" | "agent" | "event" => source,
        _ => "event",
    }
}

pub fn claim_queue_item(c: &Connection) -> Option<i64> {
    let id: Option<i64> = c
        .query_row(
            "SELECT id FROM run_queue_items WHERE state = 'queued' ORDER BY id ASC LIMIT 1",
            [],
            |r| r.get(0),
        )
        .optional()
        .ok()
        .flatten();
    let id = id?;
    let now = now_iso();
    c.execute(
        "UPDATE run_queue_items SET state = 'claimed', claimed_at = ?2, updated_at = ?2 WHERE id = ?1 AND state = 'queued'",
        params![id, now],
    )
    .ok()?;
    Some(id)
}

pub fn insert_run(
    c: &Connection,
    job_id: i64,
    job_name: &str,
    number: i64,
    queue_item_id: i64,
    trigger_source: &str,
    env: &str,
    repo_id: Option<&str>,
    pr_id: Option<i64>,
) -> Result<i64, String> {
    let now = now_iso();
    let source = normalize_source(trigger_source);
    c.execute(
        "INSERT INTO runs (kind, job_id, factory_id, name, number, queue_item_id, trigger_source, state, env, repo_id, pr_id, created_at, updated_at)
         VALUES ('job', ?1, NULL, ?2, ?3, ?4, ?5, 'queued', ?6, ?7, ?8, ?9, ?9)",
        params![job_id, job_name, number, queue_item_id, source, env, repo_id, pr_id, now],
    )
    .map_err(|e| e.to_string())?;
    Ok(c.last_insert_rowid())
}

pub fn insert_cycle_run(
    c: &Connection,
    factory_id: &str,
    name: &str,
    number: i64,
    queue_item_id: Option<i64>,
    trigger_source: &str,
    env: &str,
    repo_id: Option<&str>,
    pr_id: Option<i64>,
) -> Result<i64, String> {
    let now = now_iso();
    let source = normalize_source(trigger_source);
    c.execute(
        "INSERT INTO runs (kind, job_id, factory_id, name, number, queue_item_id, trigger_source, state, env, repo_id, pr_id, created_at, updated_at)
         VALUES ('cycle', NULL, ?1, ?2, ?3, ?4, ?5, 'queued', ?6, ?7, ?8, ?9, ?9)",
        params![factory_id, name, number, queue_item_id, source, env, repo_id, pr_id, now],
    )
    .map_err(|e| e.to_string())?;
    Ok(c.last_insert_rowid())
}

fn run_row(row: &rusqlite::Row) -> rusqlite::Result<Value> {
    let name = row.get::<_, String>(4)?;
    Ok(json!({
        "id": row.get::<_, i64>(0)?,
        "kind": row.get::<_, String>(1)?,
        "jobId": row.get::<_, Option<i64>>(2)?,
        "factoryId": row.get::<_, Option<String>>(3)?,
        "name": name,
        "jobName": name,
        "number": row.get::<_, i64>(5)?,
        "triggerSource": row.get::<_, String>(6)?,
        "state": row.get::<_, String>(7)?,
        "env": crate::db::parse_json(&row.get::<_, String>(8)?),
        "error": row.get::<_, Option<String>>(9)?,
        "repoId": row.get::<_, Option<String>>(10)?,
        "prId": row.get::<_, Option<i64>>(11)?,
        "createdAt": row.get::<_, String>(12)?,
        "startedAt": row.get::<_, Option<String>>(13)?,
        "endedAt": row.get::<_, Option<String>>(14)?,
        "updatedAt": row.get::<_, String>(15)?,
        "definitionSha": row.get::<_, Option<String>>(16)?,
        "createdBy": row.get::<_, Option<String>>(17)?,
        "title": row.get::<_, Option<String>>(18)?,
        "sessionId": row.get::<_, Option<String>>(19)?,
    }))
}

const RUN_COLS: &str =
    "id, kind, job_id, factory_id, name, number, trigger_source, state, env, error, repo_id, pr_id, created_at, started_at, ended_at, updated_at, definition_sha, created_by, title, session_id";

pub fn set_run_session(c: &Connection, run_id: i64, session: &str) -> Result<(), String> {
    c.execute("UPDATE runs SET session_id = ?2 WHERE id = ?1", params![run_id, session])
        .map(|_| ())
        .map_err(|e| e.to_string())
}

pub fn run_for_session(c: &Connection, session: &str) -> Option<Value> {
    c.query_row(&format!("SELECT {RUN_COLS} FROM runs WHERE session_id = ?1"), [session], run_row)
        .optional()
        .ok()
        .flatten()
        .or_else(|| {
            c.query_row(
                &format!("SELECT {RUN_COLS} FROM runs WHERE id = (SELECT run_id FROM run_stages WHERE session_id = ?1 LIMIT 1)"),
                [session],
                run_row,
            )
            .optional()
            .ok()
            .flatten()
        })
}

pub fn set_run_factory(c: &Connection, run_id: i64, factory_id: &str, sha: &str, created_by: &str, title: &str) -> Result<(), String> {
    c.execute(
        "UPDATE runs SET factory_id = ?2, definition_sha = ?3, created_by = ?4, title = ?5 WHERE id = ?1",
        params![run_id, factory_id, sha, created_by, title],
    )
    .map(|_| ())
    .map_err(|e| e.to_string())
}

pub fn factory_runs(c: &Connection, factory_id: &str, limit: i64) -> Vec<Value> {
    c.prepare(&format!(
        "SELECT {RUN_COLS} FROM runs WHERE factory_id = ?1 ORDER BY id DESC LIMIT ?2"
    ))
    .map(|mut st| st.query_map(params![factory_id, limit], run_row).map(|it| it.flatten().collect()).unwrap_or_default())
    .unwrap_or_default()
}

pub fn journal_since(c: &Connection, run_id: i64, after: i64, stage: &str) -> Vec<Value> {
    c.prepare(
        "SELECT id, kind, message, data FROM journal_entries WHERE run_id = ?1 AND id > ?2 AND stage_name = ?3 ORDER BY id",
    )
    .and_then(|mut st| {
        st.query_map(params![run_id, after, stage], |r| {
            Ok(json!({
                "id": r.get::<_, i64>(0)?,
                "kind": r.get::<_, String>(1)?,
                "message": r.get::<_, String>(2)?,
                "data": crate::db::parse_json(&r.get::<_, String>(3)?),
            }))
        })
        .map(|it| it.flatten().collect())
    })
    .unwrap_or_default()
}

pub fn last_journal_id(c: &Connection, run_id: i64) -> i64 {
    c.query_row("SELECT COALESCE(MAX(id), 0) FROM journal_entries WHERE run_id = ?1", [run_id], |r| r.get(0))
        .unwrap_or(0)
}

pub fn run_by_id(c: &Connection, id: i64) -> Option<Value> {
    c.query_row(
        &format!("SELECT {RUN_COLS} FROM runs WHERE id = ?1"),
        [id],
        run_row,
    )
    .optional()
    .ok()
    .flatten()
}

pub fn list_runs(c: &Connection, job_name: Option<&str>, state: &str, limit: i64) -> Vec<Value> {
    match (job_name, state) {
        (Some(job), "all") => c
            .prepare(&format!("SELECT {RUN_COLS} FROM runs WHERE name = ?1 ORDER BY id DESC LIMIT ?2"))
            .unwrap()
            .query_map(params![job, limit], run_row)
            .unwrap()
            .flatten()
            .collect(),
        (Some(job), s) => c
            .prepare(&format!("SELECT {RUN_COLS} FROM runs WHERE name = ?1 AND state = ?2 ORDER BY id DESC LIMIT ?3"))
            .unwrap()
            .query_map(params![job, s, limit], run_row)
            .unwrap()
            .flatten()
            .collect(),
        (None, "all") => c
            .prepare(&format!("SELECT {RUN_COLS} FROM runs ORDER BY id DESC LIMIT ?1"))
            .unwrap()
            .query_map(params![limit], run_row)
            .unwrap()
            .flatten()
            .collect(),
        (None, s) => c
            .prepare(&format!("SELECT {RUN_COLS} FROM runs WHERE state = ?1 ORDER BY id DESC LIMIT ?2"))
            .unwrap()
            .query_map(params![s, limit], run_row)
            .unwrap()
            .flatten()
            .collect(),
    }
}

pub fn runs_for_pr(c: &Connection, pr_id: i64) -> Vec<Value> {
    c.prepare(&format!("SELECT {RUN_COLS} FROM runs WHERE pr_id = ?1 ORDER BY id ASC"))
        .map(|mut st| st.query_map(params![pr_id], run_row).map(|it| it.flatten().collect()).unwrap_or_default())
        .unwrap_or_default()
}

pub fn run_ids_for_pr(c: &Connection, pr_id: i64) -> Vec<i64> {
    runs_for_pr(c, pr_id)
        .into_iter()
        .filter_map(|r| r.get("id").and_then(Value::as_i64))
        .collect()
}

pub fn set_run_state(
    c: &Connection,
    id: i64,
    state: &str,
    error: Option<&str>,
    started: bool,
    ended: bool,
) -> Result<(), String> {
    let now = now_iso();
    if started {
        c.execute(
            "UPDATE runs SET state = ?2, error = ?3, started_at = COALESCE(started_at, ?4), updated_at = ?4 WHERE id = ?1",
            params![id, state, error, now],
        )
        .map_err(|e| e.to_string())?;
    } else if ended {
        c.execute(
            "UPDATE runs SET state = ?2, error = ?3, ended_at = ?4, updated_at = ?4 WHERE id = ?1",
            params![id, state, error, now],
        )
        .map_err(|e| e.to_string())?;
    } else {
        c.execute(
            "UPDATE runs SET state = ?2, error = ?3, updated_at = ?4 WHERE id = ?1",
            params![id, state, error, now],
        )
        .map_err(|e| e.to_string())?;
    }
    Ok(())
}

pub fn insert_stage(
    c: &Connection,
    run_id: i64,
    name: &str,
    position: i64,
    group_name: Option<&str>,
) -> Result<i64, String> {
    let now = now_iso();
    c.execute(
        "INSERT INTO run_stages (run_id, name, position, group_name, state, created_at, updated_at)
         VALUES (?1, ?2, ?3, ?4, 'pending', ?5, ?5)",
        params![run_id, name, position, group_name, now],
    )
    .map_err(|e| e.to_string())?;
    Ok(c.last_insert_rowid())
}

pub fn update_stage(
    c: &Connection,
    run_id: i64,
    name: &str,
    state: &str,
    sandbox_id: Option<&str>,
    session_id: Option<&str>,
    error: Option<&str>,
    started: bool,
    ended: bool,
) -> Result<(), String> {
    let now = now_iso();
    c.execute(
        "UPDATE run_stages SET state = ?3,
           sandbox_id = COALESCE(?4, sandbox_id),
           session_id = COALESCE(?5, session_id),
           error = COALESCE(?6, error),
           started_at = CASE WHEN ?7 THEN COALESCE(started_at, ?8) ELSE started_at END,
           ended_at = CASE WHEN ?8 IS NOT NULL AND ?9 THEN ?8 ELSE ended_at END,
           updated_at = ?8
         WHERE run_id = ?1 AND name = ?2",
        params![run_id, name, state, sandbox_id, session_id, error, started, now, ended],
    )
    .map(|_| ())
    .map_err(|e| e.to_string())
}

pub fn stage_rows(c: &Connection, run_id: i64) -> Vec<Value> {
    c.prepare(
        "SELECT name, position, group_name, state, sandbox_id, session_id, artifacts, error, created_at, started_at, ended_at
         FROM run_stages WHERE run_id = ?1 ORDER BY position ASC, id ASC",
    )
    .unwrap()
    .query_map([run_id], |row| {
        Ok(json!({
            "name": row.get::<_, String>(0)?,
            "position": row.get::<_, i64>(1)?,
            "group": row.get::<_, Option<String>>(2)?,
            "state": row.get::<_, String>(3)?,
            "sandboxId": row.get::<_, Option<String>>(4)?,
            "sessionId": row.get::<_, Option<String>>(5)?,
            "artifacts": crate::db::parse_json(&row.get::<_, String>(6)?),
            "error": row.get::<_, Option<String>>(7)?,
            "createdAt": row.get::<_, String>(8)?,
            "startedAt": row.get::<_, Option<String>>(9)?,
            "endedAt": row.get::<_, Option<String>>(10)?,
        }))
    })
    .unwrap()
    .flatten()
    .collect()
}

pub fn set_stage_artifacts(c: &Connection, run_id: i64, name: &str, artifacts: &Value) {
    let _ = c.execute(
        "UPDATE run_stages SET artifacts = ?3 WHERE run_id = ?1 AND name = ?2",
        params![run_id, name, artifacts.to_string()],
    );
}

pub fn journal(
    c: &Connection,
    run_id: i64,
    stage: Option<&str>,
    kind: &str,
    level: &str,
    message: &str,
    data: &Value,
) {
    let now = now_iso();
    let _ = c.execute(
        "INSERT INTO journal_entries (run_id, stage_name, kind, level, message, data, created_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
        params![run_id, stage, kind, level, message, data.to_string(), now],
    );
}

pub fn journal_tail(c: &Connection, run_id: i64, limit: i64) -> Vec<Value> {
    c.prepare(
        "SELECT id, stage_name, kind, level, message, data, created_at FROM journal_entries
         WHERE run_id = ?1 ORDER BY id DESC LIMIT ?2",
    )
    .unwrap()
    .query_map(params![run_id, limit], |row| {
        Ok(json!({
            "id": row.get::<_, i64>(0)?,
            "stage": row.get::<_, Option<String>>(1)?,
            "kind": row.get::<_, String>(2)?,
            "level": row.get::<_, String>(3)?,
            "message": row.get::<_, String>(4)?,
            "data": crate::db::parse_json(&row.get::<_, String>(5)?),
            "createdAt": row.get::<_, String>(6)?,
        }))
    })
    .unwrap()
    .flatten()
    .collect::<Vec<_>>()
    .into_iter()
    .rev()
    .collect()
}

pub fn pending_question(c: &Connection, run_id: i64) -> Option<Value> {
    let rows = journal_tail(c, run_id, 400);
    let mut asked: Option<Value> = None;
    for entry in rows {
        if entry.get("kind").and_then(Value::as_str) != Some("qa") {
            continue;
        }
        let data = entry.get("data").cloned().unwrap_or(Value::Null);
        if data.get("answer").is_some() {
            asked = None;
        } else {
            asked = Some(data);
        }
    }
    asked
}

pub fn list_triggers(c: &Connection, job_name: Option<&str>, limit: i64) -> Vec<Value> {
    let rows: Vec<Value> = match job_name {
        Some(job) => c
            .prepare(
                "SELECT q.id, COALESCE(j.name, ''), q.source, q.dedupe_key, q.payload, q.created_at
                 FROM run_queue_items q LEFT JOIN jobs j ON j.id = q.job_id
                 WHERE q.dedupe_key IS NOT NULL AND (j.name = ?1 OR q.factory_id = ?1) ORDER BY q.id DESC LIMIT ?2",
            )
            .unwrap()
            .query_map(params![job, limit], trigger_row)
            .unwrap()
            .flatten()
            .collect(),
        None => c
            .prepare(
                "SELECT q.id, COALESCE(j.name, q.factory_id, ''), q.source, q.dedupe_key, q.payload, q.created_at
                 FROM run_queue_items q LEFT JOIN jobs j ON j.id = q.job_id
                 WHERE q.dedupe_key IS NOT NULL ORDER BY q.id DESC LIMIT ?1",
            )
            .unwrap()
            .query_map(params![limit], trigger_row)
            .unwrap()
            .flatten()
            .collect(),
    };
    rows
}

fn trigger_row(row: &rusqlite::Row) -> rusqlite::Result<Value> {
    Ok(json!({
        "id": row.get::<_, i64>(0)?,
        "jobName": row.get::<_, String>(1)?,
        "source": row.get::<_, String>(2)?,
        "dedupeKey": row.get::<_, Option<String>>(3)?,
        "payload": crate::db::parse_json(&row.get::<_, String>(4)?),
        "createdAt": row.get::<_, String>(5)?,
    }))
}

pub fn active_run_states() -> &'static [&'static str] {
    &["queued", "running", "blocked", "posting", "stopping"]
}

pub fn list_runs_scoped(
    c: &Connection,
    job_name: Option<&str>,
    state: &str,
    limit: i64,
    team: &str,
    activity: &str,
) -> Vec<Value> {
    let mut out: Vec<Value> = Vec::new();
    match (job_name, state) {
        (Some(job), "all") => {
            if let Ok(mut st) = c.prepare(&format!(
                "SELECT {RUN_COLS} FROM runs WHERE name = ?1 AND job_id IN (SELECT id FROM jobs WHERE team = ?2 AND activity = ?3) ORDER BY id DESC LIMIT ?4"
            )) {
                if let Ok(rows) = st.query_map(params![job, team, activity, limit], run_row) {
                    out.extend(rows.flatten());
                }
            }
        }
        (Some(job), s) => {
            if let Ok(mut st) = c.prepare(&format!(
                "SELECT {RUN_COLS} FROM runs WHERE name = ?1 AND state = ?2 AND job_id IN (SELECT id FROM jobs WHERE team = ?3 AND activity = ?4) ORDER BY id DESC LIMIT ?5"
            )) {
                if let Ok(rows) = st.query_map(params![job, s, team, activity, limit], run_row) {
                    out.extend(rows.flatten());
                }
            }
        }
        (None, "all") => {
            if let Ok(mut st) = c.prepare(&format!(
                "SELECT {RUN_COLS} FROM runs WHERE job_id IN (SELECT id FROM jobs WHERE team = ?1 AND activity = ?2) ORDER BY id DESC LIMIT ?3"
            )) {
                if let Ok(rows) = st.query_map(params![team, activity, limit], run_row) {
                    out.extend(rows.flatten());
                }
            }
        }
        (None, s) => {
            if let Ok(mut st) = c.prepare(&format!(
                "SELECT {RUN_COLS} FROM runs WHERE state = ?1 AND job_id IN (SELECT id FROM jobs WHERE team = ?2 AND activity = ?3) ORDER BY id DESC LIMIT ?4"
            )) {
                if let Ok(rows) = st.query_map(params![s, team, activity, limit], run_row) {
                    out.extend(rows.flatten());
                }
            }
        }
    }
    out
}
