use rustex1_devserver::{State, Stream};
use serde_json::{json, Value};
use std::sync::{Arc, Condvar, Mutex, OnceLock};
use std::collections::{HashMap, HashSet};
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

#[derive(Default)]
struct Snapshot {
    values: [Option<Value>; TOPICS.len()],
    versions: [u64; TOPICS.len()],
    chat_views: HashMap<String, usize>,
    turns: HashMap<u64, Turn>,
    turn_version: u64,
    read_version: u64,
    reads: HashMap<(i64, String), (u64, Instant, Vec<String>)>,
}

pub fn session_read(user_id: i64, session_id: &str, turns: Vec<String>) {
    let f = feed();
    let mut s = f.snapshot.lock().unwrap();
    s.read_version += 1;
    let version = s.read_version;
    s.reads.retain(|_, (_, at, _)| at.elapsed() < Duration::from_secs(120));
    s.reads.insert((user_id, session_id.to_string()), (version, Instant::now(), turns));
    f.changed.notify_all();
}
struct Turn {
    client: String,
    session_id: String,
    baseline: Vec<Value>,
    prompt: String,
    rows: Vec<Value>,
    completed: Option<Instant>,
    completed_at_ms: Option<u64>,
}

struct Feed {
    snapshot: Mutex<Snapshot>,
    changed: Condvar,
}
fn feed() -> &'static Feed {
    static FEED: OnceLock<Feed> = OnceLock::new();
    FEED.get_or_init(|| Feed {
        snapshot: Mutex::new(Snapshot::default()),
        changed: Condvar::new(),
    })
}
pub fn bump_sessions() {
    publish(0, crate::api::sessions(0));
}

pub fn bump_queues() {
    if watched(4) { publish(4, crate::api::queues_topic(0)); }
}

pub fn bump_jobs() {
    if watched(5) { publish(5, crate::api::jobs_topic(0)); }
    bump_blueprint();
    if watched(12) { publish(12, factory_runs_topic()); }
}

fn factory_runs_topic() -> Value {
    let root = crate::api::project_root();
    let factories = crate::db::with(&root, |c| crate::factory::store::list_factories(c, None)).unwrap_or_default();
    let mut teams = serde_json::Map::new();
    for factory in factories {
        let team = factory["teamSlug"].as_str().unwrap_or_default();
        let slug = factory["slug"].as_str().unwrap_or_default();
        if let Ok(value) = crate::factory::registry::runs(&root, team, slug) {
            let factories = teams.entry(team.to_string()).or_insert_with(|| json!({}));
            factories[slug] = value["runs"].clone();
        }
    }
    Value::Object(teams)
}

fn factory_runs_visible_to(viewer: Option<i64>, value: &Value) -> Value {
    let Some(uid) = viewer else { return value.clone() };
    let Some(user) = crate::api::angela(0).state.store.identity().user_by_id(uid) else { return json!({}) };
    let root = crate::api::project_root();
    let allowed = crate::db::with(&root, |c| {
        value.as_object().into_iter().flat_map(|m| m.iter()).filter(|(team, _)| {
            crate::factory::store::team_by_slug(&root, team).is_some_and(|_| crate::factory::store::is_member(c, team, &user.name))
        }).map(|(team, rows)| (team.clone(), rows.clone())).collect()
    }).unwrap_or_default();
    Value::Object(allowed)
}

pub fn bump_blueprint() {
    if watched(11) { publish(11, blueprint_topic()); }
}

