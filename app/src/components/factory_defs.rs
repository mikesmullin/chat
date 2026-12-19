use std::cell::{Cell, RefCell};

use js_sys::Array;
use wasm_bindgen::JsValue;

use rustex1_kit::mjs::Def;
use rustex1_kit::{js, mjs};

use crate::api;
use crate::components::factory::STORE;

thread_local! {
    static EDIT_SEQ: Cell<u32> = const { Cell::new(0) };
    static PENDING: RefCell<Option<(String, String)>> = const { RefCell::new(None) };
    static ROW_SEQ: Cell<u32> = const { Cell::new(0) };
}

const AUTOSAVE_MS: f64 = 600.0;

fn store() -> JsValue {
    mjs::store_ref(STORE)
}

fn scope() -> Option<(String, String)> {
    let s = store();
    let team = js::get_str(&s, "team");
    let slug = js::get_str(&s, "slug");
    if team.is_empty() || slug.is_empty() {
        None
    } else {
        Some((team, slug))
    }
}

fn enc(v: &str) -> String {
    js::call_global("encodeURIComponent", &[JsValue::from_str(v)])
        .as_string()
        .unwrap_or_default()
}

thread_local! {
    static ROUTE_ITEM: std::cell::RefCell<Option<(String, String, String)>> = const { std::cell::RefCell::new(None) };
}

pub fn push_route(section: &str, item: &str) {
    let Some(path) = crate::components::scope::factory_path(section, item) else { return };
    if mjs::router_uri() != path {
        mjs::router_set(&path);
    }
}

pub fn push_judge_route(slug: &str, tab: &str) {
    let Some(path) = crate::components::scope::judge_path(slug, tab) else { return };
    if mjs::router_uri() != path {
        mjs::router_set(&path);
    }
}

fn push_file(path: &str) {
    let Some(base) = crate::components::scope::factory_path("definition", "") else { return };
    let target = format!("{base}?file={}", enc(path).replace("%2F", "/"));
    let location = js::get(&js::global(), "location");
    let current = format!("{}{}", js::get_str(&location, "pathname"), js::get_str(&location, "search"));
    if current != target {
        js::call(&js::get(&js::global(), "history"), "pushState", &[JsValue::NULL, JsValue::from_str(""), JsValue::from_str(&target)]);
    }
}

pub fn open_from_route(section: &str, item: &str) {
    open_from_route_at(section, item, "");
}

pub fn open_judge_from_route(item: &str, tab: &str) {
    open_from_route_at("judges", item, tab);
}

fn open_from_route_at(section: &str, item: &str, tab: &str) {
    ROUTE_ITEM.with(|p| *p.borrow_mut() = Some((section.to_string(), item.to_string(), tab.to_string())));
    try_pending();
}

pub fn reset_section(section: &str) {
    let s = store();
    match section {
        "dashboard" | "metrics" => js::set_str(&s, "metricTab", "spend"),
        "self-improvement" => js::set_str(&s, "suggestionTab", "review"),
        "definition" => {
            flush(Some(Box::new(|| {
                let s = store();
                js::set_str(&s, "definitionFilePath", "");
                js::set(&s, "definitionFile", &js::obj().into());
                mjs::redraw();
            })));
        }
        "chats" => {
            crate::components::group_editor::deselect();
        }
        _ => {}
    }
}

pub fn clear_pending() {
    ROUTE_ITEM.with(|p| *p.borrow_mut() = None);
}

pub fn try_pending() {
    let Some((section, item, tab)) = ROUTE_ITEM.with(|p| p.borrow().clone()) else { return };
    let want = mjs::store_ref("scope");
    let (url_team, url_slug) = (js::get_str(&want, "team"), js::get_str(&want, "slug"));
    let _ = url_slug;
    if scope().map(|(team, _)| team != url_team).unwrap_or(true) {
        return;
    }
    let s = store();
    let found = |field: &str| list(&js::get(&s, field)).iter().find(|r| js::get_str(r, "name") == item);
    let opened = match (section.as_str(), item.as_str()) {
        ("workers", "new") => { open_worker(worker_draft(&js::obj().into())); true }
        ("automations", "new") => { new_automation(JsValue::UNDEFINED, Array::new()); true }
        ("webhooks", "new") => { new_webhook(JsValue::UNDEFINED, Array::new()); true }
        ("workers", _) => found("workerDefs").map(|r| open_worker(worker_draft(&r))).is_some(),
        ("automations", _) => found("automations").map(|r| open_automation(draft_from(&r))).is_some(),
        ("webhooks", _) => found("webhooks").map(|r| open_webhook_row(&r)).is_some(),
        ("judges", _) => {
            if tab.is_empty() {
                js::call(&s, "openJudge", &[JsValue::from_str(&item)]);
            } else {
                js::call(
                    &s,
                    "openJudgeTab",
                    &[JsValue::from_str(&item), JsValue::from_str(&tab)],
                );
            }
            true
        }
        ("benchmarks", _) => { js::call(&s, "openBenchmark", &[JsValue::from_str(&item)]); true }
        ("dashboard" | "metrics", _) => { js::call(&s, "setMetricTab", &[JsValue::from_str(&item)]); true }
        ("self-improvement", _) => { js::call(&s, "setSuggestionTab", &[JsValue::from_str(&item)]); true }
        ("definition", _) => { open_file(JsValue::UNDEFINED, Array::of1(&JsValue::from_str(&item))); true }
        ("chats", _) => {
            crate::components::group_editor::open(JsValue::UNDEFINED, Array::of1(&JsValue::from_str(&item)));
            true
        }
        _ => true,
    };
    if opened {
        clear_pending();
    }
}

fn query() -> Option<String> {
    scope().map(|(team, slug)| format!("team={}&slug={}", enc(&team), enc(&slug)))
}

fn body() -> Option<JsValue> {
    let (team, slug) = scope()?;
    let o = js::obj();
    js::set_str(&o, "team", &team);
    js::set_str(&o, "slug", &slug);
    Some(o.into())
}

fn error_of(v: &JsValue) -> Option<String> {
    let err = js::get(v, "error");
    if js::is_missing(&err) && js::get(v, "ok").as_bool() != Some(false) {
        return None;
    }
    let msg = if err.is_object() {
        js::get_str(&err, "message")
    } else {
        err.as_string().unwrap_or_default()
    };
    Some(if msg.is_empty() { "request failed".to_string() } else { msg })
}

fn list(v: &JsValue) -> Array {
    Array::try_from(v.clone()).unwrap_or_default()
}

fn problems_of(v: &JsValue) -> Array {
    let direct = js::get(v, "problems");
    let raw = if js::is_missing(&direct) {
        js::get(&js::get(&js::get(v, "error"), "detail"), "problems")
    } else {
        direct
    };
    let out = Array::new();
    for (i, p) in list(&raw).iter().enumerate() {
        let o = js::obj();
        js::set_str(&o, "key", &format!("p{i}"));
        js::set_str(&o, "path", &js::get_str(&p, "path"));
        js::set_str(&o, "message", &js::get_str(&p, "message"));
        out.push(&o.into());
    }
    out
}

fn short(sha: &str) -> String {
    sha.chars().take(7).collect()
}

