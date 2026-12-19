use std::path::Path;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use rusqlite::Connection;
use serde_json::{json, Value};

use crate::err::ApiError;

fn now_iso() -> String {
    crate::db::now_iso()
}

fn fraction(v: Option<f64>, fallback: f64) -> f64 {
    let Some(n) = v else { return fallback };
    let n = if n > 1.0 { n / 100.0 } else { n };
    n.clamp(0.0, 1.0)
}

fn roll() -> f64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.subsec_nanos() as f64 / 1_000_000_000.0)
        .unwrap_or(0.0)
}

/// A judge judges factory blueprint runs: the coordinator session and the
/// worker task sessions of a run that belongs to a factory. Benchmark,
/// self-improvement, job-pipeline and ordinary chat sessions are not runs —
/// they must never become candidates, be judged, or appear in judgement
/// statistics. `session` is a SQL expression naming the session column.
fn run_session_sql(session: &str) -> String {
    format!(
        "(EXISTS (SELECT 1 FROM runs r WHERE r.session_id = {session} AND r.factory_id IS NOT NULL)
       OR EXISTS (SELECT 1 FROM run_tasks rt WHERE rt.session_id = {session}
                  AND EXISTS (SELECT 1 FROM runs r WHERE r.id = rt.run_id AND r.factory_id IS NOT NULL))
       OR EXISTS (SELECT 1 FROM run_stages rs WHERE rs.session_id = {session}
                  AND EXISTS (SELECT 1 FROM runs r WHERE r.id = rs.run_id AND r.factory_id IS NOT NULL)))"
    )
}

fn tree_of(c: &Connection, factory_id: &str) -> Option<super::defs::Tree> {
    let f = super::store::factory_by_id(c, factory_id)?;
    let dir = std::path::PathBuf::from(f["sourcePath"].as_str().unwrap_or_default());
    dir.join("factory.yaml").is_file().then(|| super::defs::committed(&dir))
}

fn label_values(labels: &Value) -> Vec<Value> {
    labels
        .as_array()
        .map(|a| {
            a.iter()
                .map(|l| match l {
                    Value::String(s) => json!({ "value": s, "description": "", "score": Value::Null }),
                    other => other.clone(),
                })
                .collect()
        })
        .unwrap_or_default()
}

pub fn defined(tree: &super::defs::Tree, factory_id: &str) -> Vec<Value> {
    let factory = tree.factory();
    let defaults = factory.get("judgeDefaults").cloned().unwrap_or(Value::Null);
    let mut out = Vec::new();
    for (path, text) in tree.files.iter() {
        let (kind, slug) = super::grammar::classify(path);
        if kind != "judge" {
            continue;
        }
        let (doc, rubric) = super::defs::split_frontmatter(text);
        let names = |k: &str| -> Vec<String> {
            doc.get(k)
                .and_then(Value::as_array)
                .map(|a| a.iter().filter_map(Value::as_str).map(str::to_string).collect())
                .unwrap_or_default()
        };
        let workers: Vec<String> = [names("workers"), names("agents")].concat();
        let stages = names("stages");
        let declared = doc
            .get("scopeMode")
            .or_else(|| doc.get("scope_mode"))
            .and_then(Value::as_str)
            .unwrap_or_default();
        let (scope_mode, scope_ref) = if declared == "task" {
            ("task", String::new())
        } else if !stages.is_empty() {
            ("stage", stages.join(","))
        } else {
            ("worker", workers.join(","))
        };
        let passing = doc
            .get("passingScore")
            .and_then(Value::as_f64)
            .map(|n| if n > 1.0 { n / 100.0 } else { n })
            .unwrap_or(0.8);
        let model = doc
            .get("model")
            .or_else(|| defaults.get("model"))
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_string();
        out.push(json!({
            "id": format!("sc-{factory_id}-{slug}"),
            "slug": slug,
            "path": path,
            "name": doc.get("name").and_then(Value::as_str).unwrap_or(&slug),
            "description": doc.get("description").and_then(Value::as_str).unwrap_or_default(),
            "scopeMode": scope_mode,
            "scopeRef": scope_ref,
            "workers": workers,
            "stages": stages,
            "passingScore": passing,
            "samplingRate": fraction(doc.get("samplingRate").and_then(Value::as_f64), 1.0),
            "model": model,
            "selfImprovement": doc.get("selfImprovement").and_then(Value::as_bool).unwrap_or(false),
            "labels": label_values(doc.get("labels").unwrap_or(&Value::Null)),
            "rubric": rubric,
            "enabled": true,
        }));
    }
    out.sort_by(|a, b| a["name"].as_str().cmp(&b["name"].as_str()));
    out
}

pub fn rows(c: &Connection, factory_id: &str) -> Vec<Value> {
    tree_of(c, factory_id).map(|t| defined(&t, factory_id)).unwrap_or_default()
}

pub fn by_slug(c: &Connection, factory_id: &str, slug: &str) -> Option<Value> {
    rows(c, factory_id).into_iter().find(|s| s["slug"].as_str() == Some(slug))
}

fn stats(c: &Connection, factory_id: &str, slug: &str) -> Value {
    let sql = format!(
        "SELECT COUNT(*), COALESCE(SUM(passed), 0), COALESCE(AVG(score), 0),
                COALESCE(SUM(cost_usd), 0), COALESCE(MAX(created_at), '')
         FROM judgements WHERE factory_id = ?1 AND judge_slug = ?2
           AND {}",
        run_session_sql("source_session")
    );
    c.query_row(
        &sql,
        rusqlite::params![factory_id, slug],
        |r| {
            let n: i64 = r.get(0)?;
            let passed: i64 = r.get(1)?;
            Ok(json!({
                "judgements": n,
                "passed": passed,
                "passRate": if n > 0 { passed as f64 / n as f64 } else { 0.0 },
                "avgScore": r.get::<_, f64>(2)?,
                "cost": r.get::<_, f64>(3)?,
                "lastAt": r.get::<_, String>(4)?,
            }))
        },
    )
    .unwrap_or_else(|_| json!({ "judgements": 0, "passed": 0, "passRate": 0.0, "avgScore": 0.0, "cost": 0.0, "lastAt": "" }))
}

pub fn list(root: &Path, team: &str, slug: &str) -> Result<Value, ApiError> {
    crate::db::with(root, |c| {
        let factory_id = super::store::factory_id(c, team, slug).ok_or_else(|| {
            ApiError::not_found("factory_not_found", format!("factory '{slug}' not found"))
        })?;
        let out: Vec<Value> = rows(c, &factory_id)
            .into_iter()
            .map(|mut s| {
                let stats = stats(c, &factory_id, s["slug"].as_str().unwrap_or_default());
                if let Some(obj) = s.as_object_mut() {
                    obj.insert("stats".into(), stats);
                }
                s
            })
            .collect();
        Ok(json!({ "judges": out, "count": out.len() }))
    })?
}

