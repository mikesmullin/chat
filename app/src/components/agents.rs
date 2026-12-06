use wasm_bindgen::JsValue;

use rustex1_kit::mjs::Def;
use rustex1_kit::{js, mjs};

pub const STORE: &str = "agents";

pub const DEFAULT_ACCENT: &str = "#a78bfa";

pub const DEFAULT_ICON: &str = "robot";

const TOOL_FN_FALLBACK: &str = "one rule per line — `tool` or `tool:command-pattern` (`*` is a wildcard) — empty approves nothing";

fn pick_option(_this: JsValue, args: js_sys::Array) -> JsValue {
    let key = js::arg_str(&args, 0);
    if key == "model" || key == "reasoningEffort" {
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
    "reasoningEffort",
    "allowlist",
    "aliases",
    "accentColor",
    "icon",
    "maxTurns",
    "containerFile",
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
    js::set_str(&d, "mcp", "");
    js::set(&d, "models", &js_sys::Array::new().into());
    d.into()
}

fn load_tool_fns() {
    rustex1_kit::api::get("/api/tool-fns", None, |v| {
        let s = mjs::store_ref(STORE);
        let raw = js::get(&v, "toolFns");
        let fns = if raw.is_undefined() || raw.is_null() {
            js_sys::Array::new()
        } else {
            js_sys::Array::from(&raw)
        };
        js::set(&s, "toolFns", &fns.into());
        update_tool_fn_hint(&s);
        mjs::redraw();
    });
}

fn update_tool_fn_hint(s: &JsValue) {
    let entries = js_sys::Array::from(&js::get(s, "toolFns"));
    if entries.length() == 0 {
        js::set_str(s, "toolFnHint", TOOL_FN_FALLBACK);
        return;
    }
    let text = js::get_str(&js::get(s, "draft"), "mcp");
    let mut selected: Vec<String> = text
        .split('\n')
        .map(|l| l.trim().to_string())
        .filter(|l| !l.is_empty())
        .collect();
    selected.sort();
    selected.dedup();
    let mut out: Vec<String> = Vec::new();
    for i in 0..entries.length() {
        let e = entries.get(i);
        let name = js::get_str(&e, "server");
        let always = js::get_bool(&e, "always");
        if !always && !selected.iter().any(|n| n == &name) {
            continue;
        }
        for f in js_sys::Array::from(&js::get(&e, "fns")).iter() {
            if let Some(t) = f.as_string() {
                out.push(t);
            }
        }
    }
    out.sort();
    out.dedup();
    if out.is_empty() {
        js::set_str(s, "toolFnHint", TOOL_FN_FALLBACK);
        return;
    }
    js::set_str(s, "toolFnHint", &out.join(", "));
}

fn set_mcp(_this: JsValue, args: js_sys::Array) -> JsValue {
    let v = js::arg_str(&args, 0);
    let s = mjs::store_ref(STORE);
    js::set_str(&js::get(&s, "draft"), "mcp", &v);
    update_tool_fn_hint(&s);
    mjs::redraw();
    JsValue::UNDEFINED
}

fn load_agents(_this: JsValue, _args: js_sys::Array) -> JsValue {
    rustex1_kit::api::get("/api/agents", None, |v| {
        let s = mjs::store_ref(STORE);
        js::set(&s, "agents", &js::get(&v, "agents"));
        js::set(&s, "engagements", &js::get(&v, "engagements"));
        js::set(&s, "mcpPresets", &js::get(&v, "mcpPresets"));
        js::set(&s, "isolations", &js::get(&v, "isolations"));
        mjs::redraw();
    });
    load_tool_fns();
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

fn dep_fallbacks(dep: &JsValue) -> String {
    let rows = js_sys::Array::from(&js::get(dep, "fallback"));
    let list: Vec<String> = rows.iter().filter_map(|r| r.as_string()).collect();
    list.join(", ")
}

fn draft_deps(a: &JsValue) -> JsValue {
    let out = js_sys::Array::new();
    for dep in js_sys::Array::from(&js::get(a, "models")).iter() {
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
    let mcp = js_sys::Array::from(&js::get(a, "mcp"));
    let lines: Vec<String> = mcp.iter().filter_map(|x| x.as_string()).collect();
    js::set_str(&d, "mcp", &lines.join("\n"));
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
    crate::components::aside_panels::close();
    js::set_str(&s, "editing", &name);
    js::set(&s, "draft", &to_draft(&a));
    update_tool_fn_hint(&s);
    js::set_bool(&s, "open", true);
    js::set_bool(&s, "creating", false);
    js::set_str(&s, "error", "");
    js::set_str(&s, "saved", "");
    js::set_bool(&mjs::store_ref("home"), "asideOpen", true);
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
        return JsValue::UNDEFINED;
    }
    return select(_this, args);
}

fn new_agent(_this: JsValue, _args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    crate::components::aside_panels::close();
    js::set(&s, "draft", &blank_draft());
    update_tool_fn_hint(&s);
    js::set_str(&s, "editing", "");
    js::set_bool(&s, "open", true);
    js::set_bool(&s, "creating", true);
    js::set_str(&s, "error", "");
    js::set_str(&s, "saved", "");
    js::set_bool(&mjs::store_ref("home"), "asideOpen", true);
    load_agents(JsValue::UNDEFINED, js_sys::Array::new());
    mjs::redraw();
    JsValue::UNDEFINED
}

fn close(_this: JsValue, _args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    js::set_bool(&s, "open", false);
    js::set_str(&s, "editing", "");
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
    let payload = js::obj();
    for f in TEXT_FIELDS {
        js::set_str(&payload, f, draft_text(&draft, f).trim_end());
    }
    js::set_str(&payload, "name", &name);
    js::set_str(&payload, "mcp", &js::get_str(&draft, "mcp"));
    js::set(&payload, "models", &deps_payload(&draft));

    let editing = js::get_str(&s, "editing");
    let url = if editing.is_empty() {
        "/api/agents".to_string()
    } else {
        format!("/api/agents/{editing}")
    };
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
    rustex1_kit::api::get(&format!("/api/agents/{name}"), Some("DELETE"), move |v| {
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
        load_agents(JsValue::UNDEFINED, js_sys::Array::new());
        mjs::redraw();
    });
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
        .val("engagements", &js_sys::Array::new().into())
        .val("mcpPresets", &js_sys::Array::new().into())
        .val("isolations", &js_sys::Array::new().into())
        .val("toolFns", &js_sys::Array::new().into())
        .str("toolFnHint", TOOL_FN_FALLBACK)
        .val("draft", &blank_draft())
        .str("editing", "")
        .bool("open", false)
        .bool("creating", false)
        .bool("saving", false)
        .bool("confirmDelete", false)
        .str("error", "")
        .str("saved", "")
        .method("loadAgents", load_agents)
        .method("select", select)
        .method("toggle", toggle)
        .method("newAgent", new_agent)
        .method("close", close)
        .method("save", save)
        .method("pickOption", pick_option)
        .method("remove", remove)
        .method("setEngagement", set_engagement)
        .method("setIsolation", set_isolation)
        .method("setMcp", set_mcp)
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