fn next_key(prefix: &str) -> String {
    ROW_SEQ.with(|n| {
        n.set(n.get() + 1);
        format!("{prefix}{}", n.get())
    })
}

// Note: a macro, not a generic fn — blaze's wasm codegen cannot monomorphize
// a generic `f: impl FnOnce()` wrapper around Closure::once_into_js.
macro_rules! later {
    ($ms:expr, $f:expr $(,)?) => {{
        let cb = wasm_bindgen::closure::Closure::once_into_js($f);
        js::call_global("setTimeout", &[cb, JsValue::from_f64($ms)]);
    }};
}

fn group_files(files: &Array) -> JsValue {
    let mut groups: Vec<(String, Array)> = Vec::new();
    let mut sorted: Vec<JsValue> = files.iter().collect();
    sorted.sort_by_key(|f| js::get_str(f, "path"));
    for f in sorted {
        let path = js::get_str(&f, "path");
        let dir = match path.rsplit_once('/') {
            Some((d, _)) => d.to_string(),
            None => ".".to_string(),
        };
        let o = js::obj();
        js::set_str(&o, "path", &path);
        js::set_str(&o, "name", path.rsplit('/').next().unwrap_or(&path));
        js::set_bool(&o, "dirty", js::get_bool(&f, "dirty"));
        match groups.iter().find(|(d, _)| d == &dir) {
            Some((_, list)) => {
                list.push(&o.into());
            }
            None => {
                let list = Array::new();
                list.push(&o.into());
                groups.push((dir, list));
            }
        }
    }
    let out = Array::new();
    for (dir, files) in groups {
        let g = js::obj();
        js::set_str(&g, "dir", &dir);
        js::set(&g, "files", &files.into());
        out.push(&g.into());
    }
    out.into()
}

fn apply_problems(problems: &Array) {
    let s = store();
    js::set(&s, "definitionProblems", &problems.clone().into());
    let file = js::get(&s, "definitionFile");
    let path = js::get_str(&file, "path");
    if path.is_empty() {
        return;
    }
    let mine = Array::new();
    let mut others = 0.0;
    for p in problems.iter() {
        if js::get_str(&p, "path") == path {
            mine.push(&p);
        } else {
            others += 1.0;
        }
    }
    js::set(&file, "problems", &mine.into());
    js::set_num(&file, "others", others);
}

pub fn load_files(_this: JsValue, _args: Array) -> JsValue {
    let Some(q) = query() else { return JsValue::UNDEFINED };
    api::factory_get("factory-files", &q, |v| {
        if error_of(&v).is_some() {
            return;
        }
        let s = store();
        let files = list(&js::get(&v, "files"));
        let paths = Array::new();
        for f in files.iter() {
            paths.push(&js::get(&f, "path"));
        }
        js::set(&s, "definitionFiles", &paths.into());
        js::set(&s, "definitionFilesGroups", &group_files(&files));
        let pending = list(&js::get(&v, "dirty")).length() + list(&js::get(&v, "deleted")).length();
        js::set_num(&s, "definitionPending", pending as f64);
        js::set_str(&s, "definitionHead", &short(&js::get_str(&v, "head")));
        let file = js::get(&s, "definitionFile");
        let open = js::get_str(&file, "path");
        if !open.is_empty() {
            let dirty = list(&js::get(&v, "dirty")).iter().any(|p| p.as_string().as_deref() == Some(open.as_str()));
            js::set_bool(&file, "dirty", dirty);
        }
        apply_problems(&problems_of(&v));
    });
    JsValue::UNDEFINED
}

fn write_now(path: String, content: String, then: Option<Box<dyn FnOnce()>>) {
    let Some(payload) = body() else { return };
    js::set_str(&payload, "path", &path);
    js::set_str(&payload, "content", &content);
    let mut then = then;
    api::factory_post("factory-file-write", &payload, move |v| {
        let s = store();
        let file = js::get(&s, "definitionFile");
        let same = js::get_str(&file, "path") == path;
        match error_of(&v) {
            Some(msg) => {
                if same {
                    js::set_str(&file, "status", &format!("not saved: {msg}"));
                }
                apply_problems(&problems_of(&v));
            }
            None => {
                if same && PENDING.with(|p| p.borrow().is_none()) {
                    js::set_str(&file, "status", "saved to disk");
                }
                apply_problems(&problems_of(&v));
                load_files(JsValue::UNDEFINED, Array::new());
            }
        }
        mjs::redraw();
        if let Some(f) = then.take() {
            f();
        }
    });
}

fn flush(then: Option<Box<dyn FnOnce()>>) {
    EDIT_SEQ.with(|n| n.set(n.get() + 1));
    match PENDING.with(|p| p.borrow_mut().take()) {
        Some((path, content)) => write_now(path, content, then),
        None => {
            if let Some(f) = then {
                f();
            }
        }
    }
}

fn open_path(path: String) {
    let Some(q) = query() else { return };
    let s = store();
    js::set_str(&s, "definitionFilePath", &path);
    let q = format!("{q}&path={}", enc(&path));
    api::factory_get("factory-file", &q, move |v| {
        let s = store();
        if js::get_str(&s, "definitionFilePath") != path {
            return;
        }
        let file = js::obj();
        if error_of(&v).is_some() {
            js::set_str(&s, "definitionFilePath", "");
        } else {
            js::set_str(&file, "path", &js::get_str(&v, "path"));
            js::set_str(&file, "content", &js::get_str(&v, "content"));
            js::set_str(&file, "status", "");
            js::set_bool(&file, "dirty", false);
            js::set(&file, "problems", &Array::new().into());
            js::set_num(&file, "others", 0.0);
        }
        js::set(&s, "definitionFile", &file.into());
        let problems = list(&js::get(&s, "definitionProblems"));
        apply_problems(&problems);
        load_files(JsValue::UNDEFINED, Array::new());
        mjs::redraw();
    });
}

fn open_file(_this: JsValue, args: Array) -> JsValue {
    let path = js::arg_str(&args, 0);
    if path.is_empty() {
        return JsValue::UNDEFINED;
    }
    push_file(&path);
    flush(Some(Box::new(move || open_path(path))));
    JsValue::UNDEFINED
}

fn on_editor_input(_this: JsValue, args: Array) -> JsValue {
    let value = js::arg_str(&args, 0);
    let s = store();
    let file = js::get(&s, "definitionFile");
    let path = js::get_str(&file, "path");
    if path.is_empty() {
        return JsValue::UNDEFINED;
    }
    js::set_str(&file, "content", &value);
    js::set_str(&file, "status", "saving…");
    PENDING.with(|p| *p.borrow_mut() = Some((path, value)));
    let seq = EDIT_SEQ.with(|n| {
        n.set(n.get() + 1);
        n.get()
    });
    later!(AUTOSAVE_MS, move || {
        if EDIT_SEQ.with(|n| n.get()) == seq {
            flush(None);
        }
    });
    mjs::redraw();
    JsValue::UNDEFINED
}

fn line_numbers(_this: JsValue, _args: Array) -> JsValue {
    let file = js::get(&store(), "definitionFile");
    let content = js::get_str(&file, "content");
    let n = content.lines().count().clamp(1, 400);
    (1..=n).map(|i| i.to_string()).collect::<Vec<_>>().join("\n").into()
}

