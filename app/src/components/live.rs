use wasm_bindgen::{JsCast, JsValue};

use rustex1_kit::mjs::Def;
use rustex1_kit::{js, mjs};

use crate::api;
use crate::helpers;

pub const STORE: &str = "live";

fn load_sessions(_this: JsValue, _args: js_sys::Array) -> JsValue {
    api::sessions(apply_sessions);
    JsValue::UNDEFINED
}

fn root_name(this: JsValue, _args: js_sys::Array) -> JsValue {
    let root = js::get_str(&this, "projectRoot");
    let trimmed = root.trim_end_matches('/');
    JsValue::from_str(trimmed.rsplit('/').next().unwrap_or(""))
}

pub(crate) fn apply_sessions(v: JsValue) {
        let s = mjs::store_ref(STORE);
        let rows = js::get(&v, "sessions");
        if !js_sys::Array::is_array(&rows) { return; }
        let scope = mjs::store_ref("scope");
        let scope_team = js::get_str(&scope, "team");
        let scope_activity = js::get_str(&scope, "slug");
        let filtered: JsValue = if !scope_team.is_empty() && !scope_activity.is_empty() {
            let out = js_sys::Array::new();
            for row in js_sys::Array::from(&rows).iter() {
                if js::get_str(&row, "team") == scope_team && js::get_str(&row, "activity") == scope_activity {
                    out.push(&row);
                }
            }
            out.into()
        } else { rows };
        crate::components::notification_toggle::reconcile_unread(&s, &js_sys::Array::from(&filtered));
        if same_json(&js::get(&s, "sessions"), &filtered) && js::get_str(&s, "projectRoot") == js::get_str(&v, "projectRoot") { return; }
        js::set(&s, "sessions", &filtered);
        js::set_bool(&s, "sessionsLoaded", true);
        js::set_str(&s, "projectRoot", &js::get_str(&v, "projectRoot"));
        rebuild_tabs(&s);
        let pending = crate::permalink::take_pending();
        let mut forced_url_session = false;
        if let Some(view) = pending.as_ref() {
            if !view.session.is_empty() && session_in_store(&s, &view.session) {
                add_open_id(&view.session);
                rebuild_tabs(&s);
                set_active(&s, &view.session);
                open_session_by_id(&view.session);
                crate::permalink::defer_aside(view.aside.clone());
                forced_url_session = true;
            }
        }
        if !forced_url_session {
            if js::get_str(&s, "activeId").is_empty() {
                let tabs = js_sys::Array::from(&js::get(&s, "tabs"));
                if tabs.length() > 0 {
                    let remembered = read_active_id();
                    let id = tabs.iter().find(|tab| js::get_str(tab, "id") == remembered)
                        .map(|tab| js::get_str(&tab, "id"))
                        .unwrap_or_else(|| js::get_str(&tabs.get(0), "id"));
                    set_active(&s, &id);
                    open_session_by_id(&id);
                }
            }
            if let Some(view) = pending.as_ref() {
                match view.aside.clone() {
                    Some(spec) if session_dependent(&spec) && !js::get_str(&s, "activeId").is_empty() => {
                        crate::permalink::defer_aside(Some(spec));
                    }
                    Some(spec) => crate::permalink::restore_aside(spec),
                    None => {
                        if js::get_str(&s, "activeId").is_empty() {
                            crate::permalink::arm_capture();
                        }
                    }
                }
            }
        }
    }

fn session_dependent(spec: &crate::permalink::AsideSpec) -> bool {
    spec.panel == "session" || spec.panel == "browser"
}

fn session_in_store(s: &JsValue, id: &str) -> bool {
    let list = js_sys::Array::from(&js::get(s, "sessions"));
    list.iter().any(|row| js::get_str(&row, "id") == id)
}

pub fn open_session_by_id(id: &str) {
    SESSION_LOADING.with(|v| *v.borrow_mut() = id.to_string());
    clear_run_detail(id);
    apply_cached_approvals();
    let want = id.to_string();
    api::session(id, move |v| {
        let s = mjs::store_ref(STORE);
        if js::get_str(&s, "activeId") != want {
            return;
        }
        if js::get(&v, "ok").as_bool() == Some(false) || js::is_missing(&js::get(&v, "session")) {
            SESSION_LOADING.with(|v| v.borrow_mut().clear());
            return;
        }
        let prev_levels = {
            let mut map = std::collections::HashMap::new();
            let existing = js_sys::Array::from(&js::get(&s, "messages"));
            for row in existing.iter() {
                let rid = js::get_str(&row, "id");
                let lvl = js::get_str(&row, "level");
                if !rid.is_empty() && !lvl.is_empty() {
                    map.insert(rid, lvl);
                }
            }
            map
        };
        let raw = js::get(&v, "messages");
        let msgs = if js::is_missing(&raw) || raw.is_null() {
            js_sys::Array::new()
        } else {
            js_sys::Array::from(&raw)
        };
        for m in msgs.iter() {
            add_html(&m);
            let rid = js::get_str(&m, "id");
            if let Some(lvl) = prev_levels.get(&rid) {
                js::set_str(&m, "level", lvl);
            }
        }
        crate::components::session::pair_tool_rows(&msgs.clone().into());
        js::set(&s, "messages", &msgs.clone().into());
        virt_schedule();
        js::set(&s, "session", &js::get(&v, "session"));
        let phrases = js::get(&js::get(&v, "session"), "phrases");
        js::set(
            &s,
            "phrases",
            &if js_sys::Array::is_array(&phrases) {
                phrases
            } else {
                js_sys::Array::new().into()
            },
        );
        if mjs::has_store("sessionDraft") {
            let d = mjs::store_ref("sessionDraft");
            if js::get_bool(&d, "open") && !js::get_bool(&d, "hydrated") {
                open_session_editor(JsValue::UNDEFINED, js_sys::Array::new());
            }
        }
        let queue = js::get(&v, "queue");
        let empty = empty_queue();
        js::set(
            &s,
            "queue",
            if js::is_missing(&queue) || queue.is_null() {
                &empty
            } else {
                &queue
            },
        );
        let meta = js::get(&v, "session");
        let actual = js::get_str(&meta, "id");
        let canonical = if actual.is_empty() { want.clone() } else { actual.clone() };
        if !actual.is_empty() && actual != want {
            let mut ids: Vec<String> = read_open_ids()
                .into_iter()
                .map(|x| if x == want { actual.clone() } else { x })
                .collect();
            if !ids.iter().any(|x| x == &actual) {
                ids.push(actual.clone());
            }
            write_open_ids(&ids);
            if read_preview_id() == want {
                write_preview_id(&actual);
            }
            if js::get_str(&s, "activeId") == want {
                set_active(&s, &actual);
            }
            rebuild_tabs(&s);
            let loc = js::get(&js::global(), "location");
            let path = js::get_str(&loc, "pathname");
            if path.contains("/sessions/") {
                let target = format!("{}{}", crate::components::scope::session_path(&actual), js::get_str(&loc, "search"));
                js::call(&js::get(&js::global(), "history"), "replaceState", &[JsValue::NULL, JsValue::from_str(""), JsValue::from_str(&target)]);
            }
        }
        js::set_str(&s, "projectId", &js::get_str(&meta, "project"));
        store_metrics(&s, &session_metrics(&msgs));
        clear_stream(&s);
        let people = js::get(&v, "participants");
        store_roster(
            &s,
            &if js_sys::Array::is_array(&people) {
                js_sys::Array::from(&people)
            } else {
                js_sys::Array::new()
            },
        );
        js::set_str(&s, "cursor", &js::get_str(&v, "cursor"));
        refresh_browser_sandbox(JsValue::UNDEFINED, js_sys::Array::new());
        SESSION_LOADING.with(|v| v.borrow_mut().clear());
        crate::permalink::restore_deferred_aside();
        load_run_detail(&canonical, RUN_POLL.with(|n| { n.set(n.get() + 1); n.get() }));
        let turn_done = replay_active_turn(&canonical);
        if turn_done {
            open_session_by_id(&canonical);
            return;
        }
        if msgs.iter().any(|m| js::get_str(&m, "kind") == "ask") {
            load_asks(JsValue::UNDEFINED, js_sys::Array::new());
        }
        if js::get(&v, "compacted").as_bool() == Some(false) {
            js::set_bool(&s, "compacted", false);
            if js_sys::Array::from(&js::get(&s, "threads")).length() != 0 {
                js::set(&s, "threads", &js_sys::Array::new().into());
            }
        } else {
            load_view(JsValue::UNDEFINED, js_sys::Array::new());
        }
    });
}

fn clear_roster(s: &JsValue) {
    js::set(s, "participants", &js_sys::Array::new().into());
    js::set(s, "others", &js_sys::Array::new().into());
    js::set(s, "activeOthers", &js_sys::Array::new().into());
    js::set(s, "presenceSeats", &js_sys::Array::new().into());
    js::set(s, "handles", &js::obj().into());
    js::set(s, "accents", &js::obj().into());
    js::set(s, "icons", &js::obj().into());
    js::set_num(s, "agentCount", 0.0);
    js::set_bool(s, "isGroup", false);
    js::set_str(s, "cursor", "");
}

fn empty_queue() -> JsValue {
    let q = js::obj();
    js::set(&q, "items", &js_sys::Array::new().into());
    js::set_str(&q, "reason", "");
    q.into()
}

fn queue_locally(s: &JsValue, content: &str) {
    let queue = js::get(s, "queue");
    let items = js_sys::Array::from(&js::get(&queue, "items"));
    let item = js::obj();
    js::set_str(&item, "id", &format!("local-{}", items.length()));
    js::set_str(&item, "text", content);
    js::set_str(&item, "reason", "waiting to run");
    items.push(&item);
    let next = js::obj();
    js::set(&next, "items", &items.into());
    js::set_str(&next, "reason", "waiting to run");
    js::set(s, "queue", &next.into());
}

pub fn apply_queue(value: JsValue) {
    let s = mjs::store_ref(STORE);
    let active = js::get_str(&s, "activeId");
    let q = js::get(&js::get(&value, "queues"), &active);
    let empty = empty_queue();
    let next = if js::is_missing(&q) || q.is_null() { &empty } else { &q };
    if !same_json(&js::get(&s, "queue"), next) { js::set(&s, "queue", next); }
}

fn dequeue(_this: JsValue, args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    let item = js::arg_str(&args, 0);
    let id = js::get_str(&s, "activeId");
    if id.is_empty() || item.is_empty() {
        return JsValue::UNDEFINED;
    }
    let item_id = item.clone();
    crate::api::dequeue(&id, &item, move |v| {
        let s = mjs::store_ref(STORE);
        if js::get(&v, "ok").as_bool() == Some(true) {
            let text = js::get_str(&v, "text");
            if !text.is_empty() {
                let draft = crate::components::composer::draft_text(&s);
                let back = if draft.trim().is_empty() {
                    text
                } else {
                    format!("{text}\n{draft}")
                };
                crate::components::composer::set_draft(&s, &back);
            }
            let queue = js::get(&s, "queue");
            let items = js_sys::Array::new();
            for row in js_sys::Array::from(&js::get(&queue, "items")).iter() {
                if js::get_str(&row, "id") != item_id {
                    items.push(&row);
                }
            }
            let next = js::obj();
            js::set(&next, "items", &items.into());
            js::set_str(&next, "reason", &js::get_str(&queue, "reason"));
            js::set(&s, "queue", &next.into());
        }
        mjs::redraw();
    });
    JsValue::UNDEFINED
}

fn clear_stream(s: &JsValue) {
    STREAM_TEXT.with(|v| *v.borrow_mut() = StreamText::default());
    js::set_str(s, "streamText", "");
    js::set_str(s, "streamReasoning", "");
    js::set_str(s, "streamHandle", "");
    js::set_str(&js::get(s, "streamRow"), "level", "");
}

pub fn open_session_public(args: js_sys::Array) -> JsValue {
    open_session(JsValue::UNDEFINED, args)
}

fn edit_session(_this: JsValue, _args: js_sys::Array) -> JsValue {
    let live = mjs::store_ref(STORE);
    let id = js::get_str(&live, "activeId");
    if id.is_empty() {
        return JsValue::UNDEFINED;
    }
    let path = format!("{}/edit", crate::components::scope::session_path(&id));
    mjs::router_set(&path);
    crate::components::scope::apply_uri(&path, true);
    JsValue::UNDEFINED
}

fn open_session_metrics(_this: JsValue, _args: js_sys::Array) -> JsValue {
    let live = mjs::store_ref(STORE);
    let id = js::get_str(&live, "activeId");
    if id.is_empty() {
        return JsValue::UNDEFINED;
    }
    let path = format!("{}/metrics", crate::components::scope::session_path(&id));
    mjs::router_set(&path);
    crate::components::scope::apply_uri(&path, true);
    JsValue::UNDEFINED
}

fn copy_session(_this: JsValue, _args: js_sys::Array) -> JsValue {
    let live = mjs::store_ref(STORE);
    let rows = js_sys::Array::from(&js::get(&live, "messages"));
    let id = js::get_str(&live, "activeId");
    let highlights = if id.is_empty() {
        Vec::new()
    } else {
        crate::helpers::ls_str_list(&format!("chat.hi.{id}"))
            .map(|arr| js_sys::Array::from(&arr).iter().filter_map(|v| v.as_string()).collect())
            .unwrap_or_default()
    };
    let markdown = session_markdown(&rows, &highlights);
    write_clipboard(&markdown);
    JsValue::UNDEFINED
}

fn collapse_question(text: &str) -> String {
    text.trim()
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}

fn with_highlights(text: &str, highlights: &[String]) -> String {
    if highlights.is_empty() {
        return text.trim().to_string();
    }
    let blocks: Vec<&str> = text.trim().split("\n\n").collect();
    let mut out: Vec<String> = Vec::new();
    for block in blocks {
        let quoted: Vec<String> = highlights
            .iter()
            .map(|h| h.trim())
            .filter(|h| !h.is_empty() && block.contains(h))
            .map(|h| format!("> {h}"))
            .collect();
        if quoted.is_empty() {
            out.push(block.to_string());
        } else {
            out.push(format!("{}\n\n{}", quoted.join("\n"), block));
        }
    }
    out.join("\n\n")
}

fn session_markdown(rows: &js_sys::Array, highlights: &[String]) -> String {
    let mut turns: Vec<String> = Vec::new();
    let mut parts: Vec<String> = Vec::new();
    let flush = |turns: &mut Vec<String>, parts: &mut Vec<String>| {
        if !parts.is_empty() {
            turns.push(parts.join("\n\n"));
            parts.clear();
        }
    };
    for row in rows.iter() {
        let kind = js::get_str(&row, "kind");
        let text = js::get_str(&row, "text");
        if kind == "user" {
            flush(&mut turns, &mut parts);
            let q = collapse_question(&text);
            if !q.is_empty() {
                parts.push(format!("> User: {q}"));
            }
        } else if kind == "assistant" {
            let answer = with_highlights(&text, highlights);
            if !answer.is_empty() {
                parts.push(answer);
            }
        }
    }
    flush(&mut turns, &mut parts);
    turns.join("\n\n---\n\n")
}

fn write_clipboard(text: &str) {
    let nav = js::get(&js::global(), "navigator");
    let clip = js::get(&nav, "clipboard");
    if !js::is_missing(&clip) && js::get(&clip, "writeText").is_function() {
        js::call(&clip, "writeText", &[JsValue::from_str(text)]);
        return;
    }
    let doc = js::document();
    let ta = js::call(&doc, "createElement", &[JsValue::from_str("textarea")]);
    js::set_str(&ta, "value", text);
    js::set_str(&ta, "style", "position:fixed;opacity:0");
    let body = js::get(&doc, "body");
    js::call(&body, "appendChild", &[ta.clone()]);
    js::call(&ta, "select", &[]);
    js::call(&doc, "execCommand", &[JsValue::from_str("copy")]);
    js::call(&ta, "remove", &[]);
}

fn judge_session(_this: JsValue, _args: js_sys::Array) -> JsValue {
    let live = mjs::store_ref(STORE);
    let id = js::get_str(&live, "activeId");
    if id.is_empty() {
        return JsValue::UNDEFINED;
    }
    let payload = js::obj();
    js::set_str(&payload, "session", &id);
    api::factory_post("session-judge", &payload, move |v| {
        let s = mjs::store_ref(STORE);
        let error = js::get(&v, "error");
        let text = if error.is_undefined() {
            let names: Vec<String> = js_sys::Array::from(&js::get(&v, "judges"))
                .iter()
                .filter_map(|n| n.as_string())
                .collect();
            format!("Judging this session with {}. The result appears on the judge's page.", names.join(", "))
        } else {
            error.as_string().unwrap_or_else(|| js::get_str(&error, "message"))
        };
        notice(&s, &text);
    });
    JsValue::UNDEFINED
}

fn open_session(_this: JsValue, args: js_sys::Array) -> JsValue {
    let id = js::arg_str(&args, 0);
    if id.is_empty() {
        return JsValue::UNDEFINED;
    }
    // An explicit open is the user asking for the transcript, so it takes the
    // column and the URL; boot-time session restore goes through
    // `open_session_by_id` instead and leaves the routed page alone.
    js::set_str(&mjs::store_ref("home"), "primary", "");
    mjs::router_set(&crate::components::scope::session_path(&id));
    let s = mjs::store_ref(STORE);
    if js::get_str(&s, "activeId") != id { crate::components::composer::reset_history(&s); }
    js::set_bool(&s, "treeOpen", false);
    js::set_num(&s, "treeEscapeAt", 0.0);
    crate::components::group_editor::deselect();
    let prev = js::get_str(&s, "activeId");
    if !prev.is_empty() && prev != id {
        autodelete_session(&prev);
    }
    close_preview_on_leave(&s, &id);
    js::set_bool(&s, "compacted", false);
    js::set(&s, "threads", &js_sys::Array::new().into());
    clear_roster(&s);
    add_open_id(&id);
    rebuild_tabs(&s);
    set_active(&s, &id);
    js::set(&s, "messages", &js_sys::Array::new().into());
    js::set(&s, "phrases", &js_sys::Array::new().into());
    clear_window(&s, &JsValue::UNDEFINED);
    forget_heights();
    virt_reset();
    clear_stream(&s);
    pin_to_bottom();
    open_session_by_id(&id);
    JsValue::UNDEFINED
}

fn adjacent_session(delta: isize) -> JsValue {
    let s = mjs::store_ref(STORE);
    let active = js::get_str(&s, "activeId");
    if active.is_empty() {
        return JsValue::UNDEFINED;
    }
    let current = js::get(&s, "session");
    let project = if !js::get_str(&current, "id").is_empty() {
        js::get_str(&current, "project")
    } else {
        let mut found = None;
        for row in js_sys::Array::from(&js::get(&s, "sessions")).iter() {
            if js::get_str(&row, "id") == active {
                found = Some(js::get_str(&row, "project"));
                break;
            }
        }
        let Some(project) = found else {
            return JsValue::UNDEFINED;
        };
        project
    };
    let mut rows: Vec<(String, f64)> = Vec::new();
    for row in js_sys::Array::from(&js::get(&s, "sessions")).iter() {
        if js::get_str(&row, "project") != project {
            continue;
        }
        let id = js::get_str(&row, "id");
        if id.is_empty() {
            continue;
        }
        let iso = crate::components::project_tree::session_event_time(&row);
        let parsed = if iso.is_empty() {
            f64::NEG_INFINITY
        } else {
            let n = js_sys::Date::parse(&iso);
            if n.is_finite() { n } else { f64::NEG_INFINITY }
        };
        rows.push((id, parsed));
    }
    rows.sort_by(|a, b| a.1.total_cmp(&b.1).then_with(|| a.0.cmp(&b.0)));
    let ids: Vec<String> = rows.into_iter().map(|(id, _)| id).collect();
    if ids.len() <= 1 {
        return JsValue::UNDEFINED;
    }
    let Some(idx) = ids.iter().position(|id| id == &active) else {
        return JsValue::UNDEFINED;
    };
    let target = ids[((idx as isize + delta).rem_euclid(ids.len() as isize)) as usize].clone();
    if target == active {
        return JsValue::UNDEFINED;
    }
    open_session(JsValue::UNDEFINED, js_sys::Array::of1(&JsValue::from_str(&target)));
    js::set_bool(&s, "stickBottom", false);
    if let Some(nodes) = js::query_all("#home .messages") {
        for i in 0..js::get_num(&nodes, "length") as u32 {
            let node = js_sys::Reflect::get(&nodes, &JsValue::from(i)).unwrap_or(JsValue::UNDEFINED);
            set_scroll_top(&node, 0.0);
        }
    }
    virt_schedule();
    JsValue::UNDEFINED
}

fn prev_session(_this: JsValue, _args: js_sys::Array) -> JsValue {
    adjacent_session(-1)
}

fn next_session(_this: JsValue, _args: js_sys::Array) -> JsValue {
    adjacent_session(1)
}

fn preview_session(_this: JsValue, args: js_sys::Array) -> JsValue {
    let id = js::arg_str(&args, 0);
    if id.is_empty() { return JsValue::UNDEFINED; }
    let ids = read_open_ids();
    if !ids.iter().any(|open| open == &id) {
        let (next, preview) = preview_tabs(ids, &read_preview_id(), &id);
        write_open_ids(&next);
        write_preview_id(&preview);
    }
    open_session(JsValue::UNDEFINED, args)
}

fn pin_tab(_this: JsValue, args: js_sys::Array) -> JsValue {
    keep_tab(&js::arg_str(&args, 0));
    JsValue::UNDEFINED
}

fn keep_tab(id: &str) {
    if !id.is_empty() && read_preview_id() == id {
        write_preview_id("");
        js::set_str(&mjs::store_ref(STORE), "previewId", "");
        mjs::redraw();
    }
}

fn project_exists(s: &JsValue, name: &str) -> bool {
    js_sys::Array::from(&js::get(s, "projects"))
        .iter()
        .any(|p| js::get_str(&p, "name") == name)
}

