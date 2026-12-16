use rustex1_kit::{js, mjs};
use wasm_bindgen::prelude::*;

#[derive(Clone, Default)]
pub struct AsideSpec {
    pub panel: String,
    pub id: String,
    pub kind: String,
    pub mode: String,
    pub repo: String,
    pub num: String,
    pub form: bool,
    pub new_agent: bool,
}

#[derive(Clone, Default)]
pub struct View {
    pub session: String,
    pub aside: Option<AsideSpec>,
    pub details: String,
    pub timeline: bool,
}

impl View {
    fn empty(&self) -> bool {
        self.session.is_empty() && self.aside.is_none()
    }
}

thread_local! {
    static PENDING: std::cell::RefCell<Option<View>> = const { std::cell::RefCell::new(None) };
    static DEFERRED: std::cell::RefCell<Option<AsideSpec>> = const { std::cell::RefCell::new(None) };
    static ARMED: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    static SCHEDULED: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    static OBSERVER: std::cell::RefCell<Option<JsValue>> = const { std::cell::RefCell::new(None) };
}

fn enc(value: &str) -> String {
    js_sys::encode_uri_component(value).as_string().unwrap_or_default()
}

fn decode(value: &str) -> Option<String> {
    js_sys::decode_uri_component(value).ok().and_then(|x| x.as_string())
}

fn parse_current_url() -> View {
    let global = js::global();
    let search = js::get_str(&js::get(&global, "location"), "search");
    let boot = js::get_str(&global, "__bootSearch");
    if !boot.is_empty() {
        js::set_str(&global, "__bootSearch", "");
    }
    let search = if search.is_empty() { boot } else { search };
    let search = search.strip_prefix('?').unwrap_or(&search);
    let mut params: Vec<(String, String)> = Vec::new();
    for pair in search.split('&') {
        if pair.is_empty() { continue; }
        let mut it = pair.splitn(2, '=');
        let Some(k) = it.next().and_then(decode) else { continue };
        let v = it.next().and_then(decode).unwrap_or_default();
        params.push((k, v));
    }
    let get = |k: &str| params.iter().find(|(key, _)| key == k).map(|(_, v)| v.clone()).unwrap_or_default();

    let path = js::get_str(&js::get(&global, "location"), "pathname");
    let session = crate::components::scope::session_in_path(&path)
        // Old `/?s=<id>` links keep working; the path form is canonical now.
        .unwrap_or_else(|| get("s"));
    let mut view = View {
        session,
        details: get("details"),
        timeline: get("timeline") == "1",
        ..Default::default()
    };
    let panel = get("a");
    if !panel.is_empty() {
        view.aside = Some(AsideSpec {
            panel,
            id: get("id"),
            kind: get("kind"),
            mode: get("mode"),
            repo: get("repo"),
            num: get("num"),
            form: get("form") == "1",
            new_agent: get("new") == "1",
        });
    }
    // On the agents page the editor's identity lives in the path
    // (`/agents/<name>`, `/agents/new`), which wins over the query.
    let segs: Vec<&str> = path.trim_matches('/').split('/').collect();
    match segs.as_slice() {
        ["agents", "new"] => {
            view.aside = Some(AsideSpec { panel: "agent".into(), new_agent: true, ..Default::default() })
        }
        ["agents", id] => {
            view.aside = Some(AsideSpec { panel: "agent".into(), id: decode(id).unwrap_or_default(), ..Default::default() })
        }
        _ => {}
    }
    view
}

