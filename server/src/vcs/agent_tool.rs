use std::path::PathBuf;

use serde_json::{json, Value};

use super::{attachments, engine, store};

/// The git checkout this session works in, mounted at /work in the sandbox.
///
/// Prefer the session's worktree (by session id); fall back to the session's
/// workspace root. None means neither exists — paths resolve as-is.
fn session_mount(root: &std::path::Path, session: &str) -> Option<PathBuf> {
    let inherited = crate::api::angela(0)
        .state
        .store
        .inherited_worktree(session)
        .and_then(|r| r.get("path").and_then(Value::as_str).map(PathBuf::from))
        .filter(|p| p.is_dir());
    if inherited.is_some() {
        return inherited;
    }
    crate::db::with(root, |c| {
        let worktrees: Vec<PathBuf> = store::list_worktrees(c)
            .into_iter()
            .filter(|w| w.get("sessionId").and_then(Value::as_str) == Some(session))
            .filter_map(|w| w.get("path").and_then(Value::as_str).map(PathBuf::from))
            .filter(|p| p.is_dir())
            .collect();
        if let Some(p) = worktrees.first() {
            return Some(p.clone());
        }
        let ws = c
            .query_row(
                "SELECT COALESCE(NULLIF(workspace_root, ''), '') FROM conversation WHERE id = ?1",
                [session],
                |r| r.get::<_, String>(0),
            )
            .unwrap_or_default();
        let p = PathBuf::from(&ws);
        if !ws.trim().is_empty() && p.is_absolute() && p.is_dir() {
            return Some(p);
        }
        None
    })
    .unwrap_or(None)
}

pub const TOOL_VCS_OPEN_PR: &str = "chat__vcs_open_pr";
pub const TOOL_VCS_PR_DETACH: &str = "chat__vcs_pr_detach";

fn js_free_edit(pr: &Value, title: Option<&str>, description: Option<&str>) -> Value {
    let mut edit = serde_json::Map::new();
    if let Some(title) = title.map(str::trim).filter(|t| !t.is_empty()) {
        if pr.get("title").and_then(Value::as_str).map(str::trim) != Some(title) {
            edit.insert("title".into(), json!(title));
        }
    }
    if let Some(description) = description {
        if pr.get("description").and_then(Value::as_str).unwrap_or_default() != description {
            edit.insert("description".into(), json!(description));
        }
    }
    Value::Object(edit)
}