fn target_project() -> String {
    let s = mjs::store_ref(STORE);
    let sel = js::get_str(&mjs::store_ref("ptree"), "groupSelected");
    if !sel.is_empty() && project_exists(&s, &sel) {
        return sel;
    }
    let draft = mjs::store_ref("groupDraft");
    let picked = if js::get_bool(&draft, "open") { js::get_str(&draft, "name") } else { String::new() };
    if !picked.is_empty() && project_exists(&s, &picked) {
        return picked;
    }
    if js::get_str(&s, "activeId").is_empty() {
        return String::new();
    }
    js::get_str(&js::get(&s, "session"), "project")
}

fn new_session_project(_this: JsValue, _args: js_sys::Array) -> JsValue {
    JsValue::from_str(&target_project())
}

fn new_session(_this: JsValue, args: js_sys::Array) -> JsValue {
    let payload = js::obj();
    let project = if args.length() > 0 { js::arg_str(&args, 0) } else { target_project() };
    let prompt = if args.length() > 1 { js::arg_str(&args, 1) } else { String::new() };
    js::set_str(&payload, "project", &project);
    // Stamp the active scope so the new session lands within it.
    let scope = mjs::store_ref("scope");
    let scope_team = js::get_str(&scope, "team");
    let scope_activity = js::get_str(&scope, "slug");
    if !scope_team.is_empty() {
        js::set_str(&payload, "team", &scope_team);
    }
    if !scope_activity.is_empty() {
        js::set_str(&payload, "activity", &scope_activity);
    }
    api::new_session(&payload.into(), move |v| {
        let s = mjs::store_ref(STORE);
        if js::get(&v, "ok").as_bool() == Some(false) {
            let error = js::get_str(&v, "error");
            notice(&s, &format!("Could not create session: {error}"));
            mjs::redraw();
            return;
        }
        let id = js::get_str(&js::get(&v, "session"), "id");
        if !id.is_empty() {
            let prev = js::get_str(&s, "activeId");
            if !prev.is_empty() && prev != id {
                autodelete_session(&prev);
            }
            close_preview_on_leave(&s, &id);
            crate::components::composer::reset_history(&s);
            js::set_bool(&s, "treeOpen", false);
            add_open_id(&id);
            set_active(&s, &id);
            js::set_bool(&s, "compacted", false);
            js::set(&s, "threads", &js_sys::Array::new().into());
            js::set(&s, "messages", &js_sys::Array::new().into());
            js::set(&s, "phrases", &js_sys::Array::new().into());
            clear_stream(&s);
            clear_roster(&s);
            js::set_bool(&mjs::store_ref("sessionDraft"), "open", false);
            js::set_str(&mjs::store_ref("home"), "primary", "");
            mjs::router_set(&crate::components::scope::session_path(&id));
            if prompt.is_empty() {
                open_session_by_id(&id);
            } else {
                js::set(&s, "session", &js::get(&v, "session"));
                js::set_str(&s, "projectId", &project);
                dispatch_prompt(&s, &prompt);
            }
            let factory = mjs::store_ref("factory");
            let team = js::get_str(&factory, "team");
            let slug = js::get_str(&factory, "slug");
            if !team.is_empty() && !slug.is_empty() {
                js::call(&factory, "attach", &[JsValue::from_str(&id)]);
            }
        }
        mjs::redraw();
        if !id.is_empty() {
            let expected = id.clone();
            let callback = wasm_bindgen::closure::Closure::once_into_js(move || {
                if js::get_str(&mjs::store_ref(STORE), "activeId") != expected {
                    return;
                }
                let document = js::get(&js_sys::global(), "document");
                let input = js::call(&document, "querySelector", &[JsValue::from_str("#home .composer .draft-ta")]);
                if !js::is_missing(&input) {
                    js::call(&input, "focus", &[]);
                }
            });
            js::call(&js_sys::global(), "requestAnimationFrame", &[callback]);
        }
        load_sessions(JsValue::UNDEFINED, js_sys::Array::new());
    });
    JsValue::UNDEFINED
}

fn history_move(_this: JsValue, args: js_sys::Array) -> JsValue {
    crate::components::composer::history_move(&mjs::store_ref(STORE), args)
}

fn draft_input(_this: JsValue, args: js_sys::Array) -> JsValue {
    crate::components::composer::draft_input(&mjs::store_ref(STORE), args)
}

fn pick_image(_this: JsValue, _args: js_sys::Array) -> JsValue {
    let doc = js::get(&js::global(), "document");
    let el = js::call(&doc, "querySelector", &[JsValue::from_str(".composer-image-input")]);
    if !el.is_null() && !el.is_undefined() {
        js::call(&el, "click", &[]);
    }
    JsValue::UNDEFINED
}

fn image_chosen(_this: JsValue, args: js_sys::Array) -> JsValue {
    let ev = js::arg(&args, 0);
    let target = js::get(&ev, "target");
    let files = js::get(&target, "files");
    let file = js_sys::Array::from(&files).get(0);
    if file.is_null() || file.is_undefined() {
        return JsValue::UNDEFINED;
    }
    let name = js::get_str(&file, "name");
    let session_id = js::get_str(&mjs::store_ref(STORE), "activeId");
    let global = js::global();
    let opts = js::obj();
    js::set_str(&opts, "method", "POST");
    js::set(&opts, "body", &file);
    let url = format!("/api/upload?name={}", name.replace(' ', "%20"));
    let done = wasm_bindgen::closure::Closure::once_into_js(move |resp: JsValue| {
        let parsed = wasm_bindgen::closure::Closure::once_into_js(move |v: JsValue| {
            let s = mjs::store_ref(STORE);
            let url = js::get_str(&v, "url");
            if js::get_str(&s, "activeId") == session_id {
                js::set_str(&s, "image", &url);
            } else {
                COMPOSER_DRAFTS.with(|drafts| drafts.borrow_mut().entry(session_id).or_default().image = url);
            }
            mjs::redraw();
        });
        let body = js::call(&resp, "json", &[]);
        js::call(&body, "then", &[parsed]);
    });
    let resp = js::call(&global, "fetch", &[JsValue::from_str(&url), opts.into()]);
    js::call(&resp, "then", &[done]);
    JsValue::UNDEFINED
}

fn drop_image(_this: JsValue, _args: js_sys::Array) -> JsValue {
    js::set_str(&mjs::store_ref(STORE), "image", "");
    mjs::redraw();
    JsValue::UNDEFINED
}

fn send(_this: JsValue, _args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    let draft = crate::components::composer::draft_text(&s);
    let image = js::get_str(&s, "image");
    let mut content = draft.trim().to_string();
    if !image.is_empty() {
        if !content.is_empty() {
            content.push_str("\n\n");
        }
        content.push_str(&format!("![image]({image})"));
    }
    if content.is_empty() {
        return JsValue::UNDEFINED;
    }
    if js::get_str(&mjs::store_ref("home"), "primary") == "home" {
        let project = js::get_str(&mjs::store_ref("ptree"), "homeProject");
        crate::components::composer::set_draft(&s, "");
        js::set_str(&s, "image", "");
        let args = js_sys::Array::new();
        args.push(&JsValue::from_str(&project));
        args.push(&JsValue::from_str(&content));
        new_session(JsValue::UNDEFINED, args);
        return JsValue::UNDEFINED;
    }
    keep_tab(&js::get_str(&s, "activeId"));
    if content.starts_with('/') {
        run_command(&s, &content);
        if crate::components::composer::draft_text(&s).is_empty() {
            crate::components::composer::reset_history(&s);
        }
        return JsValue::UNDEFINED;
    }

    crate::components::composer::set_draft(&s, "");
    js::set_str(&s, "image", "");
    dispatch_prompt(&s, &content);
    JsValue::UNDEFINED
}

fn dispatch_prompt(s: &JsValue, content: &str) {
    let baseline = js_sys::Array::from(&js::get(s, "messages"));
    let original_id = js::get_str(s, "activeId");
    let turn = js::obj();
    js::set_str(&turn, "sessionId", &original_id);
    js::set(&turn, "baseline", &baseline.into());
    js::set_str(&turn, "prompt", content);
    js::set(&turn, "rows", &js_sys::Array::new().into());
    let turn: JsValue = turn.into();
    OWN_TURNS.with(|t| t.borrow_mut().push(turn.clone()));

    crate::components::composer::reset_history(s);
    queue_locally(s, content);
    js::set_bool(s, "stopping", false);
    js::set_bool(s, "stopUnconfirmed", false);
    js::set_bool(s, "stopPending", false);
    js::set(s, "approvals", &js_sys::Array::new().into());
    apply_cached_approvals();
    pin_to_bottom();
    // Submitting should jump to the newest content (the queued prompt): re-arm
    // stickiness (pin_to_bottom) and let the virtualizer re-page + follow down.
    schedule_virtual();

    let payload = js::obj();
    js::set_str(&payload, "tabId", "1");
    js::set_str(&payload, "content", content);
    let reply_to = js::get_str(s, "replyTo");
    if !reply_to.is_empty() {
        js::set_str(&payload, "replyTo", &reply_to);
    }
    let reply_event = js::get_str(s, "replyToEvent");
    if !reply_event.is_empty() {
        js::set_bool(&payload, "directReply", true);
        js::set_str(&payload, "directReplyTo", &reply_event);
    }
    let active = js::get_str(s, "activeId");
    if !active.is_empty() { set_active(s, &active); }
    if !active.is_empty() {
        js::set_str(&payload, "sessionId", &active);
    }

    let row_turn = turn.clone();
    let row_boot = rustex1_kit::lifecycle::token();
    let done_boot = row_boot.clone();
    api::chat_stream(
        &payload.into(),
        move |row| {
            if rustex1_kit::lifecycle::am_current_token(&row_boot) { on_owned_row(&row_turn, &row); }
        },
        move |err| {
            if !rustex1_kit::lifecycle::am_current_token(&done_boot) { return; }
            let s = mjs::store_ref(STORE);
            let id = js::get_str(&turn, "sessionId");
            OWN_TURNS.with(|t| t.borrow_mut().retain(|other| !js_sys::Object::is(other, &turn)));
            if js::get_num(&js::get(&js::global(), "__chatEvents"), "readyState") != 1.0 {
                load_sessions(JsValue::UNDEFINED, js_sys::Array::new());
            }
            if js::get_str(&s, "activeId") != id {
                return;
            }
            let stopped = js::get_bool(&s, "stopping") || js::get_bool(&s, "stopUnconfirmed");
            if stopped && js::get_bool(&s, "waiting") {
                js::set_bool(&s, "stopping", false);
                js::set_bool(&s, "stopUnconfirmed", true);
                return;
            }
            js::set_bool(&s, "waiting", false);
            js::set_bool(&s, "stopping", false);
            js::set_bool(&s, "stopPending", false);
            if let Some(e) = err {
                if !stopped {
                    push_message(&s, "error", &e, "");
                }
            }
            let id = js::get_str(&s, "activeId");
            if !id.is_empty() {
                open_session_by_id(&id);
            }
        },
    );
}

fn use_phrase(_this: JsValue, args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    let phrases = js_sys::Array::from(&js::get(&s, "phrases"));
    let idx = js::arg_num(&args, 0, -1.0);
    if idx < 0.0 || idx as u32 >= phrases.length() {
        return JsValue::UNDEFINED;
    }
    let phrase = phrases.get(idx as u32).as_string().unwrap_or_default();
    let phrase = phrase.trim();
    if phrase.is_empty() {
        return JsValue::UNDEFINED;
    }
    crate::components::composer::set_draft(&s, phrase);
    mjs::redraw();
    JsValue::UNDEFINED
}

fn save_phrases(s: &JsValue, next: &JsValue, prev: &JsValue) {
    let id = js::get_str(s, "activeId");
    if id.is_empty() {
        return;
    }
    let payload = js::obj();
    js::set(&payload, "phrases", next);
    let prev = prev.clone();
    let next = next.clone();
    rustex1_kit::api::post_json(
        &format!("/api/sessions/{id}/settings"),
        &payload.into(),
        move |v| {
            let s = mjs::store_ref(STORE);
            if js::get_str(&s, "activeId") != id {
                return;
            }
            if js::get(&v, "ok").as_bool() == Some(false) {
                js::set(&s, "phrases", &prev);
                let err = js::get_str(&v, "error");
                notice(
                    &s,
                    &if err.is_empty() {
                        "Could not save phrases.".to_string()
                    } else {
                        format!("Could not save phrases: {err}")
                    },
                );
                return;
            }
            js::set(&s, "phrases", &next);
            if !js::is_missing(&js::get(&v, "session")) {
                js::set(&s, "session", &js::get(&v, "session"));
            }
            mjs::redraw();
        },
    );
}

fn remove_phrase(_this: JsValue, args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    let phrases = js_sys::Array::from(&js::get(&s, "phrases"));
    let idx = js::arg_num(&args, 0, -1.0);
    if idx < 0.0 || idx as u32 >= phrases.length() {
        return JsValue::UNDEFINED;
    }
    let remove = idx as u32;
    let next = js_sys::Array::new();
    for (i, p) in phrases.iter().enumerate() {
        if i as u32 != remove { next.push(&p); }
    }
    let next: JsValue = next.into();
    let prev = js::get(&s, "phrases");
    js::set(&s, "phrases", &next);
    mjs::redraw();
    save_phrases(&s, &next, &prev);
    JsValue::UNDEFINED
}

fn stop(_this: JsValue, _args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    if !js::get_bool(&s, "waiting") || js::get_bool(&s, "stopping") {
        return JsValue::UNDEFINED;
    }
    js::set_bool(&s, "stopping", true);
    js::set_bool(&s, "stopUnconfirmed", false);
    let attempt = js::get(&s, "stopAttempt").as_f64().unwrap_or(0.0) + 1.0;
    js::set_num(&s, "stopAttempt", attempt);
    let id = js::get_str(&s, "activeId");
    if id.is_empty() {
        js::set_bool(&s, "stopPending", true);
    } else {
        crate::api::abort(&id, |_| {});
    }

    rustex1_kit::lifecycle::after(2500.0, move || {
        let s = mjs::store_ref(STORE);
        if !js::get_bool(&s, "waiting") || !js::get_bool(&s, "stopping")
            || js::get(&s, "stopAttempt").as_f64() != Some(attempt) {
            return;
        }
        js::set_bool(&s, "stopping", false);
        js::set_bool(&s, "stopUnconfirmed", true);
    });
    JsValue::UNDEFINED
}

#[derive(Default)]
struct StreamText {
    answer: String,
    reasoning: String,
    answer_html: String,
    reasoning_html: String,
    answer_dirty: bool,
    reasoning_dirty: bool,
    paint_scheduled: bool,
    last_scroll_ms: f64,
}

thread_local! {
    static STREAM_TEXT: std::cell::RefCell<StreamText> = std::cell::RefCell::new(StreamText::default());
}

fn stream_html() -> (String, String) {
    STREAM_TEXT.with(|v| {
        let mut text = v.borrow_mut();
        if text.answer_dirty {
            text.answer_html = helpers::markdown_to_html(&text.answer);
            text.answer_dirty = false;
        }
        if text.reasoning_dirty {
            text.reasoning_html = helpers::markdown_to_html(&text.reasoning);
            text.reasoning_dirty = false;
        }
        (text.answer_html.clone(), text.reasoning_html.clone())
    })
}

fn refresh_stream(_this: JsValue, args: js_sys::Array) -> JsValue {
    let (answer, reasoning) = stream_html();
    crate::components::session::refresh_stream_nodes(&js::arg(&args, 0), &answer, &reasoning);
    JsValue::UNDEFINED
}

fn schedule_stream_paint() {
    if !crate::events::visible() || !js::get_str(&mjs::store_ref("home"), "primary").is_empty() { return; }
    let scheduled = STREAM_TEXT.with(|v| {
        let mut text = v.borrow_mut();
        if text.paint_scheduled { true } else { text.paint_scheduled = true; false }
    });
    if scheduled { return; }
    let boot = rustex1_kit::lifecycle::token();
    let callback = wasm_bindgen::closure::Closure::once_into_js(move || {
        if !rustex1_kit::lifecycle::am_current_token(&boot) { return; }
        STREAM_TEXT.with(|v| v.borrow_mut().paint_scheduled = false);
        let (answer, reasoning) = stream_html();
        paint_stream_node("answer", &answer);
        paint_stream_node("reasoning", &reasoning);
        pin_stream_if_due();
    });
    js::call(&js_sys::global(), "requestAnimationFrame", &[callback]);
}

fn paint_stream_node(kind: &str, html: &str) {
    let Some(nodes) = js::query_all(&format!("#home [data-live-stream='{kind}']")) else { return; };
    let count = js::get_num(&nodes, "length") as u32;
    for i in 0..count {
        let node = js_sys::Reflect::get(&nodes, &JsValue::from(i)).unwrap_or(JsValue::UNDEFINED);
        let messages = js::call(&node, "closest", &[JsValue::from_str(".messages")]);
        if js::is_missing(&messages) || js::is_missing(&js::get(&messages, "offsetParent")) { continue; }
        let rect = js::call(&messages, "getBoundingClientRect", &[]);
        if js::get_num(&rect, "height") <= 0.0 { continue; }
        if js::get_str(&node, "innerHTML") != html { js::set_str(&node, "innerHTML", html); }
    }
}

fn pin_stream_if_due() {
    if !js::get_bool(&mjs::store_ref(STORE), "stickBottom") { return; }
    let now = js_sys::Date::now();
    let due = STREAM_TEXT.with(|v| {
        let mut text = v.borrow_mut();
        if now - text.last_scroll_ms < 1500.0 { false } else { text.last_scroll_ms = now; true }
    });
    if !due { return; }
    let Some(nodes) = js::query_all("#home .messages") else { return; };
    for i in 0..js::get_num(&nodes, "length") as u32 {
        let node = js_sys::Reflect::get(&nodes, &JsValue::from(i)).unwrap_or(JsValue::UNDEFINED);
        if js::is_missing(&js::get(&node, "offsetParent")) { continue; }
        let rect = js::call(&node, "getBoundingClientRect", &[]);
        if js::get_num(&rect, "height") > 0.0 {
            set_scroll_top(&node, js::get_num(&node, "scrollHeight"));
            break;
        }
    }
}

thread_local! {
    static SESSION_LOADING: std::cell::RefCell<String> = const { std::cell::RefCell::new(String::new()) };
    static OWN_TURNS: std::cell::RefCell<Vec<JsValue>> = const { std::cell::RefCell::new(Vec::new()) };
    static COMPOSER_DRAFTS: std::cell::RefCell<std::collections::HashMap<String, ComposerDraft>> = std::cell::RefCell::new(std::collections::HashMap::new());
    static TURNS: std::cell::RefCell<std::collections::HashMap<String, JsValue>> = std::cell::RefCell::new(std::collections::HashMap::new());
}

pub(crate) fn clear_observed_turns() {
    TURNS.with(|t| t.borrow_mut().clear());
}

pub(crate) fn resume_chat() {
    let id = js::get_str(&mjs::store_ref(STORE), "activeId");
    if owns_turn(&id) {
        schedule_stream_paint();
    } else if !id.is_empty() && SESSION_LOADING.with(|v| *v.borrow() != id) {
        js::set_bool(&mjs::store_ref(STORE), "waiting", false);
        open_session_by_id(&id);
    }
}

pub(crate) fn receive_turn_snapshot(snapshot: JsValue) {
    let id = js::get_str(&snapshot, "sessionId");
    if id.is_empty() { return; }
    TURNS.with(|t| { t.borrow_mut().insert(id.clone(), snapshot); });
    let s = mjs::store_ref(STORE);
    if js::get_str(&s, "activeId") == id && !owns_turn(&id)
        && SESSION_LOADING.with(|v| *v.borrow() != id) {
        if replay_active_turn(&id) { open_session_by_id(&id); }
    }
}

pub(crate) fn receive_turn_event(event: JsValue) {
    let id = js::get_str(&event, "sessionId");
    let turn_id = js::get_str(&event, "turnId");
    let row = js::get(&event, "row");
    let cached = TURNS.with(|t| {
        let map = t.borrow();
        let Some(turn) = map.get(&id) else { return false; };
        if js::get_str(turn, "turnId") != turn_id { return false; }
        let rows = js::get(turn, "rows").unchecked_into::<js_sys::Array>();
        rows.push(&row);
        true
    });
    if !cached { return; }
    let done = js::get_str(&row, "type") == "done";
    let active = js::get_str(&mjs::store_ref(STORE), "activeId") == id;
    let loading = SESSION_LOADING.with(|v| *v.borrow() == id);
    if active && !loading && !owns_turn(&id) {
        on_row(&row);
        if done {
            TURNS.with(|t| { t.borrow_mut().remove(&id); });
            open_session_by_id(&id);
        }
    } else if done && (!active || owns_turn(&id)) {
        TURNS.with(|t| { t.borrow_mut().remove(&id); });
    }
}

fn replay_active_turn(id: &str) -> bool {
    let turn = OWN_TURNS.with(|t| t.borrow().iter().find(|turn| js::get_str(turn, "sessionId") == id).cloned())
        .or_else(|| TURNS.with(|t| t.borrow().get(id).cloned()));
    let Some(turn) = turn else { return false; };
    let s = mjs::store_ref(STORE);
    // Snapshot fold state by row id: replay rebuilds row objects from
    // baseline+events, which would drop user toggles made mid-turn.
    let prev = js_sys::Array::from(&js::get(&s, "messages"));
    let mut fold_snap: Vec<(String, JsValue, JsValue)> = Vec::new();
    for r in prev.iter() {
        let id = js::get_str(&r, "id");
        if id.is_empty() {
            continue;
        }
        let level = js::get(&r, "level");
        let expanded = js::get(&r, "expanded");
        if !level.is_undefined() || !expanded.is_undefined() {
            fold_snap.push((id, level, expanded));
        }
    }
    let baseline = js_sys::Array::from(&js::get(&turn, "baseline"));
    for row in baseline.iter() { add_html(&row); }
    js::set(&s, "messages", &baseline.into());
    virt_schedule();
    clear_stream(&s);
    let mut done = false;
    let mut started = false;
    for row in js_sys::Array::from(&js::get(&turn, "rows")).iter() {
        done |= js::get_str(&row, "type") == "done";
        let card = js::get(&row, "card");
        started |= js::get_str(&row, "type") == "card" && js::get_str(&card, "kind") == "user";
        on_row(&row);
    }
    js::set_bool(&s, "waiting", started && !done);
    // Restore fold state onto the rebuilt rows.
    let msgs = js_sys::Array::from(&js::get(&s, "messages"));
    for (id, level, expanded) in fold_snap {
        for r in msgs.iter() {
            if js::get_str(&r, "id") == id {
                if !level.is_undefined() {
                    js::set(&r, "level", &level);
                }
                if !expanded.is_undefined() {
                    js::set(&r, "expanded", &expanded);
                }
                break;
            }
        }
    }
    if done { TURNS.with(|t| { t.borrow_mut().remove(id); }); }
    done
}

