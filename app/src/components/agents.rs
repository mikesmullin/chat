use wasm_bindgen::JsValue;

use rustex1_kit::mjs::Def;
use rustex1_kit::{js, mjs};

pub const STORE: &str = "agents";
pub const EXPR: &str = "$store.agents";
pub const KIND_AGENT: &str = "Agent";
pub const KIND_WORKER: &str = "Worker";

fn kind_base(s: &JsValue) -> (&'static str, &'static str) {
    if js::get_str(s, "kind") == KIND_WORKER {
        (KIND_WORKER, "workers")
    } else {
        (KIND_AGENT, "agents")
    }
}

fn use_kind(_this: JsValue, args: js_sys::Array) -> JsValue {
    let raw = js::arg_str(&args, 0);
    let kind = if raw.eq_ignore_ascii_case(KIND_WORKER) { KIND_WORKER } else { KIND_AGENT };
    let s = mjs::store_ref(STORE);
    if js::get_str(&s, "kind") == kind {
        return JsValue::UNDEFINED;
    }
    js::set_str(&s, "kind", kind);
    js::set_bool(&s, "open", false);
    js::set_str(&s, "editing", "");
    js::set(&s, "draft", &blank_draft());
    JsValue::UNDEFINED
}

pub const DEFAULT_ACCENT: &str = "#a78bfa";

pub const DEFAULT_ICON: &str = "robot";

fn enc(v: &str) -> String {
    js_sys::encode_uri_component(v).as_string().unwrap_or_default()
}

fn list_route(s: &JsValue) -> String {
    let route = if js::get_str(s, "kind") == KIND_WORKER { "workers" } else { "agents" };
    if mjs::has_store("scope") {
        let sc = mjs::store_ref("scope");
        let team = js::get_str(&sc, "team");
        let slug = js::get_str(&sc, "slug");
        if !team.is_empty() && !slug.is_empty() {
            return format!("/team/{}/activity/{}/{}", enc(&team), enc(&slug), route);
        }
    }
    format!("/{}", route)
}

fn edit_route(s: &JsValue, name: Option<&str>) -> String {
    let base = list_route(s);
    match name.map(str::trim).filter(|n| !n.is_empty()) {
        Some(name) => format!("{base}/{}", enc(name)),
        None => format!("{base}/new"),
    }
}

fn set_route(path: &str) {
    let current = js::get_str(&js::get(&js::global(), "location"), "pathname");
    if current != path {
        mjs::router_set(path);
    }
}

fn route_agent_parts(path: &str) -> Option<(String, Option<String>)> {
    let raw: Vec<String> = path
        .split('?')
        .next()
        .unwrap_or_default()
        .split('/')
        .filter(|p| !p.is_empty())
        .map(|p| js_sys::decode_uri_component(p).ok().and_then(|v| v.as_string()).unwrap_or_else(|| p.to_string()))
        .collect();
    let parts: &[String] = if raw.len() >= 4 && raw[0] == "team" && raw[2] == "activity" {
        &raw[4..]
    } else {
        &raw[..]
    };
    match parts {
        [section, item] if section == "agents" || section == "workers" => {
            let item = item.trim();
            if item.is_empty() { None } else { Some((section.clone(), Some(item.to_string()))) }
        }
        [section] if section == "agents" || section == "workers" => Some((section.clone(), None)),
        _ => None,
    }
}

fn open_from_route() {
    let path = js::get_str(&js::get(&js::global(), "location"), "pathname");
    let Some((section, item)) = route_agent_parts(&path) else { return };
    let s = mjs::store_ref(STORE);
    let kind = if section == "workers" { KIND_WORKER } else { KIND_AGENT };
    if js::get_str(&s, "kind") != kind {
        js::set_str(&s, "kind", kind);
    }
    match item.as_deref() {
        Some("new") => {
            if !(js::get_bool(&s, "open") && js::get_bool(&s, "creating")) {
                js::call(&s, "newAgent", &[]);
            }
        }
        Some(name) => {
            if !(js::get_bool(&s, "open") && !js::get_bool(&s, "creating") && js::get_str(&s, "editing") == name) {
                js::call(&s, "select", &[JsValue::from_str(name)]);
            }
        }
        None => {}
    }
}

