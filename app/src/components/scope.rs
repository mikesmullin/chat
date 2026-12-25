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
        "global-metrics" => "global-metrics",
        "session-metrics" => "session-metrics",
        "cycle-metrics" => "cycle-metrics",
        "runs" => "runs",
        "home" => "home",
        "chats" => "chats",
        "blueprint" => "blueprint",
        "workers" => "workers",
        "agents" => "agents",
        "automations" | "crons" => "crons",
        "judges" => "judges",
        "self-improvement" => "self-improvement",
        "benchmarks" => "benchmarks",
        "definition" => "definition",
        "webhooks" => "webhooks",
        "sandboxes" => "sandboxes",
        "repos" => "repos",
        "worktrees" => "worktrees",
        "prs" => "prs",
        "jobs" => "jobs",
        "inbox" => "inbox",
        "mcps" => "mcps",
        "inboxes" | "queues" => "inbox",
        "cycles" => "runs",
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
        let changed = want_team != team_slug || want_activity != activity;
        // Boot resolves the scope AFTER the page loaders ran (they fire from the
        // store init). If the scope changed from its pre-resolution value (empty
        // or a stale one), re-fetch every listing so they are filtered to it.
        if changed {
            pick_impl(&s, &team_slug, &activity);
            reload_all();
        } else {
            remember_scope(&team_slug, &activity);
        }
    });
    JsValue::UNDEFINED
}

/// Re-fetch every scoped listing for the current scope.
fn reload_all() {
    js::call(&mjs::store_ref("live"), "loadProjects", &[]);
    js::call(&mjs::store_ref("live"), "loadSessions", &[]);
    js::call(&mjs::store_ref("agents"), "loadAgents", &[]);
    js::call(&mjs::store_ref("live"), "loadTargets", &[]);
    js::call(&mjs::store_ref("vcs"), "loadRepos", &[]);
    js::call(&mjs::store_ref("vcs"), "loadPrs", &[]);
    js::call(&mjs::store_ref("jobs"), "loadJobs", &[]);
    js::call(&mjs::store_ref("jobs"), "loadRuns", &[]);
    js::call(&mjs::store_ref("inbox"), "loadFolders", &[]);
    js::call(&mjs::store_ref("inbox"), "loadItems", &[]);
    js::call(&mjs::store_ref("live"), "loadMcps", &[]);
    js::call(&mjs::store_ref("live"), "loadAutomations", &[]);
    js::call(&mjs::store_ref("live"), "loadCrons", &[]);
    js::call(&mjs::store_ref("live"), "loadWebhooks", &[]);
}

fn remember_scope(team: &str, activity: &str) {
    remember("chat.scope.team", team);
    remember("chat.scope.activity", activity);
}

fn pick_impl(s: &JsValue, team: &str, activity: &str) {
    js::set_str(s, "team", team);
    js::set_str(s, "slug", activity);
    remember_scope(team, activity);
    js::call(&mjs::store_ref("factory"), "load", &[]);
}

fn pick(_this: JsValue, args: js_sys::Array) -> JsValue {
    let team = js::arg_str(&args, 0);
    let activity = js::arg_str(&args, 1);
    let s = mjs::store_ref(STORE);
    pick_impl(&s, &team, &activity);
    reload_all();
    js::set_bool(&s, "open", false);
    let path = js::get_str(&js::get(&js::global(), "location"), "pathname");
    let all = segments(&path);
    let scoped = all.len() >= 4 && all[0] == "team" && all[2] == "activity";
    if scoped && all.len() > 4 {
        let rest: Vec<String> = all[4..].to_vec();
        let section = match rest[0].as_str() {
            "sessions" => "chats".to_string(),
            other => other.to_string(),
        };
        let home = mjs::store_ref("home");
        js::set_str(&home, "primary", primary_of(&section));
        js::set_str(&s, "section", &section);
        let suffix = rest.iter().map(|x| enc(x)).collect::<Vec<_>>().join("/");
        let target = format!("/team/{}/activity/{}/{}", enc(&team), enc(&activity), suffix);
        mjs::router_set(&target);
        apply_uri(&target, true);
        reload_active(&section);
        mjs::redraw();
        return JsValue::UNDEFINED;
    }
    let mut segs = all;
    if scoped {
        segs = segs[4..].to_vec();
    }
    let resource = segs.first().cloned().unwrap_or_default();
    let section = match resource.as_str() {
        "sessions" => "chats".to_string(),
        r if !primary_of(r).is_empty() => r.to_string(),
        _ if path.starts_with("/factory/") => {
            let cur = js::get_str(&s, "section");
            if cur.is_empty() { "runs".to_string() } else { cur }
        }
        _ => "runs".to_string(),
    };
    go(JsValue::UNDEFINED, js_sys::Array::of1(&JsValue::from_str(&section)));
    reload_active(&section);
    JsValue::UNDEFINED
}

