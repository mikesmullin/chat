use std::path::Path;
use std::time::Instant;

use rusqlite::Connection;
use serde_json::{json, Value};

use crate::err::ApiError;

pub const DEFAULT_CONFIGS: [&str; 2] = ["local:qwen4-35b-a3b-strata", "local:bonsai-2.5"];

fn configs_of(doc: &Value) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    if let Some(arr) = doc.get("configs").and_then(Value::as_array) {
        for c in arr {
            if let Some(s) = c.as_str().map(str::trim).filter(|s| !s.is_empty()) {
                out.push(s.to_string());
            } else if let Some(m) = c.get("model").and_then(Value::as_str).map(str::trim) {
                if !m.is_empty() {
                    out.push(m.to_string());
                }
            }
        }
    }
    if out.is_empty() {
        out = DEFAULT_CONFIGS.iter().map(|s| s.to_string()).collect();
    }
    out.dedup();
    out
}

fn slug_from(path: &str, kind: &str) -> Option<String> {
    let mut parts = path.split('/');
    if parts.next()? != "benchmarks" {
        return None;
    }
    let slug = parts.next()?.to_string();
    let rest = parts.collect::<Vec<_>>();
    match kind {
        "suite" if rest == ["suite.yaml"] => Some(slug),
        "task" if rest.len() == 2 && rest[0] == "tasks" => Some(slug),
        _ => None,
    }
}

pub fn sync(c: &Connection, factory_id: &str) -> Result<(), String> {
    let mut stmt = c
        .prepare("SELECT path, content FROM factory_files WHERE factory_id = ?1 AND path LIKE 'benchmarks/%'")
        .map_err(|e| e.to_string())?;
    let files: Vec<(String, String)> = stmt
        .query_map([factory_id], |r| {
            Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?))
        })
        .map_err(|e| e.to_string())?
        .flatten()
        .collect();
    for (path, text) in files {
        if let Some(slug) = slug_from(&path, "suite") {
            let doc = crate::jobs::yaml::parse(&text).unwrap_or(Value::Null);
            let name = doc
                .get("name")
                .and_then(Value::as_str)
                .unwrap_or(&slug)
                .to_string();
            let description = doc
                .get("description")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_string();
            let scope_mode = doc
                .get("scope_mode")
                .and_then(Value::as_str)
                .unwrap_or("task")
                .to_string();
            let scope_ref = doc
                .get("worker")
                .and_then(Value::as_str)
                .or_else(|| doc.get("agent").and_then(Value::as_str))
                .unwrap_or_default()
                .to_string();
            let correctness = doc
                .get("correctnessScorer")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_string();
            let now = crate::db::now_iso();
            c.execute(
                "INSERT INTO benchmark_suites (id, factory_id, slug, name, description, scope_mode,
                                               scope_ref, correctness_scorer, enabled, created_at, updated_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, 1, ?9, ?9)
                 ON CONFLICT (factory_id, slug) DO UPDATE SET
                   name = excluded.name, description = excluded.description,
                   scope_mode = excluded.scope_mode, scope_ref = excluded.scope_ref,
                   correctness_scorer = excluded.correctness_scorer,
                   updated_at = excluded.updated_at",
                rusqlite::params![
                    format!("bs-{factory_id}-{slug}"),
                    factory_id,
                    slug,
                    name,
                    description,
                    scope_mode,
                    scope_ref,
                    correctness,
                    now
                ],
            )
            .map_err(|e| e.to_string())?;
        }
        if let Some(suite) = slug_from(&path, "task") {
            let task_slug = path
                .rsplit('/')
                .next()
                .unwrap_or_default()
                .trim_end_matches(".yaml")
                .to_string();
            let doc = crate::jobs::yaml::parse(&text).unwrap_or(Value::Null);
            let suite_id = format!("bs-{factory_id}-{suite}");
            let title = doc
                .get("title")
                .and_then(Value::as_str)
                .unwrap_or(&task_slug)
                .to_string();
            let prompt = doc
                .get("prompt")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_string();
            let criteria = doc
                .get("successCriteria")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_string();
            let tags = doc
                .get("tags")
                .cloned()
                .unwrap_or_else(|| json!([]))
                .to_string();
            c.execute(
                "INSERT INTO benchmark_tasks (id, suite_id, slug, title, prompt, success_criteria, tags, created_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)
                 ON CONFLICT (suite_id, slug) DO UPDATE SET
                   title = excluded.title, prompt = excluded.prompt,
                   success_criteria = excluded.success_criteria, tags = excluded.tags",
                rusqlite::params![
                    format!("bt-{factory_id}-{suite}-{task_slug}"),
                    suite_id,
                    task_slug,
                    title,
                    prompt,
                    criteria,
                    tags,
                    crate::db::now_iso()
                ],
            )
            .map_err(|e| e.to_string())?;
        }
    }
    Ok(())
}

