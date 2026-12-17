use wasm_bindgen::JsValue;

use rustex1_kit::h::{lit, m, Node};
use rustex1_kit::mjs::Def;
use rustex1_kit::{js, mjs};

use crate::css;

pub const STORE: &str = "resedit";
const ST: &str = "$store.resedit";

fn enc(v: &str) -> String {
    js_sys::encode_uri_component(v).as_string().unwrap_or_default()
}

fn list_path(team: &str, activity: &str, base: &str) -> String {
    if !team.is_empty() && !activity.is_empty() {
        format!("/team/{}/activity/{}/{}", enc(team), enc(activity), base)
    } else {
        format!("/{base}")
    }
}

fn edit_path(team: &str, activity: &str, base: &str, name: &str) -> String {
    format!("{}/{}", list_path(team, activity, base), enc(name))
}

fn set_route(path: &str) {
    let current = js::get_str(&js::get(&js::global(), "location"), "pathname");
    if current != path {
        mjs::router_set(path);
    }
}

fn scope_parts() -> (String, String) {
    if mjs::has_store("scope") {
        let sc = mjs::store_ref("scope");
        (js::get_str(&sc, "team"), js::get_str(&sc, "slug"))
    } else {
        (String::new(), String::new())
    }
}

fn open(_this: JsValue, args: js_sys::Array) -> JsValue {
    let kind = if js::arg_str(&args, 0).eq_ignore_ascii_case("Webhook") { "Webhook" } else { "Cron" };
    let name = js::arg_str(&args, 1);
    if name.is_empty() {
        return JsValue::UNDEFINED;
    }
    let base = if kind == "Webhook" { "webhooks" } else { "crons" };
    let (team0, activity0) = scope_parts();
    let s = mjs::store_ref(STORE);
    js::set_str(&s, "kind", kind);
    js::set_str(&s, "name", &name);
    js::set_str(&s, "original", &name);
    js::set_bool(&s, "open", true);
    js::set_bool(&s, "saving", false);
    js::set_str(&s, "error", "");
    js::set_str(&s, "text", "");
    let path0 = edit_path(&team0, &activity0, base, &name);
    set_route(&path0);
    let q = format!("team={}&activity={}", enc(&team0), enc(&activity0));
    let url = format!("/api/{base}/{}?{q}", enc(&name));
    let kind_owned = kind.to_string();
    let name_owned = name.clone();
    let base_owned = base.to_string();
    rustex1_kit::api::get(&url, None, move |v| {
        let s = mjs::store_ref(STORE);
        if js::get(&v, "error").is_string() && js::get(&v, "ok").as_bool() == Some(false) {
            js::set_str(&s, "error", &js::get_str(&v, "error"));
            mjs::redraw();
            return;
        }
        if !js::get(&v, "error").is_undefined() && !js::get(&v, "error").is_null() && js::get(&v, "text").is_undefined() {
            js::set_str(&s, "error", &js::get_str(&v, "error"));
            mjs::redraw();
            return;
        }
        let team = js::get_str(&v, "team");
        let activity = js::get_str(&v, "activity");
        js::set_str(&s, "kind", &kind_owned);
        js::set_str(&s, "name", &name_owned);
        js::set_str(&s, "original", &name_owned);
        js::set_str(&s, "team", &team);
        js::set_str(&s, "activity", &activity);
        js::set_str(&s, "path", &js::get_str(&v, "path"));
        js::set_str(&s, "text", &js::get_str(&v, "text"));
        js::set_bool(&s, "open", true);
        js::set_str(&s, "error", "");
        let path = edit_path(&team, &activity, &base_owned, &name_owned);
        set_route(&path);
        mjs::redraw();
    });
    mjs::redraw();
    JsValue::UNDEFINED
}