fn pick_option(_this: JsValue, args: js_sys::Array) -> JsValue {
    let key = js::arg_str(&args, 0);
    if key == "model" || key == "reasoning" || key == "sandbox" {
        let s = mjs::store_ref(STORE);
        js::set_str(&js::get(&s, "draft"), &key, &js::arg_str(&args, 1));
        js::set_str(&s, "saved", "");
        js::set_str(&mjs::store_ref("dropdown"), "open", "");
        mjs::redraw();
    }
    JsValue::UNDEFINED
}

const TEXT_FIELDS: &[&str] = &[
    "name",
    "description",
    "soul",
    "goals",
    "memory",
    "engagement",
    "model",
    "reasoning",
    "accentColor",
    "icon",
    "maxTurns",
    "sandbox",
    "isolation",
];

fn blank_draft() -> JsValue {
    let d = js::obj();
    for f in TEXT_FIELDS {
        js::set_str(&d, f, "");
    }
    js::set_str(&d, "engagement", "engaged");
    js::set_str(&d, "isolation", "host");
    js::set_str(&d, "accentColor", DEFAULT_ACCENT);
    js::set_str(&d, "icon", DEFAULT_ICON);
    js::set(&d, "models", &js_sys::Array::new().into());
    d.into()
}

fn load_tools() {
    rustex1_kit::api::get("/api/agent-tools", None, |v| {
        let s = mjs::store_ref(STORE);
        let groups = js::get(&v, "groups");
        if !js_sys::Array::is_array(&groups) {
            return;
        }
        crate::components::tool_access::prepare(&groups);
        js::set(&s, "toolGroups", &groups);
        mjs::redraw();
    });
}

fn load_agents(_this: JsValue, _args: js_sys::Array) -> JsValue {
    let s0 = mjs::store_ref(STORE);
    let primary = if mjs::has_store("home") {
        js::get_str(&mjs::store_ref("home"), "primary")
    } else {
        String::new()
    };
    let kind = if primary == "workers" { KIND_WORKER } else { KIND_AGENT };
    js::set_str(&s0, "kind", kind);
    let (_, base) = kind_base(&s0);
    let q = crate::api::scope_query();
    let url = if q.is_empty() {
        format!("/api/{base}")
    } else {
        format!("/api/{base}?{q}")
    };
    rustex1_kit::api::get(&url, None, |v| {
        let s = mjs::store_ref(STORE);
        js::set(&s, "agents", &js::get(&v, "agents"));
        js::set(&s, "engagements", &js::get(&v, "engagements"));
        js::set(&s, "isolations", &js::get(&v, "isolations"));
        mjs::redraw();
        open_from_route();
    });
    let all_url = if q.is_empty() {
        "/api/agents?kind=all".to_string()
    } else {
        format!("/api/agents?kind=all&{q}")
    };
    rustex1_kit::api::get(&all_url, None, |v| {
        let s = mjs::store_ref(STORE);
        js::set(&s, "choices", &js::get(&v, "agents"));
    });
    load_tools();
    let url = format!("/api/sandbox-definitions?{}", crate::api::scope_query());
    rustex1_kit::api::get(&url, None, |v| {
        let s = mjs::store_ref(STORE);
        js::set(&s, "sandboxDefinitions", &js::get(&v, "sandboxes"));
        mjs::redraw();
    });
    JsValue::UNDEFINED
}

fn draft_text(draft: &JsValue, field: &str) -> String {
    let v = js::get(draft, field);
    if let Some(t) = v.as_string() {
        return t;
    }
    match v.as_f64() {
        Some(n) if n.fract() == 0.0 => (n as i64).to_string(),
        Some(n) => n.to_string(),
        None => String::new(),
    }
}

fn dep_text(dep: &JsValue) -> String {
    if let Some(text) = dep.as_string() {
        return text;
    }
    js::get_str(dep, "ref")
}

/// `Array.from` throws on undefined/null, and a dep may be a plain string
/// (no `fallback` field at all) — treat a missing field as empty.
fn dep_list(v: &JsValue) -> js_sys::Array {
    if js::is_missing(v) {
        return js_sys::Array::new();
    }
    js_sys::Array::from(v)
}

fn dep_fallbacks(dep: &JsValue) -> String {
    let rows = dep_list(&js::get(dep, "fallback"));
    let list: Vec<String> = rows.iter().filter_map(|r| r.as_string()).collect();
    list.join(", ")
}