pub fn judgements(c: &Connection, factory_id: &str, slug: &str) -> Vec<Value> {
    let sql = format!(
        "SELECT v.id, v.source_session, v.judging_session, v.result, v.score, v.classification,
                v.passed, v.cost_usd, v.duration_ms, v.created_at,
                COALESCE((SELECT c.title FROM conversation c WHERE c.id = v.source_session), '')
         FROM judgements v WHERE v.factory_id = ?1 AND v.judge_slug = ?2
           AND {}
         ORDER BY v.created_at DESC",
        run_session_sql("v.source_session")
    );
    let Ok(mut stmt) = c.prepare(&sql) else {
        return Vec::new();
    };
    let Ok(iter) = stmt.query_map(rusqlite::params![factory_id, slug], |r| {
        Ok(json!({
            "id": r.get::<_, i64>(0)?,
            "sourceSession": r.get::<_, String>(1)?,
            "judgingSession": r.get::<_, String>(2)?,
            "result": r.get::<_, String>(3)?,
            "score": r.get::<_, f64>(4)?,
            "classification": r.get::<_, String>(5)?,
            "passed": r.get::<_, i64>(6)? != 0,
            "cost": r.get::<_, f64>(7)?,
            "durationMs": r.get::<_, i64>(8)?,
            "createdAt": r.get::<_, String>(9)?,
            "sourceTitle": r.get::<_, String>(10)?,
        }))
    }) else {
        return Vec::new();
    };
    iter.flatten().collect()
}

fn series(c: &Connection, factory_id: &str, slug: &str) -> Vec<Value> {
    let sql = format!(
        "SELECT substr(created_at, 1, 10) AS day, COUNT(*), COALESCE(SUM(passed), 0),
                COALESCE(SUM(cost_usd), 0)
         FROM judgements WHERE factory_id = ?1 AND judge_slug = ?2
           AND {}
         GROUP BY day ORDER BY day",
        run_session_sql("source_session")
    );
    let Ok(mut stmt) = c.prepare(&sql) else {
        return Vec::new();
    };
    let Ok(iter) = stmt.query_map(rusqlite::params![factory_id, slug], |r| {
        let n: i64 = r.get(1)?;
        let passed: i64 = r.get(2)?;
        Ok(json!({
            "label": r.get::<_, String>(0)?,
            "n": n,
            "passRate": if n > 0 { passed as f64 / n as f64 } else { 0.0 },
            "cost": r.get::<_, f64>(3)?,
        }))
    }) else {
        return Vec::new();
    };
    iter.flatten().collect()
}

/// Judgements across every judge of a factory — the "judging sessions" a
/// foreman reads before proposing a change.
pub fn recent(
    root: &Path,
    team: &str,
    slug: &str,
    judge: &str,
    failing_only: bool,
    limit: usize,
) -> Result<Value, ApiError> {
    crate::db::with(root, |c| {
        let factory_id = super::store::factory_id(c, team, slug).ok_or_else(|| {
            ApiError::not_found("factory_not_found", format!("factory '{slug}' not found"))
        })?;
        let limit = limit.clamp(1, 50) as i64;
        let mut stmt = c
            .prepare(&format!(
                "SELECT v.id, v.judge_slug, v.source_session, v.result, v.score,
                        v.classification, v.passed, v.created_at,
                        COALESCE((SELECT t.title FROM conversation t
                                  WHERE t.id = v.source_session), '')
                 FROM judgements v
                 WHERE v.factory_id = ?1
                   AND (?2 = '' OR v.judge_slug = ?2)
                   AND (?3 = 0 OR v.passed = 0)
                   AND {}
                 ORDER BY v.created_at DESC LIMIT ?4",
                run_session_sql("v.source_session")
            ))
            .map_err(|e| ApiError::new(500, "db", e.to_string()))?;
        let rows: Vec<Value> = stmt
            .query_map(
                rusqlite::params![factory_id, judge, failing_only as i64, limit],
                |r| {
                    Ok(json!({
                        "id": r.get::<_, i64>(0)?,
                        "judge": r.get::<_, String>(1)?,
                        "sourceSession": r.get::<_, String>(2)?,
                        "result": r.get::<_, String>(3)?,
                        "score": r.get::<_, f64>(4)?,
                        "classification": r.get::<_, String>(5)?,
                        "passed": r.get::<_, i64>(6)? != 0,
                        "createdAt": r.get::<_, String>(7)?,
                        "sourceTitle": r.get::<_, String>(8)?,
                    }))
                },
            )
            .map_err(|e| ApiError::new(500, "db", e.to_string()))?
            .flatten()
            .collect();
        Ok(json!({ "judgingSessions": rows, "count": rows.len() }))
    })?
}

pub fn read(root: &Path, team: &str, slug: &str, source: &str) -> Result<Value, ApiError> {
    crate::db::with(root, |c| {
        let factory_id = super::store::factory_id(c, team, slug).ok_or_else(|| {
            ApiError::not_found("factory_not_found", format!("factory '{slug}' not found"))
        })?;
        let mut stmt = c
            .prepare(
                "SELECT judge_slug, result, score, classification, passed, created_at
                 FROM judgements WHERE factory_id = ?1 AND source_session = ?2
                 ORDER BY created_at DESC",
            )
            .map_err(|e| ApiError::new(500, "db", e.to_string()))?;
        let judgements: Vec<Value> = stmt
            .query_map(rusqlite::params![factory_id, source], |r| {
                Ok(json!({
                    "judge": r.get::<_, String>(0)?,
                    "result": r.get::<_, String>(1)?,
                    "score": r.get::<_, f64>(2)?,
                    "classification": r.get::<_, String>(3)?,
                    "passed": r.get::<_, i64>(4)? != 0,
                    "createdAt": r.get::<_, String>(5)?,
                }))
            })
            .map_err(|e| ApiError::new(500, "db", e.to_string()))?
            .flatten()
            .collect();
        let title: String = c
            .query_row("SELECT title FROM conversation WHERE id = ?1", [source], |r| r.get(0))
            .unwrap_or_default();
        let text = transcript(c, source, 6000);
        Ok(json!({
            "sourceSession": source,
            "title": title,
            "judgements": judgements,
            "transcript": text,
        }))
    })?
}