fn set_path(_this: JsValue, args: Array) -> JsValue {
    let path = js::arg_str(&args, 0).trim().to_string();
    let Some(payload) = body() else { return JsValue::UNDEFINED };
    if path.is_empty() {
        return JsValue::UNDEFINED;
    }
    js::set_str(&payload, "path", &path);
    flush(Some(Box::new(move || {
        api::factory_post("factory-path", &payload, |v| {
            let s = store();
            match error_of(&v) {
                Some(msg) => js::set_str(&s, "pathError", &msg),
                None => {
                    js::set_str(&s, "pathError", "");
                    reset_editor();
                    load_files(JsValue::UNDEFINED, Array::new());
                }
            }
            mjs::redraw();
        });
    })));
    JsValue::UNDEFINED
}

pub fn reset_editor() {
    EDIT_SEQ.with(|n| n.set(n.get() + 1));
    PENDING.with(|p| *p.borrow_mut() = None);
    let s = store();
    js::set(&s, "definitionFile", &js::obj().into());
    js::set_str(&s, "definitionFilePath", "");
    js::set(&s, "definitionProblems", &Array::new().into());
    js::set_bool(&s, "commitOpen", false);
    js::set_str(&s, "commitResult", "");
    js::set(&s, "commitProblems", &Array::new().into());
    js::set_bool(&s, "discardConfirm", false);
}

fn open_commit(_this: JsValue, _args: Array) -> JsValue {
    let s = store();
    js::set_bool(&s, "commitOpen", true);
    js::set_bool(&s, "discardConfirm", false);
    js::set_str(&s, "commitResult", "");
    js::set(&s, "commitProblems", &Array::new().into());
    mjs::redraw();
    later!(0.0, || {
        if let Some(el) = js::query("#home .commit-msg") {
            js::call(&el, "focus", &[]);
        }
    });
    JsValue::UNDEFINED
}

fn close_commit(_this: JsValue, _args: Array) -> JsValue {
    js::set_bool(&store(), "commitOpen", false);
    mjs::redraw();
    JsValue::UNDEFINED
}

fn set_commit_message(_this: JsValue, args: Array) -> JsValue {
    js::set_str(&store(), "commitMessage", &js::arg_str(&args, 0));
    mjs::redraw();
    JsValue::UNDEFINED
}

fn set_commit_push(_this: JsValue, args: Array) -> JsValue {
    js::set_bool(&store(), "commitPush", js::arg(&args, 0).is_truthy());
    mjs::redraw();
    JsValue::UNDEFINED
}

fn commit_definition(_this: JsValue, _args: Array) -> JsValue {
    let s = store();
    let message = js::get_str(&s, "commitMessage").trim().to_string();
    if message.is_empty() || js::get_bool(&s, "commitBusy") {
        return JsValue::UNDEFINED;
    }
    let Some(payload) = body() else { return JsValue::UNDEFINED };
    js::set_str(&payload, "message", &message);
    js::set_bool(&payload, "push", js::get_bool(&s, "commitPush"));
    js::set_bool(&s, "commitBusy", true);
    js::set_str(&s, "commitResult", "");
    js::set(&s, "commitProblems", &Array::new().into());
    mjs::redraw();
    flush(Some(Box::new(move || {
        api::factory_post("factory-commit", &payload, |v| {
            let s = store();
            js::set_bool(&s, "commitBusy", false);
            match error_of(&v) {
                Some(msg) => {
                    js::set_str(&s, "commitResult", &format!("Not committed: {msg}"));
                    js::set(&s, "commitProblems", &problems_of(&v).into());
                }
                None if js::get(&v, "committed").as_bool() == Some(false) => {
                    js::set_str(&s, "commitResult", "Nothing to commit.");
                    js::set_bool(&s, "commitOpen", false);
                }
                None => {
                    let files = list(&js::get(&v, "files")).length();
                    let pushed = if js::get_bool(&v, "pushed") { ", pushed" } else { "" };
                    js::set_str(
                        &s,
                        "commitResult",
                        &format!(
                            "Committed {} ({files} file{}{pushed})",
                            short(&js::get_str(&v, "sha")),
                            if files == 1 { "" } else { "s" }
                        ),
                    );
                    js::set_str(&s, "commitMessage", "");
                    js::set_bool(&s, "commitOpen", false);
                }
            }
            load_files(JsValue::UNDEFINED, Array::new());
            mjs::redraw();
        });
    })));
    JsValue::UNDEFINED
}

fn discard_definition(_this: JsValue, _args: Array) -> JsValue {
    let s = store();
    if !js::get_bool(&s, "discardConfirm") {
        js::set_bool(&s, "discardConfirm", true);
        mjs::redraw();
        return JsValue::UNDEFINED;
    }
    let Some(payload) = body() else { return JsValue::UNDEFINED };
    EDIT_SEQ.with(|n| n.set(n.get() + 1));
    PENDING.with(|p| *p.borrow_mut() = None);
    js::set_bool(&s, "discardConfirm", false);
    api::factory_post("factory-discard", &payload, |v| {
        let s = store();
        match error_of(&v) {
            Some(msg) => js::set_str(&s, "commitResult", &format!("Not discarded: {msg}")),
            None => {
                js::set_str(&s, "commitResult", "Discarded uncommitted edits.");
                js::set_bool(&s, "commitOpen", false);
                js::set(&s, "commitProblems", &Array::new().into());
                js::set(&s, "definitionProblems", &Array::new().into());
                let path = js::get_str(&s, "definitionFilePath");
                if path.is_empty() {
                    load_files(JsValue::UNDEFINED, Array::new());
                } else {
                    open_path(path);
                }
            }
        }
        mjs::redraw();
    });
    JsValue::UNDEFINED
}

fn cancel_discard(_this: JsValue, _args: Array) -> JsValue {
    js::set_bool(&store(), "discardConfirm", false);
    mjs::redraw();
    JsValue::UNDEFINED
}

pub fn load_automations(_this: JsValue, _args: Array) -> JsValue {
    let Some(q) = query() else { return JsValue::UNDEFINED };
    api::factory_get("automations", &q, |v| {
        if error_of(&v).is_none() {
            js::set(&store(), "automations", &js::get(&v, "automations"));
            try_pending();
        }
    });
    JsValue::UNDEFINED
}

fn param_rows(params: &JsValue) -> JsValue {
    let out = Array::new();
    if params.is_object() {
        for entry in js_sys::Object::entries(&js_sys::Object::from(params.clone())).iter() {
            let pair = Array::from(&entry);
            let o = js::obj();
            js::set_str(&o, "key", &next_key("param-"));
            js::set_str(&o, "name", &pair.get(0).as_string().unwrap_or_default());
            js::set_str(&o, "value", &pair.get(1).as_string().unwrap_or_default());
            out.push(&o.into());
        }
    }
    out.into()
}