fn read_aside() -> Option<AsideSpec> {
    if !mjs::has_store("home") { return None; }
    let home = mjs::store_ref("home");
    if !js::get_bool(&home, "asideOpen") { return None; }
    if mjs::has_store("agents") {
        let agents = mjs::store_ref("agents");
        if js::get_bool(&agents, "open") {
            let new_agent = js::get_bool(&agents, "creating");
            let editing = js::get_str(&agents, "editing");
            let id = if new_agent { String::new() } else { editing };
            return Some(AsideSpec { panel: "agent".into(), id, new_agent, ..Default::default() });
        }
    }
    if mjs::has_store("settings") && js::get_bool(&mjs::store_ref("settings"), "open") {
        return Some(AsideSpec { panel: "settings".into(), ..Default::default() });
    }
    if mjs::has_store("ident") && js::get_bool(&mjs::store_ref("ident"), "panelOpen") {
        return Some(AsideSpec { panel: "profile".into(), ..Default::default() });
    }
    if mjs::has_store("tform") {
        let tform = mjs::store_ref("tform");
        if js::get_bool(&tform, "open") {
            let original = js::get_str(&tform, "original");
            let id = if original.is_empty() { js::get_str(&tform, "name") } else { original };
            return Some(AsideSpec {
                panel: "target".into(),
                kind: js::get_str(&tform, "kind"),
                mode: js::get_str(&tform, "mode"),
                id,
                ..Default::default()
            });
        }
    }
    if mjs::has_store("sessionDraft") && js::get_bool(&mjs::store_ref("sessionDraft"), "open") {
        return Some(AsideSpec { panel: "session".into(), id: js::get_str(&mjs::store_ref("sessionDraft"), "id"), ..Default::default() });
    }
    if mjs::has_store("groupDraft") {
        let draft = mjs::store_ref("groupDraft");
        if js::get_bool(&draft, "open") {
            return Some(AsideSpec { panel: "group".into(), id: js::get_str(&draft, "name"), ..Default::default() });
        }
    }
    if mjs::has_store("vcs") {
        let vcs = mjs::store_ref("vcs");
        if js::get_bool(&vcs, "repoPanelOpen") {
            return Some(AsideSpec { panel: "repo".into(), id: js::get_str(&vcs, "repoOpen"), ..Default::default() });
        }
    }
    if mjs::has_store("jobs") {
        let jobs = mjs::store_ref("jobs");
        if js::get_bool(&jobs, "runOpen") {
            return Some(AsideSpec { panel: "run".into(), id: js::get_str(&jobs, "runId"), ..Default::default() });
        }
        if js::get_bool(&jobs, "jobOpen") {
            return Some(AsideSpec { panel: "job".into(), id: js::get_str(&jobs, "jobName"), ..Default::default() });
        }
        if js::get_bool(&jobs, "jobFormOpen") {
            return Some(AsideSpec { panel: "job".into(), form: true, id: js::get_str(&jobs, "jobName"), ..Default::default() });
        }
    }
    None
}

fn read_view() -> View {
    let mut view = View::default();
    if mjs::has_store("live") {
        let live = mjs::store_ref("live");
        view.session = js::get_str(&live, "activeId");
        if !js::is_missing(&js::get(&js::get(&live, "runDetail"), "run")) {
            view.details = js::get_str(&live, "runTab");
            view.timeline = js::get_bool(&live, "runTimeline");
        }
    }
    view.aside = read_aside();
    view
}

fn serialize(view: &View) -> String {
    let mut parts: Vec<String> = Vec::new();
    if let Some(a) = &view.aside {
        parts.push(format!("a={}", enc(&a.panel)));
        if !a.id.is_empty() { parts.push(format!("id={}", enc(&a.id))); }
        if !a.kind.is_empty() { parts.push(format!("kind={}", enc(&a.kind))); }
        if !a.mode.is_empty() { parts.push(format!("mode={}", enc(&a.mode))); }
        if !a.repo.is_empty() { parts.push(format!("repo={}", enc(&a.repo))); }
        if !a.num.is_empty() { parts.push(format!("num={}", enc(&a.num))); }
        if a.form { parts.push("form=1".to_string()); }
        if a.new_agent { parts.push("new=1".to_string()); }
    }
    if !view.details.is_empty() { parts.push(format!("details={}", enc(&view.details))); }
    if view.timeline { parts.push("timeline=1".to_string()); }
    parts.join("&")
}

fn schedule_capture() {
    if SCHEDULED.with(|s| s.replace(true)) { return; }
    let cb = Closure::once_into_js(move || {
        SCHEDULED.with(|s| s.set(false));
        capture();
    });
    js::call(&js::global(), "setTimeout", &[cb.into(), JsValue::from_f64(120.0)]);
}