fn suite_row(r: &rusqlite::Row) -> rusqlite::Result<Value> {
    Ok(json!({
        "slug": r.get::<_, String>(0)?,
        "name": r.get::<_, String>(1)?,
        "description": r.get::<_, String>(2)?,
        "scopeMode": r.get::<_, String>(3)?,
        "scopeRef": r.get::<_, String>(4)?,
        "correctnessScorer": r.get::<_, String>(5)?,
        "id": r.get::<_, String>(6)?,
    }))
}

fn tasks_of(c: &Connection, suite_id: &str) -> Vec<Value> {
    let Ok(mut stmt) = c.prepare(
        "SELECT slug, title, prompt, success_criteria, tags FROM benchmark_tasks
         WHERE suite_id = ?1 ORDER BY slug",
    ) else {
        return Vec::new();
    };
    let Ok(iter) = stmt.query_map([suite_id], |r| {
        let tags: String = r.get::<_, String>(4)?;
        Ok(json!({
            "slug": r.get::<_, String>(0)?,
            "title": r.get::<_, String>(1)?,
            "prompt": r.get::<_, String>(2)?,
            "successCriteria": r.get::<_, String>(3)?,
            "tags": crate::db::parse_json(&tags),
        }))
    }) else {
        return Vec::new();
    };
    iter.flatten().collect()
}

fn results_of(c: &Connection, run_id: &str) -> Vec<Value> {
    let Ok(mut stmt) = c.prepare(
        "SELECT config, correctness, cost_usd, duration_ms, trials, passed
         FROM benchmark_results WHERE run_id = ?1 ORDER BY config",
    ) else {
        return Vec::new();
    };
    let Ok(iter) = stmt.query_map([run_id], |r| {
        Ok(json!({
            "config": r.get::<_, String>(0)?,
            "correctness": r.get::<_, f64>(1)?,
            "cost": r.get::<_, f64>(2)?,
            "durationMs": r.get::<_, i64>(3)?,
            "trials": r.get::<_, i64>(4)?,
            "passed": r.get::<_, i64>(5)?,
        }))
    }) else {
        return Vec::new();
    };
    iter.flatten().collect()
}

fn runs_of(c: &Connection, suite_id: &str) -> Vec<Value> {
    let Ok(mut stmt) = c.prepare(
        "SELECT id, state, configs, tasks_count, summary, started_at, finished_at
         FROM benchmark_runs WHERE suite_id = ?1 ORDER BY started_at DESC",
    ) else {
        return Vec::new();
    };
    let Ok(iter) = stmt.query_map([suite_id], |r| {
        let configs: String = r.get::<_, String>(2)?;
        Ok(json!({
            "id": r.get::<_, String>(0)?,
            "state": r.get::<_, String>(1)?,
            "configs": crate::db::parse_json(&configs),
            "tasks": r.get::<_, i64>(3)?,
            "summary": r.get::<_, String>(4)?,
            "startedAt": r.get::<_, String>(5)?,
            "finishedAt": r.get::<_, Option<String>>(6)?,
        }))
    }) else {
        return Vec::new();
    };
    let mut out: Vec<Value> = iter.flatten().collect();
    for run in out.iter_mut() {
        let id = run["id"].as_str().unwrap_or_default().to_string();
        let results = results_of(c, &id);
        if let Some(obj) = run.as_object_mut() {
            obj.insert("results".into(), Value::Array(results));
        }
    }
    out
}