fn draft_from(row: &JsValue) -> JsValue {
    let d = js::obj();
    for key in ["name", "displayName", "prompt", "stage", "worker", "cron", "webhook"] {
        js::set_str(&d, key, &js::get_str(row, key));
    }
    js::set_str(&d, "id", &js::get_str(row, "name"));
    js::set_bool(&d, "enabled", js::flag(row, "enabled", true));
    js::set_str(&d, "target", if js::get_str(row, "stage").is_empty() { "worker" } else { "stage" });
    js::set_str(&d, "origCron", &js::get_str(row, "cron"));
    js::set_str(&d, "origWebhook", &js::get_str(row, "webhook"));
    let triggers = js::get(row, "triggers");
    js::set(&d, "triggers", &if js::is_missing(&triggers) { Array::new().into() } else { triggers });
    let labels = js::get(row, "triggerLabels");
    js::set(&d, "triggerLabels", &if js::is_missing(&labels) { Array::new().into() } else { labels });
    js::set(&d, "params", &param_rows(&js::get(row, "params")));
    d.into()
}

fn open_automation(draft: JsValue) {
    let s = store();
    js::set(&s, "automationDraft", &draft);
    js::set_bool(&s, "automationConfirmDelete", false);
    js::set_str(&s, "automationError", "");
    js::set_str(&s, "automationEvent", "");
    js::set_bool(&s, "webhookFormOpen", false);
    js::set_bool(&s, "automationFormOpen", true);
    let id = js::get_str(&js::get(&s, "automationDraft"), "id");
    push_route("automations", if id.is_empty() { "new" } else { &id });
    mjs::redraw();
}

fn new_automation(_this: JsValue, _args: Array) -> JsValue {
    let blank = js::obj();
    js::set_bool(&blank, "enabled", true);
    open_automation(draft_from(&blank));
    JsValue::UNDEFINED
}

fn edit_automation(_this: JsValue, args: Array) -> JsValue {
    let id = js::arg_str(&args, 0);
    let rows = list(&js::get(&store(), "automations"));
    if let Some(row) = rows.iter().find(|r| js::get_str(r, "name") == id || js::get_str(r, "id") == id) {
        open_automation(draft_from(&row));
    }
    JsValue::UNDEFINED
}

fn schedule_trigger(name: &str, cron: &str) -> JsValue {
    let schedule = js::obj();
    js::set_str(&schedule, "name", name);
    js::set_str(&schedule, "cron", cron);
    let t = js::obj();
    js::set_str(&t, "provider", "schedule");
    js::set_str(&t, "event", "cron_fired");
    js::set(&t, "schedule", &schedule.into());
    t.into()
}

fn webhook_trigger(webhook: &str) -> JsValue {
    let filter = js::obj();
    js::set(&filter, "webhook_ids", &js::array_of(&[webhook]).into());
    let t = js::obj();
    js::set_str(&t, "provider", "webhook");
    js::set_str(&t, "event", "received");
    js::set(&t, "filter", &filter.into());
    t.into()
}

fn triggers_for(d: &JsValue, name: &str) -> Option<JsValue> {
    let cron = js::get_str(d, "cron").trim().to_string();
    let webhook = js::get_str(d, "webhook").trim().to_string();
    let cron_changed = cron != js::get_str(d, "origCron");
    let webhook_changed = webhook != js::get_str(d, "origWebhook");
    let out = Array::new();
    for t in list(&js::get(d, "triggers")).iter() {
        let provider = js::get_str(&t, "provider");
        if (provider == "schedule" && cron_changed) || (provider == "webhook" && webhook_changed) {
            continue;
        }
        out.push(&t);
    }
    if cron_changed && !cron.is_empty() {
        out.push(&schedule_trigger(name, &cron));
    }
    if webhook_changed && !webhook.is_empty() {
        out.push(&webhook_trigger(&webhook));
    }
    if out.length() == 0 { None } else { Some(out.into()) }
}

fn save_automation(_this: JsValue, _args: Array) -> JsValue {
    let s = store();
    let d = js::get(&s, "automationDraft");
    let Some(payload) = body() else { return JsValue::UNDEFINED };
    let name = js::get_str(&d, "name").trim().to_string();
    if name.is_empty() {
        js::set_str(&s, "automationError", "An automation needs a name.");
        mjs::redraw();
        return JsValue::UNDEFINED;
    }
    js::set_str(&payload, "id", &js::get_str(&d, "id"));
    js::set_str(&payload, "name", &name);
    js::set_str(&payload, "displayName", &js::get_str(&d, "displayName"));
    js::set_bool(&payload, "enabled", js::flag(&d, "enabled", true));
    js::set_str(&payload, "prompt", &js::get_str(&d, "prompt"));
    if js::get_str(&d, "target") == "stage" {
        js::set_str(&payload, "stage", &js::get_str(&d, "stage"));
    } else {
        js::set_str(&payload, "worker", &js::get_str(&d, "worker"));
    }
    js::set_str(&payload, "cron", js::get_str(&d, "cron").trim());
    js::set_str(&payload, "webhook", js::get_str(&d, "webhook").trim());
    if let Some(t) = triggers_for(&d, &name) {
        js::set(&payload, "triggers", &t);
    }
    let params = js::obj();
    for p in list(&js::get(&d, "params")).iter() {
        let key = js::get_str(&p, "name").trim().to_string();
        if !key.is_empty() {
            js::set_str(&params, &key, &js::get_str(&p, "value"));
        }
    }
    js::set(&payload, "params", &params.into());
    js::set_bool(&s, "automationBusy", true);
    js::set_str(&s, "automationError", "");
    mjs::redraw();
    api::factory_post("automation-save", &payload, |v| {
        let s = store();
        js::set_bool(&s, "automationBusy", false);
        match error_of(&v) {
            Some(msg) => js::set_str(&s, "automationError", &msg),
            None => {
                crate::components::form_toolbar::saved_flash("automationDraft");
                let d = js::get(&s, "automationDraft");
                let id = js::get_str(&v, "id");
                js::set_str(&d, "id", &id);
                push_route("automations", &id);
                js::set_str(&d, "name", &id);
                js::set_str(&d, "origCron", js::get_str(&d, "cron").trim());
                js::set_str(&d, "origWebhook", js::get_str(&d, "webhook").trim());
                load_automations(JsValue::UNDEFINED, Array::new());
                load_files(JsValue::UNDEFINED, Array::new());
                load_webhooks(JsValue::UNDEFINED, Array::new());
                later!(250.0, refresh_draft_triggers);
            }
        }
        mjs::redraw();
    });
    JsValue::UNDEFINED
}

fn refresh_draft_triggers() {
    let Some(q) = query() else { return };
    api::factory_get("automations", &q, |v| {
        let s = store();
        js::set(&s, "automations", &js::get(&v, "automations"));
        let d = js::get(&s, "automationDraft");
        let id = js::get_str(&d, "id");
        if let Some(row) = list(&js::get(&v, "automations")).iter().find(|r| js::get_str(r, "name") == id) {
            js::set(&d, "triggers", &js::get(&row, "triggers"));
            js::set(&d, "triggerLabels", &js::get(&row, "triggerLabels"));
        }
        mjs::redraw();
    });
}

