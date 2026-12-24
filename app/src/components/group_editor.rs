use wasm_bindgen::JsValue;
use rustex1_kit::h::{lit, m, Node};
use rustex1_kit::{js, mjs};
use rustex1_kit::mjs::Def;
use crate::components::{form_toolbar, page, session_editor, validation_info};

const ST: &str = "$store.groupDraft";

pub fn panel(st: &str) -> Node {
    let field = session_editor::field;
    m("div").class("agent-editor session-editor").show(&format!("{ST}.open")).init("$store.routeUi.loadOptions()").kids(vec![
        form_toolbar::bar(vec![
            form_toolbar::tool_save("'Save'", "groupDraft", &format!("{ST}.save()")),
            form_toolbar::tool(
                &format!("({ST}.confirmDelete ? 'Really delete group?' : 'Delete')"),
                "trash",
                &format!("{ST}.remove()"),
            )
            .class("ae-tool danger")
            .bind("class", &format!("({ST}.confirmDelete ? ' is-confirm' : '')")),
        ]),
        page::title("Edit group", "folder-open").kids(vec![
            page::action("New Group", "folder-plus", "", "Create a new project group")
                .on("click", &format!("{st}.createTarget('project')")),
            page::action("New chat", "plus", "primary", "Start a new chat session")
                .on("click", &format!("{st}.newSession()")),
        ]),
        m("div").class("ae-field").kids(vec![
            m("label").class("ae-label").kids(vec![m("span").child(lit("Name"))]),
            m("span").class("tform-value").kids(vec![
                m("i").class("ph ph-folder-open tform-value-icon"),
                m("span").text(&format!("({ST}.name)")),
            ]),
        ]),
        validation_info::error(&format!(
            "({ST}.messageTone === 'error' ? {ST}.message : '')"
        )),
        field("Purpose", "", &format!("{ST}.purpose"), "", 0),
        m("div").class("ae-field").kids(vec![
            m("label").class("ae-label").child(m("span").child(lit("Notes"))),
            crate::components::auto_textarea::auto_textarea(
                &format!("{ST}.notes"),
                "",
                4,
                "var(--mono, monospace)",
            ),
        ]),
        m("div").class("ae-field").kids(vec![
            m("label").class("ae-label").kids(vec![
                m("span").child(lit("Soul")),
                m("span")
                    .class("hint")
                    .child(lit("appended to each agent")),
            ]),
            crate::components::auto_textarea::auto_textarea(
                &format!("{ST}.soul"),
                "",
                4,
                "var(--mono, monospace)",
            ),
        ]),
        m("div").class("ae-field").kids(vec![
            m("label").class("ae-label").child(m("span").child(lit("Routing"))),
            session_editor::routing_modes(ST),
            m("p").class("ae-mode-note").text(&format!("{ST}.routingNote()")),
        ]),
        crate::components::routing_fields::participants_field(
            ST,
            &format!("{ST}.participants"),
            "gp",
        ),
        crate::components::routing_fields::lead_field(
            ST,
            &format!("{ST}.leadAgent"),
            "gl",
        ),
        m("div").class("ae-field").kids(vec![
            m("label").class("ae-label").kids(vec![
                m("span").child(lit("Memory budget")),
                m("span")
                    .class("hint")
                    .child(lit("bytes before a thread is summarised")),
            ]),
            m("input")
                .class("ae-num")
                .attr("type", "number")
                .attr("min", "0")
                .attr("step", "1")
                .model(&format!("{ST}.memoryHigh")),
        ]),
        field(
            "Workspace root",
            "optional — absolute path; blank falls back to the project root",
            &format!("{ST}.workspaceRoot"),
            "",
            0,
        ),
        m("div").class("se-worktree").kids(session_editor::worktree_config(st, ST)),
    ])
}

pub fn demo() -> Node {
    m("div").init("$store.groupDraft.seed('psicom/chat', $store.samples); $store.groupDraft.open = true").child(panel(crate::components::samples::EXPR))
}