fn worker_of(c: &Connection, session: &str) -> String {
    c.query_row(
        "SELECT worker FROM run_tasks WHERE session_id = ?1 AND worker != '' LIMIT 1",
        [session],
        |r| r.get::<_, String>(0),
    )
    .or_else(|_| {
        c.query_row(
            "SELECT handle FROM participants WHERE conversation_id = ?1 AND kind = 'agent' ORDER BY id LIMIT 1",
            [session],
            |r| r.get::<_, String>(0),
        )
    })
    .unwrap_or_default()
}

fn names(judge: &Value, key: &str) -> Vec<String> {
    judge[key]
        .as_array()
        .map(|a| a.iter().filter_map(Value::as_str).map(str::to_string).collect())
        .unwrap_or_default()
}

fn in_scope(c: &Connection, judge: &Value, session: &str) -> bool {
    match judge["scopeMode"].as_str().unwrap_or_default() {
        "task" => true,
        "stage" => {
            let stages = names(judge, "stages");
            c.prepare(
                "SELECT stage_path FROM run_tasks WHERE session_id = ?1
                 UNION SELECT name FROM run_stages WHERE session_id = ?1",
            )
            .and_then(|mut st| {
                st.query_map([session], |r| r.get::<_, String>(0))
                    .map(|it| it.flatten().any(|s| stages.contains(&s)))
            })
            .unwrap_or(false)
        }
        _ => {
            let workers = names(judge, "workers");
            workers.is_empty() || workers.contains(&worker_of(c, session))
        }
    }
}

fn candidates(c: &Connection, factory_id: &str, judge: &Value, limit: usize) -> Vec<Value> {
    let slug = judge["slug"].as_str().unwrap_or_default();
    let found: Vec<(String, String)> = c
        .prepare(&format!(
            "SELECT sf.session_id, c.title FROM session_factory sf
             JOIN conversation c ON c.id = sf.session_id
             WHERE sf.factory_id = ?1 AND c.status IN ('ready','error')
               AND c.title NOT LIKE 'Judging:%' AND c.title NOT LIKE 'Judge:%'
               AND {}
               AND NOT EXISTS (SELECT 1 FROM judgements v
                               WHERE v.source_session = sf.session_id AND v.judge_slug = ?2)
             ORDER BY c.updated_at DESC",
            run_session_sql("sf.session_id")
        ))
        .and_then(|mut st| {
            st.query_map(rusqlite::params![factory_id, slug], |r| Ok((r.get(0)?, r.get(1)?)))
                .map(|it| it.flatten().collect())
        })
        .unwrap_or_default();
    found
        .into_iter()
        .filter(|(session, _)| in_scope(c, judge, session))
        .take(limit)
        .map(|(session, title)| {
            json!({ "sessionId": session, "title": title, "worker": worker_of(c, &session) })
        })
        .collect()
}

fn money(v: f64) -> String {
    if v > 0.0 && v < 0.005 {
        format!("${v:.4}")
    } else {
        format!("${v:.2}")
    }
}

fn run_time(ms: i64) -> String {
    match ms {
        ms if ms >= 60_000 => format!("{}min {}sec", ms / 60_000, ms % 60_000 / 1000),
        ms if ms >= 1_000 => format!("{:.1}sec", ms as f64 / 1000.0),
        ms => format!("{ms}ms"),
    }
}

fn local(at: &str) -> Option<chrono::DateTime<chrono::Local>> {
    chrono::DateTime::parse_from_rfc3339(at)
        .ok()
        .map(|t| t.with_timezone(&chrono::Local))
}

fn trend(judgements: &[Value], days: i64) -> Value {
    let today = chrono::Local::now().date_naive();
    let first = today - chrono::Duration::days(days - 1);
    let mut labels = Vec::new();
    let mut rate: Vec<Option<f64>> = Vec::new();
    let mut cost: Vec<Option<f64>> = Vec::new();
    let mut any = false;
    for offset in 0..days {
        let day = first + chrono::Duration::days(offset);
        let on: Vec<&Value> = judgements
            .iter()
            .filter(|v| {
                v["createdAt"]
                    .as_str()
                    .and_then(local)
                    .is_some_and(|t| t.date_naive() == day)
            })
            .collect();
        any |= !on.is_empty();
        labels.push(day.format("%b %-d").to_string());
        rate.push((!on.is_empty()).then(|| {
            on.iter().filter(|v| v["passed"].as_bool() == Some(true)).count() as f64 / on.len() as f64 * 100.0
        }));
        cost.push(Some(on.iter().filter_map(|v| v["cost"].as_f64()).sum()));
    }
    if !any {
        cost = vec![None; labels.len()];
    }
    json!({
        "labels": labels,
        "passRate": rate,
        "cost": cost,
        "range": format!("{} – {}", first.format("%Y-%m-%d"), today.format("%Y-%m-%d")),
        "through": format!("Data through {}", today.format("%b %-d")),
    })
}

