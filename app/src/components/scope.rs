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
        "blueprint" => "blueprint",
        "workers" => "workers",
        "automations" => "automations",
        "scorers" => "scorers",
        "self-improvement" => "self-improvement",
        "benchmarks" => "benchmarks",
        "definition" => "definition",
        "webhooks" => "automations",
        _ => "",
    }
}

fn load(_this: JsValue, _args: js_sys::Array) -> JsValue {
    api::factory_get("teams", "", |v| {
        let s = mjs::store_ref(STORE);
        let teams = js_sys::Array::try_from(js::get(&v, "teams")).unwrap_or_default();
        js::set(&s, "teams", &teams.clone().into());

        // Keep the remembered scope when the caller still belongs to that team
        // and that team still has the factory; otherwise take the first one.
        let want_team = js::get_str(&s, "team");
        let want_factory = js::get_str(&s, "slug");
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
        let factories = js_sys::Array::try_from(js::get(&team, "factories")).unwrap_or_default();
        let mut factory = String::new();
        if !want_factory.is_empty() && team_slug == want_team {
            for f in factories.iter() {
                if js::get_str(&f, "slug") == want_factory {
                    factory = want_factory.clone();
                }
            }
        }
        if factory.is_empty() {
            factory = js::get_str(&factories.get(0), "slug");
        }
        pick_impl(&s, &team_slug, &factory);
    });
    JsValue::UNDEFINED
}

fn pick_impl(s: &JsValue, team: &str, factory: &str) {
    js::set_str(s, "team", team);
    js::set_str(s, "slug", factory);
    remember("chat.scope.team", team);
    remember("chat.scope.factory", factory);
    let f = mjs::store_ref("factory");
    js::set_str(&f, "team", team);
    js::set_str(&f, "slug", factory);
    js::set_str(&f, "pathDraft", "");
    crate::components::factory::seed_path(team, factory);
    crate::components::factory::reload_scope();
}

fn pick(_this: JsValue, args: js_sys::Array) -> JsValue {
    let team = js::arg_str(&args, 0);
    let factory = js::arg_str(&args, 1);
    let s = mjs::store_ref(STORE);
    pick_impl(&s, &team, &factory);
    js::set_bool(&s, "open", false);
    let on_factory_page = js::get_str(&js::get(&js::global(), "location"), "pathname").starts_with("/factory/");
    let section = js::get_str(&s, "section");
    let section = if on_factory_page && !section.is_empty() { section } else { "runs".to_string() };
    go(JsValue::UNDEFINED, js_sys::Array::of1(&JsValue::from_str(&section)));
    JsValue::UNDEFINED
}

pub fn adopt(team: &str, factory: &str, session: &str) {
    let s = mjs::store_ref(STORE);
    let location = js::get(&js::global(), "location");
    let on_its_page = session_in_path(&js::get_str(&location, "pathname")).as_deref() == Some(session);
    if !on_its_page || team.is_empty() || factory.is_empty() || (js::get_str(&s, "team") == team && js::get_str(&s, "slug") == factory) {
        return;
    }
    pick_impl(&s, team, factory);
    let target = format!("{}{}", session_path(session), js::get_str(&location, "search"));
    js::call(&js::get(&js::global(), "history"), "replaceState", &[JsValue::NULL, JsValue::from_str(""), JsValue::from_str(&target)]);
    mjs::redraw();
}

pub fn session_path(id: &str) -> String {
    factory_path("runs", id).unwrap_or_else(|| {
        format!("/runs/{}", js_sys::encode_uri_component(id).as_string().unwrap_or_default())
    })
}