fn toggle_worktree(_this: JsValue, _args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(ST);
    js::set_bool(&s, "worktreeEnabled", !js::get_bool(&s, "worktreeEnabled"));
    mjs::redraw();
    JsValue::UNDEFINED
}

fn seed(_this: JsValue, args: js_sys::Array) -> JsValue {
    let name = js::arg_str(&args, 0);
    let source = args.get(1);
    let draft = mjs::store_ref("groupDraft");
    js::set_str(&draft, "name", &name);
    let from = args.get(2).as_string().unwrap_or_else(|| "samples".to_string());
    js::set_str(&draft, "from", &from);
    let mut props = js::obj().into();
    let mut found = false;
    for row in js_sys::Array::from(&js::get(&source, "projects")).iter() {
        if js::get_str(&row, "name") == name {
            props = js::get(&row, "props");
            found = true;
            break;
        }
    }
    js::set_bool(&draft, "hydrated", found);
    for key in ["purpose", "notes", "workspaceRoot", "soul"] { js::set_str(&draft, key, &js::get_str(&props, key)); }
    let routing = js::get_str(&props, "routing");
    let routing = if routing.is_empty() { "everyone".to_string() } else { routing };
    js::set_str(&draft, "routing", &routing);
    js::set_str(&draft, "leadAgent", &js::get_str(&props, "lead"));
    js::set_str(&draft, "leadReasoning", "");
    let list = js_sys::Array::new();
    let parts = js::get(&props, "participants");
    if js_sys::Array::is_array(&parts) {
        for item in js_sys::Array::from(&parts).iter() {
            let kind = js::get_str(&item, "kind");
            let handle = js::get_str(&item, "handle");
            if handle.is_empty() { continue; }
            let row = js::obj();
            js::set_str(&row, "kind", if kind.is_empty() { "agent" } else { &kind });
            js::set_str(&row, "handle", &handle);
            list.push(&row);
        }
    } else {
        let legacy = js::get(&props, "agents");
        if js_sys::Array::is_array(&legacy) {
            for item in js_sys::Array::from(&legacy).iter() {
                let name = item.as_string().unwrap_or_default();
                let name = name.trim().trim_start_matches('@').to_string();
                if name.is_empty() { continue; }
                let row = js::obj();
                js::set_str(&row, "kind", "agent");
                js::set_str(&row, "handle", &name);
                list.push(&row);
            }
        }
    }
    js::set(&draft, "participants", &list.into());
    let n = js::get(&props, "memoryHigh");
    js::set_str(&draft, "memoryHigh", &n.as_f64().map(|n| n.to_string()).unwrap_or_default());
    let wt = js::get(&props, "worktree");
    js::set_bool(&draft, "worktreeEnabled", wt.is_object());
    for (key, field) in [("repoId", "worktreeRepoId"), ("branchPattern", "worktreeBranchPattern"), ("pathPattern", "worktreePathPattern")] { js::set_str(&draft, field, &js::get_str(&wt, key)); }
    js::set_str(&draft, "message", "");
    js::set_bool(&draft, "confirmDelete", false);
    JsValue::UNDEFINED
}

pub fn open_folder(_this: JsValue, args: js_sys::Array) -> JsValue {
    let kind = js::arg_str(&args, 0);
    let name = js::arg_str(&args, 1);
    if kind == "unfiled" {
        js::call(&mjs::store_ref("ptree"), "toggle", &[JsValue::from_str(&name)]);
        return JsValue::UNDEFINED;
    }
    let allowed = js::call(&mjs::store_ref("ident"), "can", &[JsValue::from_str("project.create")]);
    if allowed.as_bool() != Some(true) { return JsValue::UNDEFINED; }
    let forward = js_sys::Array::new();
    forward.push(&JsValue::from_str(&name));
    forward.push(&args.get(2));
    open(JsValue::UNDEFINED, forward)
}

pub fn deselect() {
    let draft = mjs::store_ref("groupDraft");
    js::set_bool(&draft, "open", false);
    js::set_bool(&draft, "confirmDelete", false);
    let live = mjs::store_ref("live");
    js::set_str(&live, "activeProject", "");
    clear_group_url();
}