pub fn capture() {
    if !ARMED.with(|a| a.get()) { return; }
    // Only the chat page carries a session in the path; a factory page keeps
    // its own URL while the aside spec rides along in the query. The agents
    // page carries the editor's identity in the path (`/agents/<name>`), so
    // it never rides a query string.
    let uri = mjs::router_uri();
    if uri == "/agents" || uri.starts_with("/agents/") {
        return;
    }
    // `/runs/job/<id>` is a pipeline run page, not a session — it must not be
    // rewritten to the active session's permalink.
    let chat = uri == "/" || crate::components::scope::session_in_path(&uri).is_some();
    if !chat && !uri.starts_with("/factory/") {
        return;
    }
    let view = read_view();
    let mut qs = serialize(&view);
    let file = if chat { String::new() } else { query_param("file") };
    if !file.is_empty() {
        let kept = format!("file={}", enc(&file).replace("%2F", "/"));
        qs = if qs.is_empty() { kept } else { format!("{kept}&{qs}") };
    }
    let global = js::global();
    let path = if chat {
        if view.session.is_empty() {
            "/".to_string()
        } else {
            crate::components::scope::session_path(&view.session)
        }
    } else {
        js::get_str(&js::get(&global, "location"), "pathname")
    };
    let url = if qs.is_empty() { path } else { format!("{path}?{qs}") };
    let location = js::get(&global, "location");
    let current = format!("{}{}", js::get_str(&location, "pathname"), js::get_str(&location, "search"));
    if url == current { return; }
    let history = js::get(&global, "history");
    js::call(
        &history,
        "replaceState",
        &[JsValue::NULL, JsValue::from_str(""), JsValue::from_str(&url)],
    );
}

fn replace_url(url: &str) {
    js::call(
        &js::get(&js::global(), "history"),
        "replaceState",
        &[JsValue::NULL, JsValue::from_str(""), JsValue::from_str(url)],
    );
    mjs::router_set(url);
}

pub fn arm_capture() {
    ARMED.with(|a| a.set(true));
    schedule_capture();
}

fn arm_observer() {
    if let Some(old) = OBSERVER.with(|o| o.borrow_mut().take()) {
        js::call(&old, "disconnect", &[]);
    }
    let global = js::global();
    let doc = js::get(&global, "document");
    let body = js::get(&doc, "body");
    if js::is_missing(&body) { return; }
    let ctor = js::get(&global, "MutationObserver");
    if js::is_missing(&ctor) { return; }
    let callback = Closure::wrap(Box::new(move |_evs: JsValue, _obs: JsValue| {
        if !rustex1_kit::lifecycle::am_current() { return; }
        schedule_capture();
    }) as Box<dyn FnMut(JsValue, JsValue)>)
    .into_js_value();
    let ctor: js_sys::Function = match ctor.dyn_into() {
        Ok(f) => f,
        Err(_) => return,
    };
    let args = js_sys::Array::new();
    args.push(&callback);
    let Ok(observer) = js_sys::Reflect::construct(&ctor, &args) else { return };
    let settings = js::obj();
    js::set_bool(&settings, "childList", true);
    js::set_bool(&settings, "subtree", true);
    js::set_bool(&settings, "attributes", true);
    let filter = js_sys::Array::new();
    for k in ["class", "style", "hidden"] { filter.push(&JsValue::from_str(k)); }
    js::set(&settings, "attributeFilter", &filter.into());
    js::set_bool(&settings, "characterData", false);
    js::call(&observer, "observe", &[body, settings.into()]);
    OBSERVER.with(|o| *o.borrow_mut() = Some(observer));
}

pub fn start() {
    let view = parse_current_url();
    if mjs::has_store("live") {
        let live = mjs::store_ref("live");
        if !view.details.is_empty() {
            js::set_str(&live, "runTab", &view.details);
        }
        if view.timeline {
            js::set_bool(&live, "runTimeline", true);
        }
    }
    if view.empty() {
        arm_capture();
    } else {
        PENDING.with(|p| *p.borrow_mut() = Some(view));
        let cb = Closure::once_into_js(move || {
            if !rustex1_kit::lifecycle::am_current() { return; }
            if let Some(view) = take_pending() {
                match view.aside {
                    Some(spec) => restore_aside(spec),
                    None => arm_capture(),
                }
            }
        });
        js::call(&js::global(), "setTimeout", &[cb.into(), JsValue::from_f64(6_000.0)]);
    }
    arm_observer();
}

