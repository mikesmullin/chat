use std::path::Path;

use rusqlite::OptionalExtension;
use serde_json::{json, Value};

use crate::err::ApiError;

fn row(r: &rusqlite::Row) -> rusqlite::Result<Value> {
    let parse = |s: Option<String>| s.and_then(|t| serde_json::from_str::<Value>(&t).ok()).unwrap_or(Value::Null);
    Ok(json!({
        "id": r.get::<_, String>(0)?,
        "sessionId": r.get::<_, String>(1)?,
        "runId": r.get::<_, Option<i64>>(2)?,
        "questions": parse(r.get(3)?),
        "answers": parse(r.get(4)?),
        "status": r.get::<_, String>(5)?,
        "answeredBy": r.get::<_, Option<String>>(6)?,
        "createdAt": r.get::<_, String>(7)?,
        "answeredAt": r.get::<_, String>(8)?,
    }))
}

const COLS: &str = "id, session_id, run_id, questions, answers, status, answered_by, created_at, answered_at";

pub fn get(root: &Path, id: &str) -> Option<Value> {
    crate::db::with(root, |c| c.query_row(&format!("SELECT {COLS} FROM asks WHERE id = ?1"), [id], row).optional().ok().flatten()).ok().flatten()
}

pub fn list(root: &Path, session: &str) -> Vec<Value> {
    crate::db::with(root, |c| {
        c.prepare(&format!("SELECT {COLS} FROM asks WHERE session_id = ?1 OR id IN (SELECT ask_id FROM ask_mirrors WHERE session_id = ?1) ORDER BY created_at"))
            .and_then(|mut st| st.query_map([session], row).map(|it| it.flatten().collect()))
            .unwrap_or_default()
    })
    .unwrap_or_default()
}

pub fn answer_text(ask: &Value) -> String {
    let questions = ask["questions"].as_array().cloned().unwrap_or_default();
    let answers = ask["answers"].as_array().cloned().unwrap_or_default();
    let mut out = String::from("These are the operator's answers to the questions you asked with chat__ask. They are final: continue the task with them.\n");
    for (i, q) in questions.iter().enumerate() {
        let a = answers.get(i).and_then(|a| a["text"].as_str()).unwrap_or("(no answer)");
        out.push_str(&format!("\n- {} → **{a}**", q["question"].as_str().unwrap_or_default()));
    }
    out
}

pub fn answer(root: &Path, id: &str, body: &Value, by: &str) -> Result<Value, ApiError> {
    let ask = get(root, id).ok_or_else(|| ApiError::not_found("ask_not_found", format!("question {id} not found")))?;
    if ask["status"] != "pending" {
        return Err(ApiError::conflict("already_answered", "these questions were already answered"));
    }
    let questions = ask["questions"].as_array().cloned().unwrap_or_default();
    let given = body.get("answers").and_then(Value::as_array).cloned().unwrap_or_default();
    if given.len() != questions.len() {
        return Err(ApiError::validation("answer every question before submitting"));
    }
    let mut answers = Vec::new();
    for (i, (q, a)) in questions.iter().zip(given.iter()).enumerate() {
        let options = q["options"].as_array().cloned().unwrap_or_default();
        let entry = if let Some(choice) = a.get("choice").and_then(Value::as_u64).filter(|c| (*c as usize) < options.len()) {
            json!({ "choice": choice, "text": options[choice as usize] })
        } else if let Some(text) = a.get("other").and_then(Value::as_str).map(str::trim).filter(|t| !t.is_empty() && q["allowOther"].as_bool().unwrap_or(true)) {
            json!({ "other": true, "text": text.lines().next().unwrap_or(text) })
        } else {
            return Err(ApiError::validation(format!("question {} needs a choice or a typed answer", i + 1)));
        };
        answers.push(entry);
    }
    record(root, id, &Value::Array(answers), by)?;
    let ask = get(root, id).unwrap_or(ask);
    let text = answer_text(&ask);
    let resume = match ask["runId"].as_i64() {
        Some(run) => {
            let state = crate::db::with(root, |c| crate::jobs::store::run_by_id(c, run).and_then(|r| r["state"].as_str().map(str::to_string)))
                .ok()
                .flatten()
                .unwrap_or_default();
            if state == "blocked" {
                let _ = crate::jobs::orchestrator::answer(root, run, &text);
            }
            "run"
        }
        None => "chat",
    };
    crate::events::bump_jobs();
    Ok(json!({ "ask": ask, "text": text, "resume": resume }))
}

pub fn record(root: &Path, id: &str, answers: &Value, by: &str) -> Result<(), ApiError> {
    crate::db::with(root, |c| {
        c.execute(
            "UPDATE asks SET answers = ?2, status = 'answered', answered_by = ?3, answered_at = ?4 WHERE id = ?1 AND status = 'pending'",
            rusqlite::params![id, answers.to_string(), by, crate::db::now_iso()],
        )
    })
    .map_err(ApiError::internal)?
    .map_err(|e| ApiError::internal(e.to_string()))?;
    Ok(())
}