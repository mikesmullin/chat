use std::path::Path;
use std::time::{Duration, Instant};

use rusqlite::Connection;
use serde_json::{json, Value};

use crate::err::ApiError;

// ---------------------------------------------------------------------------
// Definition parsing: `benchmarks/<slug>.yaml` (kind: Benchmark) and
// `exercises/<slug>.yaml` (kind: Exercise).
// ---------------------------------------------------------------------------

#[derive(Clone, Debug)]
pub struct WorkerSpec {
    pub worker: String,
    pub model: String,
}

#[derive(Clone, Debug)]
pub struct Config {
    pub name: String,
    pub workers: Vec<WorkerSpec>,
}

#[derive(Clone, Debug)]
pub struct Exercise {
    pub slug: String,
    pub name: String,
    pub prompt: String,
    pub provenance: String,
}

#[derive(Clone, Debug)]
pub struct Benchmark {
    pub slug: String,
    pub name: String,
    pub description: String,
    pub scope_mode: String,
    pub scope_ref: String,
    pub blueprint_worker: String,
    pub configs: Vec<Config>,
    pub exercises: Vec<String>,
    pub judges: Vec<String>,
    pub trials: i64,
}

fn tree_of(c: &Connection, factory_id: &str) -> Option<super::defs::Tree> {
    let f = super::store::factory_by_id(c, factory_id)?;
    let dir = std::path::PathBuf::from(f["sourcePath"].as_str().unwrap_or_default());
    dir.join("factory.yaml").is_file().then(|| super::defs::committed(&dir))
}

fn parse_yaml_or_frontmatter(text: &str) -> Value {
    let t = text.trim_start();
    if t.starts_with("---") {
        let (doc, _) = super::defs::split_frontmatter(text);
        doc
    } else {
        crate::jobs::yaml::parse(text).unwrap_or(Value::Null)
    }
}

fn meta_str<'a>(doc: &'a Value, key: &str) -> &'a str {
    doc.get("metadata")
        .and_then(|m| m.get(key))
        .and_then(Value::as_str)
        .unwrap_or("")
}

fn str_list(v: Option<&Value>) -> Vec<String> {
    v.and_then(Value::as_array)
        .map(|a| {
            a.iter()
                .filter_map(Value::as_str)
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
                .collect()
        })
        .unwrap_or_default()
}

pub fn exercises_of(tree: &super::defs::Tree) -> Vec<Exercise> {
    let mut out: Vec<Exercise> = Vec::new();
    for (path, text) in tree.files.iter() {
        let (kind, slug) = super::grammar::classify(path);
        if kind != "exercise" {
            continue;
        }
        let doc = crate::jobs::yaml::parse(text).unwrap_or(Value::Null);
        let name = meta_str(&doc, "name").trim();
        let prompt = doc
            .pointer("/spec/prompt")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string();
        let provenance = meta_str(&doc, "provenance").trim().to_string();
        out.push(Exercise {
            slug: slug.clone(),
            name: if name.is_empty() { slug } else { name.to_string() },
            prompt,
            provenance,
        });
    }
    out.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
    out
}

fn configs_of(doc: &Value) -> Vec<Config> {
    let mut out: Vec<Config> = Vec::new();
    if let Some(list) = doc.pointer("/spec/benchmarks").and_then(Value::as_array) {
        for (i, c) in list.iter().enumerate() {
            let name = c
                .get("name")
                .and_then(Value::as_str)
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(str::to_string)
                .unwrap_or_else(|| format!("Config {}", i + 1));
            let mut workers: Vec<WorkerSpec> = Vec::new();
            if let Some(ws) = c.get("workers").and_then(Value::as_array) {
                for w in ws {
                    let worker = w
                        .get("worker")
                        .or_else(|| w.get("agent"))
                        .and_then(Value::as_str)
                        .map(str::trim)
                        .filter(|s| !s.is_empty());
                    if let Some(worker) = worker {
                        let model = w
                            .get("model")
                            .and_then(Value::as_str)
                            .map(str::trim)
                            .unwrap_or("")
                            .to_string();
                        workers.push(WorkerSpec { worker: worker.to_string(), model });
                    }
                }
            }
            if workers.is_empty() {
                if let Some(worker) = c
                    .get("worker")
                    .or_else(|| c.get("agent"))
                    .and_then(Value::as_str)
                    .map(str::trim)
                    .filter(|s| !s.is_empty())
                {
                    let model = c
                        .get("model")
                        .and_then(Value::as_str)
                        .map(str::trim)
                        .unwrap_or("")
                        .to_string();
                    workers.push(WorkerSpec { worker: worker.to_string(), model });
                }
            }
            out.push(Config { name, workers });
        }
    }
    if out.is_empty() {
        if let Some(worker) = doc
            .pointer("/spec/blueprint/worker")
            .or_else(|| doc.pointer("/spec/blueprint/agent"))
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|s| !s.is_empty())
        {
            out.push(Config {
                name: "default".to_string(),
                workers: vec![WorkerSpec { worker: worker.to_string(), model: String::new() }],
            });
        }
    }
    out
}