fn blueprint_topic() -> Value {
    let root = crate::api::project_root();
    let mut runs = serde_json::Map::new();
    for run in crate::db::with(&root, |c| {
        crate::jobs::store::list_runs(c, None, "all", 60)
    })
    .unwrap_or_default()
    {
        if run["kind"].as_str() != Some("cycle") {
            continue;
        }
        let Some(session) = run["sessionId"].as_str().filter(|s| !s.is_empty()) else { continue };
        let id = run["id"].as_i64().unwrap_or(0);
        let states = crate::factory::registry::run_stage_states(&root, id);
        let tasks = crate::factory::tasks::tasks(&root, id);
        let ask_stage = crate::factory::registry::question_node(&root, id, session, &tasks);
        let current_stage = tasks
            .iter()
            .rev()
            .find_map(|task| {
                (task["state"].as_str() == Some("running"))
                    .then(|| task["stage"].as_str().map(str::to_string))
                    .flatten()
            });
        let mut staged = std::collections::HashMap::new();
        for task in &tasks {
            let path = task["stage"].as_str().unwrap_or_default().to_string();
            if !path.is_empty() && path != "end" {
                let leaf = path.rsplit('/').next().unwrap_or(&path).to_string();
                staged.insert(leaf, true);
                staged.insert(path, true);
            }
        }
        let mut stages = serde_json::Map::new();
        for (name, state) in states {
            let retryable = staged.contains_key(&name);
            stages.insert(name.clone(), json!({ "state": state, "retryable": retryable, "runs": crate::factory::registry::stage_task_sessions(&tasks, &name) }));
        }
        for name in staged.keys() {
            if !stages.contains_key(name) {
                stages.insert(name.clone(), json!({ "state": "idle", "retryable": true, "runs": crate::factory::registry::stage_task_sessions(&tasks, name) }));
            }
        }
        runs.insert(
            session.to_string(),
            json!({
                "runId": id,
                "number": run["number"],
                "title": run["title"],
                "state": run["state"],
                "error": run["error"],
                "currentStage": current_stage,
                "live": matches!(run["state"].as_str(), Some("queued" | "running" | "blocked" | "posting" | "stopping")),
                "askStage": ask_stage,
                "request": run["env"].get("RUN_REQUEST").and_then(Value::as_str).unwrap_or(""),
                "startedAt": run["startedAt"],
                "stages": stages,
            }),
        );
    }
    json!({ "runs": Value::Object(runs) })
}

pub fn bump_inbox() {
    if watched(7) { publish(7, crate::api::inbox_topic(0)); }
}

pub fn bump_prs() {
    if watched(6) { publish(6, crate::api::prs_topic(0)); }
}

pub fn bump_targets() {
    if watched(13) { publish(13, json!({"changed": true})); }
}

pub(crate) fn publish_models(value: Value) {
    publish(1, value);
}
fn publish(index: usize, value: Value) {
    let f = feed();
    let mut s = f.snapshot.lock().unwrap();
    if s.values[index].as_ref() != Some(&value) {
        s.values[index] = Some(value);
        s.versions[index] += 1;
        f.changed.notify_all();
    }
}

pub fn stage_activity(session: &str, stage: Value) {
    let f = feed();
    let mut snapshot = f.snapshot.lock().unwrap();
    let previous = snapshot.values[10].as_ref().and_then(|v| v.get(session));
    if previous.unwrap_or(&Value::Null) == &stage { return; }
    let mut stages = snapshot.values[10].as_ref().and_then(Value::as_object).cloned().unwrap_or_default();
    if stage.is_null() { stages.remove(session); } else { stages.insert(session.to_string(), stage); }
    snapshot.values[10] = Some(Value::Object(stages));
    snapshot.versions[10] += 1;
    f.changed.notify_all();
}

pub fn begin_turn(session_id: &str, baseline: Vec<Value>, prompt: String) -> u64 {
    begin_client_turn("", session_id, baseline, prompt)
}

