use std::path::Path;
use std::sync::{Arc, Mutex};

use serde_json::{json, Value};

use super::tasks::{self, RunCtx};
use crate::jobs::orchestrator::{finalize_run, journal, set_run, set_stage};

fn leaf_name(path: &str) -> String {
    path.rsplit('/').next().unwrap_or(path).to_string()
}

fn ancestors(path: &str) -> Vec<String> {
    let parts: Vec<&str> = path.split('/').collect();
    (1..parts.len()).map(|i| parts[i - 1].to_string()).collect()
}

fn elapsed_ms(task: &Value) -> i64 {
    let parse = |k: &str| task[k].as_str().and_then(|t| chrono_like(t));
    match (parse("startedAt"), parse("endedAt")) {
        (Some(a), Some(b)) => (b - a).max(0),
        _ => 0,
    }
}

fn chrono_like(iso: &str) -> Option<i64> {
    let (date, time) = iso.trim_end_matches('Z').split_once('T')?;
    let d: Vec<i64> = date.split('-').filter_map(|p| p.parse().ok()).collect();
    let (hms, frac) = time.split_once('.').unwrap_or((time, "0"));
    let t: Vec<i64> = hms.split(':').filter_map(|p| p.parse().ok()).collect();
    if d.len() != 3 || t.len() != 3 {
        return None;
    }
    let (y, m, day) = (d[0], d[1], d[2]);
    let (yy, mm) = if m <= 2 { (y - 1, m + 9) } else { (y, m - 3) };
    let days = 365 * yy + yy / 4 - yy / 100 + yy / 400 + (mm * 306 + 5) / 10 + (day - 1);
    let ms: i64 = format!("{:0<3}", &frac[..frac.len().min(3)]).parse().unwrap_or(0);
    Some(((days * 24 + t[0]) * 60 + t[1]) * 60_000 + t[2] * 1000 + ms)
}

fn duration_text(ms: i64) -> String {
    let s = ms / 1000;
    if s < 60 { format!("{s}s") } else { format!("{}min {}s", s / 60, s % 60) }
}

fn wake_text(ctx: &RunCtx, root: &Path, run_id: i64, event: &Value) -> String {
    let worker = event["worker"].as_str().unwrap_or_default();
    let title = event["stageTitle"].as_str().unwrap_or_default();
    let mut out = String::new();
    let messages = event["messages"].as_array().cloned().unwrap_or_default();
    if !messages.is_empty() {
        out.push_str(&format!("Messages from the {worker} worker:\n"));
        for m in &messages {
            out.push_str(&format!("- **{}** — {}\n", m["summary"].as_str().unwrap_or_default(), m["detail"].as_str().unwrap_or_default()));
        }
        out.push('\n');
    }
    let verdict = match event["state"].as_str() {
        Some("success") => format!("Stage **{title}** (`{worker}`) completed in {}.", duration_text(event["ms"].as_i64().unwrap_or(0))),
        _ => format!("Stage **{title}** (`{worker}`) failed after {}: {}", duration_text(event["ms"].as_i64().unwrap_or(0)), event["error"].as_str().unwrap_or("no reason given")),
    };
    out.push_str(&verdict);
    let opts = tasks::options(&ctx.bp, &tasks::position(root, run_id));
    out.push_str(&format!("\n\nChoose the next transition with `{}`:\n{}", tasks::TOOL_TRANSIT, tasks::options_text(&opts)));
    out.push_str(&format!("\n\n<!-- blueprint {} -->", event));
    out
}

fn session_failed(session: &str) -> bool {
    crate::api::angela(0)
        .state
        .store
        .load(session)
        .and_then(|m| m.get("status").and_then(Value::as_str).map(|s| s == "error"))
        .unwrap_or(false)
}

fn errored(remote: bool, session: &str) -> bool {
    if remote {
        crate::harness::session_errored(session)
    } else {
        session_failed(session)
    }
}