fn draft_deps(a: &JsValue) -> JsValue {
    let out = js_sys::Array::new();
    for dep in dep_list(&js::get(a, "models")).iter() {
        let row = js::obj();
        js::set_str(&row, "ref", &dep_text(&dep));
        js::set_str(&row, "fallback", &dep_fallbacks(&dep));
        js::set_bool(
            &row,
            "optional",
            dep.as_string().is_none() && js::get(&dep, "optional").as_bool() == Some(true),
        );
        out.push(&row);
    }
    out.into()
}

fn deps_payload(draft: &JsValue) -> JsValue {
    let out = js_sys::Array::new();
    for row in js_sys::Array::from(&js::get(draft, "models")).iter() {
        let reference = js::get_str(&row, "ref").trim().to_string();
        if reference.is_empty() {
            continue;
        }
        let fallbacks: Vec<String> = js::get_str(&row, "fallback")
            .split(|c| c == ',' || c == '\n')
            .map(|f| f.trim().to_string())
            .filter(|f| !f.is_empty())
            .collect();
        let optional = js::get_bool(&row, "optional");
        if fallbacks.is_empty() && !optional {
            out.push(&JsValue::from_str(&reference));
            continue;
        }
        let dep = js::obj();
        js::set_str(&dep, "ref", &reference);
        let list = js_sys::Array::new();
        for f in fallbacks {
            list.push(&JsValue::from_str(&f));
        }
        js::set(&dep, "fallback", &list.into());
        js::set_bool(&dep, "optional", optional);
        out.push(&dep);
    }
    out.into()
}

fn deps_of(_this: JsValue, _args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    js::get(&js::get(&s, "draft"), "models")
}

fn set_deps(s: &JsValue, rows: js_sys::Array) {
    let draft = js::get(s, "draft");
    js::set(&draft, "models", &rows.into());
    js::set_str(s, "saved", "");
    mjs::redraw();
}

fn dep_row(s: &JsValue, index: usize) -> Option<JsValue> {
    let draft = js::get(s, "draft");
    let rows = js_sys::Array::from(&js::get(&draft, "models"));
    (index < rows.length() as usize).then(|| rows.get(index as u32))
}

fn add_dep(_this: JsValue, _args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    let draft = js::get(&s, "draft");
    let rows = js_sys::Array::from(&js::get(&draft, "models"));
    let row = js::obj();
    js::set_str(&row, "ref", "");
    js::set_str(&row, "fallback", "");
    js::set_bool(&row, "optional", false);
    rows.push(&row);
    set_deps(&s, rows);
    JsValue::UNDEFINED
}

fn remove_dep(_this: JsValue, args: js_sys::Array) -> JsValue {
    let index = js::arg_num(&args, 0, -1.0) as i64;
    let s = mjs::store_ref(STORE);
    let draft = js::get(&s, "draft");
    let rows = js_sys::Array::from(&js::get(&draft, "models"));
    let kept = js_sys::Array::new();
    for (i, row) in rows.iter().enumerate() {
        if i as i64 != index {
            kept.push(&row);
        }
    }
    set_deps(&s, kept);
    JsValue::UNDEFINED
}

fn move_dep(_this: JsValue, args: js_sys::Array) -> JsValue {
    let index = js::arg_num(&args, 0, -1.0) as i64;
    let delta = js::arg_num(&args, 1, 0.0) as i64;
    let s = mjs::store_ref(STORE);
    let draft = js::get(&s, "draft");
    let rows = js_sys::Array::from(&js::get(&draft, "models"));
    let n = rows.length() as i64;
    let to = index + delta;
    if index < 0 || index >= n || to < 0 || to >= n {
        return JsValue::UNDEFINED;
    }
    let mut order: Vec<JsValue> = rows.iter().collect();
    order.swap(index as usize, to as usize);
    let out = js_sys::Array::new();
    for row in order {
        out.push(&row);
    }
    set_deps(&s, out);
    JsValue::UNDEFINED
}

fn set_dep_field(_this: JsValue, args: js_sys::Array, field: &str) {
    let index = js::arg_num(&args, 0, -1.0) as i64;
    let value = js::arg_str(&args, 1);
    let s = mjs::store_ref(STORE);
    let Some(row) = dep_row(&s, index.max(0) as usize) else {
        return;
    };
    js::set_str(&row, field, &value);
    let draft = js::get(&s, "draft");
    js::set(&draft, "models", &js::get(&draft, "models"));
    js::set_str(&s, "saved", "");
    mjs::redraw();
}

