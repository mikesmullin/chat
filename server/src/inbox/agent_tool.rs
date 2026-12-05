use serde_json::{json, Value};

use super::{transit_for_session, STATE_FAIL, STATE_IDLE, STATE_SUCCESS};

pub const TOOL_INBOX_ADD: &str = "chat__inbox_add";
pub const TOOL_INBOX_TRANSIT: &str = "chat__inbox_transit";

pub fn register(agent: &mut agl::agent::Agent, gate: &angela::chat_tools::Gate) {
    let _ = angela::chat_tools::gate_tool(
        agent,
        TOOL_INBOX_ADD,
        "Enqueue a new item in an inbox folder. The item joins the folder's \
         dispatch queue: automatic folders start it as soon as concurrency \
         allows, manual folders wait for a human to press play.",
        &json!({
            "type": "object",
            "properties": {
                "folder": { "type": "string", "description": "inbox folder name" },
                "body": { "type": "string", "description": "the item's text" }
            },
            "required": ["folder", "body"]
        }),
        &gate,
        Box::new(move |args: &Value| {
            let root = crate::api::project_root();
            let folder = args
                .get("folder")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .trim()
                .to_string();
            let body = args.get("body").and_then(Value::as_str).unwrap_or_default();
            let item = super::add_item(&root, &folder, body).map_err(|e| e.message)?;
            crate::events::bump_inbox();
            Ok(json!({
                "ok": true,
                "id": item.get("id").cloned().unwrap_or(Value::Null),
                "folder": folder,
                "state": item.get("state").cloned().unwrap_or(Value::Null),
            })
            .to_string())
        }),
    );
    let session_owned = gate.session.clone();
    let _ = angela::chat_tools::gate_tool(
        agent,
        TOOL_INBOX_TRANSIT,
        "Move the inbox item assigned to this session through its state \
         machine. `success` or `fail` ends the item; `idle` returns it to the \
         queue (a manual folder waits for a human play, an automatic folder \
         is re-dispatched). There is no item argument — the item is resolved \
         from the calling session, so you cannot reach another session's item.",
        &json!({
            "type": "object",
            "properties": {
                "state": {
                    "type": "string",
                    "enum": ["success", "fail", "idle"],
                    "description": "the item's new state"
                }
            },
            "required": ["state"]
        }),
        &gate,
        Box::new(move |args: &Value| {
            let root = crate::api::project_root();
            let state = args.get("state").and_then(Value::as_str).unwrap_or_default();
            let next = match state {
                "success" => STATE_SUCCESS,
                "fail" => STATE_FAIL,
                "idle" => STATE_IDLE,
                _ => {
                    return Err(format!(
                        "state must be one of success, fail, idle (got `{state}`)"
                    ))
                }
            };
            let item =
                transit_for_session(&root, &session_owned, next).map_err(|e| e.message)?;
            crate::events::bump_inbox();
            Ok(json!({
                "ok": true,
                "id": item.get("id").cloned().unwrap_or(Value::Null),
                "state": item.get("state").cloned().unwrap_or(Value::Null),
            })
            .to_string())
        }),
    );
}