use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use angela::http::{Request as ARequest, ResponseSink};
use serde_json::{json, Map, Value};

fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis() as u64
}

fn automations_dir(root: &Path, team: &str, activity: &str) -> PathBuf {
    crate::paths::data_dir(root).join("teams").join(team).join(activity).join("automations")
}

fn webhooks_dir(root: &Path, team: &str, activity: &str) -> PathBuf {
    crate::paths::data_dir(root).join("teams").join(team).join(activity).join("webhooks")
}

pub fn slugify(name: &str) -> String {
    let mut out = String::new();
    for c in name.chars() {
        if c.is_ascii_alphanumeric() {
            out.push(c.to_ascii_lowercase());
        } else if (c == ' ' || c == '_' || c == '-' || c == '/') && !out.ends_with('-') {
            out.push('-');
        }
    }
    let out = out.trim_matches('-').to_string();
    if out.is_empty() { "automation".to_string() } else { out }
}

use std::str::FromStr;

fn parse(cron: &str) -> Result<cron::Schedule, String> {
    let normalized = match cron.trim() {
        "@yearly" | "@annually" => "0 0 1 1 *".to_string(),
        "@monthly" => "0 0 1 * *".to_string(),
        "@weekly" => "0 0 * * 0".to_string(),
        "@daily" | "@midnight" => "0 0 * * *".to_string(),
        "@hourly" => "0 * * * *".to_string(),
        other => {
            if let Some(rest) = other.strip_prefix("@every ") {
                return Err(format!("unsupported descriptor: @every {rest}"));
            }
            if other.split_whitespace().count() == 5 {
                format!("0 {other}")
            } else {
                other.to_string()
            }
        }
    };
    cron::Schedule::from_str(&normalized).map_err(|e| format!("not a cron schedule: {e}"))
}

pub fn validate_cron(cron: &str) -> Result<(), String> {
    parse(cron).map(|_| ())
}

fn next_after(cron: &str, from_ms: u64) -> Option<u64> {
    let schedule = parse(cron).ok()?;
    let from = chrono::DateTime::from_timestamp_millis(from_ms as i64)?;
    let from = from.with_timezone(&chrono::Local);
    schedule.after(&from).next().map(|t| t.timestamp_millis() as u64)
}

fn load_file(path: &Path) -> Option<(Value, String)> {
    let text = std::fs::read_to_string(path).ok()?;
    let (front, body) = crate::factory::defs::split_frontmatter(&text);
    Some((front, body))
}

pub(crate) struct Entry {
    id: String,
    team: String,
    activity: String,
    front: Value,
    body: String,
    path: PathBuf,
}

fn collect(root: &Path) -> Vec<Entry> {
    let mut out = Vec::new();
    for (team, activity) in crate::teams::scope_pairs(root) {
        let dir = automations_dir(root, &team, &activity);
        let Ok(entries) = std::fs::read_dir(&dir) else { continue };
        for e in entries.flatten() {
            let path = e.path();
            if path.extension().and_then(|x| x.to_str()) != Some("md") { continue; }
            let id = path.file_stem().and_then(|s| s.to_str()).unwrap_or_default().to_string();
            if let Some((front, body)) = load_file(&path) {
                out.push(Entry { id, team: team.clone(), activity: activity.clone(), front, body, path });
            }
        }
    }
    if out.is_empty() {
        let dir = crate::paths::data_dir(root).join("automations");
        if let Ok(entries) = std::fs::read_dir(&dir) {
            for e in entries.flatten() {
                let path = e.path();
                if path.extension().and_then(|x| x.to_str()) != Some("md") { continue; }
                let id = path.file_stem().and_then(|s| s.to_str()).unwrap_or_default().to_string();
                if let Some((front, body)) = load_file(&path) {
                    let team = front.get("team").and_then(Value::as_str).unwrap_or_default().to_string();
                    let activity = front.get("activity").and_then(Value::as_str).unwrap_or_default().to_string();
                    out.push(Entry { id, team, activity, front, body, path });
                }
            }
        }
    }
    out.sort_by(|a, b| a.team.cmp(&b.team).then_with(|| a.activity.cmp(&b.activity)).then_with(|| a.id.cmp(&b.id)));
    out
}

fn automation_id(team: &str, activity: &str, name: &str) -> String {
    format!("{team}/{activity}/{name}")
}

fn trigger_name(t: &Value) -> String {
    if let Some(label) = t.get("label").and_then(Value::as_str).filter(|s| !s.is_empty()) {
        return label.to_string();
    }
    let provider = t.get("provider").and_then(Value::as_str).unwrap_or_default();
    let event = t.get("event").and_then(Value::as_str).unwrap_or_default();
    match provider {
        "schedule" => format!("Schedule: {}", t.pointer("/schedule/cron").and_then(Value::as_str).unwrap_or_default()),
        "webhook" => format!("Webhook: {}", t.pointer("/filter/webhook_ids").and_then(Value::as_array).map(|a| a.iter().filter_map(Value::as_str).collect::<Vec<_>>().join(", ")).unwrap_or_default()),
        _ if !provider.is_empty() && !event.is_empty() => format!("{provider}: {event}"),
        _ => "trigger".to_string(),
    }
}