/// The finish reason of the session's last assistant turn: the harness's record
/// for a remote session, the local transcript otherwise.
fn finish_reason(remote: bool, session: &str) -> Option<String> {
    if remote {
        return crate::harness::finish_reason(session);
    }
    let store = &crate::api::angela(0).state.store;
    crate::api::chat_messages(store, session).into_iter().rev().find_map(|m| {
        if m.get("kind").and_then(Value::as_str) != Some("assistant") {
            return None;
        }
        m.get("finishReason")
            .and_then(Value::as_str)
            .or_else(|| m.pointer("/telemetry/finish_reason").and_then(Value::as_str))
            .map(str::to_string)
            .filter(|s| !s.is_empty())
    })
}

fn end_is_next(ctx: &RunCtx, root: &Path, run_id: i64) -> bool {
    tasks::options(&ctx.bp, &tasks::position(root, run_id))
        .iter()
        .any(|o| o.path == tasks::END)
}

/// Complete the run: the pending `end` task succeeds along with every stage
/// still marked running, then the run is finalized.
fn finish_end(root: &Path, run_id: i64, task: &Value) {
    tasks::set_task(root, task["id"].as_i64().unwrap_or(0), "success", None, true, true);
    crate::db::with(root, |c| {
        for row in crate::jobs::store::stage_rows(c, run_id) {
            if row["state"] == "running" {
                let _ = crate::jobs::store::update_stage(c, run_id, row["name"].as_str().unwrap_or_default(), "success", None, None, None, false, true);
            }
        }
        Ok::<(), String>(())
    })
    .ok();
    finalize_run(root, run_id, "success", None);
}

fn stop_sandboxes(root: &Path, run_id: i64, name: &str, task: i64, remote: bool, session: &str) {
    if session.is_empty() {
        return;
    }
    let stopped = if remote {
        crate::harness::call("session_sandboxes_stop", &json!({ "sessionId": session }))
            .and_then(|t| serde_json::from_str::<Value>(&t).map_err(|e| e.to_string()))
            .map(|v| v["stopped"].as_u64().unwrap_or(0) as usize)
    } else {
        Ok(angela::sandbox::destroy_for_session(&crate::api::angela(0).state.store, session))
    };
    match stopped {
        Ok(0) => {}
        Ok(n) => journal(root, run_id, Some(name), "note", "info", &format!("shut down {n} sandbox{} left by the stage", if n == 1 { "" } else { "es" }), &json!({ "task": task, "session": session, "stopped": n })),
        Err(e) => journal(root, run_id, Some(name), "error", "error", &format!("could not shut down the stage's sandboxes: {e}"), &json!({ "task": task, "session": session })),
    }
}