pub fn save(root: &Path, team: &str, slug: &str, body: &Value) -> Result<Value, ApiError> {
    let judge = body.get("judge").and_then(Value::as_str).unwrap_or_default().to_string();
    let row = crate::db::with(root, |c| {
        super::store::factory_id(c, team, slug).and_then(|id| by_slug(c, &id, &judge))
    })?
    .ok_or_else(|| ApiError::not_found("judge_not_found", format!("judge '{judge}' not found")))?;
    let factory = super::defs::resolve(root, team, slug)?;
    let path = super::defs::safe_rel(row["path"].as_str().unwrap_or_default())?;
    let text = std::fs::read_to_string(factory.dir.join(&path))
        .map_err(|_| ApiError::validation(format!("'{path}' is not a file of its own, so it cannot be edited here")))?;
    let mut parts = text.splitn(3, "---");
    let (Some(""), Some(front), Some(_)) = (parts.next().map(str::trim), parts.next(), parts.next()) else {
        return Err(ApiError::validation(format!("'{path}' has no frontmatter")));
    };
    let mut doc: serde_yaml::Mapping =
        serde_yaml::from_str(front).map_err(|e| ApiError::validation(format!("{path}: {e}")))?;

    let text_of = |k: &str| body.get(k).and_then(Value::as_str).unwrap_or_default().trim().to_string();
    let number_of = |k: &str| {
        body.get(k)
            .and_then(|v| v.as_f64().or_else(|| v.as_str().and_then(|s| s.trim().parse().ok())))
    };
    let key = |k: &str| serde_yaml::Value::from(k);
    let yaml = |v: Value| serde_yaml::to_value(v).map_err(|e| ApiError::internal(e.to_string()));

    match text_of("scopeMode").as_str() {
        "task" => {
            doc.insert(key("scopeMode"), "task".into());
        }
        "stage" => {}
        _ => {
            let workers = names(body, "workers");
            if workers.is_empty() {
                return Err(ApiError::validation("pick at least one worker"));
            }
            let field = if doc.contains_key("workers") { "workers" } else { "agents" };
            doc.remove("scopeMode");
            doc.remove("scope_mode");
            doc.remove("stages");
            doc.insert(key(field), yaml(json!(workers))?);
        }
    }

    let labels = body.get("labels").and_then(Value::as_array).cloned().unwrap_or_default();
    let mut seen = Vec::new();
    let mut out = Vec::new();
    for label in &labels {
        let value = label["value"].as_str().unwrap_or_default().trim().to_string();
        if value.is_empty() || seen.contains(&value) {
            return Err(ApiError::validation("every classification needs its own name"));
        }
        let score = label["score"]
            .as_f64()
            .or_else(|| label["score"].as_str().and_then(|s| s.trim().parse().ok()))
            .filter(|s| (0.0..=1.0).contains(s))
            .ok_or_else(|| ApiError::validation(format!("'{value}' needs a score from 0 to 1")))?;
        let description = label["description"].as_str().unwrap_or_default().trim();
        let score = if score.fract() == 0.0 { json!(score as i64) } else { json!(score) };
        out.push(json!({ "value": value, "description": description, "score": score }));
        seen.push(value);
    }
    if out.is_empty() {
        return Err(ApiError::validation("add at least one classification"));
    }
    doc.insert(key("labels"), yaml(Value::Array(out))?);

    let passing = number_of("passingScore")
        .filter(|n| (0.0..=1.0).contains(n))
        .ok_or_else(|| ApiError::validation("the pass threshold is a number from 0 to 1"))?;
    let passing = if passing.fract() == 0.0 { json!(passing as i64) } else { json!(passing) };
    doc.insert(key("passingScore"), yaml(passing)?);
    let sample = number_of("samplingPct")
        .filter(|n| (0.0..=100.0).contains(n))
        .ok_or_else(|| ApiError::validation("the sample rate is a percentage from 0 to 100"))?
        .round();
    let sample = if sample == 1.0 { json!(0.01) } else { json!(sample as i64) };
    doc.insert(key("samplingRate"), yaml(sample)?);

    let model = text_of("model");
    if model.is_empty() {
        doc.remove("model");
    } else {
        doc.insert(key("model"), model.into());
    }
    let improve = body
        .get("selfImprovement")
        .is_some_and(|v| v.as_bool() == Some(true) || v.as_str() == Some("true"));
    if improve || doc.contains_key("selfImprovement") {
        doc.insert(key("selfImprovement"), improve.into());
    }
    let rubric = text_of("rubric");
    if rubric.is_empty() {
        return Err(ApiError::validation("judge instructions are required"));
    }

    let front = serde_yaml::to_string(&doc).map_err(|e| ApiError::internal(e.to_string()))?;
    super::defs::write(&factory.dir, &path, &format!("---\n{front}---\n{rubric}\n"))?;
    Ok(json!({ "saved": true, "path": path }))
}

pub fn detail(root: &Path, team: &str, slug: &str, judge: &str, worker: &str) -> Result<Value, ApiError> {
    crate::db::with(root, |c| {
        let factory_id = super::store::factory_id(c, team, slug).ok_or_else(|| {
            ApiError::not_found("factory_not_found", format!("factory '{slug}' not found"))
        })?;
        let row = by_slug(c, &factory_id, judge).ok_or_else(|| {
            ApiError::not_found("judge_not_found", format!("judge '{judge}' not found"))
        })?;
        let stats = stats(c, &factory_id, judge);
        let mut vs = judgements(c, &factory_id, judge);
        for v in &mut vs {
            let who = worker_of(c, v["sourceSession"].as_str().unwrap_or_default());
            let when = v["createdAt"]
                .as_str()
                .and_then(local)
                .map(|t| t.format("%-m/%-d at %-I:%M %p").to_string())
                .unwrap_or_default();
            let score = v["score"].as_f64().unwrap_or(0.0);
            let cost = money(v["cost"].as_f64().unwrap_or(0.0));
            let time = run_time(v["durationMs"].as_i64().unwrap_or(0));
            v["worker"] = json!(who);
            v["when"] = json!(when);
            v["scoreText"] = json!(if score.fract() == 0.0 { format!("{score:.1}") } else { format!("{score:.2}") });
            v["costText"] = json!(cost);
            v["runTime"] = json!(time);
        }
        let mut workers = names(&row, "workers");
        for v in &vs {
            let who = v["worker"].as_str().unwrap_or_default().to_string();
            if !who.is_empty() && !workers.contains(&who) {
                workers.push(who);
            }
        }
        if !worker.is_empty() {
            vs.retain(|v| v["worker"].as_str() == Some(worker));
        }
        let tree = tree_of(c, &factory_id);
        let defined: Vec<String> = tree
            .iter()
            .flat_map(|t| t.files.keys())
            .map(|path| super::grammar::classify(path))
            .filter(|(kind, _)| *kind == "worker")
            .map(|(_, slug)| slug.to_string())
            .collect();
        Ok(json!({
            "cost": money(stats["cost"].as_f64().unwrap_or(0.0)),
            "workers": workers,
            "worker": worker,
            "definedWorkers": defined,
            "judgeModel": crate::aigw::judge_model(),
            "trend": trend(&vs, 30),
            "candidates": candidates(c, &factory_id, &row, 5),
            "series": series(c, &factory_id, judge),
            "count": vs.len(),
            "stats": stats,
            "batch": batches()
                .lock()
                .ok()
                .and_then(|b| b.get(&batch_key(&factory_id, judge)).copied())
                .map(|(total, done)| json!({ "total": total, "done": done })),
            "judge": row,
            "judgements": vs,
        }))
    })?
}

pub fn record(
    root: &Path,
    factory_id: &str,
    judge_slug: &str,
    source_session: &str,
    judging_session: &str,
    result: &str,
    score: f64,
    classification: &str,
    passed: bool,
    cost: f64,
    duration_ms: i64,
) {
    let _ = crate::db::with(root, |c| {
        c.execute(
            "INSERT INTO judgements (factory_id, judge_slug, source_session, judging_session,
                                          result, score, classification, passed, cost_usd,
                                          duration_ms, created_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)
             ON CONFLICT (source_session, judge_slug) DO UPDATE SET
               judging_session = excluded.judging_session, result = excluded.result,
               score = excluded.score, classification = excluded.classification,
               passed = excluded.passed, cost_usd = excluded.cost_usd,
               duration_ms = excluded.duration_ms, created_at = excluded.created_at",
            rusqlite::params![
                factory_id,
                judge_slug,
                source_session,
                judging_session,
                result,
                score,
                classification,
                passed as i64,
                cost,
                duration_ms,
                now_iso()
            ],
        )
        .map_err(|e| e.to_string())
    });
}