fn open_new(_this: JsValue, args: js_sys::Array) -> JsValue {
    let kind = if js::arg_str(&args, 0).eq_ignore_ascii_case("Webhook") { "Webhook" } else { "Cron" };
    let base = if kind == "Webhook" { "webhooks" } else { "crons" };
    let (team, activity) = scope_parts();
    let s = mjs::store_ref(STORE);
    let placeholder = if kind == "Webhook" { "new-webhook" } else { "new-cron" };
    let text = if kind == "Webhook" {
        format!(
            "apiVersion: chat/v1\nkind: Webhook\nmetadata:\n  team: {team}\n  activity: {activity}\n  name: {placeholder}\n  description: ''\nspec:\n  enabled: true\n"
        )
    } else {
        format!(
            "apiVersion: chat/v1\nkind: Cron\nmetadata:\n  team: {team}\n  activity: {activity}\n  name: {placeholder}\n  description: ''\nspec:\n  schedule: \"0 3 * * *\"\n  enabled: false\n"
        )
    };
    js::set_str(&s, "kind", kind);
    js::set_str(&s, "name", "");
    js::set_str(&s, "original", "");
    js::set_str(&s, "team", &team);
    js::set_str(&s, "activity", &activity);
    js::set_str(&s, "path", "");
    js::set_str(&s, "text", &text);
    js::set_bool(&s, "open", true);
    js::set_bool(&s, "saving", false);
    js::set_str(&s, "error", "");
    let path = format!("{}/new", list_path(&team, &activity, base));
    set_route(&path);
    mjs::redraw();
    JsValue::UNDEFINED
}

fn set_text(_this: JsValue, args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    js::set_str(&s, "text", &js::arg_str(&args, 0));
    JsValue::UNDEFINED
}

fn save(_this: JsValue, _args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    let kind = js::get_str(&s, "kind");
    let base = if kind == "Webhook" { "webhooks" } else { "crons" };
    let text = js::get_str(&s, "text");
    let original = js::get_str(&s, "original");
    let payload = js::obj();
    js::set_str(&payload, "original", &original);
    js::set_str(&payload, "text", &text);
    js::set_bool(&s, "saving", true);
    js::set_str(&s, "error", "");
    mjs::redraw();
    let (team0, activity0) = scope_parts();
    let url = format!("/api/{base}/save?team={}&activity={}", enc(&team0), enc(&activity0));
    let kind_owned = kind.to_string();
    let base_owned = base.to_string();
    rustex1_kit::api::post_json(&url, &payload.into(), move |v| {
        let s = mjs::store_ref(STORE);
        js::set_bool(&s, "saving", false);
        if js::get(&v, "ok").as_bool() != Some(true) {
            let err = js::get(&v, "error");
            let msg = if err.is_object() { js::get_str(&err, "message") } else { err.as_string().unwrap_or_else(|| "save failed".to_string()) };
            js::set_str(&s, "error", &msg);
            mjs::redraw();
            return;
        }
        let name = js::get_str(&v, "name");
        let team = js::get_str(&v, "team");
        let activity = js::get_str(&v, "activity");
        js::set_str(&s, "name", &name);
        js::set_str(&s, "original", &name);
        js::set_str(&s, "team", &team);
        js::set_str(&s, "activity", &activity);
        js::set_str(&s, "path", &js::get_str(&v, "path"));
        js::set_str(&s, "text", &js::get_str(&v, "text"));
        js::set_str(&s, "error", "");
        let path = edit_path(&team, &activity, &base_owned, &name);
        set_route(&path);
        if mjs::has_store("live") {
            let live = mjs::store_ref("live");
            let method = if kind_owned == "Webhook" { "loadWebhooks" } else { "loadCrons" };
            js::call(&live, method, &[]);
        }
        crate::components::form_toolbar::saved_flash("resedit");
        mjs::redraw();
    });
    JsValue::UNDEFINED
}

fn close(_this: JsValue, _args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    js::set_bool(&s, "open", false);
    js::set_str(&s, "error", "");
    mjs::redraw();
    JsValue::UNDEFINED
}