fn delete_automation(_this: JsValue, _args: Array) -> JsValue {
    let s = store();
    if !js::get_bool(&s, "automationConfirmDelete") {
        js::set_bool(&s, "automationConfirmDelete", true);
        mjs::redraw();
        return JsValue::UNDEFINED;
    }
    let id = js::get_str(&js::get(&s, "automationDraft"), "id");
    let Some(payload) = body() else { return JsValue::UNDEFINED };
    if id.is_empty() {
        return JsValue::UNDEFINED;
    }
    js::set_str(&payload, "name", &id);
    api::factory_post("automation-delete", &payload, |v| {
        let s = store();
        js::set_bool(&s, "automationConfirmDelete", false);
        match error_of(&v) {
            Some(msg) => js::set_str(&s, "automationError", &msg),
            None => {
                js::set_bool(&s, "automationFormOpen", false);
                push_route("automations", "");
                load_automations(JsValue::UNDEFINED, Array::new());
                load_files(JsValue::UNDEFINED, Array::new());
                load_webhooks(JsValue::UNDEFINED, Array::new());
            }
        }
        mjs::redraw();
    });
    JsValue::UNDEFINED
}

fn toggle_automation(_this: JsValue, args: Array) -> JsValue {
    let name = js::arg_str(&args, 0);
    let enabled = js::arg_str(&args, 1) == "true";
    let Some(payload) = body() else { return JsValue::UNDEFINED };
    js::set_str(&payload, "name", &name);
    js::set_bool(&payload, "enabled", enabled);
    api::factory_post("automation-toggle", &payload, |v| {
        if let Some(msg) = error_of(&v) {
            js::set_str(&store(), "automationRunStatus", &msg);
        }
        load_automations(JsValue::UNDEFINED, Array::new());
        load_files(JsValue::UNDEFINED, Array::new());
    });
    JsValue::UNDEFINED
}

fn toggle_draft_enabled(_this: JsValue, _args: Array) -> JsValue {
    let d = js::get(&store(), "automationDraft");
    js::set_bool(&d, "enabled", !js::flag(&d, "enabled", true));
    mjs::redraw();
    JsValue::UNDEFINED
}

fn fire_automation(name: String, event: Option<JsValue>) {
    let Some(payload) = body() else { return };
    js::set_str(&payload, "name", &name);
    if let Some(e) = event {
        js::set(&payload, "event", &e);
    }
    let s = store();
    js::set_bool(&s, "automationBusy", true);
    js::set_str(&s, "automationRunStatus", &format!("Starting {name}…"));
    js::set_str(&s, "automationRunId", "");
    mjs::redraw();
    api::factory_post("automation-simulate", &payload, move |v| {
        let s = store();
        js::set_bool(&s, "automationBusy", false);
        match error_of(&v) {
            Some(msg) => js::set_str(&s, "automationRunStatus", &format!("{name}: {msg}")),
            None => {
                let run = js::get(&v, "run");
                let id = js::get(&run, "runId");
                let id = match id.as_f64() {
                    Some(n) => format!("{}", n as i64),
                    None => id.as_string().unwrap_or_default(),
                };
                if id.is_empty() {
                    let why = js::get_str(&run, "reason");
                    js::set_str(
                        &s,
                        "automationRunStatus",
                        &format!("{name} fired, no run started{}", if why.is_empty() { String::new() } else { format!(": {why}") }),
                    );
                } else {
                    js::set_str(&s, "automationRunStatus", &format!("{name} started run {id}"));
                    js::set_str(&s, "automationRunId", &id);
                }
                js::call(&s, "refresh", &[]);
                load_automations(JsValue::UNDEFINED, Array::new());
            }
        }
        mjs::redraw();
    });
}

fn run_automation(_this: JsValue, args: Array) -> JsValue {
    let name = js::arg_str(&args, 0);
    if !name.is_empty() {
        fire_automation(name, None);
    }
    JsValue::UNDEFINED
}

fn run_draft_automation(_this: JsValue, _args: Array) -> JsValue {
    let s = store();
    let name = js::get_str(&js::get(&s, "automationDraft"), "id");
    if name.is_empty() {
        js::set_str(&s, "automationRunStatus", "Save the automation first.");
        mjs::redraw();
        return JsValue::UNDEFINED;
    }
    let text = js::get_str(&s, "automationEvent").trim().to_string();
    let event = if text.is_empty() {
        None
    } else {
        match js_sys::JSON::parse(&text) {
            Ok(v) => Some(v),
            Err(_) => {
                js::set_str(&s, "automationRunStatus", "The event payload is not valid JSON.");
                mjs::redraw();
                return JsValue::UNDEFINED;
            }
        }
    };
    fire_automation(name, event);
    JsValue::UNDEFINED
}

fn cron_description_of(_this: JsValue, args: Array) -> JsValue {
    JsValue::from_str(&crate::cron::description_of(&js::arg_str(&args, 0)))
}

fn cron_next_of(_this: JsValue, args: Array) -> JsValue {
    JsValue::from_str(&crate::cron::next_line_of(&js::arg_str(&args, 0)))
}

fn item(id: &str, name: &str, hint: &str, icon: &str) -> JsValue {
    let o = js::obj();
    js::set_str(&o, "id", id);
    js::set_str(&o, "name", name);
    js::set_str(&o, "hint", hint);
    js::set_str(&o, "icon", icon);
    o.into()
}

fn stage_items(_this: JsValue, _args: Array) -> JsValue {
    let out = Array::new();
    let nodes = js::get(&js::get(&store(), "blueprint"), "nodes");
    for node in list(&nodes).iter() {
        if js::get_bool(&node, "reserved") || js::get_bool(&node, "scope") {
            continue;
        }
        let id = js::get_str(&node, "id");
        if !id.is_empty() {
            out.push(&item(&id, &js::get_str(&node, "title"), &js::get_str(&node, "path"), "tree-structure"));
        }
    }
    out.into()
}

fn worker_items(_this: JsValue, _args: Array) -> JsValue {
    let out = Array::new();
    for w in list(&js::get(&store(), "workerDefs")).iter() {
        let name = js::get_str(&w, "name");
        let icon = js::get_str(&w, "icon");
        out.push(&item(&name, &name, &js::get_str(&w, "description"), if icon.is_empty() { "robot" } else { &icon }));
    }
    out.into()
}

fn webhook_items(_this: JsValue, _args: Array) -> JsValue {
    let out = Array::new();
    for w in list(&js::get(&store(), "webhooks")).iter() {
        let name = js::get_str(&w, "name");
        out.push(&item(&name, &name, &js::get_str(&w, "authMode"), "webhooks-logo"));
    }
    out.into()
}

fn pick_automation_field(_this: JsValue, args: Array) -> JsValue {
    let field = js::arg_str(&args, 0);
    let d = js::get(&store(), "automationDraft");
    js::set_str(&d, &field, &js::arg_str(&args, 1));
    js::call(&mjs::store_ref("dropdown"), "closeIf", &[JsValue::from_str(&format!("automation-{field}"))]);
    mjs::redraw();
    JsValue::UNDEFINED
}

fn add_automation_param(_this: JsValue, _args: Array) -> JsValue {
    let d = js::get(&store(), "automationDraft");
    let rows = list(&js::get(&d, "params"));
    let o = js::obj();
    js::set_str(&o, "key", &next_key("param-"));
    js::set_str(&o, "name", "");
    js::set_str(&o, "value", "");
    rows.push(&o.into());
    js::set(&d, "params", &rows.into());
    mjs::redraw();
    JsValue::UNDEFINED
}