fn transcript(c: &Connection, session: &str, limit: usize) -> String {
    let mut out = String::new();
    let Ok(mut stmt) = c.prepare(
        "SELECT role, content FROM nodes WHERE conversation_id = ?1
         AND role IN ('user','assistant') ORDER BY seq",
    ) else {
        return out;
    };
    let Ok(iter) = stmt.query_map([session], |r| {
        Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?))
    }) else {
        return out;
    };
    for (role, content) in iter.flatten() {
        out.push_str(&format!("{role}: {content}\n"));
    }
    if out.chars().count() > limit {
        let skip = out.chars().count() - limit;
        out = out.chars().skip(skip).collect();
    }
    out
}

/// Serialize a completed session (chat session, or one session of a cycle)
/// to markdown — the artifact a judge reads. User/assistant messages plus
/// tool calls and their results, with a small metadata header.
pub fn transcript_markdown(c: &Connection, session: &str, limit: usize) -> String {
    let meta = c
        .query_row(
            "SELECT COALESCE(title,''), COALESCE(agent,''), COALESCE(model,''), COALESCE(created_at,''), COALESCE(status,'')
             FROM conversation WHERE id = ?1",
            [session],
            |r| {
                Ok((
                    r.get::<_, String>(0)?,
                    r.get::<_, String>(1)?,
                    r.get::<_, String>(2)?,
                    r.get::<_, String>(3)?,
                    r.get::<_, String>(4)?,
                ))
            },
        )
        .unwrap_or_else(|_| (session.to_string(), String::new(), String::new(), String::new(), String::new()));
    let mut out = String::new();
    out.push_str(&format!("# {}\n\n", meta.0));
    out.push_str(&format!("- session: `{}`\n", session));
    out.push_str(&format!("- agent: `{}`\n", meta.1));
    out.push_str(&format!("- model: `{}`\n", meta.2));
    out.push_str(&format!("- created: {}\n", meta.3));
    out.push_str(&format!("- status: `{}`\n\n", meta.4));
    out.push_str("## Transcript\n\n");
    let Ok(mut stmt) = c.prepare(
        "SELECT role, kind, COALESCE(content,''), COALESCE(payload,''), COALESCE(tool_name,'')
         FROM nodes WHERE conversation_id = ?1
           AND (kind IN ('tool_call','tool_result')
                OR (kind = 'context_window' AND role IN ('user','assistant')))
         ORDER BY seq",
    ) else {
        return out;
    };
    let Ok(iter) = stmt.query_map([session], |r| {
        Ok((
            r.get::<_, Option<String>>(0)?,
            r.get::<_, String>(1)?,
            r.get::<_, String>(2)?,
            r.get::<_, String>(3)?,
            r.get::<_, String>(4)?,
        ))
    }) else {
        return out;
    };
    let truncate = |s: &str, cap: usize| -> String {
        if s.chars().count() <= cap {
            s.to_string()
        } else {
            let head: String = s.chars().take(cap).collect();
            format!("{head}\n… (truncated)")
        }
    };
    for (role, kind, content, payload, tool_name) in iter.flatten() {
        match kind.as_str() {
            "tool_call" => {
                let p = crate::db::parse_json(&payload);
                let name = p
                    .get("name")
                    .and_then(Value::as_str)
                    .unwrap_or(tool_name.as_str());
                let args = p.get("args").cloned().unwrap_or(Value::Null);
                out.push_str(&format!("### Tool call: `{name}`\n\n"));
                if !args.is_null() {
                    out.push_str("```json\n");
                    out.push_str(&truncate(&serde_json::to_string_pretty(&args).unwrap_or_default(), 1500));
                    out.push_str("\n```\n\n");
                }
            }
            "tool_result" => {
                let p = crate::db::parse_json(&payload);
                let name = p
                    .get("name")
                    .and_then(Value::as_str)
                    .unwrap_or(tool_name.as_str());
                let text = p
                    .get("text")
                    .and_then(Value::as_str)
                    .map(str::to_string)
                    .unwrap_or(content);
                out.push_str(&format!("**Tool result: `{name}`**\n\n"));
                out.push_str(&truncate(&text, 1000));
                out.push_str("\n\n");
            }
            _ => {
                let who = role.unwrap_or_default();
                let label = if who.eq_ignore_ascii_case("user") { "User" } else { "Assistant" };
                out.push_str(&format!("### {label}\n\n"));
                out.push_str(&truncate(content.trim(), 6000));
                out.push_str("\n\n");
            }
        }
    }
    if out.chars().count() > limit {
        let skip = out.chars().count() - limit;
        out = format!("… (truncated)\n{}", out.chars().skip(skip).collect::<String>());
    }
    out
}

/// Score one session with one judge: serialize the session to markdown,
/// prompt the judge model, return the score (0..1).
pub fn score_session(root: &Path, factory_id: &str, judge_slug: &str, session: &str) -> Result<f64, String> {
    let (judge, title, text) = crate::db::with(root, |c| -> Result<(Value, String, String), String> {
        let judge = by_slug(c, factory_id, judge_slug)
            .ok_or_else(|| format!("judge '{judge_slug}' is not defined"))?;
        let title: String = c
            .query_row("SELECT COALESCE(title, '') FROM conversation WHERE id = ?1", [session], |r| r.get(0))
            .unwrap_or_else(|_| session.to_string());
        let text = transcript_markdown(c, session, 12000);
        Ok((judge, title, text))
    })??;
    let slug = judge["slug"].as_str().unwrap_or(judge_slug);
    let flight = format!("benchjudge-{slug}-{session}");
    let v = ask_judge(&judge, &title, &text, &flight)?;
    Ok(v["score"].as_f64().unwrap_or(0.0))
}

const LEVELS: &[&str] = &["broken", "weak", "acceptable", "good", "excellent"];

fn judgement_questions(judge: &Value) -> Value {
    let mut criteria = serde_json::Map::new();
    for label in judge["labels"].as_array().cloned().unwrap_or_default() {
        if let Some(value) = label["value"].as_str() {
            let description = label["description"].as_str().unwrap_or_default();
            criteria.insert(value.to_string(), if description.is_empty() { Value::Null } else { json!(description) });
        }
    }
    if criteria.is_empty() {
        criteria.insert("pass".into(), Value::Null);
        criteria.insert("fail".into(), Value::Null);
    }
    let rubric = judge["rubric"].as_str().filter(|r| !r.trim().is_empty());
    let instructions = rubric.or(judge["description"].as_str()).unwrap_or("Classify this run.");
    json!({
        "classification": {
            "type": "choice",
            "instructions": instructions,
            "criteria": Value::Object(criteria),
        },
        "quality": {
            "type": "score",
            "instructions": "How good is the work this run produced?",
            "criteria": LEVELS,
        },
    })
}