pub fn query_param(key: &str) -> String {
    let search = js::get_str(&js::get(&js::global(), "location"), "search");
    search
        .trim_start_matches('?')
        .split('&')
        .filter_map(|pair| {
            let mut it = pair.splitn(2, '=');
            let k = decode(it.next()?)?;
            (k == key).then(|| it.next().and_then(decode).unwrap_or_default())
        })
        .next()
        .unwrap_or_default()
}

pub fn current_aside() -> Option<AsideSpec> {
    parse_current_url().aside
}

pub fn take_pending() -> Option<View> {
    PENDING.with(|p| p.borrow_mut().take())
}

pub fn defer_aside(spec: Option<AsideSpec>) {
    DEFERRED.with(|d| *d.borrow_mut() = spec);
    let cb = Closure::once_into_js(move || {
        if !rustex1_kit::lifecycle::am_current() { return; }
        restore_deferred_aside();
    });
    js::call(&js::global(), "setTimeout", &[cb.into(), JsValue::from_f64(4_000.0)]);
}

pub fn restore_deferred_aside() {
    let spec = DEFERRED.with(|d| d.borrow_mut().take());
    if let Some(spec) = spec {
        restore_aside(spec);
    } else {
        arm_capture();
    }
}

pub fn restore_aside(spec: AsideSpec) {
    attempt_aside(spec, 0);
}

fn attempt_aside(spec: AsideSpec, tries: u32) {
    if !rustex1_kit::lifecycle::am_current() { return; }
    apply_panel(&spec);
    if ready(&spec) { arm_capture(); return; }
    if tries >= 40 { arm_capture(); return; }
    let next = tries + 1;
    let cb = Closure::once_into_js(move || { attempt_aside(spec, next); });
    js::call(&js::global(), "setTimeout", &[cb.into(), JsValue::from_f64(250.0)]);
}

fn ready(spec: &AsideSpec) -> bool {
    match spec.panel.as_str() {
        "browser" => {
            mjs::has_store("live") && !js::get_bool(&mjs::store_ref("live"), "browserCollapsed")
        }
        "agent" => {
            mjs::has_store("agents") && {
                let s = mjs::store_ref("agents");
                js::get_bool(&s, "open") && (
                    (spec.new_agent && js::get_bool(&s, "creating"))
                    || (!spec.new_agent && js::get_str(&s, "editing") == spec.id)
                )
            }
        }
        "settings" => mjs::has_store("settings") && js::get_bool(&mjs::store_ref("settings"), "open"),
        "profile" => mjs::has_store("ident") && js::get_bool(&mjs::store_ref("ident"), "panelOpen"),
        "target" => {
            mjs::has_store("tform") && {
                let t = mjs::store_ref("tform");
                js::get_bool(&t, "open")
                    && js::get_str(&t, "kind") == spec.kind
                    && js::get_str(&t, "mode") == spec.mode
                    && (spec.mode == "create" || js::get_str(&t, "original") == spec.id)
            }
        }
        "session" => mjs::has_store("sessionDraft") && js::get_bool(&mjs::store_ref("sessionDraft"), "open"),
        "group" => {
            mjs::has_store("groupDraft") && {
                let g = mjs::store_ref("groupDraft");
                js::get_bool(&g, "open") && js::get_str(&g, "name") == spec.id
            }
        }
        "pr" => {
            mjs::has_store("vcs") && {
                let v = mjs::store_ref("vcs");
                if spec.form {
                    js::get_bool(&v, "prFormOpen")
                } else {
                    js::get_bool(&v, "prOpen") && js::get_str(&v, "prRepo") == spec.repo && js::get_str(&v, "prNumber") == spec.num
                }
            }
        }
        "repo" => {
            mjs::has_store("vcs") && {
                let v = mjs::store_ref("vcs");
                js::get_bool(&v, "repoPanelOpen") && js::get_str(&v, "repoOpen") == spec.id
            }
        }
        "run" => {
            mjs::has_store("jobs") && {
                let j = mjs::store_ref("jobs");
                js::get_bool(&j, "runOpen") && js::get_str(&j, "runId") == spec.id
            }
        }
        "job" => {
            mjs::has_store("jobs") && {
                let j = mjs::store_ref("jobs");
                if spec.form {
                    js::get_bool(&j, "jobFormOpen")
                } else {
                    js::get_bool(&j, "jobOpen") && js::get_str(&j, "jobName") == spec.id
                }
            }
        }
        _ => true,
    }
}

