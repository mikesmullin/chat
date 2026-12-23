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
    js::set(&s, "agents", &js_sys::Array::new().into());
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
    let row = js::obj();
    js::set_str(&row, "ref", "");
    js::set(&row, "fallbacks", &js_sys::Array::new().into());
    js::set_bool(&row, "optional", false);
    let models = js_sys::Array::new();
    models.push(&row);
    js::set(&d, "models", &models.into());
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
    if js::get_str(&s0, "kind") != kind {
        js::set(&s0, "agents", &js_sys::Array::new().into());
    }
    js::set_str(&s0, "kind", kind);
    let wanted = kind.to_string();
    let (_, base) = kind_base(&s0);
    let q = crate::api::scope_query();
    let url = if q.is_empty() {
        format!("/api/{base}")
    } else {
        format!("/api/{base}?{q}")
    };
    rustex1_kit::api::get(&url, None, move |v| {
        let s = mjs::store_ref(STORE);
        if js::get_str(&s, "kind") != wanted {
            return;
        }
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

fn dep_fallback_array(dep: &JsValue) -> js_sys::Array {
    let out = js_sys::Array::new();
    let fb = js::get(dep, "fallback");
    if let Some(s) = fb.as_string() {
        for part in s.split(|c| c == ',' || c == '\n') {
            let p = part.trim();
            if !p.is_empty() {
                out.push(&JsValue::from_str(p));
            }
        }
    } else {
        for row in dep_list(&fb).iter() {
            if let Some(s) = row.as_string() {
                let p = s.trim();
                if !p.is_empty() {
                    out.push(&JsValue::from_str(p));
                }
            }
        }
    }
    out
}

fn draft_deps(a: &JsValue) -> JsValue {
    let out = js_sys::Array::new();
    for dep in dep_list(&js::get(a, "models")).iter() {
        let row = js::obj();
        js::set_str(&row, "ref", &dep_text(&dep));
        js::set(&row, "fallbacks", &dep_fallback_array(&dep).into());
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
        let fbs = js_sys::Array::new();
        let raw_fb = js::get(&row, "fallbacks");
        if js_sys::Array::is_array(&raw_fb) {
            for f in js_sys::Array::from(&raw_fb).iter() {
                let s = f.as_string().unwrap_or_default();
                let p = s.trim();
                if !p.is_empty() {
                    fbs.push(&JsValue::from_str(p));
                }
            }
        }
        let optional = js::get_bool(&row, "optional");
        if fbs.length() == 0 && !optional {
            out.push(&JsValue::from_str(&reference));
            continue;
        }
        let dep = js::obj();
        js::set_str(&dep, "ref", &reference);
        js::set(&dep, "fallback", &fbs.into());
        js::set_bool(&dep, "optional", optional);
        out.push(&dep);
    }
    out.into()
}

fn sync_default_model(draft: &JsValue) {
    let rows = js_sys::Array::from(&js::get(draft, "models"));
    let first = rows.get(0);
    let reference = if first.is_string() {
        first.as_string().unwrap_or_default()
    } else {
        js::get_str(&first, "ref")
    };
    js::set_str(draft, "model", &reference);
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
    js::set(&row, "fallbacks", &js_sys::Array::new().into());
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

fn touch_deps(s: &JsValue) {
    let draft = js::get(s, "draft");
    let rows = js_sys::Array::from(&js::get(&draft, "models"));
    let out = js_sys::Array::new();
    for r in rows.iter() {
        out.push(&r);
    }
    js::set(&draft, "models", &out.into());
    js::set_str(s, "saved", "");
    mjs::redraw();
}

fn add_fallback(_this: JsValue, args: js_sys::Array) -> JsValue {
    let index = js::arg_num(&args, 0, -1.0) as i64;
    let s = mjs::store_ref(STORE);
    let Some(row) = dep_row(&s, index.max(0) as usize) else {
        return JsValue::UNDEFINED;
    };
    let fb = js::get(&row, "fallbacks");
    let arr = if js_sys::Array::is_array(&fb) {
        js_sys::Array::from(&fb)
    } else {
        js_sys::Array::new()
    };
    arr.push(&JsValue::from_str(""));
    js::set(&row, "fallbacks", &arr.into());
    touch_deps(&s);
    JsValue::UNDEFINED
}

fn write_model_ref(s: &JsValue, i: i64, fi: i64, value: &str) -> bool {
    let Some(row) = dep_row(s, i.max(0) as usize) else {
        return false;
    };
    if fi < 0 {
        js::set_str(&row, "ref", value);
        return true;
    }
    let fb = js::get(&row, "fallbacks");
    if !js_sys::Array::is_array(&fb) {
        return false;
    }
    let arr = js_sys::Array::from(&fb);
    if (fi as u32) >= arr.length() {
        return false;
    }
    arr.set(fi as u32, JsValue::from_str(value));
    js::set(&row, "fallbacks", &arr.into());
    true
}

fn set_fallback_ref(_this: JsValue, args: js_sys::Array) -> JsValue {
    let i = js::arg_num(&args, 0, -1.0) as i64;
    let fi = js::arg_num(&args, 1, -1.0) as i64;
    let value = js::arg_str(&args, 2);
    let s = mjs::store_ref(STORE);
    if write_model_ref(&s, i, fi, &value) {
        touch_deps(&s);
    }
    JsValue::UNDEFINED
}

fn remove_fallback(_this: JsValue, args: js_sys::Array) -> JsValue {
    let i = js::arg_num(&args, 0, -1.0) as i64;
    let fi = js::arg_num(&args, 1, -1.0) as i64;
    let s = mjs::store_ref(STORE);
    let Some(row) = dep_row(&s, i.max(0) as usize) else {
        return JsValue::UNDEFINED;
    };
    let fb = js::get(&row, "fallbacks");
    if !js_sys::Array::is_array(&fb) {
        return JsValue::UNDEFINED;
    }
    let arr = js_sys::Array::from(&fb);
    let kept = js_sys::Array::new();
    for (idx, f) in arr.iter().enumerate() {
        if idx as i64 != fi {
            kept.push(&f);
        }
    }
    js::set(&row, "fallbacks", &kept.into());
    touch_deps(&s);
    JsValue::UNDEFINED
}

fn move_dep_to(_this: JsValue, args: js_sys::Array) -> JsValue {
    let from = js::arg_num(&args, 0, -1.0) as i64;
    let to = js::arg_num(&args, 1, -1.0) as i64;
    let s = mjs::store_ref(STORE);
    let draft = js::get(&s, "draft");
    let rows = js_sys::Array::from(&js::get(&draft, "models"));
    let n = rows.length() as i64;
    if from < 0 || from >= n || to < 0 || to >= n || from == to {
        return JsValue::UNDEFINED;
    }
    let mut order: Vec<JsValue> = rows.iter().collect();
    let item = order.remove(from as usize);
    order.insert(to as usize, item);
    let out = js_sys::Array::new();
    for row in order {
        out.push(&row);
    }
    set_deps(&s, out);
    JsValue::UNDEFINED
}

fn remove_drag_ghost() {
    if let Some(g) = js::query(".ae-drag-ghost") {
        let parent = js::get(&g, "parentNode");
        if !parent.is_null() && !parent.is_undefined() {
            let _ = js::call(&parent, "removeChild", &[g]);
        }
    }
}

fn drag_start(_this: JsValue, args: js_sys::Array) -> JsValue {
    let ev = js::arg(&args, 0);
    let index = js::arg_num(&args, 1, -1.0);
    let dt = js::get(&ev, "dataTransfer");
    let target = js::get(&ev, "target");
    let item = js::call(&target, "closest", &[JsValue::from_str(".ae-model-item")]);
    let row = if item.is_null() || item.is_undefined() {
        target.clone()
    } else {
        js::call(
            &item,
            "querySelector",
            &[JsValue::from_str(".ae-model-row:not(.is-fallback)")],
        )
    };
    remove_drag_ghost();
    let ghost = if !row.is_null() && !row.is_undefined() {
        let doc = js::document();
        let ghost = js::call(&doc, "createElement", &[JsValue::from_str("div")]);
        js::set_str(&ghost, "className", "ae-drag-ghost");
        let row_input = js::call(&row, "querySelector", &[JsValue::from_str(".ae-combo-input")]);
        let text = js::get_str(&row_input, "value");
        js::set_str(&ghost, "textContent", &text);
        let combo = js::call(&row, "querySelector", &[JsValue::from_str(".ae-combo")]);
        if !combo.is_null() && !combo.is_undefined() {
            let crect = js::call(&combo, "getBoundingClientRect", &[]);
            let cw = js::get_num(&crect, "width");
            if cw > 0.0 {
                let style = js::get(&ghost, "style");
                js::set_str(&style, "width", &format!("{:.0}px", cw));
            }
        }
        let body = js::get(&doc, "body");
        js::call(&body, "appendChild", &[ghost.clone()]);
        let rect = js::call(&row, "getBoundingClientRect", &[]);
        let cx = js::get_num(&ev, "clientX");
        let cy = js::get_num(&ev, "clientY");
        let offx = (cx - js::get_num(&rect, "left")).max(0.0);
        let offy = (cy - js::get_num(&rect, "top")).max(0.0);
        if !dt.is_undefined() && !dt.is_null() {
            let _ = js::call(
                &dt,
                "setDragImage",
                &[ghost.clone(), JsValue::from_f64(offx), JsValue::from_f64(offy)],
            );
        }
        Some(ghost)
    } else {
        None
    };
    let _ = ghost;
    if !dt.is_undefined() && !dt.is_null() {
        let _ = js::call(
            &dt,
            "setData",
            &[JsValue::from_str("text/plain"), JsValue::from_str(&format!("{index}"))],
        );
        js::set_str(&dt, "effectAllowed", "move");
    }
    let s = mjs::store_ref(STORE);
    js::set_num(&s, "dragIndex", index);
    js::set_num(&s, "dropTarget", -1.0);
    js::set_bool(&s, "dropBefore", false);
    mjs::redraw();
    JsValue::UNDEFINED
}

fn drag_over(_this: JsValue, args: js_sys::Array) -> JsValue {
    let ev = js::arg(&args, 0);
    let i = js::arg_num(&args, 1, -1.0) as i64;
    let s = mjs::store_ref(STORE);
    if js::get_num(&s, "dragIndex") < 0.0 {
        return JsValue::UNDEFINED;
    }
    let _ = js::call(&ev, "preventDefault", &[]);
    let cur = js::get(&ev, "currentTarget");
    let row = if cur.is_null() || cur.is_undefined() {
        js::get(&ev, "target")
    } else {
        js::call(
            &cur,
            "querySelector",
            &[JsValue::from_str(".ae-model-row:not(.is-fallback)")],
        )
    };
    if row.is_null() || row.is_undefined() {
        return JsValue::UNDEFINED;
    }
    let rect = js::call(&row, "getBoundingClientRect", &[]);
    let y = js::get_num(&ev, "clientY");
    let mid = js::get_num(&rect, "top") + js::get_num(&rect, "height") / 2.0;
    let before = y < mid;
    let prev_t = js::get_num(&s, "dropTarget") as i64;
    let prev_b = js::get_bool(&s, "dropBefore");
    if prev_t != i || prev_b != before {
        js::set_num(&s, "dropTarget", i as f64);
        js::set_bool(&s, "dropBefore", before);
        mjs::redraw();
    }
    JsValue::UNDEFINED
}

fn list_drop_target(ev: &JsValue) -> Option<(i64, bool)> {
    let cur = js::get(ev, "currentTarget");
    let items = js::call(
        &cur,
        "querySelectorAll",
        &[JsValue::from_str(".ae-model-item")],
    );
    let len = js::get_num(&items, "length") as i64;
    if len == 0 {
        return None;
    }
    let y = js::get_num(ev, "clientY");
    let mut target = len - 1;
    let mut before = false;
    for idx in 0..len {
        let item = js::call(&items, "item", &[JsValue::from_f64(idx as f64)]);
        let row = js::call(
            &item,
            "querySelector",
            &[JsValue::from_str(".ae-model-row:not(.is-fallback)")],
        );
        if row.is_null() || row.is_undefined() {
            continue;
        }
        let rect = js::call(&row, "getBoundingClientRect", &[]);
        let mid = js::get_num(&rect, "top") + js::get_num(&rect, "height") / 2.0;
        if y < mid {
            target = idx;
            before = true;
            break;
        }
        target = idx;
        before = false;
    }
    Some((target, before))
}

fn drag_over_list(_this: JsValue, args: js_sys::Array) -> JsValue {
    let ev = js::arg(&args, 0);
    let s = mjs::store_ref(STORE);
    if js::get_num(&s, "dragIndex") < 0.0 {
        return JsValue::UNDEFINED;
    }
    let _ = js::call(&ev, "preventDefault", &[]);
    let Some((target, before)) = list_drop_target(&ev) else {
        return JsValue::UNDEFINED;
    };
    let prev_t = js::get_num(&s, "dropTarget") as i64;
    let prev_b = js::get_bool(&s, "dropBefore");
    if prev_t != target || prev_b != before {
        js::set_num(&s, "dropTarget", target as f64);
        js::set_bool(&s, "dropBefore", before);
        mjs::redraw();
    }
    JsValue::UNDEFINED
}

fn apply_drop(s: &JsValue, target: i64, before: bool) {
    let from = js::get_num(s, "dragIndex") as i64;
    js::set_num(s, "dragIndex", -1.0);
    js::set_num(s, "dropTarget", -1.0);
    js::set_bool(s, "dropBefore", false);
    remove_drag_ghost();
    if from >= 0 && target >= 0 && from != target {
        let draft = js::get(s, "draft");
        let rows = js_sys::Array::from(&js::get(&draft, "models"));
        let n = rows.length() as i64;
        if from < n && target < n {
            let mut order: Vec<JsValue> = rows.iter().collect();
            let item = order.remove(from as usize);
            let mut insert_at = if from < target { target - 1 } else { target };
            if !before {
                insert_at += 1;
            }
            let len = order.len() as i64;
            let pos = insert_at.clamp(0, len) as usize;
            order.insert(pos, item);
            let out = js_sys::Array::new();
            for row in order {
                out.push(&row);
            }
            set_deps(s, out);
            return;
        }
    }
    mjs::redraw();
}

fn drop_list(_this: JsValue, args: js_sys::Array) -> JsValue {
    let ev = js::arg(&args, 0);
    let _ = js::call(&ev, "preventDefault", &[]);
    let s = mjs::store_ref(STORE);
    if let Some((target, before)) = list_drop_target(&ev) {
        apply_drop(&s, target, before);
    } else {
        js::set_num(&s, "dragIndex", -1.0);
        js::set_num(&s, "dropTarget", -1.0);
        js::set_bool(&s, "dropBefore", false);
        remove_drag_ghost();
        mjs::redraw();
    }
    JsValue::UNDEFINED
}

fn drag_end(_this: JsValue, _args: js_sys::Array) -> JsValue {
    remove_drag_ghost();
    let s = mjs::store_ref(STORE);
    js::set_num(&s, "dragIndex", -1.0);
    js::set_num(&s, "dropTarget", -1.0);
    js::set_bool(&s, "dropBefore", false);
    mjs::redraw();
    JsValue::UNDEFINED
}

fn drop_dep(_this: JsValue, args: js_sys::Array) -> JsValue {
    let ev = js::arg(&args, 0);
    let _ = js::call(&ev, "preventDefault", &[]);
    let target = js::arg_num(&args, 1, -1.0) as i64;
    let s = mjs::store_ref(STORE);
    let from = js::get_num(&s, "dragIndex") as i64;
    let before = js::get_bool(&s, "dropBefore");
    js::set_num(&s, "dragIndex", -1.0);
    js::set_num(&s, "dropTarget", -1.0);
    js::set_bool(&s, "dropBefore", false);
    remove_drag_ghost();
    if from >= 0 && target >= 0 && from != target {
        let draft = js::get(&s, "draft");
        let rows = js_sys::Array::from(&js::get(&draft, "models"));
        let n = rows.length() as i64;
        if from < n && target < n {
            let mut order: Vec<JsValue> = rows.iter().collect();
            let item = order.remove(from as usize);
            let mut insert_at = if from < target { target - 1 } else { target };
            if !before {
                insert_at += 1;
            }
            let len = order.len() as i64;
            let pos = insert_at.clamp(0, len) as usize;
            order.insert(pos, item);
            let out = js_sys::Array::new();
            for row in order {
                out.push(&row);
            }
            set_deps(&s, out);
            return JsValue::UNDEFINED;
        }
    }
    mjs::redraw();
    JsValue::UNDEFINED
}

fn combo_key_for(i: i64, fi: i64) -> String {
    if fi < 0 { format!("m{i}") } else { format!("f{i}-{fi}") }
}

fn combo_open_at(_this: JsValue, args: js_sys::Array) -> JsValue {
    let i = js::arg_num(&args, 0, -1.0) as i64;
    let fi = js::arg_num(&args, 1, -1.0) as i64;
    let key = combo_key_for(i, fi);
    let s = mjs::store_ref(STORE);
    if js::get_str(&s, "comboOpen") != key {
        js::set_str(&s, "comboOpen", &key);
        js::set_str(&s, "comboQuery", "");
        js::set_num(&s, "comboActive", 0.0);
        mjs::redraw();
    }
    JsValue::UNDEFINED
}

fn combo_close(_this: JsValue, _args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    js::set_str(&s, "comboOpen", "");
    js::set_str(&s, "comboQuery", "");
    mjs::redraw();
    JsValue::UNDEFINED
}

fn combo_close_if(_this: JsValue, args: js_sys::Array) -> JsValue {
    let key = js::arg_str(&args, 0);
    let s = mjs::store_ref(STORE);
    if js::get_str(&s, "comboOpen") == key {
        js::set_str(&s, "comboOpen", "");
        js::set_str(&s, "comboQuery", "");
        mjs::redraw();
    }
    JsValue::UNDEFINED
}

fn combo_matches(name: &str, q: &str) -> bool {
    let query = q.trim().to_lowercase();
    if query.is_empty() {
        return true;
    }
    let hay = name.to_lowercase();
    // `*type*` semantics: every typed fragment may appear anywhere in the
    // option (fragments split on whitespace and literal `*` wildcards).
    let tokens: Vec<&str> = query
        .split(|c: char| c.is_whitespace() || c == '*')
        .filter(|t| !t.is_empty())
        .collect();
    if tokens.is_empty() {
        return true;
    }
    tokens.iter().all(|t| hay.contains(t))
}

fn combo_filtered_list(q: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    if combo_matches("default", q) {
        out.push("default".to_string());
    }
    let live = mjs::store_ref("live");
    let models = js::get(&live, "models");
    if js_sys::Array::is_array(&models) {
        for m in js_sys::Array::from(&models).iter() {
            if let Some(name) = m.as_string() {
                if name != "default" && combo_matches(&name, q) {
                    out.push(name);
                }
            }
        }
    }
    out
}

fn model_tags(_this: JsValue, args: js_sys::Array) -> JsValue {
    let model = js::arg_str(&args, 0);
    let out = js_sys::Array::new();
    for tag in [
        ("llm", "LLM"),
        ("vlm", "VLM"),
        ("jev", "JEV"),
    ] {
        let live = mjs::store_ref("live");
        let specs = js::get(&live, "specializations");
        let entry = js::get(&specs, &model);
        if !entry.is_undefined() && !entry.is_null() {
            if js::get_bool(&entry, tag.0) {
                out.push(&JsValue::from_str(tag.1));
            }
        }
    }
    out.into()
}

fn combo_chars(_this: JsValue, _args: js_sys::Array) -> JsValue {
    let live = mjs::store_ref("live");
    let models = js::get(&live, "models");
    let mut max = 16usize;
    if js_sys::Array::is_array(&models) {
        for m in js_sys::Array::from(&models).iter() {
            if let Some(s) = m.as_string() {
                let len = s.chars().count();
                if len > max {
                    max = len;
                }
            }
        }
    }
    JsValue::from_f64((max + 1) as f64)
}

fn combo_filtered(_this: JsValue, _args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    let q = js::get_str(&s, "comboQuery").trim().to_lowercase();
    let out = js_sys::Array::new();
    for m in combo_filtered_list(&q) {
        out.push(&JsValue::from_str(&m));
    }
    out.into()
}

fn combo_input(_this: JsValue, args: js_sys::Array) -> JsValue {
    let ev = js::arg(&args, 0);
    let target = js::get(&ev, "target");
    let value = js::get_str(&target, "value");
    let i = js::arg_num(&args, 1, -1.0) as i64;
    let fi = js::arg_num(&args, 2, -1.0) as i64;
    let s = mjs::store_ref(STORE);
    js::set_str(&s, "comboQuery", &value);
    js::set_num(&s, "comboActive", 0.0);
    write_model_ref(&s, i, fi, &value);
    js::set_str(&s, "saved", "");
    mjs::redraw();
    JsValue::UNDEFINED
}

fn combo_pick(_this: JsValue, args: js_sys::Array) -> JsValue {
    let value = js::arg_str(&args, 0);
    let i = js::arg_num(&args, 1, -1.0) as i64;
    let fi = js::arg_num(&args, 2, -1.0) as i64;
    let s = mjs::store_ref(STORE);
    write_model_ref(&s, i, fi, &value);
    js::set_str(&s, "comboOpen", "");
    js::set_str(&s, "comboQuery", "");
    js::set_str(&s, "saved", "");
    mjs::redraw();
    JsValue::UNDEFINED
}

fn combo_key(_this: JsValue, args: js_sys::Array) -> JsValue {
    let ev = js::arg(&args, 0);
    let key = js::get_str(&ev, "key");
    let i = js::arg_num(&args, 1, -1.0) as i64;
    let fi = js::arg_num(&args, 2, -1.0) as i64;
    let s = mjs::store_ref(STORE);
    match key.as_str() {
        "ArrowDown" | "ArrowUp" => {
            let _ = js::call(&ev, "preventDefault", &[]);
            let q = js::get_str(&s, "comboQuery").trim().to_lowercase();
            let n = combo_filtered_list(&q).len() as i64;
            if n > 0 {
                let cur = js::get_num(&s, "comboActive") as i64;
                let next = if key == "ArrowDown" {
                    if cur + 1 >= n { 0 } else { cur + 1 }
                } else if cur <= 0 {
                    n - 1
                } else {
                    cur - 1
                };
                js::set_num(&s, "comboActive", next as f64);
                mjs::redraw();
            }
        }
        "Enter" => {
            let _ = js::call(&ev, "preventDefault", &[]);
            let q = js::get_str(&s, "comboQuery").trim().to_lowercase();
            let list = combo_filtered_list(&q);
            if !list.is_empty() {
                let idx = (js::get_num(&s, "comboActive") as usize).min(list.len() - 1);
                write_model_ref(&s, i, fi, &list[idx]);
            }
            js::set_str(&s, "comboOpen", "");
            js::set_str(&s, "comboQuery", "");
            js::set_str(&s, "saved", "");
            mjs::redraw();
        }
        "Escape" => {
            js::set_str(&s, "comboOpen", "");
            js::set_str(&s, "comboQuery", "");
            mjs::redraw();
        }
        _ => {}
    }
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
    let mut deps = js_sys::Array::from(&draft_deps(a));
    if deps.length() == 0 {
        let primary = js::get_str(a, "model");
        if !primary.trim().is_empty() {
            let row = js::obj();
            js::set_str(&row, "ref", &primary);
            js::set(&row, "fallbacks", &js_sys::Array::new().into());
            js::set_bool(&row, "optional", false);
            deps.push(&row);
        }
    }
    if deps.length() == 0 {
        // A worker with no models (it inherits the factory default) still needs
        // one row: the add-model button lives inside the first row, so an empty
        // list renders a dead end with no way to add one.
        let row = js::obj();
        js::set_str(&row, "ref", "");
        js::set(&row, "fallbacks", &js_sys::Array::new().into());
        js::set_bool(&row, "optional", false);
        deps.push(&row);
    }
    js::set(&d, "models", &deps.into());
    sync_default_model(&d);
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

pub fn open_editor(name: &str) {
    let name = name.trim();
    if name.is_empty() {
        return;
    }
    if mjs::has_store("home") {
        let _ = js::call(
            &mjs::store_ref("home"),
            "setPrimary",
            &[JsValue::from_str("agents")],
        );
    }
    let s = mjs::store_ref(STORE);
    if js::get_str(&s, "kind") != KIND_AGENT {
        js::call(&s, "useKind", &[JsValue::from_str(KIND_AGENT)]);
    }
    let list = js_sys::Array::from(&js::get(&s, "agents"));
    let found = list.iter().any(|a| js::get_str(&a, "name") == name);
    if found {
        js::call(&s, "select", &[JsValue::from_str(name)]);
        return;
    }
    let path = edit_route(&s, Some(name));
    set_route(&path);
    js::call(&s, "loadAgents", &[]);
    mjs::redraw();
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
    let models_payload = deps_payload(&draft);
    let dep_rows = js_sys::Array::from(&js::get(&draft, "models"));
    let first_ref = if dep_rows.length() > 0 {
        js::get_str(&dep_rows.get(0), "ref").trim().to_string()
    } else {
        String::new()
    };
    if first_ref.is_empty() {
        crate::components::validation_info::note("agents", "error", "Choose a model");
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
    js::set_str(&payload, "model", &first_ref);
    js::set(&payload, "toolAcl", &js::get(&s, "toolAcl"));
    js::set(&payload, "models", &models_payload);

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

fn next_agent(_this: JsValue, _args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    let names: Vec<String> = js_sys::Array::from(&js::get(&s, "agents"))
        .iter()
        .map(|a| js::get_str(&a, "name"))
        .filter(|n| !n.is_empty())
        .collect();
    if names.is_empty() {
        return JsValue::UNDEFINED;
    }
    let cur = js::get_str(&s, "editing");
    let mut idx = names.len();
    for (i, n) in names.iter().enumerate() {
        if n.as_str() == cur.as_str() {
            idx = i;
            break;
        }
    }
    let next = names[(idx + 1) % names.len()].clone();
    select(_this, js_sys::Array::of1(&JsValue::from_str(&next)));
    JsValue::UNDEFINED
}

fn prev_agent(_this: JsValue, _args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    let names: Vec<String> = js_sys::Array::from(&js::get(&s, "agents"))
        .iter()
        .map(|a| js::get_str(&a, "name"))
        .filter(|n| !n.is_empty())
        .collect();
    if names.is_empty() {
        return JsValue::UNDEFINED;
    }
    let cur = js::get_str(&s, "editing");
    let mut idx = names.len();
    for (i, n) in names.iter().enumerate() {
        if n.as_str() == cur.as_str() {
            idx = i;
            break;
        }
    }
    let next = names[(idx + names.len() - 1) % names.len()].clone();
    select(_this, js_sys::Array::of1(&JsValue::from_str(&next)));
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

fn pick_icon(_this: JsValue, args: js_sys::Array) -> JsValue {
    let name = js::arg_str(&args, 0);
    let s = mjs::store_ref(STORE);
    js::set_str(&js::get(&s, "draft"), "icon", &name);
    js::set_str(&mjs::store_ref("dropdown"), "open", "");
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
        "host" => "runs insecurely with full access to your machine",
        "sandbox" => "runs safely inside a container",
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
        .str("comboOpen", "")
        .str("comboQuery", "")
        .num("comboActive", 0.0)
        .num("dragIndex", -1.0)
        .num("dropTarget", -1.0)
        .bool("dropBefore", false)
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
        .method("pickIcon", pick_icon)
        .method("nextAgent", next_agent)
        .method("prevAgent", prev_agent)
        .method("onToolSearch", crate::components::tool_access::set_search(STORE))
        .method("toolMatch", crate::components::tool_access::tool_match(STORE))
        .method("toolGroupMatch", crate::components::tool_access::group_match(STORE))
        .method("anyToolMatch", crate::components::tool_access::any_match(STORE))
        .method("deps", deps_of)
        .method("addDep", add_dep)
        .method("removeDep", remove_dep)
        .method("moveDep", move_dep)
        .method("moveDepTo", move_dep_to)
        .method("setDepRef", set_dep_ref)
        .method("setDepFallback", set_dep_fallback)
        .method("toggleDepOptional", toggle_dep_optional)
        .method("addFallback", add_fallback)
        .method("setFallbackRef", set_fallback_ref)
        .method("removeFallback", remove_fallback)
        .method("dragStart", drag_start)
        .method("dragOver", drag_over)
        .method("dragOverList", drag_over_list)
        .method("dropList", drop_list)
        .method("dragEnd", drag_end)
        .method("dropDep", drop_dep)
        .method("comboOpenAt", combo_open_at)
        .method("comboClose", combo_close)
        .method("comboCloseIf", combo_close_if)
        .method("comboFiltered", combo_filtered)
        .method("comboChars", combo_chars)
        .method("modelTags", model_tags)
        .method("comboInput", combo_input)
        .method("comboPick", combo_pick)
        .method("comboKey", combo_key)
        .method("engagementLabel", engagement_label)
        .method("isolationLabel", isolation_label);
    mjs::store(STORE, &d.finish());
}
