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

/// A scorer judges factory blueprint runs: the coordinator session and the
/// worker task sessions of a run that belongs to a factory. Benchmark,
/// self-improvement, job-pipeline and ordinary chat sessions are not runs —
/// they must never become candidates, be scored, or appear in verdict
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
    let defaults = factory.get("scorerDefaults").cloned().unwrap_or(Value::Null);
    let mut out = Vec::new();
    for (path, text) in tree.files.iter() {
        let (kind, slug) = super::grammar::classify(path);
        if kind != "scorer" {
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
         FROM scorer_verdicts WHERE factory_id = ?1 AND scorer_slug = ?2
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
                "verdicts": n,
                "passed": passed,
                "passRate": if n > 0 { passed as f64 / n as f64 } else { 0.0 },
                "avgScore": r.get::<_, f64>(2)?,
                "cost": r.get::<_, f64>(3)?,
                "lastAt": r.get::<_, String>(4)?,
            }))
        },
    )
    .unwrap_or_else(|_| json!({ "verdicts": 0, "passed": 0, "passRate": 0.0, "avgScore": 0.0, "cost": 0.0, "lastAt": "" }))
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
        Ok(json!({ "scorers": out, "count": out.len() }))
    })?
}

pub fn verdicts(c: &Connection, factory_id: &str, slug: &str) -> Vec<Value> {
    let sql = format!(
        "SELECT v.id, v.source_session, v.scoring_session, v.result, v.score, v.classification,
                v.passed, v.cost_usd, v.duration_ms, v.created_at,
                COALESCE((SELECT c.title FROM conversation c WHERE c.id = v.source_session), '')
         FROM scorer_verdicts v WHERE v.factory_id = ?1 AND v.scorer_slug = ?2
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
            "scoringSession": r.get::<_, String>(2)?,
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
         FROM scorer_verdicts WHERE factory_id = ?1 AND scorer_slug = ?2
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

/// Verdicts across every scorer of a factory — the "scoring sessions" a
/// foreman reads before proposing a change.
pub fn recent(
    root: &Path,
    team: &str,
    slug: &str,
    scorer: &str,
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
                "SELECT v.id, v.scorer_slug, v.source_session, v.result, v.score,
                        v.classification, v.passed, v.created_at,
                        COALESCE((SELECT t.title FROM conversation t
                                  WHERE t.id = v.source_session), '')
                 FROM scorer_verdicts v
                 WHERE v.factory_id = ?1
                   AND (?2 = '' OR v.scorer_slug = ?2)
                   AND (?3 = 0 OR v.passed = 0)
                   AND {}
                 ORDER BY v.created_at DESC LIMIT ?4",
                run_session_sql("v.source_session")
            ))
            .map_err(|e| ApiError::new(500, "db", e.to_string()))?;
        let rows: Vec<Value> = stmt
            .query_map(
                rusqlite::params![factory_id, scorer, failing_only as i64, limit],
                |r| {
                    Ok(json!({
                        "id": r.get::<_, i64>(0)?,
                        "scorer": r.get::<_, String>(1)?,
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
        Ok(json!({ "scoringSessions": rows, "count": rows.len() }))
    })?
}

pub fn read(root: &Path, team: &str, slug: &str, source: &str) -> Result<Value, ApiError> {
    crate::db::with(root, |c| {
        let factory_id = super::store::factory_id(c, team, slug).ok_or_else(|| {
            ApiError::not_found("factory_not_found", format!("factory '{slug}' not found"))
        })?;
        let mut stmt = c
            .prepare(
                "SELECT scorer_slug, result, score, classification, passed, created_at
                 FROM scorer_verdicts WHERE factory_id = ?1 AND source_session = ?2
                 ORDER BY created_at DESC",
            )
            .map_err(|e| ApiError::new(500, "db", e.to_string()))?;
        let verdicts: Vec<Value> = stmt
            .query_map(rusqlite::params![factory_id, source], |r| {
                Ok(json!({
                    "scorer": r.get::<_, String>(0)?,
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
            "verdicts": verdicts,
            "transcript": text,
        }))
    })?
}

pub fn detail(root: &Path, team: &str, slug: &str, scorer: &str) -> Result<Value, ApiError> {
    crate::db::with(root, |c| {
        let factory_id = super::store::factory_id(c, team, slug).ok_or_else(|| {
            ApiError::not_found("factory_not_found", format!("factory '{slug}' not found"))
        })?;
        let row = by_slug(c, &factory_id, scorer).ok_or_else(|| {
            ApiError::not_found("scorer_not_found", format!("scorer '{scorer}' not found"))
        })?;
        let vs = verdicts(c, &factory_id, scorer);
        let stats = stats(c, &factory_id, scorer);
        let candidates = c
            .prepare(&format!(
                "SELECT sf.session_id, c.title FROM session_factory sf
                 JOIN conversation c ON c.id = sf.session_id
                 WHERE sf.factory_id = ?1 AND c.status IN ('ready','error')
                   AND c.title NOT LIKE 'Scoring:%'
                   AND {}
                   AND NOT EXISTS (SELECT 1 FROM scorer_verdicts v
                                   WHERE v.source_session = sf.session_id AND v.scorer_slug = ?2)
                 ORDER BY c.updated_at DESC LIMIT 5",
                run_session_sql("sf.session_id")
            ))
            .and_then(|mut st| {
                st.query_map(rusqlite::params![factory_id, scorer], |r| {
                    Ok(json!({
                        "sessionId": r.get::<_, String>(0)?,
                        "title": r.get::<_, String>(1)?,
                    }))
                })
                .map(|it| it.flatten().collect::<Vec<Value>>())
            })
            .unwrap_or_default();
        let pts = series(c, &factory_id, scorer);
        Ok(json!({
            "scorer": row,
            "stats": stats,
            "verdicts": vs,
            "candidates": candidates,
            "series": pts,
            "count": vs.len(),
        }))
    })?
}

pub fn record(
    root: &Path,
    factory_id: &str,
    scorer_slug: &str,
    source_session: &str,
    scoring_session: &str,
    result: &str,
    score: f64,
    classification: &str,
    passed: bool,
    cost: f64,
    duration_ms: i64,
) {
    let _ = crate::db::with(root, |c| {
        c.execute(
            "INSERT INTO scorer_verdicts (factory_id, scorer_slug, source_session, scoring_session,
                                          result, score, classification, passed, cost_usd,
                                          duration_ms, created_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)
             ON CONFLICT (source_session, scorer_slug) DO UPDATE SET
               scoring_session = excluded.scoring_session, result = excluded.result,
               score = excluded.score, classification = excluded.classification,
               passed = excluded.passed, cost_usd = excluded.cost_usd,
               duration_ms = excluded.duration_ms, created_at = excluded.created_at",
            rusqlite::params![
                factory_id,
                scorer_slug,
                source_session,
                scoring_session,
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

const LEVELS: &[&str] = &["broken", "weak", "acceptable", "good", "excellent"];

fn verdict_questions(scorer: &Value) -> Value {
    let mut criteria = serde_json::Map::new();
    for label in scorer["labels"].as_array().cloned().unwrap_or_default() {
        if let Some(value) = label["value"].as_str() {
            let description = label["description"].as_str().unwrap_or_default();
            criteria.insert(value.to_string(), if description.is_empty() { Value::Null } else { json!(description) });
        }
    }
    if criteria.is_empty() {
        criteria.insert("pass".into(), Value::Null);
        criteria.insert("fail".into(), Value::Null);
    }
    let rubric = scorer["rubric"].as_str().filter(|r| !r.trim().is_empty());
    let instructions = rubric.or(scorer["description"].as_str()).unwrap_or("Classify this run.");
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

fn label_score(scorer: &Value, value: &str) -> Option<f64> {
    scorer["labels"]
        .as_array()?
        .iter()
        .find(|l| l["value"].as_str() == Some(value))
        .and_then(|l| l["score"].as_f64())
}

fn judge(scorer: &Value, source_title: &str, text: &str, flight: &str) -> Result<Value, String> {
    let model = {
        let m = scorer["model"].as_str().unwrap_or_default();
        let resolvable = m.contains(':') && m != "default";
        if resolvable {
            m.to_string()
        } else {
            crate::aigw::scorer_model()
        }
    };
    let state = format!("Run: {source_title}\n\n{text}");
    let body = json!({ "state": state, "questions": verdict_questions(scorer) });
    let (model, out) = match crate::aigw::systemone(&model, flight, &format!("{flight}-turn"), &body) {
        Ok(out) => (model, out),
        Err(e) if e.contains("not a decision model") && model != crate::aigw::scorer_model() => {
            let fallback = crate::aigw::scorer_model();
            let out = crate::aigw::systemone(&fallback, flight, &format!("{flight}-turn"), &body)?;
            (fallback, out)
        }
        Err(e) => return Err(e),
    };
    let tokens = out
        .pointer("/usage/input_tokens")
        .and_then(Value::as_u64)
        .unwrap_or(0);
    let spend = crate::aigw::price_of(&model).cost(tokens, 0, 0);
    let answers = out.get("answers").cloned().unwrap_or(Value::Null);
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
    let score = label_score(scorer, &classification).unwrap_or((level / span).clamp(0.0, 1.0));
    Ok(json!({
        "score": score,
        "classification": classification,
        "classificationP": p,
        "level": level,
        "cost": spend,
    }))
}

pub fn score(root: &Path, team: &str, slug: &str, scorer: &str, source: &str) -> Result<Value, ApiError> {
    let (factory_id, scorer_row, source_title, text) = crate::db::with(root, |c| -> Result<(String, Value, String, String), ApiError> {
        let factory_id = super::store::factory_id(c, team, slug).ok_or_else(|| {
            ApiError::not_found("factory_not_found", format!("factory '{slug}' not found"))
        })?;
        let row = by_slug(c, &factory_id, scorer).ok_or_else(|| {
            ApiError::not_found("scorer_not_found", format!("scorer '{scorer}' not found"))
        })?;
        let is_run: bool = c
            .query_row(
                &format!("SELECT EXISTS ({})", run_session_sql("?1")),
                [source],
                |r| r.get(0),
            )
            .unwrap_or(false);
        if !is_run {
            return Err(ApiError::validation(format!(
                "session '{source}' is not a factory run session"
            )));
        }
        let title: String = c
            .query_row("SELECT title FROM conversation WHERE id = ?1", [source], |r| r.get(0))
            .unwrap_or_else(|_| source.to_string());
        let text = transcript(c, source, 6000);
        Ok((factory_id, row, title, text))
    })??;
    let root = root.to_path_buf();
    let source_session = source.to_string();
    let label = scorer.to_string();
    std::thread::spawn(move || {
        let started = Instant::now();
        let flight = format!(
            "scorer-{}-{}",
            scorer_row["slug"].as_str().unwrap_or_default(),
            source_session
        );
        match judge(&scorer_row, &source_title, &text, &flight) {
            Ok(v) => {
                let score = v["score"].as_f64().unwrap_or(0.0);
                let passing = scorer_row["passingScore"].as_f64().unwrap_or(0.8);
                let classification = v["classification"].as_str().unwrap_or_default();
                let result = format!(
                    "{} ({:.2}) · quality {:.2}",
                    if classification.is_empty() { "unclassified" } else { classification },
                    v["classificationP"].as_f64().unwrap_or(0.0),
                    score
                );
                record(
                    &root,
                    &factory_id,
                    scorer_row["slug"].as_str().unwrap_or_default(),
                    &source_session,
                    "",
                    &result,
                    score,
                    classification,
                    score >= passing,
                    v["cost"].as_f64().unwrap_or(0.0),
                    started.elapsed().as_millis() as i64,
                );
            }
            Err(e) => eprintln!("scorer {label}: {e}"),
        }
    });
    Ok(json!({ "queued": true, "scorer": scorer, "source": source }))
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
        for scorer in rows {
            let slug_s = scorer["slug"].as_str().unwrap_or_default().to_string();
            let rate = scorer["samplingRate"].as_f64().unwrap_or(0.0);
            if !scorer["enabled"].as_bool().unwrap_or(false) || rate <= 0.0 {
                continue;
            }
            if roll() > rate {
                continue;
            }
            let candidate = crate::db::with(root, |c| {
                c.query_row(
                    &format!(
                        "SELECT sf.session_id, c.title FROM session_factory sf
                         JOIN conversation c ON c.id = sf.session_id
                         WHERE sf.factory_id = ?1 AND c.status IN ('ready','error')
                           AND c.title NOT LIKE 'Scoring:%'
                           AND {}
                           AND NOT EXISTS (SELECT 1 FROM scorer_verdicts v
                                           WHERE v.source_session = sf.session_id
                                             AND v.scorer_slug = ?2)
                         ORDER BY c.updated_at DESC LIMIT 1",
                        run_session_sql("sf.session_id")
                    ),
                    rusqlite::params![factory_id, slug_s],
                    |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)),
                )
                .ok()
            })
            .unwrap_or_default();
            let Some((source, _)) = candidate else { continue };
            let model = {
                let m = scorer["model"].as_str().unwrap_or_default();
                let resolvable = m.contains(':') && m != "default";
                if resolvable { m.to_string() } else { crate::aigw::scorer_model() }
            };
            if !crate::aigw::preset_running(&model) {
                continue;
            }
            let _ = score(root, &team, &slug, &slug_s, &source);
        }
    }
}