fn render_title(tpl: &str, payload: &Value) -> String {
    let mut out = String::new();
    let mut rest = tpl;
    while let Some(at) = rest.find("{{") {
        let Some(end) = rest[at..].find("}}") else { break };
        out.push_str(&rest[..at]);
        let key = rest[at + 2..at + end].trim();
        let v = key
            .split('.')
            .fold(Some(payload), |acc, seg| acc.and_then(|v| v.get(seg)));
        let text = match v {
            Some(Value::String(s)) => s.clone(),
            Some(other) if !other.is_null() => other.to_string(),
            _ => String::new(),
        };
        out.push_str(text.trim());
        rest = &rest[at + end + 2..];
    }
    out.push_str(rest);
    out
}

fn render_template(template: &str, payload: &Value) -> String {
    let mut out = String::new();
    let mut rest = template;
    while let Some(at) = rest.find("${payload.") {
        let Some(end) = rest[at..].find('}') else { break };
        out.push_str(&rest[..at]);
        let path = &rest[at + "${payload.".len()..at + end];
        let v = payload.pointer(&format!("/{}", path.replace('.', "/")));
        let text = match v {
            Some(Value::String(s)) => s.clone(),
            Some(Value::Null) | None => String::new(),
            Some(other) => other.to_string(),
        };
        out.push_str(&text);
        rest = &rest[at + end + 1..];
    }
    out.push_str(rest);
    out
}

fn render_params(front: &Value, payload: &Value) -> Map<String, Value> {
    let mut out = Map::new();
    if let Some(map) = front.get("params").and_then(Value::as_object) {
        for (k, v) in map {
            let rendered = match v {
                Value::String(s) => render_template(s, payload),
                other => other.to_string(),
            };
            out.insert(k.clone(), json!(rendered));
        }
    }
    out
}

fn entry_json(root: &Path, e: &Entry) -> Value {
    let team = e.team.clone();
    let activity = e.activity.clone();
    let triggers = e.front.get("triggers").and_then(Value::as_array).cloned().unwrap_or_default();
    let labels: Vec<String> = triggers.iter().map(trigger_name).collect();
    let id = automation_id(&team, &activity, &e.id);
    let (last, next, last_run_id) = state_of(root, &id);
    let mut obj = e.front.as_object().cloned().unwrap_or_default();
    obj.insert("id".into(), json!(e.id));
    obj.insert("team".into(), json!(team));
    obj.insert("activity".into(), json!(activity));
    obj.insert("prompt".into(), json!(e.body));
    obj.insert("path".into(), json!(e.path.to_string_lossy()));
    obj.insert("trigger".into(), json!(labels.first().cloned().unwrap_or_default()));
    obj.insert("triggerLabels".into(), json!(labels.clone()));
    obj.insert("triggerDetail".into(), json!(labels.join(" \u{00b7}")));
    obj.insert("lastRunAt".into(), json!(last.as_deref().and_then(|s| chrono::DateTime::parse_from_rfc3339(s).ok()).map(|d| d.timestamp_millis() as u64).unwrap_or(0)));
    obj.insert("lastRunIso".into(), json!(last.unwrap_or_default()));
    obj.insert("nextRun".into(), json!(next));
    obj.insert("lastRunId".into(), json!(last_run_id));
    Value::Object(obj)
}

fn state_of(root: &Path, id: &str) -> (Option<String>, i64, Option<i64>) {
    crate::db::with(root, |c| {
        c.query_row(
            "SELECT last_run_at, next_run_at, last_run_id FROM automation_state WHERE automation_id = ?1",
            [id],
            |r| Ok((r.get::<_, Option<String>>(0)?, r.get::<_, i64>(1)?, r.get::<_, Option<i64>>(2)?)),
        )
        .ok()
    })
    .ok()
    .flatten()
    .unwrap_or((None, 0, None))
}

fn write_state(root: &Path, id: &str, last_run_at: Option<&str>, next_run_at: i64, last_run_id: Option<i64>) {
    let now = crate::db::now_iso();
    let _ = crate::db::with(root, |c| {
        c.execute(
            "INSERT INTO automation_state (automation_id, last_run_at, next_run_at, last_run_id, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5)
             ON CONFLICT(automation_id) DO UPDATE SET
               last_run_at = COALESCE(excluded.last_run_at, automation_state.last_run_at),
               next_run_at = excluded.next_run_at,
               last_run_id = COALESCE(excluded.last_run_id, automation_state.last_run_id),
               updated_at = excluded.updated_at",
            rusqlite::params![id, last_run_at, next_run_at, last_run_id, now],
        )
    });
}