pub fn begin_client_turn(client: &str, session_id: &str, baseline: Vec<Value>, prompt: String) -> u64 {
    static NEXT: OnceLock<AtomicU64> = OnceLock::new();
    let id = NEXT.get_or_init(|| AtomicU64::new(SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_nanos() as u64)).fetch_add(1, Ordering::Relaxed);
    let f = feed();
    let mut s = f.snapshot.lock().unwrap();
    s.turns.retain(|_, t| t.completed.is_none_or(|at| at.elapsed() < Duration::from_secs(120)));
    s.turns.insert(id, Turn { client: client.to_string(), session_id: session_id.to_string(), baseline, prompt, rows: Vec::new(), completed: None, completed_at_ms: None });
    s.turn_version += 1;
    f.changed.notify_all();
    id
}

pub(crate) fn if_session_idle<T>(id: &str, f: impl FnOnce() -> T) -> Option<T> {
    let snapshot = feed().snapshot.lock().unwrap();
    if snapshot.turns.values().any(|turn| turn.session_id == id && turn.completed.is_none()) {
        return None;
    }
    Some(f())
}

pub fn turn_row(id: u64, row: &Value) {
    let f = feed();
    let mut s = f.snapshot.lock().unwrap();
    if let Some(turn) = s.turns.get_mut(&id) {
        turn.rows.push(row.clone());
        if row.get("type").and_then(Value::as_str) == Some("done") {
            turn.completed = Some(Instant::now());
            turn.completed_at_ms = Some(SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_millis() as u64);
        }
        s.turn_version += 1;
        f.changed.notify_all();
    }
}

pub fn end_turn(id: u64) {
    let f = feed();
    let mut s = f.snapshot.lock().unwrap();
    if let Some(turn) = s.turns.get_mut(&id) {
        if turn.completed.is_none() {
            turn.rows.push(json!({"type":"done", "ok":false, "error":"Turn ended unexpectedly", "sessionId":turn.session_id}));
            turn.completed = Some(Instant::now());
            turn.completed_at_ms = Some(SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_millis() as u64);
            s.turn_version += 1;
            f.changed.notify_all();
        }
    }
}

fn sandbox_delta(previous: &Value, current: &Value) -> Value {
    let mut patch = delta(previous, current, "sandboxes");
    if let Some(map) = patch.as_object_mut() {
        map.remove("projectRoot");
        map.insert("sboxUp".into(), current.get("sboxUp").cloned().unwrap_or(Value::Bool(false)));
    }
    patch
}

fn sandboxes_visible_to(viewer: Option<i64>, value: &Value) -> Value {
    let mut out = value.clone();
    let Some(rows) = out.get("sandboxes").and_then(Value::as_array).cloned() else {
        return out;
    };
    let keep: Vec<Value> = rows
        .into_iter()
        .filter(|r| {
            crate::api::sandbox_visible(
                viewer,
                r.get("agent").and_then(Value::as_str).unwrap_or_default(),
            )
        })
        .collect();
    if let Some(map) = out.as_object_mut() {
        map.insert("sandboxes".into(), Value::Array(keep));
    }
    out
}

fn visible_to(viewer: Option<i64>, value: &Value) -> Value {
    let Some(uid) = viewer else {
        return value.clone();
    };
    let Some(rows) = value.get("sessions").and_then(Value::as_array) else {
        return value.clone();
    };
    let names: Vec<String> = rows
        .iter()
        .filter_map(|r| r.get("id").and_then(Value::as_str).map(str::to_string))
        .collect();
    let keep: HashSet<String> = crate::api::visible_session_ids(Some(uid), &names)
        .into_iter()
        .collect();
    let mut out = value.clone();
    out["sessions"] = Value::Array(
        rows.iter()
            .filter(|r| {
                r.get("id")
                    .and_then(Value::as_str)
                    .is_some_and(|id| keep.contains(id))
            })
            .cloned()
            .collect(),
    );
    out
}

