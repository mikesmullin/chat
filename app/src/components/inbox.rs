use wasm_bindgen::JsValue;

use rustex1_kit::mjs::Def;
use rustex1_kit::{js, mjs};

pub const STORE: &str = "inbox";
pub const EXPR: &str = "$store.inbox";

fn enc(v: &str) -> String {
    js_sys::encode_uri_component(v).as_string().unwrap_or_default()
}

fn queues_base() -> String {
    if mjs::has_store("scope") {
        let sc = mjs::store_ref("scope");
        let team = js::get_str(&sc, "team");
        let slug = js::get_str(&sc, "slug");
        if !team.is_empty() && !slug.is_empty() {
            return format!("/team/{}/activity/{}/queues", enc(&team), enc(&slug));
        }
    }
    "/queues".to_string()
}

fn set_queue_route(path: &str) {
    let current = js::get_str(&js::get(&js::global(), "location"), "pathname");
    if current != path {
        mjs::router_set(path);
    }
}

fn leave_queue_edit() {
    let path = js::get_str(&js::get(&js::global(), "location"), "pathname");
    let parts: Vec<&str> = path.trim_matches('/').split('/').collect();
    let tail: &[&str] = if parts.len() >= 4 && parts[0] == "team" && parts[2] == "activity" {
        &parts[4..]
    } else {
        &parts[..]
    };
    if tail.len() > 1 && matches!(tail[0], "queues" | "inbox" | "inboxes") {
        let base = queues_base();
        set_queue_route(&base);
    }
}

fn route_parts() -> Vec<String> {
    let path = js::get_str(&js::get(&js::global(), "location"), "pathname");
    let raw: Vec<String> = path
        .split('?')
        .next()
        .unwrap_or_default()
        .split('/')
        .filter(|p| !p.is_empty())
        .map(|p| js_sys::decode_uri_component(p).ok().and_then(|v| v.as_string()).unwrap_or_else(|| p.to_string()))
        .collect();
    if raw.len() >= 4 && raw[0] == "team" && raw[2] == "activity" {
        raw[4..].to_vec()
    } else {
        raw
    }
}

pub fn open_from_route(_this: JsValue, _args: js_sys::Array) -> JsValue {
    let parts = route_parts();
    let s = mjs::store_ref(STORE);
    match parts.as_slice() {
        [section, id] if matches!(section.as_str(), "queues" | "inbox" | "inboxes") && id != "new" => {
            if js::get_str(&s, "selectedFolder") != *id || !js::get_bool(&s, "folderOpen") {
                js::set_str(&s, "selectedFolder", id);
                js::set_bool(&s, "folderOpen", true);
                js::set_bool(&s, "folderFormOpen", false);
                js::set_bool(&s, "itemFormOpen", false);
                js::set_str(&s, "itemEditing", "");
                mjs::redraw();
            }
        }
        _ => {}
    }
    JsValue::UNDEFINED
}

pub fn load_folders(_this: JsValue, _args: js_sys::Array) -> JsValue {
    JsValue::UNDEFINED
}

pub fn load_items(_this: JsValue, _args: js_sys::Array) -> JsValue {
    JsValue::UNDEFINED
}

pub fn close(_this: JsValue, _args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    js::set_str(&s, "selectedFolder", "");
    js::set_bool(&s, "folderOpen", false);
    js::set_bool(&s, "folderFormOpen", false);
    js::set_bool(&s, "itemFormOpen", false);
    js::set_str(&s, "itemEditing", "");
    leave_queue_edit();
    mjs::redraw();
    JsValue::UNDEFINED
}

pub fn apply_topic(_v: JsValue) {}

pub fn register() {
    let mut d = Def::new().named("store inbox");
    d.str("selectedFolder", "")
        .bool("folderOpen", false)
        .bool("folderFormOpen", false)
        .bool("itemFormOpen", false)
        .str("itemEditing", "")
        .method("loadFolders", load_folders)
        .method("loadItems", load_items)
        .method("openFromRoute", open_from_route)
        .method("close", close);
    mjs::store(STORE, &d.finish());
}
