use std::path::Path;

use serde_json::{json, Value};

use crate::err::ApiError;

use super::agent_tool;

fn prompt(factory: &str, scorer: &str, failing: usize) -> String {
    let scope = if scorer.is_empty() {
        "Look at every failing scoring session.".to_string()
    } else {
        format!("Focus on the scorer `{scorer}`.")
    };
    format!(
        "You are the foreman of the factory `{factory}` running a \
         self-improvement pass.\n\n\
         {scope} There are {failing} failed verdict(s) right now.\n\n\
         1. Call `factory__factory_scorers` to see the scorers and their pass rates.\n\
         2. Call `factory__scoring_sessions` with failing_only=true to list the runs \
         that failed, then `factory__scoring_session_read` on the ones that look \
         representative — read what the worker actually did, not just the score.\n\
         3. File one to three concrete suggestions with \
         `factory__self_improvement_suggest`. Each needs an imperative title, a body \
         that names the pattern you found and cites the runs by their ids, a \
         `scorer`, a `fails` count and a `target`: `code` when the fix is in the \
         application, `definition` when it is in the factory's own agent prompts \
         or blueprint.\n\n\
         Do not invent verdicts — only cite what the tools returned. When you \
         have filed them, answer with a two-line summary."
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
        path: format!("/api/sessions/{session}/participants"),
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

pub fn start(root: &Path, team: &str, slug: &str, scorer: &str, agent_hint: &str) -> Result<Value, ApiError> {
    let (factory_id, team_id, failing) = crate::db::with(root, |c| -> Result<(String, String, usize), ApiError> {
        let factory_id = super::store::factory_id(c, team, slug).ok_or_else(|| {
            ApiError::not_found("factory_not_found", format!("factory '{slug}' not found"))
        })?;
        let team_id: String = c
            .query_row("SELECT team_id FROM factories WHERE id = ?1", [&factory_id], |r| r.get(0))
            .unwrap_or_default();
        let failing: i64 = c
            .query_row(
                "SELECT COUNT(*) FROM scorer_verdicts WHERE factory_id = ?1 AND passed = 0",
                [&factory_id],
                |r| r.get(0),
            )
            .unwrap_or(0);
        Ok((factory_id, team_id, failing as usize))
    })??;

    let server = crate::api::angela(0);
    let defined: Vec<String> = server
        .state
        .store
        .agents()
        .list()
        .into_iter()
        .map(|a| a.name)
        .collect();
    let wanted = agent_hint.trim();
    let agent = if !wanted.is_empty() && defined.iter().any(|n| n == wanted) {
        wanted.to_string()
    } else if defined.iter().any(|n| n == "foreman") {
        "foreman".to_string()
    } else {
        defined.first().cloned().unwrap_or_default()
    };

    let title = if scorer.is_empty() {
        format!("Self-improvement: {slug}")
    } else {
        format!("Self-improvement: {scorer}")
    };
    let base_allow = server
        .state
        .store
        .agents()
        .get(&agent)
        .map(|a| a.allowlist.clone())
        .unwrap_or_default();
    let allowlist = format!(
        "{base_allow}\n{}\n{}\n{}\n{}",
        agent_tool::TOOL_SCORERS,
        agent_tool::TOOL_SESSIONS,
        agent_tool::TOOL_SESSION_READ,
        agent_tool::TOOL_SUGGEST
    );
    let created = server
        .state
        .store
        .create(angela::session_store::NewSession {
            agent: if agent.is_empty() { None } else { Some(agent.clone()) },
            title: Some(title),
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
    if !agent.is_empty() {
        seat(&session_id, &agent);
    }
    dispatch(&session_id, prompt(slug, scorer, failing));

    let missing: Vec<&str> = [
        agent_tool::TOOL_SCORERS,
        agent_tool::TOOL_SESSIONS,
        agent_tool::TOOL_SESSION_READ,
        agent_tool::TOOL_SUGGEST,
    ]
    .into_iter()
    .filter(|t| !base_allow.lines().any(|l| l.trim() == *t))
    .collect();
    if !missing.is_empty() {
        eprintln!(
            "self-improvement: agent `{agent}` does not list {missing:?} in its allowlist — \
             the pass will still file suggestions, but other tools will stop for approval"
        );
    }

    Ok(json!({
        "session": session_id,
        "agent": agent,
        "allowlistMissing": missing,
        "failing": failing,
        "title": if scorer.is_empty() {
            format!("Self-improvement: {slug}")
        } else {
            format!("Self-improvement: {scorer}")
        },
    }))
}