fn schedule_next(root: &Path, e: &Entry) {
    let team = e.team.as_str();
    let activity = e.activity.as_str();
    let id = automation_id(team, activity, &e.id);
    let enabled = e.front.get("enabled").and_then(Value::as_bool).unwrap_or(true);
    let cron = schedule_cron(&e.front);
    let next = if enabled {
        cron.as_deref().and_then(|c| next_after(c, now_ms())).map(|n| n as i64).unwrap_or(0)
    } else { 0 };
    let (_, prev_next, _) = state_of(root, &id);
    let next = if next > 0 && (prev_next == 0 || next < prev_next) { next } else { next };
    write_state(root, &id, None, next, None);
}

fn schedule_cron(front: &Value) -> Option<String> {
    front
        .get("triggers")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .find_map(|t| {
            (t.get("provider").and_then(Value::as_str) == Some("schedule"))
                .then(|| t.pointer("/schedule/cron").and_then(Value::as_str).map(str::to_string))
                .flatten()
        })
}

pub fn list(root: &Path) -> Value {
    list_scoped(root, "", "")
}

pub fn list_scoped(root: &Path, team: &str, activity: &str) -> Value {
    let rows: Vec<Value> = collect(root)
        .iter()
        .map(|e| entry_json(root, e))
        .filter(|a| {
            if !crate::scope::is_set(team, activity) { return true; }
            a.get("team").and_then(Value::as_str) == Some(team)
                && a.get("activity").and_then(Value::as_str) == Some(activity)
        })
        .collect();
    json!({ "automations": rows })
}

fn normalize_triggers(body: &Value, name: &str) -> Vec<Value> {
    if let Some(list) = body.get("triggers").and_then(Value::as_array).filter(|t| !t.is_empty()) {
        return list.clone();
    }
    let mut out = Vec::new();
    let cron = body.get("cron").and_then(Value::as_str).unwrap_or_default().trim();
    if !cron.is_empty() {
        out.push(json!({ "provider": "schedule", "event": "cron_fired", "schedule": { "name": name, "cron": cron } }));
    }
    let webhook = body.get("webhook").and_then(Value::as_str).unwrap_or_default().trim();
    if !webhook.is_empty() {
        out.push(json!({ "provider": "webhook", "event": "received", "filter": { "webhook_ids": [webhook] } }));
    }
    out
}

pub fn upsert(root: &Path, body: &Value) -> Result<String, String> {
    let human = body.get("name").and_then(Value::as_str).unwrap_or_default().trim().to_string();
    if human.is_empty() {
        return Err("an automation needs a name".into());
    }
    let existing_id = body.get("id").and_then(Value::as_str).map(str::trim).filter(|s| !s.is_empty()).map(str::to_string);
    let id = existing_id.clone().unwrap_or_else(|| slugify(&human));
    if id.contains('/') || id.contains("..") {
        return Err("automation name cannot contain '/'".into());
    }
    let (scope_team, scope_activity) = crate::scope::from_body(body);
    let existing = collect(root).into_iter().find(|e| e.id == id);
    let old_front = existing.as_ref().map(|e| e.front.clone()).unwrap_or_else(|| json!({}));
    let team = if !scope_team.is_empty() {
        scope_team
    } else {
        existing.as_ref().map(|e| e.team.clone()).unwrap_or_default()
    };
    let activity = if !scope_activity.is_empty() {
        scope_activity
    } else {
        existing.as_ref().map(|e| e.activity.clone()).unwrap_or_default()
    };
    if team.is_empty() || activity.is_empty() {
        return Err("an automation needs team and activity".into());
    }
    let job = body.get("job").and_then(Value::as_str).unwrap_or_default().trim().to_string();
    let project = body.get("project").and_then(Value::as_str).unwrap_or_default().trim().to_string();
    let stage = body.get("stage").and_then(Value::as_str).unwrap_or_default().trim().to_string();
    let agent = body.get("agent").and_then(Value::as_str).unwrap_or_default().trim().to_string();
    if !job.is_empty() && !project.is_empty() {
        return Err("an automation targets either a Job or a Chat Session, not both".into());
    }
    if job.is_empty() && project.is_empty() {
        return Err("an automation needs a target: job: or project:".into());
    }
    if !project.is_empty() && agent.is_empty() {
        return Err("a chat-session automation requires agent:".into());
    }
    let prompt = body
        .get("prompt")
        .and_then(Value::as_str)
        .map(str::to_string)
        .unwrap_or_else(|| existing.as_ref().map(|e| e.body.clone()).unwrap_or_default());
    let triggers = normalize_triggers(body, &id);
    if triggers.is_empty() {
        return Err("an automation needs at least one trigger".into());
    }
    for t in &triggers {
        if let Some(cron) = t.pointer("/schedule/cron").and_then(Value::as_str) {
            validate_cron(cron)?;
        }
    }
    let mut front = Map::new();
    front.insert("name".into(), json!(human));
    front.insert("enabled".into(), json!(body.get("enabled").and_then(Value::as_bool).unwrap_or_else(|| old_front.get("enabled").and_then(Value::as_bool).unwrap_or(true))));
    if !job.is_empty() {
        front.insert("job".into(), json!(job));
        if !stage.is_empty() {
            front.insert("stage".into(), json!(stage));
        }
    } else {
        front.insert("project".into(), json!(project));
        if !agent.is_empty() {
            front.insert("agent".into(), json!(agent));
        }
    }
    if let Some(params) = body.get("params").and_then(Value::as_object).filter(|m| !m.is_empty()) {
        front.insert("params".into(), Value::Object(params.clone()));
    }
    front.insert("triggers".into(), Value::Array(triggers));
    let dir = automations_dir(root, &team, &activity);
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let path = dir.join(format!("{id}.md"));
    std::fs::write(&path, crate::factory::defs::markdown(&Value::Object(front), &prompt)).map_err(|e| e.to_string())?;
    if let Some(prev) = &existing_id {
        if let Some(e) = collect(root).into_iter().find(|e| e.id == id) {
            if e.path != path {
                let _ = std::fs::remove_file(&e.path);
            }
        }
        if prev != &id {
            let old = dir.join(format!("{prev}.md"));
            let _ = std::fs::remove_file(old);
        }
    } else if let Some(old) = existing.as_ref() {
        if old.path != path {
            let _ = std::fs::remove_file(&old.path);
        }
    }
    if let Some(e) = collect(root).into_iter().find(|e| e.id == id) {
        schedule_next(root, &e);
    }
    Ok(id)
}

