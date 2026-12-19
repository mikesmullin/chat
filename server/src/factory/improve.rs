use std::path::Path;

use serde_json::{json, Map, Value};

use crate::err::ApiError;

use super::agent_tool;

/// How many failing judgements the evidence embeds, and the per-run transcript
/// tail and total character budget for the markdown.
const EVIDENCE_MAX: usize = 20;
const TRANSCRIPT_TAIL: usize = 1500;
const EVIDENCE_BUDGET: usize = 30_000;

fn settings_row(c: &rusqlite::Connection, factory_id: &str) -> String {
    c.query_row(
        "SELECT agent FROM si_settings WHERE factory_id = ?1",
        [factory_id],
        |r| r.get::<_, String>(0),
    )
    .unwrap_or_default()
}

pub fn settings_get(root: &Path, team: &str, slug: &str) -> Result<Value, ApiError> {
    crate::db::with(root, |c| {
        let factory_id = super::store::factory_id(c, team, slug).ok_or_else(|| {
            ApiError::not_found("factory_not_found", format!("factory '{slug}' not found"))
        })?;
        Ok(json!({ "agent": settings_row(c, &factory_id) }))
    })?
}

pub fn settings_set(root: &Path, team: &str, slug: &str, agent: &str) -> Result<Value, ApiError> {
    let agent = agent.trim().to_string();
    if agent.is_empty() {
        return Err(ApiError::validation("an SI agent name is required"));
    }
    crate::db::with(root, |c| {
        let factory_id = super::store::factory_id(c, team, slug).ok_or_else(|| {
            ApiError::not_found("factory_not_found", format!("factory '{slug}' not found"))
        })?;
        c.execute(
            "INSERT INTO si_settings (factory_id, agent, updated_at) VALUES (?1, ?2, ?3)
             ON CONFLICT (factory_id) DO UPDATE SET agent = excluded.agent, updated_at = excluded.updated_at",
            rusqlite::params![factory_id, agent, crate::db::now_iso()],
        )
        .map_err(|e| ApiError::internal(e.to_string()))?;
        Ok(json!({ "agent": agent }))
    })?
}

/// The failing judgements of the SI-enabled judges, serialized to markdown:
/// judge, score, classification, result, the judged run, and a capped tail of
/// its transcript so the analyst sees what the worker actually did.
fn evidence(c: &rusqlite::Connection, factory_id: &str) -> (String, usize) {
    let si: Vec<String> = super::judges::rows(c, factory_id)
        .into_iter()
        .filter(|j| j["selfImprovement"].as_bool().unwrap_or(false))
        .filter_map(|j| j["slug"].as_str().map(str::to_string))
        .collect();
    if si.is_empty() {
        return ("_No judges are marked `selfImprovement: true` — nothing to analyse._".into(), 0);
    }
    let mut out = String::new();
    let mut total = 0usize;
    let mut count = 0usize;
    let placeholders = si.iter().map(|_| "?").collect::<Vec<_>>().join(", ");
    let sql = format!(
        "SELECT v.judge_slug, v.score, v.classification, v.result, v.source_session, v.created_at,
                COALESCE((SELECT t.title FROM conversation t WHERE t.id = v.source_session), '')
         FROM judgements v
         WHERE v.factory_id = ?1 AND v.passed = 0 AND v.judge_slug IN ({placeholders})
         ORDER BY v.created_at DESC LIMIT {EVIDENCE_MAX}"
    );
    let mut params: Vec<String> = vec![factory_id.to_string()];
    params.extend(si.iter().cloned());
    let Ok(mut stmt) = c.prepare(&sql) else {
        return ("_could not read judgements_".into(), 0);
    };
    let rows: Vec<(String, f64, String, String, String, String, String)> = stmt
        .query_map(rusqlite::params_from_iter(params.iter()), |r| {
            Ok((
                r.get(0)?,
                r.get(1)?,
                r.get(2)?,
                r.get(3)?,
                r.get(4)?,
                r.get(5)?,
                r.get(6)?,
            ))
        })
        .map(|i| i.flatten().collect())
        .unwrap_or_default();
    for (judge, score, classification, result, session, created, title) in rows {
        count += 1;
        let tail = super::judges::transcript_markdown(c, &session, TRANSCRIPT_TAIL);
        let block = format!(
            "### {judge} · score {score:.2} · {classification} · {created}\n\
             - run: `{session}` — {title}\n\
             - judge result: {result}\n\n{tail}\n\n"
        );
        if total + block.len() > EVIDENCE_BUDGET {
            out.push_str("_…evidence truncated to budget._\n");
            break;
        }
        out.push_str(&block);
        total += block.len();
    }
    (out, count)
}

fn prompt(slug: &str, evidence: &str, failing: usize) -> String {
    format!(
        "You are the self-improvement analyst for factory `{slug}`.\n\n\
         Study the failing judgements below and file concrete suggestions with \
         `chat__si_suggest(problem, solution)`: the `problem` you found, naming \
         the failing judgements behind it, and the `solution` — the concrete \
         change that fixes it. Prefer a few specific suggestions over many \
         vague ones. When you have filed them, answer with a two-line summary \
         and stop.\n\n\
         ## Failing judgements ({failing})\n\n{evidence}"
    )
}

