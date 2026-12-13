use rustex1_kit::h::{lit, m, Node};
use rustex1_kit::mjs::Def;
use rustex1_kit::{js, mjs};
use wasm_bindgen::closure::Closure;
use wasm_bindgen::{JsCast, JsValue};
use std::sync::atomic::{AtomicU32, Ordering};

use crate::css;

const STORE: &str = "ident";
const ST: &str = "$store.ident";

pub const CSS: &str = r#"
:is(#sb, #home) .ident { position: relative; }
:is(#sb, #home) .ident-btn {
  display: flex; align-items: center; gap: 8px; width: 100%;
  padding: 6px 8px; border: 0; border-radius: 8px; background: transparent;
  color: var(--text); cursor: pointer; font: 500 12.5px/1.4 var(--sans);
  text-align: left;
}
:is(#sb, #home) .ident-btn:hover { background: var(--panel-2); }
:is(#sb, #home) .ident-avatar {
  position: relative; width: 22px; height: 22px; flex: none;
  border-radius: 99px; background: var(--accent-soft, var(--panel-2));
  display: inline-flex; align-items: center; justify-content: center;
  font: 600 10px/1 var(--sans); color: var(--accent);
}
:is(#sb, #home) .ident-dot {
  position: absolute; right: -1px; bottom: -1px; width: 8px; height: 8px;
  border-radius: 99px; background: var(--ok, #22c55e);
  border: 2px solid var(--panel, #0b0e14);
}
:is(#sb, #home) .ident-name {
  flex: 1 1 auto; min-width: 0; overflow: hidden;
  text-overflow: ellipsis; white-space: nowrap;
}
:is(#sb, #home) .ident-btn .ph { color: var(--gray-dim); font-size: 12px; }
:is(#sb, #home) .ident-menu {
  position: absolute; left: 0; bottom: calc(100% + 6px); z-index: 30;
  min-width: 190px; padding: 5px;
  background: var(--panel); border: 1px solid var(--line);
  border-radius: 10px; box-shadow: 0 12px 34px rgba(0,0,0,.5);
  display: flex; flex-direction: column; gap: 1px;
}
:is(#sb, #home) .ident-item {
  padding: 6px 9px; border: 0; border-radius: 6px; background: transparent;
  color: var(--text); font: 400 12.5px/1.4 var(--sans); cursor: pointer;
  text-align: left;
}
:is(#sb, #home) .ident-item:hover { background: var(--panel-2); }
:is(#sb, #home) .ident-label {
  padding: 5px 9px 2px; font: 500 10px/1.4 var(--mono);
  letter-spacing: .08em; text-transform: uppercase; color: var(--gray-dim);
}
:is(#sb, #home) .ident-sep {
  height: 1px; margin: 4px 2px; background: var(--line-soft, var(--line));
}

.ident-demo { width: min(560px, 100%); }
.ident-demo .mjs-chat.mode-sidebar { border-left: 0; }
"#;

pub fn widget() -> Node {
    m("div")
        .class("ident")
        .init(&format!("{ST}.load()"))
        .kids(vec![
            m("button")
                .class("ident-btn")
                .attr("type", "button")
                .on("click", &format!("{ST}.toggle()"))
                .kids(vec![
                    m("span").class("ident-avatar").kids(vec![
                        m("span").text(&format!("{ST}.initial")),
                        m("span").class("ident-dot"),
                    ]),
                    m("span").class("ident-name").text(&format!("{ST}.name")),
                    Node::icon("caret-up-down").class("ph ph-caret-up-down"),
                ]),
            m("div").class("ident-menu").show(&format!("{ST}.open")).kids(vec![
                m("button")
                    .class("ident-item")
                    .attr("type", "button")
                    .on("click", &format!("{ST}.openProfile()"))
                    .child(lit("Profile…")),
                m("div").class("ident-sep").show(&format!("({ST}.admin || {ST}.masquerade)")),
                m("div")
                    .class("ident-label")
                    .show(&format!("({ST}.admin || {ST}.masquerade)"))
                    .child(lit("switch to")),
                m("button")
                    .class("ident-item")
                    .attr("type", "button")
                    .show(&format!("({ST}.admin || {ST}.masquerade)"))
                    .for_each(&format!("u in {ST}.users"))
                    .on("click", &format!("{ST}.switchUser(u.name)"))
                    .bind("class", &format!("(u.name === {ST}.name ? 'ident-item me' : 'ident-item')"))
                    .text("u.name"),
                m("div").class("ident-sep"),
                m("button")
                    .class("ident-item")
                    .attr("type", "button")
                    .show(&format!("{ST}.loggedIn"))
                    .on("click", &format!("{ST}.logout()"))
                    .child(lit("Log out")),
            ]),
        ])
}

pub fn demo() -> Node {
    m("div").class("ident-demo").child(widget())
}

pub fn register() {
    css::inject("identity-switcher", CSS);
    let mut d = Def::new().named("store ident");
    d.bool("open", false)
        .bool("panelOpen", false)
        .bool("loggedIn", false)
        .bool("admin", false)
        .bool("masquerade", false)
        .str("realName", "")
        .bool("dev", false)
        .str("name", "…")
        .str("initial", "?")
        .num("userId", 0.0)
        .val("users", &js_sys::Array::new().into())
        .val("devices", &js_sys::Array::new().into())
        .val("bans", &js_sys::Array::new().into())
        .val("capabilities", &js_sys::Array::new().into())
        .str("location", "")
        .str("error", "")
        .str("shields", "up")
        .bool("kernelFirewall", false)
        .method("load", load)
        .method("can", can)
        .method("toggle", toggle)
        .method("openProfile", open_profile)
        .method("switchUser", switch_user)
        .method("logout", logout)
        .method("loadDevices", load_devices)
        .method("revoke", revoke)
        .method("setShields", set_shields)
        .method("saveProfile", save_profile)
        .method("queueSave", queue_save)
        .method("unban", unban)
        .val("pats", &js_sys::Array::new().into())
        .bool("patFormOpen", false)
        .str("patAlias", "")
        .num("patWeeks", 0.0)
        .str("patToken", "")
        .bool("patCopied", false)
        .str("patError", "")
        .method("loadPats", load_pats)
        .method("newPat", new_pat)
        .method("cancelPat", cancel_pat)
        .method("createPat", create_pat)
        .method("revokePat", revoke_pat)
        .method("copyPat", copy_pat)
        .method("dismissPat", dismiss_pat);
    mjs::store(STORE, &d.finish());
}

fn redraw() -> JsValue {
    mjs::redraw();
    JsValue::UNDEFINED
}

fn apply_shields(state: &str) {
    let doc = js::get(&js::global(), "document");
    let body = js::get(&doc, "body");
    let classes = js::get(&body, "classList");
    js::call(
        &classes,
        "toggle",
        &[
            JsValue::from_str("shields-down"),
            JsValue::from_bool(state == "down"),
        ],
    );
}

thread_local! {
    static POLLING: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

fn poll_shields() {
    rustex1_kit::api::get("/api/me", None, |v| {
        apply_shields(&js::get_str(&v, "shields"));
    });
    let later = wasm_bindgen::closure::Closure::once_into_js(move |_v: JsValue| {
        poll_shields();
    });
    js::call(
        &js::global(),
        "setTimeout",
        &[later, JsValue::from_f64(15_000.0)],
    );
}

fn load(_this: JsValue, _args: js_sys::Array) -> JsValue {
    rustex1_kit::api::get("/api/me", None, |v| {
        let s = mjs::store_ref(STORE);
        let u = js::get(&v, "user");
        let logged = !u.is_null() && !u.is_undefined();
        js::set_bool(&s, "loggedIn", logged);
        js::set_bool(&s, "dev", js::get_bool(&v, "dev"));
        if logged {
            let name = js::get_str(&u, "name");
            js::set_str(&s, "initial", &name.chars().next().map(|c| c.to_uppercase().to_string()).unwrap_or_default());
            js::set_str(&s, "name", &name);
            js::set_num(&s, "userId", js::get_num(&u, "id"));
            js::set_bool(&s, "admin", js::get_bool(&u, "admin"));
            js::set(&s, "capabilities", &js::get(&v, "capabilities"));
            js::set_str(&s, "location", &js::get_str(&u, "location"));
            js::set_str(&s, "shields", &js::get_str(&v, "shields"));
            apply_shields(&js::get_str(&v, "shields"));
            js::set_bool(&s, "masquerade", js::get_bool(&v, "masquerade"));
            js::set_str(&s, "realName", &js::get_str(&v, "realName"));
        } else {
            js::set_str(&s, "initial", "D");
            js::set_str(&s, "name", "Dev");
            js::set_bool(&s, "admin", true);
        }
    });
    rustex1_kit::api::get("/api/users", None, |v| {
        let s = mjs::store_ref(STORE);
        js::set(&s, "users", &js::get(&v, "users"));
    });
    POLLING.with(|p| {
        if !p.get() {
            p.set(true);
            poll_shields();
        }
    });
    JsValue::UNDEFINED
}

fn toggle(_this: JsValue, _args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    js::set_bool(&s, "open", !js::get_bool(&s, "open"));
    redraw()
}

fn can(_this: JsValue, args: js_sys::Array) -> JsValue {
    let cap = js::arg_str(&args, 0);
    let s = mjs::store_ref(STORE);
    if !js::get_bool(&s, "loggedIn") || js::get_bool(&s, "admin") {
        return JsValue::from_bool(true);
    }
    let list = js_sys::Array::from(&js::get(&s, "capabilities"));
    JsValue::from_bool(
        list.iter()
            .any(|v| v.as_string().as_deref() == Some(cap.as_str())),
    )
}

fn open_profile(_this: JsValue, _args: js_sys::Array) -> JsValue {
    js::set_bool(&mjs::store_ref(STORE), "open", false);
    crate::components::aside_panels::close();
    js::set_bool(&mjs::store_ref(STORE), "panelOpen", true);
    js::set_bool(&mjs::store_ref("home"), "asideOpen", true);
    let share = mjs::store_ref("share");
    if js::get_str(&share, "name").is_empty() {
        if let Ok(f) = js_sys::Reflect::get(&share, &"openForActive".into()) {
            if f.is_function() {
                let f: &js_sys::Function = f.unchecked_ref();
                let _ = js_sys::Reflect::apply(f, &share, &js_sys::Array::new());
            }
        }
    }
    load_devices(JsValue::UNDEFINED, js_sys::Array::new());
    redraw()
}

fn switch_user(_this: JsValue, args: js_sys::Array) -> JsValue {
    let name = js::arg_str(&args, 0);
    let s = mjs::store_ref(STORE);
    let dev = js::get_bool(&s, "dev");
    let path = if dev { "/login" } else { "/masquerade" };
    let body = js::obj();
    js::set_str(&body, "name", &name);
    js::set_bool(&s, "open", false);
    rustex1_kit::api::post_json(path, &body.into(), |_| {
        if let Some(w) = web_sys::window() {
            let _ = w.location().reload();
        }
    });
    JsValue::UNDEFINED
}

fn logout(_this: JsValue, _args: js_sys::Array) -> JsValue {
    js::set_bool(&mjs::store_ref(STORE), "open", false);
    rustex1_kit::api::post_json("/logout", &js::obj().into(), |_| {
        if let Some(w) = web_sys::window() {
            let _ = w.location().reload();
        }
    });
    JsValue::UNDEFINED
}

fn load_pats(_this: JsValue, _args: js_sys::Array) -> JsValue {
    rustex1_kit::api::get("/api/pats", None, |v| {
        let s = mjs::store_ref(STORE);
        let pats = js::get(&v, "pats");
        if js::is_missing(&pats) {
            js::set(&s, "pats", &js_sys::Array::new().into());
        } else {
            js::set(&s, "pats", &pats);
        }
    });
    JsValue::UNDEFINED
}

fn new_pat(_this: JsValue, _args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    js::set_str(&s, "patAlias", "");
    js::set_num(&s, "patWeeks", 0.0);
    js::set_str(&s, "patError", "");
    js::set_bool(&s, "patFormOpen", true);
    redraw()
}

fn cancel_pat(_this: JsValue, _args: js_sys::Array) -> JsValue {
    js::set_bool(&mjs::store_ref(STORE), "patFormOpen", false);
    redraw()
}

fn create_pat(_this: JsValue, _args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    let alias = js::get_str(&s, "patAlias");
    let raw = js::get(&s, "patWeeks");
    let weeks = raw
        .as_f64()
        .or_else(|| raw.as_string().and_then(|t| t.trim().parse::<f64>().ok()))
        .unwrap_or(0.0);
    let body = js::obj();
    js::set_str(&body, "alias", &alias);
    js::set_num(&body, "weeks", weeks);
    rustex1_kit::api::post_json("/api/pats", &body.into(), |v| {
        let s = mjs::store_ref(STORE);
        if js::get_bool(&v, "ok") {
            js::set_str(&s, "patToken", &js::get_str(&v, "token"));
            js::set_str(&s, "patError", "");
            js::set_str(&s, "patAlias", "");
            js::set_num(&s, "patWeeks", 0.0);
            js::set_bool(&s, "patFormOpen", false);
            load_pats(JsValue::UNDEFINED, js_sys::Array::new());
            mjs::redraw();
        } else {
            let err = js::get_str(&v, "error");
            js::set_str(
                &s,
                "patError",
                if err.is_empty() { "that did not save" } else { &err },
            );
            mjs::redraw();
        }
    });
    JsValue::UNDEFINED
}

fn revoke_pat(_this: JsValue, args: js_sys::Array) -> JsValue {
    let body = js::obj();
    js::set_num(&body, "id", js::arg(&args, 0).as_f64().unwrap_or(0.0));
    rustex1_kit::api::post_json("/api/pats/revoke", &body.into(), |_| {
        load_pats(JsValue::UNDEFINED, js_sys::Array::new());
    });
    JsValue::UNDEFINED
}

static PAT_COPY_GEN: AtomicU32 = AtomicU32::new(0);

fn copy_pat(_this: JsValue, _args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    let token = js::get_str(&s, "patToken");
    if token.is_empty() {
        return JsValue::UNDEFINED;
    }
    let nav = js::get(&js::global(), "navigator");
    let clipboard = js::get(&nav, "clipboard");
    if !js::is_missing(&clipboard) {
        js::call(&clipboard, "writeText", &[JsValue::from_str(&token)]);
    }
    js::set_bool(&s, "patCopied", true);
    let gen = PAT_COPY_GEN.fetch_add(1, Ordering::Relaxed) + 1;
    let later = Closure::once_into_js(move |_: JsValue| {
        if PAT_COPY_GEN.load(Ordering::Relaxed) == gen {
            js::set_bool(&mjs::store_ref(STORE), "patCopied", false);
            mjs::redraw();
        }
    });
    js::call(
        &js::global(),
        "setTimeout",
        &[later, JsValue::from_f64(1400.0)],
    );
    redraw()
}

fn dismiss_pat(_this: JsValue, _args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    js::set_str(&s, "patToken", "");
    js::set_bool(&s, "patCopied", false);
    redraw()
}

fn load_devices(_this: JsValue, _args: js_sys::Array) -> JsValue {
    rustex1_kit::api::get("/api/devices", None, |v| {
        let s = mjs::store_ref(STORE);
        js::set(&s, "devices", &js::get(&v, "devices"));
    });
    rustex1_kit::api::get("/api/admin/perimeter", None, |v| {
        if js::get_bool(&v, "ok") {
            let s = mjs::store_ref(STORE);
            js::set_str(&s, "shields", &js::get_str(&v, "shields"));
            js::set(&s, "bans", &js::get(&v, "bans"));
            js::set_bool(&s, "kernelFirewall", js::get_bool(&v, "kernelFirewall"));
            apply_shields(&js::get_str(&v, "shields"));
        }
    });
    JsValue::UNDEFINED
}

fn revoke(_this: JsValue, args: js_sys::Array) -> JsValue {
    let body = js::obj();
    js::set_num(&body, "deviceId", js::arg(&args, 0).as_f64().unwrap_or(0.0));
    rustex1_kit::api::post_json("/api/devices/revoke", &body.into(), |_| {
        load_devices(JsValue::UNDEFINED, js_sys::Array::new());
    });
    JsValue::UNDEFINED
}

fn save_profile(_this: JsValue, _args: js_sys::Array) -> JsValue {
    post_location(js::get_str(&mjs::store_ref(STORE), "location"));
    JsValue::UNDEFINED
}

fn post_location(location: String) {
    let body = js::obj();
    js::set_str(&body, "location", &location);
    rustex1_kit::api::post_json("/api/profile", &body.into(), |v| {
        if !js::get_bool(&v, "ok") {
            let err = js::get_str(&v, "error");
            crate::components::validation_info::note(
                STORE,
                "error",
                if err.is_empty() { "that did not save" } else { &err },
            );
        } else {
            js::set_str(&mjs::store_ref(STORE), "error", "");
        }
    });
}

thread_local! {
    static SAVE_GEN: std::cell::Cell<u32> = const { std::cell::Cell::new(0) };
}

fn queue_save(_this: JsValue, args: js_sys::Array) -> JsValue {
    let value = if args.length() > 0 {
        let ev = js::arg(&args, 0);
        js::get_str(&js::get(&ev, "target"), "value")
    } else {
        js::get_str(&mjs::store_ref(STORE), "location")
    };
    let gen = SAVE_GEN.with(|g| {
        let next = g.get() + 1;
        g.set(next);
        next
    });
    let later = wasm_bindgen::closure::Closure::once_into_js(move |_: JsValue| {
        let current = SAVE_GEN.with(|g| g.get());
        if current == gen {
            post_location(value);
        }
    });
    js::call(
        &js::global(),
        "setTimeout",
        &[later, JsValue::from_f64(700.0)],
    );
    JsValue::UNDEFINED
}

fn set_shields(_this: JsValue, args: js_sys::Array) -> JsValue {
    let down = js::arg(&args, 0).as_bool().unwrap_or(false);
    let s = mjs::store_ref(STORE);
    js::set_str(&s, "shields", if down { "down" } else { "up" });
    apply_shields(if down { "down" } else { "up" });
    let body = js::obj();
    js::set_bool(&body, "down", down);
    rustex1_kit::api::post_json("/api/admin/shields", &body.into(), |_| {
        load_devices(JsValue::UNDEFINED, js_sys::Array::new());
    });
    mjs::redraw();
    JsValue::UNDEFINED
}

fn unban(_this: JsValue, args: js_sys::Array) -> JsValue {
    let body = js::obj();
    js::set_str(&body, "ip", &js::arg_str(&args, 0));
    rustex1_kit::api::post_json("/api/admin/bans", &body.into(), |_| {
        load_devices(JsValue::UNDEFINED, js_sys::Array::new());
    });
    JsValue::UNDEFINED
}
