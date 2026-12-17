use std::path::Path;

use serde_json::{json, Value};

use super::store;
use crate::err::ApiError;

pub fn now_ms() -> i64 {
    chrono::Utc::now().timestamp_millis()
}

pub fn next_after(cron: &str, from_ms: i64) -> Option<i64> {
    use cron::Schedule;
    use std::str::FromStr;
    let normalized = if cron.split_whitespace().count() == 5 {
        format!("0 {cron}")
    } else {
        cron.to_string()
    };
    let schedule = Schedule::from_str(&normalized).ok()?;
    let from = chrono::DateTime::from_timestamp_millis(from_ms)?;
    let from = from.with_timezone(&chrono::Local);
    schedule.after(&from).next().map(|t| t.timestamp_millis())
}

fn jobs_dir(root: &Path, team: &str, activity: &str) -> std::path::PathBuf {
    crate::paths::data_dir(root).join("teams").join(team).join(activity).join("jobs")
}

fn default_scope(root: &Path) -> (String, String) {
    let teams = crate::teams::list(root).ok();
    teams
        .and_then(|v| v.get("teams").and_then(Value::as_array).and_then(|a| a.first()).cloned())
        .and_then(|t| {
            let team = t.get("slug").and_then(Value::as_str).unwrap_or("home").to_string();
            let activity = t
                .get("activities")
                .and_then(Value::as_array)
                .and_then(|a| a.first())
                .and_then(|a| a.get("slug").and_then(Value::as_str))
                .unwrap_or("random")
                .to_string();
            Some((team, activity))
        })
        .unwrap_or_else(|| ("home".to_string(), "random".to_string()))
}

fn basedir_for(root: &Path, jobfile_path: &str) -> String {
    let p = Path::new(jobfile_path);
    let parent = p.parent().map(|d| d.to_string_lossy().to_string()).unwrap_or_default();
    let repos = crate::db::with(root, |c| super::super::vcs::store::list_repos(c)).unwrap_or_default();
    for repo in &repos {
        let repo_path = repo.get("path").and_then(Value::as_str).unwrap_or_default();
        if !repo_path.is_empty() && (parent == repo_path || parent.starts_with(&format!("{repo_path}/"))) {
            return repo.get("name").and_then(Value::as_str).unwrap_or_default().to_string();
        }
    }
    Path::new(&parent)
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .filter(|n| !n.is_empty())
        .unwrap_or_else(|| "jobs".to_string())
}

fn store_job(
    root: &Path,
    loaded: super::jobfile::LoadedJobfile,
    path: &str,
    team: &str,
    activity: &str,
) -> Result<Value, ApiError> {
    let name = loaded
        .definition
        .get("name")
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_string();
    let team = loaded
        .definition
        .get("team")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or(team);
    let activity = loaded
        .definition
        .get("activity")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or(activity);
    let description = loaded
        .definition
        .get("description")
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_string();
    let env = loaded.definition.get("env").cloned().unwrap_or(json!({})).to_string();
    let definition = loaded.definition.to_string();
    let sha = loaded.sha256.clone();
    let basedir = basedir_for(root, path);
    let path_owned = path.to_string();
    let (team, activity) = (team.to_string(), activity.to_string());
    crate::db::with(root, |c| {
        if let Some(job) = store::job_by_name(c, &name) {
            let id = job.get("id").and_then(Value::as_i64).unwrap_or(0);
            store::update_job(
                c,
                id,
                &team,
                &activity,
                &name,
                &description,
                &basedir,
                &env,
                &definition,
                &path_owned,
                &sha,
            )?;
            Ok(json!({ "job": store::job_by_id(c, id) }))
        } else {
            let id = store::insert_job(
                c,
                &team,
                &activity,
                &name,
                &description,
                &basedir,
                &env,
                &definition,
                &path_owned,
                &sha,
            )?;
            store::set_job_flags(c, id, true, 0)?;
            Ok(json!({ "job": store::job_by_id(c, id) }))
        }
    })?
}

fn upsert_loaded(root: &Path, path: &str, team: &str, activity: &str) -> Result<Value, ApiError> {
    let loaded = super::jobfile::load_jobfile_path(path)?;
    store_job(root, loaded, path, team, activity)
}

pub fn register(root: &Path, body: &Value, q_team: &str, q_activity: &str) -> Result<Value, ApiError> {
    let (scope_team, scope_activity) = crate::scope::from_body(body);
    let (mut team, mut activity) = default_scope(root);
    if crate::scope::is_set(&scope_team, &scope_activity) {
        team = scope_team;
        activity = scope_activity;
    } else if crate::scope::is_set(q_team, q_activity) {
        team = q_team.to_string();
        activity = q_activity.to_string();
    }
    let path = body.get("path").and_then(Value::as_str).unwrap_or_default().trim().to_string();
    if !path.is_empty() {
        if let Some((pt, pa)) = scope_from_path(root, &path) {
            return upsert_loaded(root, &path, &pt, &pa);
        }
        return upsert_loaded(root, &path, &team, &activity);
    }
    let text = body
        .get("text")
        .and_then(Value::as_str)
        .ok_or_else(|| ApiError::validation("a job needs a 'path' to a Jobfile on disk"))?;
    let loaded = super::jobfile::load_jobfile_text(text, None, None)?;
    let name = loaded.definition.get("name").and_then(Value::as_str).unwrap_or_default().to_string();
    let dir = jobs_dir(root, &team, &activity);
    std::fs::create_dir_all(&dir).map_err(|e| ApiError::internal(e.to_string()))?;
    let path = dir.join(format!("{name}.yaml"));
    std::fs::write(&path, text).map_err(|e| ApiError::internal(e.to_string()))?;
    upsert_loaded(root, &path.to_string_lossy(), &team, &activity)
}