fn run_task(root: &Path, ctx: &RunCtx, run_id: i64, task: &Value, aborted: &Arc<Mutex<bool>>, coordinator: &str) -> Value {
    let id = task["id"].as_i64().unwrap_or(0);
    let session = task["sessionId"].as_str().unwrap_or_default().to_string();
    let path = task["stage"].as_str().unwrap_or_default().to_string();
    let worker = task["worker"].as_str().unwrap_or_default().to_string();
    let name = leaf_name(&path);
    tasks::clear_outcome(root, &session);
    tasks::set_task(root, id, "running", None, true, false);
    for a in ancestors(&path) {
        set_stage(root, run_id, &a, "running", None, None, None, true, false);
    }
    set_stage(root, run_id, &name, "running", None, Some(&session), None, true, false);
    let run_session = crate::db::with(root, |c| crate::jobs::store::run_by_id(c, run_id)).ok().flatten().and_then(|r| r["sessionId"].as_str().map(str::to_string)).unwrap_or_default();
    if !run_session.is_empty() {
        let _ = crate::harness::call("stage_activity", &json!({"sessionId": run_session, "stage": {"session": session, "title": task["stageTitle"], "worker": worker, "startedAt": std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_millis() as u64}}));
    }
    journal(root, run_id, Some(&name), "stage_start", "info", &format!("task for '{path}' started: {}", task["prompt"].as_str().unwrap_or_default()), &json!({ "task": id, "session": session, "worker": worker, "path": path }));
    let stage = tasks::stage_at(&ctx.bp, &path);
    let stage_prompt = stage.map(|s| super::plan::prompt_text(&ctx.tree, &s.raw)).unwrap_or_default();
    let request = ctx.run["env"].get("RUN_REQUEST").and_then(Value::as_str).unwrap_or_default().to_string();
    let mut text = task["prompt"].as_str().unwrap_or_default().to_string();
    if !stage_prompt.trim().is_empty() {
        text.push_str(&format!("\n\n## Stage instructions\n{}", stage_prompt.trim()));
    }
    if !request.trim().is_empty() {
        text.push_str(&format!("\n\n## The original request\n{}", request.trim()));
    }
    let remote = crate::harness::endpoint().is_some();
    if remote {
        text.push_str(&format!("\n\n{}", tasks::task_guide(task["stageTitle"].as_str().unwrap_or("stage"), ctx.run["title"].as_str().unwrap_or("Run"))));
        if let Err(e) = crate::harness::prompt_session(&session, &text, coordinator, &worker) {
            journal(root, run_id, Some(&name), "error", "error", &format!("the worker's turn failed: {e}"), &json!({ "task": id, "worker": worker }));
        }
    } else {
        let agent = super::run::qualified(&ctx.factory, &worker);
        crate::jobs::drivers::agent_step_as(root, run_id, &name, &session, Some(&agent), "", &text, None, None, Arc::clone(aborted), coordinator);
        super::run::refresh(&session);
    }
    let (state, error) = match tasks::outcome(root, &session) {
        _ if *aborted.lock().unwrap() => ("fail".to_string(), "stopped".to_string()),
        Some((s, e)) => (s, e),
        None if errored(remote, &session) => ("fail".into(), "the worker's session hit an error".into()),
        None => ("fail".into(), "the worker never reported an outcome".into()),
    };
    tasks::set_task(root, id, &state, if error.is_empty() { None } else { Some(&error) }, false, true);
    if !run_session.is_empty() { let _ = crate::harness::call("stage_activity", &json!({"sessionId": run_session, "stage": null})); }
    stop_sandboxes(root, run_id, &name, id, remote, &session);
    set_stage(root, run_id, &name, if state == "success" { "success" } else { "failure" }, None, Some(&session), if error.is_empty() { None } else { Some(&error) }, false, true);
    journal(root, run_id, Some(&name), "stage_end", if state == "success" { "info" } else { "error" }, &format!("task for '{path}' {state}{}", if error.is_empty() { String::new() } else { format!(": {error}") }), &json!({ "task": id, "state": state }));
    let messages = tasks::take_messages(root, &session);
    for m in &messages {
        journal(root, run_id, Some(&name), "note", "info", &format!("{}: {}", m["summary"].as_str().unwrap_or_default(), m["detail"].as_str().unwrap_or_default()), &json!({ "task": id, "message": m }));
    }
    let done = tasks::tasks(root, run_id).into_iter().find(|t| t["id"].as_i64() == Some(id)).unwrap_or_else(|| task.clone());
    json!({
        "task": id,
        "stage": path,
        "stageTitle": task["stageTitle"],
        "worker": worker,
        "session": session,
        "state": state,
        "error": error,
        "ms": elapsed_ms(&done),
        "messages": messages,
    })
}