fn set_dep_ref(this: JsValue, args: js_sys::Array) -> JsValue {
    set_dep_field(this, args, "ref");
    JsValue::UNDEFINED
}

fn set_dep_fallback(this: JsValue, args: js_sys::Array) -> JsValue {
    set_dep_field(this, args, "fallback");
    JsValue::UNDEFINED
}

fn toggle_dep_optional(_this: JsValue, args: js_sys::Array) -> JsValue {
    let index = js::arg_num(&args, 0, -1.0) as i64;
    let s = mjs::store_ref(STORE);
    let Some(row) = dep_row(&s, index.max(0) as usize) else {
        return JsValue::UNDEFINED;
    };
    js::set_bool(&row, "optional", !js::get_bool(&row, "optional"));
    let draft = js::get(&s, "draft");
    js::set(&draft, "models", &js::get(&draft, "models"));
    js::set_str(&s, "saved", "");
    mjs::redraw();
    JsValue::UNDEFINED
}

fn to_draft(a: &JsValue) -> JsValue {
    let d = js::obj();
    for f in TEXT_FIELDS {
        js::set_str(&d, f, &js::get_str(a, f));
    }
    if js::get_str(a, "accentColor").is_empty() {
        js::set_str(&d, "accentColor", DEFAULT_ACCENT);
    }
    if js::get_str(a, "icon").is_empty() {
        js::set_str(&d, "icon", DEFAULT_ICON);
    }
    js::set_str(
        &d,
        "maxTurns",
        &js::get(a, "maxTurns")
            .as_f64()
            .map(|v| (v as i64).to_string())
            .unwrap_or_default(),
    );
    js::set(&d, "models", &draft_deps(a));
    d.into()
}

fn select(_this: JsValue, args: js_sys::Array) -> JsValue {
    let name = js::arg_str(&args, 0);
    let s = mjs::store_ref(STORE);
    if name.is_empty() {
        return JsValue::UNDEFINED;
    }
    let list = js_sys::Array::from(&js::get(&s, "agents"));
    let found = list.iter().find(|a| js::get_str(a, "name") == name);
    let Some(a) = found else {
        return JsValue::UNDEFINED;
    };
    js::set_str(&s, "editing", &name);
    js::set(&s, "draft", &to_draft(&a));
    let acl = js::get(&a, "toolAcl");
    js::set(&s, "toolAcl", &if acl.is_object() { acl } else { js::obj().into() });
    js::set_bool(&s, "open", true);
    js::set_bool(&s, "creating", false);
    js::set_str(&s, "error", "");
    js::set_str(&s, "saved", "");
    let path = edit_route(&s, Some(&name));
    set_route(&path);
    mjs::redraw();
    JsValue::UNDEFINED
}

fn toggle(_this: JsValue, args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    let name = js::arg_str(&args, 0);
    if name.is_empty() {
        return JsValue::UNDEFINED;
    }
    let was_open = js::get_bool(&s, "open")
        && !js::get_bool(&s, "creating")
        && js::get_str(&s, "editing") == name;
    if was_open {
        js::set_bool(&s, "confirmDelete", false);
        close(_this, js_sys::Array::new());
        let path = list_route(&s);
        set_route(&path);
        return JsValue::UNDEFINED;
    }
    return select(_this, args);
}

fn new_agent(_this: JsValue, _args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    js::set(&s, "draft", &blank_draft());
    js::set(&s, "toolAcl", &js::obj().into());
    js::set_str(&s, "editing", "");
    js::set_bool(&s, "open", true);
    js::set_bool(&s, "creating", true);
    js::set_str(&s, "error", "");
    js::set_str(&s, "saved", "");
    let path = edit_route(&s, None);
    set_route(&path);
    load_agents(JsValue::UNDEFINED, js_sys::Array::new());
    mjs::redraw();
    JsValue::UNDEFINED
}

fn close(_this: JsValue, _args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    js::set_bool(&s, "open", false);
    js::set_bool(&s, "creating", false);
    js::set_bool(&s, "confirmDelete", false);
    js::set_str(&s, "editing", "");
    mjs::redraw();
    JsValue::UNDEFINED
}

fn back(_this: JsValue, _args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    js::set_bool(&s, "open", false);
    js::set_bool(&s, "creating", false);
    js::set_bool(&s, "confirmDelete", false);
    js::set_str(&s, "editing", "");
    let path = list_route(&s);
    set_route(&path);
    mjs::redraw();
    JsValue::UNDEFINED
}

