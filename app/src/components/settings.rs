use wasm_bindgen::JsValue;

use rustex1_kit::mjs::Def;
use rustex1_kit::{js, mjs};

pub const STORE: &str = "settings";

fn load(_this: JsValue, _args: js_sys::Array) -> JsValue {
    rustex1_kit::api::get("/api/settings", None, |v| {
        let s = mjs::store_ref(STORE);
        let values = js::get(&v, "settings");
        js::set(&s, "values", &values);
        js::set(&s, "draft", &shallow_copy(&values));
    });
    JsValue::UNDEFINED
}

fn shallow_copy(v: &JsValue) -> JsValue {
    let out = js::obj();
    let keys = js_sys::Object::keys(&js_sys::Object::from(v.clone()));
    for k in keys.iter() {
        let key = k.as_string().unwrap_or_default();
        js::set_str(&out, &key, &js::get_str(v, &key));
    }
    out.into()
}

fn open_panel(_this: JsValue, _args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    crate::components::aside_panels::close();
    js::set_bool(&s, "open", true);
    js::set_str(&s, "saved", "");
    js::set_str(&mjs::store_ref("home"), "primary", "settings");
    load(JsValue::UNDEFINED, js_sys::Array::new());
    mjs::redraw();
    JsValue::UNDEFINED
}

fn open_page(_this: JsValue, _args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref("scope");
    let team = js::get_str(&s, "team");
    let slug = js::get_str(&s, "slug");
    let enc = |v: &str| js_sys::encode_uri_component(v).as_string().unwrap_or_default();
    let path = if team.is_empty() || slug.is_empty() {
        "/settings".to_string()
    } else {
        format!("/team/{}/activity/{}/settings", enc(&team), enc(&slug))
    };
    mjs::router_set(&path);
    crate::components::scope::apply_uri(&path, true);
    mjs::redraw();
    JsValue::UNDEFINED
}

/// Gear button: open Settings in the right sidebar, or close the right sidebar
/// if Settings is already showing there.
fn toggle_panel(_this: JsValue, _args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    let home = mjs::store_ref("home");
    if js::get_bool(&s, "open") && js::get_bool(&home, "asideOpen") {
        js::set_bool(&s, "open", false);
        js::set_bool(&home, "asideOpen", false);
        let storage = js::get(&js::global(), "localStorage");
        js::call(
            &storage,
            "setItem",
            &[JsValue::from_str("chat.home.asideOpen"), JsValue::from_str("false")],
        );
        mjs::redraw();
        return JsValue::UNDEFINED;
    }
    open_panel(_this, _args)
}

fn close(_this: JsValue, _args: js_sys::Array) -> JsValue {
    js::set_bool(&mjs::store_ref(STORE), "open", false);
    mjs::redraw();
    JsValue::UNDEFINED
}

fn save(_this: JsValue, _args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    let draft = js::get(&s, "draft");
    js::set_bool(&s, "saving", true);
    mjs::redraw();
    rustex1_kit::api::post_json("/api/settings", &draft, |v| {
        let s = mjs::store_ref(STORE);
        js::set_bool(&s, "saving", false);
        let values = js::get(&v, "settings");
        js::set(&s, "values", &values);
        js::set(&s, "draft", &shallow_copy(&values));
        crate::components::validation_info::note("settings", "saved", "Saved");
        mjs::redraw();
    });
    JsValue::UNDEFINED
}

pub fn register() {
    let mut d = Def::new().named("store settings");
    d.val("values", &js::obj().into())
        .val("draft", &js::obj().into())
        .bool("open", false)
        .bool("saving", false)
        .str("saved", "")
        .method("load", load)
        .method("openPanel", open_panel)
        .method("openPage", open_page)
        .method("togglePanel", toggle_panel)
        .method("close", close)
        .method("save", save);
    mjs::store(STORE, &d.finish());
}