fn queues_visible_to(viewer: Option<i64>, value: &Value) -> Value {
    let Some(uid) = viewer else {
        return value.clone();
    };
    let Some(map) = value.get("queues").and_then(Value::as_object) else {
        return value.clone();
    };
    let names: Vec<String> = map.keys().cloned().collect();
    let keep: HashSet<String> = crate::api::visible_session_ids(Some(uid), &names)
        .into_iter()
        .collect();
    let mut out = value.clone();
    if let Some(outer) = out.as_object_mut() {
        outer.insert(
            "queues".into(),
            Value::Object(
                map.iter()
                    .filter(|(sid, _)| keep.contains(*sid))
                    .map(|(k, v)| (k.clone(), v.clone()))
                    .collect(),
            ),
        );
    }
    out
}

fn turn_visible(viewer: Option<i64>, session_id: &str) -> bool {
    crate::api::session_open_to(viewer, session_id, "read")
}

pub fn publish_shields() {
    publish(9, json!(if crate::auth::instance().shields_down() { "down" } else { "up" }));
}

pub fn start(state: Arc<State>) {
    publish_shields();
    let port = state.config.port;
    std::thread::spawn(move || {
        let server = crate::api::angela(port);
        let mut last = json!([]);
        loop {
            if !watched(3) {
                std::thread::sleep(Duration::from_secs(1));
                continue;
            }
            let up = match angela::sandbox::list_for_menu(&server.state.store) {
                Ok(mut rows) => {
                    crate::api::attach_sandbox_scopes(&crate::api::project_root(), &mut rows);
                    last = rows;
                    true
                }
                Err(_) => false,
            };
            publish(3, json!({
                "sandboxes": last,
                "sboxUp": up,
            }));
            std::thread::sleep(Duration::from_secs(2));
        }
    });
    std::thread::spawn(move || {
        let server = crate::api::angela(state.config.port);
        let mut session_at = Instant::now() - Duration::from_secs(4);
        let mut model_at = Instant::now() - Duration::from_secs(600);
        let mut jobs_at = Instant::now() - Duration::from_secs(3);
        let mut prs_at = Instant::now() - Duration::from_secs(3);
        let mut inbox_at = Instant::now() - Duration::from_secs(2);
        loop {
            if session_at.elapsed() >= Duration::from_secs(4) {
                publish(0, crate::api::sessions(state.config.port));
                session_at = Instant::now();
            }
            if model_at.elapsed() >= Duration::from_secs(600) {
                publish(1, crate::api::models());
                model_at = Instant::now();
            }
            if watched(4) { publish(4, crate::api::queues_topic(state.config.port)); }
            if jobs_at.elapsed() >= Duration::from_secs(2) {
                if watched(5) { publish(5, crate::api::jobs_topic(state.config.port)); }
                if watched(11) { publish(11, blueprint_topic()); }
                if watched(12) { publish(12, factory_runs_topic()); }
                jobs_at = Instant::now();
            }
            if prs_at.elapsed() >= Duration::from_secs(2) {
                if watched(6) { publish(6, crate::api::prs_topic(state.config.port)); }
                prs_at = Instant::now();
            }
            if watched(7) && inbox_at.elapsed() >= Duration::from_secs(2) {
                publish(7, crate::api::inbox_topic(state.config.port));
                inbox_at = Instant::now();
            }
            if watched(2) {
                let ids: Vec<String> = {
                    let snapshot = feed().snapshot.lock().unwrap();
                    if snapshot.chat_views.contains_key("") {
                        snapshot.values[0].as_ref().and_then(|v| v["sessions"].as_array())
                            .into_iter().flatten().filter_map(|v| v["id"].as_str().map(str::to_owned)).collect()
                    } else {
                        snapshot.chat_views.keys().cloned().collect()
                    }
                };
                let mut pending = serde_json::Map::new();
                for id in ids {
                    let questions = server.state.approvals.pending(&id);
                    if !questions.is_empty() {
                        pending.insert(id, json!(questions));
                    }
                }
                publish(2, Value::Object(pending));
            }
            {
                let mut snapshot = feed().snapshot.lock().unwrap();
                snapshot.turns.retain(|_, t| t.completed.is_none_or(|at| at.elapsed() < Duration::from_secs(120)));
            }
            std::thread::sleep(Duration::from_secs(1));
        }
    });
    std::thread::spawn(move || {
        if crate::aigw::url().is_none() {
            return;
        }
        loop {
            if watched(8) {
                let (legacy, queued) = {
                    let snapshot = feed().snapshot.lock().unwrap();
                    let queues = snapshot.values[4].as_ref().and_then(|v| v["queues"].as_object());
                    (snapshot.chat_views.contains_key(""), queues.is_some_and(|q| {
                        q.keys().any(|id| snapshot.chat_views.contains_key(id))
                    }))
                };
                if legacy || queued {
                    publish(8, crate::aigw::state());
                } else {
                    publish(8, Value::Null);
                }
            }
            std::thread::sleep(Duration::from_secs(1));
        }
    });

}

