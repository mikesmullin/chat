use wasm_bindgen::JsValue;

use rustex1_kit::mjs::Def;
use rustex1_kit::{js, mjs};

use crate::api;

pub const STORE: &str = "scope";
pub const EXPR: &str = "$store.scope";

fn saved(key: &str, default: &str) -> String {
    let storage = js::get(&js::global(), "localStorage");
    let v = js::call(&storage, "getItem", &[JsValue::from_str(key)]);
    match v.as_string() {
        Some(s) if !s.trim().is_empty() => s,
        _ => default.to_string(),
    }
}

fn remember(key: &str, value: &str) {
    let storage = js::get(&js::global(), "localStorage");
    js::call(&storage, "setItem", &[JsValue::from_str(key), JsValue::from_str(value)]);
}

/// Section names are warp's; `dashboard` is chat's Metrics page. The mapping
/// lives here once, so a new section is one line.
pub fn primary_of(section: &str) -> &'static str {
    match section {
        "dashboard" | "metrics" => "metrics",
        "runs" => "runs",
        "chats" => "chats",
        "blueprint" => "blueprint",
        "workers" => "workers",
        "agents" => "agents",
        "automations" => "automations",
        "scorers" => "scorers",
        "self-improvement" => "self-improvement",
        "benchmarks" => "benchmarks",
        "definition" => "definition",
        "webhooks" => "automations",
        "sandboxes" => "sandboxes",
        "repos" => "repos",
        "worktrees" => "worktrees",
        "prs" => "prs",
        "pipelines" => "pipelines",
        "jobs" => "jobs",
        "inbox" => "inbox",
        "mcps" => "mcps",
        _ => "",
    }
}

fn load(_this: JsValue, _args: js_sys::Array) -> JsValue {
    api::teams(|v| {
        let s = mjs::store_ref(STORE);
        let teams = js_sys::Array::try_from(js::get(&v, "teams")).unwrap_or_default();
        js::set(&s, "teams", &teams.clone().into());

        // Keep the remembered scope when its team and activity still exist;
        // otherwise take the first activity of the first team.
        let want_team = js::get_str(&s, "team");
        let want_activity = js::get_str(&s, "slug");
        let mut team: JsValue = js::obj().into();
        for t in teams.iter() {
            if js::get_str(&t, "slug") == want_team {
                team = t;
            }
        }
        if js::get_str(&team, "slug").is_empty() {
            team = teams.get(0);
        }
        let team_slug = js::get_str(&team, "slug");
        if team_slug.is_empty() {
            return;
        }
        let activities = js_sys::Array::try_from(js::get(&team, "activities")).unwrap_or_default();
        let mut activity = String::new();
        if !want_activity.is_empty() && team_slug == want_team {
            for a in activities.iter() {
                if js::get_str(&a, "slug") == want_activity {
                    activity = want_activity.clone();
                }
            }
        }
        if activity.is_empty() {
            activity = js::get_str(&activities.get(0), "slug");
        }
        pick_impl(&s, &team_slug, &activity);
    });
    JsValue::UNDEFINED
}

fn pick_impl(s: &JsValue, team: &str, activity: &str) {
    js::set_str(s, "team", team);
    js::set_str(s, "slug", activity);
    remember("chat.scope.team", team);
    remember("chat.scope.activity", activity);
}

fn pick(_this: JsValue, args: js_sys::Array) -> JsValue {
    let team = js::arg_str(&args, 0);
    let activity = js::arg_str(&args, 1);
    let s = mjs::store_ref(STORE);
    pick_impl(&s, &team, &activity);
    js::set_bool(&s, "open", false);
    let on_standalone_page = {
        let path = js::get_str(&js::get(&js::global(), "location"), "pathname");
        path.starts_with("/factory/") || path == "/agents"
    };
    let section = js::get_str(&s, "section");
    let section = if on_standalone_page && !section.is_empty() { section } else { "runs".to_string() };
    go(JsValue::UNDEFINED, js_sys::Array::of1(&JsValue::from_str(&section)));
    JsValue::UNDEFINED
}