pub fn benchmarks_of(tree: &super::defs::Tree) -> Vec<Benchmark> {
    let mut out: Vec<Benchmark> = Vec::new();
    for (path, text) in tree.files.iter() {
        let (kind, slug) = super::grammar::classify(path);
        if kind != "benchmark" {
            continue;
        }
        let doc = crate::jobs::yaml::parse(text).unwrap_or(Value::Null);
        let name = meta_str(&doc, "name").trim();
        let description = meta_str(&doc, "description").trim();
        let bp = doc.pointer("/spec/blueprint").cloned().unwrap_or(Value::Null);
        let worker = bp
            .get("worker")
            .or_else(|| bp.get("agent"))
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string();
        let stage = bp.get("stage").and_then(Value::as_str).unwrap_or("");
        let declared = bp
            .get("scopeMode")
            .or_else(|| bp.get("scope_mode"))
            .and_then(Value::as_str)
            .unwrap_or("");
        let (scope_mode, scope_ref) = if !stage.is_empty() {
            ("stage", stage.to_string())
        } else if !declared.is_empty() {
            ("scope_mode", declared.to_string())
        } else {
            ("worker", worker.clone())
        };
        out.push(Benchmark {
            slug: slug.clone(),
            name: if name.is_empty() { slug } else { name.to_string() },
            description: description.to_string(),
            scope_mode: scope_mode.to_string(),
            scope_ref,
            blueprint_worker: worker,
            configs: configs_of(&doc),
            exercises: str_list(doc.pointer("/spec/exercises")),
            judges: str_list(doc.pointer("/spec/judges")),
            trials: doc
                .pointer("/spec/trials")
                .and_then(|v| v.as_i64().or_else(|| v.as_f64().map(|f| f as i64)))
                .unwrap_or(1)
                .max(1),
        });
    }
    out.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
    out
}

fn workers_of(tree: &super::defs::Tree) -> Vec<Value> {
    let mut out: Vec<Value> = Vec::new();
    for (path, text) in tree.files.iter() {
        let (kind, slug) = super::grammar::classify(path);
        if kind != "worker" && kind != "agent" {
            continue;
        }
        let doc = parse_yaml_or_frontmatter(text);
        let name = meta_str(&doc, "name").trim();
        let name = if name.is_empty() {
            doc.get("name").and_then(Value::as_str).map(str::trim).unwrap_or("")
        } else { name };
        let name = if name.is_empty() { slug } else { name.to_string() };
        let model = doc
            .pointer("/spec/model")
            .or_else(|| doc.get("model"))
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string();
        out.push(json!({ "name": name, "model": model, "kind": kind }));
    }
    out.sort_by(|a, b| a["name"].as_str().cmp(&b["name"].as_str()));
    out
}

fn benchmark_json(b: &Benchmark) -> Value {
    json!({
        "slug": b.slug,
        "name": b.name,
        "description": b.description,
        "scopeMode": b.scope_mode,
        "scopeRef": b.scope_ref,
        "worker": b.blueprint_worker,
        "configs": b.configs.iter().map(|c| json!({
            "name": c.name,
            "workers": c.workers.iter().map(|w| json!({"worker": w.worker, "model": w.model})).collect::<Vec<_>>(),
        })).collect::<Vec<_>>(),
        "exercises": b.exercises,
        "judges": b.judges,
        "trials": b.trials,
    })
}

fn exercise_json(e: &Exercise) -> Value {
    json!({ "slug": e.slug, "name": e.name, "prompt": e.prompt, "provenance": e.provenance })
}

// ---------------------------------------------------------------------------
// Results
// ---------------------------------------------------------------------------

fn parse_scores(raw: &str) -> Value {
    crate::db::parse_json(raw)
}