pub fn list(root: &Path, team: &str, slug: &str) -> Result<Value, ApiError> {
    crate::db::with(root, |c| {
        let factory_id = super::store::factory_id(c, team, slug).ok_or_else(|| {
            ApiError::not_found("factory_not_found", format!("factory '{slug}' not found"))
        })?;
        let _ = sync(c, &factory_id);
        let mut stmt = c
            .prepare(
                "SELECT slug, name, description, scope_mode, scope_ref, correctness_scorer, id
                 FROM benchmark_suites s WHERE factory_id = ?1
                   AND EXISTS (SELECT 1 FROM factory_files f
                               WHERE f.factory_id = s.factory_id
                                 AND f.path = 'benchmarks/' || s.slug || '/suite.yaml')
                 ORDER BY name",
            )
            .map_err(|e| ApiError::new(500, "db", e.to_string()))?;
        let suites: Vec<Value> = stmt
            .query_map([&factory_id], suite_row)
            .map_err(|e| ApiError::new(500, "db", e.to_string()))?
            .flatten()
            .map(|mut s| {
                let id = s["id"].as_str().unwrap_or_default().to_string();
                let tasks = tasks_of(c, &id);
                let runs = runs_of(c, &id);
                if let Some(obj) = s.as_object_mut() {
                    obj.insert("tasks".into(), json!(tasks.len()));
                    obj.insert(
                        "lastRun".into(),
                        runs.first().cloned().unwrap_or(Value::Null),
                    );
                    obj.insert("runs".into(), json!(runs.len()));
                }
                s
            })
            .collect();
        Ok(json!({ "suites": suites, "count": suites.len() }))
    })?
}

pub fn detail(root: &Path, team: &str, slug: &str, suite: &str) -> Result<Value, ApiError> {
    crate::db::with(root, |c| {
        let factory_id = super::store::factory_id(c, team, slug).ok_or_else(|| {
            ApiError::not_found("factory_not_found", format!("factory '{slug}' not found"))
        })?;
        let _ = sync(c, &factory_id);
        let row = c
            .query_row(
                "SELECT slug, name, description, scope_mode, scope_ref, correctness_scorer, id
                 FROM benchmark_suites WHERE factory_id = ?1 AND slug = ?2",
                rusqlite::params![factory_id, suite],
                suite_row,
            )
            .map_err(|_| {
                ApiError::not_found("suite_not_found", format!("suite '{suite}' not found"))
            })?;
        let suite_id = row["id"].as_str().unwrap_or_default().to_string();
        let tasks = tasks_of(c, &suite_id);
        let runs = runs_of(c, &suite_id);
        Ok(json!({
            "suite": row,
            "tasks": tasks,
            "runs": runs,
            "configs": DEFAULT_CONFIGS,
        }))
    })?
}

fn new_run_id() -> String {
    format!(
        "br-{:x}-{:x}",
        chrono::Utc::now().timestamp_millis(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.subsec_nanos())
            .unwrap_or(0)
    )
}