fn save(_this: JsValue, _args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    let draft = js::get(&s, "draft");
    let name = js::get_str(&draft, "name").trim().to_string();
    if name.is_empty() {
        crate::components::validation_info::note("agents", "error", "an agent needs a name");
        mjs::redraw();
        return JsValue::UNDEFINED;
    }
    let sandbox = js::get_str(&draft, "isolation") == "sandbox";
    if sandbox && js::get_str(&draft, "sandbox").trim().is_empty() {
        crate::components::validation_info::note("agents", "error", "Choose a sandbox");
        mjs::redraw();
        return JsValue::UNDEFINED;
    }
    let payload = js::obj();
    for f in TEXT_FIELDS {
        js::set_str(&payload, f, draft_text(&draft, f).trim_end());
    }
    if !sandbox {
        js::set_str(&payload, "sandbox", "");
    }
    js::set_str(&payload, "name", &name);
    js::set(&payload, "toolAcl", &js::get(&s, "toolAcl"));
    js::set(&payload, "models", &deps_payload(&draft));

    let editing = js::get_str(&s, "editing");
    let q = crate::api::scope_query();
    let (_, route_base) = kind_base(&s);
    let base = if editing.is_empty() {
        format!("/api/{route_base}")
    } else {
        format!("/api/{route_base}/{editing}")
    };
    let url = if q.is_empty() { base } else { format!("{base}?{q}") };
    js::set_bool(&s, "saving", true);
    mjs::redraw();

    rustex1_kit::api::post_json(&url, &payload.into(), move |v| {
        let s = mjs::store_ref(STORE);
        js::set_bool(&s, "saving", false);
        let err = js::get_str(&v, "error");
        if !err.is_empty() {
            crate::components::validation_info::note("agents", "error", &err);
            mjs::redraw();
            return;
        }
        let agent = js::get(&v, "agent");
        let saved = js::get_str(&agent, "name");
        js::set_str(&s, "error", "");
        crate::components::validation_info::note("agents", "saved", "Saved");
        crate::components::form_toolbar::saved_flash("agents");
        js::set_bool(&s, "creating", false);
        js::set_str(&s, "editing", &saved);
        js::set(&s, "draft", &to_draft(&agent));
        let acl = js::get(&agent, "toolAcl");
        js::set(&s, "toolAcl", &if acl.is_object() { acl } else { js::obj().into() });
        if !saved.is_empty() {
            let path = edit_route(&s, Some(&saved));
            set_route(&path);
        }
        load_agents(JsValue::UNDEFINED, js_sys::Array::new());
        mjs::redraw();
    });
    JsValue::UNDEFINED
}

fn remove(_this: JsValue, _args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    let name = js::get_str(&s, "editing");
    if name.is_empty() {
        return JsValue::UNDEFINED;
    }
    if !js::get_bool(&s, "confirmDelete") {
        js::set_bool(&s, "confirmDelete", true);
        mjs::redraw();
        return JsValue::UNDEFINED;
    }
    let (_, route_base) = kind_base(&s);
    rustex1_kit::api::get(&format!("/api/{route_base}/{name}"), Some("DELETE"), move |v| {
        let s = mjs::store_ref(STORE);
        js::set_bool(&s, "confirmDelete", false);
        let err = js::get_str(&v, "error");
        if !err.is_empty() {
            crate::components::validation_info::note("agents", "error", &err);
            mjs::redraw();
            return;
        }
        js::set_bool(&s, "open", false);
        js::set_str(&s, "editing", "");
        let path = list_route(&s);
        set_route(&path);
        load_agents(JsValue::UNDEFINED, js_sys::Array::new());
        mjs::redraw();
    });
    JsValue::UNDEFINED
}

fn toggle_section(_this: JsValue, args: js_sys::Array) -> JsValue {
    let key = js::arg_str(&args, 0);
    if key.is_empty() {
        return JsValue::UNDEFINED;
    }
    let s = mjs::store_ref(STORE);
    let field = format!("sec{}", key[..1].to_uppercase() + &key[1..]);
    let next = !js::get_bool(&s, &field);
    js::set_bool(&s, &field, next);
    crate::components::agent_editor::section_remember(&key, next);
    mjs::redraw();
    JsValue::UNDEFINED
}