fn mean_of_scores(scores: &Value) -> Option<f64> {
    let vals: Vec<f64> = scores
        .as_object()
        .map(|m| m.values().filter_map(Value::as_f64).collect())
        .unwrap_or_default();
    if vals.is_empty() {
        None
    } else {
        Some(vals.iter().sum::<f64>() / vals.len() as f64)
    }
}

fn trials_of(c: &Connection, run_id: &str) -> Vec<Value> {
    let Ok(mut stmt) = c.prepare(
        "SELECT id, config_name, worker, model, exercise, session_id, state, scores,
                cost_usd, duration_ms, input_tokens, cached_tokens, output_tokens, tool_calls, error
         FROM benchmark_trials WHERE run_id = ?1 ORDER BY id",
    ) else {
        return Vec::new();
    };
    let Ok(iter) = stmt.query_map([run_id], |r| {
        let scores = parse_scores(&r.get::<_, String>(7)?);
        let overall = mean_of_scores(&scores);
        Ok(json!({
            "id": r.get::<_, i64>(0)?,
            "configName": r.get::<_, String>(1)?,
            "worker": r.get::<_, String>(2)?,
            "model": r.get::<_, String>(3)?,
            "exercise": r.get::<_, String>(4)?,
            "sessionId": r.get::<_, String>(5)?,
            "state": r.get::<_, String>(6)?,
            "scores": scores,
            "overall": overall,
            "cost": r.get::<_, f64>(8)?,
            "durationMs": r.get::<_, i64>(9)?,
            "inputTokens": r.get::<_, i64>(10)?,
            "cachedTokens": r.get::<_, i64>(11)?,
            "outputTokens": r.get::<_, i64>(12)?,
            "toolCalls": r.get::<_, i64>(13)?,
            "error": r.get::<_, String>(14)?,
        }))
    }) else {
        return Vec::new();
    };
    iter.flatten().collect()
}

fn warnings_of(trials: &[Value], judges: &[String]) -> Vec<Value> {
    let mut configs: Vec<String> = Vec::new();
    for t in trials {
        let name = t["configName"].as_str().unwrap_or_default().to_string();
        if !configs.contains(&name) {
            configs.push(name);
        }
    }
    let mut out = Vec::new();
    for config in configs {
        let mine: Vec<&Value> = trials
            .iter()
            .filter(|t| t["configName"].as_str().unwrap_or_default() == config.as_str())
            .collect();
        let failed = mine.iter().filter(|t| t["state"].as_str() != Some("success")).count();
        let mut unscored: Vec<Value> = Vec::new();
        for j in judges {
            let missing = mine
                .iter()
                .filter(|t| t["scores"].get(j).and_then(Value::as_f64).is_none())
                .count();
            if missing > 0 {
                unscored.push(json!({ "judge": j, "count": missing }));
            }
        }
        if failed > 0 || !unscored.is_empty() {
            out.push(json!({
                "config": config,
                "trials": mine.len(),
                "failed": failed,
                "unscored": unscored,
            }));
        }
    }
    out
}

