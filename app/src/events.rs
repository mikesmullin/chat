use rustex1_kit::{js, lifecycle, mjs};
use wasm_bindgen::{prelude::*, JsCast};

thread_local! {
    static SESSIONS: std::cell::RefCell<JsValue> = const { std::cell::RefCell::new(JsValue::UNDEFINED) };
    static APPROVALS: std::cell::RefCell<JsValue> = const { std::cell::RefCell::new(JsValue::UNDEFINED) };
    static SANDBOXES: std::cell::RefCell<JsValue> = const { std::cell::RefCell::new(JsValue::UNDEFINED) };
}

fn session_delta(delta: &JsValue) {
    SESSIONS.with(|slot| {
        let old = slot.borrow().clone();
        let by_id = js::obj();
        for row in js_sys::Array::from(&js::get(&old, "sessions")).iter() {
            js::set(&by_id, &js::get_str(&row, "id"), &row);
        }
        for row in js_sys::Array::from(&js::get(delta, "changed")).iter() {
            js::set(&by_id, &js::get_str(&row, "id"), &row);
        }
        let rows = js_sys::Array::new();
        for id in js_sys::Array::from(&js::get(delta, "order")).iter() {
            if let Some(id) = id.as_string() {
                let row = js::get(&by_id, &id);
                if !js::is_missing(&row) {
                    rows.push(&row);
                }
            }
        }
        let next = js::obj();
        js::set(&next, "sessions", &rows.into());
        js::set(&next, "projectRoot", &js::get(delta, "projectRoot"));
        let next: JsValue = next.into();
        *slot.borrow_mut() = next.clone();
        crate::components::live::apply_sessions(next);
    });
}

fn sandbox_delta(delta: &JsValue) {
    SANDBOXES.with(|slot| {
        let old = slot.borrow().clone();
        let by_id = js::obj();
        for row in js_sys::Array::from(&js::get(&old, "sandboxes")).iter() {
            js::set(&by_id, &js::get_str(&row, "id"), &row);
        }
        for row in js_sys::Array::from(&js::get(delta, "changed")).iter() {
            js::set(&by_id, &js::get_str(&row, "id"), &row);
        }
        let rows = js_sys::Array::new();
        for id in js_sys::Array::from(&js::get(delta, "order")).iter() {
            if let Some(id) = id.as_string() {
                let row = js::get(&by_id, &id);
                if !js::is_missing(&row) { rows.push(&row); }
            }
        }
        let next = js::obj();
        js::set(&next, "sandboxes", &rows.into());
        js::set(&next, "sboxUp", &js::get(delta, "sboxUp"));
        let next: JsValue = next.into();
        *slot.borrow_mut() = next.clone();
        crate::components::live::apply_sandboxes(&next);
    });
}

fn approval_delta(delta: &JsValue) {
    APPROVALS.with(|slot| {
        let previous = slot.borrow().clone();
        let next = js::obj();
        if let Ok(old) = previous.dyn_into::<js_sys::Object>() {
            for key in js_sys::Object::keys(&old).iter() {
                if let Some(key) = key.as_string() {
                    js::set(&next, &key, &js::get(&old, &key));
                }
            }
        }
        for key in js_sys::Array::from(&js::get(delta, "removed")).iter() {
            let _ = js_sys::Reflect::delete_property(&next, &key);
        }
        let changed = js::get(delta, "changed");
        if let Ok(changed) = changed.dyn_into::<js_sys::Object>() {
            for key in js_sys::Object::keys(&changed).iter() {
                if let Some(key) = key.as_string() {
                    js::set(&next, &key, &js::get(&changed, &key));
                }
            }
        }
        let next: JsValue = next.into();
        *slot.borrow_mut() = next.clone();
        crate::components::live::apply_pending(next);
    });
}

thread_local! {
    static CLIENT: String = format!("{}-{}", lifecycle::token(), js_sys::Math::random());
    static VIEW: std::cell::RefCell<String> = const { std::cell::RefCell::new(String::new()) };
}

pub fn client() -> String {
    CLIENT.with(Clone::clone)
}

pub fn visible() -> bool {
    !js::get_bool(&js::document().into(), "hidden")
}

pub fn sync_view(_this: JsValue, _args: js_sys::Array) -> JsValue {
    let primary = js::get_str(&mjs::store_ref("home"), "primary");
    let query = if visible() {
        match primary.as_str() {
            "" => {
                let id = js::get_str(&mjs::store_ref("live"), "activeId");
                if id.is_empty() { String::new() } else {
                    format!("chat&session={}&client={}", js_sys::encode_uri_component(&id), client())
                }
            }
            "blueprint" => {
                let run = js::get_str(&mjs::store_ref("factory"), "blueprintRun");
                if run.is_empty() { String::new() } else {
                    format!("blueprint&run={}", js_sys::encode_uri_component(&run))
                }
            }
            "sandboxes" | "jobs" | "run" | "repos" | "worktrees" | "prs" | "pr" | "runs" => primary,
            _ => String::new(),
        }
    } else { String::new() };
    if VIEW.with(|v| *v.borrow() != query) {
        VIEW.with(|v| *v.borrow_mut() = query.clone());
        crate::components::live::clear_observed_turns();
        connect("__chatViewEvents", &query);
    }
    JsValue::UNDEFINED
}