fn owns_turn(id: &str) -> bool {
    OWN_TURNS.with(|t| t.borrow().iter().any(|turn| js::get_str(turn, "sessionId") == id))
}

fn on_owned_row(turn: &JsValue, row: &JsValue) {
    let s = mjs::store_ref(STORE);
    let active = js::get_str(&s, "activeId");
    let kind = js::get_str(row, "type");
    let (id, was_active) = {
        let previous = js::get_str(turn, "sessionId");
        let was_active = active == previous;
        if kind == "session" {
            let id = js::get_str(row, "sessionId");
            if !id.is_empty() { js::set_str(turn, "sessionId", &id); }
        }
        js::get(turn, "rows").unchecked_into::<js_sys::Array>().push(row);
        (js::get_str(turn, "sessionId"), was_active)
    };
    if kind == "session" && !id.is_empty() && !was_active {
        add_open_id(&id);
        rebuild_tabs(&s);
    }
    let loading = SESSION_LOADING.with(|v| *v.borrow() == id);
    if was_active && !loading { on_row(row); }
}

fn on_row(row: &JsValue) {
    let s = mjs::store_ref(STORE);
    match js::get_str(row, "type").as_str() {
        "session" => {
            let id = js::get_str(row, "sessionId");
            if !id.is_empty() {
                if js::get_str(&s, "activeId") != id {
                    add_open_id(&id);
                    set_active(&s, &id);
                }
                let people = js::get(row, "participants");
                if js_sys::Array::is_array(&people) {
                    store_roster(&s, &js_sys::Array::from(&people));
                } else if !js::get_str(row, "agent").is_empty() {
                    load_roster(&id);
                }
                if js::get_bool(&s, "stopPending") {
                    js::set_bool(&s, "stopPending", false);
                    crate::api::abort(&id, |_| {});
                }
            }
        }
        "speaking" => {
            js::set_str(&s, "streamHandle", &js::get_str(row, "handle"));
        }
        "assistant_delta" | "reasoning_delta" => {
            let reasoning = js::get_str(row, "type") == "reasoning_delta";
            let h = js::get_str(row, "handle");
            if !h.is_empty() && js::get_str(&s, "streamHandle") != h {
                js::set_str(&s, "streamHandle", &h);
            }
            let fragment = js::get_str(row, "text");
            if fragment.is_empty() { return; }
            let first = STREAM_TEXT.with(|v| {
                let mut text = v.borrow_mut();
                let target = if reasoning { &mut text.reasoning } else { &mut text.answer };
                let first = target.is_empty();
                target.push_str(&fragment);
                if reasoning { text.reasoning_dirty = true; } else { text.answer_dirty = true; }
                first
            });
            if first {
                js::set_str(&s, if reasoning { "streamReasoning" } else { "streamText" }, &fragment);
            }
            schedule_stream_paint();
        }
        "usage" => {
            let p = js::get(row, "prompt_tokens").as_f64().unwrap_or(0.0);
            let t = js::get(row, "total_tokens").as_f64().unwrap_or(0.0);
            js::set_num(&s, "promptTokens", p);
            js::set_num(&s, "totalTokens", t);
        }
        "card" => {
            let card = js::get(row, "card");
            let kind = js::get_str(&card, "kind");
            let text = js::get_str(&card, "text");
            match kind.as_str() {
                "assistant" => {
                    let streamed = STREAM_TEXT.with(|v| v.borrow().answer.clone());
                    let final_text = if text.is_empty() { streamed } else { text.clone() };
                    add_turn_metrics(&s, &js::get(&card, "telemetry"), &final_text);
                    if !final_text.trim().is_empty() {
                        push_card(&s, &card, "assistant", Some(&final_text));
                    }
                    STREAM_TEXT.with(|v| { let mut text = v.borrow_mut(); text.answer.clear(); text.answer_html.clear(); });
                    js::set_str(&s, "streamText", "");
                }
                "reasoning" => {
                    if !text.trim().is_empty() {
                        push_card(&s, &card, "reasoning", None);
                    }
                    STREAM_TEXT.with(|v| { let mut text = v.borrow_mut(); text.reasoning.clear(); text.reasoning_html.clear(); });
                    js::set_str(&s, "streamReasoning", "");
                }
                "tool_call" | "tool_result" | "system_prompt" | "agent_prompt"
                | "decision" => push_card(&s, &card, &kind, None),
                "user" => {
                    push_card(&s, &card, "user", None);
                    js::set_bool(&s, "waiting", true);
                }
                "error" => push_card(&s, &card, "error", None),
                "system" => push_message(&s, "system", &text, ""),
                _ => {}
            }
        }
        "done" => {
            js::set_bool(&s, "waiting", false);
            js::set_bool(&s, "stopping", false);
            js::set_bool(&s, "stopUnconfirmed", false);
            js::set_bool(&s, "stopPending", false);
        }
        _ => {}
    }
}

fn push_card(s: &JsValue, card: &JsValue, kind: &str, text_override: Option<&str>) {
    let list = js_sys::Array::from(&js::get(s, "messages"));
    let m = js::obj();
    js::set_str(&m, "kind", kind);
    for key in ["text", "handle", "turn", "eventId", "name", "model", "error", "ts", "from", "callId", "finishReason"] {
        let v = js::get_str(card, key);
        if !v.is_empty() {
            js::set_str(&m, key, &v);
        }
    }
    if let Some(t) = text_override {
        js::set_str(&m, "text", t);
    }
    for key in ["bytes", "historyTurns", "confidence", "round", "ms"] {
        if let Some(n) = js::get(card, key).as_f64() {
            js::set_num(&m, key, n);
        }
    }
    for key in ["verdict", "speak", "args", "ok", "denied", "telemetry"] {
        let v = js::get(card, key);
        if !v.is_undefined() {
            js::set(&m, key, &v);
        }
    }
    if js::get_bool(card, "directReply") {
        js::set_bool(&m, "directReply", true);
        let target = js::get_str(card, "directReplyTo");
        if !target.is_empty() {
            js::set_str(&m, "directReplyTo", &target);
            for row in list.iter() {
                if js::get_str(&row, "eventId") == target {
                    let handle = js::get_str(&row, "handle");
                    if !handle.is_empty() {
                        js::set_str(&m, "handle", &handle);
                    }
                    break;
                }
            }
        }
    }
    js::set_bool(&m, "visible", true);
    js::set_str(&m, "id", &{
        let e = js::get_str(card, "eventId");
        if e.is_empty() {
            format!("local-{}", list.length())
        } else {
            e
        }
    });
    add_html(&m.clone().into());
    attach_turn(&list, &m.clone().into(), &js::get_str(card, "turn"));
    let next = list.clone();
    let pushed_kind = js::get_str(&m, "kind");
    next.push(&m.into());
    crate::components::session::pair_tool_rows(&next.clone().into());
    js::set(s, "messages", &next.into());
    if pushed_kind == crate::components::ask_card::KIND {
        load_asks(JsValue::UNDEFINED, js_sys::Array::new());
    }
    virt_schedule();
}

fn attach_turn(list: &js_sys::Array, m: &JsValue, turn: &str) {
    if turn.is_empty() {
        return;
    }
    let mut first = true;
    for prev in list.iter() {
        if js::get_str(&prev, "turn") == turn {
            first = false;
            js::set_bool(&prev, "turnLast", false);
        }
    }
    js::set_bool(m, "turnFirst", first);
    js::set_bool(m, "turnLast", true);
}

fn push_message(s: &JsValue, kind: &str, text: &str, name: &str) {
    push_message_as(s, kind, text, name, "")
}

fn push_message_as(s: &JsValue, kind: &str, text: &str, name: &str, handle: &str) {
    let list = js_sys::Array::from(&js::get(s, "messages"));
    let m = js::obj();
    js::set_str(&m, "kind", kind);
    js::set_str(&m, "text", text);
    if !name.is_empty() {
        js::set_str(&m, "name", name);
    }
    if !handle.is_empty() {
        js::set_str(&m, "handle", handle);
    }
    js::set_str(
        &m,
        "ts",
        &js_sys::Date::new_0().to_iso_string().as_string().unwrap_or_default(),
    );
    js::set_str(&m, "id", &format!("local-{}", list.length()));
    add_html(&m.clone().into());
    js::set(&m, "visible", &JsValue::TRUE);
    let next = list.clone();
    next.push(&m.into());
    js::set(s, "messages", &next.into());
    virt_schedule();
}


const DEFAULT_MODEL: &str = "local-server:default";

fn default_models() -> JsValue {
    let a = js_sys::Array::new();
    a.push(&JsValue::from_str(DEFAULT_MODEL));
    a.into()
}

pub fn load_models() {
    crate::api::models(apply_models);
}

pub(crate) fn same_json(a: &JsValue, b: &JsValue) -> bool {
    js_sys::JSON::stringify(a).ok() == js_sys::JSON::stringify(b).ok()
}

pub(crate) fn apply_models(v: JsValue) {
        let s = mjs::store_ref(STORE);
        let models = js::get(&v, "models");
        if models.is_undefined() || models.is_null() {
            return;
        }
        let changed = !same_json(&js::get(&s, "models"), &models);
        if changed { js::set(&s, "models", &models); }
        let specs = js::get(&v, "specializations");
        if !specs.is_undefined() && !specs.is_null() && !same_json(&js::get(&s, "specializations"), &specs) {
            js::set(&s, "specializations", &specs);
        }
    }

fn queue_key(v: &JsValue) -> String {
    let q = js::get(&js::get(v, "state"), "queue");
    let per = js::get(&q, "per_model_waiting");
    format!(
        "{}|{}",
        js::get_num(&q, "waiting"),
        js_sys::JSON::stringify(&per)
            .ok()
            .and_then(|x| x.as_string())
            .unwrap_or_default()
    )
}

pub(crate) fn apply_runtime(v: JsValue) {
    let s = mjs::store_ref(STORE);
    if queue_key(&js::get(&s, "runtime")) != queue_key(&v) {
        js::set(&s, "runtime", &v);
    }
}

thread_local! {
    static PENDING: std::cell::RefCell<JsValue> = const { std::cell::RefCell::new(JsValue::UNDEFINED) };
    static PENDING_KEY: std::cell::RefCell<String> = const { std::cell::RefCell::new(String::new()) };
}

pub(crate) fn apply_pending(v: JsValue) {
    PENDING.with(|p| *p.borrow_mut() = v);
    apply_cached_approvals();
}

fn apply_cached_approvals() {
    let s = mjs::store_ref(STORE);
    let id = js::get_str(&s, "activeId");
    let rows = PENDING.with(|p| js::get(&p.borrow(), &id));
    let rows = if rows.is_undefined() || rows.is_null() { js_sys::Array::new().into() } else { rows };
    let key = format!("{}:{}", id, js_sys::JSON::stringify(&rows).ok().and_then(|x| x.as_string()).unwrap_or_default());
    if PENDING_KEY.with(|p| *p.borrow() == key) { return; }
    PENDING_KEY.with(|p| *p.borrow_mut() = key);
    let copy = js_sys::JSON::stringify(&rows).ok().and_then(|v| v.as_string()).and_then(|v| js_sys::JSON::parse(&v).ok()).unwrap_or(rows);
    let arr = js_sys::Array::from(&copy);
    for r in arr.iter() {
        js::set_str(&r, "kind", crate::components::approval_card::KIND);
        if js::get_str(&r, "status").is_empty() {
            js::set_str(&r, "status", "pending");
        }
        js::set_bool(&r, "turn", true);
        if js::get_str(&r, "handle").is_empty() {
            js::set_str(&r, "handle", &js::get_str(&s, "streamHandle"));
        }
    }
    if arr.length() != 0 || js_sys::Array::from(&js::get(&s, "approvals")).length() != 0 {
        js::set(&s, "approvals", &arr.into());
        virt_schedule();
    }
}

fn decide_approval(_this: JsValue, args: js_sys::Array) -> JsValue {
    let id = js::arg_str(&args, 0);
    let verdict = js::arg_str(&args, 1);
    let s = mjs::store_ref(STORE);
    let kept = js_sys::Array::new();
    let rows = js_sys::Array::from(&js::get(&s, "approvals"));
    for i in 0..rows.length() {
        let r = rows.get(i);
        if js::get_str(&r, "id") != id {
            kept.push(&r);
        }
    }
    js::set(&s, "approvals", &kept.into());
    mjs::redraw();
    virt_schedule();
    crate::api::approve(&id, &verdict, |_| {});
    JsValue::UNDEFINED
}

fn edit_automation_live(_this: JsValue, args: js_sys::Array) -> JsValue {
    let name = js::arg_str(&args, 0);
    if name.is_empty() {
        return JsValue::UNDEFINED;
    }
    js::call(
        &mjs::store_ref("resedit"),
        "openResource",
        &[JsValue::from_str("Cron"), JsValue::from_str(&name)],
    );
    JsValue::UNDEFINED
}

fn new_cron_live(_this: JsValue, _args: js_sys::Array) -> JsValue {
    js::call(&mjs::store_ref("resedit"), "openNew", &[JsValue::from_str("Cron")]);
    JsValue::UNDEFINED
}

fn new_webhook_live(_this: JsValue, _args: js_sys::Array) -> JsValue {
    js::call(&mjs::store_ref("resedit"), "openNew", &[JsValue::from_str("Webhook")]);
    JsValue::UNDEFINED
}

fn edit_webhook_live(_this: JsValue, args: js_sys::Array) -> JsValue {
    let name = js::arg_str(&args, 0);
    if name.is_empty() {
        return JsValue::UNDEFINED;
    }
    js::call(
        &mjs::store_ref("resedit"),
        "openResource",
        &[JsValue::from_str("Webhook"), JsValue::from_str(&name)],
    );
    JsValue::UNDEFINED
}

const LS_RUN_TIMELINE: &str = "chat.session.runTimeline";
const LS_RUN_SIDEBAR: &str = "chat.session.runSidebar";
const LS_RUN_TAB: &str = "chat.session.runSidebarTab";

fn stored_bool(key: &str, default: bool) -> bool {
    let storage = js::get(&js::global(), "localStorage");
    if js::is_missing(&storage) {
        return default;
    }
    let v = js::call(&storage, "getItem", &[JsValue::from_str(key)]);
    match v.as_string().as_deref() {
        Some("1") | Some("true") => true,
        Some("0") | Some("false") => false,
        _ => default,
    }
}

fn stored_str(key: &str) -> String {
    let storage = js::get(&js::global(), "localStorage");
    if js::is_missing(&storage) {
        return String::new();
    }
    js::call(&storage, "getItem", &[JsValue::from_str(key)])
        .as_string()
        .unwrap_or_default()
}

fn remember_stored(key: &str, value: &str) {
    let storage = js::get(&js::global(), "localStorage");
    if js::is_missing(&storage) {
        return;
    }
    js::call(&storage, "setItem", &[JsValue::from_str(key), JsValue::from_str(value)]);
}

pub fn register() {
    let timeline_on = stored_bool(LS_RUN_TIMELINE, false);
    let sidebar_open = stored_bool(LS_RUN_SIDEBAR, false);
    let tab_last = {
        let t = stored_str(LS_RUN_TAB);
        if t.is_empty() { "artifacts".to_string() } else { t }
    };
    let run_tab = if sidebar_open { tab_last.clone() } else { String::new() };
    let mut d = Def::new().named("store live");
    d.val("sessions", &js_sys::Array::new().into())
        .val("models", &default_models())
        .val("specializations", &js::obj().into())
        .val("tabs", &js_sys::Array::new().into())
        .bool("sessionsLoaded", false)
        .str("previewId", "")
        .val("messages", &js_sys::Array::new().into())
        .val("window", &js_sys::Array::new().into())
        .val("session", &js::obj().into())
        .str("activeId", "")
        .str("activeProject", "")
        .bool("notifyEnabled", crate::components::notification_toggle::enabled())
        .val("unreadSessions", &crate::components::notification_toggle::unread())
        .val("sandboxes", &js_sys::Array::new().into())
        .val("sandboxDefinitions", &js_sys::Array::new().into())
        .val("browserSandboxes", &js_sys::Array::new().into())
        .val("stageActivities", &js::obj().into())
        .bool("browserCollapsed", true)
        .str("browserSandboxId", "")
        .str("browserViewerUrl", "")
        .bool("viewerFetching", false)
        .val("sandboxGroups", &js_sys::Array::new().into())
        .val("sandboxOpen", &crate::components::sandboxes_menu::saved_sandbox_open())
        .str("sboxConfirmId", "")
        .str("sboxError", "")
        .val("projects", &js_sys::Array::new().into())
        .val("worktrees", &js_sys::Array::new().into())
        .val("repoBranches", &js_sys::Array::new().into())
        .val("repos", &js_sys::Array::new().into())
        .val("automations", &js_sys::Array::new().into())
        .val("crons", &js_sys::Array::new().into())
        .val("webhooks", &js_sys::Array::new().into())
        .val("runDetail", &js::obj().into())
        .val("runInfo", &js::obj().into())
        .str("runDetailFor", "")
        .str("stageVars", "")
        .val("asks", &js::obj().into())
        .val("askDrafts", &js::obj().into())
        .str("stageVarsFor", "")
        .bool("runTimeline", timeline_on)
        .str("runTab", &run_tab)
        .str("runTabLast", &tab_last)
        .val("runCollapsed", &js::obj().into())
        .str("mediaView", "tile")
        .num("rdWidth", crate::components::run_details::saved_width())
        .val("mcps", &js_sys::Array::new().into())
        .str("mcpBusy", "")
        .str("mcpError", "")
        .bool("sboxUp", false)
        .str("projectId", "")
        .val("phrases", &js_sys::Array::new().into())
        .str("draft", "")
        .str("image", "")
        .str("replyTo", "")
        .str("replyToEvent", "")
        .num("historyPosition", -1.0)
        .str("historyDraft", "")
        .str("streamText", "")
        .val("streamRow", &crate::components::reasoning_card::stream_row())
        .str("streamHandle", "")
        .str("streamReasoning", "")
        .str("projectRoot", "")
        .bool("waiting", false)
        .val("queue", &empty_queue())
        .val("runtime", &js::obj().into())
        .val("approvals", &js_sys::Array::new().into())
        .bool("stickBottom", true)
        .num("promptTokens", 0.0)
        .num("totalTokens", 0.0)
        .str("lastMetrics", "")
        .num("mTps", 0.0)
        .num("mDur", 0.0)
        .num("mIn", 0.0)
        .num("mOut", 0.0)
        .num("mBytes", 0.0)
        .val("threads", &js_sys::Array::new().into())
        .bool("compacted", false)
        .bool("compacting", false)
        .num("memoryHigh", 0.0)
        .val("participants", &js_sys::Array::new().into())
        .val("others", &js_sys::Array::new().into())
        .val("activeOthers", &js_sys::Array::new().into())
        .val("presenceSeats", &js_sys::Array::new().into())
        .val("handles", &js::obj().into())
        .val("accents", &js::obj().into())
        .val("icons", &js::obj().into())
        .str("userName", "")
        .num("agentCount", 0.0)
        .bool("isGroup", false)
        .bool("rosterOpen", false)
        .bool("stopping", false)
        .bool("stopUnconfirmed", false)
        .num("stopAttempt", 0.0)
        .bool("stopPending", false)
        .str("cursor", "")
        .bool("treeOpen", false)
        .bool("treeLoading", false)
        .num("treeEscapeAt", 0.0)
        .num("treeRequest", 0.0)
        .num("treeIndex", 0.0)
        .val("treeRows", &js_sys::Array::new().into())
        .method("loadSessions", load_sessions)
        .method("rootName", root_name)
        .method("openSession", open_session)
        .method("prevSession", prev_session)
        .method("nextSession", next_session)
        .method("toggleRunTimeline", toggle_run_timeline)
        .method("toggleRunDetails", toggle_run_details)
        .method("reloadRunDetail", |_t, _a| { reload_run_detail(); JsValue::UNDEFINED })
        .method("setRunTab", set_run_tab)
        .method("toggleRunGroup", toggle_run_group)
        .method("setMediaView", set_media_view)
        .method("rdGutterDown", |_, a| crate::components::run_details::rd_gutter_down("live", &a))
        .method("rdGutterMove", |_, a| crate::components::run_details::rd_gutter_move("live", &a))
        .method("rdGutterUp", |_, a| crate::components::run_details::rd_gutter_up("live", &a))
        .method("runTimelineLayout", run_timeline_layout)
        .method("toggleNotifications", crate::components::notification_toggle::toggle)
        .method("markSessionRead", crate::components::notification_toggle::mark_read)
        .method("previewSession", preview_session)
        .method("pinTab", pin_tab)
        .method("newSession", new_session)
        .method("newSessionProject", new_session_project)
        .method("closeTab", close_tab)
        .method("send", send)
        .method("startReply", start_reply)
        .method("cancelReply", cancel_reply)
        .method("cancelDirectReply", cancel_direct_reply)
        .method("draftInput", draft_input)
        .method("pickImage", pick_image)
        .method("imageChosen", image_chosen)
        .method("dropImage", drop_image)
        .method("historyMove", history_move)
        .method("usePhrase", use_phrase)
        .method("removePhrase", remove_phrase)
        .method("statusParts", crate::components::system_card::status_parts)
        .method("turnEdges", crate::components::session::turn_edges)
        .method("streamEdges", crate::components::session::stream_edges)
        .method("refreshStream", refresh_stream)
        .method("virt", virt_now)
        .method("relAgo", rel_ago)
        .method("mdHtml", md_html)
        .method("askView", ask_view)
        .method("taskState", task_state)
        .method("taskLabel", task_label)
        .method("askChoose", ask_choose)
        .method("askType", ask_type)
        .method("askSubmit", ask_submit)
        .method("loadAsks", load_asks)
        .method("onScroll", on_scroll)
        .method("deleteSession", delete_session)
        .method("deleteSessions", delete_sessions)
        .method("loadProjects", load_projects)
        .method("loadTargets", load_targets)
        .method("loadAutomations", load_automations)
        .method("loadCrons", load_crons)
        .method("loadWebhooks", load_webhooks)
        .method("editAutomation", edit_automation_live)
        .method("newAutomation", new_cron_live)
        .method("editWebhook", edit_webhook_live)
        .method("newWebhook", new_webhook_live)
        .method("loadMcps", load_mcps)
        .method("toggleMcp", toggle_mcp)
        .method("toggleMcpEnabled", toggle_mcp_enabled)
        .method("saveTarget", save_target)
        .method("dropSession", drop_session)
        .method("saveProject", save_project)
        .method("renameTreeRow", rename_tree_row)
        .method("pickTarget", pick_target)
        .method("editTarget", edit_target)
        .method("toggleTarget", toggle_target)
        .method("createTarget", create_target)
        .method("loadView", load_view)
        .method("reloadRoster", reload_roster)
        .method("compact", compact)
        .method("toggleThread", toggle_thread)
        .method("removeAgent", remove_agent)
        .method("openSessionRow", open_session_row)
        .method("editSession", edit_session)
        .method("judgeSession", judge_session)
        .method("copySession", copy_session)
        .method("sessionMetrics", open_session_metrics)
        .method("chatRows", chat_rows)
        .method("openAgent", open_agent)
        .method("openSessionEditor", open_session_editor)
        .method("openGroupEditor", crate::components::group_editor::open)
        .method("openTreeFolder", crate::components::group_editor::open_folder)
        .method("refreshBrowserSandbox", refresh_browser_sandbox)
        .method("loadViewerUrl", load_viewer_url)
        .method("pickBrowserSandbox", pick_browser_sandbox)
        .method("toggleBrowserCollapsed", toggle_browser_collapsed)
        .method("treeEscape", tree_escape)
        .method("treeResetEscape", tree_reset_escape)
        .method("treeClose", tree_close)
        .method("treeSelect", tree_select)
        .method("treeMove", tree_move)
        .method("treeChoose", tree_choose)
        .method("treeChooseSelected", tree_choose_selected)
        .method("forkPrompt", fork_prompt)
        .method("handleOf", handle_of)
        .method("toggleCard", toggle_card)
        .method("accentOf", accent_of)
        .method("iconOf", icon_of)
        .method("stop", stop)
        .method("dequeue", dequeue)
        .method("topWait", top_wait)
        .method("decideApproval", decide_approval)
        .method("loadSandboxDefinitions", load_sandbox_definitions)
        .method("toggleSandboxGroup", crate::components::sandboxes_menu::toggle_group_persisted)
        .method("sboxRemove", sbox_remove);
    mjs::store(STORE, &d.finish());
}


