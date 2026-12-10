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
            mjs::redraw();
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
        mjs::redraw();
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
fn go(_this: JsValue, args: js_sys::Array) -> JsValue {
    let section = js::arg_str(&args, 0);
    let s = mjs::store_ref(STORE);
    let team = js::get_str(&s, "team");
    let slug = js::get_str(&s, "slug");
    let home = mjs::store_ref("home");
    js::set_str(&home, "primary", primary_of(&section));
    js::set_str(&s, "section", &section);
    if !team.is_empty() {
        let _ = slug;
        mjs::router_set(&format!("/factory/{team}/{section}"));
    }
    mjs::redraw();
    JsValue::UNDEFINED
}

/// Called by the `/factory/:team/:section` route before the page loads: adopt
/// the URL's scope, then let the loaders run.
fn route(_this: JsValue, args: js_sys::Array) -> JsValue {
    let team = js::arg_str(&args, 0);
    let section = js::arg_str(&args, 1);
    let s = mjs::store_ref(STORE);
    if !team.is_empty() && js::get_str(&s, "team") != team {
        js::set_str(&s, "team", &team);
        remember("chat.scope.team", &team);
        let f = mjs::store_ref("factory");
        js::set_str(&f, "team", &team);
    }
    js::set_str(&s, "section", &section);
    let home = mjs::store_ref("home");
    let primary = primary_of(&section);
    if !primary.is_empty() {
        js::set_str(&home, "primary", primary);
    }
    crate::components::factory::reload_scope();
    mjs::redraw();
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

pub fn register() {
    let mut d = Def::new().named("scope store");
    d.str("team", &saved("chat.scope.team", ""))
        .str("slug", &saved("chat.scope.factory", ""))
        .str("section", "runs")
        .str("filter", "")
        .bool("open", false)
        .val("teams", &js_sys::Array::new().into())
        .method("load", load)
        .method("pick", pick)
        .method("toggle", toggle)
        .method("search", set_filter)
        .method("go", go)
        .method("route", route)
        .method("scopeRows", rows);
    mjs::store(STORE, &d.finish());
}