fn scope_from_path(root: &Path, path: &str) -> Option<(String, String)> {
    let base = crate::paths::data_dir(root).join("teams");
    let rel = Path::new(path).strip_prefix(&base).ok()?;
    let mut parts = rel.components();
    let team = parts.next()?.as_os_str().to_string_lossy().to_string();
    let activity = parts.next()?.as_os_str().to_string_lossy().to_string();
    let jobs = parts.next()?.as_os_str().to_string_lossy().to_string();
    if jobs != "jobs" || team.is_empty() || activity.is_empty() {
        return None;
    }
    Some((team, activity))
}

pub fn sync_from_disk(root: &Path) -> Result<(), ApiError> {
    let pairs = crate::teams::scope_pairs(root);
    for r in crate::resources::kind(root, "Job") {
        let scope = r.scope().filter(|p| pairs.contains(p));
        let (team, activity) = match scope {
            Some(p) => p,
            None => default_scope(root),
        };
        let path = r.path.to_string_lossy().to_string();
        let text = crate::resources::doc_yaml(&r.doc);
        let parent = r.path.parent().map(|p| p.to_string_lossy().to_string());
        match super::jobfile::load_jobfile_text(&text, parent.as_deref(), Some(&path)) {
            Ok(loaded) => {
                if let Err(e) = store_job(root, loaded, &path, &team, &activity) {
                    eprintln!("jobs: skipping {path}: {}", e.message);
                }
            }
            Err(e) => eprintln!("jobs: skipping {path}: {}", e.message),
        }
    }
    Ok(())
}

pub fn list(root: &Path) -> Result<Value, ApiError> {
    list_scoped(root, "", "")
}

pub fn list_scoped(root: &Path, team: &str, activity: &str) -> Result<Value, ApiError> {
    crate::db::with(root, |c| {
        let mut jobs = if crate::scope::is_set(team, activity) {
            store::list_jobs_scoped(c, team, activity)
        } else {
            store::list_jobs(c)
        };
        for job in &mut jobs {
            let id = job.get("id").and_then(Value::as_i64).unwrap_or(0);
            let (enabled, _next, _last) = store::job_flags(c, id);
            let basedir = job.get("basedir").and_then(Value::as_str).unwrap_or_default();
            let job_name = job.get("name").and_then(Value::as_str).unwrap_or_default();
            let display = if basedir.is_empty() || basedir == "jobs" {
                job_name.to_string()
            } else {
                format!("{basedir}:{job_name}")
            };
            if let Some(obj) = job.as_object_mut() {
                obj.insert("enabled".into(), json!(enabled));
                obj.insert("display".into(), json!(display));
            }
        }
        Ok(json!({ "jobs": jobs, "count": jobs.len(), "total": jobs.len() }))
    })?
}

pub fn get(root: &Path, name: &str) -> Result<Value, ApiError> {
    crate::db::with(root, |c| {
        let job = store::job_by_name(c, name)
            .ok_or_else(|| ApiError::not_found("job_not_found", format!("job '{name}' not found")))?;
        let mut out = job;
        let id = out.get("id").and_then(Value::as_i64).unwrap_or(0);
        let (enabled, _next, _last) = store::job_flags(c, id);
        if let Some(obj) = out.as_object_mut() {
            obj.insert("enabled".into(), json!(enabled));
        }
        Ok(json!({ "job": out }))
    })?
}

pub fn remove(root: &Path, name: &str) -> Result<Value, ApiError> {
    crate::db::with(root, |c| {
        let job = store::job_by_name(c, name)
            .ok_or_else(|| ApiError::not_found("job_not_found", format!("job '{name}' not found")))?;
        let id = job.get("id").and_then(Value::as_i64).unwrap_or(0);
        let busy: i64 = c
            .query_row(
                "SELECT COUNT(*) FROM runs WHERE job_id = ?1 AND state IN ('queued','running','blocked','posting','stopping')",
                [id],
                |r| r.get(0),
            )
            .unwrap_or(0);
        if busy > 0 {
            return Err(ApiError::conflict(
                "job_busy",
                format!("job '{name}' has {busy} unfinished run(s)"),
            ));
        }
        store::delete_job(c, id)?;
        Ok(json!({ "deleted": name }))
    })?
}

pub fn set_enabled(root: &Path, name: &str, enabled: bool) -> Result<Value, ApiError> {
    crate::db::with(root, |c| {
        let job = store::job_by_name(c, name)
            .ok_or_else(|| ApiError::not_found("job_not_found", format!("job '{name}' not found")))?;
        let id = job.get("id").and_then(Value::as_i64).unwrap_or(0);
        store::set_job_flags(c, id, enabled, 0)?;
        Ok(json!({ "job": store::job_by_id(c, id) }))
    })?
}