fn dispatch(session_id: &str, content: String) {
    let session_id = session_id.to_string();
    std::thread::spawn(move || {
        let server = crate::api::angela(0);
        struct Sink;
        impl angela::http::ResponseSink for Sink {
            fn json(&mut self, _status: u16, _body: &Value) {}
            fn begin_ndjson(&mut self) {}
            fn row(&mut self, _value: &Value) -> bool {
                true
            }
            fn end(&mut self) {}
        }
        let req = angela::http::Request {
            method: "POST".to_string(),
            path: "/api/chat".to_string(),
            query: String::new(),
            headers: Default::default(),
            body: serde_json::to_vec(&json!({
                "content": content,
                "sessionId": session_id,
                "tabId": "self-improvement",
            }))
            .unwrap_or_default(),
        };
        let mut sink = Sink;
        server.dispatch(&req, &mut sink);
    });
}

fn seat(session: &str, agent: &str) {
    let server = crate::api::angela(0);
    struct Sink;
    impl angela::http::ResponseSink for Sink {
        fn json(&mut self, _status: u16, _body: &Value) {}
        fn begin_ndjson(&mut self) {}
        fn row(&mut self, _value: &Value) -> bool {
            true
        }
        fn end(&mut self) {}
    }
    let req = angela::http::Request {
        method: "POST".to_string(),
        path: format!("/api/sessions/{session}/participants/ops"),
        query: String::new(),
        headers: Default::default(),
        body: serde_json::to_vec(&json!({
            "kind": "agent", "agentName": agent, "handle": agent
        }))
        .unwrap_or_default(),
    };
    let mut sink = Sink;
    server.dispatch(&req, &mut sink);
}

pub fn start(root: &Path, team: &str, slug: &str) -> Result<Value, ApiError> {
    let (factory_id, team_id, agent, ev, failing) = crate::db::with(
        root,
        |c| -> Result<(String, String, String, String, usize), ApiError> {
            let factory_id = super::store::factory_id(c, team, slug).ok_or_else(|| {
                ApiError::not_found("factory_not_found", format!("factory '{slug}' not found"))
            })?;
            let team_id: String = c
                .query_row("SELECT team_id FROM factories WHERE id = ?1", [&factory_id], |r| r.get(0))
                .unwrap_or_default();
            let agent = settings_row(c, &factory_id);
            if agent.is_empty() {
                return Err(ApiError::validation(
                    "no SI agent configured — pick one on the Self-improvement page (Configure)",
                ));
            }
            let (ev, failing) = evidence(c, &factory_id);
            Ok((factory_id, team_id, agent, ev, failing))
        },
    )??;

    let server = crate::api::angela(0);
    let base_allow = server
        .state
        .store
        .agents()
        .get(&agent)
        .map(|a| a.allowlist.clone())
        .unwrap_or_default();
    let allowlist = format!("{base_allow}\n{}", agent_tool::TOOL_SUGGEST);
    let title = format!("Self-improvement: {slug}");
    let created = server
        .state
        .store
        .create(angela::session_store::NewSession {
            agent: Some(agent.clone()),
            title: Some(title.clone()),
            allowlist: Some(allowlist),
            allowlist_source: Some("factory: self-improvement pass".into()),
            ..Default::default()
        })
        .map_err(|e| ApiError::new(500, "session", e.to_string()))?;
    let session_id = created
        .get("id")
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_string();
    if session_id.is_empty() {
        return Err(ApiError::new(500, "session", "could not create the pass session"));
    }

    crate::db::with(root, |c| {
        super::store::attach_session(c, &factory_id, &team_id, &session_id)
    })
    .map_err(|e| ApiError::new(500, "db", e))?
    .map_err(|e| ApiError::new(500, "db", e))?;
    seat(&session_id, &agent);
    dispatch(&session_id, prompt(slug, &ev, failing));

    Ok(json!({
        "session": session_id,
        "agent": agent,
        "failing": failing,
        "title": title,
    }))
}

/// One click on a suggestion row: send it as the input prompt of a new
/// blueprint cycle.
pub fn cycle(root: &Path, team: &str, slug: &str, id: &str) -> Result<Value, ApiError> {
    let (problem, solution) = crate::db::with(root, |c| -> Result<(String, String), ApiError> {
        let factory_id = super::store::factory_id(c, team, slug).ok_or_else(|| {
            ApiError::not_found("factory_not_found", format!("factory '{slug}' not found"))
        })?;
        let row = super::suggestions::get(c, id)
            .ok_or_else(|| ApiError::not_found("suggestion_not_found", format!("suggestion '{id}'")))?;
        Ok((
            row["problem"].as_str().unwrap_or_default().to_string(),
            row["solution"].as_str().unwrap_or_default().to_string(),
        ))
    })??;
    let title = format!(
        "SI cycle: {}",
        problem.lines().next().unwrap_or_default().chars().take(80).collect::<String>()
    );
    let f = super::defs::resolve(root, team, slug)?;
    let req = super::run::Request {
        prompt: format!(
            "Self-improvement cycle: apply the following suggestion.\n\n\
             ## Problem\n{problem}\n\n## Solution\n{solution}\n"
        ),
        title,
        params: Map::new(),
        stage: String::new(),
        source: "manual".to_string(),
        created_by: String::new(),
        payload: Value::Null,
        requester: String::new(),
        note: String::new(),
    };
    super::run::dispatch(root, &f, &req)
}