pub fn adopt(team: &str, activity: &str, session: &str) {
    let s = mjs::store_ref(STORE);
    let location = js::get(&js::global(), "location");
    let on_its_page = session_in_path(&js::get_str(&location, "pathname")).as_deref() == Some(session);
    if !on_its_page || team.is_empty() || activity.is_empty() || (js::get_str(&s, "team") == team && js::get_str(&s, "slug") == activity) {
        return;
    }
    pick_impl(&s, team, activity);
    let target = format!("{}{}", session_path(session), js::get_str(&location, "search"));
    js::call(&js::get(&js::global(), "history"), "replaceState", &[JsValue::NULL, JsValue::from_str(""), JsValue::from_str(&target)]);
    mjs::redraw();
}

pub fn session_path(id: &str) -> String {
    format!("/sessions/{}", js_sys::encode_uri_component(id).as_string().unwrap_or_default())
}

pub fn session_in_path(path: &str) -> Option<String> {
    let parts: Vec<&str> = path.trim_matches('/').split('/').collect();
    let raw = match parts.as_slice() {
        ["sessions", id] => *id,
        _ => return None,
    };
    js_sys::decode_uri_component(raw).ok().and_then(|v| v.as_string()).filter(|v| !v.is_empty())
}

fn enc(v: &str) -> String {
    js_sys::encode_uri_component(v).as_string().unwrap_or_default()
}

pub fn pr_path(repo: &str, number: &str) -> String {
    match factory_path("prs", repo) {
        Some(base) => format!("{base}/{}", enc(number)),
        None => format!("/prs/{}/{}", enc(repo), enc(number)),
    }
}

pub fn pr_form_path(repo: &str) -> String {
    let base = factory_path("prs", "new").unwrap_or_else(|| "/prs/new".to_string());
    if repo.is_empty() { base } else { format!("{base}/{}", enc(repo)) }
}

pub fn prs_path() -> String {
    factory_path("prs", "").unwrap_or_else(|| "/".to_string())
}

pub fn factory_path(_section: &str, _item: &str) -> Option<String> {
    None
}

fn toggle(_this: JsValue, _args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    let next = !js::get_bool(&s, "open");
    js::set_bool(&s, "open", next);
    if next {
        load(JsValue::UNDEFINED, js_sys::Array::new());
    }
    mjs::redraw();
    JsValue::UNDEFINED
}

fn set_filter(_this: JsValue, args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    js::set_str(&s, "filter", &js::arg_str(&args, 0));
    mjs::redraw();
    JsValue::UNDEFINED
}

/// Navigate to a section of the current factory: the rail's nav items and the
/// switcher both go through here, so there is one place that knows the URL.
fn open_item(_this: JsValue, args: js_sys::Array) -> JsValue {
    if js::arg_str(&args, 0) == "chats" {
        let item = js::arg_str(&args, 1);
        let enc = js_sys::encode_uri_component(&item).as_string().unwrap_or_default();
        let path = format!("/sessions/group/{enc}");
        mjs::router_set(&path);
        apply_uri(&path, true);
        mjs::redraw();
        return JsValue::UNDEFINED;
    }
    if let Some(path) = factory_path(&js::arg_str(&args, 0), &js::arg_str(&args, 1)) {
        mjs::router_set(&path);
        apply_uri(&path, true);
        mjs::redraw();
    }
    JsValue::UNDEFINED
}