fn label_score(judge: &Value, value: &str) -> Option<f64> {
    judge["labels"]
        .as_array()?
        .iter()
        .find(|l| l["value"].as_str() == Some(value))
        .and_then(|l| l["score"].as_f64())
}

fn label_description(judge: &Value, value: &str) -> String {
    judge["labels"]
        .as_array()
        .into_iter()
        .flatten()
        .find(|l| l["value"].as_str() == Some(value))
        .and_then(|l| l["description"].as_str())
        .unwrap_or_default()
        .to_string()
}

fn model_for(judge: &Value) -> String {
    let m = judge["model"].as_str().unwrap_or_default();
    let resolvable = m.contains(':') && m != "default";
    if resolvable {
        m.to_string()
    } else {
        crate::aigw::judge_model()
    }
}

fn ask_judge(judge: &Value, source_title: &str, text: &str, flight: &str) -> Result<Value, String> {
    let model = model_for(judge);
    let state = format!("Run: {source_title}\n\n{text}");
    let mut questions = judgement_questions(judge);
    let via = crate::aigw::model_via(&model);
    if via == agl::agent::DecisionVia::Llm {
        // agl's LLM decider lists a score question's `levels`; keep `criteria`
        // for the System One wire shape.
        for q in questions
            .as_object_mut()
            .into_iter()
            .flat_map(|m| m.values_mut())
            .filter_map(Value::as_object_mut)
        {
            if q.get("type").and_then(Value::as_str) == Some("score") {
                q.insert("levels".into(), json!(LEVELS));
            }
        }
    }
    let (model, answers, tokens) = match via {
        agl::agent::DecisionVia::SystemOne => {
            let body = json!({ "state": state, "questions": questions });
            let (model, out) = match crate::aigw::systemone(&model, flight, &format!("{flight}-turn"), &body) {
                Ok(out) => (model, out),
                Err(e) if e.contains("not a decision model") && model != crate::aigw::judge_model() => {
                    let fallback = crate::aigw::judge_model();
                    let out = crate::aigw::systemone(&fallback, flight, &format!("{flight}-turn"), &body)?;
                    (fallback, out)
                }
                Err(e) => return Err(e),
            };
            let tokens = out
                .pointer("/usage/input_tokens")
                .and_then(Value::as_u64)
                .unwrap_or(0);
            let answers = out.get("answers").cloned().unwrap_or(Value::Null);
            (model, answers, tokens)
        }
        agl::agent::DecisionVia::Llm => {
            let decision = crate::jobs::graph::Decision { model: model.clone(), via };
            let answers = decision
                .ask_flight(&state, &questions, flight, &format!("{flight}-turn"))
                .ok_or_else(|| format!("judge model {model} (llm) failed"))?;
            (model, answers, 0)
        }
    };
    let spend = crate::aigw::price_of(&model).cost(tokens, 0, 0);
    let classification = answers
        .pointer("/classification/choice")
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_string();
    let p = answers
        .pointer(&format!("/classification/probabilities/{classification}"))
        .and_then(Value::as_f64)
        .unwrap_or(0.0);
    let level = answers
        .pointer("/quality/score")
        .and_then(Value::as_f64)
        .unwrap_or(0.0);
    let span = (LEVELS.len() - 1) as f64;
    let score = label_score(judge, &classification).unwrap_or((level / span).clamp(0.0, 1.0));
    Ok(json!({
        "score": score,
        "classification": classification,
        "classificationP": p,
        "level": level,
        "cost": spend,
        "model": model,
        "inputTokens": tokens,
    }))
}

struct Job {
    factory_id: String,
    team_id: String,
    team: String,
    factory_slug: String,
    judge: Value,
    session: String,
    title: String,
    text: String,
}

fn prepare(root: &Path, team: &str, slug: &str, judge: &str, source: &str) -> Result<Job, ApiError> {
    crate::db::with(root, |c| -> Result<Job, ApiError> {
        let factory_id = super::store::factory_id(c, team, slug).ok_or_else(|| {
            ApiError::not_found("factory_not_found", format!("factory '{slug}' not found"))
        })?;
        let team_id: String = c
            .query_row("SELECT team_id FROM factories WHERE id = ?1", [&factory_id], |r| r.get(0))
            .unwrap_or_default();
        let row = by_slug(c, &factory_id, judge).ok_or_else(|| {
            ApiError::not_found("judge_not_found", format!("judge '{judge}' not found"))
        })?;
        let is_run: bool = c
            .query_row(&format!("SELECT {}", run_session_sql("?1")), [source], |r| r.get(0))
            .unwrap_or(false);
        let is_trial: bool = c
            .query_row(
                "SELECT EXISTS (SELECT 1 FROM benchmark_trials WHERE session_id = ?1)",
                [source],
                |r| r.get(0),
            )
            .unwrap_or(false);
        if !is_run && !is_trial {
            return Err(ApiError::validation("This session is not a factory run, so judges do not apply to it."));
        }
        let title: String = c
            .query_row("SELECT title FROM conversation WHERE id = ?1", [source], |r| r.get(0))
            .unwrap_or_else(|_| source.to_string());
        let text = transcript(c, source, 6000);
        Ok(Job {
            factory_id,
            team_id,
            team: team.to_string(),
            factory_slug: slug.to_string(),
            judge: row,
            session: source.to_string(),
            title,
            text,
        })
    })?
}

fn judging_prompt(judge: &Value, title: &str, text: &str) -> String {
    let slug = judge["slug"].as_str().unwrap_or_default();
    let rubric = judge["rubric"]
        .as_str()
        .filter(|r| !r.trim().is_empty())
        .or_else(|| judge["description"].as_str())
        .unwrap_or("Classify this run.");
    let mut out = format!("Judge the run \"{title}\" with judge `{slug}`.\n\n## Judge instructions\n{rubric}\n");
    if let Some(labels) = judge["labels"].as_array() {
        out.push_str("\n## Classifications\n");
        for label in labels {
            let value = label["value"].as_str().unwrap_or_default();
            let desc = label["description"].as_str().unwrap_or_default();
            out.push_str(&format!("- `{value}`: {desc}\n"));
        }
    }
    out.push_str(&format!("\n## Run transcript\n{text}"));
    out
}