/// Re-run the active view's loader so its listing reflects the new scope.
/// Loaders read the scope from the store (set by pick_impl), so this runs after
/// the store update. Each scoped resource adds its loader here.
fn reload_active(section: &str) {
    match section {
        "chats" => {
            js::call(&mjs::store_ref("live"), "loadSessions", &[]);
        }
        "agents" => {
            let a = mjs::store_ref("agents");
            js::call(&a, "useKind", &[JsValue::from_str(crate::components::agents::KIND_AGENT)]);
            js::call(&a, "loadAgents", &[]);
        }
        "workers" => {
            let a = mjs::store_ref("agents");
            js::call(&a, "useKind", &[JsValue::from_str(crate::components::agents::KIND_WORKER)]);
            js::call(&a, "loadAgents", &[]);
        }
        "sandboxes" => {
            js::call(&mjs::store_ref("live"), "loadTargets", &[]);
            js::call(&mjs::store_ref("live"), "loadSandboxDefinitions", &[]);
        }
        "repos" | "worktrees" => {
            js::call(&mjs::store_ref("vcs"), "loadRepos", &[]);
        }
        "prs" => {
            js::call(&mjs::store_ref("vcs"), "loadPrs", &[]);
        }
        "jobs" | "pipelines" => {
            js::call(&mjs::store_ref("jobs"), "loadJobs", &[]);
            js::call(&mjs::store_ref("jobs"), "loadRuns", &[]);
        }
        "inbox" | "queues" | "inboxes" => {
            js::call(&mjs::store_ref("inbox"), "loadFolders", &[]);
            js::call(&mjs::store_ref("inbox"), "loadItems", &[]);
        }
        "mcps" => {
            js::call(&mjs::store_ref("live"), "loadMcps", &[]);
        }
        "automations" | "crons" => {
            js::call(&mjs::store_ref("live"), "loadCrons", &[]);
        }
        "webhooks" => {
            js::call(&mjs::store_ref("live"), "loadWebhooks", &[]);
        }
        _ => {}
    }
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

pub fn short_session(id: &str) -> String {
    if id.len() == 32 && id.chars().all(|c| c.is_ascii_hexdigit()) {
        id[..6].to_string()
    } else {
        id.to_string()
    }
}

pub fn session_path(id: &str) -> String {
    let enc_id = js_sys::encode_uri_component(&short_session(id)).as_string().unwrap_or_default();
    let s = mjs::store_ref(STORE);
    let team = js::get_str(&s, "team");
    let slug = js::get_str(&s, "slug");
    if team.is_empty() {
        format!("/sessions/{}", enc_id)
    } else {
        format!("/team/{}/activity/{}/sessions/{}", enc(&team), enc(&slug), enc_id)
    }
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

fn prs_base() -> String {
    let s = mjs::store_ref(STORE);
    let team = js::get_str(&s, "team");
    let slug = js::get_str(&s, "slug");
    if team.is_empty() || slug.is_empty() {
        "/prs".to_string()
    } else {
        format!("/team/{}/activity/{}/prs", enc(&team), enc(&slug))
    }
}

pub fn pr_path(repo: &str, number: &str) -> String {
    format!("{}/{}/{}", prs_base(), enc(repo), enc(number))
}

pub fn pr_form_path(repo: &str) -> String {
    let base = format!("{}/new", prs_base());
    if repo.is_empty() { base } else { format!("{base}/{}", enc(repo)) }
}

pub fn prs_path() -> String {
    prs_base()
}

pub fn factory_path(section: &str, item: &str) -> Option<String> {
    let s = mjs::store_ref(STORE);
    let (team, activity) = (js::get_str(&s, "team"), js::get_str(&s, "slug"));
    if team.is_empty() || activity.is_empty() {
        return None;
    }
    let resource = match section {
        "runs" => "cycles",
        "dashboard" => "metrics",
        other => other,
    };
    let enc = |v: &str| js_sys::encode_uri_component(v).as_string().unwrap_or_default();
    if item.is_empty() {
        Some(format!("/team/{}/activity/{}/{}", enc(&team), enc(&activity), enc(resource)))
    } else {
        Some(format!("/team/{}/activity/{}/{}/{}", enc(&team), enc(&activity), enc(resource), enc(item)))
    }
}

/// A judge detail tab permalink: `/team/<team>/activity/<activity>/judges/<slug>/<tab>`.
pub fn judge_path(slug: &str, tab: &str) -> Option<String> {
    let base = factory_path("judges", slug)?;
    if tab.is_empty() {
        Some(base)
    } else {
        Some(format!("{base}/{}", enc(tab)))
    }
}

fn open_cycle_metrics(_this: JsValue, args: js_sys::Array) -> JsValue {
    let raw = js::arg(&args, 0);
    let run_id = raw
        .as_string()
        .or_else(|| raw.as_f64().map(|n| format!("{}", n as i64)))
        .unwrap_or_default();
    if run_id.is_empty() {
        return JsValue::UNDEFINED;
    }
    let Some(base) = factory_path("cycles", &run_id) else {
        return JsValue::UNDEFINED;
    };
    let path = format!("{base}/metrics");
    mjs::router_set(&path);
    apply_uri(&path, true);
    mjs::redraw();
    JsValue::UNDEFINED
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
/// Open the Blueprint page with a specific blueprint run (session) selected,
/// so its graph nodes show that run's progress.
fn show_run_blueprint(_this: JsValue, args: js_sys::Array) -> JsValue {
    let session = js::arg_str(&args, 0);
    if session.is_empty() {
        return JsValue::UNDEFINED;
    }
    let s = mjs::store_ref(STORE);
    let team = js::get_str(&s, "team");
    let activity = js::get_str(&s, "slug");
    if team.is_empty() || activity.is_empty() {
        return JsValue::UNDEFINED;
    }
    let enc = |v: &str| js_sys::encode_uri_component(v).as_string().unwrap_or_default();
    let path = format!(
        "/team/{}/activity/{}/cycles/{}",
        enc(&team),
        enc(&activity),
        enc(&session)
    );
    mjs::router_set(&path);
    apply_uri(&path, true);
    mjs::redraw();
    JsValue::UNDEFINED
}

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

/// The URL resource segment for a section: chats live under `sessions`.
fn resource_of(section: &str) -> &str {
    match section {
        "chats" => "sessions",
        other => other,
    }
}

fn focus_home_composer() {
    let callback = wasm_bindgen::closure::Closure::once_into_js(move || {
        let document = js::get(&js::global(), "document");
        let input = js::call(&document, "querySelector", &[JsValue::from_str("#home .home-composer .draft-ta")]);
        if !js::is_missing(&input) {
            js::call(&input, "focus", &[]);
        }
    });
    js::call(&js::global(), "requestAnimationFrame", &[callback]);
}

fn go(_this: JsValue, args: js_sys::Array) -> JsValue {
    let section = js::arg_str(&args, 0);
    let s = mjs::store_ref(STORE);
    let team = js::get_str(&s, "team");
    let slug = js::get_str(&s, "slug");
    let home = mjs::store_ref("home");
    js::set_str(&home, "primary", primary_of(&section));
    js::set_str(&s, "section", &section);
    let path = if section == "home" {
        "/home".to_string()
    } else if section == "global-metrics" {
        "/metrics".to_string()
    } else if !team.is_empty() && !slug.is_empty() {
        // Scoped permalink: /team/:team/activity/:activity/<resource>.
        format!("/team/{}/activity/{}/{}", enc(&team), enc(&slug), enc(resource_of(&section)))
    } else if section == "chats" {
        "/sessions/".to_string()
    } else if section == "agents" {
        "/agents".to_string()
    } else if let Some(path) = factory_path(&section, "") {
        path
    } else {
        String::new()
    };
    if !path.is_empty() {
        mjs::router_set(&path);
        // router_set only updates the URL; dispatch the route handlers so the
        // destination's listing is re-fetched for the current scope.
        apply_uri(&path, true);
    }
    if section == "chats" {
        crate::components::group_editor::deselect();
    }
    if section == "agents" || section == "workers" {
        let agents = mjs::store_ref("agents");
        let want = if section == "workers" {
            crate::components::agents::KIND_WORKER
        } else {
            crate::components::agents::KIND_AGENT
        };
        js::call(&agents, "useKind", &[JsValue::from_str(want)]);
        js::call(&agents, "loadAgents", &[]);
        if js::get_bool(&agents, "open") {
            js::call(&agents, "close", &[]);
        }
    }
    if matches!(section.as_str(), "queues" | "inbox" | "inboxes") {
        let inbox = mjs::store_ref("inbox");
        if js::get_bool(&inbox, "folderOpen")
            || js::get_bool(&inbox, "folderFormOpen")
            || js::get_bool(&inbox, "itemFormOpen")
            || !js::get_str(&inbox, "itemEditing").is_empty()
        {
            js::call(&inbox, "close", &[]);
        }
    }
    if section == "repos" {
        let vcs = mjs::store_ref("vcs");
        if js::get_bool(&vcs, "repoPanelOpen") {
            js::call(&vcs, "closeRepo", &[]);
        }
    }
    if section == "sandboxes" {
        let t = mjs::store_ref("tform");
        if js::get_bool(&t, "open") && js::get_str(&t, "kind") == "sandbox" {
            js::call(&t, "close", &[]);
        }
    }
    {
        let re = mjs::store_ref("resedit");
        if js::get_bool(&re, "open") {
            js::call(&re, "close", &[]);
        }
    }
    if section == "jobs" {
        let j = mjs::store_ref("jobs");
        if js::get_bool(&j, "jobOpen") || js::get_bool(&j, "jobFormOpen") {
            js::set_bool(&j, "jobOpen", false);
            js::set_bool(&j, "jobFormOpen", false);
            js::set_str(&j, "jobName", "");
            js::set_str(&j, "jobText", "");
            js::set_str(&j, "jobPath", "");
            js::set_str(&j, "jobError", "");
        }
    }
    if section == "home" {
        focus_home_composer();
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

/// The scope encoded in the current URL, if it is a /team/:team/activity/:activity/... permalink.
fn url_scope() -> (String, String) {
    let path = js::get_str(&js::get(&js::global(), "location"), "pathname");
    let segs = segments(&path);
    if segs.len() >= 4 && segs[0] == "team" && segs[2] == "activity" {
        (segs[1].clone(), segs[3].clone())
    } else {
        (String::new(), String::new())
    }
}

fn call(store: &str, method: &str, args: &[&str]) {
    let values: Vec<JsValue> = args.iter().map(|a| JsValue::from_str(a)).collect();
    js::call(&mjs::store_ref(store), method, &values);
}

pub fn apply_uri(uri: &str, navigated: bool) {
    let raw_segs = segments(uri);
    let was_scoped = raw_segs.len() >= 4 && raw_segs[0] == "team" && raw_segs[2] == "activity";
    // Scoped permalink: /team/:team/activity/:activity/<resource...>. Sync the
    // store from the URL's scope, then treat the remainder as the resource path.
    let segs: Vec<String> = if was_scoped {
        let team = raw_segs[1].clone();
        let activity = raw_segs[3].clone();
        let s = mjs::store_ref(STORE);
        if js::get_str(&s, "team") != team || js::get_str(&s, "slug") != activity {
            pick_impl(&s, &team, &activity);
        }
        raw_segs[4..].to_vec()
    } else {
        raw_segs
    };
    let parts: Vec<&str> = segs.iter().map(String::as_str).collect();
    if mjs::has_store("live") {
        let live = mjs::store_ref("live");
        let active = js::get_str(&live, "activeId");
        let active_short = short_session(&active);
        let stays = match parts.as_slice() {
            ["sessions", id] => *id == active || *id == active_short,
            ["sessions", id, "edit"] => *id == active || *id == active_short,
            ["sessions", id, "metrics"] => *id == active || *id == active_short,
            _ => false,
        };
        if !active.is_empty() && !stays {
            crate::components::live::autodelete_session(&active);
        }
    }
    js::set_bool(&mjs::store_ref(STORE), "groupView", false);
    match parts.as_slice() {
        ["metrics"] if !was_scoped => {
            call("home", "setPrimary", &["global-metrics"]);
            js::set_str(&mjs::store_ref(STORE), "section", "global-metrics");
            js::call(&mjs::store_ref("globalMetrics"), "gmLoad", &[]);
        }
        ["home"] => {
            call("home", "setPrimary", &["home"]);
            js::set_str(&mjs::store_ref(STORE), "section", "home");
        }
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
            call("home", "setPrimary", &["chats"]);
            js::call(&mjs::store_ref("live"), "loadSessions", &[]);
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
        ["sessions", session, "metrics"] => {
            call("home", "setPrimary", &["session-metrics"]);
            js::set_str(&mjs::store_ref(STORE), "section", "chats");
            js::call(&mjs::store_ref("sessionMetrics"), "smOpen", &[JsValue::from_str(session)]);
        }
        ["sessions", session] => {
            call("home", "setPrimary", &[""]);
            let live = mjs::store_ref("live");
            if js::get_str(&live, "activeId") != *session {
                let args = js_sys::Array::new();
                args.push(&JsValue::from_str(session));
                crate::components::live::open_session_public(args);
            } else if navigated {
                crate::components::live::resume_chat();
            } else {
                js::call(&live, "reloadRunDetail", &[]);
            }
        }
        ["agents"] => {
            call("home", "setPrimary", &["agents"]);
            let agents = mjs::store_ref("agents");
            js::call(&agents, "useKind", &[JsValue::from_str(crate::components::agents::KIND_AGENT)]);
            js::call(&agents, "loadAgents", &[]);
            if js::get_bool(&agents, "open") {
                js::call(&agents, "close", &[]);
            }
        }
        ["agents", "new"] => {
            call("home", "setPrimary", &["agents"]);
            let agents = mjs::store_ref("agents");
            js::call(&agents, "useKind", &[JsValue::from_str(crate::components::agents::KIND_AGENT)]);
            if !(js::get_bool(&agents, "open") && js::get_bool(&agents, "creating")) {
                js::call(&agents, "newAgent", &[]);
            }
        }
        ["agents", id] => {
            call("home", "setPrimary", &["agents"]);
            let agents = mjs::store_ref("agents");
            js::call(&agents, "useKind", &[JsValue::from_str(crate::components::agents::KIND_AGENT)]);
            if !(js::get_bool(&agents, "open") && js::get_str(&agents, "editing") == *id) {
                js::call(&agents, "select", &[JsValue::from_str(id)]);
            }
        }
        ["workers"] => {
            call("home", "setPrimary", &["workers"]);
            js::set_str(&mjs::store_ref(STORE), "section", "workers");
            let agents = mjs::store_ref("agents");
            js::call(&agents, "useKind", &[JsValue::from_str(crate::components::agents::KIND_WORKER)]);
            js::call(&agents, "loadAgents", &[]);
            if js::get_bool(&agents, "open") {
                js::call(&agents, "close", &[]);
            }
        }
        ["workers", "new"] => {
            call("home", "setPrimary", &["workers"]);
            let agents = mjs::store_ref("agents");
            js::call(&agents, "useKind", &[JsValue::from_str(crate::components::agents::KIND_WORKER)]);
            js::call(&agents, "loadAgents", &[]);
            if !(js::get_bool(&agents, "open") && js::get_bool(&agents, "creating")) {
                js::call(&agents, "newAgent", &[]);
            }
        }
        ["workers", id] => {
            call("home", "setPrimary", &["workers"]);
            let agents = mjs::store_ref("agents");
            js::call(&agents, "useKind", &[JsValue::from_str(crate::components::agents::KIND_WORKER)]);
            js::call(&agents, "loadAgents", &[]);
            if !(js::get_bool(&agents, "open") && js::get_str(&agents, "editing") == *id) {
                js::call(&agents, "select", &[JsValue::from_str(id)]);
            }
        }
        ["crons"] => {
            call("home", "setPrimary", &["crons"]);
            js::set_str(&mjs::store_ref(STORE), "section", "crons");
            let re = mjs::store_ref("resedit");
            if js::get_bool(&re, "open") {
                js::call(&re, "close", &[]);
            }
            js::call(&mjs::store_ref("live"), "loadCrons", &[]);
        }
        ["crons", id] => {
            call("home", "setPrimary", &["crons"]);
            js::set_str(&mjs::store_ref(STORE), "section", "crons");
            js::call(&mjs::store_ref("live"), "loadCrons", &[]);
            let re = mjs::store_ref("resedit");
            if *id == "new" {
                if !(js::get_bool(&re, "open") && js::get_str(&re, "kind") == "Cron" && js::get_str(&re, "original").is_empty()) {
                    js::call(&re, "openNew", &[JsValue::from_str("Cron")]);
                }
            } else if !(js::get_bool(&re, "open")
                && js::get_str(&re, "kind") == "Cron"
                && js::get_str(&re, "name") == *id)
            {
                js::call(&re, "openResource", &[JsValue::from_str("Cron"), JsValue::from_str(id)]);
            }
        }
        ["webhooks"] => {
            call("home", "setPrimary", &["webhooks"]);
            js::set_str(&mjs::store_ref(STORE), "section", "webhooks");
            let re = mjs::store_ref("resedit");
            if js::get_bool(&re, "open") {
                js::call(&re, "close", &[]);
            }
            js::call(&mjs::store_ref("live"), "loadWebhooks", &[]);
        }
        ["webhooks", id] => {
            call("home", "setPrimary", &["webhooks"]);
            js::set_str(&mjs::store_ref(STORE), "section", "webhooks");
            js::call(&mjs::store_ref("live"), "loadWebhooks", &[]);
            let re = mjs::store_ref("resedit");
            if *id == "new" {
                if !(js::get_bool(&re, "open") && js::get_str(&re, "kind") == "Webhook" && js::get_str(&re, "original").is_empty()) {
                    js::call(&re, "openNew", &[JsValue::from_str("Webhook")]);
                }
            } else if !(js::get_bool(&re, "open")
                && js::get_str(&re, "kind") == "Webhook"
                && js::get_str(&re, "name") == *id)
            {
                js::call(&re, "openResource", &[JsValue::from_str("Webhook"), JsValue::from_str(id)]);
            }
        }
        ["queues"] | ["inbox"] | ["inboxes"] => {
            call("home", "setPrimary", &["inbox"]);
            js::set_str(&mjs::store_ref(STORE), "section", "queues");
            let inbox = mjs::store_ref("inbox");
            js::call(&inbox, "close", &[]);
            js::call(&inbox, "loadFolders", &[]);
            js::call(&inbox, "loadItems", &[]);
        }
        ["queues", _] | ["inbox", _] | ["inboxes", _] => {
            call("home", "setPrimary", &["inbox"]);
            js::set_str(&mjs::store_ref(STORE), "section", "queues");
            let inbox = mjs::store_ref("inbox");
            js::call(&inbox, "loadFolders", &[]);
            js::call(&inbox, "loadItems", &[]);
            js::call(&inbox, "openFromRoute", &[]);
        }
        ["queues", id, leaf] | ["inbox", id, leaf] | ["inboxes", id, leaf] if *leaf == "new" => {
            call("home", "setPrimary", &["inbox"]);
            js::set_str(&mjs::store_ref(STORE), "section", "queues");
            let inbox = mjs::store_ref("inbox");
            js::call(&inbox, "loadFolders", &[]);
            js::call(&inbox, "loadItems", &[]);
            js::call(&inbox, "openFromRoute", &[]);
        }
        ["queues", id, mid, item] | ["inbox", id, mid, item] | ["inboxes", id, mid, item] if *mid == "items" => {
            call("home", "setPrimary", &["inbox"]);
            js::set_str(&mjs::store_ref(STORE), "section", "queues");
            let inbox = mjs::store_ref("inbox");
            js::call(&inbox, "loadFolders", &[]);
            js::call(&inbox, "loadItems", &[]);
            js::call(&inbox, "openFromRoute", &[]);
        }
        ["jobs"] => {
            call("home", "setPrimary", &["jobs"]);
            js::set_str(&mjs::store_ref(STORE), "section", "jobs");
            let j = mjs::store_ref("jobs");
            if js::get_bool(&j, "jobOpen") || js::get_bool(&j, "jobFormOpen") {
                js::set_bool(&j, "jobOpen", false);
                js::set_bool(&j, "jobFormOpen", false);
                js::set_str(&j, "jobName", "");
            }
            js::call(&j, "loadJobs", &[]);
            js::call(&j, "loadRuns", &[]);
        }
        ["jobs", "new"] => {
            call("home", "setPrimary", &["jobs"]);
            js::set_str(&mjs::store_ref(STORE), "section", "jobs");
            let j = mjs::store_ref("jobs");
            js::call(&j, "loadJobs", &[]);
            js::call(&j, "openJobForm", &[]);
        }
        ["jobs", id] => {
            call("home", "setPrimary", &["jobs"]);
            js::set_str(&mjs::store_ref(STORE), "section", "jobs");
            let j = mjs::store_ref("jobs");
            js::call(&j, "loadJobs", &[]);
            js::call(&j, "loadRuns", &[]);
            if !(js::get_bool(&j, "jobOpen") && js::get_str(&j, "jobName") == *id) {
                js::call(&j, "openJob", &[JsValue::from_str(id)]);
            }
        }
        ["repos"] => {
            call("home", "setPrimary", &["repos"]);
            js::set_str(&mjs::store_ref(STORE), "section", "repos");
            let v = mjs::store_ref("vcs");
            if js::get_bool(&v, "repoPanelOpen") {
                js::call(&v, "closeRepo", &[]);
            }
            js::call(&v, "loadRepos", &[]);
        }
        ["repos", id] => {
            call("home", "setPrimary", &["repos"]);
            js::set_str(&mjs::store_ref(STORE), "section", "repos");
            let v = mjs::store_ref("vcs");
            js::call(&v, "loadRepos", &[]);
            if !(js::get_bool(&v, "repoPanelOpen") && js::get_str(&v, "repoOpen") == *id) {
                js::call(&v, "openRepo", &[JsValue::from_str(id)]);
            }
        }
        ["sandboxes"] => {
            call("home", "setPrimary", &["sandboxes"]);
            js::set_str(&mjs::store_ref(STORE), "section", "sandboxes");
            let t = mjs::store_ref("tform");
            if js::get_bool(&t, "open") && js::get_str(&t, "kind") == "sandbox" {
                js::call(&t, "close", &[]);
            }
            js::call(&mjs::store_ref("live"), "loadTargets", &[]);
        }
        ["sandboxes", id] => {
            call("home", "setPrimary", &["sandboxes"]);
            js::set_str(&mjs::store_ref(STORE), "section", "sandboxes");
            let t = mjs::store_ref("tform");
            if !(js::get_bool(&t, "open")
                && js::get_str(&t, "kind") == "sandbox"
                && js::get_str(&t, "original") == *id)
            {
                js::call(
                    &mjs::store_ref("live"),
                    "editTarget",
                    &[JsValue::from_str("sandbox"), JsValue::from_str(id)],
                );
            }
        }
        ["prs", "new"] => call("vcs", "showPrForm", &[""]),
        ["prs", "new", repo] => call("vcs", "showPrForm", &[repo]),
        ["prs", repo, number] => call("vcs", "showPr", &[repo, number]),
        ["settings"] => {
            call("home", "setPrimary", &["settings"]);
            js::call(&mjs::store_ref("settings"), "load", &[]);
        }
        [s @ ("worktrees" | "prs" | "mcps" | "automations" | "cycles" | "blueprint" | "judges" | "self-improvement" | "benchmarks" | "metrics" | "dashboard" | "definition")] => {
            call("home", "setPrimary", &[primary_of(s)]);
            js::set_str(&mjs::store_ref(STORE), "section", s);
            crate::components::factory_defs::reset_section(s);
            if navigated {
                crate::components::factory::refresh_section(s);
            }
            if *s == "blueprint" {
                js::call(&mjs::store_ref("factory"), "setBlueprintRun", &[JsValue::from_str("")]);
            }
        }
        ["judges", id, tab] => {
            call("home", "setPrimary", &["judges"]);
            js::set_str(&mjs::store_ref(STORE), "section", "judges");
            crate::components::factory_defs::open_judge_from_route(id, tab);
        }
        ["cycles", id, "metrics"] => {
            call("home", "setPrimary", &["cycle-metrics"]);
            js::set_str(&mjs::store_ref(STORE), "section", "cycles");
            let s = mjs::store_ref(STORE);
            let team = js::get_str(&s, "team");
            let slug = js::get_str(&s, "slug");
            js::call(
                &mjs::store_ref("cycleMetrics"),
                "cmOpen",
                &[JsValue::from_str(&team), JsValue::from_str(&slug), JsValue::from_str(id)],
            );
        }
        [section, item] if matches!(*section, "blueprint" | "cycles" | "workers" | "judges" | "self-improvement" | "benchmarks" | "metrics" | "dashboard" | "definition") => {
            let section = if *section == "cycles" { "blueprint" } else { section };
            call("home", "setPrimary", &[primary_of(section)]);
            js::set_str(&mjs::store_ref(STORE), "section", section);
            if section == "blueprint" {
                let f = mjs::store_ref("factory");
                js::call(&f, "setBlueprintRun", &[JsValue::from_str(item)]);
            } else {
                if navigated { crate::components::factory::refresh_section(section); }
                crate::components::factory_defs::open_from_route(section, item);
            }
        }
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
    let on_show = wasm_bindgen::closure::Closure::wrap(Box::new(move |_ev: JsValue| {
        if !rustex1_kit::lifecycle::am_current() {
            return;
        }
        apply_uri(&current_path(), true);
    }) as Box<dyn FnMut(JsValue)>)
    .into_js_value();
    js::call(&js::global(), "addEventListener", &[JsValue::from_str("pageshow"), on_show]);
}

pub fn register() {
    // URL scope wins at boot (loaders read the store before syncRoute runs);
    // fall back to the remembered scope.
    let (url_team, url_slug) = url_scope();
    let (team, slug) = if url_team.is_empty() {
        (saved("chat.scope.team", ""), saved("chat.scope.activity", ""))
    } else {
        (url_team, url_slug)
    };
    let mut d = Def::new().named("scope store");
    d.str("team", &team)
        .str("slug", &slug)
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
        .method("showRunBlueprint", show_run_blueprint)
        .method("openCycleMetrics", open_cycle_metrics)
        .method("openItem", open_item)
        .method("route", route)
        .method("syncRoute", sync_route)
        .method("scopeRows", rows);
    mjs::store(STORE, &d.finish());
}
