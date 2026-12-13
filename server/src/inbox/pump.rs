use std::collections::BTreeMap;
use std::path::Path;
use std::time::Duration;

use angela::http::{Request as ARequest, ResponseSink};
use serde_json::{json, Value};

/// One dispatch pass every ~3 s, per folder (r7, OQ-8): claim items while
/// `running < concurrency`, create the session through angela's
/// `POST /api/session/new` (so the project's default agents and soul
/// appendage are seated), then submit the first prompt.
pub fn start(root: &Path) {
    let root = root.to_path_buf();
    std::thread::spawn(move || loop {
        if let Err(e) = tick(&root) {
            eprintln!("inbox pump: {e}");
        }
        std::thread::sleep(Duration::from_secs(3));
    });
}

struct Folder {
    name: String,
    project: String,
    interaction: String,
    concurrency: i64,
}

struct Item {
    id: i64,
    body: String,
}

fn tick(root: &Path) -> Result<(), String> {
    let folders: Vec<Folder> = crate::db::with(root, |c| {
        let mut st = c
            .prepare("SELECT name, project, interaction, concurrency FROM inbox_folders")
            .map_err(|e| e.to_string())?;
        let rows = st
            .query_map([], |r| {
                Ok(Folder {
                    name: r.get::<_, String>(0)?,
                    project: r.get::<_, String>(1)?,
                    interaction: r.get::<_, String>(2)?,
                    concurrency: r.get::<_, i64>(3)?,
                })
            })
            .map_err(|e| e.to_string())?;
        Ok::<_, String>(rows.flatten().collect())
    })??;
    for folder in folders {
        // The r6 gate: a missing or dangling project blocks every
        // idle → running transition. The item stays idle and queued.
        if !super::project_ok(root, &folder.project) {
            continue;
        }
        let mut started = 0;
        loop {
            let running: i64 = crate::db::with(root, |c| {
                c.query_row(
                    "SELECT COUNT(*) FROM inbox_items WHERE inbox_folder = ?1 AND state = 1",
                    rusqlite::params![folder.name],
                    |r| r.get::<_, i64>(0),
                )
                .map_err(|e| e.to_string())
            })
            .ok()
            .and_then(|r| r.ok())
            .unwrap_or(0);
            if running + started >= folder.concurrency {
                break;
            }
            let Some(item) = next_candidate(root, &folder) else {
                break;
            };
            match launch(root, &folder, &item) {
                Ok(true) => started += 1,
                Ok(false) => {}
                Err(e) => {
                    eprintln!("inbox dispatch {}#{}: {e}", folder.name, item.id);
                    break;
                }
            }
        }
        if started > 0 {
            crate::events::bump_inbox();
        }
    }
    Ok(())
}

/// Manual folders dispatch only items a human asked for (`queued_at` set);
/// automatic folders dispatch everything idle (arrival queued them).
fn next_candidate(root: &Path, folder: &Folder) -> Option<Item> {
    crate::db::with(root, |c| {
        let sql = if folder.interaction == "automatic" {
            "SELECT id, body FROM inbox_items
             WHERE inbox_folder = ?1 AND state = 0
             ORDER BY COALESCE(queued_at, created_at), id LIMIT 1"
        } else {
            "SELECT id, body FROM inbox_items
             WHERE inbox_folder = ?1 AND state = 0 AND queued_at IS NOT NULL
             ORDER BY queued_at, id LIMIT 1"
        };
        c.query_row(sql, rusqlite::params![folder.name], |r| {
            Ok(Item {
                id: r.get::<_, i64>(0)?,
                body: r.get::<_, String>(1)?,
            })
        })
        .ok()
    })
    .ok()
    .flatten()
}

#[derive(Default)]
struct Capture(Option<Value>);

impl ResponseSink for Capture {
    fn json(&mut self, _status: u16, body: &Value) {
        self.0 = Some(body.clone());
    }
    fn begin_ndjson(&mut self) {}
    fn row(&mut self, _value: &Value) -> bool {
        true
    }
    fn end(&mut self) {}
}

fn create_session(project: &str, title: &str) -> Result<String, String> {
    let server = crate::api::angela(0);
    let req = ARequest {
        method: "POST".to_string(),
        path: "/api/session/new".to_string(),
        query: String::new(),
        headers: BTreeMap::new(),
        body: serde_json::to_vec(&json!({ "project": project, "title": title }))
            .unwrap_or_default(),
    };
    let mut sink = Capture::default();
    server.dispatch(&req, &mut sink);
    let body = sink.0.ok_or("session/new returned nothing")?;
    if let Some(error) = body.get("error").and_then(Value::as_str) {
        return Err(error.to_string());
    }
    body.pointer("/session/id")
        .and_then(Value::as_str)
        .map(str::to_string)
        .ok_or_else(|| "session/new returned no session id".to_string())
}

fn launch(root: &Path, folder: &Folder, item: &Item) -> Result<bool, String> {
    let title = format!("inbox:{}#{}", folder.name, item.id);
    let session_id = create_session(&folder.project, &title)?;
    let now = crate::db::now_iso();
    let claimed: bool = crate::db::with(root, |c| {
        c.execute(
            "UPDATE inbox_items SET state = 1, session_id = ?1, updated_at = ?2
             WHERE id = ?3 AND state = 0",
            rusqlite::params![session_id.as_str(), now.as_str(), item.id],
        )
        .map(|n| n == 1)
        .map_err(|e| e.to_string())
    })??;
    if !claimed {
        // The item was edited, deleted or re-queued while the session was
        // being created — drop the orphan and move on.
        crate::api::angela(0).state.store.delete(&session_id);
        return Ok(false);
    }
    let prompt = format!(
        "process inbox item #{} of inbox folder '{}' (body below); when done call chat__inbox_transit with state `success`, `fail` or `idle`\n\n{}",
        item.id, folder.name, item.body
    );
    crate::automations::submit_prompt(&session_id, prompt, String::new(), String::new());
    Ok(true)
}