fn go(_this: JsValue, args: js_sys::Array) -> JsValue {
    let section = js::arg_str(&args, 0);
    let s = mjs::store_ref(STORE);
    let team = js::get_str(&s, "team");
    let slug = js::get_str(&s, "slug");
    let home = mjs::store_ref("home");
    js::set_str(&home, "primary", primary_of(&section));
    js::set_str(&s, "section", &section);
    let _ = (team, slug);
    if section == "chats" {
        // Chat lives at /sessions/ in harness: put it in the history so a
        // refresh stays on the chats page. Close any open group editor so the
        // rail returns to the session listing.
        mjs::router_set("/sessions/");
        crate::components::group_editor::deselect();
    } else if section == "agents" {
        // Agents is a standalone page: give it its own permalink so a refresh
        // (or a shared link) lands back on the grid. The grid is the listing —
        // no editor belongs to it, so close whatever the aside was showing.
        mjs::router_set("/agents");
        let agents = mjs::store_ref("agents");
        if js::get_bool(&agents, "open") {
            js::call(&agents, "close", &[]);
        }
    } else if let Some(path) = factory_path(&section, "") {
        mjs::router_set(&path);
    }
    mjs::redraw();
    JsValue::UNDEFINED
}

/// Called by the `/factory/:team/:section` route before the page loads: adopt
/// the URL's scope, then let the loaders run.
fn route(_this: JsValue, args: js_sys::Array) -> JsValue {
    let team = js::arg_str(&args, 0);
    let section = js::arg_str(&args, 1);
    let factory = js::arg_str(&args, 2);
    let s = mjs::store_ref(STORE);
    js::set_str(&s, "section", &section);
    let home = mjs::store_ref("home");
    let primary = primary_of(&section);
    if !primary.is_empty() {
        js::set_str(&home, "primary", primary);
    }
    let same_team = js::get_str(&s, "team") == team;
    if !factory.is_empty() && (!same_team || js::get_str(&s, "slug") != factory) {
        pick_impl(&s, &team, &factory);
    } else if !team.is_empty() && !same_team {
        js::set_str(&s, "team", &team);
        js::set_str(&s, "slug", "");
        remember("chat.scope.team", &team);
        load(JsValue::UNDEFINED, js_sys::Array::new());
    }
    JsValue::UNDEFINED
}

fn rows(_this: JsValue, _args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    let filter = js::get_str(&s, "filter").to_lowercase();
    let teams = js_sys::Array::try_from(js::get(&s, "teams")).unwrap_or_default();
    let out = js_sys::Array::new();
    for t in teams.iter() {
        let slug = js::get_str(&t, "slug");
        let name = js::get_str(&t, "name");
        let activities = js_sys::Array::try_from(js::get(&t, "activities")).unwrap_or_default();
        let team_matches = filter.is_empty() || name.to_lowercase().contains(&filter);
        let match_activities = js_sys::Array::new();
        for a in activities.iter() {
            let aname = js::get_str(&a, "name");
            if team_matches || aname.to_lowercase().contains(&filter) || js::get_str(&a, "slug").to_lowercase().contains(&filter) {
                match_activities.push(&a);
            }
        }
        if !team_matches && match_activities.length() == 0 {
            continue;
        }
        let row = js::obj();
        js::set_str(&row, "slug", &slug);
        js::set_str(&row, "name", &name);
        js::set(&row, "activities", &match_activities);
        js::set_str(&row, "key", &format!("team-{slug}"));
        out.push(&row);
    }
    out.into()
}

fn segments(uri: &str) -> Vec<String> {
    uri.split('?')
        .next()
        .unwrap_or_default()
        .split('/')
        .filter(|p| !p.is_empty())
        .map(|p| js_sys::decode_uri_component(p).ok().and_then(|v| v.as_string()).unwrap_or_else(|| p.to_string()))
        .collect()
}

fn call(store: &str, method: &str, args: &[&str]) {
    let values: Vec<JsValue> = args.iter().map(|a| JsValue::from_str(a)).collect();
    js::call(&mjs::store_ref(store), method, &values);
}