fn remove_automation_param(_this: JsValue, args: Array) -> JsValue {
    let key = js::arg_str(&args, 0);
    let d = js::get(&store(), "automationDraft");
    let next = Array::new();
    for p in list(&js::get(&d, "params")).iter() {
        if js::get_str(&p, "key") != key {
            next.push(&p);
        }
    }
    js::set(&d, "params", &next.into());
    mjs::redraw();
    JsValue::UNDEFINED
}

pub fn load_webhooks(_this: JsValue, _args: Array) -> JsValue {
    let Some(q) = query() else { return JsValue::UNDEFINED };
    api::factory_get("webhooks", &q, |v| {
        if error_of(&v).is_none() {
            js::set(&store(), "webhooks", &js::get(&v, "webhooks"));
            try_pending();
        }
    });
    JsValue::UNDEFINED
}

#[allow(dead_code)]
pub fn close_forms() {
    let s = store();
    for key in ["automationFormOpen", "automationConfirmDelete", "webhookFormOpen", "workerFormOpen", "workerConfirmDelete"] {
        js::set_bool(&s, key, false);
    }
    js::set_str(&s, "webhookConfirmDelete", "");
    js::set(&s, "webhookSecret", &js::obj().into());
}

fn blank_webhook() -> JsValue {
    let d = js::obj();
    for key in ["original", "name", "path", "url", "signatureScheme", "deliveryIdHeader"] {
        js::set_str(&d, key, "");
    }
    js::set_str(&d, "authMode", "token");
    js::set_bool(&d, "enabled", true);
    d.into()
}

fn open_webhook(draft: JsValue) {
    let s = store();
    js::set(&s, "webhookDraft", &draft);
    js::set_str(&s, "webhookError", "");
    js::set_str(&s, "webhookConfirmDelete", "");
    js::set(&s, "webhookDeliveries", &Array::new().into());
    js::set_bool(&s, "automationFormOpen", false);
    js::set_bool(&s, "webhookFormOpen", true);
    let original = js::get_str(&js::get(&s, "webhookDraft"), "original");
    push_route("webhooks", if original.is_empty() { "new" } else { &original });
    mjs::redraw();
}

fn new_webhook(_this: JsValue, _args: Array) -> JsValue {
    js::set(&store(), "webhookSecret", &js::obj().into());
    open_webhook(blank_webhook());
    JsValue::UNDEFINED
}

fn open_webhook_row(row: &JsValue) {
    let name = js::get_str(row, "name");
    let d = blank_webhook();
    for key in ["name", "path", "url", "authMode", "signatureScheme", "deliveryIdHeader"] {
        js::set_str(&d, key, &js::get_str(row, key));
    }
    js::set_str(&d, "original", &name);
    js::set_bool(&d, "enabled", js::flag(row, "enabled", true));
    js::set(&store(), "webhookSecret", &js::obj().into());
    open_webhook(d);
    load_deliveries(&name);
}

fn edit_webhook(_this: JsValue, args: Array) -> JsValue {
    let name = js::arg_str(&args, 0);
    if let Some(row) = list(&js::get(&store(), "webhooks")).iter().find(|w| js::get_str(w, "name") == name) {
        open_webhook_row(&row);
    }
    JsValue::UNDEFINED
}

fn flip_webhook_enabled(_this: JsValue, _args: Array) -> JsValue {
    let d = js::get(&store(), "webhookDraft");
    js::set_bool(&d, "enabled", !js::flag(&d, "enabled", true));
    mjs::redraw();
    JsValue::UNDEFINED
}

fn webhook_automations(_this: JsValue, _args: Array) -> JsValue {
    let s = store();
    let name = js::get_str(&js::get(&s, "webhookDraft"), "original");
    let out = Array::new();
    for a in list(&js::get(&s, "automations")).iter() {
        let hooks = list(&js::get(&a, "webhooks"));
        if js::get_str(&a, "webhook") == name || hooks.iter().any(|h| h.as_string().as_deref() == Some(name.as_str())) {
            out.push(&a);
        }
    }
    out.into()
}

fn new_automation_for_webhook(_this: JsValue, args: Array) -> JsValue {
    let blank = js::obj();
    js::set_bool(&blank, "enabled", true);
    js::set_str(&blank, "webhook", &js::arg_str(&args, 0));
    let draft = draft_from(&blank);
    js::set_str(&draft, "origWebhook", "");
    js::set(&store(), "webhookSecret", &js::obj().into());
    open_automation(draft);
    JsValue::UNDEFINED
}

fn load_deliveries(name: &str) {
    let Some(q) = query() else { return };
    let q = format!("{q}&name={}", enc(name));
    api::factory_get("webhook-deliveries", &q, |v| {
        js::set(&store(), "webhookDeliveries", &list(&js::get(&v, "deliveries")).into());
        mjs::redraw();
    });
}

fn set_webhook_mode(_this: JsValue, args: Array) -> JsValue {
    js::set_str(&js::get(&store(), "webhookDraft"), "authMode", &js::arg_str(&args, 0));
    mjs::redraw();
    JsValue::UNDEFINED
}

fn save_webhook(_this: JsValue, _args: Array) -> JsValue {
    let s = store();
    let d = js::get(&s, "webhookDraft");
    let original = js::get_str(&d, "original");
    let name = if original.is_empty() { js::get_str(&d, "name").trim().to_string() } else { original.clone() };
    let Some(payload) = body() else { return JsValue::UNDEFINED };
    if name.is_empty() {
        js::set_str(&s, "webhookError", "A webhook needs a name.");
        mjs::redraw();
        return JsValue::UNDEFINED;
    }
    js::set_str(&payload, "name", &name);
    for key in ["authMode", "signatureScheme", "deliveryIdHeader"] {
        js::set_str(&payload, key, js::get_str(&d, key).trim());
    }
    js::set_bool(&payload, "enabled", js::flag(&d, "enabled", true));
    let creating = original.is_empty();
    let action = if creating { "webhook-add" } else { "webhook-save" };
    api::factory_post(action, &payload, move |v| {
        let s = store();
        match error_of(&v) {
            Some(msg) => js::set_str(&s, "webhookError", &msg),
            None => {
                js::set_str(&s, "webhookError", "");
                if creating {
                    let hook = js::get(&v, "webhook");
                    let shown = js::obj();
                    js::set_str(&shown, "name", &js::get_str(&hook, "name"));
                    js::set_str(&shown, "url", &js::get_str(&hook, "url"));
                    js::set_str(&shown, "secretName", &js::get_str(&hook, "secretName"));
                    js::set_str(&shown, "secret", &js::get_str(&v, "secret"));
                    js::set(&s, "webhookSecret", &shown.into());
                    let d = js::get(&s, "webhookDraft");
                    js::set_str(&d, "original", &js::get_str(&hook, "name"));
                    js::set_str(&d, "path", &js::get_str(&hook, "path"));
                    js::set_str(&d, "url", &js::get_str(&hook, "url"));
                    push_route("webhooks", &js::get_str(&hook, "name"));
                }
                crate::components::form_toolbar::saved_flash("webhookDraft");
                load_webhooks(JsValue::UNDEFINED, Array::new());
                load_files(JsValue::UNDEFINED, Array::new());
            }
        }
        mjs::redraw();
    });
    JsValue::UNDEFINED
}