pub fn start(root: &Path, team: &str, slug: &str, suite: &str) -> Result<Value, ApiError> {
    let (factory_id, suite_id, configs, tasks, _worker) = crate::db::with(root, |c| -> Result<(String, String, Vec<String>, Vec<Value>, String), ApiError> {
        let factory_id = super::store::factory_id(c, team, slug).ok_or_else(|| {
            ApiError::not_found("factory_not_found", format!("factory '{slug}' not found"))
        })?;
        let _ = sync(c, &factory_id);
        let (suite_id, scope_mode) = c
            .query_row(
                "SELECT id, scope_mode FROM benchmark_suites WHERE factory_id = ?1 AND slug = ?2",
                rusqlite::params![factory_id, suite],
                |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)),
            )
            .map_err(|_| {
                ApiError::not_found("suite_not_found", format!("suite '{suite}' not found"))
            })?;
        let _ = scope_mode;
        let text: String = c
            .query_row(
                "SELECT content FROM factory_files WHERE factory_id = ?1 AND path = ?2",
                rusqlite::params![factory_id, format!("benchmarks/{suite}/suite.yaml")],
                |r| r.get(0),
            )
            .unwrap_or_default();
        let doc = crate::jobs::yaml::parse(&text).unwrap_or(Value::Null);
        let configs = configs_of(&doc);
        let worker = doc
            .get("worker")
            .and_then(Value::as_str)
            .or_else(|| doc.get("agent").and_then(Value::as_str))
            .unwrap_or_default()
            .to_string();
        let tasks = tasks_of(c, &suite_id);
        Ok((factory_id, suite_id, configs, tasks, worker))
    })??;
    if tasks.is_empty() {
        return Err(ApiError::validation(
            "this suite has no tasks — add benchmarks/<slug>/tasks/*.yaml to the definition",
        ));
    }
    let configs = if configs.is_empty() {
        DEFAULT_CONFIGS.iter().map(|s| s.to_string()).collect::<Vec<String>>()
    } else {
        configs
    };
    let id = new_run_id();
    crate::db::with(root, |c| {
        c.execute(
            "INSERT INTO benchmark_runs (id, suite_id, factory_id, state, configs, tasks_count, summary, started_at)
             VALUES (?1, ?2, ?3, 'running', ?4, ?5, '', ?6)",
            rusqlite::params![
                id,
                suite_id,
                factory_id,
                json!(configs).to_string(),
                tasks.len() as i64,
                crate::db::now_iso()
            ],
        )
        .map_err(|e| e.to_string())
    })
    .map_err(|e| ApiError::new(500, "db", e))?
    .map_err(|e| ApiError::new(500, "db", e))?;

    let root_owned = root.to_path_buf();
    let run_id = id.clone();
    let suite_owned = suite.to_string();
    let tasks_len = tasks.len();
    let configs_for_thread = configs.clone();
    let expected = configs.len();
    let task_count = tasks.len();
    std::thread::spawn(move || {
        let factory_id = crate::db::with(&root_owned, |c| {
            c.query_row("SELECT factory_id FROM benchmark_runs WHERE id = ?1", [&run_id], |r| {
                r.get::<_, String>(0)
            })
            .ok()
        })
        .unwrap_or(None)
        .unwrap_or_default();
        let _ = factory_id;
        let mut summary: Vec<String> = Vec::new();
        for config in configs_for_thread {
            if let Some(line) = run_config(
                &root_owned,
                &run_id,
                &suite_id,
                &suite_owned,
                &config,
                &tasks,
            ) {
                summary.push(line);
            }
        }
        let state = if summary.len() >= expected {
            "success"
        } else {
            "failure"
        };
        let _ = crate::db::with(&root_owned, |c| {
            c.execute(
                "UPDATE benchmark_runs SET state = ?2, summary = ?3, finished_at = ?4 WHERE id = ?1",
                rusqlite::params![run_id, state, summary.join(" · "), crate::db::now_iso()],
            )
            .map_err(|e: rusqlite::Error| e.to_string())
        });
        let _ = tasks_len;
    });

    Ok(json!({
        "run": id,
        "configs": configs,
        "tasks": task_count,
        "suite": suite,
    }))
}