fn delta(previous: &Value, current: &Value, key: &str) -> Value {
    let old: HashMap<&str, &Value> = previous[key].as_array().into_iter().flatten()
        .filter_map(|row| Some((row["id"].as_str()?, row))).collect();
    let mut changed = Vec::new();
    let mut order = Vec::new();
    for row in current[key].as_array().into_iter().flatten() {
        let Some(id) = row["id"].as_str() else { continue };
        order.push(id);
        if old.get(id).copied() != Some(row) { changed.push(row); }
    }
    let present: HashSet<_> = order.iter().copied().collect();
    let removed: Vec<_> = old.keys().copied().filter(|id| !present.contains(id)).collect();
    json!({"changed":changed, "removed":removed, "order":order, "projectRoot":current.get("projectRoot")})
}

fn approval_delta(previous: &Value, current: &Value) -> Value {
    let old = previous.as_object();
    let new = current.as_object();
    let mut changed = serde_json::Map::new();
    if let Some(new) = new {
        for (key, value) in new {
            if old.and_then(|m| m.get(key)) != Some(value) {
                changed.insert(key.clone(), value.clone());
            }
        }
    }
    let removed: Vec<String> = old
        .into_iter()
        .flat_map(|m| m.keys())
        .filter(|key| new.and_then(|m| m.get(*key)).is_none())
        .cloned()
        .collect();
    json!({"changed":changed, "removed":removed})
}

const TOPICS: [&str; 14] = [
    "sessions", "models", "approvals", "sandboxes", "queues", "jobs", "prs",
    "inbox", "runtime", "shields", "stage-activity", "blueprint", "factory-runs",
    "targets",
];
static WATCHERS: [AtomicUsize; TOPICS.len()] = [const { AtomicUsize::new(0) }; TOPICS.len()];

fn watched(i: usize) -> bool {
    WATCHERS[i].load(Ordering::Relaxed) != 0
}

struct Subscription {
    topics: [bool; TOPICS.len()],
    view: String,
    session: String,
    client: String,
    run: String,
}

impl Subscription {
    fn new(query: &str) -> Self {
        let param = |k| crate::vcs::query_value(query, k);
        let view = param("view");
        let topics = TOPICS.map(|name| match view.as_str() {
            "" => true,
            "global" => matches!(name, "sessions" | "models" | "shields" | "targets"),
            "chat" => matches!(name, "approvals" | "sandboxes" | "queues" | "runtime" | "stage-activity"),
            "sandboxes" => name == "sandboxes",
            "jobs" | "run" => name == "jobs",
            "repos" | "worktrees" | "prs" | "pr" => name == "prs",
            "runs" => name == "factory-runs",
            "blueprint" => name == "blueprint",
            _ => false,
        });
        let session = if view == "chat" { param("session") } else { String::new() };
        if topics[2] {
            let mut snapshot = feed().snapshot.lock().unwrap();
            *snapshot.chat_views.entry(session.clone()).or_default() += 1;
        }
        for (i, enabled) in topics.iter().enumerate() {
            if *enabled { WATCHERS[i].fetch_add(1, Ordering::Relaxed); }
        }
        Self { topics, view, session, client: param("client"), run: param("run") }
    }