pub fn register(agent: &mut agl::agent::Agent, gate: &angela::chat_tools::Gate) {
    let session_owned = gate.session.clone();
    let _ = angela::chat_tools::gate_tool(
        agent,
        TOOL_VCS_OPEN_PR,
        "Open a pull request against a tracked repo and attach files to its \
         description WITHOUT committing them (demo videos, notes, reports). \
         `attachments` are file paths inside the session's checkout: sandbox \
         paths under /work, or paths relative to the checkout. Host paths and paths \
         that leave the checkout are refused. If an open PR already exists for the source branch it is reused: \
         the files are attached to it and, when `title`/`description` are given, they \
         replace the existing ones (a merged or rejected PR is left alone). Returns the PR.",
        &json!({
            "type": "object",
            "properties": {
                "repo": { "type": "string", "description": "tracked repo name, e.g. vibe-arcade" },
                "sourceBranch": { "type": "string", "description": "the branch carrying the work" },
                "targetBranch": { "type": "string", "description": "defaults to the repo's default branch" },
                "title": { "type": "string", "description": "pull request title (used only when creating)" },
                "description": { "type": "string", "description": "markdown description (used only when creating)" },
                "attachments": {
                    "type": "array",
                    "items": { "type": "string" },
                    "description": "files to attach to the PR description instead of committing them"
                }
            }
        }),
        &gate,
        Box::new(move |args: &Value| {
            let root = crate::api::project_root();
            let repo = args
                .get("repo")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_string();
            let mut input = args.clone();
            if let Some(obj) = input.as_object_mut() {
                obj.insert("author".into(), json!(format!("agent:{session_owned}")));
            }
            let mount = session_mount(&root, &session_owned);
            let attachments_req = args
                .get("attachments")
                .and_then(Value::as_array)
                .cloned()
                .unwrap_or_default();

            let new_title = args
                .get("title")
                .and_then(Value::as_str)
                .map(str::trim)
                .filter(|t| !t.is_empty());
            let new_description = args.get("description").and_then(Value::as_str);
            let wants_text = new_title.is_some() || new_description.is_some();
            let created_result = crate::db::with(&root, |c| engine::create_pr(c, &repo, &input));
            let mut created_fresh: Option<Value> = None;
            let pr = match created_result {
                Ok(Ok(created)) => {
                    created_fresh = Some(created.clone());
                    created.get("pr").cloned().unwrap_or(Value::Null)
                }
                Ok(Err(e))
                    if e.code == "pr_already_open"
                        && (!attachments_req.is_empty() || wants_text) =>
                {
                    // A PR is already open for this branch — reuse it and attach \
                    // the files to it instead of opening a duplicate.
                    let source = input
                        .get("sourceBranch")
                        .and_then(Value::as_str)
                        .unwrap_or_default()
                        .trim()
                        .to_string();
                    let found = crate::db::with(&root, |c| {
                        let repo_row = store::repo_by_name(c, &repo)
                            .ok_or_else(|| "repo not found".to_string())?;
                        let repo_id = repo_row.get("id").and_then(Value::as_str).unwrap_or_default().to_string();
                        let default = repo_row
                            .get("defaultBranch")
                            .and_then(Value::as_str)
                            .unwrap_or("main")
                            .to_string();
                        let target = args
                            .get("targetBranch")
                            .and_then(Value::as_str)
                            .map(|t| t.trim().to_string())
                            .filter(|t| !t.is_empty())
                            .unwrap_or_else(|| default.to_string());
                        let number = store::find_open_pr_number(c, &repo_id, &source, &target)
                            .ok_or_else(|| "an open PR already exists for this branch but could not be found".to_string())?;
                        store::get_pr(c, &repo, number)
                            .ok_or_else(|| "could not load the open PR".to_string())
                    })??;
                    found
                }
                Ok(Err(e)) => return Err(e.message),
                Err(_) => return Err("could not open the pull request".to_string()),
            };
            if pr.get("id").and_then(Value::as_i64).unwrap_or(0) == 0 {
                return Err("could not open or load the pull request".to_string());
            }
            let pr_id = pr.get("id").and_then(Value::as_i64).unwrap_or(0);
            let number = pr.get("number").and_then(Value::as_i64).unwrap_or(0);
            let state = pr.get("state").cloned().unwrap_or(Value::Null);

            let mut attached = Vec::new();
            if !attachments_req.is_empty() {
                crate::db::with(&root, |c| {
                    let existing: std::collections::HashMap<String, Value> =
                        store::list_attachments(c, pr_id)
                            .into_iter()
                            .filter_map(|a| {
                                let name = a.get("name").and_then(Value::as_str).unwrap_or_default().to_string();
                                if name.is_empty() { None } else { Some((name, a)) }
                            })
                            .collect();
                    for raw in &attachments_req {
                        let Some(raw) = raw.as_str() else { continue };
                        let path = match attachments::resolve_path(mount.as_deref(), raw) {
                            Ok(path) => path,
                            Err(e) => {
                                attached.push(json!({ "error": e.message, "path": raw }));
                                continue;
                            }
                        };
                        let name = std::path::Path::new(&path)
                            .file_name()
                            .map(|n| n.to_string_lossy().to_string())
                            .unwrap_or_else(|| "file".to_string());
                        if let Some(already) = existing.get(&name) {
                            attached.push(json!({
                                "id": already.get("id").cloned().unwrap_or(Value::Null),
                                "name": name,
                                "size": already.get("size").cloned().unwrap_or(Value::Null),
                                "mime": already.get("mime").cloned().unwrap_or(Value::Null),
                                "path": raw,
                                "already": true,
                            }));
                            continue;
                        }
                        match attachments::attach_from_path(&root, c, pr_id, &path, None) {
                            Ok(row) => attached.push(row),
                            Err(e) => attached.push(json!({ "error": e.message, "path": raw })),
                        }
                    }
                    Ok::<(), String>(())
                })
                .and_then(|r| r)?;
            }
            let fresh = created_fresh.is_some();
            if let Some(created) = created_fresh {
                crate::jobs::triggers::on_pr_opened(&root, &repo, &created);
            }
            let mut rewritten: Vec<String> = Vec::new();
            let mut state = state;
            if !fresh && wants_text {
                let edit = js_free_edit(&pr, new_title, new_description);
                if !edit.as_object().map(|o| o.is_empty()).unwrap_or(true) {
                    let edited = crate::db::with(&root, |c| {
                        engine::update_pr_text(c, &repo, number, &edit)
                    })
                    .map_err(|e| e.to_string())?
                    .map_err(|e| e.message)?;
                    if let Some(list) = edited.get("updated").and_then(Value::as_array) {
                        rewritten = list.iter().filter_map(Value::as_str).map(str::to_string).collect();
                    }
                    state = edited
                        .get("pr")
                        .and_then(|p| p.get("state"))
                        .cloned()
                        .unwrap_or(state);
                }
            }
            if fresh || !rewritten.is_empty() {
                crate::events::bump_prs();
            }
            Ok(json!({
                "ok": true,
                "repo": repo,
                "number": number,
                "state": state,
                "existing": !fresh,
                "rewritten": rewritten,
                "attachments": attached,
            })
            .to_string())
        }),
    );
    let _ = angela::chat_tools::gate_tool(
        agent,
        TOOL_VCS_PR_DETACH,
        "Remove one attachment from a pull request description by id or file name. \n         Give the PR by number, or by sourceBranch with targetBranch defaulting to the \n         repo default. Returns the removed id and name.",
        &json!({
            "type": "object",
            "properties": {
                "repo": { "type": "string", "description": "tracked repo name, e.g. vibe-arcade" },
                "number": { "type": "integer", "description": "pull request number" },
                "sourceBranch": { "type": "string", "description": "the branch carrying the work (used when number is omitted)" },
                "targetBranch": { "type": "string", "description": "defaults to the repo default branch" },
                "attachment": { "type": "string", "description": "attachment id or file name" }
            }
        }),
        &gate,
        Box::new(move |args: &Value| {
            let root = crate::api::project_root();
            let repo = args
                .get("repo")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_string();
            let number = args
                .get("number")
                .and_then(Value::as_i64)
                .or_else(|| args.get("number").and_then(Value::as_str).and_then(|s| s.parse().ok()))
                .unwrap_or(0);
            let source = args
                .get("sourceBranch")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .trim()
                .to_string();
            let target_arg = args
                .get("targetBranch")
                .and_then(Value::as_str)
                .map(|t| t.trim().to_string())
                .filter(|t| !t.is_empty());
            let (is_id, id_val, name_val) = match args.get("attachment") {
                Some(Value::Number(n)) => (true, n.as_i64().unwrap_or(0), String::new()),
                Some(Value::String(s)) => match s.trim().parse::<i64>() {
                    Ok(n) if n > 0 => (true, n, String::new()),
                    _ => (false, 0, s.trim().to_string()),
                },
                _ => (false, 0, String::new()),
            };
            if !is_id && name_val.is_empty() {
                return Err("an attachment id or file name is required".to_string());
            }
            if number <= 0 && source.is_empty() {
                return Err("a pr number or sourceBranch is required".to_string());
            }
            let removed = crate::db::with(&root, |c| {
                let (pr_id, resolved) = if number > 0 {
                    let pr = store::get_pr(c, &repo, number)
                        .ok_or_else(|| format!("pr {number} not found"))?;
                    (pr.get("id").and_then(Value::as_i64).unwrap_or(0), number)
                } else {
                    let repo_row = store::repo_by_name(c, &repo)
                        .ok_or_else(|| "repo not found".to_string())?;
                    let repo_id = repo_row.get("id").and_then(Value::as_str).unwrap_or_default().to_string();
                    let default = repo_row
                        .get("defaultBranch")
                        .and_then(Value::as_str)
                        .unwrap_or("main")
                        .to_string();
                    let target = target_arg.unwrap_or(default);
                    let n = store::find_open_pr_number(c, &repo_id, &source, &target)
                        .ok_or_else(|| "no open PR for this branch".to_string())?;
                    let pr = store::get_pr(c, &repo, n)
                        .ok_or_else(|| "could not load the open PR".to_string())?;
                    (pr.get("id").and_then(Value::as_i64).unwrap_or(0), n)
                };
                let attachment_id = if is_id {
                    id_val
                } else {
                    store::list_attachments(c, pr_id)
                        .into_iter()
                        .find_map(|a| {
                            if a.get("name").and_then(Value::as_str) == Some(name_val.as_str()) {
                                a.get("id").and_then(Value::as_i64)
                            } else {
                                None
                            }
                        })
                        .unwrap_or(0)
                };
                if attachment_id <= 0 {
                    return Err("attachment not found".to_string());
                }
                attachments::delete_attachment(&root, c, pr_id, attachment_id).map_err(|e| e.message)?;
                Ok::<Value, String>(json!({ "number": resolved, "removed": attachment_id }))
            })??;
            Ok(json!({
                "ok": true,
                "repo": repo,
                "number": removed.get("number").cloned().unwrap_or(Value::Null),
                "removed": removed.get("removed").cloned().unwrap_or(Value::Null),
            })
            .to_string())
        }),
    );
}