fn add_html(msg: &JsValue) {
    crate::components::session::prepare_row(msg);
    let kind = js::get_str(msg, "kind");
    if kind != "user" && kind != "assistant" && kind != "reasoning" {
        return;
    }
    let text = js::get_str(msg, "text");
    if text.is_empty() {
        return;
    }
    js::set_str(msg, "html", &helpers::markdown_to_html(&text));
}

/// Markdown → HTML for reactive card bindings (e.g. the slack bubble).
pub(crate) fn md_html(_this: JsValue, args: js_sys::Array) -> JsValue {
    let s = js::arg_str(&args, 0);
    if s.is_empty() {
        return JsValue::from_str("");
    }
    JsValue::from_str(&helpers::markdown_to_html(&s))
}

pub(crate) fn rel_ago(_this: JsValue, args: js_sys::Array) -> JsValue {
    let iso = js::arg_str(&args, 0);
    if iso.is_empty() {
        return JsValue::from_str("");
    }
    let then = js_sys::Date::new(&JsValue::from_str(&iso)).get_time();
    if then.is_nan() {
        return JsValue::from_str("");
    }
    let secs = ((js_sys::Date::now() - then) / 1000.0).max(0.0);
    let out = if secs < 45.0 {
        "just now".to_string()
    } else if secs < 3600.0 {
        format!("{}min ago", (secs / 60.0).round().max(1.0) as i64)
    } else if secs < 86_400.0 {
        format!("{}hr ago", (secs / 3600.0).floor() as i64)
    } else {
        let d = (secs / 86_400.0).floor() as i64;
        format!("{d} day{} ago", if d == 1 { "" } else { "s" })
    };
    JsValue::from_str(&out)
}

pub fn autodelete_session(id: &str) {
    if id.is_empty() {
        return;
    }
    let closed_id = id.to_string();
    let cb_id = closed_id.clone();
    api::delete_session_if_empty(&closed_id, move |result| {
        if !js::get_bool(&result, "deleted") {
            return;
        }
        let s = mjs::store_ref(STORE);
        let keep = js_sys::Array::new();
        for row in js_sys::Array::from(&js::get(&s, "sessions")).iter() {
            if js::get_str(&row, "id") != cb_id {
                keep.push(&row);
            }
        }
        js::set(&s, "sessions", &keep.into());
        remove_open_id(&cb_id);
        rebuild_tabs(&s);
        if js::get_str(&s, "activeId") == cb_id {
            set_active(&s, "");
            js::set(&s, "messages", &js_sys::Array::new().into());
            clear_stream(&s);
        }
        if mjs::has_store("sessionDraft") {
            let d = mjs::store_ref("sessionDraft");
            if js::get_str(&d, "id") == cb_id {
                js::set_bool(&d, "open", false);
                js::set_str(&d, "id", "");
            }
        }
        mjs::redraw();
    });
}

fn delete_session(_this: JsValue, args: js_sys::Array) -> JsValue {
    let id = js::arg_str(&args, 0);
    if id.is_empty() {
        return JsValue::UNDEFINED;
    }
    let s = mjs::store_ref(STORE);
    crate::components::notification_toggle::begin_delete(&id);
    let keep = js_sys::Array::new();
    for row in js_sys::Array::from(&js::get(&s, "sessions")).iter() {
        if js::get_str(&row, "id") != id {
            keep.push(&row);
        }
    }
    js::set(&s, "sessions", &keep.into());
    remove_open_id(&id);
    rebuild_tabs(&s);
    if js::get_str(&s, "activeId") == id {
        set_active(&s, "");
        js::set(&s, "messages", &js_sys::Array::new().into());
        clear_stream(&s);
    }
    mjs::redraw();
    api::delete_session(&id.clone(), move |v| {
        let s = mjs::store_ref(STORE);
        crate::components::notification_toggle::finish_delete(&s, &id, js::get_bool(&v, "ok"));
        load_sessions(JsValue::UNDEFINED, js_sys::Array::new());
        js::call(&mjs::store_ref("factory"), "refresh", &[]);
    });
    JsValue::UNDEFINED
}

fn delete_sessions(_this: JsValue, args: js_sys::Array) -> JsValue {
    let ids: Vec<String> = js::arg(&args, 0)
        .dyn_into::<js_sys::Array>()
        .map(|a| {
            a.iter()
                .filter_map(|v| v.as_string())
                .filter(|s| !s.is_empty())
                .collect()
        })
        .unwrap_or_default();
    if ids.is_empty() {
        return JsValue::UNDEFINED;
    }
    let s = mjs::store_ref(STORE);
    for id in &ids {
        crate::components::notification_toggle::begin_delete(id);
    }
    let keep = js_sys::Array::new();
    for row in js_sys::Array::from(&js::get(&s, "sessions")).iter() {
        if !ids.iter().any(|gone| js::get_str(&row, "id") == *gone) {
            keep.push(&row);
        }
    }
    js::set(&s, "sessions", &keep.into());
    for id in &ids {
        remove_open_id(id);
    }
    rebuild_tabs(&s);
    let active = js::get_str(&s, "activeId");
    if ids.iter().any(|gone| *gone == active) {
        set_active(&s, "");
        js::set(&s, "messages", &js_sys::Array::new().into());
        clear_stream(&s);
    }
    mjs::redraw();

    let left = std::rc::Rc::new(std::cell::Cell::new(ids.len() as u32));
    for id in ids {
        let left = std::rc::Rc::clone(&left);
        api::delete_session(&id.clone(), move |v| {
            let store = mjs::store_ref(STORE);
            crate::components::notification_toggle::finish_delete(&store, &id, js::get_bool(&v, "ok"));
            let pending = left.get();
            if pending > 0 {
                left.set(pending - 1);
            }
            if pending == 1 {
                load_sessions(JsValue::UNDEFINED, js_sys::Array::new());
                js::call(&mjs::store_ref("factory"), "refresh", &[]);
            }
        });
    }
    JsValue::UNDEFINED
}



const OPEN_KEY: &str = "chat.openTabs";
const PREVIEW_KEY: &str = "chat.previewTab";
const ACTIVE_KEY: &str = "chat.activeTab";

fn read_active_id() -> String {
    let store = js::get(&js::global(), "sessionStorage");
    js::call(&store, "getItem", &[JsValue::from_str(ACTIVE_KEY)]).as_string().unwrap_or_default()
}

#[derive(Default)]
struct ComposerDraft {
    text: String,
    image: String,
}

fn set_active(store: &JsValue, id: &str) {
    let previous = js::get_str(store, "activeId");
    if previous != id {
        COMPOSER_DRAFTS.with(|drafts| {
            let mut drafts = drafts.borrow_mut();
            drafts.insert(previous, ComposerDraft {
                text: crate::components::composer::draft_text(store),
                image: js::get_str(store, "image"),
            });
            let next = drafts.get(id);
            crate::components::composer::set_draft(store, next.map_or("", |draft| &draft.text));
            js::set_str(store, "image", next.map_or("", |draft| &draft.image));
        });
        crate::components::composer::reset_history(store);
        js::set_bool(store, "waiting", false);
        js::set_bool(store, "stopping", false);
        js::set_bool(store, "stopUnconfirmed", false);
        js::set_bool(store, "stopPending", false);
        js::set_str(store, "replyTo", "");
        js::set_str(store, "replyToEvent", "");
    }
    js::set_str(store, "activeId", id);
    let storage = js::get(&js::global(), "sessionStorage");
    js::call(&storage, "setItem", &[JsValue::from_str(ACTIVE_KEY), JsValue::from_str(id)]);
    if !id.is_empty() {
        crate::components::notification_toggle::clear_session_unread(store, id);
    }
}


fn storage() -> JsValue {
    js::get(&js_sys::global(), "localStorage")
}

fn read_open_ids() -> Vec<String> {
    let st = storage();
    if st.is_undefined() || st.is_null() {
        return Vec::new();
    }
    let raw = js::call(&st, "getItem", &[JsValue::from_str(OPEN_KEY)]);
    let Some(text) = raw.as_string() else {
        return Vec::new();
    };
    text.split(',')
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .collect()
}

fn write_open_ids(ids: &[String]) {
    let st = storage();
    if st.is_undefined() || st.is_null() {
        return;
    }
    js::call(
        &st,
        "setItem",
        &[JsValue::from_str(OPEN_KEY), JsValue::from_str(&ids.join(","))],
    );
}

fn read_preview_id() -> String {
    js::call(&storage(), "getItem", &[JsValue::from_str(PREVIEW_KEY)])
        .as_string().unwrap_or_default()
}

fn write_preview_id(id: &str) {
    js::call(&storage(), "setItem", &[JsValue::from_str(PREVIEW_KEY), JsValue::from_str(id)]);
}

fn preview_tabs(mut ids: Vec<String>, previous: &str, id: &str) -> (Vec<String>, String) {
    if ids.iter().any(|open| open == id) {
        return (ids, previous.to_string());
    }
    if let Some(pos) = ids.iter().position(|open| !previous.is_empty() && open == previous) {
        ids[pos] = id.to_string();
    } else {
        ids.push(id.to_string());
    }
    (ids, id.to_string())
}

fn rebuild_tabs(s: &JsValue) {
    let sessions = js_sys::Array::from(&js::get(s, "sessions"));
    let open = read_open_ids();
    let tabs = js_sys::Array::new();
    let mut kept: Vec<String> = Vec::new();
    for id in &open {
        for row in sessions.iter() {
            if &js::get_str(&row, "id") == id {
                tabs.push(&row);
                kept.push(id.clone());
                break;
            }
        }
    }
    // Only prune persisted open ids once the sessions list has actually loaded
    // (boot opens a routed session before the sessions fetch returns).
    if js::get_bool(s, "sessionsLoaded") && kept.len() != open.len() {
        write_open_ids(&kept);
    }
    let preview = read_preview_id();
    if !preview.is_empty() && !kept.contains(&preview) {
        write_preview_id("");
        js::set_str(s, "previewId", "");
    } else {
        js::set_str(s, "previewId", &preview);
    }
    js::set(s, "tabs", &tabs.into());
}

fn add_open_id(id: &str) {
    let mut ids = read_open_ids();
    if !ids.iter().any(|x| x == id) {
        ids.push(id.to_string());
        write_open_ids(&ids);
    }
}

fn remove_open_id(id: &str) {
    let ids: Vec<String> = read_open_ids().into_iter().filter(|x| x != id).collect();
    write_open_ids(&ids);
    if read_preview_id() == id { write_preview_id(""); }
}

fn close_preview_on_leave(s: &JsValue, next: &str) {
    let preview = read_preview_id();
    if !preview.is_empty() && preview != next && js::get_str(s, "activeId") == preview {
        remove_open_id(&preview);
    }
}

fn close_tab(_this: JsValue, args: js_sys::Array) -> JsValue {
    let id = js::arg_str(&args, 0);
    if id.is_empty() {
        return JsValue::UNDEFINED;
    }
    remove_open_id(&id);
    let s = mjs::store_ref(STORE);
    rebuild_tabs(&s);
    if !owns_turn(&id) {
        let closed_id = id.clone();
        api::delete_session_if_empty(&id, move |result| {
            if js::get_bool(&result, "deleted") {
                let store = mjs::store_ref(STORE);
                crate::components::notification_toggle::begin_delete(&closed_id);
                crate::components::notification_toggle::finish_delete(&store, &closed_id, true);
                load_sessions(JsValue::UNDEFINED, js_sys::Array::new());
            }
        });
    }

    if js::get_str(&s, "activeId") == id {
        let tabs = js_sys::Array::from(&js::get(&s, "tabs"));
        if tabs.length() > 0 {
            let next = js::get_str(&tabs.get(0), "id");
            crate::components::composer::reset_history(&s);
            js::set_bool(&s, "treeOpen", false);
            set_active(&s, &next);
            js::set(&s, "messages", &js_sys::Array::new().into());
            clear_stream(&s);
            js::set_bool(&s, "compacted", false);
            js::set(&s, "threads", &js_sys::Array::new().into());
            open_session_by_id(&next);
        } else {
            set_active(&s, "");
            js::set(&s, "messages", &js_sys::Array::new().into());
            clear_stream(&s);
        }
    }
    mjs::redraw();
    JsValue::UNDEFINED
}




const STICK_SLACK_PX: f64 = 48.0;

// How long after a genuine user scroll input (wheel / touch / scroll key /
// scrollbar drag) we still treat scroll events as user-driven. Outside this
// window, scroll deltas are assumed DOM/programmatic and never clear stickiness.
const USER_SCROLL_WINDOW_MS: f64 = 250.0;

const VIRT_OVERSCAN_PX: f64 = 1200.0;
const VIRT_MARGIN_PX: f64 = 600.0;
const VIRT_ROW_GAP_PX: f64 = 4.0;
const VIRT_MAX_ROWS: usize = 200;
const VIRT_MAX_PASSES: u32 = 3;
const VIRT_AVG_SAMPLES: u32 = 40;
const VIRT_FALLBACK_ROW_PX: f64 = 140.0;
const VIRT_MIN_ROW_PX: f64 = 24.0;

thread_local! {
    static ROW_HEIGHTS: std::cell::RefCell<std::collections::HashMap<String, f64>> = std::cell::RefCell::new(std::collections::HashMap::new());
    static KIND_AVG: std::cell::RefCell<std::collections::HashMap<String, (f64, u32)>> = std::cell::RefCell::new(std::collections::HashMap::new());
}

fn row_estimate(kind: &str) -> f64 {
    KIND_AVG.with(|m| {
        let m = m.borrow();
        match m.get(kind) {
            Some((sum, n)) if *n > 0 => (sum / *n as f64).max(VIRT_MIN_ROW_PX),
            _ => VIRT_FALLBACK_ROW_PX,
        }
    })
}

fn record_height(id: &str, kind: &str, height: f64) {
    if id.is_empty() {
        return;
    }
    if !height.is_finite() || height < 4.0 || kind.is_empty() {
        ROW_HEIGHTS.with(|h| {
            h.borrow_mut().remove(id);
        });
        return;
    }
    ROW_HEIGHTS.with(|h| {
        h.borrow_mut().insert(id.to_string(), height);
    });
    KIND_AVG.with(|m| {
        let mut m = m.borrow_mut();
        let entry = m.entry(kind.to_string()).or_insert((0.0, 0));
        if entry.1 >= VIRT_AVG_SAMPLES {
            return;
        }
        entry.0 += height;
        entry.1 += 1;
    });
}

fn height_of(id: &str, kind: &str) -> f64 {
    match ROW_HEIGHTS.with(|h| h.borrow().get(id).copied()) {
        Some(h) if h.is_finite() && h >= 4.0 => h,
        _ => row_estimate(kind),
    }
}

fn forget_heights() {
    ROW_HEIGHTS.with(|h| h.borrow_mut().clear());
    KIND_AVG.with(|m| m.borrow_mut().clear());
}

struct VirtWindow {
    start: usize,
    end: usize,
    pad_top: f64,
    pad_bottom: f64,
}

fn virt_window(rows: &[Row], scroll: f64, client: f64) -> VirtWindow {
    let n = rows.len();
    if n == 0 {
        return VirtWindow { start: 0, end: 0, pad_top: 0.0, pad_bottom: 0.0 };
    }
    let heights: Vec<f64> = rows.iter().map(|r| height_of(&r.id, &r.kind) + VIRT_ROW_GAP_PX).collect();
    let total: f64 = heights.iter().sum();
    let viewport = client.max(1.0);
    let scroll = scroll.clamp(0.0, (total - viewport).max(0.0));
    let view_top = (scroll - VIRT_OVERSCAN_PX).max(0.0);
    let view_bottom = scroll + viewport + VIRT_OVERSCAN_PX;

    let mut start = 0usize;
    let mut offset = 0.0f64;
    while start < n && offset + heights[start] < view_top {
        offset += heights[start];
        start += 1;
    }

    let mut end = start;
    let mut stack = 0.0f64;
    while end < n && end - start < VIRT_MAX_ROWS && (end < start + 4 || offset + stack < view_bottom) {
        stack += heights[end];
        end += 1;
    }

    VirtWindow {
        start,
        end,
        pad_top: offset,
        pad_bottom: (total - offset - stack).max(0.0),
    }
}

struct Row {
    item: JsValue,
    id: String,
    kind: String,
}

thread_local! {
    static GROUPS: std::cell::RefCell<std::collections::HashMap<String, JsValue>> = std::cell::RefCell::new(std::collections::HashMap::new());
}

fn group_object(kind: &str, id: String, _members: &[JsValue]) -> JsValue {
    GROUPS.with(|groups| {
        groups
            .borrow_mut()
            .entry(id.clone())
            .or_insert_with(|| {
                let g = js::obj();
                js::set_str(&g, "id", &id);
                js::set_str(&g, "kind", kind);
                g.into()
            })
            .clone()
    })
}

fn merge_approvals(list: &js_sys::Array, approvals: &js_sys::Array) -> js_sys::Array {
    if approvals.length() == 0 {
        return list.clone();
    }
    let merged = js_sys::Array::new();
    let mut last_turn: Option<JsValue> = None;
    let mut last_handle = String::new();
    for m in list.iter() {
        let k = js::get_str(&m, "kind");
        if k != "paired" {
            let t = js::get(&m, "turn");
            if t.is_truthy() {
                last_turn = Some(t);
            } else if k == "user" || k == "assistant" {
                last_turn = None;
            }
            let h = js::get_str(&m, "handle");
            if !h.is_empty() && k != "user" {
                last_handle = h;
            }
        }
        merged.push(&m);
    }
    for ap in approvals.iter() {
        if js::get_str(&ap, "kind").is_empty() {
            js::set_str(&ap, "kind", crate::components::approval_card::KIND);
        }
        if js::get_str(&ap, "status").is_empty() {
            js::set_str(&ap, "status", "pending");
        }
        if let Some(ref t) = last_turn {
            js::set(&ap, "turn", t);
        } else {
            js::set_bool(&ap, "turn", true);
        }
        if js::get_str(&ap, "handle").is_empty() && !last_handle.is_empty() {
            js::set_str(&ap, "handle", &last_handle);
        }
        merged.push(&ap);
    }
    merged
}

fn message_rows(list: &js_sys::Array, approvals: &js_sys::Array, advanced: bool) -> Vec<Row> {
    let s = mjs::store_ref(STORE);
    let active = js::get_bool(&s, "waiting");
    let combined = merge_approvals(list, approvals);
    let items = crate::components::session::build_rows(&combined.into(), active, &group_object);
    crate::components::session::assign_rail(&items, advanced);
    let mut rows = Vec::with_capacity(items.len());
    for item in items {
        let kind = js::get_str(&item, "kind");
        let notice = js::get(&item, "commandNotice").is_truthy();
        if !advanced && !notice && crate::components::session::hidden_kind(&kind) {
            continue;
        }
        rows.push(Row {
            id: js::get_str(&item, "id"),
            kind,
            item,
        });
    }
    rows
}

struct RowCache {
    messages: JsValue,
    count: u32,
    approvals: JsValue,
    approvals_count: u32,
    asks: JsValue,
    advanced: bool,
    rows: std::rc::Rc<Vec<Row>>,
}

thread_local! {
    static ROWS: std::cell::RefCell<Option<RowCache>> = const { std::cell::RefCell::new(None) };
}