fn create_judging_session(root: &Path, job: &Job, model: &str) -> Result<String, String> {
    let store = &crate::api::angela(0).state.store;
    let slug = job.judge["slug"].as_str().unwrap_or_default();
    let title = format!("Judge: {slug} · {}", job.title);
    let created = store
        .create(angela::session_store::NewSession {
            title: Some(title),
            model: Some(model.to_string()),
            ..Default::default()
        })
        .map_err(|e| e.to_string())?;
    let sid = created["id"].as_str().unwrap_or_default().to_string();
    if sid.is_empty() {
        return Err("the judging session was created without an id".to_string());
    }
    store.add_participant(
        &sid,
        "agent",
        "judge",
        Some("Judge"),
        None,
        Some(model),
        "",
        None,
        Some("member"),
    );
    let prompt = judging_prompt(&job.judge, &job.title, &job.text);
    let _ = store.append_event(
        &sid,
        angela::session_store::NewEvent::new(
            "context_window",
            json!({ "role": "user", "content": prompt, "from": "judge" }),
        ),
    );
    crate::db::with(root, |c| -> Result<(), String> {
        c.execute(
            "UPDATE conversation SET team = ?2, activity = ?3, model = ?4 WHERE id = ?1",
            rusqlite::params![sid, job.team, job.factory_slug, model],
        )
        .map_err(|e| e.to_string())?;
        super::store::attach_session(c, &job.factory_id, &job.team_id, &sid)?;
        Ok(())
    })??;
    crate::events::bump_sessions();
    Ok(sid)
}

fn judging_reply(judge: &Value, v: &Value) -> String {
    let classification = v["classification"].as_str().unwrap_or("unclassified");
    let score = v["score"].as_f64().unwrap_or(0.0);
    let passing = judge["passingScore"].as_f64().unwrap_or(0.8);
    let judgement = if score >= passing { "PASS" } else { "FAIL" };
    let desc = label_description(judge, classification);
    let mut out = format!("**{judgement}** `{classification}` — score {score:.2}\n");
    if !desc.is_empty() {
        out.push_str(&format!("\n{desc}"));
    }
    out
}

fn finish_judging_session(root: &Path, sid: &str, judge: &Value, v: &Value, duration_ms: i64) {
    let store = &crate::api::angela(0).state.store;
    let model = v["model"].as_str().unwrap_or_default();
    let input = v["inputTokens"].as_u64().unwrap_or(0);
    if !model.is_empty() {
        let _ = store.append_event(
            sid,
            angela::session_store::NewEvent::new(
                "gen_info",
                json!({
                    "model": model,
                    "prompt_tokens": input,
                    "completion_tokens": 0,
                    "total_tokens": input,
                    "duration_ms": duration_ms as f64,
                }),
            ),
        );
    }
    let _ = store.append_event(
        sid,
        angela::session_store::NewEvent::new(
            "context_window",
            json!({ "role": "assistant", "content": judging_reply(judge, v) }),
        ),
    );
    let _ = store.append_event(
        sid,
        angela::session_store::NewEvent::new("session", json!({ "kind": "turn_complete", "turn": 1 })),
    );
    let _ = crate::db::with(root, |c| -> Result<(), String> {
        c.execute("UPDATE conversation SET turns = 1, status = 'ready' WHERE id = ?1", [sid])
            .map_err(|e| e.to_string())?;
        Ok(())
    });
    crate::events::bump_sessions();
}

fn fail_judging_session(root: &Path, sid: &str, error: &str) {
    let store = &crate::api::angela(0).state.store;
    let _ = store.append_event(
        sid,
        angela::session_store::NewEvent::new(
            "error",
            json!({ "message": format!("Judging failed: {error}") }),
        ),
    );
    let _ = crate::db::with(root, |c| -> Result<(), String> {
        c.execute("UPDATE conversation SET turns = 1, status = 'error' WHERE id = ?1", [sid])
            .map_err(|e| e.to_string())?;
        Ok(())
    });
    crate::events::bump_sessions();
}

fn execute(root: &Path, job: Job) {
    let started = Instant::now();
    let slug = job.judge["slug"].as_str().unwrap_or_default().to_string();
    let flight = format!("judge-{slug}-{}", job.session);
    let model = model_for(&job.judge);
    let judging_session = match create_judging_session(root, &job, &model) {
        Ok(sid) => sid,
        Err(e) => {
            eprintln!("judge {slug}: could not create judging session: {e}");
            String::new()
        }
    };
    match ask_judge(&job.judge, &job.title, &job.text, &flight) {
        Ok(v) => {
            let score = v["score"].as_f64().unwrap_or(0.0);
            let passing = job.judge["passingScore"].as_f64().unwrap_or(0.8);
            let classification = v["classification"].as_str().unwrap_or_default();
            let result = format!(
                "{} ({:.2}) · quality {:.2}",
                if classification.is_empty() { "unclassified" } else { classification },
                v["classificationP"].as_f64().unwrap_or(0.0),
                score
            );
            let elapsed = started.elapsed().as_millis() as i64;
            if !judging_session.is_empty() {
                finish_judging_session(root, &judging_session, &job.judge, &v, elapsed);
            }
            record(
                root,
                &job.factory_id,
                &slug,
                &job.session,
                &judging_session,
                &result,
                score,
                classification,
                score >= passing,
                v["cost"].as_f64().unwrap_or(0.0),
                elapsed,
            );
        }
        Err(e) => {
            if !judging_session.is_empty() {
                fail_judging_session(root, &judging_session, &e);
            }
            eprintln!("judge {slug}: {e}");
        }
    }
}

pub fn judge(root: &Path, team: &str, slug: &str, judge: &str, source: &str) -> Result<Value, ApiError> {
    let job = prepare(root, team, slug, judge, source)?;
    let root = root.to_path_buf();
    std::thread::spawn(move || execute(&root, job));
    Ok(json!({ "queued": true, "judge": judge, "source": source }))
}

pub fn judge_session(root: &Path, team: &str, slug: &str, session: &str) -> Result<Value, ApiError> {
    let (applicable, worker) = crate::db::with(root, |c| {
        let factory_id = super::store::factory_id(c, team, slug).unwrap_or_default();
        let found: Vec<String> = rows(c, &factory_id)
            .into_iter()
            .filter(|s| s["enabled"].as_bool().unwrap_or(false) && in_scope(c, s, session))
            .filter_map(|s| s["slug"].as_str().map(str::to_string))
            .collect();
        (found, worker_of(c, session))
    })?;
    if applicable.is_empty() {
        return Err(ApiError::validation(if worker.is_empty() {
            "No judge in this factory applies to this session.".to_string()
        } else {
            format!("No judge in this factory applies to the {worker} worker.")
        }));
    }
    let jobs = applicable
        .iter()
        .map(|name| prepare(root, team, slug, name, session))
        .collect::<Result<Vec<Job>, ApiError>>()?;
    let root = root.to_path_buf();
    std::thread::spawn(move || {
        for job in jobs {
            execute(&root, job);
        }
    });
    Ok(json!({ "queued": true, "judges": applicable, "session": session }))
}