pub const CSS: &str = r#"
:is(#sb, #home) .res-edit { display: flex; flex-direction: column; gap: 10px; min-height: 0; }
:is(#sb, #home) .res-edit-head { display: flex; align-items: center; gap: 8px; min-width: 0; }
:is(#sb, #home) .res-edit-title { font-size: 13px; font-weight: 700; color: var(--fg); flex: 0 0 auto; }
:is(#sb, #home) .res-edit-path {
  flex: 1 1 auto; min-width: 0; font-family: var(--mono, ui-monospace, monospace);
  font-size: 10.5px; color: var(--gray-dim);
  overflow: hidden; text-overflow: ellipsis; white-space: nowrap;
}
:is(#sb, #home) .res-edit-actions { display: flex; gap: 7px; }
:is(#sb, #home) .res-edit-btn {
  display: inline-flex; align-items: center; gap: 5px;
  border: 1px solid var(--border); border-radius: 8px; padding: 5px 11px;
  background: var(--panel-2); color: var(--gray); font: inherit; font-size: 11.5px; cursor: pointer;
}
:is(#sb, #home) .res-edit-btn.primary { color: var(--accent); border-color: color-mix(in srgb, var(--accent) 50%, transparent); }
:is(#sb, #home) .res-edit-btn[disabled] { opacity: .5; cursor: default; }
:is(#sb, #home) .res-edit-error {
  margin: 0; font-size: 11.5px; color: var(--danger, #d9534f);
  border: 1px solid color-mix(in srgb, var(--danger, #d9534f) 30%, transparent);
  background: color-mix(in srgb, var(--danger, #d9534f) 8%, transparent);
  border-radius: 8px; padding: 6px 8px; white-space: pre-wrap;
}
:is(#sb, #home) .res-edit-yaml {
  width: 100%; box-sizing: border-box; flex: 1 1 auto; min-height: 420px; resize: vertical;
  padding: 10px 12px; border: 1px solid var(--border); border-radius: 10px;
  background: var(--panel-2); color: var(--fg);
  font-family: var(--mono, ui-monospace, monospace); font-size: 12px; line-height: 18px;
  white-space: pre; tab-size: 2;
}
:is(#sb, #home) .res-edit-yaml:focus { outline: none; border-color: var(--accent); }
"#;

pub fn panel() -> Node {
    m("div")
        .class("agent-editor res-edit")
        .show(&format!("{ST}.open"))
        .kids(vec![
            m("div").class("res-edit-head").kids(vec![
                Node::icon_dyn(&format!("({ST}.kind === 'Webhook' ? 'webhooks-logo' : 'clock')")),
                m("span")
                    .class("res-edit-title")
                    .text(&format!("(({ST}.original ? 'Edit ' : 'New ') + ({ST}.kind === 'Webhook' ? 'webhook' : 'cron'))")),
                m("span")
                    .class("res-edit-path")
                    .show(&format!("{ST}.path"))
                    .bind("title", &format!("{ST}.path"))
                    .text(&format!("{ST}.path")),
            ]),
            m("div").class("res-edit-actions").kids(vec![
                m("button")
                    .class("res-edit-btn primary")
                    .attr("type", "button")
                    .bind("disabled", &format!("{ST}.saving"))
                    .on("click", &format!("{ST}.save()"))
                    .kids(vec![
                        Node::icon_dyn(&format!("({ST}.saving ? 'circle-notch' : 'floppy-disk')")),
                        m("span").text(&format!("({ST}.saving ? 'Saving…' : 'Save')")),
                    ]),
            ]),
            m("p").class("res-edit-error").show(&format!("{ST}.error")).text(&format!("{ST}.error")),
            m("textarea")
                .class("res-edit-yaml")
                .attr("spellcheck", "false")
                .attr("wrap", "off")
                .bind("value", &format!("{ST}.text"))
                .on("input", &format!("{ST}.setText($event.target.value)")),
        ])
}

pub fn demo() -> Node {
    panel()
}

pub fn register() {
    css::inject("resource-editor", CSS);
    let mut d = Def::new().named("store resedit");
    d.str("kind", "Cron")
        .str("name", "")
        .str("original", "")
        .str("team", "")
        .str("activity", "")
        .str("path", "")
        .str("text", "")
        .str("error", "")
        .bool("open", false)
        .bool("saving", false)
        .method("openResource", open)
        .method("openNew", open_new)
        .method("setText", set_text)
        .method("save", save)
        .method("close", close);
    mjs::store(STORE, &d.finish());
}
