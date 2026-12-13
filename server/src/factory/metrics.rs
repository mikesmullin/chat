use std::path::Path;

use rusqlite::Connection;
use serde_json::{json, Value};

use crate::err::ApiError;

fn days(range: &str) -> i64 {
    match range.trim() {
        "7d" => 7,
        "30d" => 30,
        "90d" => 90,
        _ => 90,
    }
}

fn cutoff(range: &str) -> String {
    let d = days(range);
    let now = chrono::Utc::now() - chrono::Duration::days(d);
    now.to_rfc3339_opts(chrono::SecondsFormat::Millis, true)
}

/// Agent-turn spend: every generated node carries its token counts and the
/// model that produced them, so cost is `tokens × aigw price` per model.
fn turn_spend(c: &Connection, factory_id: &str, since: &str) -> Vec<Value> {
    let Ok(mut stmt) = c.prepare(
        "SELECT COALESCE(json_extract(n.payload, '$.model'), '') AS model,
                COALESCE(SUM(n.gen_prompt_tokens), 0),
                COALESCE(SUM(n.gen_completion_tokens), 0),
                COUNT(*)
         FROM nodes n
         JOIN session_factory sf ON sf.session_id = n.conversation_id
         WHERE sf.factory_id = ?1 AND n.created_at >= ?2
           AND (n.gen_prompt_tokens IS NOT NULL OR n.gen_completion_tokens IS NOT NULL)
         GROUP BY model",
    ) else {
        return Vec::new();
    };
    let Ok(iter) = stmt.query_map(rusqlite::params![factory_id, since], |r| {
        Ok(json!({
            "model": r.get::<_, String>(0)?,
            "inputTokens": r.get::<_, i64>(1)?,
            "outputTokens": r.get::<_, i64>(2)?,
            "turns": r.get::<_, i64>(3)?,
        }))
    }) else {
        return Vec::new();
    };
    iter.flatten()
        .map(|mut row| {
            let model = row["model"].as_str().unwrap_or_default().to_string();
            let price = crate::aigw::price_of(&model);
            let input = row["inputTokens"].as_u64().unwrap_or(0);
            let output = row["outputTokens"].as_u64().unwrap_or(0);
            let spend = price.cost(input, output, 0);
            if let Some(obj) = row.as_object_mut() {
                obj.insert("spend".into(), json!(spend));
            }
            row
        })
        .collect()
}

fn daily_turns(c: &Connection, factory_id: &str, since: &str) -> Vec<Value> {
    let Ok(mut stmt) = c.prepare(
        "SELECT substr(n.created_at, 1, 10) AS day,
                COALESCE(json_extract(n.payload, '$.model'), '') AS model,
                COALESCE(SUM(n.gen_prompt_tokens), 0),
                COALESCE(SUM(n.gen_completion_tokens), 0)
         FROM nodes n
         JOIN session_factory sf ON sf.session_id = n.conversation_id
         WHERE sf.factory_id = ?1 AND n.created_at >= ?2
           AND (n.gen_prompt_tokens IS NOT NULL OR n.gen_completion_tokens IS NOT NULL)
         GROUP BY day, model ORDER BY day",
    ) else {
        return Vec::new();
    };
    let Ok(iter) = stmt.query_map(rusqlite::params![factory_id, since], |r| {
        Ok((
            r.get::<_, String>(0)?,
            r.get::<_, String>(1)?,
            r.get::<_, i64>(2)?,
            r.get::<_, i64>(3)?,
        ))
    }) else {
        return Vec::new();
    };
    iter.flatten()
        .map(|(day, model, input, output)| {
            let price = crate::aigw::price_of(&model);
            json!({
                "day": day,
                "model": model,
                "spend": price.cost(input.max(0) as u64, output.max(0) as u64, 0),
            })
        })
        .collect()
}