fn current_path() -> String {
    js::get_str(&js::get(&js::global(), "location"), "pathname")
}

// Keep the URL in sync with the editor: /sessions/group/<name> while open,
// back to /sessions/ once closed. Guarded so a navigation that is already
// driving the URL (apply_uri / open_item) doesn't push a duplicate entry.
fn set_group_url(name: &str) {
    let enc = js_sys::encode_uri_component(name).as_string().unwrap_or_default();
    let target = format!("/sessions/group/{enc}");
    if current_path() != target {
        mjs::router_set(&target);
    }
}

fn clear_group_url() {
    if current_path().starts_with("/sessions/group/") {
        mjs::router_set("/sessions/");
    }
}

pub fn open(_this: JsValue, args: js_sys::Array) -> JsValue {
    let name = js::arg_str(&args, 0);
    if name.is_empty() { return JsValue::UNDEFINED; }
    let source_name = args.get(1).as_string().unwrap_or_else(|| "live".into());
    let live = mjs::store_ref(&source_name);
    let draft = mjs::store_ref("groupDraft");
    if js::get_str(&live, "activeProject") == name && js::get_bool(&draft, "open") {
        deselect();
        crate::components::aside_panels::close();
    } else {
        js::set_str(&live, "activeProject", &name);
        if mjs::has_store("ptree") {
            js::set(&mjs::store_ref("ptree"), "selected", &js_sys::Array::new().into());
        }
        js::call(&draft, "seed", &[JsValue::from_str(&name), live, JsValue::from_str(&source_name)]);
        crate::components::aside_panels::close();
        js::set_bool(&draft, "open", true);
        set_group_url(&name);
    }
    mjs::redraw();
    JsValue::UNDEFINED
}

fn set_routing(_this: JsValue, args: js_sys::Array) -> JsValue {
    js::set_str(&mjs::store_ref("groupDraft"), "routing", &js::arg_str(&args, 0));
    mjs::redraw();
    JsValue::UNDEFINED
}

fn routing_note(_this: JsValue, _args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref("groupDraft");
    JsValue::from_str(session_editor::routing_note_text(&js::get_str(&s, "routing")))
}

fn pick_repo(_this: JsValue, args: js_sys::Array) -> JsValue {
    let draft = mjs::store_ref("groupDraft");
    let id = js::arg_str(&args, 0);
    js::set_str(&draft, "worktreeRepoId", &id);
    if !id.is_empty() && js::get_str(&draft, "worktreeBranchPattern").is_empty() {
        js::set_str(&draft, "worktreeBranchPattern", "wt/{{hex}}");
    }
    js::call(&mjs::store_ref("dropdown"), "closeIf", &[JsValue::from_str("repo")]);
    mjs::redraw();
    JsValue::UNDEFINED
}