pub fn remove(root: &Path, id: &str) -> Result<(), String> {
    if id.trim().is_empty() {
        return Err("which automation?".into());
    }
    let Some(e) = collect(root).into_iter().find(|e| e.id == id) else {
        return Err("no such automation".into());
    };
    if !e.path.is_file() {
        return Err("no such automation".into());
    }
    std::fs::remove_file(&e.path).map_err(|err| err.to_string())?;
    let aid = automation_id(&e.team, &e.activity, id);
    let _ = crate::db::with(root, |c| {
        c.execute("DELETE FROM automation_state WHERE automation_id = ?1", [&aid])
    });
    Ok(())
}

pub fn set_enabled(root: &Path, id: &str, enabled: bool) -> Result<(), String> {
    let Some(e) = collect(root).into_iter().find(|e| e.id == id) else {
        return Err("no such automation".into());
    };
    if !e.path.is_file() {
        return Err("no such automation".into());
    }
    let (mut front, body) = load_file(&e.path).ok_or("could not read automation")?;
    if let Some(obj) = front.as_object_mut() {
        obj.insert("enabled".into(), json!(enabled));
    }
    std::fs::write(&e.path, crate::factory::defs::markdown(&front, &body)).map_err(|err| err.to_string())?;
    if let Some(e) = collect(root).into_iter().find(|e| e.id == id) {
        schedule_next(root, &e);
    }
    Ok(())
}

fn record_run(root: &Path, team: &str, activity: &str, name: &str, triggered_by: &str, session_id: Option<&str>, run_id: Option<i64>, outcome: &str) {
    let _ = crate::db::with(root, |c| {
        c.execute(
            "INSERT INTO automation_runs (team, activity, automation, triggered_by, fired_at, session_id, run_id, outcome)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
            rusqlite::params![team, activity, name, triggered_by, crate::db::now_iso(), session_id, run_id, outcome],
        )
    });
}

/// Deterministic announcement posted straight to the slack MCP server when a
/// webhook event instantiates a chat session — before inference begins.
fn announce_session(root: &Path, sid: &str, team: &str, activity: &str, payload: &Value) {
    let Some(base) = crate::config_public_url(&crate::paths::data_dir(root)) else { return };
    let channel = payload.get("channel").and_then(Value::as_str).unwrap_or_default().trim();
    if channel.is_empty() {
        return;
    }
    let thread_ts = payload.get("reply_in_thread").and_then(Value::as_str).map(str::to_string);
    let short = if sid.len() == 32 && sid.chars().all(|c| c.is_ascii_hexdigit()) { &sid[..6] } else { sid };
    let text = format!("Started new [chat session]({base}/team/{team}/activity/{activity}/sessions/{short})");
    let Some(server) = angela::mcp_presets::preset("slack", root)
        .and_then(|spec| spec.url)
    else { return };
    let body = json!({
        "jsonrpc": "2.0",
        "id": 1,
        "method": "tools/call",
        "params": { "name": "webhook_reply", "arguments": { "channel": channel, "thread_ts": thread_ts, "text": text } },
    });
    let client = reqwest::blocking::Client::builder().timeout(std::time::Duration::from_secs(10)).build();
    let Ok(client) = client else { return };
    match client.post(&server).json(&body).send() {
        Ok(_) => {}
        Err(err) => eprintln!("automation session announcement failed: {err}"),
    }
}