pub fn apply_uri(uri: &str, navigated: bool) {
    let parts = segments(uri);
    let parts: Vec<&str> = parts.iter().map(String::as_str).collect();
    js::set_bool(&mjs::store_ref(STORE), "groupView", false);
    match parts.as_slice() {
        ["runs", "job", id] => call("jobs", "openRun", &[id]),
        ["runs"] => call("home", "setPrimary", &["runs"]),
        ["sessions", session, "edit"] => {
            let live = mjs::store_ref("live");
            if navigated && js::get_str(&live, "activeId") != *session {
                crate::components::live::open_session_by_id(session);
            }
            js::call(&live, "openSessionEditor", &[]);
            call("home", "setPrimary", &["session-edit"]);
        }
        ["sessions"] => {
            crate::components::group_editor::deselect();
            call("home", "setPrimary", &["chats"])
        }
        ["sessions", "group", name] => {
            call("home", "setPrimary", &["chats"]);
            let draft = mjs::store_ref("groupDraft");
            let already = js::get_bool(&draft, "open") && js::get_str(&draft, "name") == *name;
            if !already {
                let live = mjs::store_ref("live");
                js::call(
                    &live,
                    "openGroupEditor",
                    &[JsValue::from_str(name), JsValue::from_str("live")],
                );
            }
        }
        ["sessions", session] => {
            call("home", "setPrimary", &[""]);
            let live = mjs::store_ref("live");
            if js::get_str(&live, "activeId") != *session {
                let args = js_sys::Array::new();
                args.push(&JsValue::from_str(session));
                crate::components::live::open_session_public(args);
            }
        }
        ["agents"] => {
            call("home", "setPrimary", &["agents"]);
            // The grid is the listing; no editor belongs to it.
            let agents = mjs::store_ref("agents");
            if js::get_bool(&agents, "open") {
                js::call(&agents, "close", &[]);
            }
        }
        ["agents", "new"] => {
            call("home", "setPrimary", &["agents"]);
            let agents = mjs::store_ref("agents");
            if !(js::get_bool(&agents, "open") && js::get_bool(&agents, "creating")) {
                js::call(&agents, "newAgent", &[]);
            }
        }
        ["agents", id] => {
            call("home", "setPrimary", &["agents"]);
            let agents = mjs::store_ref("agents");
            if !(js::get_bool(&agents, "open") && js::get_str(&agents, "editing") == *id) {
                js::call(&agents, "select", &[JsValue::from_str(id)]);
            }
        }
        ["prs", "new"] => call("vcs", "showPrForm", &[""]),
        ["prs", "new", repo] => call("vcs", "showPrForm", &[repo]),
        ["prs", repo, number] => call("vcs", "showPr", &[repo, number]),
        ["settings"] => call("settings", "openPanel", &[]),
        _ => call("home", "setPrimary", &[""]),
    }
    if navigated {
        if let Some(spec) = crate::permalink::current_aside() {
            crate::permalink::restore_aside(spec);
        }
    }
}

fn sync_route(_this: JsValue, _args: js_sys::Array) -> JsValue {
    apply_uri(&current_path(), false);
    JsValue::UNDEFINED
}

fn current_path() -> String {
    js::get_str(&js::get(&js::global(), "location"), "pathname")
}

pub fn follow_history() {
    let on_pop = wasm_bindgen::closure::Closure::wrap(Box::new(move |_ev: JsValue| {
        if !rustex1_kit::lifecycle::am_current() {
            return;
        }
        apply_uri(&current_path(), true);
    }) as Box<dyn FnMut(JsValue)>)
    .into_js_value();
    js::call(&js::global(), "addEventListener", &[JsValue::from_str("popstate"), on_pop]);
}

pub fn register() {
    let mut d = Def::new().named("scope store");
    d.str("team", &saved("chat.scope.team", ""))
        .str("slug", &saved("chat.scope.activity", ""))
        .str("section", "runs")
        .bool("groupView", false)
        .str("filter", "")
        .bool("open", false)
        .val("teams", &js_sys::Array::new().into())
        .method("load", load)
        .method("pick", pick)
        .method("toggle", toggle)
        .method("search", set_filter)
        .method("go", go)
        .method("openItem", open_item)
        .method("route", route)
        .method("syncRoute", sync_route)
        .method("scopeRows", rows);
    mjs::store(STORE, &d.finish());
}