fn copy_secret(_this: JsValue, _args: Array) -> JsValue {
    let secret = js::get_str(&js::get(&store(), "webhookSecret"), "secret");
    let clip = js::get(&js::get(&js::global(), "navigator"), "clipboard");
    if !js::is_missing(&clip) {
        js::call(&clip, "writeText", &[JsValue::from_str(&secret)]);
        js::set_bool(&js::get(&store(), "webhookSecret"), "copied", true);
        mjs::redraw();
    }
    JsValue::UNDEFINED
}

fn dismiss_secret(_this: JsValue, _args: Array) -> JsValue {
    js::set(&store(), "webhookSecret", &js::obj().into());
    mjs::redraw();
    JsValue::UNDEFINED
}

fn toggle_webhook(_this: JsValue, args: Array) -> JsValue {
    let name = js::arg_str(&args, 0);
    let Some(payload) = body() else { return JsValue::UNDEFINED };
    js::set_str(&payload, "name", &name);
    js::set_bool(&payload, "enabled", js::arg_str(&args, 1) == "true");
    api::factory_post("webhook-enable", &payload, |v| {
        if let Some(msg) = error_of(&v) {
            js::set_str(&store(), "webhookError", &msg);
        }
        load_webhooks(JsValue::UNDEFINED, Array::new());
        load_files(JsValue::UNDEFINED, Array::new());
    });
    JsValue::UNDEFINED
}

fn delete_webhook(_this: JsValue, args: Array) -> JsValue {
    let name = js::arg_str(&args, 0);
    let s = store();
    if js::get_str(&s, "webhookConfirmDelete") != name {
        js::set_str(&s, "webhookConfirmDelete", &name);
        mjs::redraw();
        return JsValue::UNDEFINED;
    }
    let Some(payload) = body() else { return JsValue::UNDEFINED };
    js::set_str(&payload, "name", &name);
    js::set_str(&s, "webhookConfirmDelete", "");
    let name_after = name.clone();
    api::factory_post("webhook-delete", &payload, move |v| {
        let s = store();
        if let Some(msg) = error_of(&v) {
            js::set_str(&s, "webhookError", &msg);
        }
        if js::get_bool(&s, "webhookFormOpen") && js::get_str(&js::get(&s, "webhookDraft"), "original") == name_after {
            js::set_bool(&s, "webhookFormOpen", false);
            push_route("webhooks", "");
        }
        load_webhooks(JsValue::UNDEFINED, Array::new());
        load_files(JsValue::UNDEFINED, Array::new());
        mjs::redraw();
    });
    JsValue::UNDEFINED
}

pub fn load_workers(_this: JsValue, _args: Array) -> JsValue {
    let Some(q) = query() else { return JsValue::UNDEFINED };
    api::factory_get("workers", &q, |v| {
        if error_of(&v).is_none() {
            js::set(&store(), "workerDefs", &js::get(&v, "workers"));
            try_pending();
        }
    });
    JsValue::UNDEFINED
}

fn worker_draft(row: &JsValue) -> JsValue {
    let d = js::obj();
    for key in ["name", "description", "runner", "icon", "accentColor", "prompt", "path"] {
        js::set_str(&d, key, &js::get_str(row, key));
    }
    js::set_str(&d, "original", &js::get_str(row, "name"));
    let inherited = js::get_bool(row, "modelInherited");
    js::set_str(&d, "model", &if inherited { String::new() } else { js::get_str(row, "model") });
    js::set_str(&d, "inheritedModel", &if inherited { js::get_str(row, "model") } else { String::new() });
    d.into()
}

fn open_worker(draft: JsValue) {
    let s = store();
    js::set(&s, "workerDraft", &draft);
    js::set_bool(&s, "workerConfirmDelete", false);
    js::set_str(&s, "workerError", "");
    js::set_bool(&s, "workerFormOpen", true);
    let original = js::get_str(&js::get(&s, "workerDraft"), "original");
    push_route("workers", if original.is_empty() { "new" } else { &original });
    mjs::redraw();
}

fn new_worker(_this: JsValue, _args: Array) -> JsValue {
    open_worker(worker_draft(&js::obj().into()));
    JsValue::UNDEFINED
}

fn edit_worker(_this: JsValue, args: Array) -> JsValue {
    let name = js::arg_str(&args, 0);
    let s = store();
    if let Some(row) = list(&js::get(&s, "workerDefs")).iter().find(|w| js::get_str(w, "name") == name) {
        open_worker(worker_draft(&row));
    }
    JsValue::UNDEFINED
}

fn save_worker(_this: JsValue, _args: Array) -> JsValue {
    let s = store();
    let d = js::get(&s, "workerDraft");
    let Some(payload) = body() else { return JsValue::UNDEFINED };
    let name = js::get_str(&d, "name").trim().to_string();
    if name.is_empty() {
        js::set_str(&s, "workerError", "A worker needs a name.");
        mjs::redraw();
        return JsValue::UNDEFINED;
    }
    js::set_str(&payload, "name", &name);
    for key in ["description", "model", "runner", "icon", "accentColor", "prompt"] {
        js::set_str(&payload, key, &js::get_str(&d, key));
    }
    js::set_str(&s, "workerError", "");
    api::factory_post("worker-save", &payload, |v| {
        let s = store();
        match error_of(&v) {
            Some(msg) => js::set_str(&s, "workerError", &msg),
            None => {
                crate::components::form_toolbar::saved_flash("workerDraft");
                let d = js::get(&s, "workerDraft");
                js::set_str(&d, "original", &js::get_str(&v, "name"));
                js::set_str(&d, "name", &js::get_str(&v, "name"));
                js::set_str(&d, "path", &js::get_str(&v, "path"));
                push_route("workers", &js::get_str(&v, "name"));
                load_workers(JsValue::UNDEFINED, Array::new());
                load_files(JsValue::UNDEFINED, Array::new());
            }
        }
        mjs::redraw();
    });
    JsValue::UNDEFINED
}

fn delete_worker(_this: JsValue, _args: Array) -> JsValue {
    let s = store();
    if !js::get_bool(&s, "workerConfirmDelete") {
        js::set_bool(&s, "workerConfirmDelete", true);
        mjs::redraw();
        return JsValue::UNDEFINED;
    }
    let name = js::get_str(&js::get(&s, "workerDraft"), "original");
    let Some(payload) = body() else { return JsValue::UNDEFINED };
    if name.is_empty() {
        return JsValue::UNDEFINED;
    }
    js::set_str(&payload, "name", &name);
    api::factory_post("worker-delete", &payload, |v| {
        let s = store();
        js::set_bool(&s, "workerConfirmDelete", false);
        match error_of(&v) {
            Some(msg) => js::set_str(&s, "workerError", &msg),
            None => {
                js::set_bool(&s, "workerFormOpen", false);
                push_route("workers", "");
                load_workers(JsValue::UNDEFINED, Array::new());
                load_files(JsValue::UNDEFINED, Array::new());
            }
        }
        mjs::redraw();
    });
    JsValue::UNDEFINED
}