pub fn fire(
    root: &Path,
    e: &Entry,
    triggered_by: &str,
    payload: &Value,
    title_tpl: Option<&str>,
    ref_tpl: Option<&str>,
) -> Result<Value, String> {
    let team = e.team.clone();
    let activity = e.activity.clone();
    let aid = automation_id(&team, &activity, &e.id);
    let human = e.front.get("name").and_then(Value::as_str).unwrap_or(&e.id).to_string();
    let params = render_params(&e.front, payload);
    let job = e.front.get("job").and_then(Value::as_str).unwrap_or_default().trim().to_string();
    let project = e.front.get("project").and_then(Value::as_str).unwrap_or_default().trim().to_string();
    let agent = e.front.get("agent").and_then(Value::as_str).unwrap_or_default().trim().to_string();
    let source = match triggered_by {
        "cron" => "cron",
        "webhook" => "webhook",
        _ => "manual",
    };
    let result: Value;
    let session_id: Option<String>;
    let run_id: Option<i64>;
    if !job.is_empty() {
        let body = json!({ "params": Value::Object(params.clone()), "event": payload });
        let enq = crate::jobs::queue::enqueue(root, &job, source, &body, None, None, None, None)
            .map_err(|e| e.message)?;
        session_id = enq.get("sessionId").and_then(Value::as_str).map(str::to_string);
        run_id = enq.get("runId").and_then(Value::as_i64);
        result = json!({ "job": job, "enqueued": enq });
    } else if !project.is_empty() {
        let title = match title_tpl.filter(|t| !t.trim().is_empty()) {
            Some(tpl) => {
                let rendered = render_title(tpl, payload);
                if rendered.trim().is_empty() {
                    format!("{} · {}", human, chrono::Local::now().format("%H:%M"))
                } else {
                    rendered
                }
            }
            None => format!("{} · {}", human, chrono::Local::now().format("%H:%M")),
        };
        let args = json!({
            "title": title,
            "from": "automation",
            "project": project,
            "team": team,
            "activity": activity,
        });
        // Webhook `referenceId`: a {{key}} template over the payload that
        // uniquely identifies the source request (e.g. a Slack thread). The
        // rendered id is stored on the conversation; later deliveries with
        // the same id reuse the live session instead of forking a new one.
        let reference = ref_tpl
            .filter(|t| !t.trim().is_empty())
            .map(|t| render_title(t, payload).trim().to_string())
            .filter(|r| !r.is_empty());
        let existing = reference.as_ref().and_then(|r| {
            crate::db::with(root, |c| {
                c.query_row(
                    "SELECT id FROM conversation WHERE webhook_ref = ?1 AND COALESCE(team,'') = ?2 AND COALESCE(activity,'') = ?3",
                    rusqlite::params![r, team, activity],
                    |row| row.get::<_, String>(0),
                )
                .ok()
            })
            .ok()
            .flatten()
        });
        let (sid, reused) = match existing {
            Some(id) => (id, true),
            None => {
                let sid = crate::mcp::session_create(&args)?;
                if let Some(r) = reference.as_ref() {
                    let _ = crate::db::with(root, |c| {
                        c.execute("UPDATE conversation SET webhook_ref = ?1 WHERE id = ?2", rusqlite::params![r, sid])
                    });
                }
                (sid, false)
            }
        };
        if triggered_by == "webhook" {
            // Bank one webhook_reply on the session: channel/thread are
            // injected at dispatch; the counter is the per-session gate.
            let channel = payload.get("channel").and_then(Value::as_str).unwrap_or_default().trim().to_string();
            let thread = payload.get("reply_in_thread").and_then(Value::as_str).map(str::to_string);
            if !channel.is_empty() {
                let _ = crate::db::with(root, |c| {
                    c.execute(
                        "UPDATE conversation SET webhook_channel = ?1, webhook_thread = ?2,
                             webhook_pending = webhook_pending + 1,
                             webhook_total = webhook_total + 1 WHERE id = ?3",
                        rusqlite::params![channel, thread, sid],
                    )
                });
            }
            if !reused {
                announce_session(root, &sid, &team, &activity, payload);
            }
        }
        let prompt = render_template(&e.body, payload);
        if !prompt.trim().is_empty() {
            let s = sid.clone();
            let a = agent.clone();
            std::thread::spawn(move || {
                if let Err(err) = crate::mcp::chat_session_prompt(&json!({
                    "sessionId": s,
                    "prompt": prompt,
                    "from": "automation",
                    "agent": a,
                })) {
                    eprintln!("automation chat turn failed: {err}");
                }
            });
        }
        session_id = Some(sid.clone());
        run_id = None;
        result = json!({ "sessionId": sid, "project": project, "agent": agent });
    } else {
        return Err("automation has no target".into());
    }
    let _ = aid;
    let cron = schedule_cron(&e.front);
    let next = cron.as_deref().and_then(|c| next_after(c, now_ms())).map(|n| n as i64).unwrap_or(0);
    write_state(root, &aid, Some(&crate::db::now_iso()), next, run_id);
    record_run(root, &team, &activity, &e.id, source, session_id.as_deref(), run_id, "ok");
    Ok(result)
}