fn verdicts(c: &Connection, factory_id: &str, since: &str) -> Value {
    c.query_row(
        "SELECT COUNT(*), COALESCE(SUM(passed), 0), COALESCE(SUM(cost_usd), 0),
                COALESCE(AVG(score), 0)
         FROM scorer_verdicts WHERE factory_id = ?1 AND created_at >= ?2",
        rusqlite::params![factory_id, since],
        |r| {
            let n: i64 = r.get(0)?;
            let passed: i64 = r.get(1)?;
            Ok(json!({
                "verdicts": n,
                "passed": passed,
                "passRate": if n > 0 { passed as f64 / n as f64 } else { 0.0 },
                "spend": r.get::<_, f64>(2)?,
                "avgScore": r.get::<_, f64>(3)?,
            }))
        },
    )
    .unwrap_or_else(|_| json!({ "verdicts": 0, "passed": 0, "passRate": 0.0, "spend": 0.0, "avgScore": 0.0 }))
}

fn benchmarks(c: &Connection, factory_id: &str, since: &str) -> Value {
    c.query_row(
        "SELECT COUNT(DISTINCT r.id), COALESCE(SUM(res.cost_usd), 0)
         FROM benchmark_runs r LEFT JOIN benchmark_results res ON res.run_id = r.id
         WHERE r.factory_id = ?1 AND r.started_at >= ?2",
        rusqlite::params![factory_id, since],
        |r| {
            Ok(json!({
                "runs": r.get::<_, i64>(0)?,
                "spend": r.get::<_, f64>(1)?,
            }))
        },
    )
    .unwrap_or_else(|_| json!({ "runs": 0, "spend": 0.0 }))
}

fn runs(c: &Connection, factory_id: &str, since: &str) -> Value {
    c.query_row(
        "SELECT COUNT(DISTINCT sf.session_id)
         FROM session_factory sf JOIN conversation c ON c.id = sf.session_id
         WHERE sf.factory_id = ?1 AND c.created_at >= ?2",
        rusqlite::params![factory_id, since],
        |r| Ok(json!({ "sessions": r.get::<_, i64>(0)? })),
    )
    .unwrap_or_else(|_| json!({ "sessions": 0 }))
}

fn scorers(c: &Connection, factory_id: &str, since: &str) -> Vec<Value> {
    let Ok(mut stmt) = c.prepare(
        "SELECT v.scorer_slug, COUNT(*), COALESCE(SUM(v.passed), 0),
                COALESCE(AVG(v.score), 0), COALESCE(SUM(v.cost_usd), 0)
         FROM scorer_verdicts v WHERE v.factory_id = ?1 AND v.created_at >= ?2
         GROUP BY v.scorer_slug ORDER BY v.scorer_slug",
    ) else {
        return Vec::new();
    };
    let Ok(iter) = stmt.query_map(rusqlite::params![factory_id, since], |r| {
        let n: i64 = r.get(1)?;
        let passed: i64 = r.get(2)?;
        Ok(json!({
            "scorer": r.get::<_, String>(0)?,
            "verdicts": n,
            "passRate": if n > 0 { passed as f64 / n as f64 } else { 0.0 },
            "avgScore": r.get::<_, f64>(3)?,
            "spend": r.get::<_, f64>(4)?,
        }))
    }) else {
        return Vec::new();
    };
    iter.flatten().collect()
}

fn background(c: &Connection, factory_id: &str, since: &str) -> Value {
    let suggestions: i64 = c
        .query_row(
            "SELECT COUNT(*) FROM improvement_suggestions WHERE factory_id = ?1 AND created_at >= ?2",
            rusqlite::params![factory_id, since],
            |r| r.get(0),
        )
        .unwrap_or(0);
    json!({ "suggestions": suggestions })
}