fn save(_this: JsValue, _args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref("groupDraft");
    if js::get_str(&s, "from") == "samples" {
        js::set_str(&s, "messageTone", "ok");
        js::set_str(&s, "message", "Sample saved");
        crate::components::form_toolbar::saved_flash("groupDraft");
        mjs::redraw();
        return JsValue::UNDEFINED;
    }
    let payload = js::obj();
    js::set_str(&payload, "name", &js::get_str(&s, "name"));
    let patch = js::obj();
    for key in ["purpose", "notes", "workspaceRoot", "soul"] { js::set_str(&patch, key, &js::get_str(&s, key)); }
    let routing = js::get_str(&s, "routing");
    let routing = if routing == "lead" { routing } else { "everyone".to_string() };
    js::set_str(&patch, "routing", &routing);
    let parts = js_sys::Array::new();
    for row in js_sys::Array::from(&js::get(&s, "participants")).iter() {
        let handle = js::get_str(&row, "handle").trim().trim_start_matches('@').to_string();
        if handle.is_empty() { continue; }
        let kind = js::get_str(&row, "kind");
        let o = js::obj();
        js::set_str(&o, "kind", if kind.is_empty() { "agent" } else { &kind });
        js::set_str(&o, "handle", &handle);
        parts.push(&o);
    }
    if parts.length() == 0 { js::set(&patch, "participants", &JsValue::NULL); }
    else { js::set(&patch, "participants", &parts.into()); }
    if routing == "lead" {
        js::set_str(&patch, "lead", &js::get_str(&s, "leadAgent").trim().to_string());
    } else {
        js::set_str(&patch, "lead", "");
    }
    let memory = js::get_str(&s, "memoryHigh");
    if memory.trim().is_empty() { js::set(&patch, "memoryHigh", &JsValue::NULL); }
    else if let Ok(n) = memory.trim().parse::<u64>() { js::set(&patch, "memoryHigh", &JsValue::from_f64(n as f64)); }
    else { js::set_str(&s, "messageTone", "error"); js::set_str(&s, "message", "Memory budget must be a non-negative integer"); mjs::redraw(); return JsValue::UNDEFINED; }
    if !js::get_bool(&s, "worktreeEnabled") { js::set(&patch, "worktree", &JsValue::NULL); } else {
        let wt = js::obj();
        for (key, field) in [("branchPattern", "worktreeBranchPattern"), ("pathPattern", "worktreePathPattern")] { js::set_str(&wt, key, &js::get_str(&s, field)); }
        js::set(&patch, "worktree", &wt.into());
    }
    js::set(&payload, "patch", &patch.into());
    rustex1_kit::api::post_json("/api/projects/settings", &payload.into(), |v| {
        let draft = mjs::store_ref("groupDraft");
        let failed = js::get(&v, "ok").as_bool() == Some(false);
        js::set_str(&draft, "messageTone", if failed { "error" } else { "ok" });
        let message = if failed { js::get_str(&v, "error") } else { "Saved".to_string() };
        js::set_str(&draft, "message", &message);
        if !failed {
            crate::components::form_toolbar::saved_flash("groupDraft");
            js::call(&mjs::store_ref("live"), "loadProjects", &[]);
        }
        mjs::redraw();
    });
    JsValue::UNDEFINED
}

fn remove(_this: JsValue, _args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref("groupDraft");
    let name = js::get_str(&s, "name");
    if name.is_empty() {
        return JsValue::UNDEFINED;
    }
    if !js::get_bool(&s, "confirmDelete") {
        js::set_bool(&s, "confirmDelete", true);
        mjs::redraw();
        return JsValue::UNDEFINED;
    }
    js::set_bool(&s, "confirmDelete", false);
    if js::get_str(&s, "from") == "samples" {
        js::set_str(&s, "messageTone", "ok");
        js::set_str(&s, "message", "Sample deleted");
        mjs::redraw();
        return JsValue::UNDEFINED;
    }
    js::set_bool(&s, "open", false);
    let live = mjs::store_ref("live");
    if js::get_str(&live, "activeProject") == name {
        js::set_str(&live, "activeProject", "");
    }
    crate::components::aside_panels::close();
    let args: [JsValue; 2] = [JsValue::from_str("delete"), JsValue::from_str(&name)];
    js::call(&live, "saveProject", &args);
    mjs::redraw();
    JsValue::UNDEFINED
}

pub fn register() {
    let mut d = Def::new().named("store groupDraft");
    d.bool("open", false).bool("confirmDelete", false).str("from", "samples").str("name", "").str("purpose", "").str("notes", "").str("soul", "").str("agents", "").val("participants", &js_sys::Array::new().into()).str("leadAgent", "").str("leadReasoning", "").bool("hydrated", false).str("routing", "").str("memoryHigh", "").str("workspaceRoot", "").str("worktreeRepoId", "").str("worktreeBranchPattern", "").str("worktreePathPattern", "").bool("worktreeEnabled", false).str("message", "").str("messageTone", "").method("seed", seed).method("save", save).method("remove", remove).method("pickRepo", pick_repo).method("setRouting", set_routing).method("routingNote", routing_note).method("toggleWorktree", toggle_worktree);
    mjs::store("groupDraft", &d.finish());
}