    fn filter(&self, name: &str, viewer: Option<i64>, value: &Value) -> Value {
        let session_rows = |rows: &Value| {
            let mut map = serde_json::Map::new();
            for (id, row) in rows.as_object().into_iter().flatten() {
                if (self.view.is_empty() || id == &self.session) && turn_visible(viewer, id) {
                    map.insert(id.clone(), row.clone());
                }
            }
            Value::Object(map)
        };
        match name {
            "sessions" => visible_to(viewer, value),
            "sandboxes" => sandboxes_visible_to(viewer, value),
            "queues" if self.view == "chat" => json!({"queues": session_rows(&value["queues"])}),
            "queues" => queues_visible_to(viewer, value),
            "approvals" | "stage-activity" => session_rows(value),
            "factory-runs" => factory_runs_visible_to(viewer, value),
            "blueprint" if !self.view.is_empty() => {
                let mut runs = serde_json::Map::new();
                for (sid, row) in value["runs"].as_object().into_iter().flatten() {
                    if (sid == &self.run || row["runId"].as_i64().is_some_and(|id| id.to_string() == self.run))
                        && turn_visible(viewer, sid) {
                        runs.insert(sid.clone(), row.clone());
                    }
                }
                json!({"runs": runs})
            }
            _ => value.clone(),
        }
    }
}

impl Drop for Subscription {
    fn drop(&mut self) {
        let mut snapshot = feed().snapshot.lock().unwrap();
        if self.topics[2] {
            if let Some(count) = snapshot.chat_views.get_mut(&self.session) {
                *count -= 1;
                if *count == 0 { snapshot.chat_views.remove(&self.session); }
            }
        }
        for (i, enabled) in self.topics.iter().enumerate() {
            if *enabled && WATCHERS[i].fetch_sub(1, Ordering::Relaxed) == 1 && matches!(i, 2..=8 | 11 | 12) {
                snapshot.values[i] = None;
            }
        }
    }
}