fn judge(task: &Value, output: &str, flight: &str) -> f64 {
    let question = json!({
        "state": format!(
            "Task: {}\n\nSuccess criteria: {}\n\nWorker output:\n{}",
            task["prompt"].as_str().unwrap_or_default(),
            task["successCriteria"].as_str().unwrap_or_default(),
            output
        ),
        "questions": {
            "correct": {
                "type": "score",
                "instructions": "Does the output satisfy the success criteria?",
                "criteria": ["wrong", "mostly wrong", "partial", "mostly right", "right"],
            },
            "met": {
                "type": "noul",
                "instructions": "Would a reviewer accept this as having met the stated criteria?",
            },
        },
    });
    let model = crate::aigw::scorer_model();
    match crate::aigw::systemone(&model, flight, &format!("{flight}-turn"), &question) {
        Ok(v) => {
            let level = v
                .pointer("/answers/correct/score")
                .and_then(Value::as_f64)
                .unwrap_or(0.0);
            let noul = v
                .pointer("/answers/met/noul")
                .and_then(Value::as_f64)
                .unwrap_or(0.0);
            let span = 4.0;
            ((level / span) * 0.75 + noul * 0.25).clamp(0.0, 1.0)
        }
        Err(e) => {
            eprintln!("benchmark judge: {e}");
            0.0
        }
    }
}

fn run_config(
    root: &Path,
    run_id: &str,
    _suite_id: &str,
    suite: &str,
    config: &str,
    tasks: &[Value],
) -> Option<String> {
    let started = Instant::now();
    let price = crate::aigw::price_of(config);
    let mut outputs: Vec<(Value, String)> = Vec::new();
    let mut spend = 0.0;
    for (i, task) in tasks.iter().enumerate() {
        let flight = format!("bench-{run_id}-{i}");
        match crate::aigw::completion(
            config,
            &flight,
            &format!("{flight}-t"),
            task["prompt"].as_str().unwrap_or_default(),
            600,
        ) {
            Ok(v) => {
                let text = v
                    .pointer("/choices/0/message/content")
                    .and_then(Value::as_str)
                    .unwrap_or_default()
                    .to_string();
                let usage = v.get("usage").cloned().unwrap_or(Value::Null);
                let input = usage.get("prompt_tokens").and_then(Value::as_u64).unwrap_or(0);
                let output = usage
                    .get("completion_tokens")
                    .and_then(Value::as_u64)
                    .unwrap_or(0);
                let cached = usage
                    .get("prompt_tokens_details")
                    .and_then(|d| d.get("cached_tokens"))
                    .and_then(Value::as_u64)
                    .unwrap_or(0);
                spend += price.cost(input, output, cached);
                outputs.push((task.clone(), text));
            }
            Err(e) => {
                eprintln!("benchmark {suite}/{config}: task {} failed: {e}", task["slug"]);
                outputs.push((task.clone(), String::new()));
            }
        }
    }

    let mut total = 0.0;
    let mut passed = 0;
    for (task, text) in &outputs {
        let flight = format!("bench-{run_id}-{}", config);
        let score = judge(task, text, &flight);
        if score >= 0.6 {
            passed += 1;
        }
        total += score;
    }
    let n = outputs.len().max(1) as f64;
    let correctness = total / n;
    let duration = started.elapsed().as_millis() as i64;
    let _ = crate::db::with(root, |c| {
        c.execute(
            "INSERT INTO benchmark_results (run_id, config, correctness, cost_usd, duration_ms, trials, passed)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            rusqlite::params![
                run_id,
                config,
                correctness,
                spend,
                duration,
                outputs.len() as i64,
                passed as i64
            ],
        )
        .map_err(|e| e.to_string())
    });
    Some(format!(
        "{} {:.2} ({}/{})",
        config.rsplit(':').next().unwrap_or(config),
        correctness,
        passed,
        outputs.len()
    ))
}