fn current_rows(s: &JsValue, dirty: bool) -> std::rc::Rc<Vec<Row>> {
    let messages = js::get(s, "messages");
    let count = js::get_num(&messages, "length") as u32;
    let approvals = js::get(s, "approvals");
    let approvals_count = js::get_num(&approvals, "length") as u32;
    let asks = js::get(s, "asks");
    let advanced = js::get_bool(&mjs::store_ref("mode"), "advanced");
    let hit = ROWS.with(|c| {
        c.borrow()
            .as_ref()
            .filter(|c| {
                !dirty
                    && c.messages == messages
                    && c.count == count
                    && c.approvals == approvals
                    && c.approvals_count == approvals_count
                    && c.asks == asks
                    && c.advanced == advanced
            })
            .map(|c| c.rows.clone())
    });
    if let Some(rows) = hit {
        return rows;
    }
    let rows = std::rc::Rc::new(message_rows(
        &js_sys::Array::from(&messages),
        &js_sys::Array::from(&approvals),
        advanced,
    ));
    ROWS.with(|c| {
        *c.borrow_mut() = Some(RowCache {
            messages,
            count,
            approvals,
            approvals_count,
            asks,
            advanced,
            rows: rows.clone(),
        })
    });
    rows
}

#[derive(Default)]
struct VirtState {
    start: usize,
    end: usize,
    pad_top: f64,
    pad_bottom: f64,
    scheduled: bool,
    dirty: bool,
    client_width: f64,
    passes: u32,
    waits: u32,
}

thread_local! {
    static VIRT: std::cell::RefCell<VirtState> = std::cell::RefCell::new(VirtState::default());
    static SCROLL_OWN: std::cell::Cell<f64> = const { std::cell::Cell::new(f64::NAN) };
    static USER_SCROLL_AT: std::cell::Cell<f64> = const { std::cell::Cell::new(f64::NEG_INFINITY) };
    static SCROLL_WATCH_LISTENERS: std::cell::RefCell<Vec<JsValue>> = const { std::cell::RefCell::new(Vec::new()) };
}

fn set_scroll_top(el: &JsValue, value: f64) {
    // The browser clamps scrollTop to scrollHeight - clientHeight. Record the
    // clamped value so scroll_is_own() matches the position we actually land on
    // (otherwise every follow-bottom scroll is misread as a non-own scroll).
    let height = js::get_num(el, "scrollHeight");
    let client = js::get_num(el, "clientHeight");
    let clamped = value.min((height - client).max(0.0));
    SCROLL_OWN.with(|f| f.set(clamped));
    js::set_num(el, "scrollTop", clamped);
}

fn scroll_is_own(top: f64) -> bool {
    SCROLL_OWN.with(|f| {
        let want = f.replace(f64::NAN);
        want.is_finite() && (want - top).abs() < 1.0
    })
}

fn is_scroll_key(key: &str) -> bool {
    matches!(key, "ArrowUp" | "ArrowDown" | "PageUp" | "PageDown" | "Home" | "End")
}

fn messages_under(ev: &JsValue) -> Option<JsValue> {
    let target = js::get(ev, "target");
    if js::is_missing(&target) {
        return None;
    }
    let el = js::call(&target, "closest", &[JsValue::from_str(".messages")]);
    if js::is_missing(&el) {
        None
    } else {
        Some(el)
    }
}

fn pointer_on_scrollbar(ev: &JsValue) -> bool {
    let Some(el) = messages_under(ev) else { return false };
    let gutter = js::get_num(&el, "offsetWidth") - js::get_num(&el, "clientWidth");
    if gutter <= 0.0 {
        return false;
    }
    let rect = js::call(&el, "getBoundingClientRect", &[]);
    js::get_num(ev, "clientX") >= js::get_num(&rect, "right") - gutter
}

// Records the timestamp of genuine user scroll input. on_scroll only interprets
// scroll deltas as user intent while this is recent, so DOM-induced scroll
// events (scroll anchoring, virtualizer re-paging, scrollTop clamping) can't
// masquerade as "user scrolled up" and kill sticky scrolling.
fn record_user_scroll_input(ev: &JsValue) {
    let record = match js::get_str(ev, "type").as_str() {
        "wheel" | "touchstart" | "touchmove" => messages_under(ev).is_some(),
        "keydown" => messages_under(ev).is_some() && is_scroll_key(&js::get_str(ev, "key")),
        "pointerdown" | "mousedown" => pointer_on_scrollbar(ev),
        _ => false,
    };
    if record {
        USER_SCROLL_AT.with(|c| c.set(js_sys::Date::now()));
    }
}

pub(crate) fn start_scroll_watch() {
    let doc: JsValue = js::document().into();
    let token = rustex1_kit::lifecycle::token();
    for event in ["wheel", "touchstart", "touchmove", "pointerdown", "keydown"] {
        let tok = token.clone();
        let callback = wasm_bindgen::closure::Closure::wrap(Box::new(move |ev: JsValue| {
            if !rustex1_kit::lifecycle::am_current_token(&tok) {
                return;
            }
            record_user_scroll_input(&ev);
        }) as Box<dyn FnMut(JsValue)>)
        .into_js_value();
        js::call(
            &doc,
            "addEventListener",
            &[JsValue::from_str(event), callback.clone(), JsValue::FALSE],
        );
        SCROLL_WATCH_LISTENERS.with(|l| l.borrow_mut().push(callback));
    }
}

fn virt_invalidate() {
    VIRT.with(|v| v.borrow_mut().passes = 0);
}

fn virt_reset() {
    VIRT.with(|v| *v.borrow_mut() = VirtState::default());
}

fn spacer(el: &JsValue, index: u32) {
    let nodes = js::call(el, "querySelectorAll", &[JsValue::from_str(":scope > .vpad")]);
    if js::is_missing(&nodes) {
        return;
    }
    let node = js_sys::Reflect::get(&nodes, &JsValue::from(index)).unwrap_or(JsValue::UNDEFINED);
    if js::is_missing(&node) {
        return;
    }
    let style = js::get(&node, "style");
    if js::is_missing(&style) {
        return;
    }
    let px = if index == 0 {
        VIRT.with(|v| v.borrow().pad_top)
    } else {
        VIRT.with(|v| v.borrow().pad_bottom)
    };
    js::set_str(&style, "height", &format!("{px}px"));
}

fn paint_spacers(el: &JsValue) {
    spacer(el, 0);
    spacer(el, 1);
}

fn set_window(s: &JsValue, rows: &[Row], el: &JsValue, win: &VirtWindow, force: bool) {
    let data_changed = !window_anchored(s, rows);
    let changed = VIRT.with(|v| {
        let mut v = v.borrow_mut();
        let changed = force || data_changed || v.start != win.start || v.end != win.end || (v.start == 0 && v.end == 0);
        v.start = win.start;
        v.end = win.end;
        v.pad_top = win.pad_top;
        v.pad_bottom = win.pad_bottom;
        changed
    });
    if !changed {
        paint_spacers(el);
        return;
    }
    let slice = js_sys::Array::new();
    for i in win.start..win.end {
        slice.push(&rows[i].item);
    }
    js::set(s, "window", &slice.into());
    settle_window(el);
}

fn settle_window(el: &JsValue) {
    let el = el.clone();
    let held = top_visible_row(&el).and_then(|(id, _)| content_offset(&el, &id).map(|at| (id, at)));
    let boot = rustex1_kit::lifecycle::token();
    let cb = wasm_bindgen::closure::Closure::once_into_js(move || {
        if !rustex1_kit::lifecycle::am_current_token(&boot) {
            return;
        }
        paint_spacers(&el);
        measure_rows(&el);
        if js::get_bool(&mjs::store_ref(STORE), "stickBottom") {
            follow_bottom(&el);
            return;
        }
        let Some((id, before)) = held else { return };
        let Some(after) = content_offset(&el, &id) else { return };
        if (after - before).abs() > 0.5 {
            set_scroll_top(&el, js::get_num(&el, "scrollTop") + after - before);
        }
    });
    js::call(&js_sys::global(), "requestAnimationFrame", &[cb]);
}

fn sync_anchoring(el: &JsValue) {
    js::set_str(&js::get(el, "style"), "overflowAnchor", "none");
}

fn clear_window(s: &JsValue, el: &JsValue) {
    let had = VIRT.with(|v| {
        let mut v = v.borrow_mut();
        let had = v.start != 0 || v.end != 0;
        v.start = 0;
        v.end = 0;
        v.pad_top = 0.0;
        v.pad_bottom = 0.0;
        had
    });
    if !js::is_missing(el) {
        paint_spacers(el);
    }
    if had {
        js::set(s, "window", &js_sys::Array::new().into());
    }
}

fn window_anchored(s: &JsValue, rows: &[Row]) -> bool {
    let win = js_sys::Array::from(&js::get(s, "window"));
    let (start, end) = VIRT.with(|v| {
        let v = v.borrow();
        (v.start, v.end)
    });
    if win.length() as usize != end.saturating_sub(start) || end > rows.len() {
        return false;
    }
    if end == start {
        return rows.is_empty();
    }
    for i in start..end {
        if js::get_str(&win.get((i - start) as u32), "id") != rows[i].id.as_str() {
            return false;
        }
    }
    true
}

fn top_visible_row(el: &JsValue) -> Option<(String, f64)> {
    let rows = js::call(el, "querySelectorAll", &[JsValue::from_str("[data-mid]")]);
    if js::is_missing(&rows) {
        return None;
    }
    let base = js::get_num(&js::call(el, "getBoundingClientRect", &[]), "top");
    let client = js::get_num(el, "clientHeight");
    let count = js::get_num(&rows, "length") as u32;
    let mut best: Option<(String, f64)> = None;
    for i in 0..count {
        let row = js_sys::Reflect::get(&rows, &JsValue::from(i)).unwrap_or(JsValue::UNDEFINED);
        if js::is_missing(&row) {
            continue;
        }
        let rect = js::call(&row, "getBoundingClientRect", &[]);
        let y = js::get_num(&rect, "top") - base;
        let height = js::get_num(&rect, "height");
        if height <= 0.0 || y + height <= 0.0 || y >= client {
            continue;
        }
        let id = js::call(&row, "getAttribute", &[JsValue::from_str("data-mid")])
            .as_string()
            .unwrap_or_default();
        if id.is_empty() {
            continue;
        }
        best = Some((id, y));
        break;
    }
    best
}

fn content_offset(el: &JsValue, id: &str) -> Option<f64> {
    let row = js::call(
        el,
        "querySelector",
        &[JsValue::from_str(&format!("[data-mid='{id}']"))],
    );
    if js::is_missing(&row) {
        return None;
    }
    let base = js::get_num(&js::call(el, "getBoundingClientRect", &[]), "top");
    let y = js::get_num(&js::call(&row, "getBoundingClientRect", &[]), "top") - base;
    Some(y + js::get_num(el, "scrollTop"))
}

fn measure_rows(el: &JsValue) {
    let rows = js::call(el, "querySelectorAll", &[JsValue::from_str("[data-mid]")]);
    if js::is_missing(&rows) {
        return;
    }
    let count = js::get_num(&rows, "length") as u32;
    for i in 0..count {
        let row = js_sys::Reflect::get(&rows, &JsValue::from(i)).unwrap_or(JsValue::UNDEFINED);
        if js::is_missing(&row) {
            continue;
        }
        let id = js::call(&row, "getAttribute", &[JsValue::from_str("data-mid")])
            .as_string()
            .unwrap_or_default();
        if id.is_empty() {
            continue;
        }
        let kind = js::call(&row, "getAttribute", &[JsValue::from_str("data-mkind")])
            .as_string()
            .unwrap_or_default();
        let rect = js::call(&row, "getBoundingClientRect", &[]);
        record_height(&id, &kind, js::get_num(&rect, "height"));
    }
}

fn virt_update(el: &JsValue) {
    if js::is_missing(el) {
        return;
    }

    let s = mjs::store_ref(STORE);
    let stick = js::get_bool(&s, "stickBottom");
    sync_anchoring(el);
    let dirty = VIRT.with(|v| std::mem::take(&mut v.borrow_mut().dirty));
    if !dirty && !stick && covered(el) {
        return;
    }
    let rows = current_rows(&s, dirty);
    let n = rows.len();
    if n == 0 {
        clear_window(&s, el);
        return;
    }

    let top = js::get(&el, "scrollTop").as_f64().unwrap_or(0.0);
    let height = js::get(&el, "scrollHeight").as_f64().unwrap_or(0.0);
    let client = js::get(&el, "clientHeight").as_f64().unwrap_or(0.0);
    if client <= 1.0 {
        virt_schedule();
        return;
    }
    let width = js::get_num(el, "clientWidth");
    let resized = VIRT.with(|v| {
        let mut v = v.borrow_mut();
        let resized = v.client_width > 0.0 && (v.client_width - width).abs() > 0.5;
        v.client_width = width;
        resized
    });
    if resized {
        forget_heights();
    }
    paint_spacers(el);

    let (start, end, pad_top, pad_bottom) = VIRT.with(|v| {
        let v = v.borrow();
        (v.start, v.end, v.pad_top, v.pad_bottom)
    });
    let anchored = window_anchored(&s, &rows);

    if anchored && end > start {
        let win_bottom = (height - pad_bottom).max(pad_top);
        let tail_ok = !stick || end == n;
        if covered(el) && tail_ok {
            if stick {
                follow_bottom(el);
            }
            return;
        }
        if stick && end == n {
            if top + client < win_bottom - 1.0 {
                follow_bottom(el);
            }
            return;
        }
    }

    measure_rows(el);
    let target = if stick { f64::MAX / 4.0 } else { model_scroll(el, &rows).unwrap_or(top) };
    let probe = virt_window(&rows, target, client);
    let repaged = probe.start != start || probe.end != end;
    set_window(&s, &rows, el, &probe, dirty);

    let passes = VIRT.with(|v| {
        let mut v = v.borrow_mut();
        v.passes += 1;
        v.passes
    });
    if repaged && passes < VIRT_MAX_PASSES {
        virt_request();
    }
}

fn covered(el: &JsValue) -> bool {
    let (start, end, pad_top, pad_bottom) = VIRT.with(|v| {
        let v = v.borrow();
        (v.start, v.end, v.pad_top, v.pad_bottom)
    });
    if end <= start {
        return false;
    }
    let top = js::get_num(el, "scrollTop");
    let client = js::get_num(el, "clientHeight");
    let bottom = js::get_num(el, "scrollHeight") - pad_bottom;
    (pad_top <= 0.0 || top >= pad_top + VIRT_MARGIN_PX) && (pad_bottom <= 0.0 || top + client <= bottom - VIRT_MARGIN_PX)
}

fn model_scroll(el: &JsValue, rows: &[Row]) -> Option<f64> {
    let (id, y) = top_visible_row(el)?;
    let index = rows.iter().position(|r| r.id == id)?;
    let above: f64 = rows[..index].iter().map(|r| height_of(&r.id, &r.kind) + VIRT_ROW_GAP_PX).sum();
    Some(above - y)
}

fn follow_bottom(el: &JsValue) {
    let height = js::get_num(&el, "scrollHeight");
    let now = js::get(&el, "scrollTop").as_f64().unwrap_or(0.0);
    let client = js::get_num(&el, "clientHeight");
    if height - (now + client) > 1.0 {
        set_scroll_top(el, height);
    }
}

fn virt_now(_this: JsValue, _args: js_sys::Array) -> JsValue {
    virt_schedule();
    JsValue::UNDEFINED
}

fn virt_tick() {
    if !crate::events::visible() || (mjs::has_store("home") && !js::get_str(&mjs::store_ref("home"), "primary").is_empty()) { return; }
    let el = messages_el();
    if js::is_missing(&el) {
        let retry = VIRT.with(|v| {
            let mut v = v.borrow_mut();
            v.waits += 1;
            v.waits <= 90
        });
        if retry {
            virt_schedule();
        }
        return;
    }
    VIRT.with(|v| v.borrow_mut().waits = 0);
    virt_update(&el);
}

fn messages_el() -> JsValue {
    let Some(nodes) = js::query_all("#home .messages, .session-demo .messages") else {
        return JsValue::UNDEFINED;
    };
    let count = js::get_num(&nodes, "length") as u32;
    for i in 0..count {
        let node = js_sys::Reflect::get(&nodes, &JsValue::from(i)).unwrap_or(JsValue::UNDEFINED);
        if js::is_missing(&node) || js::is_missing(&js::get(&node, "offsetParent")) {
            continue;
        }
        if js::get_num(&js::call(&node, "getBoundingClientRect", &[]), "height") > 0.0 {
            return node;
        }
    }
    JsValue::UNDEFINED
}

pub(crate) fn schedule_virtual() {
    virt_schedule();
}

fn virt_schedule() {
    VIRT.with(|v| v.borrow_mut().dirty = true);
    virt_request();
}

fn virt_request() {
    let already = VIRT.with(|v| {
        let mut v = v.borrow_mut();
        let already = v.scheduled;
        v.scheduled = true;
        already
    });
    if already {
        return;
    }
    let boot = rustex1_kit::lifecycle::token();
    let cb = wasm_bindgen::closure::Closure::once_into_js(move || {
        VIRT.with(|v| v.borrow_mut().scheduled = false);
        if !rustex1_kit::lifecycle::am_current_token(&boot) {
            return;
        }
        virt_tick();
    });
    js::call(&js_sys::global(), "requestAnimationFrame", &[cb]);
}

fn on_scroll(_this: JsValue, args: js_sys::Array) -> JsValue {
    let ev = js::arg(&args, 0);
    let el = js::get(&ev, "currentTarget");
    if js::is_missing(&el) {
        return JsValue::UNDEFINED;
    }
    let top = js::get(&el, "scrollTop").as_f64().unwrap_or(0.0);
    let own = scroll_is_own(top);
    let prev = js::get(&el, "__mjsScrollPrev").as_f64().unwrap_or(top);
    js::set_num(&el, "__mjsScrollPrev", top);
    if !own {
        virt_invalidate();
    }
    let height = js::get(&el, "scrollHeight").as_f64().unwrap_or(0.0);
    let client = js::get(&el, "clientHeight").as_f64().unwrap_or(0.0);
    let at_bottom = height - (top + client) <= STICK_SLACK_PX;
    let s = mjs::store_ref(STORE);
    let stick = js::get_bool(&s, "stickBottom");
    let user_driving =
        js_sys::Date::now() - USER_SCROLL_AT.with(|c| c.get()) < USER_SCROLL_WINDOW_MS;

    if user_driving {
        // Genuine user input: interpret the delta. Only an upward scroll clears
        // stickiness; scrolling back to the bottom re-arms it.
        if top < prev - 0.5 {
            if stick {
                js::set_bool(&s, "stickBottom", false);
            }
        } else if at_bottom && !stick {
            js::set_bool(&s, "stickBottom", true);
        }
    } else if stick && !at_bottom {
        // DOM/programmatic scroll moved us off the bottom while sticky: re-pin.
        follow_bottom(&el);
    }

    if at_bottom {
        let active_id = js::get_str(&s, "activeId");
        if !active_id.is_empty() {
            crate::components::notification_toggle::clear_session_unread(&s, &active_id);
        }
    }
    if !own {
        virt_request();
    }
    JsValue::UNDEFINED
}

fn pin_to_bottom() {
    let s = mjs::store_ref(STORE);
    js::set_bool(&s, "stickBottom", true);
}


pub(crate) fn load_projects(_this: JsValue, _args: js_sys::Array) -> JsValue {
    api::projects(|v| {
        apply_projects(&js::get(&v, "projects"));
    });
    JsValue::UNDEFINED
}

fn apply_projects(list: &JsValue) {
    if list.is_undefined() || list.is_null() {
        return;
    }
    js::set(&mjs::store_ref(STORE), "projects", list);
    if mjs::has_store("groupDraft") {
        let draft = mjs::store_ref("groupDraft");
        if js::get_bool(&draft, "open") && !js::get_bool(&draft, "hydrated") {
            let name = js::get_str(&draft, "name");
            if !name.is_empty() {
                js::call(
                    &draft,
                    "seed",
                    &[JsValue::from_str(&name), mjs::store_ref(STORE), JsValue::from_str("live")],
                );
                mjs::redraw();
            }
        }
    }
}

pub(crate) fn load_targets(_this: JsValue, _args: js_sys::Array) -> JsValue {
    api::targets(|v| apply_targets(&v));
    JsValue::UNDEFINED
}

fn load_automations(_this: JsValue, _args: js_sys::Array) -> JsValue {
    api::automations(|v| apply_automations(&v));
    JsValue::UNDEFINED
}

fn load_crons(_this: JsValue, _args: js_sys::Array) -> JsValue {
    api::crons(|v| {
        let s = mjs::store_ref(STORE);
        let list = js::get(&v, "crons");
        if !list.is_undefined() && !list.is_null() && !same_json(&js::get(&s, "crons"), &list) {
            js::set(&s, "crons", &list);
            mjs::redraw();
        }
    });
    JsValue::UNDEFINED
}

fn load_webhooks(_this: JsValue, _args: js_sys::Array) -> JsValue {
    api::webhooks(|v| {
        let s = mjs::store_ref(STORE);
        let list = js::get(&v, "webhooks");
        if !list.is_undefined() && !list.is_null() && !same_json(&js::get(&s, "webhooks"), &list) {
            js::set(&s, "webhooks", &list);
            mjs::redraw();
        }
    });
    JsValue::UNDEFINED
}

fn apply_automations(v: &JsValue) {
    let s = mjs::store_ref(STORE);
    let list = js::get(v, "automations");
    if !list.is_undefined() && !list.is_null() && !same_json(&js::get(&s, "automations"), &list) {
        js::set(&s, "automations", &list);
        mjs::redraw();
    }
}

pub(crate) fn load_mcps(_this: JsValue, _args: js_sys::Array) -> JsValue {
    api::mcp_list(|v| {
        let s = mjs::store_ref(STORE);
        let list = js::get(&v, "servers");
        if !list.is_undefined() && !list.is_null() && !same_json(&js::get(&s, "mcps"), &list) {
            js::set(&s, "mcps", &list);
        }
    });
    JsValue::UNDEFINED
}