pub fn execute(root: &Path, run_id: i64, run: Value, factory: super::defs::Factory) {
    let Some(ctx) = tasks::run_ctx(root, run_id) else {
        finalize_run(root, run_id, "failure", Some("the run's blueprint could not be read"));
        return;
    };
    let _ = factory;
    let aborted = crate::jobs::orchestrator::abort_flag(run_id);
    let mut run = run;
    for _ in 0..120 {
        if run["sessionId"].as_str().is_some_and(|s| !s.is_empty()) {
            break;
        }
        if *aborted.lock().unwrap() {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(250));
        if let Some(fresh) = crate::db::with(root, |c| crate::jobs::store::run_by_id(c, run_id)).ok().flatten() {
            run = fresh;
        }
    }
    let Some(run_session) = run["sessionId"].as_str().map(str::to_string) else {
        finalize_run(root, run_id, "failure", Some("the run has no session"));
        return;
    };
    crate::db::with(root, |c| {
        for (i, stage) in ctx.bp.leaves().iter().enumerate() {
            let group = stage.path.rsplit_once('/').map(|(g, _)| g.to_string());
            let _ = crate::jobs::store::insert_stage(c, run_id, &stage.name, i as i64, group.as_deref());
        }
        Ok::<(), String>(())
    })
    .ok();
    let coordinator_worker = ctx.bp.worker.clone();
    let coordinator = super::run::qualified(&ctx.factory, &coordinator_worker);
    // A harness session is driven over MCP: the guide travels in the first
    // prompt, because its meta lives in the harness, not this process.
    let remote = crate::harness::endpoint().is_some();
    if !remote {
        journal(root, run_id, None, "error", "error", "factory requires CHAT (harness) to run", &json!({ "coordinator": coordinator_worker }));
        finalize_run(root, run_id, "failure", Some("factory requires CHAT (harness) to run"));
        return;
    }
    let guide = tasks::coordinator_guide(&ctx);
    journal(root, run_id, None, "note", "info", &format!("coordinated by `{coordinator_worker}`"), &json!({ "coordinator": coordinator_worker }));
    let env = &run["env"];
    let request = env.get("RUN_REQUEST").and_then(Value::as_str).filter(|s| !s.trim().is_empty()).map(str::to_string).unwrap_or_else(|| run["title"].as_str().unwrap_or_default().to_string());
    let mut text = request;
    let doc = ctx.tree.factory();
    let params: Vec<String> = doc
        .get("params")
        .or_else(|| doc.pointer("/x-chat/params"))
        .and_then(Value::as_object)
        .map(|m| m.keys().filter_map(|k| env.get(k).and_then(Value::as_str).map(|v| format!("`{k}={v}`"))).collect())
        .unwrap_or_default();
    if !params.is_empty() {
        text.push_str(&format!("\n\n{}", params.join(" ")));
    }
    if remote {
        text.push_str(&format!("\n\n{guide}"));
    }
    let mut from = env.get("RUN_REQUESTER").and_then(Value::as_str).filter(|s| !s.is_empty()).map(str::to_string).unwrap_or_else(|| super::run::request_from(&run));
    if let Some(task) = tasks::pending(root, run_id) {
        if task["stage"] == tasks::END {
            finish_end(root, run_id, &task);
            return;
        }
        let event = run_task(root, &ctx, run_id, &task, &aborted, &coordinator_worker);
        text = wake_text(&ctx, root, run_id, &event);
        from = "blueprint".into();
    }
    loop {
        if *aborted.lock().unwrap() {
            finalize_run(root, run_id, "aborted", Some("stopped"));
            return;
        }
        if remote {
            if let Err(e) = crate::harness::prompt_session(&run_session, &text, &from, &coordinator_worker) {
                journal(root, run_id, None, "error", "error", &format!("the coordinating worker's turn failed: {e}"), &json!({ "agent": coordinator }));
                finalize_run(root, run_id, "failure", Some("the coordinating worker's turn failed"));
                return;
            }
        } else {
            crate::jobs::drivers::agent_step_as(root, run_id, "coordinator", &run_session, Some(&coordinator), "", &text, None, None, Arc::clone(&aborted), &from);
            super::run::refresh(&run_session);
        }
        if *aborted.lock().unwrap() {
            finalize_run(root, run_id, "aborted", Some("stopped"));
            return;
        }
        if let Some((state, err)) = tasks::outcome(root, &run_session) {
            let ok = state == "success";
            finalize_run(root, run_id, if ok { "success" } else { "failure" }, if ok { None } else { Some(&err) });
            return;
        }
        if errored(remote, &run_session) {
            finalize_run(root, run_id, "failure", Some("the coordinating worker's session hit an error"));
            return;
        }
        if let Some(pending) = crate::ask::pending_for(root, &run_session) {
            let ask_id = pending["id"].as_str().unwrap_or_default().to_string();
            journal(root, run_id, None, "qa", "info", &format!("`{coordinator_worker}` asks: {}", crate::ask::summary(&pending)), &json!({ "ask": ask_id }));
            let answered = crate::ask::get(root, &ask_id).filter(|a| a["status"] == "answered");
            let answer = match answered {
                Some(a) => Some(crate::ask::answer_text(&a)),
                None => {
                    set_run(root, run_id, "blocked", None, false, false);
                    let got = crate::jobs::orchestrator::await_answer(run_id, &aborted);
                    set_run(root, run_id, "running", None, false, false);
                    got
                }
            };
            let Some(answer) = answer else { continue };
            if crate::ask::get(root, &ask_id).is_some_and(|a| a["status"] == "pending") {
                crate::ask::answer_freely(root, &ask_id, &answer, "operator");
            }
            from = crate::ask::get(root, &ask_id).and_then(|a| a["answeredBy"].as_str().map(str::to_string)).unwrap_or_else(|| "operator".into());
            text = answer;
            continue;
        }
        if let Some(task) = tasks::pending(root, run_id) {
            if task["stage"] == tasks::END {
                finish_end(root, run_id, &task);
                return;
            }
            let event = run_task(root, &ctx, run_id, &task, &aborted, &coordinator_worker);
            text = wake_text(&ctx, root, run_id, &event);
            from = "blueprint".into();
            continue;
        }
        // The coordinator's turn left no outcome, no ask to answer and no task
        // pending: the run is over. A turn that finished cleanly ends the run
        // by transit when the blueprint has an `end` to reach; anything else is
        // a coordinator that stopped routing.
        if end_is_next(&ctx, root, run_id) && finish_reason(remote, &run_session).as_deref() == Some("stop") {
            if let Err(e) = tasks::end_task(root, run_id, "the coordinating worker finished the blueprint") {
                journal(root, run_id, None, "error", "error", &format!("the run could not be ended: {e}"), &json!({}));
                finalize_run(root, run_id, "failure", Some("the run could not be ended"));
                return;
            }
            match tasks::pending(root, run_id) {
                Some(task) if task["stage"] == tasks::END => {
                    journal(root, run_id, None, "note", "info", "the coordinating worker finished the blueprint; the run is complete", &json!({}));
                    finish_end(root, run_id, &task);
                }
                _ => finalize_run(root, run_id, "failure", Some("the run could not be ended")),
            }
            return;
        }
        finalize_run(root, run_id, "failure", Some("the coordinating worker stopped routing the run"));
        return;
    }
}