pub fn simulate(root: &Path, body: &Value) -> Result<Value, String> {
    let id = body.get("id").and_then(Value::as_str).unwrap_or_default().trim().to_string();
    if id.is_empty() {
        return Err("which automation?".into());
    }
    let e = collect(root)
        .into_iter()
        .find(|e| e.id == id)
        .ok_or("no such automation")?;
    let user = body.get("user").and_then(Value::as_str).unwrap_or_default();
    let text = body.get("text").and_then(Value::as_str).unwrap_or_default();
    let payload = body
        .get("payload")
        .cloned()
        .unwrap_or_else(|| json!({ "user": user, "text": text }));
    let result = fire(root, &e, "manual", &payload, None, None)?;
    Ok(json!({ "fired": id, "result": result, "payload": payload }))
}

struct RecordingSink {
    assistant_filter: crate::assistant_text::StreamFilter,
    session_id: String,
    prompt: String,
    turn_id: Option<u64>,
}

impl ResponseSink for RecordingSink {
    fn json(&mut self, _status: u16, body: &Value) {
        eprintln!("automation turn for {} answered json: {}", self.session_id, body);
    }
    fn begin_ndjson(&mut self) {
        self.turn_id = Some(crate::events::begin_turn(&self.session_id, Vec::new(), self.prompt.clone()));
    }
    fn row(&mut self, value: &Value) -> bool {
        if let Some(id) = self.turn_id {
            for row in self.assistant_filter.process(value) { crate::events::turn_row(id, &row); }
        }
        true
    }
    fn end(&mut self) {
        if let Some(id) = self.turn_id.take() {
            for row in self.assistant_filter.finish() { crate::events::turn_row(id, &row); }
            crate::events::end_turn(id);
        }
    }
}

pub fn submit_prompt(session_id: &str, content: String, agent: String, model: String) {
    spawn_turn(session_id, content, agent, model, "coordinator", "", "");
}

fn spawn_turn(
    session_id: &str,
    content: String,
    agent: String,
    model: String,
    tab_id: &str,
    from: &str,
    direct_reply_to: &str,
) {
    let server = crate::api::angela(0);
    let session_id = session_id.to_string();
    let tab_id = tab_id.to_string();
    let from = from.to_string();
    let direct_reply_to = direct_reply_to.to_string();
    std::thread::spawn(move || {
        let mut sink = RecordingSink {
            session_id: session_id.clone(),
            prompt: content.clone(),
            turn_id: None,
            assistant_filter: crate::assistant_text::StreamFilter::default(),
        };
        let mut body = json!({
            "content": content,
            "sessionId": session_id,
            "tabId": tab_id,
            "agent": if agent.is_empty() { Value::Null } else { json!(agent) },
            "model": if model.is_empty() { Value::Null } else { json!(model) },
            "from": if from.is_empty() { Value::Null } else { json!(from) },
        });
        if !direct_reply_to.is_empty() {
            body["directReply"] = json!(true);
            body["directReplyTo"] = json!(direct_reply_to);
        }
        let req = ARequest {
            method: "POST".to_string(),
            path: "/api/chat".to_string(),
            query: String::new(),
            headers: BTreeMap::new(),
            body: serde_json::to_vec(&body)
            .unwrap_or_default(),
        };
        server.dispatch(&req, &mut sink);
    });
}

pub fn recover_queue() {
    let server = crate::api::angela(0);
    let rows = server.state.store.queue_all();
    if rows.is_empty() {
        return;
    }
    eprintln!("queue: re-submitting {} message(s) left waiting", rows.len());
    for row in rows {
        let Some(session) = row.get("sessionId").and_then(Value::as_str).map(str::to_string) else {
            continue;
        };
        let Some(id) = row.get("id").and_then(Value::as_str) else {
            continue;
        };
        server.state.store.queue_remove(&session, id);
        spawn_turn(
            &session,
            row.get("text").and_then(Value::as_str).unwrap_or_default().to_string(),
            row.get("agent").and_then(Value::as_str).unwrap_or_default().to_string(),
            row.get("model").and_then(Value::as_str).unwrap_or_default().to_string(),
            row.get("tabId").and_then(Value::as_str).unwrap_or_default(),
            row.get("from").and_then(Value::as_str).unwrap_or_default(),
            row.get("directReplyTo").and_then(Value::as_str).unwrap_or_default(),
        );
    }
    crate::events::bump_queues();
}

