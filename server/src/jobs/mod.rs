pub mod agentfile;
pub mod drivers;
pub mod git;
pub mod graph;
pub mod jobfile;
pub mod orchestrator;
pub mod queue;
pub mod registry;
pub mod sbox;
pub mod scheduler;
pub mod store;
pub mod worktree;
pub mod yaml;

use std::path::Path;

use serde_json::{json, Value};

pub fn mod_label(run: &Value) -> String {
    let job_name = run.get("jobName").and_then(Value::as_str).unwrap_or_default();
    let number = run.get("number").and_then(Value::as_i64).unwrap_or(0);
    let root = crate::api::project_root();
    let basedir = crate::db::with(&root, |c| {
        store::job_by_name(c, job_name)
            .and_then(|j| j.get("basedir").and_then(Value::as_str).map(str::to_string))
            .unwrap_or_default()
    })
    .unwrap_or_default();
    if basedir.is_empty() {
        format!("{job_name}#{number}")
    } else {
        format!("{basedir}:{job_name}#{number}")
    }
}

fn job_dir(root: &Path, run: &Value) -> String {
    let job_name = run.get("jobName").and_then(Value::as_str).unwrap_or_default();
    crate::db::with(root, |c| {
        store::job_by_name(c, job_name)
            .and_then(|j| {
                j.get("sourcePath")
                    .and_then(Value::as_str)
                    .map(|p| {
                        std::path::Path::new(p)
                            .parent()
                            .map(|d| d.to_string_lossy().to_string())
                            .unwrap_or_default()
                    })
            })
            .unwrap_or_default()
    })
    .unwrap_or_default()
}

pub fn project_for(root: &Path, run: &Value) -> String {
    let dir = job_dir(root, run);
    let repo_path = run
        .get("env")
        .and_then(|e| e.get("REPO_PATH"))
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_string();
    let projects = crate::db::with(root, |c| {
        c.prepare("SELECT name, settings FROM projects ORDER BY name")
            .unwrap()
            .query_map([], |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    crate::db::parse_json(&row.get::<_, String>(1)?),
                ))
            })
            .unwrap()
            .flatten()
            .collect::<Vec<(String, Value)>>()
    })
    .unwrap_or_default();
    for (name, settings) in &projects {
        let root_path = settings
            .get("workspaceRoot")
            .and_then(Value::as_str)
            .unwrap_or_default();
        if root_path.is_empty() {
            continue;
        }
        let matches = (!dir.is_empty() && (dir == *root_path || dir.starts_with(&format!("{root_path}/"))))
            || (!repo_path.is_empty()
                && (repo_path == *root_path || repo_path.starts_with(&format!("{root_path}/"))));
        if matches {
            return name.clone();
        }
    }
    let _ = repo_path;
    let basedir = mod_label(run)
        .split(':')
        .next()
        .unwrap_or_default()
        .to_string();
    if basedir.is_empty() {
        String::new()
    } else {
        format!("jobfiles/{basedir}")
    }
}

pub fn with_label(mut run: Value) -> Value {
    let label = mod_label(&run);
    if let Some(obj) = run.as_object_mut() {
        obj.insert("label".into(), json!(label));
    }
    run
}