pub fn summary(root: &Path, team: &str, slug: &str, range: &str) -> Result<Value, ApiError> {
    crate::db::with(root, |c| {
        let factory_id = super::store::factory_id(c, team, slug).ok_or_else(|| {
            ApiError::not_found("factory_not_found", format!("factory '{slug}' not found"))
        })?;
        let since = cutoff(range);
        let turns = turn_spend(c, &factory_id, &since);
        let verdicts = verdicts(c, &factory_id, &since);
        let bench = benchmarks(c, &factory_id, &since);
        let runs = runs(c, &factory_id, &since);
        let bg = background(c, &factory_id, &since);

        let turn_total: f64 = turns.iter().filter_map(|t| t["spend"].as_f64()).sum();
        let verdict_spend = verdicts["spend"].as_f64().unwrap_or(0.0);
        let bench_spend = bench["spend"].as_f64().unwrap_or(0.0);
        let tokens_in: i64 = turns.iter().filter_map(|t| t["inputTokens"].as_i64()).sum();
        let tokens_out: i64 = turns.iter().filter_map(|t| t["outputTokens"].as_i64()).sum();

        let mut model_spend: std::collections::BTreeMap<String, f64> = Default::default();
        for t in &turns {
            let model = t["model"].as_str().unwrap_or_default().to_string();
            *model_spend.entry(model).or_default() += t["spend"].as_f64().unwrap_or(0.0);
        }
        *model_spend.entry("local:h2o-lightning-4b".into()).or_default() += verdict_spend;
        let mut by_model: Vec<Value> = turns
            .iter()
            .map(|t| {
                json!({
                    "model": t["model"],
                    "spend": t["spend"],
                    "inputTokens": t["inputTokens"],
                    "outputTokens": t["outputTokens"],
                    "turns": t["turns"],
                })
            })
            .chain(if verdict_spend > 0.0 {
                vec![json!({
                    "model": crate::aigw::scorer_model(),
                    "spend": verdict_spend,
                    "inputTokens": 0,
                    "outputTokens": 0,
                    "turns": verdicts["verdicts"],
                })]
            } else {
                Vec::new()
            })
            .collect();

        let mut bench_by_model: std::collections::BTreeMap<String, f64> = Default::default();
        if let Ok(mut stmt) = c.prepare(
            "SELECT res.config, COALESCE(SUM(res.cost_usd), 0)
             FROM benchmark_results res JOIN benchmark_runs r ON r.id = res.run_id
             WHERE r.factory_id = ?1 AND r.started_at >= ?2 GROUP BY res.config",
        ) {
            if let Ok(iter) = stmt.query_map(rusqlite::params![factory_id, since], |r| {
                Ok((r.get::<_, String>(0)?, r.get::<_, f64>(1)?))
            }) {
                for (config, spend) in iter.flatten() {
                    *bench_by_model.entry(config).or_default() += spend;
                }
            }
        }
        for (model, spend) in bench_by_model {
            if spend <= 0.0 {
                continue;
            }
            match by_model.iter_mut().find(|m| m["model"].as_str() == Some(model.as_str())) {
                Some(existing) => {
                    let total = existing["spend"].as_f64().unwrap_or(0.0) + spend;
                    if let Some(obj) = existing.as_object_mut() {
                        obj.insert("spend".into(), json!(total));
                    }
                }
                None => by_model.push(json!({
                    "model": model,
                    "spend": spend,
                    "inputTokens": 0,
                    "outputTokens": 0,
                    "turns": 0,
                })),
            }
        }

        // Per-day series: spend (all three sources) and the verdict pass rate.
        let mut daily: std::collections::BTreeMap<String, (f64, f64, i64)> = Default::default();
        let mut spend_by_day: Vec<Value> = Vec::new();
        for t in daily_turns(c, &factory_id, &since) {
            let day = t["day"].as_str().unwrap_or_default().to_string();
            let spend = t["spend"].as_f64().unwrap_or(0.0);
            daily.entry(day.clone()).or_default().0 += spend;
            if spend > 0.0 {
                spend_by_day.push(t);
            }
        }
        let verdict_days: Vec<(String, f64, i64, i64)> = c
            .prepare(
                "SELECT substr(created_at, 1, 10), COALESCE(SUM(cost_usd), 0), COUNT(*),
                        COALESCE(SUM(passed), 0)
                 FROM scorer_verdicts WHERE factory_id = ?1 AND created_at >= ?2 GROUP BY 1",
            )
            .map(|mut stmt| {
                stmt.query_map(rusqlite::params![factory_id, since], |r| {
                    Ok((
                        r.get::<_, String>(0)?,
                        r.get::<_, f64>(1)?,
                        r.get::<_, i64>(2)?,
                        r.get::<_, i64>(3)?,
                    ))
                })
                .map(|it| it.flatten().collect::<Vec<_>>())
                .unwrap_or_default()
            })
            .unwrap_or_default();
        {
            for (day, spend, n, passed) in verdict_days {
                let e = daily.entry(day.clone()).or_default();
                e.0 += spend;
                e.1 += passed as f64;
                e.2 += n;
                if spend > 0.0 {
                    spend_by_day.push(json!({
                        "day": day,
                        "model": crate::aigw::scorer_model(),
                        "spend": spend,
                    }));
                }
            }
        }
        if let Ok(mut stmt) = c.prepare(
            "SELECT substr(r.started_at, 1, 10), res.config, COALESCE(SUM(res.cost_usd), 0)
             FROM benchmark_results res JOIN benchmark_runs r ON r.id = res.run_id
             WHERE r.factory_id = ?1 AND r.started_at >= ?2 GROUP BY 1, 2",
        ) {
            if let Ok(iter) = stmt.query_map(rusqlite::params![factory_id, since], |r| {
                Ok((
                    r.get::<_, String>(0)?,
                    r.get::<_, String>(1)?,
                    r.get::<_, f64>(2)?,
                ))
            }) {
                for (day, config, spend) in iter.flatten() {
                    daily.entry(day.clone()).or_default().0 += spend;
                    if spend > 0.0 {
                        spend_by_day.push(json!({ "day": day, "model": config, "spend": spend }));
                    }
                }
            }
        }
        let series: Vec<Value> = daily
            .into_iter()
            .map(|(day, (spend, passed, n))| {
                json!({
                    "label": day,
                    "passRate": if n > 0 { passed / n as f64 } else { 0.0 },
                    "cost": spend,
                    "n": n,
                })
            })
            .collect();

        let total_spend = turn_total + verdict_spend + bench_spend;
        Ok(json!({
            "range": range,
            "since": since,
            "totals": {
                "spend": total_spend,
                "agentSpend": turn_total,
                "scoringSpend": verdict_spend,
                "benchmarkSpend": bench_spend,
                "inputTokens": tokens_in,
                "outputTokens": tokens_out,
                "sessions": runs["sessions"],
                "verdicts": verdicts["verdicts"],
                "passRate": verdicts["passRate"],
                "avgScore": verdicts["avgScore"],
                "benchmarkRuns": bench["runs"],
                "suggestions": bg["suggestions"],
            },
            "byModel": by_model,
            "spendByDay": spend_by_day,
            "series": series,
            "scorers": scorers(c, &factory_id, &since),
            "background": {
                "scoring": verdict_spend,
                "benchmarking": bench_spend,
                "selfImprovement": turn_spend_of(c, &factory_id, &since),
            },
        }))
    })?
}

fn turn_spend_of(c: &Connection, factory_id: &str, since: &str) -> f64 {
    let Ok(mut stmt) = c.prepare(
        "SELECT COALESCE(SUM(n.gen_prompt_tokens), 0), COALESCE(SUM(n.gen_completion_tokens), 0),
                COALESCE(json_extract(n.payload, '$.model'), '')
         FROM nodes n JOIN session_factory sf ON sf.session_id = n.conversation_id
         JOIN conversation cv ON cv.id = sf.session_id
         WHERE sf.factory_id = ?1 AND n.created_at >= ?2 AND cv.title LIKE 'Self-improvement:%'
         GROUP BY 3",
    ) else {
        return 0.0;
    };
    let Ok(iter) = stmt.query_map(rusqlite::params![factory_id, since], |r| {
        Ok((
            r.get::<_, i64>(0)?,
            r.get::<_, i64>(1)?,
            r.get::<_, String>(2)?,
        ))
    }) else {
        return 0.0;
    };
    iter.flatten()
        .map(|(input, output, model)| {
            crate::aigw::price_of(&model)
                .cost(input.max(0) as u64, output.max(0) as u64, 0)
        })
        .sum()
}