fn toggle_mcp(_this: JsValue, args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    let name = js::arg_str(&args, 0);
    if name.is_empty() || js::get_str(&s, "mcpBusy") == name {
        return JsValue::UNDEFINED;
    }
    let mut connected = false;
    for row in js_sys::Array::from(&js::get(&s, "mcps")).iter() {
        if js::get_str(&row, "name") == name {
            connected = js::get_bool(&row, "connected");
            break;
        }
    }
    let action = if connected { "disconnect" } else { "reconnect" };
    js::set_str(&s, "mcpBusy", &name);
    js::set_str(&s, "mcpError", "");
    mjs::redraw();
    let payload = js::obj();
    js::set_str(&payload, "name", &name);
    api::mcp_post(action, &payload.into(), move |v| {
        let s = mjs::store_ref(STORE);
        js::set_str(&s, "mcpBusy", "");
        if js::get(&v, "ok").as_bool() == Some(false) {
            let error = js::get_str(&v, "error");
            let text = if error.is_empty() {
                format!("could not {action} `{name}`")
            } else {
                error
            };
            crate::components::validation_info::note(STORE, "mcpError", &text);
        }
        load_mcps(JsValue::UNDEFINED, js_sys::Array::new());
    });
    JsValue::UNDEFINED
}

/// Toggle whether an MCP server is enabled for the *current* team->activity
/// scope (writes mcps.yaml via POST /api/mcp/scope). This is separate from the
/// global connected state toggled by `toggleMcp`.
fn toggle_mcp_enabled(_this: JsValue, args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    let name = js::arg_str(&args, 0);
    if name.is_empty() || js::get_str(&s, "mcpBusy") == name {
        return JsValue::UNDEFINED;
    }
    let scope = mjs::store_ref("scope");
    let team = js::get_str(&scope, "team");
    let activity = js::get_str(&scope, "slug");
    if team.is_empty() || activity.is_empty() {
        return JsValue::UNDEFINED;
    }
    let mut enabled = false;
    for row in js_sys::Array::from(&js::get(&s, "mcps")).iter() {
        if js::get_str(&row, "name") == name {
            enabled = js::get_bool(&row, "enabled");
            break;
        }
    }
    js::set_str(&s, "mcpBusy", &name);
    js::set_str(&s, "mcpError", "");
    mjs::redraw();
    let payload = js::obj();
    js::set_str(&payload, "name", &name);
    js::set_str(&payload, "team", &team);
    js::set_str(&payload, "activity", &activity);
    js::set_bool(&payload, "enabled", !enabled);
    api::mcp_post("scope", &payload.into(), move |v| {
        let s = mjs::store_ref(STORE);
        js::set_str(&s, "mcpBusy", "");
        if js::get(&v, "ok").as_bool() == Some(false) {
            let error = js::get_str(&v, "error");
            let text = if error.is_empty() {
                format!("could not update the scope for `{name}`")
            } else {
                error
            };
            crate::components::validation_info::note(STORE, "mcpError", &text);
        }
        load_mcps(JsValue::UNDEFINED, js_sys::Array::new());
        mjs::redraw();
    });
    JsValue::UNDEFINED
}

fn refresh_browser_sandbox(_this: JsValue, _args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    let active = js::get_str(&s, "activeId");
    let selected = js::get_str(&s, "browserSandboxId");
    let rows = js_sys::Array::new();
    let mut still = false;
    for r in js_sys::Array::from(&js::get(&s, "sandboxes")).iter() {
        let id = js::get_str(&r, "id");
        if js::get_str(&r, "session") != active
            || !js::get_str(&r, "image").contains("desktop")
            || js::get_str(&r, "state") != "ready"
        {
            continue;
        }
        if id == selected { still = true; }
        let row = js::obj();
        js::set_str(&row, "id", &id);
        js::set_str(&row, "name", &id);
        js::set_str(&row, "icon", "desktop");
        js::set_str(&row, "hint", &js::get_str(&r, "state"));
        rows.push(&row);
    }
    let first = js::get_str(&rows.get(0), "id");
    js::set(&s, "browserSandboxes", &rows.into());
    if !still {
        js::set_str(&s, "browserSandboxId", &first);
        js::set_str(&s, "browserViewerUrl", "");
    }
    if !js::get_str(&s, "browserSandboxId").is_empty()
        && js::get_str(&s, "browserViewerUrl").is_empty()
    {
        load_viewer_url(JsValue::UNDEFINED, js_sys::Array::new());
    }
    JsValue::UNDEFINED
}

fn toggle_browser_collapsed(_this: JsValue, _args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    let stick = js::get_bool(&s, "stickBottom");
    js::set_bool(&s, "browserCollapsed", !js::get_bool(&s, "browserCollapsed"));
    mjs::redraw();
    if stick {
        let cb = wasm_bindgen::closure::Closure::once_into_js(move || {
            if let Some(nodes) = js::query_all("#home .messages") {
                for i in 0..js::get_num(&nodes, "length") as u32 {
                    let node = js_sys::Reflect::get(&nodes, &JsValue::from(i)).unwrap_or(JsValue::UNDEFINED);
                    if !js::is_missing(&js::get(&node, "offsetParent")) {
                        set_scroll_top(&node, js::get_num(&node, "scrollHeight"));
                    }
                }
            }
        });
        js::call(&js::global(), "requestAnimationFrame", &[cb]);
    }
    JsValue::UNDEFINED
}

fn viewer_url_off(url: &str) -> String {
    let Some((base, hash)) = url.split_once('#') else { return url.to_string() };
    let keep: Vec<&str> = hash.split('&').filter(|p| !p.starts_with("audio=")).collect();
    let mut parts = keep.join("&");
    if !parts.is_empty() { parts.push('&'); }
    parts.push_str("audio=off");
    format!("{base}#{parts}")
}

fn load_viewer_url(_this: JsValue, _args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    let id = js::get_str(&s, "browserSandboxId");
    if id.is_empty() || js::get_bool(&s, "viewerFetching") {
        return JsValue::UNDEFINED;
    }
    js::set_bool(&s, "viewerFetching", true);
    let want = id.clone();
    let origin = js::get_str(&js::get(&js::global(), "location"), "origin");
    let origin = js::call(
        &js::global(),
        "encodeURIComponent",
        &[JsValue::from_str(&origin)],
    )
    .as_string()
    .unwrap_or_default();
    rustex1_kit::api::get(&format!("/api/browser/{id}/viewer?origin={origin}"), None, move |v| {
        let s = mjs::store_ref(STORE);
        js::set_bool(&s, "viewerFetching", false);
        if js::get_str(&s, "browserSandboxId") != want {
            return;
        }
        let url = js::get_str(&v, "url");
        if !url.is_empty() {
            js::set_str(&s, "browserViewerUrl", &viewer_url_off(&url));
        }
        mjs::redraw();
    });
    JsValue::UNDEFINED
}

fn pick_browser_sandbox(_this: JsValue, args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    let id = js::arg_str(&args, 0);
    if id == js::get_str(&s, "browserSandboxId") {
        return JsValue::UNDEFINED;
    }
    js::set_str(&s, "browserSandboxId", &id);
    js::set_str(&s, "browserViewerUrl", "");
    js::call(&mjs::store_ref("picker"), "close", &[]);
    load_viewer_url(JsValue::UNDEFINED, js_sys::Array::new());
    mjs::redraw();
    JsValue::UNDEFINED
}

fn sbox_remove(_this: JsValue, args: js_sys::Array) -> JsValue {
    let id = js::arg_str(&args, 0);
    if id.is_empty() {
        return JsValue::UNDEFINED;
    }
    let s = mjs::store_ref(STORE);
    if js::get_str(&s, "sboxConfirmId") != id {
        crate::components::sandboxes_menu::arm_row(STORE, &id);
        return JsValue::UNDEFINED;
    }
    js::set_str(&s, "sboxConfirmId", "");
    js::set_str(&s, "sboxError", "");
    mjs::redraw();
    let payload = js::obj();
    js::set_str(&payload, "id", &id);
    let callback = move |v: JsValue| {
        let s = mjs::store_ref(STORE);
        if js::get(&v, "ok").as_bool().unwrap_or(false) {
            apply_targets(&v);
            return;
        }
        let msg = js::get_str(&v, "error");
        let msg = if msg.trim().is_empty() { "That sandbox could not be destroyed.".to_string() } else { msg };
        crate::components::sandboxes_menu::arm_row(STORE, &id);
        js::set_str(&s, "sboxError", &msg);
        mjs::redraw();
    };
    api::target_action("sandbox-remove", &payload.into(), callback);
    JsValue::UNDEFINED
}

fn load_sandbox_definitions(_this: JsValue, _args: js_sys::Array) -> JsValue {
    let url = format!("/api/sandbox-definitions?{}", crate::api::scope_query());
    rustex1_kit::api::get(&url, None, |v| {
        let s = mjs::store_ref(STORE);
        js::set(&s, "sandboxDefinitions", &js::get(&v, "sandboxes"));
        mjs::redraw();
    });
    JsValue::UNDEFINED
}

fn apply_targets(v: &JsValue) {
    let s = mjs::store_ref(STORE);
    let scope = mjs::store_ref("scope");
    let scope_team = js::get_str(&scope, "team");
    let scope_activity = js::get_str(&scope, "slug");
    for key in ["sandboxes", "repos", "repoBranches", "worktrees", "automations"] {
        let mut list = js::get(v, key);
        if key == "sandboxes" && !scope_team.is_empty() && !scope_activity.is_empty() && js_sys::Array::is_array(&list) {
            let out = js_sys::Array::new();
            for row in js_sys::Array::from(&list).iter() {
                if js::get_str(&row, "team") == scope_team && js::get_str(&row, "activity") == scope_activity {
                    out.push(&row);
                }
            }
            list = out.into();
        }
        if key == "sandboxes" && js::get(v, "sboxUp").as_bool() == Some(false)
            && (js::is_missing(&list) || js_sys::Array::from(&list).length() == 0) { continue; }
        if !list.is_undefined() && !list.is_null() && !same_json(&js::get(&s, key), &list) {
            js::set(&s, key, &list);
        }
    }
    let up = js::get(v, "sboxUp");
    if let Some(up) = up.as_bool() {
        if js::get_bool(&s, "sboxUp") != up { js::set_bool(&s, "sboxUp", up); }
    }
    let groups = crate::components::sandboxes_menu::group_rows(&js::get(&s, "sandboxes"));
    if !same_json(&js::get(&s, "sandboxGroups"), &groups) {
        js::set(&s, "sandboxGroups", &groups);
    }
    crate::components::target_form::sync_sandbox_status(&s);
    refresh_browser_sandbox(JsValue::UNDEFINED, js_sys::Array::new());
}

pub(crate) fn apply_sandboxes(value: &JsValue) { apply_targets(value); }

fn save_target(_this: JsValue, args: js_sys::Array) -> JsValue {
    let action = js::arg_str(&args, 0);
    let payload = args.get(1);
    let form = mjs::store_ref("tform");
    let request_id = js::get_num(&form, "requestId");
    js::set_bool(&form, "busy", true);
    let callback = move |v: JsValue| {
        let form = mjs::store_ref("tform");
        let same_form = js::get_bool(&form, "open") && js::get_num(&form, "requestId") == request_id;
        if js::get(&v, "ok").as_bool().unwrap_or(false) {
            apply_targets(&v);
            if same_form {
                let was_sandbox = js::get_str(&form, "kind") == "sandbox";
                js::set_bool(&form, "busy", false);
                js::set_bool(&form, "open", false);
                if was_sandbox {
                    crate::components::target_form::leave_sandbox_edit();
                }
            }
        } else if same_form {
            js::set_bool(&form, "busy", false);
            let msg = js::get_str(&v, "error");
            crate::components::validation_info::note("tform", "error", if msg.is_empty() { "that did not work" } else { &msg });
        }
    };
    if action.starts_with("automation-") {
        api::automation_action(&action, &payload, callback);
    } else {
        api::target_action(&action, &payload, callback);
    }
    JsValue::UNDEFINED
}

fn drop_session(_this: JsValue, args: js_sys::Array) -> JsValue {
    let ids: Vec<String> = match js::arg(&args, 0).dyn_into::<js_sys::Array>() {
        Ok(a) => a.iter().filter_map(|v| v.as_string()).filter(|s| !s.is_empty()).collect(),
        Err(_) => {
            let one = js::arg_str(&args, 0);
            if one.is_empty() { Vec::new() } else { vec![one] }
        }
    };
    let project = js::arg_str(&args, 1);
    if ids.is_empty() {
        return JsValue::UNDEFINED;
    }
    let s = mjs::store_ref(STORE);
    let sessions = js_sys::Array::from(&js::get(&s, "sessions"));
    let mut moved: Vec<String> = Vec::new();
    for id in &ids {
        let mut changed = false;
        for row in sessions.iter() {
            if js::get_str(&row, "id") == *id && js::get_str(&row, "project") != project {
                js::set_str(&row, "project", &project);
                changed = true;
            }
        }
        if changed && !moved.contains(id) {
            moved.push(id.clone());
        }
    }
    if moved.is_empty() {
        return JsValue::UNDEFINED;
    }
    let active = js::get_str(&s, "activeId");
    if moved.iter().any(|id| id == &active) {
        js::set_str(&s, "projectId", &project);
        js::set_str(&js::get(&s, "session"), "project", &project);
    }
    mjs::redraw();

    for id in &moved {
        let payload = js::obj();
        js::set_str(&payload, "sessionId", id);
        js::set_str(&payload, "project", &project);
        api::project_action("assign", &payload.into(), |v| {
            apply_projects(&js::get(&v, "projects"));
        });
    }
    JsValue::UNDEFINED
}

fn save_project(_this: JsValue, args: js_sys::Array) -> JsValue {
    let action = js::arg_str(&args, 0);
    let payload = js::obj();
    match action.as_str() {
        "create" => js::set_str(&payload, "name", &js::arg_str(&args, 1)),
        "rename" => {
            js::set_str(&payload, "from", &js::arg_str(&args, 1));
            js::set_str(&payload, "to", &js::arg_str(&args, 2));
        }
        "delete" => js::set_str(&payload, "name", &js::arg_str(&args, 1)),
        _ => return JsValue::UNDEFINED,
    }
    api::project_action(&action, &payload.into(), |v| {
        apply_projects(&js::get(&v, "projects"));
        let created = js::get_str(&v, "select");
        if !created.is_empty() {
            let s = mjs::store_ref(STORE);
            js::set_str(&s, "projectId", &created);
            let id = js::get_str(&s, "activeId");
            if !id.is_empty() {
                js::set_str(&js::get(&s, "session"), "project", &created);
                let p2 = js::obj();
                js::set_str(&p2, "sessionId", &id);
                js::set_str(&p2, "project", &created);
                api::project_action("assign", &p2.into(), |av| {
                    apply_projects(&js::get(&av, "projects"));
                });
            }
        }
        api::sessions(|sv| {
            let s = mjs::store_ref(STORE);
            js::set(&s, "sessions", &js::get(&sv, "sessions"));
            mjs::redraw();
        });
    });
    JsValue::UNDEFINED
}

fn rename_tree_row(_this: JsValue, args: js_sys::Array) -> JsValue {
    let kind = js::arg_str(&args, 0);
    let old = js::arg_str(&args, 1);
    let id = js::arg_str(&args, 2);
    let name = js::arg_str(&args, 3).trim().to_string();
    if name.is_empty() { return JsValue::UNDEFINED; }
    if kind == "project" {
        if name.contains('/') || name == "." || name == ".." { return JsValue::UNDEFINED; }
        let new = match old.rsplit_once('/') {
            Some((parent, _)) => format!("{parent}/{name}"),
            None => name,
        };
        if new != old {
            let s = mjs::store_ref(STORE);
            let projects = js_sys::Array::from(&js::get(&s, "projects"));
            if projects.iter().any(|p| {
                let path = js::get_str(&p, "name");
                path == new || path.starts_with(&format!("{new}/"))
            }) { return JsValue::UNDEFINED; }
            let a = js_sys::Array::new();
            for value in ["rename", &old, &new] { a.push(&JsValue::from_str(value)); }
            save_project(JsValue::UNDEFINED, a);
        }
    } else if kind == "session" && name != old && !id.is_empty() {
        let payload = js::obj();
        js::set_str(&payload, "title", &name);
        rustex1_kit::api::post_json(&format!("/api/sessions/{id}/settings"), &payload.into(), move |v| {
            let s = mjs::store_ref(STORE);
            if js::get_str(&s, "activeId") == id {
                js::set(&s, "session", &js::get(&v, "session"));
            }
            api::sessions(|v| {
                let s = mjs::store_ref(STORE);
                js::set(&s, "sessions", &js::get(&v, "sessions"));
                rebuild_tabs(&s);
                mjs::redraw();
            });
        });
    }
    JsValue::UNDEFINED
}

fn pick_target(_this: JsValue, args: js_sys::Array) -> JsValue {
    let field = match js::arg_str(&args, 0).as_str() {
        "project" => "projectId",
        _ => return JsValue::UNDEFINED,
    };
    let value = js::arg_str(&args, 1);
    let s = mjs::store_ref(STORE);
    js::set_str(&s, field, &value);
    js::call(&mjs::store_ref("picker"), "close", &[]);
    mjs::redraw();
    let id = js::get_str(&s, "activeId");
    if !id.is_empty() {
        js::set_str(&js::get(&s, "session"), "project", &value);
        let payload = js::obj();
        js::set_str(&payload, "sessionId", &id);
        js::set_str(&payload, "project", &value);
        api::project_action("assign", &payload.into(), |v| {
            apply_projects(&js::get(&v, "projects"));
            api::sessions(|sv| {
                let st = mjs::store_ref(STORE);
                js::set(&st, "sessions", &js::get(&sv, "sessions"));
                mjs::redraw();
            });
        });
    }
    JsValue::UNDEFINED
}

fn create_target(_this: JsValue, args: js_sys::Array) -> JsValue {
    js::call(
        &mjs::store_ref("tform"),
        "openCreate",
        &[
            JsValue::from_str(&js::arg_str(&args, 0)),
            JsValue::from_str(STORE),
        ],
    );
    JsValue::UNDEFINED
}

fn toggle_target(_this: JsValue, args: js_sys::Array) -> JsValue {
    let kind = js::arg_str(&args, 0);
    let id = js::arg_str(&args, 1);
    if kind.is_empty() || id.is_empty() {
        return JsValue::UNDEFINED;
    }
    let form = mjs::store_ref("tform");
    if js::get_bool(&form, "open")
        && js::get_str(&form, "kind") == kind
        && js::get_str(&form, "original") == id
    {
        js::call(&form, "close", &[]);
        return JsValue::UNDEFINED;
    }
    edit_target(_this, args)
}

fn edit_target(_this: JsValue, args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    js::set_str(&s, "sboxConfirmId", "");
    js::set_str(&s, "sboxError", "");
    js::call(
        &mjs::store_ref("tform"),
        "openEdit",
        &[
            JsValue::from_str(&js::arg_str(&args, 0)),
            JsValue::from_str(&js::arg_str(&args, 1)),
            JsValue::from_str(STORE),
        ],
    );
    JsValue::UNDEFINED
}



fn session_metrics(msgs: &js_sys::Array) -> helpers::SessionMetrics {
    let mut m = helpers::SessionMetrics::default();
    for row in msgs.iter() {
        if js::get_str(&row, "kind") != "assistant" {
            continue;
        }
        let tel = js::get(&row, "telemetry");
        if tel.is_falsy() {
            continue;
        }
        m.input_tokens += nonneg(&tel, "prompt_tokens");
        m.output_tokens += nonneg(&tel, "completion_tokens");
        m.bytes += js::get_str(&row, "text").len() as f64;
        let tps = nonneg(&tel, "tok_per_sec");
        if tps > 0.0 {
            m.tok_per_sec = tps;
        }
        let dur = nonneg(&tel, "duration_ms");
        if dur > 0.0 {
            m.duration_ms = dur;
        }
    }
    m
}

fn nonneg(o: &JsValue, key: &str) -> f64 {
    let v = js::get_num(o, key);
    if v.is_finite() && v > 0.0 {
        v
    } else {
        0.0
    }
}

fn add_turn_metrics(s: &JsValue, tel: &JsValue, text: &str) {
    let mut m = helpers::SessionMetrics {
        tok_per_sec: js::get_num(s, "mTps"),
        duration_ms: js::get_num(s, "mDur"),
        input_tokens: js::get_num(s, "mIn"),
        output_tokens: js::get_num(s, "mOut"),
        bytes: js::get_num(s, "mBytes"),
    };
    if !tel.is_falsy() {
        m.input_tokens += nonneg(tel, "prompt_tokens");
        m.output_tokens += nonneg(tel, "completion_tokens");
        let tps = nonneg(tel, "tok_per_sec");
        if tps > 0.0 {
            m.tok_per_sec = tps;
        }
        let dur = nonneg(tel, "duration_ms");
        if dur > 0.0 {
            m.duration_ms = dur;
        }
    }
    m.bytes += text.len() as f64;
    store_metrics(s, &m);
}

fn store_metrics(s: &JsValue, m: &helpers::SessionMetrics) {
    js::set_num(s, "mTps", m.tok_per_sec);
    js::set_num(s, "mDur", m.duration_ms);
    js::set_num(s, "mIn", m.input_tokens);
    js::set_num(s, "mOut", m.output_tokens);
    js::set_num(s, "mBytes", m.bytes);
    js::set_str(s, "lastMetrics", &helpers::metrics_html(m));
}


fn thread_row(part: &JsValue, depth: f64) -> JsValue {
    let row = js::obj();
    let r = js::get_str(part, "ref");
    js::set_str(&row, "ref", &r);
    js::set_str(&row, "id", &format!("t{depth}-{r}"));
    js::set(&row, "from", &js::get(part, "id"));
    js::set(&row, "n", &js::get(part, "n"));
    js::set(&row, "level", &js::get(part, "level"));
    js::set_num(&row, "depth", depth);
    js::set_bool(&row, "leaf", js::get_bool(part, "leaf"));
    js::set_bool(&row, "built", js::get_bool(part, "built"));
    js::set_bool(&row, "clipped", js::get_bool(part, "clipped"));
    js::set_bool(&row, "expanded", false);
    js::set_bool(&row, "loading", false);
    let text = js::get_str(part, "text");
    js::set_str(&row, "text", &text);
    js::set_str(&row, "html", &helpers::markdown_to_html(&text));
    let msg = js::get(part, "message");
    if !msg.is_undefined() && !msg.is_null() {
        add_html(&msg);
        js::set(&row, "message", &msg);
    }
    let n = js::get(part, "n").as_f64().unwrap_or(1.0);
    js::set_str(
        &row,
        "label",
        &if n <= 1.0 {
            String::new()
        } else {
            format!("{} messages", helpers::fmt_count(n))
        },
    );
    row.into()
}