pub fn retry_stage(root: &Path, run_id: i64, stage: &str) -> Result<Value, String> {
    let ctx = tasks::run_ctx(root, run_id).ok_or("the run is gone")?;
    if tasks::pending(root, run_id).is_some() {
        return Err("a stage is already pending for this run".into());
    }
    let leaf = stage.rsplit('/').next().unwrap_or(stage);
    let last = tasks::tasks(root, run_id)
        .into_iter()
        .rev()
        .find(|t| {
            let s = t["stage"].as_str().unwrap_or_default();
            s == stage || s.rsplit('/').next().unwrap_or(s) == leaf
        })
        .ok_or_else(|| format!("stage `{stage}` has not run in this run"))?;
    if last["stage"] == tasks::END {
        return Err("the end stage cannot be retried".into());
    }
    let title = format!("{} · {}", ctx.run["title"].as_str().unwrap_or("Run"), last["stageTitle"].as_str().unwrap_or(stage));
    let worker = last["worker"].as_str().unwrap_or_default().to_string();
    let session = tasks::stage_session(&ctx, &title, &worker)?;
    let _ = crate::db::with(root, |c| super::store::attach_session(c, &ctx.factory.id, &ctx.factory.team_id, &session));
    let prompt = last["prompt"].as_str().unwrap_or_default().to_string();
    let id = crate::db::with(root, |c| {
        c.execute(
            "INSERT INTO run_tasks (run_id, stage_path, stage_title, worker, prompt, session_id, state, created_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, 'idle', ?7)",
            rusqlite::params![run_id, last["stage"].as_str().unwrap_or(stage), last["stageTitle"].as_str().unwrap_or(stage), worker, prompt, session, crate::db::now_iso()],
        )
        .map(|_| c.last_insert_rowid())
    })
    .map_err(|e| e.to_string())?
    .map_err(|e| e.to_string())?;
    crate::db::with(root, |c| crate::jobs::store::set_run_state(c, run_id, "queued", None, false, false))
        .map_err(|e| e.to_string())?
        .map_err(|e| e.to_string())?;
    crate::events::bump_jobs();
    Ok(json!({ "taskId": id, "sessionId": session, "stage": last["stage"] }))
}
