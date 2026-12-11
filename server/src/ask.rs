use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};

use rusqlite::OptionalExtension;
use serde_json::{json, Value};

use crate::err::ApiError;

pub const TOOL_ASK: &str = "chat__ask";

const DESCRIPTION: &str = "Ask the human operator one or more questions and wait for their answers. \
Use it when you cannot proceed without a decision only they can make. Give each question 2-6 short \
options and mark the one you recommend; the operator may also type their own answer. This ends your \
turn: the session sleeps until they answer, and their answers arrive as the next message.";

static NEXT: AtomicU64 = AtomicU64::new(0);

fn schema() -> Value {
    json!({
        "type": "object",
        "properties": {
            "questions": {
                "type": "array",
                "description": "The questions, asked together and answered together.",
                "items": {
                    "type": "object",
                    "properties": {
                        "question": { "type": "string", "description": "One question, a single sentence." },
                        "options": { "type": "array", "items": { "type": "string" }, "description": "The answers to choose from." },
                        "recommended": { "type": "integer", "description": "0-based index of the option you recommend." },
                        "allowOther": { "type": "boolean", "description": "Whether the operator may type their own answer. Default true." }
                    },
                    "required": ["question", "options"]
                }
            }
        },
        "required": ["questions"]
    })
}

fn normalize(args: &Value) -> Result<Vec<Value>, String> {
    let list = args.get("questions").and_then(Value::as_array).filter(|q| !q.is_empty()).ok_or("questions must be a non-empty list")?;
    let mut out = Vec::new();
    for (i, q) in list.iter().enumerate() {
        let question = q.get("question").and_then(Value::as_str).map(str::trim).filter(|s| !s.is_empty()).ok_or(format!("question {} has no text", i + 1))?;
        let options: Vec<String> = q
            .get("options")
            .and_then(Value::as_array)
            .map(|a| a.iter().filter_map(Value::as_str).map(str::trim).filter(|s| !s.is_empty()).map(str::to_string).collect())
            .unwrap_or_default();
        let allow_other = q.get("allowOther").and_then(Value::as_bool).unwrap_or(true);
        if options.is_empty() && !allow_other {
            return Err(format!("question {} has no options and no free-text answer", i + 1));
        }
        let recommended = q.get("recommended").and_then(Value::as_i64).filter(|r| *r >= 0 && (*r as usize) < options.len());
        out.push(json!({ "question": question, "options": options, "recommended": recommended, "allowOther": allow_other }));
    }
    Ok(out)
}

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
        "answeredAt": r.get::<_, Option<String>>(8)?,
    }))
}

const COLS: &str = "id, session_id, run_id, questions, answers, status, answered_by, created_at, answered_at";

pub fn create(root: &Path, session: &str, args: &Value) -> Result<String, String> {
    let questions = normalize(args)?;
    let id = format!("ask-{}-{}", chrono_ms(), NEXT.fetch_add(1, Ordering::Relaxed));
    let run = crate::db::with(root, |c| crate::jobs::store::run_for_session(c, session).and_then(|r| r["id"].as_i64())).map_err(|e| e.to_string())?;
    crate::db::with(root, |c| {
        c.execute(
            "INSERT INTO asks (id, session_id, run_id, questions, status, created_at) VALUES (?1, ?2, ?3, ?4, 'pending', ?5)",
            rusqlite::params![id, session, run, Value::Array(questions.clone()).to_string(), crate::db::now_iso()],
        )
    })
    .map_err(|e| e.to_string())?
    .map_err(|e| e.to_string())?;
    Ok(json!({
        "ask": id,
        "status": "pending",
        "questions": questions,
        "note": "Your questions are with the operator. This turn ends here; their answers will arrive as the next message.",
    })
    .to_string())
}

fn chrono_ms() -> u128 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_millis()).unwrap_or(0)
}

pub fn register(agent: &mut agl::agent::Agent, gate: &angela::chat_tools::Gate) {
    let session = gate.session.clone();
    let _ = angela::chat_tools::deferred_tool(
        agent,
        TOOL_ASK,
        DESCRIPTION,
        &schema(),
        gate,
        Box::new(move |args: &Value| create(&crate::api::project_root(), &session, args).map_err(|e| format!("error: {e}"))),
    );
}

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

pub fn pending_for(root: &Path, session: &str) -> Option<Value> {
    crate::db::with(root, |c| {
        c.query_row(&format!("SELECT {COLS} FROM asks WHERE session_id = ?1 AND status = 'pending' ORDER BY created_at LIMIT 1"), [session], row)
            .optional()
            .ok()
            .flatten()
    })
    .ok()
    .flatten()
}

pub fn mirror(root: &Path, ask: &Value, session: &str) {
    let id = ask["id"].as_str().unwrap_or_default();
    let _ = crate::db::with(root, |c| c.execute("INSERT OR IGNORE INTO ask_mirrors (ask_id, session_id) VALUES (?1, ?2)", [id, session]));
}

pub fn card_text(ask: &Value, from: &str) -> String {
    json!({ "ask": ask["id"], "status": "pending", "from": from, "questions": ask["questions"] }).to_string()
}

pub fn summary(ask: &Value) -> String {
    let qs: Vec<&str> = ask["questions"].as_array().map(|a| a.iter().filter_map(|q| q["question"].as_str()).collect()).unwrap_or_default();
    match qs.as_slice() {
        [one] => (*one).to_string(),
        many => format!("{} questions", many.len()),
    }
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

pub fn answer_freely(root: &Path, id: &str, text: &str, by: &str) {
    let count = get(root, id).and_then(|a| a["questions"].as_array().map(Vec::len)).unwrap_or(1);
    let answers: Vec<Value> = (0..count).map(|_| json!({ "other": true, "text": text })).collect();
    let _ = record(root, id, &Value::Array(answers), by);
}