pub(crate) fn task_state(this: JsValue, args: js_sys::Array) -> JsValue {
    let id = js::arg(&args, 0).as_f64();
    let tasks = js::get(&js::get(&this, "runDetail"), "tasks");
    if !js_sys::Array::is_array(&tasks) {
        return JsValue::from_str("");
    }
    js_sys::Array::from(&tasks)
        .iter()
        .find(|t| js::get(t, "id").as_f64() == id)
        .map(|t| js::get(&t, "state"))
        .unwrap_or_else(|| JsValue::from_str(""))
}

pub(crate) fn task_label(this: JsValue, args: js_sys::Array) -> JsValue {
    let state = task_state(this, args).as_string().unwrap_or_default();
    JsValue::from_str(crate::components::task_card::state_label(&state))
}

fn ask_view(this: JsValue, args: js_sys::Array) -> JsValue {
    crate::components::ask_card::view(&js::arg(&args, 0), &js::get(&this, "asks"), &js::get(&this, "askDrafts"))
}

fn ask_choose(this: JsValue, args: js_sys::Array) -> JsValue {
    let next = crate::components::ask_card::choose(&js::get(&this, "askDrafts"), &js::arg_str(&args, 0), js::arg(&args, 1).as_f64().unwrap_or(0.0) as u32, js::arg(&args, 2).as_f64().unwrap_or(0.0));
    js::set(&mjs::store_ref(STORE), "askDrafts", &next);
    mjs::redraw();
    JsValue::UNDEFINED
}

fn ask_type(this: JsValue, args: js_sys::Array) -> JsValue {
    let next = crate::components::ask_card::typed(&js::get(&this, "askDrafts"), &js::arg_str(&args, 0), js::arg(&args, 1).as_f64().unwrap_or(0.0) as u32, &js::arg_str(&args, 2));
    js::set(&mjs::store_ref(STORE), "askDrafts", &next);
    mjs::redraw();
    JsValue::UNDEFINED
}

fn ask_row(s: &JsValue, id: &str) -> JsValue {
    js_sys::Array::from(&js::get(s, "messages"))
        .iter()
        .find(|m| js::get_str(m, "kind") == "ask" && js::get_str(m, "askId") == id)
        .unwrap_or(JsValue::UNDEFINED)
}

fn sync_ask_answered(s: &JsValue, asks_map: &JsValue) {
    let arr = js_sys::Array::from(&js::get(s, "messages"));
    for row in arr.iter() {
        if js::get_str(&row, "kind") != crate::components::ask_card::KIND {
            continue;
        }
        let rec = js::get(asks_map, &js::get_str(&row, "askId"));
        let answered = !js::is_missing(&rec) && js::get_str(&rec, "status") == "answered";
        js::set_bool(&row, "answered", answered);
    }
}

fn ask_submit(_this: JsValue, args: js_sys::Array) -> JsValue {
    let id = js::arg_str(&args, 0);
    let s = mjs::store_ref(STORE);
    let drafts = js::get(&s, "askDrafts");
    let row = ask_row(&s, &id);
    let reply_handle = js::get_str(&row, "handle");
    let reply_event = js::get_str(&row, "eventId");
    let view = crate::components::ask_card::view(&row, &js::get(&s, "asks"), &drafts);
    if !js::get_bool(&view, "complete") || js::get_bool(&view, "answered") {
        return JsValue::UNDEFINED;
    }
    js::set(&s, "askDrafts", &crate::components::ask_card::set_busy(&drafts, &id, true, ""));
    mjs::redraw();
    let session = js::get_str(&s, "activeId");
    let path = format!("/api/asks/{}/answer", js_sys::encode_uri_component(&id));
    rustex1_kit::api::post_json(&path, &crate::components::ask_card::payload(&view), move |v| {
        let s = mjs::store_ref(STORE);
        let drafts = js::get(&s, "askDrafts");
        let record = js::get(&v, "ask");
        if js::is_missing(&record) {
            let msg = js::get_str(&js::get(&v, "error"), "message");
            js::set(&s, "askDrafts", &crate::components::ask_card::set_busy(&drafts, &id, false, if msg.is_empty() { "Could not submit the answers." } else { &msg }));
            mjs::redraw();
            return;
        }
        js::set(&s, "askDrafts", &crate::components::ask_card::set_busy(&drafts, &id, false, ""));
        let asks = js_sys::JSON::parse(&js_sys::JSON::stringify(&js::get(&s, "asks")).ok().and_then(|t| t.as_string()).unwrap_or_else(|| "{}".into())).unwrap_or_else(|_| js::obj().into());
        js::set(&asks, &id, &record);
        let target = ask_row(&s, &id);
        if !js::is_missing(&target) {
            js::set_str(&target, "level", "");
        }
        sync_ask_answered(&s, &asks);
        js::set(&s, "asks", &asks);
        let _ = current_rows(&s, true);
        if js::get_str(&v, "resume") == "chat" && js::get_str(&s, "activeId") == session {
            // The operator's answers go out as a thread direct reply to the
            // message that asked them, not as a fresh top-level prompt.
            if !reply_handle.is_empty() && !reply_event.is_empty() {
                js::set_str(&s, "replyTo", &reply_handle);
                js::set_str(&s, "replyToEvent", &reply_event);
            }
            crate::components::composer::set_draft(&s, &js::get_str(&v, "text"));
            send(JsValue::UNDEFINED, js_sys::Array::new());
        }
        mjs::redraw();
        virt_schedule();
    });
    JsValue::UNDEFINED
}

fn load_asks(_this: JsValue, _args: js_sys::Array) -> JsValue {
    let id = js::get_str(&mjs::store_ref(STORE), "activeId");
    if id.is_empty() {
        return JsValue::UNDEFINED;
    }
    let want = id.clone();
    rustex1_kit::api::get(&format!("/api/asks?session={}", js_sys::encode_uri_component(&id)), None, move |v| {
        let s = mjs::store_ref(STORE);
        if js::get_str(&s, "activeId") != want {
            return;
        }
        let map = js::obj();
        for a in js_sys::Array::try_from(js::get(&v, "asks")).unwrap_or_default().iter() {
            js::set(&map, &js::get_str(&a, "id"), &a);
        }
        let map_val: JsValue = map.into();
        sync_ask_answered(&s, &map_val);
        js::set(&s, "asks", &map_val);
        let _ = current_rows(&s, true);
        mjs::redraw();
        virt_schedule();
    });
    JsValue::UNDEFINED
}

fn load_view(_this: JsValue, _args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    let id = js::get_str(&s, "activeId");
    if id.is_empty() {
        return JsValue::UNDEFINED;
    }
    let want = id.clone();
    api::memory_view(&id, move |v| {
        let s = mjs::store_ref(STORE);
        if js::get_str(&s, "activeId") != want {
            return;
        }
        let parts = js_sys::Array::from(&js::get(&v, "parts"));
        let rows = js_sys::Array::new();
        for p in parts.iter() {
            rows.push(&thread_row(&p, 0.0));
        }
        js::set(&s, "threads", &rows.into());
        js::set_bool(&s, "compacted", js::get_bool(&v, "compacted"));
    });
    JsValue::UNDEFINED
}

fn compact(_this: JsValue, _args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    let id = js::get_str(&s, "activeId");
    if id.is_empty() || js::get_bool(&s, "compacting") {
        return JsValue::UNDEFINED;
    }
    js::set_bool(&s, "compacting", true);
    mjs::redraw();
    let payload = js::obj();
    let high = js::get(&s, "memoryHigh").as_f64().unwrap_or(0.0);
    if high > 0.0 {
        js::set_num(&payload, "high", high);
    }
    api::compact(&id, &payload.into(), move |_| {
        let s = mjs::store_ref(STORE);
        js::set_bool(&s, "compacting", false);
        load_view(JsValue::UNDEFINED, js_sys::Array::new());
        mjs::redraw();
    });
    JsValue::UNDEFINED
}

fn thread_index(rows: &js_sys::Array, key: &str) -> i32 {
    for (i, r) in rows.iter().enumerate() {
        if js::get_str(&r, "id") == key {
            return i as i32;
        }
    }
    -1
}

fn toggle_thread(_this: JsValue, args: js_sys::Array) -> JsValue {
    let key = js::arg_str(&args, 0);
    let s = mjs::store_ref(STORE);
    let rows = js_sys::Array::from(&js::get(&s, "threads"));
    let at = thread_index(&rows, &key);
    if at < 0 {
        return JsValue::UNDEFINED;
    }
    let row = rows.get(at as u32);
    if js::get_bool(&row, "leaf") {
        return JsValue::UNDEFINED;
    }
    if js::get_bool(&row, "expanded") {
        collapse_at(&s, &rows, at);
        return JsValue::UNDEFINED;
    }

    let id = js::get_str(&s, "activeId");
    let from = js::get(&row, "from").as_f64().unwrap_or(0.0);
    let n = js::get(&row, "n").as_f64().unwrap_or(1.0);
    js::set_bool(&row, "loading", true);
    mjs::redraw();

    let key2 = key.clone();
    api::zoom(&id, from, n, move |v| {
        let s = mjs::store_ref(STORE);
        let rows = js_sys::Array::from(&js::get(&s, "threads"));
        let at = thread_index(&rows, &key2);
        if at < 0 {
            return;
        }
        let row = rows.get(at as u32);
        js::set_bool(&row, "loading", false);
        let depth = js::get(&row, "depth").as_f64().unwrap_or(0.0);

        let kids = js_sys::Array::new();
        if js::get_str(&v, "kind") == "halves" {
            for p in js_sys::Array::from(&js::get(&v, "parts")).iter() {
                kids.push(&thread_row(&p, depth + 1.0));
            }
        }
        if kids.length() == 0 {
            mjs::redraw();
            return;
        }
        js::set_bool(&row, "expanded", true);
        let next = js_sys::Array::new();
        for (i, r) in rows.iter().enumerate() {
            next.push(&r);
            if i as i32 == at {
                for k in kids.iter() {
                    next.push(&k);
                }
            }
        }
        js::set(&s, "threads", &next.into());
        mjs::redraw();
    });
    JsValue::UNDEFINED
}

fn collapse_at(s: &JsValue, rows: &js_sys::Array, at: i32) {
    let row = rows.get(at as u32);
    let depth = js::get(&row, "depth").as_f64().unwrap_or(0.0);
    js::set_bool(&row, "expanded", false);
    let next = js_sys::Array::new();
    let mut skipping = false;
    for (i, r) in rows.iter().enumerate() {
        let d = js::get(&r, "depth").as_f64().unwrap_or(0.0);
        if i as i32 == at {
            skipping = true;
            next.push(&r);
            continue;
        }
        if skipping {
            if d > depth {
                continue;
            }
            skipping = false;
        }
        next.push(&r);
    }
    js::set(s, "threads", &next.into());
    mjs::redraw();
}


fn store_roster(s: &JsValue, list: &js_sys::Array) {
    if same_json(&js::get(s, "participants"), list) { return; }
    js::set(s, "participants", &list.clone().into());
    let by_id = js::obj();
    let mut agents = 0.0;
    let others = js_sys::Array::new();
    let active_others = js_sys::Array::new();
    let accents = js::obj();
    let icons = js::obj();
    for p in list.iter() {
        let id = js::get(&p, "id").as_f64().unwrap_or(-1.0);
        let handle = js::get_str(&p, "handle");
        js::set_str(&by_id, &format!("{id}"), &handle);
        let kind = js::get_str(&p, "kind");
        let is_person = kind == "user";
        let colour = js::get_str(&p, "accentColor");
        js::set_str(
            &accents,
            &handle,
            if is_person {
                crate::components::presence::USER_ACCENT
            } else if colour.is_empty() {
                crate::components::agents::DEFAULT_ACCENT
            } else {
                &colour
            },
        );
        let icon = js::get_str(&p, "icon");
        js::set_str(
            &icons,
            &handle,
            if is_person {
                crate::components::presence::USER_ICON
            } else if icon.is_empty() {
                crate::components::agents::DEFAULT_ICON
            } else {
                &icon
            },
        );
        if kind == "agent" {
            if js::get_bool(&p, "active") {
                agents += 1.0;
                active_others.push(&p);
            }
            others.push(&p);
        } else if is_person && handle != "user" {
            if js::get_bool(&p, "active") {
                active_others.push(&p);
            }
            others.push(&p);
        }
    }
    let presence_seats = js_sys::Array::new();
    let me = js::obj();
    js::set_num(&me, "id", 0.0);
    js::set_str(&me, "kind", "user");
    js::set_str(&me, "handle", "user");
    js::set_bool(&me, "current", true);
    js::set_bool(&me, "active", true);
    js::set_str(&me, "icon", crate::components::presence::USER_ICON);
    js::set_str(&me, "accentColor", crate::components::presence::USER_ACCENT);
    presence_seats.push(&me);
    for p in active_others.iter() {
        presence_seats.push(&p);
    }
    js::set(s, "others", &others.into());
    js::set(s, "activeOthers", &active_others.into());
    js::set(s, "presenceSeats", &presence_seats.into());
    js::set(s, "accents", &accents);
    js::set(s, "icons", &icons);
    js::set(s, "handles", &by_id);
    js::set_num(s, "agentCount", agents);
    js::set_bool(s, "isGroup", agents > 1.0);
}

pub fn chat_rows_of(sessions: &JsValue) -> JsValue {
    let mut rows: Vec<JsValue> = js_sys::Array::from(sessions)
        .iter()
        .filter(|s| js::get_str(s, "factoryId").is_empty() && js::get_str(s, "sessionKind").is_empty())
        .collect();
    rows.sort_by(|a, b| {
        let time = |s: &JsValue| {
            let last = js::get_str(s, "lastEventAt");
            if last.is_empty() {
                js::get_str(s, "createdAt")
            } else {
                last
            }
        };
        time(b).cmp(&time(a))
    });
    let out = js_sys::Array::new();
    for r in rows {
        out.push(&r);
    }
    out.into()
}

fn chat_rows(_this: JsValue, _args: js_sys::Array) -> JsValue {
    chat_rows_of(&js::get(&mjs::store_ref(STORE), "sessions"))
}

fn open_session_row(_this: JsValue, args: js_sys::Array) -> JsValue {
    let id = js::arg_str(&args, 0);
    if id.is_empty() {
        return JsValue::UNDEFINED;
    }
    let group_open = js::get_bool(&mjs::store_ref("groupDraft"), "open");
    crate::components::group_editor::deselect();
    let s = mjs::store_ref(STORE);
    let home = mjs::store_ref("home");
    if js::get_str(&s, "activeId") == id {
        if group_open {
            open_session_editor(JsValue::UNDEFINED, js_sys::Array::new());
        } else if js::get_bool(&home, "asideOpen") {
            js::set_bool(&home, "asideOpen", false);
            let draft = mjs::store_ref("sessionDraft");
            js::set_bool(&draft, "open", false);
        } else {
            open_session_editor(JsValue::UNDEFINED, js_sys::Array::new());
        }
        mjs::redraw();
        return JsValue::UNDEFINED;
    }
    preview_session(JsValue::UNDEFINED, args)
}

fn open_agent(_this: JsValue, args: js_sys::Array) -> JsValue {
    crate::components::agents::open_editor(&js::arg_str(&args, 0));
    JsValue::UNDEFINED
}

fn open_session_editor(_this: JsValue, _args: js_sys::Array) -> JsValue {
    let live = mjs::store_ref(STORE);
    let draft = mjs::store_ref("sessionDraft");
    crate::components::aside_panels::close();
    let meta = js::get(&live, "session");
    js::call(&draft, "seed", &[meta, JsValue::from_str(STORE)]);
    js::set_bool(&draft, "open", true);
    mjs::redraw();
    JsValue::UNDEFINED
}

fn remove_agent(_this: JsValue, args: js_sys::Array) -> JsValue {
    let pid = js::arg_num(&args, 0, 0.0);
    if pid <= 0.0 {
        return JsValue::UNDEFINED;
    }
    let s = mjs::store_ref(STORE);
    let id = js::get_str(&s, "activeId");
    if id.is_empty() {
        return JsValue::UNDEFINED;
    }
    let payload = js::obj();
    js::set_str(&payload, "op", "kick");
    js::set_num(&payload, "id", pid);
    let sid = id.clone();
    rustex1_kit::api::post_json(
        &format!("/api/sessions/{sid}/participants/ops"),
        &payload.into(),
        move |_| {
            load_roster(&sid);
            mjs::redraw();
        },
    );
    JsValue::UNDEFINED
}

fn reload_roster(_this: JsValue, _args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    let id = js::get_str(&s, "activeId");
    if !id.is_empty() {
        load_roster(&id);
    }
    JsValue::UNDEFINED
}

fn load_roster(id: &str) {
    let want = id.to_string();
    rustex1_kit::api::get(
        &format!("/api/sessions/{id}/participants"),
        None,
        move |v| {
            let s = mjs::store_ref(STORE);
            if js::get_str(&s, "activeId") != want {
                return;
            }
            store_roster(&s, &js_sys::Array::from(&js::get(&v, "participants")));
        },
    );
}


fn tree_escape(_this: JsValue, args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    let event = js::arg(&args, 0);
    if js::get_bool(&event, "repeat") { return JsValue::UNDEFINED; }
    if js::get_bool(&s, "treeOpen") {
        js::call(&event, "preventDefault", &[]);
        return tree_close(JsValue::UNDEFINED, js_sys::Array::new());
    }
    let now = js_sys::Date::now();
    let previous = js::get(&s, "treeEscapeAt").as_f64().unwrap_or(0.0);
    js::set_num(&s, "treeEscapeAt", now);
    let id = js::get_str(&s, "activeId");
    if previous == 0.0 || now - previous > 750.0 || id.is_empty() || js::get_bool(&s, "waiting") {
        return JsValue::UNDEFINED;
    }
    js::call(&event, "preventDefault", &[]);
    js::set_num(&s, "treeEscapeAt", 0.0);
    js::set_bool(&s, "treeOpen", true);
    js::set_bool(&s, "treeLoading", true);
    let request = js::get(&s, "treeRequest").as_f64().unwrap_or(0.0) + 1.0;
    js::set_num(&s, "treeRequest", request);
    js::set(&s, "treeRows", &js_sys::Array::new().into());
    mjs::redraw();
    let want = id.clone();
    api::tree(&id, move |v| {
        let s = mjs::store_ref(STORE);
        if js::get_str(&s, "activeId") != want || !js::get_bool(&s, "treeOpen")
            || js::get(&s, "treeRequest").as_f64() != Some(request) { return; }
        let nodes = js_sys::Array::from(&js::get(&v, "nodes"));
        let cursor = js::get_str(&v, "cursor");
        let rows = crate::components::history_tree::flatten(&nodes, &cursor);
        let array = js_sys::Array::from(&rows);
        let index = array.iter().position(|r| js::get_str(&r, "id") == cursor).unwrap_or(0);
        js::set(&s, "treeRows", &rows);
        js::set_bool(&s, "treeLoading", false);
        crate::components::history_tree::select(&s, index as i64);
        mjs::redraw();
    });
    JsValue::UNDEFINED
}

fn tree_reset_escape(_this: JsValue, _args: js_sys::Array) -> JsValue {
    js::set_num(&mjs::store_ref(STORE), "treeEscapeAt", 0.0);
    JsValue::UNDEFINED
}

fn tree_close(_this: JsValue, _args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    js::set_bool(&s, "treeOpen", false);
    js::set_num(&s, "treeEscapeAt", 0.0);
    mjs::redraw();
    crate::components::history_tree::focus_composer();
    JsValue::UNDEFINED
}

fn tree_select(_this: JsValue, args: js_sys::Array) -> JsValue {
    crate::components::history_tree::select(&mjs::store_ref(STORE), js::arg_num(&args, 0, 0.0) as i64);
    JsValue::UNDEFINED
}

fn tree_move(_this: JsValue, args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    let index = js::get(&s, "treeIndex").as_f64().unwrap_or(0.0) as i64;
    crate::components::history_tree::select(&s, index + js::arg_num(&args, 0, 0.0) as i64);
    JsValue::UNDEFINED
}

fn tree_choose_selected(_this: JsValue, _args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    let rows = js_sys::Array::from(&js::get(&s, "treeRows"));
    let index = js::get(&s, "treeIndex").as_f64().unwrap_or(0.0) as u32;
    let args = js_sys::Array::new();
    args.push(&JsValue::from_str(&js::get_str(&rows.get(index), "id")));
    tree_choose(JsValue::UNDEFINED, args)
}

fn tree_choose(_this: JsValue, args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    let id = js::arg_str(&args, 0);
    if id.is_empty() || js::get_bool(&s, "waiting") { return JsValue::UNDEFINED; }
    let session = js::get_str(&s, "activeId");
    let payload = js::obj();
    js::set_str(&payload, "eventId", &id);
    api::set_cursor(&session.clone(), &payload.into(), move |v| {
        let s = mjs::store_ref(STORE);
        if js::get_str(&s, "activeId") != session || !js::get_bool(&v, "ok") { return; }
        js::set_str(&s, "cursor", &js::get_str(&v, "cursor"));
        js::set_bool(&s, "treeOpen", false);
        crate::components::composer::reset_history(&s);
        open_session_by_id(&session);
        mjs::redraw();
        let callback = wasm_bindgen::closure::Closure::once_into_js(move || {
            let document = js::get(&js_sys::global(), "document");
            let input = js::call(&document, "querySelector", &[JsValue::from_str("#home .composer .draft-ta")]);
            if !js::is_missing(&input) { js::call(&input, "focus", &[]); }
        });
        js::call(&js_sys::global(), "requestAnimationFrame", &[callback]);
    });
    JsValue::UNDEFINED
}