fn apply_panel(spec: &AsideSpec) {
    match spec.panel.as_str() {
        "browser" => {
            if mjs::has_store("live") {
                let live = mjs::store_ref("live");
                js::set_bool(&live, "browserCollapsed", false);
                js::call(&live, "refreshBrowserSandbox", &[]);
                if !spec.id.is_empty() {
                    let list = js_sys::Array::from(&js::get(&live, "browserSandboxes"));
                    let found = list.iter().any(|row| js::get_str(&row, "id") == spec.id);
                    if found {
                        js::set_str(&live, "browserSandboxId", &spec.id);
                        js::set_str(&live, "browserViewerUrl", "");
                        js::call(&live, "loadViewerUrl", &[]);
                    }
                }
            }
            mjs::redraw();
        }
        "agent" => {
            if !mjs::has_store("agents") { return; }
            let agents = mjs::store_ref("agents");
            if spec.new_agent {
                let _ = js::call(&agents, "newAgent", &[]);
            } else if !spec.id.is_empty() {
                let _ = js::call(&agents, "select", &[JsValue::from_str(&spec.id)]);
            }
        }
        "settings" => {
            if mjs::has_store("settings") { let _ = js::call(&mjs::store_ref("settings"), "openPanel", &[]); }
        }
        "profile" => {
            if mjs::has_store("ident") { let _ = js::call(&mjs::store_ref("ident"), "openProfile", &[]); }
        }
        "target" => {
            if !mjs::has_store("live") { return; }
            let live = mjs::store_ref("live");
            if spec.mode == "create" {
                let _ = js::call(&live, "createTarget", &[JsValue::from_str(&spec.kind)]);
            } else if !spec.id.is_empty() {
                let _ = js::call(&live, "editTarget", &[JsValue::from_str(&spec.kind), JsValue::from_str(&spec.id)]);
            }
        }
        "session" => {
            if mjs::has_store("live") { let _ = js::call(&mjs::store_ref("live"), "openSessionEditor", &[]); }
        }
        "group" => {
            if !spec.id.is_empty() && mjs::has_store("live") {
                let _ = js::call(&mjs::store_ref("live"), "openGroupEditor", &[JsValue::from_str(&spec.id), JsValue::from_str("live")]);
            }
        }
        "pr" => {
            if !mjs::has_store("vcs") { return; }
            let vcs = mjs::store_ref("vcs");
            if spec.form {
                let _ = js::call(&vcs, "showPrForm", &[JsValue::from_str(&spec.repo)]);
                replace_url(&crate::components::scope::pr_form_path(&spec.repo));
            } else if !spec.repo.is_empty() && !spec.num.is_empty() {
                let _ = js::call(&vcs, "showPr", &[JsValue::from_str(&spec.repo), JsValue::from_str(&spec.num)]);
                replace_url(&crate::components::scope::pr_path(&spec.repo, &spec.num));
            }
        }
        "repo" => {
            if !spec.id.is_empty() && mjs::has_store("vcs") {
                let _ = js::call(&mjs::store_ref("vcs"), "openRepo", &[JsValue::from_str(&spec.id)]);
            }
        }
        "run" => {
            if !spec.id.is_empty() && mjs::has_store("jobs") {
                let _ = js::call(&mjs::store_ref("jobs"), "openRun", &[JsValue::from_str(&spec.id)]);
            }
        }
        "job" => {
            if !mjs::has_store("jobs") { return; }
            let jobs = mjs::store_ref("jobs");
            if spec.form {
                let _ = js::call(&jobs, "openJobForm", &[]);
            } else if !spec.id.is_empty() {
                let _ = js::call(&jobs, "openJob", &[JsValue::from_str(&spec.id)]);
            }
        }
        _ => {}
    }
}