fn tick(root: &Path) {
    let now = now_ms();
    for e in collect(root) {
        let enabled = e.front.get("enabled").and_then(Value::as_bool).unwrap_or(true);
        if !enabled { continue; }
        let Some(cron) = schedule_cron(&e.front) else { continue };
        let team = e.team.as_str();
        let activity = e.activity.as_str();
        let aid = automation_id(team, activity, &e.id);
        let (_, next, _) = state_of(root, &aid);
        if next == 0 || next as u64 > now {
            if next == 0 {
                if let Some(n) = next_after(&cron, now) {
                    write_state(root, &aid, None, n as i64, None);
                }
            }
            continue;
        }
        let payload = json!({ "schedule": cron, "firedAt": now });
        match fire(root, &e, "cron", &payload, None, None) {
            Ok(_) => crate::events::bump_jobs(),
            Err(err) => eprintln!("automation {}: {err}", e.id),
        }
    }
}

pub fn start() {
    std::thread::spawn(|| {
        loop {
            let root = crate::api::project_root();
            tick(&root);
            std::thread::sleep(Duration::from_secs(20));
        }
    });
}

fn webhook_docs(root: &Path, team: &str, name: &str) -> Vec<(String, Value)> {
    let mut out = Vec::new();
    for r in crate::resources::kind(root, "Webhook") {
        let doc_team = crate::resources::meta(&r.doc, "team")
            .map(str::to_string)
            .or_else(|| r.team.clone());
        if doc_team.as_deref() != Some(team) {
            continue;
        }
        let doc_name = crate::resources::name_of(&r.doc, &r.stem());
        if doc_name != name {
            continue;
        }
        let activity = crate::resources::meta(&r.doc, "activity")
            .map(str::to_string)
            .or_else(|| r.scope().map(|s| s.1))
            .unwrap_or_default();
        out.push((activity, r.doc));
    }
    if out.is_empty() {
        let path = crate::paths::data_dir(root).join("webhooks").join(format!("{name}.yaml"));
        if let Ok(text) = std::fs::read_to_string(&path) {
            if let Ok(doc) = crate::jobs::yaml::parse(&text) {
                out.push((String::new(), doc));
            }
        }
    }
    out
}

pub(crate) fn secret_value(root: &Path, secret_name: &str) -> String {
    if let Ok(v) = std::env::var(secret_name) {
        if !v.trim().is_empty() { return v; }
    }
    let path = crate::paths::data_dir(root).join(".secrets.yaml");
    if let Ok(text) = std::fs::read_to_string(&path) {
        if let Ok(doc) = crate::jobs::yaml::parse(&text) {
            if let Some(s) = doc.get(secret_name).and_then(Value::as_str) {
                return s.to_string();
            }
        }
    }
    String::new()
}