fn fork_prompt(_this: JsValue, args: js_sys::Array) -> JsValue {
    let event_id = js::arg_str(&args, 0);
    let prompt = js::arg_str(&args, 1);
    let id = js::get_str(&mjs::store_ref(STORE), "activeId");
    if id.is_empty() || event_id.is_empty() { return JsValue::UNDEFINED; }
    let payload = js::obj();
    js::set_str(&payload, "eventId", &event_id);
    js::set_bool(&payload, "before", true);
    let want = id.clone();
    api::set_cursor(&id, &payload.into(), move |v| {
        let s = mjs::store_ref(STORE);
        if js::get_str(&s, "activeId") != want || !js::get_bool(&v, "ok") { return; }
        js::set_str(&s, "cursor", &js::get_str(&v, "cursor"));
        crate::components::composer::set_draft(&s, &prompt);
        open_session_by_id(&want);
        mjs::redraw();
        let expected = want.clone();
        let callback = wasm_bindgen::closure::Closure::once_into_js(move || {
            if js::get_str(&mjs::store_ref(STORE), "activeId") != expected { return; }
            let document = js::get(&js_sys::global(), "document");
            let input = js::call(&document, "querySelector", &[JsValue::from_str("#home .composer .draft-ta")]);
            if !js::is_missing(&input) { js::call(&input, "focus", &[]); }
        });
        js::call(&js_sys::global(), "requestAnimationFrame", &[callback]);
    });
    JsValue::UNDEFINED
}

fn handle_of(_this: JsValue, args: js_sys::Array) -> JsValue {
    let pid = js::arg_num(&args, 0, 0.0);
    let s = mjs::store_ref(STORE);
    let map = js::get(&s, "handles");
    let h = js::get_str(&map, &format!("{pid}"));
    JsValue::from_str(&h)
}



fn notice(s: &JsValue, text: &str) {
    push_message(s, "system", text, "");
    let rows = js_sys::Array::from(&js::get(s, "messages"));
    if rows.length() > 0 { js::set_bool(&rows.get(rows.length() - 1), "commandNotice", true); }
    pin_to_bottom();
    mjs::redraw();
}

fn record_notice(session: &str, text: &str) {
    let payload = js::obj();
    js::set_str(&payload, "sessionId", session);
    js::set_str(&payload, "text", text);
    let session = session.to_string();
    let text = text.to_string();
    rustex1_kit::api::post_json("/api/session/status", &payload.into(), move |result| {
        let s = mjs::store_ref(STORE);
        if js::get_str(&s, "activeId") != session { return; }
        if !js::get_bool(&result, "ok") {
            notice(&s, "Could not save the session status.");
            return;
        }
        notice(&s, &text);
        let rows = js_sys::Array::from(&js::get(&s, "messages"));
        if rows.length() > 0 {
            let row = rows.get(rows.length() - 1);
            js::set_str(&row, "id", &js::get_str(&result, "eventId"));
            js::set_str(&row, "eventId", &js::get_str(&result, "eventId"));
            js::set_str(&row, "ts", &js::get_str(&result, "ts"));
        }
        mjs::redraw();
    });
}

fn run_command(s: &JsValue, line: &str) {
    let line = line.trim();
    let (cmd_raw, rest) = match line.find(char::is_whitespace) {
        Some(pos) => (&line[..pos], line[pos..].trim()),
        None => (line, ""),
    };
    let cmd = cmd_raw.to_ascii_lowercase();
    let args: Vec<String> = rest
        .split_whitespace()
        .map(|a| a.trim_start_matches('@').to_string())
        .collect();
    match cmd.as_str() {
        "/invite" => invite_command(s, &args),
        "/uninvite" | "/kick" => uninvite_command(s, &args),
        "/phrase" => phrase_command(s, rest),
        "/help" => {
            crate::components::composer::set_draft(s, "");
            notice(
                s,
                "/invite @name — add an agent or person to this conversation\n\
                 /kick @name — remove an agent or person (/uninvite also works)\n\
                 /phrase <text> — save a reusable prompt above the composer\n\
                 /help — this list",
            );
        }
        other => {
            notice(s, &format!("Unknown command {other}. Try /help."));
        }
    }
}

fn phrase_command(s: &JsValue, phrase: &str) {
    let phrase = phrase.trim();
    if phrase.is_empty() {
        notice(s, "Usage: /phrase <text> — save a reusable prompt above the composer.");
        return;
    }
    if js::get_str(s, "activeId").is_empty() {
        notice(s, "Open a conversation first, then /phrase a reusable prompt.");
        return;
    }
    let prev = js::get(s, "phrases");
    let phrases = js_sys::Array::from(&prev);
    let exists = phrases.iter().any(|p| p.as_string().as_deref() == Some(phrase));
    if !exists {
        let next = js_sys::Array::new();
        for p in phrases.iter() {
            next.push(&p);
        }
        next.push(&JsValue::from_str(phrase));
        let next: JsValue = next.into();
        js::set(s, "phrases", &next);
        save_phrases(s, &next, &prev);
    }
    crate::components::composer::set_draft(s, "");
    mjs::redraw();
}

fn invite_command(s: &JsValue, names: &[String]) {
    let session = js::get_str(s, "activeId");
    if session.is_empty() {
        notice(s, "Open a conversation first, then /invite someone into it.");
        return;
    }
    if names.is_empty() {
        notice(s, "Usage: /invite @name — an agent's handle, or a person's name.");
        return;
    }

    let seats = js_sys::Array::from(&js::get(s, "others"));
    let seated: Vec<String> = seats.iter().filter(|p| js::get_bool(p, "active"))
        .map(|p| js::get_str(&p, "handle"))
        .collect();

    let mut invited: Vec<String> = Vec::new();
    let mut already: Vec<String> = Vec::new();
    for name in names {
        if invited.contains(name) || seated.contains(name) {
            already.push(name.clone());
        } else {
            invited.push(name.clone());
        }
    }

    let mut said: Vec<String> = Vec::new();
    if !already.is_empty() {
        said.push(format!("already here: @{}", already.join(", @")));
    }
    if invited.is_empty() {
        if !said.is_empty() {
            notice(s, &said.join("; "));
        }
        return;
    }

    crate::components::composer::set_draft(s, "");
    let total = invited.len();
    let results = std::rc::Rc::new(std::cell::RefCell::new((Vec::<String>::new(), Vec::<String>::new())));
    for name in invited.clone() {
        let payload = js::obj();
        js::set_str(&payload, "op", "invite");
        js::set_str(&payload, "name", &name);
        let session = session.clone();
        let results = std::rc::Rc::clone(&results);
        let said = said.clone();
        rustex1_kit::api::post_json(
            &format!("/api/sessions/{session}/participants/ops"),
            &payload.into(),
            move |v| {
                let mut results = results.borrow_mut();
                if js::get_bool(&v, "ok") {
                    results.0.push(name.clone());
                } else {
                    let why = js::get_str(&v, "error");
                    results.1.push(if why.is_empty() {
                        format!("Could not invite @{name}")
                    } else {
                        format!("{why}")
                    });
                }
                if results.0.len() + results.1.len() < total { return; }
                load_roster(&session);
                let mut messages = Vec::new();
                if !results.0.is_empty() { messages.push(format!("Invited @{}", results.0.join(", @"))); }
                messages.extend(results.1.clone());
                messages.extend(said.clone());
                let message = messages.join("; ");
                if !results.0.is_empty() { record_notice(&session, &message); }
                else {
                    let s = mjs::store_ref(STORE);
                    if js::get_str(&s, "activeId") == session { notice(&s, &message); }
                }
            },
        );
    }
}

fn uninvite_command(s: &JsValue, names: &[String]) {
    let session = js::get_str(s, "activeId");
    if session.is_empty() {
        notice(s, "Open a conversation first, then /kick an agent from it.");
        return;
    }
    if names.is_empty() {
        notice(s, "Usage: /kick @name");
        return;
    }
    let seats = js_sys::Array::from(&js::get(s, "activeOthers"));
    let mut targets = Vec::new();
    let mut missing = Vec::new();
    for name in names {
        if targets.iter().any(|(handle, _)| handle == name) || missing.contains(name) { continue; }
        if let Some(p) = seats.iter().find(|p| js::get_str(p, "handle") == *name) {
            if let Some(pid) = js::get(&p, "id").as_f64().filter(|id| *id > 0.0) {
                targets.push((name.clone(), pid));
                continue;
            }
        }
        missing.push(name.clone());
    }
    if targets.is_empty() {
        notice(s, &format!("@{} is not in this conversation.", missing.join(", @")));
        return;
    }
    crate::components::composer::set_draft(s, "");
    let total = targets.len();
    let results = std::rc::Rc::new(std::cell::RefCell::new((Vec::<String>::new(), Vec::<String>::new())));
    for (name, pid) in targets {
        let session = session.clone();
        let results = std::rc::Rc::clone(&results);
        let missing = missing.clone();
        let payload = js::obj();
        js::set_str(&payload, "op", "kick");
        js::set_num(&payload, "id", pid);
        rustex1_kit::api::post_json(
            &format!("/api/sessions/{session}/participants/ops"),
            &payload.into(),
            move |v| {
                let mut results = results.borrow_mut();
                if js::get_bool(&v, "ok") { results.0.push(name.clone()); }
                else { results.1.push(name.clone()); }
                if results.0.len() + results.1.len() != total { return; }
                load_roster(&session);
                let s = mjs::store_ref(STORE);
                let mut messages = Vec::new();
                if !results.0.is_empty() { messages.push(format!("Removed @{}", results.0.join(", @"))); }
                if !results.1.is_empty() { messages.push(format!("Could not remove @{}", results.1.join(", @"))); }
                if !missing.is_empty() { messages.push(format!("not in this conversation: @{}", missing.join(", @"))); }
                if !results.0.is_empty() { record_notice(&session, &messages.join("; ")); }
                else if js::get_str(&s, "activeId") == session { notice(&s, &messages.join("; ")); }
            },
        );
    }
}



fn find_thread_row(threads: &JsValue, id: &str) -> Option<JsValue> {
    for t in js_sys::Array::from(threads).iter() {
        let msg = js::get(&t, "message");
        if js::is_missing(&msg) || msg.is_null() {
            continue;
        }
        if js::get_str(&msg, "id") == id {
            return Some(msg);
        }
        let kids = js::get(&msg, "rows");
        if js_sys::Array::is_array(&kids) {
            if let Some(found) = crate::components::session::find_row(&kids, id) {
                return Some(found);
            }
        }
    }
    None
}

fn toggle_card(_this: JsValue, args: js_sys::Array) -> JsValue {
    let id = js::arg_str(&args, 0);
    let s = mjs::store_ref(STORE);
    let window = js::get(&s, "window");
    let visible = crate::components::session::find_row(&window, &id);
    let mut from_approvals = false;
    let mut from_threads = false;
    let row = GROUPS
        .with(|groups| groups.borrow().get(&id).cloned())
        .or_else(|| (id == crate::components::reasoning_card::STREAM_ID).then(|| js::get(&s, "streamRow")))
        .or_else(|| crate::components::session::find_row(&js::get(&s, "messages"), &id))
        .or_else(|| visible.clone())
        .or_else(|| {
            let found = find_thread_row(&js::get(&s, "threads"), &id);
            if found.is_some() {
                from_threads = true;
            }
            found
        })
        .or_else(|| {
            let found = crate::components::session::find_row(&js::get(&s, "approvals"), &id);
            if found.is_some() {
                from_approvals = true;
            }
            found
        });
    if has_selection() && row.as_ref().map(|r| js::get_str(r, "kind") != "error").unwrap_or(true) {
        return JsValue::UNDEFINED;
    }
    if let Some(row) = row {
        if id != crate::components::reasoning_card::STREAM_ID {
            js::set_bool(&s, "stickBottom", false);
        }
        let default = js::arg_str(&args, 1);
        let has_partial = js::arg(&args, 2).as_bool();
        let clicked = visible.as_ref().unwrap_or(&row);
        crate::components::session::toggle_row(clicked, &default, has_partial);
        if !js_sys::Object::is(clicked, &row) {
            for key in ["level", "expanded"] {
                let state = js::get(clicked, key);
                if !state.is_undefined() {
                    js::set(&row, key, &state);
                }
            }
        }
        if from_approvals {
            let next = js_sys::Array::from(&js::get(&s, "approvals"));
            js::set(&s, "approvals", &next.into());
        } else if from_threads {
            let next = js_sys::Array::from(&js::get(&s, "threads"));
            js::set(&s, "threads", &next.into());
        } else {
            let next = js_sys::Array::from(&js::get(&s, "messages"));
            js::set(&s, "messages", &next.into());
            if js::get_num(&window, "length") > 0.0 {
                js::set(&s, "window", &js_sys::Array::from(&window).into());
            }
        }
    }
    mjs::redraw();
    schedule_virtual();
    JsValue::UNDEFINED
}


fn has_selection() -> bool {
    let sel = js::call(&js_sys::global(), "getSelection", &[]);
    if sel.is_undefined() || sel.is_null() {
        return false;
    }
    js::call(&sel, "toString", &[])
        .as_string()
        .map(|t| !t.trim().is_empty())
        .unwrap_or(false)
}


fn defined_agent_field(handle: &str, field: &str) -> String {
    let ag = mjs::store_ref("agents");
    let choices = js::get(&ag, "choices");
    let list = if js_sys::Array::is_array(&choices) {
        js_sys::Array::from(&choices)
    } else {
        js_sys::Array::from(&js::get(&ag, "agents"))
    };
    list.iter()
        .find(|agent| js::get_str(agent, "name") == handle)
        .map(|agent| js::get_str(&agent, field))
        .unwrap_or_default()
}

pub(crate) fn accent_for(handle: &str) -> String {
    let found = defined_agent_field(handle, "accentColor");
    if found.is_empty() {
        crate::components::agents::DEFAULT_ACCENT.to_string()
    } else {
        found
    }
}

pub(crate) fn icon_for(handle: &str) -> String {
    let found = defined_agent_field(handle, "icon");
    if found.is_empty() {
        crate::components::agents::DEFAULT_ICON.to_string()
    } else if found == "hard-hats" {
        "hard-hat".to_string()
    } else {
        found
    }
}

pub(crate) fn accent_of(_this: JsValue, args: js_sys::Array) -> JsValue {
    let handle = js::arg_str(&args, 0);
    let s = mjs::store_ref(STORE);
    let found = js::get_str(&js::get(&s, "accents"), &handle);
    let out = if found.is_empty() { accent_for(&handle) } else { found };
    JsValue::from_str(&out)
}

pub(crate) fn icon_of(_this: JsValue, args: js_sys::Array) -> JsValue {
    let handle = js::arg_str(&args, 0);
    let s = mjs::store_ref(STORE);
    let found = js::get_str(&js::get(&s, "icons"), &handle);
    let out = if found.is_empty() { icon_for(&handle) } else if found == "hard-hats" { "hard-hat".to_string() } else { found };
    JsValue::from_str(&out)
}

pub fn start_reply(this: JsValue, args: js_sys::Array) -> JsValue {
    let handle = js::arg_str(&args, 0);
    if !handle.is_empty() {
        js::set_str(&this, "replyTo", &handle);
        js::set_str(&this, "replyToEvent", &js::arg_str(&args, 1));
        mjs::redraw();
        crate::components::history_tree::focus_composer();
    }
    JsValue::UNDEFINED
}

pub fn cancel_reply(this: JsValue, _args: js_sys::Array) -> JsValue {
    js::set_str(&this, "replyTo", "");
    js::set_str(&this, "replyToEvent", "");
    mjs::redraw();
    JsValue::UNDEFINED
}

pub fn cancel_direct_reply(this: JsValue, _args: js_sys::Array) -> JsValue {
    js::set_str(&this, "replyToEvent", "");
    mjs::redraw();
    JsValue::UNDEFINED
}

pub fn top_wait(_this: JsValue, args: js_sys::Array) -> JsValue {
    let runtime = js::arg(&args, 0);
    let per = js::get(&js::get(&js::get(&runtime, "state"), "queue"), "per_model_waiting");
    if js::is_missing(&per) || per.is_null() {
        return JsValue::from_str("");
    }
    let Ok(obj) = per.dyn_into::<js_sys::Object>() else {
        return JsValue::from_str("");
    };
    let mut best = String::new();
    let mut best_n = 0.0;
    for key in js_sys::Object::keys(&obj).iter() {
        let Some(name) = key.as_string() else { continue };
        let n = js::get_num(&obj, &name);
        if n > best_n {
            best_n = n;
            best = name;
        }
    }
    if best.is_empty() {
        return JsValue::from_str("");
    }
    JsValue::from_str(&format!("{best}: {best_n}"))
}

thread_local! {
    static RUN_POLL: std::cell::Cell<u32> = const { std::cell::Cell::new(0) };
}

fn clear_run_detail(id: &str) {
    let s = mjs::store_ref(STORE);
    if js::get_str(&s, "runDetailFor") != id {
        js::set(&s, "runDetail", &js::obj().into());
        js::set(&s, "runInfo", &js::obj().into());
        js::set_str(&s, "runDetailFor", id);
    }
}

fn load_stage_vars(team: &str, slug: &str) {
    let key = format!("{team}/{slug}");
    if js::get_str(&mjs::store_ref(STORE), "stageVarsFor") == key {
        return;
    }
    js::set_str(&mjs::store_ref(STORE), "stageVarsFor", &key);
    let q = format!("team={}&slug={}", js_sys::encode_uri_component(team), js_sys::encode_uri_component(slug));
    api::factory_get("blueprint", &q, move |bp| {
        let s = mjs::store_ref(STORE);
        if js::get_str(&s, "stageVarsFor") != key {
            return;
        }
        js::set_str(&s, "stageVars", &stage_vars(&bp));
    });
}

pub fn stage_vars(bp: &JsValue) -> String {
    let mut out = String::new();
    for n in js_sys::Array::try_from(js::get(bp, "nodes")).unwrap_or_default().iter() {
        if js::get_bool(&n, "reserved") {
            continue;
        }
        let path = crate::components::blueprint_model::node_path(&n);
        let look = crate::components::blueprint_model::stage_appearance(bp, &path);
        let color = js::get_str(&look, "color");
        out.push_str(&format!("{}: {color}; ", crate::helpers::stage_var(&path)));
        if let Some(leaf) = path.rsplit_once('/').map(|(_, l)| l) {
            out.push_str(&format!("{}: {color}; ", crate::helpers::stage_var(leaf)));
        }
    }
    out
}

pub fn reload_run_detail() {
    let id = js::get_str(&mjs::store_ref(STORE), "activeId");
    load_run_detail(&id, RUN_POLL.with(|n| { n.set(n.get() + 1); n.get() }));
}

fn load_run_detail(id: &str, seq: u32) {
    clear_run_detail(id);
    if id.is_empty() {
        return;
    }
    let q = format!("session={}", js_sys::encode_uri_component(id));
    let want = id.to_string();
    api::factory_get("cycle-detail", &q, move |v| {
        let s = mjs::store_ref(STORE);
        if js::get_str(&s, "activeId") != want || RUN_POLL.with(|n| n.get()) != seq {
            return;
        }
        let owner = js::get(&v, "factory");
        if !js::is_missing(&owner) {
            crate::components::scope::adopt(&js::get_str(&owner, "team"), &js::get_str(&owner, "slug"), &want);
            load_stage_vars(&js::get_str(&owner, "team"), &js::get_str(&owner, "slug"));
        }
        let run = js::get(&v, "run");
        let previous = js::get(&s, "runDetail");
        if !same_json(&previous, &v) {
            let info = crate::components::run_details::view(&v);
            if js::is_missing(&run) && !js::get_bool(&info, "hasArtifacts") {
                if !js::is_missing(&js::get(&previous, "run")) || js::get_bool(&js::get(&s, "runInfo"), "hasArtifacts") {
                    js::set(&s, "runDetail", &js::obj().into());
                    js::set(&s, "runInfo", &js::obj().into());
                }
                return;
            }
            js::set(&s, "runInfo", &info);
            js::set(&s, "runDetail", &v);
        }
        if js::is_missing(&run) {
            return;
        }
        if js::is_missing(&js::get(&run, "endedAt")) {
            let again = want.clone();
            let cb = wasm_bindgen::closure::Closure::once_into_js(move || {
                if RUN_POLL.with(|n| n.get()) == seq && crate::events::visible()
                    && js::get_str(&mjs::store_ref("home"), "primary").is_empty() {
                    load_run_detail(&again, seq);
                }
            });
            js::call_global("setTimeout", &[cb, JsValue::from_f64(4000.0)]);
        }
    });
}

fn toggle_run_timeline(_this: JsValue, _args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    let next = !js::get_bool(&s, "runTimeline");
    js::set_bool(&s, "runTimeline", next);
    remember_stored(LS_RUN_TIMELINE, if next { "1" } else { "0" });
    mjs::redraw();
    JsValue::UNDEFINED
}

fn toggle_run_details(_this: JsValue, _args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    let tab = js::get_str(&s, "runTab");
    if tab.is_empty() {
        let last = js::get_str(&s, "runTabLast");
        let last = if last.is_empty() { "artifacts".to_string() } else { last };
        js::set_str(&s, "runTab", &last);
        remember_stored(LS_RUN_TAB, &last);
        remember_stored(LS_RUN_SIDEBAR, "1");
    } else {
        js::set_str(&s, "runTabLast", &tab);
        js::set_str(&s, "runTab", "");
        remember_stored(LS_RUN_TAB, &tab);
        remember_stored(LS_RUN_SIDEBAR, "0");
    }
    mjs::redraw();
    JsValue::UNDEFINED
}

fn toggle_run_group(_this: JsValue, args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    let key = js::arg_str(&args, 0);
    let groups = js::get(&s, "runCollapsed");
    let open = !js::get_bool(&groups, &key);
    js::set_bool(&groups, &key, open);
    mjs::redraw();
    JsValue::UNDEFINED
}

fn set_media_view(_this: JsValue, args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    js::set_str(&s, "mediaView", &js::arg_str(&args, 0));
    mjs::redraw();
    JsValue::UNDEFINED
}

fn set_run_tab(_this: JsValue, args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    let tab = js::arg_str(&args, 0);
    js::set_str(&s, "runTab", &tab);
    js::set_str(&s, "runTabLast", &tab);
    remember_stored(LS_RUN_TAB, &tab);
    remember_stored(LS_RUN_SIDEBAR, "1");
    mjs::redraw();
    JsValue::UNDEFINED
}

fn run_timeline_layout(_this: JsValue, _args: js_sys::Array) -> JsValue {
    crate::components::run_timeline::layout(&js::get(&mjs::store_ref(STORE), "runDetail"))
}