fn toggle_run_prompt(_this: JsValue, _args: Array) -> JsValue {
    let s = store();
    let open = !js::get_bool(&s, "runPromptOpen");
    js::set_bool(&s, "runPromptOpen", open);
    js::set_str(&s, "runError", "");
    mjs::redraw();
    if open {
        later!(0.0, || {
            if let Some(el) = js::query("#home .runs-page-prompt input") {
                js::call(&el, "focus", &[]);
            }
        });
    }
    JsValue::UNDEFINED
}

fn set_run_prompt(_this: JsValue, args: Array) -> JsValue {
    js::set_str(&store(), "runPrompt", &js::arg_str(&args, 0));
    mjs::redraw();
    JsValue::UNDEFINED
}

fn clone_run_prompt(_this: JsValue, args: Array) -> JsValue {
    let s = store();
    js::set_str(&s, "runPrompt", &js::arg_str(&args, 0));
    js::set_bool(&s, "runPromptOpen", true);
    js::set_str(&s, "runError", "");
    mjs::redraw();
    later!(0.0, || {
        if let Some(el) = js::query("#home .runs-page-prompt input") {
            js::call(&el, "focus", &[]);
        }
    });
    JsValue::UNDEFINED
}

fn start_run(_this: JsValue, _args: Array) -> JsValue {
    let s = store();
    let prompt = js::get_str(&s, "runPrompt").trim().to_string();
    if prompt.is_empty() || js::get_bool(&s, "runBusy") {
        return JsValue::UNDEFINED;
    }
    let Some(payload) = body() else { return JsValue::UNDEFINED };
    let team = js::get_str(&s, "team");
    let slug = js::get_str(&s, "slug");
    js::set_str(&payload, "prompt", &prompt);
    js::set_bool(&s, "runBusy", true);
    js::set_str(&s, "runError", "");
    mjs::redraw();
    api::factory_post("cycle-start", &payload, move |v| {
        let s = store();
        js::set_bool(&s, "runBusy", false);
        let session = js::get_str(&v, "sessionId");
        match error_of(&v) {
            Some(msg) => js::set_str(&s, "runError", &msg),
            None if session.is_empty() => js::set_str(&s, "runError", "The run was created but its coordinator session could not be started."),
            None => {
                js::set_str(&s, "runPrompt", "");
                js::set_bool(&s, "runPromptOpen", false);
                let run_id = js::get_num(&v, "runId");
                let target = if run_id > 0.0 { format!("{}", run_id as i64) } else { session };
                js::call(&mjs::store_ref("scope"), "showRunBlueprint", &[JsValue::from_str(&target), JsValue::from_str(&team), JsValue::from_str(&slug)]);
            }
        }
        mjs::redraw();
    });
    JsValue::UNDEFINED
}

pub fn reload_defs() {
    reset_editor();
    load_automations(JsValue::UNDEFINED, Array::new());
    load_webhooks(JsValue::UNDEFINED, Array::new());
    load_workers(JsValue::UNDEFINED, Array::new());
    load_files(JsValue::UNDEFINED, Array::new());
    let pathname = js::get_str(&js::get(&js::global(), "location"), "pathname");
    let file = crate::permalink::query_param("file");
    if pathname.ends_with("/definition") && !file.is_empty() {
        open_from_route("definition", &file);
    }
}

pub fn extend(d: &mut Def) {
    d.val("definitionFiles", &Array::new().into())
        .val("definitionFilesGroups", &Array::new().into())
        .val("definitionProblems", &Array::new().into())
        .str("definitionFilePath", "")
        .num("definitionPending", 0.0)
        .str("definitionHead", "")
        .str("pathDraft", "")
        .str("pathError", "")
        .val("definitionFile", &js::obj().into())
        .bool("commitOpen", false)
        .str("commitMessage", "")
        .bool("commitPush", false)
        .bool("commitBusy", false)
        .str("commitResult", "")
        .val("commitProblems", &Array::new().into())
        .bool("discardConfirm", false)
        .val("automations", &Array::new().into())
        .val("automationDraft", &draft_from(&js::obj().into()))
        .bool("automationFormOpen", false)
        .bool("automationConfirmDelete", false)
        .bool("automationBusy", false)
        .str("automationError", "")
        .str("automationEvent", "")
        .str("automationRunStatus", "")
        .str("automationRunId", "")
        .val("webhooks", &Array::new().into())
        .val("webhookDraft", &blank_webhook())
        .bool("webhookFormOpen", false)
        .str("webhookError", "")
        .val("webhookSecret", &js::obj().into())
        .str("webhookConfirmDelete", "")
        .val("webhookDeliveries", &Array::new().into())
        .val("workerDefs", &Array::new().into())
        .val("workerDraft", &worker_draft(&js::obj().into()))
        .bool("workerFormOpen", false)
        .bool("workerConfirmDelete", false)
        .str("workerError", "")
        .bool("runPromptOpen", false)
        .str("runPrompt", "")
        .bool("runBusy", false)
        .str("runError", "")
        .method("loadFiles", load_files)
        .method("setPath", set_path)
        .method("openFile", open_file)
        .method("onEditorInput", on_editor_input)
        .method("lineNumbers", line_numbers)
        .method("openCommit", open_commit)
        .method("closeCommit", close_commit)
        .method("setCommitMessage", set_commit_message)
        .method("setCommitPush", set_commit_push)
        .method("commitDefinition", commit_definition)
        .method("discardDefinition", discard_definition)
        .method("cancelDiscard", cancel_discard)
        .method("loadAutomations", load_automations)
        .method("newAutomation", new_automation)
        .method("editAutomation", edit_automation)
        .method("saveAutomation", save_automation)
        .method("deleteAutomation", delete_automation)
        .method("toggleAutomation", toggle_automation)
        .method("toggleDraftEnabled", toggle_draft_enabled)
        .method("runAutomation", run_automation)
        .method("runDraftAutomation", run_draft_automation)
        .method("cronDescriptionOf", cron_description_of)
        .method("cronNextOf", cron_next_of)
        .method("automationStageItems", stage_items)
        .method("automationWorkerItems", worker_items)
        .method("automationWebhookItems", webhook_items)
        .method("pickAutomationField", pick_automation_field)
        .method("addAutomationParam", add_automation_param)
        .method("removeAutomationParam", remove_automation_param)
        .method("loadWebhooks", load_webhooks)
        .method("newWebhook", new_webhook)
        .method("setWebhookMode", set_webhook_mode)
        .method("editWebhook", edit_webhook)
        .method("saveWebhook", save_webhook)
        .method("flipWebhookEnabled", flip_webhook_enabled)
        .method("webhookAutomations", webhook_automations)
        .method("newAutomationForWebhook", new_automation_for_webhook)
        .method("copySecret", copy_secret)
        .method("dismissSecret", dismiss_secret)
        .method("toggleWebhook", toggle_webhook)
        .method("deleteWebhook", delete_webhook)
        .method("loadWorkers", load_workers)
        .method("newWorker", new_worker)
        .method("editWorker", edit_worker)
        .method("saveWorker", save_worker)
        .method("deleteWorker", delete_worker)
        .method("toggleRunPrompt", toggle_run_prompt)
        .method("setRunPrompt", set_run_prompt)
        .method("cloneRunPrompt", clone_run_prompt)
        .method("startRun", start_run);
}