pub fn deliver_webhook(root: &Path, team: &str, name: &str, method: &str, headers: &[(String, String)], query: &str, raw: &[u8]) -> Option<crate::factory::intake::Reply> {
    let _ = query;
    let matching: Vec<Entry> = collect(root)
        .into_iter()
        .filter(|e| {
            e.team == team
                && e.front
                    .get("triggers")
                    .and_then(Value::as_array)
                    .map(|ts| ts.iter().any(|t| {
                        t.get("provider").and_then(Value::as_str) == Some("webhook")
                            && t.pointer("/filter/webhook_ids")
                                .and_then(Value::as_array)
                                .map(|ids| ids.iter().any(|i| i.as_str() == Some(name)))
                                .unwrap_or(false)
                    }))
                    .unwrap_or(false)
        })
        .collect();
    let docs = webhook_docs(root, team, name);
    if matching.is_empty() && docs.is_empty() {
        return None;
    }
    let doc_activities: std::collections::HashSet<String> = docs.iter().map(|(a, _)| a.clone()).collect();
    let matching: Vec<Entry> = if docs.is_empty() {
        matching
    } else {
        matching.into_iter().filter(|e| doc_activities.contains(&e.activity)).collect()
    };
    let make = |status: u16, body: Value| crate::factory::intake::Reply { status, body, headers: vec![] };
    if method != "POST" {
        return Some(make(405, json!({ "error": "webhooks accept POST only" })));
    }
    let doc = docs.first().map(|(_, d)| d.clone()).unwrap_or_else(|| json!({ "enabled": true }));
    let enabled = crate::resources::field(&doc, "enabled")
        .and_then(Value::as_bool)
        .or_else(|| doc.get("enabled").and_then(Value::as_bool))
        .unwrap_or(true);
    if !enabled {
        return Some(make(404, json!({ "error": format!("webhook '{name}' is disabled") })));
    }
    let secret_name_value = crate::resources::field(&doc, "secretName")
        .or_else(|| doc.get("secretName"))
        .and_then(Value::as_str)
        .map(str::to_string)
        .unwrap_or_default();
    if let Some(secret_name) = Some(secret_name_value.as_str()).filter(|s| !s.is_empty()) {
        let secret = secret_value(root, secret_name);
        let bearer = headers
            .iter()
            .find(|(k, _)| k.eq_ignore_ascii_case("authorization"))
            .map(|(_, v)| v.trim().trim_start_matches("Bearer ").trim_start_matches("bearer ").to_string())
            .unwrap_or_default();
        if secret.is_empty() || bearer != secret {
            return Some(make(401, json!({ "error": "webhook rejected the delivery" })));
        }
    }
    let mut body: Value = match serde_json::from_slice(raw) {
        Ok(v @ (Value::Object(_) | Value::Array(_))) => v,
        _ => return Some(make(400, json!({ "error": "the delivery body must be JSON" }))),
    };
    // Fill {{workspace}} from the scope's mcp.yaml (spec.slack.workspace) when
    // the sender did not provide one — it is config, not payload data.
    if let Value::Object(map) = &mut body {
        let ws_missing = match map.get("workspace") {
            None => true,
            Some(Value::Null) => true,
            Some(Value::String(s)) if s.trim().is_empty() => true,
            _ => false,
        };
        if ws_missing {
            let activity0 = matching
                .first()
                .map(|e| e.activity.clone())
                .or_else(|| docs.first().map(|(a, _)| a.clone()));
            if let Some(activity0) = activity0 {
                let p = crate::paths::data_dir(root)
                    .join("teams")
                    .join(&team)
                    .join(&activity0)
                    .join("mcp.yaml");
                if let Ok(text) = std::fs::read_to_string(&p) {
                    if let Ok(doc) = crate::jobs::yaml::parse(&text) {
                        if let Some(ws) = doc
                            .pointer("/spec/slack/workspace")
                            .and_then(Value::as_str)
                            .filter(|s| !s.is_empty())
                        {
                            map.insert("workspace".to_string(), json!(ws));
                        }
                    }
                }
            }
        }
    }
    let delivery_id = headers
        .iter()
        .find(|(k, _)| k.eq_ignore_ascii_case("x-github-delivery") || k.eq_ignore_ascii_case("webhook-id"))
        .map(|(_, v)| v.clone())
        .unwrap_or_else(|| format!("sha256:{:x}", chrono::Utc::now().timestamp_millis()));
    let activity = matching
        .first()
        .map(|e| e.activity.clone())
        .or_else(|| docs.first().map(|(a, _)| a.clone()))
        .unwrap_or_default();
    let inserted = crate::db::with(root, |c| {
        c.execute(
            "INSERT OR IGNORE INTO webhook_log_entries (team, activity, webhook, delivery_id, status, outcome, bytes, created_at)
             VALUES (?1, ?2, ?3, ?4, 202, 'accepted', ?5, ?6)",
            rusqlite::params![team, activity, name, delivery_id, raw.len() as i64, crate::db::now_iso()],
        )
        .unwrap_or(0)
    })
    .unwrap_or(0);
    if inserted == 0 {
        return Some(make(202, json!({ "accepted": true, "duplicate": true, "deliveryId": delivery_id })));
    }
    let title_tpl = docs
        .first()
        .and_then(|(_, d)| d.pointer("/spec/titleTemplate"))
        .and_then(Value::as_str);
    let ref_tpl = docs
        .first()
        .and_then(|(_, d)| d.pointer("/spec/referenceId"))
        .and_then(Value::as_str);
    let mut runs = Vec::new();
    let mut errors = Vec::new();
    for e in &matching {
        match fire(root, e, "webhook", &body, title_tpl, ref_tpl) {
            Ok(v) => runs.push(v),
            Err(err) => errors.push(json!({ "automation": e.id, "error": err })),
        }
    }
    let outcome = format!("matched {}", matching.iter().map(|e| e.id.clone()).collect::<Vec<_>>().join(", "));
    let run_id = runs.iter().find_map(|r| r.get("runId").and_then(|v| v.get("runId")).and_then(Value::as_i64).or_else(|| r.get("runId").and_then(Value::as_i64)));
    let session_id = runs.iter().find_map(|r| r.get("sessionId").and_then(Value::as_str).map(str::to_string));
    let _ = crate::db::with(root, |c| {
        c.execute(
            "UPDATE webhook_log_entries SET outcome = ?4, run_id = ?5, session_id = ?6 WHERE team = ?1 AND activity = ?2 AND webhook = ?3 AND delivery_id = ?7",
            rusqlite::params![team, activity, name, outcome, run_id, session_id, delivery_id],
        )
    });
    Some(make(202, json!({ "accepted": true, "deliveryId": delivery_id, "matched": matching.iter().map(|e| e.id.clone()).collect::<Vec<_>>(), "runs": runs, "errors": errors })))
}

pub fn ensure_schedules(root: &Path) {
    for e in collect(root) {
        schedule_next(root, &e);
    }
}