pub fn stream(out: &mut Stream<'_>, viewer: Option<i64>, query: &str) {
    let sub = Subscription::new(query);
    if out
        .start(
            200,
            &[
                ("content-type", "text/event-stream"),
                ("cache-control", "no-cache"),
                ("x-accel-buffering", "no"),
            ],
        )
        .is_err()
    {
        return;
    }
    let f = feed();
    let mut seen = [0; TOPICS.len()];
    let mut previous: [Option<Value>; TOPICS.len()] = std::array::from_fn(|_| None);
    let mut turns_seen: HashMap<u64, usize> = HashMap::new();
    let mut turn_version = 0;
    let mut read_version = 0;
    let mut initial = true;
    let mut last_write = Instant::now();
    loop {
        let mut guard = f.snapshot.lock().unwrap();
        if !initial && guard.versions == seen && guard.turn_version == turn_version && guard.read_version == read_version {
            let (g, _) = f
                .changed
                .wait_timeout(guard, Duration::from_secs(15).saturating_sub(last_write.elapsed()))
                .unwrap();
            guard = g;
        }
        let mut frames = Vec::new();
        for (i, name) in TOPICS.into_iter().enumerate() {
            if guard.versions[i] == seen[i] { continue; }
            seen[i] = guard.versions[i];
            if !sub.topics[i] || (name == "shields" && viewer.is_none()) { continue; }
            let Some(value) = &guard.values[i] else { continue };
            let current = if name == "runtime" && sub.view == "chat" {
                let queued = previous[4].as_ref().is_some_and(|v| v["queues"].get(&sub.session).is_some());
                if !queued || value.is_null() {
                    if previous[i].is_none() { continue; }
                    json!({"state":{"queue":{"waiting":0,"per_model_waiting":{}}}})
                } else {
                    let queue = &value["state"]["queue"];
                    json!({"state":{"queue":{"waiting":queue["waiting"], "per_model_waiting":queue["per_model_waiting"]}}})
                }
            } else {
                sub.filter(name, viewer, value)
            };
            if previous[i].as_ref() == Some(&current) { continue; }
            let diff = match (&previous[i], name) {
                (Some(old), "sessions") => Some(("sessions-delta", delta(old, &current, "sessions"))),
                (Some(old), "approvals") => Some(("approvals-delta", approval_delta(old, &current))),
                (Some(old), "sandboxes") => Some(("sandboxes-delta", sandbox_delta(old, &current))),
                _ => None,
            };
            if let Some((event, data)) = diff {
                frames.push(format!("event: {event}\ndata: {data}\n\n"));
            } else {
                frames.push(format!("event: {name}\ndata: {current}\n\n"));
            }
            previous[i] = Some(current);
            if name == "queues" { seen[8] = 0; }
        }
        if guard.turn_version != turn_version && matches!(sub.view.as_str(), "" | "chat" | "global") {
            turns_seen.retain(|id, _| guard.turns.contains_key(id));
            for (id, turn) in &guard.turns {
                if turns_seen.get(id) == Some(&turn.rows.len()) { continue; }
                if sub.view == "global" {
                    let Some(at) = turn.completed_at_ms else { continue };
                    if !turn.rows.last().is_some_and(|r| r["dequeued"] == true)
                        && turn_visible(viewer, &turn.session_id) {
                        let data = json!({"turnId":id.to_string(),"sessionId":turn.session_id,"completedAt":at});
                        frames.push(format!("event: turn-finished\ndata: {data}\n\n"));
                    }
                    turns_seen.insert(*id, turn.rows.len());
                    continue;
                }
                if sub.view == "chat" && (turn.session_id != sub.session
                    || (!sub.client.is_empty() && sub.client == turn.client)) {
                    continue;
                }
                if !turn_visible(viewer, &turn.session_id) { continue; }
                if let Some(offset) = turns_seen.get_mut(id) {
                    for (index, row) in turn.rows.iter().enumerate().skip(*offset) {
                        let data = json!({"turnId":id.to_string(), "sessionId":turn.session_id, "seq":index, "row":row});
                        frames.push(format!("event: turn-event\ndata: {data}\n\n"));
                    }
                    *offset = turn.rows.len();
                } else {
                    if !initial || turn.completed.is_none() {
                        let data = json!({"turnId":id.to_string(), "sessionId":turn.session_id,
                            "baseline":turn.baseline, "prompt":turn.prompt, "rows":turn.rows});
                        frames.push(format!("event: turn-snapshot\ndata: {data}\n\n"));
                    }
                    if initial && sub.view.is_empty() {
                        if let Some(at) = turn.completed_at_ms {
                            let data = json!({"turnId":id.to_string(), "sessionId":turn.session_id, "completedAt":at});
                            frames.push(format!("event: turn-finished\ndata: {data}\n\n"));
                        }
                    }
                    turns_seen.insert(*id, turn.rows.len());
                }
            }
        }
        turn_version = guard.turn_version;
        if !initial && guard.read_version != read_version && matches!(sub.view.as_str(), "" | "global") {
            if let Some(uid) = viewer {
                for ((owner, session_id), (version, _, turns)) in &guard.reads {
                    if *owner == uid && *version > read_version {
                        let data = json!({"sessionId": session_id, "turnIds": turns});
                        frames.push(format!("event: session-read\ndata: {data}\n\n"));
                    }
                }
            }
        }
        read_version = guard.read_version;
        initial = false;
        drop(guard);
        if frames.is_empty() {
            if last_write.elapsed() < Duration::from_secs(15) { continue; }
            frames.push(": keepalive\n\n".to_string());
        }
        last_write = Instant::now();
        for frame in frames {
            if out.chunk(frame.as_bytes()).is_err() {
                return;
            }
        }
    }
}