fn set_engagement(_this: JsValue, args: js_sys::Array) -> JsValue {
    let v = js::arg_str(&args, 0);
    let s = mjs::store_ref(STORE);
    js::set_str(&js::get(&s, "draft"), "engagement", &v);
    js::set_str(&s, "saved", "");
    mjs::redraw();
    JsValue::UNDEFINED
}

fn engagement_label(_this: JsValue, args: js_sys::Array) -> JsValue {
    let v = js::arg_str(&args, 0);
    JsValue::from_str(match v.as_str() {
        "engaged" => "replies to every message",
        "relevant" => "replies when a decision model says it is relevant",
        "invoked" => "replies only when @mentioned",
        _ => "",
    })
}

fn set_isolation(_this: JsValue, args: js_sys::Array) -> JsValue {
    let v = js::arg_str(&args, 0);
    let s = mjs::store_ref(STORE);
    js::set_str(&js::get(&s, "draft"), "isolation", &v);
    js::set_str(&s, "saved", "");
    mjs::redraw();
    JsValue::UNDEFINED
}

fn isolation_label(_this: JsValue, args: js_sys::Array) -> JsValue {
    let v = js::arg_str(&args, 0);
    JsValue::from_str(match v.as_str() {
        "host" => "runs on this machine, with host tools",
        "sandbox" => "runs in its container, with sandbox tools",
        _ => "",
    })
}

pub fn register() {
    let mut d = Def::new().named("store agents");
    d.val("agents", &js_sys::Array::new().into())
        .val("sandboxDefinitions", &js_sys::Array::new().into())
        .val("engagements", &js_sys::Array::new().into())
        .val("isolations", &js_sys::Array::new().into())
        .val("toolGroups", &js_sys::Array::new().into())
        .val("toolAcl", &js::obj().into())
        .bool("toolEnabledOnly", crate::components::tool_access::stored_flag("toolEnabledOnly", false))
        .bool("toolDescriptions", crate::components::tool_access::stored_flag("toolDescriptions", false))
        .bool("toolParams", crate::components::tool_access::stored_flag("toolParams", false))
        .bool("secIdentity", crate::components::agent_editor::section_stored("identity"))
        .bool("secBehavior", crate::components::agent_editor::section_stored("behavior"))
        .bool("secModel", crate::components::agent_editor::section_stored("model"))
        .bool("secTools", crate::components::agent_editor::section_stored("tools"))
        .str("toolFilterInput", "")
        .str("toolSearch", "")
        .val("draft", &blank_draft())
        .str("editing", "")
        .bool("open", false)
        .bool("creating", false)
        .bool("saving", false)
        .bool("confirmDelete", false)
        .str("error", "")
        .str("saved", "")
        .method("loadAgents", load_agents)
        .method("useKind", use_kind)
        .method("select", select)
        .method("toggle", toggle)
        .method("newAgent", new_agent)
        .method("close", close)
        .method("back", back)
        .method("save", save)
        .method("pickOption", pick_option)
        .method("remove", remove)
        .method("setEngagement", set_engagement)
        .method("setIsolation", set_isolation)
        .method("loadTools", |_, _| { load_tools(); JsValue::UNDEFINED })
        .method("toggleToolAcl", crate::components::tool_access::toggle_acl(STORE))
        .method("toggleGroupAcl", crate::components::tool_access::toggle_group_acl(STORE))
        .method("toggleToolEnabled", crate::components::tool_access::toggle_enabled(STORE))
        .method("hasEnabled", crate::components::tool_access::has_enabled(STORE))
        .method("toggleToolDescriptions", crate::components::tool_access::toggle_descriptions(STORE))
        .method("toggleToolParams", crate::components::tool_access::toggle_params(STORE))
        .method("toggleSection", toggle_section)
        .method("onToolSearch", crate::components::tool_access::set_search(STORE))
        .method("toolMatch", crate::components::tool_access::tool_match(STORE))
        .method("toolGroupMatch", crate::components::tool_access::group_match(STORE))
        .method("anyToolMatch", crate::components::tool_access::any_match(STORE))
        .method("deps", deps_of)
        .method("addDep", add_dep)
        .method("removeDep", remove_dep)
        .method("moveDep", move_dep)
        .method("setDepRef", set_dep_ref)
        .method("setDepFallback", set_dep_fallback)
        .method("toggleDepOptional", toggle_dep_optional)
        .method("engagementLabel", engagement_label)
        .method("isolationLabel", isolation_label);
    mjs::store(STORE, &d.finish());
}