pub fn start() {
    connect("__chatEvents", "global");
    if !mjs::has_store("home") { return; }
    if VIEW.with(|v| v.borrow().is_empty()) { connect("__chatViewEvents", ""); }
    sync_view(JsValue::UNDEFINED, js_sys::Array::new());
    let listener = Closure::wrap(Box::new(move || {
        if !lifecycle::am_current() { return; }
        sync_view(JsValue::UNDEFINED, js_sys::Array::new());
        if visible() && js::get_str(&mjs::store_ref("home"), "primary").is_empty() {
            crate::components::live::resume_chat();
        }
    }) as Box<dyn FnMut()>).into_js_value();
    let document = js::document().into();
    let event = JsValue::from_str("visibilitychange");
    let old = js::get(&document, "__chatVisibility");
    if !js::is_missing(&old) {
        js::call(&document, "removeEventListener", &[event.clone(), old]);
    }
    js::set(&document, "__chatVisibility", &listener);
    js::call(&document, "addEventListener", &[event, listener]);
}

fn connect(key: &'static str, query: &str) {
    let global = js::global();
    let old = js::get(&global, key);
    if !js::is_missing(&old) {
        js::call(&old, "close", &[]);
        js::set(&global, key, &JsValue::UNDEFINED);
    }
    if query.is_empty() { return; }
    let ctor = js::get(&global, "EventSource");
    let Ok(ctor) = ctor.dyn_into::<js_sys::Function>() else {
        return;
    };
    let args = js_sys::Array::new();
    args.push(&JsValue::from_str(&format!("/api/events?view={query}")));
    let Ok(source) = js_sys::Reflect::construct(&ctor, &args) else {
        return;
    };
    let source: JsValue = source.into();
    js::set(&global, key, &source);
    if query.starts_with("chat&") {
        let opened = std::cell::Cell::new(false);
        let listener = Closure::wrap(Box::new(move |event: JsValue| {
            if opened.replace(true) && lifecycle::am_current()
                && js_sys::Object::is(&js::get(&event, "currentTarget"), &js::get(&js::global(), key)) {
                crate::components::live::clear_observed_turns();
                crate::components::live::resume_chat();
            }
        }) as Box<dyn FnMut(JsValue)>).into_js_value();
        js::call(&source, "addEventListener", &[JsValue::from_str("open"), listener]);
    }
    for name in [
        "sessions",
        "sessions-delta",
        "models",
        "approvals",
        "approvals-delta",
        "sandboxes",
        "sandboxes-delta",
        "queues",
        "turn-snapshot",
        "turn-event",
        "turn-finished",
        "session-read",
        "jobs",
        "blueprint",
        "factory-runs",
        "inbox",
        "prs",
        "runtime",
        "shields",
        "stage-activity",
        "targets",
    ] {
        let token = lifecycle::token();
        let callback = Closure::wrap(Box::new(move |event: JsValue| {
            if !lifecycle::am_current_token(&token) || !js_sys::Object::is(&js::get(&event, "currentTarget"), &js::get(&js::global(), key)) {
                return;
            }
            let data = js::get_str(&event, "data");
            if let Ok(value) = js_sys::JSON::parse(&data) {
                match name {
                    "sessions" => {
                        SESSIONS.with(|s| *s.borrow_mut() = value.clone());
                        crate::components::live::apply_sessions(value);
                    }
                    "sessions-delta" => session_delta(&value),
                    "models" => crate::components::live::apply_models(value),
                    "shields" => {
                        if let Some(state) = value.as_string() { crate::components::identity_switcher::receive_shields(&state); }
                    }
                    "runtime" => crate::components::live::apply_runtime(value),
                    "stage-activity" => {
                        js::set(&rustex1_kit::mjs::store_ref("live"), "stageActivities", &value);
                    }
                    "approvals" => {
                        APPROVALS.with(|s| *s.borrow_mut() = value.clone());
                        crate::components::live::apply_pending(value);
                    }
                    "approvals-delta" => approval_delta(&value),
                    "sandboxes" => {
                        SANDBOXES.with(|s| *s.borrow_mut() = value.clone());
                        crate::components::live::apply_sandboxes(&value);
                    }
                    "sandboxes-delta" => sandbox_delta(&value),
                    "queues" => crate::components::live::apply_queue(value),
                    "turn-snapshot" => crate::components::live::receive_turn_snapshot(value),
                    "turn-event" => crate::components::live::receive_turn_event(value),
                    "turn-finished" => crate::components::notification_toggle::completed(
                        &js::get_str(&value, "sessionId"), &js::get_str(&value, "turnId"), js::get(&value, "completedAt").as_f64()),
                    "session-read" => crate::components::notification_toggle::receive_read(&value),
                    "jobs" => crate::components::jobs::apply_topic(value),
                    "blueprint" => crate::components::factory::apply_blueprint_topic(&value),
                    "factory-runs" => crate::components::factory::apply_runs_topic(&value),
                    "inbox" => crate::components::inbox::apply_topic(value),
                    "prs" => crate::components::vcs::apply_topic(value),
                    "targets" => {
                        crate::components::live::load_targets(JsValue::UNDEFINED, js_sys::Array::new());
                    }
                    _ => {}
                }
            }
        }) as Box<dyn FnMut(JsValue)>)
        .into_js_value();
        js::call(
            &source,
            "addEventListener",
            &[JsValue::from_str(name), callback],
        );
    }
}