fn runs_of(c: &Connection, factory_id: &str, benchmark: &str, judges: &[String]) -> Vec<Value> {
    let Ok(mut stmt) = c.prepare(
        "SELECT id, state, configs, tasks_count, summary, started_at, finished_at
         FROM benchmark_runs WHERE factory_id = ?1 AND suite_slug = ?2 ORDER BY started_at DESC",
    ) else {
        return Vec::new();
    };
    let Ok(iter) = stmt.query_map([factory_id, benchmark], |r| {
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
        let trials = trials_of(c, &id);
        let warnings = warnings_of(&trials, judges);
        if let Some(obj) = run.as_object_mut() {
            obj.insert("trials".into(), Value::Array(trials));
            obj.insert("warnings".into(), Value::Array(warnings));
        }
    }
    out
}

pub fn list(root: &Path, team: &str, slug: &str) -> Result<Value, ApiError> {
    crate::db::with(root, |c| -> Result<Value, ApiError> {
        let factory_id = super::store::factory_id(c, team, slug).ok_or_else(|| {
            ApiError::not_found("factory_not_found", format!("factory '{slug}' not found"))
        })?;
        let tree = tree_of(c, &factory_id);
        let benchmarks = tree.as_ref().map(benchmarks_of).unwrap_or_default();
        let exercises = tree.as_ref().map(exercises_of).unwrap_or_default();
        let workers = tree.as_ref().map(workers_of).unwrap_or_default();
        let judges = tree
            .as_ref()
            .map(|t| super::judges::defined(t, &factory_id))
            .unwrap_or_default();
        let options = json!({
            "exercises": exercises.iter().map(exercise_json).collect::<Vec<_>>(),
            "workers": workers,
            "judges": judges.iter().map(|j| json!({
                "slug": j["slug"], "name": j["name"], "model": j["model"],
            })).collect::<Vec<_>>(),
        });
        let rows: Vec<Value> = benchmarks
            .iter()
            .map(|b| {
                let mut row = benchmark_json(b);
                let runs = runs_of(c, &factory_id, &b.slug, &b.judges);
                if let Some(obj) = row.as_object_mut() {
                    obj.insert("exerciseCount".into(), json!(b.exercises.len()));
                    obj.insert("lastRun".into(), runs.first().cloned().unwrap_or(Value::Null));
                    obj.insert("runs".into(), json!(runs.len()));
                }
                row
            })
            .collect();
        Ok(json!({ "benchmarks": rows, "count": rows.len(), "options": options }))
    })?
}

pub fn detail(root: &Path, team: &str, slug: &str, benchmark: &str) -> Result<Value, ApiError> {
    crate::db::with(root, |c| -> Result<Value, ApiError> {
        let factory_id = super::store::factory_id(c, team, slug).ok_or_else(|| {
            ApiError::not_found("factory_not_found", format!("factory '{slug}' not found"))
        })?;
        let tree = tree_of(c, &factory_id);
        let all = tree
            .as_ref()
            .map(benchmarks_of)
            .unwrap_or_default()
            .into_iter()
            .find(|b| b.slug == benchmark)
            .ok_or_else(|| {
                ApiError::not_found("benchmark_not_found", format!("benchmark '{benchmark}' not found"))
            })?;
        let all_exercises = tree.as_ref().map(exercises_of).unwrap_or_default();
        let resolved_exercises: Vec<Value> = all
            .exercises
            .iter()
            .filter_map(|want| {
                all_exercises
                    .iter()
                    .find(|e| &e.slug == want || &e.name == want)
                    .map(exercise_json)
            })
            .collect();
        let workers = tree.as_ref().map(workers_of).unwrap_or_default();
        let judges = tree
            .as_ref()
            .map(|t| super::judges::defined(t, &factory_id))
            .unwrap_or_default();
        let options = json!({
            "exercises": all_exercises.iter().map(exercise_json).collect::<Vec<_>>(),
            "workers": workers,
            "judges": judges.iter().map(|j| json!({
                "slug": j["slug"], "name": j["name"], "model": j["model"],
            })).collect::<Vec<_>>(),
        });
        let runs = runs_of(c, &factory_id, &all.slug, &all.judges);
        Ok(json!({
            "benchmark": benchmark_json(&all),
            "exercises": resolved_exercises,
            "judges": judges
                .iter()
                .filter(|j| all.judges.iter().any(|s| j["slug"].as_str() == Some(s.as_str())))
                .cloned()
                .collect::<Vec<_>>(),
            "runs": runs,
            "options": options,
        }))
    })?
}

// ---------------------------------------------------------------------------
// Trial runner (chat-session mode)
// ---------------------------------------------------------------------------

static RNG_COUNTER: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

fn rng_u64() -> u64 {
    use std::sync::atomic::Ordering;
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos() as u64)
        .unwrap_or(0);
    let c = RNG_COUNTER.fetch_add(0x9E37_79B9_7F4A_7C15, Ordering::Relaxed);
    let mut z = nanos ^ c;
    z = z.wrapping_add(0x9E37_79B9_7F4A_7C15);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

/// Render `{{var}}` template variables in an exercise prompt.
/// `{{rng}}` expands to a random integer in `0..=9999`; unknown names are left as-is.
fn render_prompt(template: &str) -> String {
    let Ok(re) = regex::Regex::new(r"\{\{\s*([a-zA-Z0-9_]+)\s*\}\}") else {
        return template.to_string();
    };
    re.replace_all(template, |caps: &regex::Captures| match &caps[1] {
        "rng" => (rng_u64() % 10000).to_string(),
        _ => caps[0].to_string(),
    })
    .into_owned()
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

struct Sink;
impl angela::http::ResponseSink for Sink {
    fn json(&mut self, _status: u16, _body: &Value) {}
    fn begin_ndjson(&mut self) {}
    fn row(&mut self, _value: &Value) -> bool {
        true
    }
    fn end(&mut self) {}
}

fn seat(session: &str, worker: &str, model: &str) {
    let server = crate::api::angela(0);
    let mut body = json!({ "kind": "agent", "agentName": worker, "handle": worker });
    if !model.is_empty() {
        body["model"] = json!(model);
    }
    let req = angela::http::Request {
        method: "POST".to_string(),
        path: format!("/api/sessions/{session}/participants/ops"),
        query: String::new(),
        headers: Default::default(),
        body: serde_json::to_vec(&body).unwrap_or_default(),
    };
    let mut sink = Sink;
    server.dispatch(&req, &mut sink);
}

fn dispatch_chat(session: &str, tab: &str, worker: &str, model: &str, prompt: &str) {
    let server = crate::api::angela(0);
    let mut body = json!({
        "content": prompt,
        "sessionId": session,
        "tabId": tab,
        "agent": worker,
    });
    if !model.is_empty() {
        body["model"] = json!(model);
    }
    let req = angela::http::Request {
        method: "POST".to_string(),
        path: "/api/chat".to_string(),
        query: String::new(),
        headers: Default::default(),
        body: serde_json::to_vec(&body).unwrap_or_default(),
    };
    let mut sink = Sink;
    server.dispatch(&req, &mut sink);
}

fn factors_of(root: &Path, session: &str) -> Value {
    let out = crate::db::with(root, |c| -> Option<Value> {
        let mut input: i64 = 0;
        let mut output: i64 = 0;
        let mut cached: i64 = 0;
        let mut cost: f64 = 0.0;
        if let Ok(mut stmt) = c.prepare(
            "SELECT COALESCE(json_extract(payload, '$.model'), ''),
                    COALESCE(SUM(gen_prompt_tokens), 0),
                    COALESCE(SUM(gen_completion_tokens), 0),
                    COALESCE(SUM(COALESCE(json_extract(payload, '$.cached_tokens'), 0)), 0)
             FROM nodes WHERE conversation_id = ?1
               AND (gen_prompt_tokens IS NOT NULL OR gen_completion_tokens IS NOT NULL)
             GROUP BY 1",
        ) {
            if let Ok(it) = stmt.query_map([session], |r| {
                Ok((
                    r.get::<_, String>(0)?,
                    r.get::<_, i64>(1)?,
                    r.get::<_, i64>(2)?,
                    r.get::<_, i64>(3)?,
                ))
            }) {
                for (model, i, o, ca) in it.flatten() {
                    input += i;
                    output += o;
                    cached += ca;
                    cost += crate::aigw::price_of(&model).cost(i as u64, o as u64, ca as u64);
                }
            }
        }
        let tool_calls: i64 = c
            .query_row(
                "SELECT COUNT(*) FROM nodes WHERE conversation_id = ?1 AND kind = 'tool_call'",
                [session],
                |r| r.get(0),
            )
            .unwrap_or(0);
        Some(json!({
            "cost": cost,
            "inputTokens": input,
            "cachedTokens": cached,
            "outputTokens": output,
            "toolCalls": tool_calls,
        }))
    })
    .ok()
    .flatten();
    out.unwrap_or_else(|| json!({
        "cost": 0.0, "inputTokens": 0, "cachedTokens": 0, "outputTokens": 0, "toolCalls": 0
    }))
}

fn set_trial_state(root: &Path, trial_id: i64, state: &str, error: &str) {
    let _ = crate::db::with(root, |c| {
        c.execute(
            "UPDATE benchmark_trials SET state = ?2, error = ?3, updated_at = ?4 WHERE id = ?1",
            rusqlite::params![trial_id, state, error, crate::db::now_iso()],
        )
        .map_err(|e| e.to_string())
    });
}

fn finalize_trial(
    root: &Path,
    trial_id: i64,
    session: &str,
    state: &str,
    error: &str,
    scores: &Value,
    factors: &Value,
    duration_ms: i64,
) {
    let _ = crate::db::with(root, |c| {
        c.execute(
            "UPDATE benchmark_trials SET state = ?2, error = ?3, scores = ?4, cost_usd = ?5,
                    duration_ms = ?6, input_tokens = ?7, cached_tokens = ?8, output_tokens = ?9,
                    tool_calls = ?10, session_id = ?11, updated_at = ?12 WHERE id = ?1",
            rusqlite::params![
                trial_id,
                state,
                error,
                scores.to_string(),
                factors["cost"].as_f64().unwrap_or(0.0),
                duration_ms,
                factors["inputTokens"].as_i64().unwrap_or(0),
                factors["cachedTokens"].as_i64().unwrap_or(0),
                factors["outputTokens"].as_i64().unwrap_or(0),
                factors["toolCalls"].as_i64().unwrap_or(0),
                session,
                crate::db::now_iso(),
            ],
        )
        .map_err(|e| e.to_string())
    });
}

fn maybe_finalize_run(root: &Path, run_id: &str) {
    let _ = crate::db::with(root, |c| -> Result<(), String> {
        let pending: i64 = c
            .query_row(
                "SELECT COUNT(*) FROM benchmark_trials WHERE run_id = ?1 AND state IN ('queued','running')",
                [run_id],
                |r| r.get(0),
            )
            .unwrap_or(0);
        if pending > 0 {
            return Ok(());
        }
        let total: i64 = c
            .query_row("SELECT COUNT(*) FROM benchmark_trials WHERE run_id = ?1", [run_id], |r| r.get(0))
            .unwrap_or(0);
        let failed: i64 = c
            .query_row(
                "SELECT COUNT(*) FROM benchmark_trials WHERE run_id = ?1 AND state <> 'success'",
                [run_id],
                |r| r.get(0),
            )
            .unwrap_or(0);
        let state = if total > 0 && failed == 0 { "success" } else { "failure" };
        let summary = run_summary(c, run_id);
        c.execute(
            "UPDATE benchmark_runs SET state = ?2, summary = ?3, finished_at = ?4 WHERE id = ?1",
            rusqlite::params![run_id, state, summary, crate::db::now_iso()],
        )
        .map_err(|e| e.to_string())?;
        Ok(())
    });
}

fn run_summary(c: &Connection, run_id: &str) -> String {
    let trials = trials_of(c, run_id);
    let mut configs: Vec<String> = Vec::new();
    for t in &trials {
        let name = t["configName"].as_str().unwrap_or_default().to_string();
        if !configs.contains(&name) {
            configs.push(name);
        }
    }
    let mut lines: Vec<String> = Vec::new();
    for config in configs {
        let mine: Vec<&Value> = trials
            .iter()
            .filter(|t| t["configName"].as_str().unwrap_or_default() == config)
            .collect();
        let scored: Vec<f64> = mine.iter().filter_map(|t| t["overall"].as_f64()).collect();
        let mean = if scored.is_empty() {
            0.0
        } else {
            scored.iter().sum::<f64>() / scored.len() as f64
        };
        let ok = mine.iter().filter(|t| t["state"].as_str() == Some("success")).count();
        lines.push(format!("{} {:.2} ({}/{})", config, mean, ok, mine.len()));
    }
    lines.join(" · ")
}

#[allow(clippy::too_many_arguments)]
fn run_trial(
    root: &Path,
    factory_id: &str,
    team: &str,
    activity: &str,
    benchmark_name: &str,
    config_name: &str,
    worker: &str,
    model: &str,
    exercise: &str,
    prompt: &str,
    judges: &[String],
    trial_id: i64,
    trial_no: i64,
    trial_total: i64,
    run_id: &str,
) {
    let started = Instant::now();
    set_trial_state(root, trial_id, "running", "");
    let server = crate::api::angela(0);
    let title = if trial_total > 1 {
        format!("Benchmark: {} · {} · {} · #{}", benchmark_name, config_name, exercise, trial_no)
    } else {
        format!("Benchmark: {} · {} · {}", benchmark_name, config_name, exercise)
    };
    let created = server.state.store.create(angela::session_store::NewSession {
        agent: Some(worker.to_string()),
        model: if model.is_empty() { None } else { Some(model.to_string()) },
        title: Some(title),
        ..Default::default()
    });
    let session_id = match created {
        Ok(v) => v["id"].as_str().unwrap_or_default().to_string(),
        Err(e) => {
            eprintln!("benchmark trial {trial_id}: could not create session: {e}");
            finalize_trial(
                root,
                trial_id,
                "",
                "failure",
                &format!("could not create session: {e}"),
                &json!({}),
                &factors_of(root, ""),
                started.elapsed().as_millis() as i64,
            );
            maybe_finalize_run(root, run_id);
            return;
        }
    };
    let team_id: String = crate::db::with(root, |c| {
        c.query_row("SELECT team_id FROM factories WHERE id = ?1", [factory_id], |r| r.get(0))
    })
    .ok()
    .and_then(|r| r.ok())
    .unwrap_or_default();
    let _ = crate::db::with(root, |c| -> Result<(), String> {
        c.execute(
            "UPDATE conversation SET team = ?2, activity = ?3, model = ?4 WHERE id = ?1",
            rusqlite::params![
                session_id,
                team,
                activity,
                if model.is_empty() { None } else { Some(model.to_string()) },
            ],
        )
        .map_err(|e| e.to_string())?;
        super::store::attach_session(c, factory_id, &team_id, &session_id)?;
        c.execute(
            "UPDATE benchmark_trials SET session_id = ?2, updated_at = ?3 WHERE id = ?1",
            rusqlite::params![trial_id, session_id, crate::db::now_iso()],
        )
        .map_err(|e| e.to_string())?;
        Ok(())
    });

    // Render exercise prompt template variables ({{rng}}, ...) fresh per trial.
    let prompt = render_prompt(prompt);
    seat(&session_id, worker, model);
    // Dispatch the turn on its own thread; the trial thread awaits completion
    // (finish_reason:stop, or an error status) with a deadline.
    {
        let sid = session_id.clone();
        let tab = format!("benchmark-{trial_id}");
        let w = worker.to_string();
        let m = model.to_string();
        let p = prompt.clone();
        std::thread::spawn(move || dispatch_chat(&sid, &tab, &w, &m, &p));
    }

    let mut state = "failure";
    let mut error = String::new();
    let deadline = Instant::now() + Duration::from_secs(1800);
    loop {
        if crate::harness::session_errored(&session_id) {
            error = "the trial session errored".to_string();
            break;
        }
        if crate::harness::finish_reason(&session_id).as_deref() == Some("stop") {
            state = "success";
            break;
        }
        if Instant::now() >= deadline {
            error = "timed out waiting for the trial to finish".to_string();
            break;
        }
        std::thread::sleep(Duration::from_millis(500));
    }

    let mut scores = serde_json::Map::new();
    if state == "success" {
        for j in judges {
            match super::judges::score_session(root, factory_id, j, &session_id) {
                Ok(score) => {
                    scores.insert(j.clone(), json!(score));
                }
                Err(e) => {
                    eprintln!("benchmark trial {trial_id}: judge `{j}` failed: {e}");
                }
            }
        }
    }
    let factors = factors_of(root, &session_id);
    finalize_trial(
        root,
        trial_id,
        &session_id,
        state,
        &error,
        &Value::Object(scores),
        &factors,
        started.elapsed().as_millis() as i64,
    );
    maybe_finalize_run(root, run_id);
}

pub fn start(root: &Path, team: &str, slug: &str, benchmark: &str) -> Result<Value, ApiError> {
    let prepared = crate::db::with(root, |c| -> Result<(String, String, String, Benchmark, Vec<Exercise>, Vec<String>, Vec<(String, String, String, String, i64)>, String), ApiError> {
        let factory_id = super::store::factory_id(c, team, slug).ok_or_else(|| {
            ApiError::not_found("factory_not_found", format!("factory '{slug}' not found"))
        })?;
        let team_id: String = c
            .query_row("SELECT team_id FROM factories WHERE id = ?1", [&factory_id], |r| r.get(0))
            .unwrap_or_default();
        let tree = tree_of(c, &factory_id).ok_or_else(|| {
            ApiError::not_found("factory_not_found", "factory has no definition")
        })?;
        let def = benchmarks_of(&tree)
            .into_iter()
            .find(|b| b.slug == benchmark)
            .ok_or_else(|| {
                ApiError::not_found("benchmark_not_found", format!("benchmark '{benchmark}' not found"))
            })?;
        let all_exercises = exercises_of(&tree);
        let mut exercises: Vec<Exercise> = Vec::new();
        for want in &def.exercises {
            match all_exercises.iter().find(|e| &e.slug == want || &e.name == want) {
                Some(e) => exercises.push(e.clone()),
                None => {
                    return Err(ApiError::validation(format!(
                        "exercise '{want}' has no exercises/{want}.yaml"
                    )))
                }
            }
        }
        if exercises.is_empty() {
            return Err(ApiError::validation(
                "this benchmark has no exercises — add spec.exercises and exercises/<name>.yaml",
            ));
        }
        let mut judges: Vec<String> = Vec::new();
        for j in &def.judges {
            if super::judges::by_slug(c, &factory_id, j).is_none() {
                return Err(ApiError::validation(format!("judge '{j}' has no judges/{j}/judge.md")));
            }
            if !judges.contains(j) {
                judges.push(j.clone());
            }
        }
        let workers: Vec<String> = tree
            .files
            .iter()
            .filter_map(|(path, _)| {
                let (kind, slug) = super::grammar::classify(path);
                (kind == "worker" || kind == "agent").then_some(slug)
            })
            .collect();
        let mut plans: Vec<(String, String, String, String, i64)> = Vec::new();
        let trials = def.trials.max(1);
        for cfg in &def.configs {
            let specs: Vec<WorkerSpec> = if cfg.workers.is_empty() {
                if def.blueprint_worker.is_empty() {
                    return Err(ApiError::validation(format!(
                        "benchmark configuration '{}' has no workers and the blueprint names no worker",
                        cfg.name
                    )));
                }
                vec![WorkerSpec { worker: def.blueprint_worker.clone(), model: String::new() }]
            } else {
                cfg.workers.clone()
            };
            for w in specs {
                if !workers.is_empty() && !workers.contains(&w.worker) {
                    return Err(ApiError::validation(format!(
                        "worker '{}' is not defined in this factory",
                        w.worker
                    )));
                }
                for e in &exercises {
                    for t in 1..=trials {
                        plans.push((
                            cfg.name.clone(),
                            w.worker.clone(),
                            w.model.clone(),
                            e.slug.clone(),
                            t,
                        ));
                    }
                }
            }
        }
        if plans.is_empty() {
            return Err(ApiError::validation(
                "this benchmark has no configurations — add spec.benchmarks",
            ));
        }
        let sha = tree.sha.clone();
        Ok((factory_id, team_id, slug.to_string(), def, exercises, judges, plans, sha))
    })??;
    let (factory_id, _team_id, activity, def, exercises, judges, plans, sha) = prepared;

    let run_id = new_run_id();
    let config_names: Vec<String> = def.configs.iter().map(|c| c.name.clone()).collect();
    let expected = plans.len();
    crate::db::with(root, |c| -> Result<(), String> {
        c.execute(
            "INSERT INTO benchmark_runs (id, suite_slug, factory_id, state, configs, tasks_count, summary, definition_sha, started_at)
             VALUES (?1, ?2, ?3, 'running', ?4, ?5, '', ?6, ?7)",
            rusqlite::params![
                run_id,
                def.slug,
                factory_id,
                json!(config_names).to_string(),
                expected as i64,
                sha,
                crate::db::now_iso(),
            ],
        )
        .map_err(|e| e.to_string())?;
        Ok(())
    })
    .map_err(|e| ApiError::new(500, "db", e))?
    .map_err(|e| ApiError::new(500, "db", e))?;

    let prompt_of = |slug: &str| -> String {
        exercises
            .iter()
            .find(|e| e.slug == slug)
            .map(|e| e.prompt.clone())
            .unwrap_or_default()
    };

    let mut trial_ids: Vec<(i64, String, String, String, String, i64)> = Vec::new();
    for (config_name, worker, model, exercise, trial_no) in &plans {
        let id = crate::db::with(root, |c| -> Result<i64, String> {
            c.execute(
                "INSERT INTO benchmark_trials (run_id, config_name, worker, model, exercise, state, created_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, 'queued', ?6)",
                rusqlite::params![run_id, config_name, worker, model, exercise, crate::db::now_iso()],
            )
            .map_err(|e| e.to_string())?;
            Ok(c.last_insert_rowid())
        })
        .map_err(|e| ApiError::new(500, "db", e))?
        .map_err(|e| ApiError::new(500, "db", e))?;
        trial_ids.push((
            id,
            config_name.clone(),
            worker.clone(),
            model.clone(),
            exercise.clone(),
            *trial_no,
        ));
    }

    // Submit each trial in its own thread. Concurrency is the downstream
    // inference layer's judgement (AIGW today, Queues later).
    let trial_total = def.trials.max(1);
    for (trial_id, config_name, worker, model, exercise, trial_no) in trial_ids {
        let root = root.to_path_buf();
        let factory_id = factory_id.clone();
        let team = team.to_string();
        let activity = activity.clone();
        let benchmark_name = def.name.clone();
        let prompt = prompt_of(&exercise);
        let judges = judges.clone();
        let run_id = run_id.clone();
        std::thread::spawn(move || {
            run_trial(
                &root,
                &factory_id,
                &team,
                &activity,
                &benchmark_name,
                &config_name,
                &worker,
                &model,
                &exercise,
                &prompt,
                &judges,
                trial_id,
                trial_no,
                trial_total,
                &run_id,
            );
        });
    }

    Ok(json!({
        "run": run_id,
        "benchmark": def.slug,
        "configs": config_names,
        "tasks": expected,
    }))
}