pub fn session_in_path(path: &str) -> Option<String> {
    let parts: Vec<&str> = path.trim_matches('/').split('/').collect();
    let raw = match parts.as_slice() {
        ["runs", id] if *id != "job" => *id,
        ["factory", _, _, "runs", id] => *id,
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

pub fn factory_path(section: &str, item: &str) -> Option<String> {
    let s = mjs::store_ref(STORE);
    let (team, factory) = (js::get_str(&s, "team"), js::get_str(&s, "slug"));
    if team.is_empty() || factory.is_empty() {
        return None;
    }
    let enc = |v: &str| js_sys::encode_uri_component(v).as_string().unwrap_or_default();
    Some(if item.is_empty() {
        format!("/factory/{}/{}/{section}", enc(&team), enc(&factory))
    } else {
        format!("/factory/{}/{}/{section}/{}", enc(&team), enc(&factory), enc(item))
    })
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
    if let Some(path) = factory_path(&js::arg_str(&args, 0), &js::arg_str(&args, 1)) {
        mjs::router_set(&path);
        apply_uri(&path, true);
        mjs::redraw();
    }
    JsValue::UNDEFINED
}

fn show_run_blueprint(_this: JsValue, args: js_sys::Array) -> JsValue {
    let session = js::arg_str(&args, 0);
    if session.is_empty() {
        return JsValue::UNDEFINED;
    }
    let s = mjs::store_ref(STORE);
    let requested_team = js::arg_str(&args, 1);
    let requested_slug = js::arg_str(&args, 2);
    let team = if requested_team.is_empty() { js::get_str(&s, "team") } else { requested_team };
    let slug = if requested_slug.is_empty() { js::get_str(&s, "slug") } else { requested_slug };
    if team.is_empty() || slug.is_empty() {
        return JsValue::UNDEFINED;
    }
    let enc = |v: &str| js_sys::encode_uri_component(v).as_string().unwrap_or_default();
    let path = format!("/factory/{}/{}/blueprint/{}", enc(&team), enc(&slug), enc(&session));
    mjs::router_set(&path);
    apply_uri(&path, true);
    mjs::redraw();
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
    crate::components::factory_defs::close_forms();
    crate::components::factory_defs::reset_section(&section);
    let _ = (team, slug);
    if let Some(path) = factory_path(&section, "") {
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
        let f = mjs::store_ref("factory");
        js::set_str(&f, "team", &team);
        load(JsValue::UNDEFINED, js_sys::Array::new());
    } else {
        crate::components::factory::reload_scope();
    }
    // Whatever path set the scope, make sure its runs are loaded.
    call("factory", "refresh", &[]);
    JsValue::UNDEFINED
}

fn is_section(segment: &str) -> bool {
    !primary_of(segment).is_empty()
}

fn rows(_this: JsValue, _args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    let filter = js::get_str(&s, "filter").to_lowercase();
    let teams = js_sys::Array::try_from(js::get(&s, "teams")).unwrap_or_default();
    let out = js_sys::Array::new();
    for t in teams.iter() {
        let slug = js::get_str(&t, "slug");
        let name = js::get_str(&t, "name");
        let factories = js_sys::Array::try_from(js::get(&t, "factories")).unwrap_or_default();
        let team_matches = filter.is_empty() || name.to_lowercase().contains(&filter);
        let match_factories = js_sys::Array::new();
        for f in factories.iter() {
            let fname = js::get_str(&f, "slug");
            if team_matches || fname.to_lowercase().contains(&filter) {
                match_factories.push(&f);
            }
        }
        if !team_matches && match_factories.length() == 0 {
            continue;
        }
        let row = js::obj();
        js::set_str(&row, "slug", &slug);
        js::set_str(&row, "name", &name);
        js::set(&row, "factories", &match_factories);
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
        ["factory", team, rest @ ..] if !rest.is_empty() => {
            let (factory, section, item, legacy) = match rest {
                [section] => ("", *section, "", true),
                [a, b] if is_section(a) => ("", *a, *b, true),
                [factory, section] => (*factory, *section, "", false),
                [factory, section, item, ..] => (*factory, *section, *item, false),
                [] => ("", "", "", true),
            };
            js::set_bool(
                &mjs::store_ref(STORE),
                "groupView",
                section == "chats" && !item.is_empty(),
            );
            let args = js_sys::Array::new();
            args.push(&JsValue::from_str(team));
            args.push(&JsValue::from_str(section));
            args.push(&JsValue::from_str(factory));
            route(JsValue::UNDEFINED, args);
            crate::components::factory_defs::clear_pending();
            let file = crate::permalink::query_param("file");
            let is_edit = rest.get(3) == Some(&"edit");
            if section == "blueprint" && !item.is_empty() && !is_edit {
                call("home", "setPrimary", &["blueprint"]);
                let f = mjs::store_ref("factory");
                js::call(&f, "setBlueprintRun", &[JsValue::from_str(item)]);
            } else if section == "blueprint" && item.is_empty() {
                call("home", "setPrimary", &["blueprint"]);
                let f = mjs::store_ref("factory");
                js::call(&f, "setBlueprintRun", &[JsValue::from_str("")]);
            } else if section == "runs" && !item.is_empty() && is_edit {
                let live = mjs::store_ref("live");
                if navigated && js::get_str(&live, "activeId") != *item {
                    crate::components::live::open_session_by_id(item);
                }
                js::call(&live, "openSessionEditor", &[]);
                call("home", "setPrimary", &["session-edit"]);
            } else if section == "runs" && !item.is_empty() {
                call("home", "setPrimary", &[""]);
                let live = mjs::store_ref("live");
                if navigated && js::get_str(&live, "activeId") != *item {
                    crate::components::live::open_session_public(js_sys::Array::of1(&JsValue::from_str(item)));
                }
            } else if section == "prs" && item == "new" {
                call("vcs", "showPrForm", &[rest.get(3).copied().unwrap_or("")]);
            } else if section == "prs" && !item.is_empty() && rest.get(3).is_some() {
                call("vcs", "showPr", &[item, rest[3]]);
            } else if !item.is_empty() {
                crate::components::factory_defs::open_from_route(section, item);
            } else {
                crate::components::factory_defs::close_forms();
                if section == "definition" && !file.is_empty() {
                    crate::components::factory_defs::open_from_route(section, &file);
                } else {
                    crate::components::factory_defs::reset_section(section);
                }
            }
            if legacy {
                if let Some(path) = factory_path(section, item) {
                    let search = js::get_str(&js::get(&js::global(), "location"), "search");
                    js::call(&js::get(&js::global(), "history"), "replaceState", &[JsValue::NULL, JsValue::from_str(""), JsValue::from_str(&format!("{path}{search}"))]);
                }
            }
        }
        ["runs", "job", id] => call("jobs", "openRun", &[id]),
        ["runs"] => call("home", "setPrimary", &["runs"]),
        ["runs", session, "edit"] => {
            let live = mjs::store_ref("live");
            if navigated && js::get_str(&live, "activeId") != *session {
                crate::components::live::open_session_by_id(session);
            }
            js::call(&live, "openSessionEditor", &[]);
            call("home", "setPrimary", &["session-edit"]);
        }
        ["runs", session] => {
            call("home", "setPrimary", &[""]);
            let live = mjs::store_ref("live");
            if navigated && js::get_str(&live, "activeId") != *session {
                let args = js_sys::Array::new();
                args.push(&JsValue::from_str(session));
                crate::components::live::open_session_public(args);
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
        .str("slug", &saved("chat.scope.factory", ""))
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
        .method("openItem", open_item)
        .method("route", route)
        .method("syncRoute", sync_route)
        .method("scopeRows", rows);
    mjs::store(STORE, &d.finish());
}