type Progress = std::sync::Mutex<std::collections::HashMap<String, (usize, usize)>>;

fn batches() -> &'static Progress {
    static BATCHES: std::sync::OnceLock<Progress> = std::sync::OnceLock::new();
    BATCHES.get_or_init(Default::default)
}

fn batch_key(factory_id: &str, judge: &str) -> String {
    format!("{factory_id}/{judge}")
}

fn flag(body: &Value, key: &str) -> bool {
    body.get(key).is_some_and(|v| v.as_bool() == Some(true) || v.as_str() == Some("true"))
}

const BATCH_LIMIT: usize = 500;

pub fn backfill(root: &Path, team: &str, slug: &str, body: &Value) -> Result<Value, ApiError> {
    let judge = body.get("judge").and_then(Value::as_str).unwrap_or_default().to_string();
    let day = |k: &str| {
        body.get(k)
            .and_then(Value::as_str)
            .and_then(|s| chrono::NaiveDate::parse_from_str(s, "%Y-%m-%d").ok())
            .ok_or_else(|| ApiError::validation("pick a start and an end date"))
    };
    let (from, to) = (day("from")?, day("to")?);
    if from > to {
        return Err(ApiError::validation("the start date is after the end date"));
    }
    let (rejudge, preview) = (flag(body, "rejudge"), flag(body, "preview"));
    let (factory_id, sessions) = crate::db::with(root, |c| -> Result<(String, Vec<(String, bool)>), ApiError> {
        let factory_id = super::store::factory_id(c, team, slug).ok_or_else(|| {
            ApiError::not_found("factory_not_found", format!("factory '{slug}' not found"))
        })?;
        let row = by_slug(c, &factory_id, &judge).ok_or_else(|| {
            ApiError::not_found("judge_not_found", format!("judge '{judge}' not found"))
        })?;
        let found: Vec<(String, String, bool)> = c
            .prepare(&format!(
                "SELECT sf.session_id, c.created_at,
                        EXISTS (SELECT 1 FROM judgements v
                                WHERE v.source_session = sf.session_id AND v.judge_slug = ?2)
                 FROM session_factory sf JOIN conversation c ON c.id = sf.session_id
                 WHERE sf.factory_id = ?1 AND c.status IN ('ready','error')
                   AND c.title NOT LIKE 'Judging:%' AND c.title NOT LIKE 'Judge:%' AND {}
                 ORDER BY c.created_at",
                run_session_sql("sf.session_id")
            ))
            .and_then(|mut st| {
                st.query_map(rusqlite::params![factory_id, judge], |r| {
                    Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?, r.get::<_, i64>(2)? != 0))
                })
                .map(|it| it.flatten().collect())
            })
            .unwrap_or_default();
        let sessions = found
            .into_iter()
            .filter(|(_, at, _)| local(at).is_some_and(|t| (from..=to).contains(&t.date_naive())))
            .filter(|(id, _, _)| in_scope(c, &row, id))
            .map(|(id, _, judged)| (id, judged))
            .collect();
        Ok((factory_id, sessions))
    })??;
    let judged = sessions.iter().filter(|s| s.1).count();
    let eligible: Vec<String> = sessions
        .iter()
        .filter(|s| rejudge || !s.1)
        .map(|s| s.0.clone())
        .collect();
    let summary = json!({ "total": sessions.len(), "judged": judged, "eligible": eligible.len() });
    if preview {
        return Ok(summary);
    }
    if eligible.is_empty() {
        return Ok(json!({ "queued": 0, "total": sessions.len(), "judged": judged, "eligible": 0 }));
    }
    if eligible.len() > BATCH_LIMIT {
        return Err(ApiError::validation(format!(
            "{} runs match; judge at most {BATCH_LIMIT} at a time by narrowing the dates",
            eligible.len()
        )));
    }
    let key = batch_key(&factory_id, &judge);
    if batches().lock().map(|b| b.contains_key(&key)).unwrap_or(false) {
        return Err(ApiError::validation("a batch for this judge is already running"));
    }
    let queued = eligible.len();
    batches().lock().unwrap().insert(key.clone(), (queued, 0));
    let (root, team, slug) = (root.to_path_buf(), team.to_string(), slug.to_string());
    std::thread::spawn(move || {
        for session in eligible {
            if let Ok(job) = prepare(&root, &team, &slug, &judge, &session) {
                execute(&root, job);
            }
            if let Some(p) = batches().lock().unwrap().get_mut(&key) {
                p.1 += 1;
            }
        }
        batches().lock().unwrap().remove(&key);
    });
    Ok(json!({ "queued": queued, "total": sessions.len(), "judged": judged, "eligible": queued }))
}

pub fn start(root: &Path) {
    let root = root.to_path_buf();
    std::thread::spawn(move || loop {
        std::thread::sleep(Duration::from_secs(60));
        sample_once(&root);
    });
}

fn sample_once(root: &Path) {
    let factories = crate::db::with(root, |c| super::store::list_factories(c, None)).unwrap_or_default();
    for factory in factories {
        if !factory["enabled"].as_bool().unwrap_or(false) {
            continue;
        }
        let factory_id = factory["id"].as_str().unwrap_or_default().to_string();
        let team = factory["teamSlug"].as_str().unwrap_or_default().to_string();
        let slug = factory["slug"].as_str().unwrap_or_default().to_string();
        let rows = crate::db::with(root, |c| {
                rows(c, &factory_id)
        })
        .unwrap_or_default();
        for row in rows {
            let slug_s = row["slug"].as_str().unwrap_or_default().to_string();
            let rate = row["samplingRate"].as_f64().unwrap_or(0.0);
            if !row["enabled"].as_bool().unwrap_or(false) || rate <= 0.0 {
                continue;
            }
            if roll() > rate {
                continue;
            }
            let candidate = crate::db::with(root, |c| {
                candidates(c, &factory_id, &row, 1)
                    .first()
                    .and_then(|v| v["sessionId"].as_str().map(str::to_string))
            })
            .unwrap_or_default();
            let Some(source) = candidate else { continue };
            let model = model_for(&row);
            if !crate::aigw::preset_running(&model) {
                continue;
            }
            let _ = judge(root, &team, &slug, &slug_s, &source);
        }
    }
}
