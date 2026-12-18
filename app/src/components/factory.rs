use wasm_bindgen::{JsCast, JsValue};

use rustex1_kit::mjs::Def;
use rustex1_kit::{js, mjs};

use crate::api;

pub const STORE: &str = "factory";
pub const EXPR: &str = "$store.factory";

thread_local! {
    static RUNS_TOPIC: std::cell::RefCell<JsValue> = const { std::cell::RefCell::new(JsValue::UNDEFINED) };
    static RUNS_REVISION: std::cell::Cell<u64> = const { std::cell::Cell::new(0) };
}

fn set_runs(list: js_sys::Array) {
    let s = mjs::store_ref(STORE);
    js::set(&s, "runs", &list.into());
}

fn load_runs(team: &str, slug: &str) {
    let revision = RUNS_REVISION.with(|v| v.get());
    RUNS_TOPIC.with(|topic| {
        let list = js::get(&js::get(&topic.borrow(), team), slug);
        if js_sys::Array::is_array(&list) { set_runs(js_sys::Array::from(&list)); }
    });
    let query = format!("team={team}&slug={slug}");
    let (team, slug) = (team.to_string(), slug.to_string());
    api::factory_get("cycles", &query, move |v| {
        let s = mjs::store_ref(STORE);
        if js::get_str(&s, "team") != team || js::get_str(&s, "slug") != slug {
            return;
        }
        if RUNS_REVISION.with(|v| v.get()) != revision { return; }
        let runs = js::get(&v, "runs");
        let list = js_sys::Array::try_from(runs).unwrap_or_default();
        set_runs(list);
    });
}

pub fn apply_runs_topic(value: &JsValue) {
    RUNS_REVISION.with(|v| v.set(v.get().wrapping_add(1)));
    RUNS_TOPIC.with(|topic| *topic.borrow_mut() = value.clone());
    let s = mjs::store_ref(STORE);
    let list = js::get(&js::get(value, &js::get_str(&s, "team")), &js::get_str(&s, "slug"));
    if js_sys::Array::is_array(&list) {
        set_runs(js_sys::Array::from(&list));
        mjs::redraw();
    }
}

fn load(_this: JsValue, _args: js_sys::Array) -> JsValue {
    api::factory_get("teams", "", |v| {
        let s = mjs::store_ref(STORE);
        let scope = mjs::store_ref("scope");
        let scope_team = js::get_str(&scope, "team");
        let want_team = if scope_team.is_empty() { js::get_str(&s, "team") } else { scope_team };
        let want_factory = js::get_str(&s, "slug");
        let teams = js_sys::Array::try_from(js::get(&v, "teams")).unwrap_or_default();
        let mut team: JsValue = js::obj().into();
        for t in teams.iter() {
            if js::get_str(&t, "slug") == want_team { team = t; }
        }
        if js::get_str(&team, "slug").is_empty() {
            team = teams.get(0);
        }
        let team_slug = js::get_str(&team, "slug");
        if team_slug.is_empty() {
            set_runs(js_sys::Array::new());
            return;
        }
        let factories = js_sys::Array::try_from(js::get(&team, "factories")).unwrap_or_default();
        let mut factory = String::new();
        if !want_factory.is_empty() && team_slug == want_team {
            for f in factories.iter() {
                if js::get_str(&f, "slug") == want_factory { factory = want_factory.clone(); }
            }
        }
        if factory.is_empty() {
            factory = js::get_str(&factories.get(0), "slug");
        }
        if js::get_str(&s, "team") != team_slug || js::get_str(&s, "slug") != factory {
            js::set_str(&s, "team", &team_slug);
            js::set_str(&s, "slug", &factory);
            js::set_str(&s, "pathDraft", "");
            seed_path(&team_slug, &factory);
        }
        if factory.is_empty() {
            js::set_str(&s, "team", &team_slug);
            js::set_str(&s, "slug", "");
            js::set_str(&s, "pathDraft", "");
            set_runs(js_sys::Array::new());
            js::set(&s, "blueprint", &js::obj().into());
            js::set(&s, "scorers", &js_sys::Array::new().into());
            js::set(&s, "suggestions", &js_sys::Array::new().into());
            js::set(&s, "suites", &js_sys::Array::new().into());
            js::set(&s, "metrics", &js::obj().into());
            js::set(&s, "metricsView", &js::obj().into());
            js::set_str(&s, "metricUser", "");
            js::set_str(&s, "metricTrigger", "");
            js::set(&s, "webhooks", &js_sys::Array::new().into());
            js::set(&s, "automations", &js_sys::Array::new().into());
            js::set(&s, "workerDefs", &js_sys::Array::new().into());
            js::set(&s, "files", &js_sys::Array::new().into());
            js::set(&s, "runners", &js_sys::Array::new().into());
            mjs::redraw();
            return;
        }
        load_runs(&team_slug, &factory);
        load_run_blueprint();
        reload_scope();
    });
    JsValue::UNDEFINED
}

fn refresh(_this: JsValue, _args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    let team = js::get_str(&s, "team");
    let slug = js::get_str(&s, "slug");
    if team.is_empty() || slug.is_empty() {
        load(JsValue::UNDEFINED, js_sys::Array::new());
    } else {
        load_runs(&team, &slug);
    }
    JsValue::UNDEFINED
}

fn set_tab(_this: JsValue, args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    js::set_str(&s, "tab", &js::arg_str(&args, 0));
    mjs::redraw();
    JsValue::UNDEFINED
}

fn load_scorers(_this: JsValue, _args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    let team = js::get_str(&s, "team");
    let slug = js::get_str(&s, "slug");
    if team.is_empty() || slug.is_empty() {
        return JsValue::UNDEFINED;
    }
    let q = format!("team={team}&slug={slug}");
    api::factory_get("scorers", &q, |v| {
        let s = mjs::store_ref(STORE);
        js::set(&s, "scorers", &js::get(&v, "scorers"));
    });
    JsValue::UNDEFINED
}

fn open_scorer(_this: JsValue, args: js_sys::Array) -> JsValue {
    let slug = js::arg_str(&args, 0);
    let s = mjs::store_ref(STORE);
    let team = js::get_str(&s, "team");
    let factory = js::get_str(&s, "slug");
    if team.is_empty() || factory.is_empty() || slug.is_empty() {
        return JsValue::UNDEFINED;
    }
    js::set_str(&s, "scorerSlug", &slug);
    crate::components::factory_defs::push_route("scorers", &slug);
    let q = format!("team={team}&slug={factory}&scorer={slug}");
    api::factory_get("scorer", &q, |v| {
        let s = mjs::store_ref(STORE);
        js::set(&s, "scorer", &v);
        js::set_str(&mjs::store_ref("home"), "primary", "scorer");
        mjs::redraw();
    });
    JsValue::UNDEFINED
}

fn close_scorer(_this: JsValue, _args: js_sys::Array) -> JsValue {
    crate::components::factory_defs::push_route("scorers", "");
    js::set_str(&mjs::store_ref("home"), "primary", "scorers");
    mjs::redraw();
    JsValue::UNDEFINED
}

fn score_run(_this: JsValue, args: js_sys::Array) -> JsValue {
    let scorer = js::arg_str(&args, 0);
    let session = js::arg_str(&args, 1);
    let s = mjs::store_ref(STORE);
    let team = js::get_str(&s, "team");
    let slug = js::get_str(&s, "slug");
    let payload = js::obj();
    js::set_str(&payload, "team", &team);
    js::set_str(&payload, "slug", &slug);
    js::set_str(&payload, "scorer", &scorer);
    js::set_str(&payload, "session", &session);
    api::factory_post("scorer-run", &payload, |_| {});
    for ms in [1200.0, 3000.0] {
        let cb = js::cb_void(move |_this, _args| {
            let s = mjs::store_ref(STORE);
            let slug = js::get_str(&s, "scorerSlug");
            let args = js_sys::Array::new();
            args.push(&slug.into());
            open_scorer(JsValue::UNDEFINED, args);
        });
        js::call_global("setTimeout", &[cb, JsValue::from_f64(ms)]);
    }
    JsValue::UNDEFINED
}

fn scorer_chart(_this: JsValue, _args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    let scorer = js::get(&s, "scorer");
    crate::components::chart_line::layout(js::get(&scorer, "series"))
}

fn load_suggestions(_this: JsValue, _args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    let team = js::get_str(&s, "team");
    let slug = js::get_str(&s, "slug");
    if team.is_empty() || slug.is_empty() {
        return JsValue::UNDEFINED;
    }
    let q = format!("team={team}&slug={slug}");
    api::factory_get("suggestions", &q, |v| {
        let s = mjs::store_ref(STORE);
        js::set(&s, "suggestions", &js::get(&v, "suggestions"));
        js::set(&s, "suggestionCounts", &js::get(&v, "counts"));
    });
    JsValue::UNDEFINED
}

fn suggestion_tab(_this: JsValue, args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    let tab = js::arg_str(&args, 0);
    js::set_str(&s, "suggestionTab", &tab);
    crate::components::factory_defs::push_route("self-improvement", &tab);
    mjs::redraw();
    JsValue::UNDEFINED
}

fn suggestion_rows(_this: JsValue, _args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    let tab = js::get_str(&s, "suggestionTab");
    let rows = js_sys::Array::try_from(js::get(&s, "suggestions")).unwrap_or_default();
    let out = js_sys::Array::new();
    for row in rows.iter() {
        if tab.is_empty() || js::get_str(&row, "status") == tab {
            out.push(&row);
        }
    }
    out.into()
}

fn set_suggestion(_this: JsValue, args: js_sys::Array) -> JsValue {
    let id = js::arg_str(&args, 0);
    let status = js::arg_str(&args, 1);
    let s = mjs::store_ref(STORE);
    let team = js::get_str(&s, "team");
    let slug = js::get_str(&s, "slug");
    let payload = js::obj();
    js::set_str(&payload, "team", &team);
    js::set_str(&payload, "slug", &slug);
    js::set_str(&payload, "id", &id);
    js::set_str(&payload, "status", &status);
    api::factory_post("suggestion-set", &payload, |v| {
        let s = mjs::store_ref(STORE);
        js::set(&s, "suggestions", &js::get(&v, "suggestions"));
        js::set(&s, "suggestionCounts", &js::get(&v, "counts"));
        mjs::redraw();
    });
    JsValue::UNDEFINED
}

fn run_self_improvement(_this: JsValue, _args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    let team = js::get_str(&s, "team");
    let slug = js::get_str(&s, "slug");
    let payload = js::obj();
    js::set_str(&payload, "team", &team);
    js::set_str(&payload, "slug", &slug);
    api::factory_post("si-run", &payload, |v| {
        let session = js::get_str(&v, "session");
        if !session.is_empty() {
            let args = js_sys::Array::new();
            args.push(&session.into());
            crate::components::live::open_session_public(args);
        }
    });
    JsValue::UNDEFINED
}

/// Seed the Factory page's path input from the factory record (the scope's
/// storage location), without touching the file itself.
pub fn seed_path(team: &str, slug: &str) {
    if team.is_empty() || slug.is_empty() {
        return;
    }
    let q = format!("team={team}&slug={slug}");
    api::factory_get("factory", &q, |v| {
        let s = mjs::store_ref(STORE);
        let f = js::get(&v, "factory");
        js::set_str(&s, "pathDraft", &js::get_str(&f, "sourcePath"));
    });
}

/// Reload every factory-scoped collection for the scope the `scope` store just
/// adopted (called from `scope::pick`).
pub fn reload_scope() {
    js::call(&mjs::store_ref("agents"), "loadAgents", &[]);
    let s = mjs::store_ref(STORE);
    let team = js::get_str(&s, "team");
    let slug = js::get_str(&s, "slug");
    if team.is_empty() || slug.is_empty() {
        return;
    }
    load_runs(&team, &slug);
    load_run_blueprint();
    crate::components::live::reload_run_detail();
    load_scorers(JsValue::UNDEFINED, js_sys::Array::new());
    load_suggestions(JsValue::UNDEFINED, js_sys::Array::new());
    load_suites(JsValue::UNDEFINED, js_sys::Array::new());
    load_metrics(JsValue::UNDEFINED, js_sys::Array::new());
    crate::components::factory_defs::reload_defs();
    load_runners(JsValue::UNDEFINED, js_sys::Array::new());
    crate::components::factory_defs::try_pending();
}

fn load_runners(_this: JsValue, _args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    let team = js::get_str(&s, "team");
    let slug = js::get_str(&s, "slug");
    if team.is_empty() || slug.is_empty() {
        return JsValue::UNDEFINED;
    }
    let q = format!("team={team}&slug={slug}");
    api::factory_get("runners", &q, |v| {
        let s = mjs::store_ref(STORE);
        js::set(&s, "runners", &js::get(&v, "runners"));
    });
    JsValue::UNDEFINED
}

fn load_suites(_this: JsValue, _args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    let team = js::get_str(&s, "team");
    let slug = js::get_str(&s, "slug");
    if team.is_empty() || slug.is_empty() {
        return JsValue::UNDEFINED;
    }
    let q = format!("team={team}&slug={slug}");
    api::factory_get("benchmarks", &q, |v| {
        let s = mjs::store_ref(STORE);
        js::set(&s, "suites", &js::get(&v, "suites"));
    });
    JsValue::UNDEFINED
}

fn open_suite(_this: JsValue, args: js_sys::Array) -> JsValue {
    let suite = js::arg_str(&args, 0);
    let s = mjs::store_ref(STORE);
    let team = js::get_str(&s, "team");
    let factory = js::get_str(&s, "slug");
    if team.is_empty() || factory.is_empty() || suite.is_empty() {
        return JsValue::UNDEFINED;
    }
    js::set_str(&s, "suiteSlug", &suite);
    crate::components::factory_defs::push_route("benchmarks", &suite);
    let q = format!("team={team}&slug={factory}&suite={suite}");
    api::factory_get("benchmark", &q, |v| {
        let s = mjs::store_ref(STORE);
        js::set(&s, "suite", &v);
        js::set_str(&mjs::store_ref("home"), "primary", "benchmark");
        mjs::redraw();
    });
    JsValue::UNDEFINED
}

fn close_suite(_this: JsValue, _args: js_sys::Array) -> JsValue {
    crate::components::factory_defs::push_route("benchmarks", "");
    js::set_str(&mjs::store_ref("home"), "primary", "benchmarks");
    mjs::redraw();
    JsValue::UNDEFINED
}

fn run_suite(_this: JsValue, args: js_sys::Array) -> JsValue {
    let suite = js::arg_str(&args, 0);
    let s = mjs::store_ref(STORE);
    let team = js::get_str(&s, "team");
    let slug = js::get_str(&s, "slug");
    let payload = js::obj();
    js::set_str(&payload, "team", &team);
    js::set_str(&payload, "slug", &slug);
    js::set_str(&payload, "suite", &suite);
    api::factory_post("benchmark-run", &payload, |_| {});
    for ms in [4000.0, 20000.0, 60000.0] {
        let cb = js::cb_void(move |_t, _a| {
            let s = mjs::store_ref(STORE);
            let slug = js::get_str(&s, "suiteSlug");
            let args = js_sys::Array::new();
            args.push(&slug.into());
            open_suite(JsValue::UNDEFINED, args);
        });
        js::call_global("setTimeout", &[cb, JsValue::from_f64(ms)]);
    }
    JsValue::UNDEFINED
}

fn result_rows(_this: JsValue, _args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    let suite = js::get(&s, "suite");
    let runs = js_sys::Array::try_from(js::get(&suite, "runs")).unwrap_or_default();
    let out = js_sys::Array::new();
    for run in runs.iter() {
        let run_id = js::get_str(&run, "id");
        let short = run_id.chars().rev().take(6).collect::<String>().chars().rev().collect::<String>();
        let results = js_sys::Array::try_from(js::get(&run, "results")).unwrap_or_default();
        for r in results.iter() {
            let row = js::obj();
            let config = js::get_str(&r, "config");
            js::set_str(&row, "run", &short);
            js::set_str(&row, "config", config.rsplit(':').next().unwrap_or(&config));
            js::set_num(&row, "passed", js::get_num(&r, "passed"));
            js::set_num(&row, "trials", js::get_num(&r, "trials"));
            js::set_num(&row, "correctness", js::get_num(&r, "correctness"));
            js::set_num(&row, "durationMs", js::get_num(&r, "durationMs"));
            js::set_num(&row, "cost", js::get_num(&r, "cost"));
            js::set_str(&row, "key", &format!("{run_id}-{config}"));
            out.push(&row);
        }
    }
    out.into()
}

fn suite_chart(_this: JsValue, _args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    let suite = js::get(&s, "suite");
    let runs = js_sys::Array::try_from(js::get(&suite, "runs")).unwrap_or_default();
    let latest = js::get(&runs.get(0), "results");
    crate::components::dot_plot::layout(latest)
}

fn load_metrics(_this: JsValue, _args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    let team = js::get_str(&s, "team");
    let slug = js::get_str(&s, "slug");
    let range = js::get_str(&s, "metricRange");
    if team.is_empty() || slug.is_empty() {
        return JsValue::UNDEFINED;
    }
    let enc = |v: String| js_sys::encode_uri_component(&v).as_string().unwrap_or_default();
    let user = enc(js::get_str(&s, "metricUser"));
    let trigger = enc(js::get_str(&s, "metricTrigger"));
    let q = format!("team={team}&slug={slug}&range={range}&user={user}&trigger={trigger}");
    api::factory_get("metrics", &q, |v| {
        let s = mjs::store_ref(STORE);
        js::set(&s, "metrics", &v);
        show_metrics(&s);
    });
    JsValue::UNDEFINED
}

fn show_metrics(s: &JsValue) {
    let view = crate::components::metrics_page::view(
        &js::get(s, "metrics"),
        &js::get_str(s, "metricTab"),
        &js::get(s, "metricHidden"),
    );
    js::set(s, "metricsView", &view);
}

fn set_metric_filter(_this: JsValue, args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    js::set_str(&s, &js::arg_str(&args, 0), &js::arg_str(&args, 1));
    load_metrics(JsValue::UNDEFINED, js_sys::Array::new());
    mjs::redraw();
    JsValue::UNDEFINED
}

fn toggle_series(_this: JsValue, args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    let key = format!("{}/{}", js::arg_str(&args, 0), js::arg_str(&args, 1));
    let hidden = js::get(&s, "metricHidden");
    js::set_bool(&hidden, &key, !js::get_bool(&hidden, &key));
    show_metrics(&s);
    mjs::redraw();
    JsValue::UNDEFINED
}

fn set_metric_tab(_this: JsValue, args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    let tab = js::arg_str(&args, 0);
    js::set_str(&s, "metricTab", &tab);
    show_metrics(&s);
    crate::components::factory_defs::push_route("dashboard", &tab);
    mjs::redraw();
    JsValue::UNDEFINED
}

fn set_metric_range(_this: JsValue, args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    js::set_str(&s, "metricRange", &js::arg_str(&args, 0));
    load_metrics(JsValue::UNDEFINED, js_sys::Array::new());
    mjs::redraw();
    JsValue::UNDEFINED
}

fn apply_blueprint(s: &JsValue, bp: &JsValue) {
    let run = js::get(bp, "run");
    let run_id = js::get_num(&run, "runId");
    let run_session = js::get_str(&run, "sessionId");
    let cycle_id = if run_id > 0.0 { format!("{}", run_id as i64) } else { run_session }; 
    if !cycle_id.is_empty() && js::get_str(s, "blueprintRun") != cycle_id {
        js::set_str(s, "blueprintRun", &cycle_id);
    }
    if !cycle_id.is_empty() {
        let loc = js::get(&js::global(), "location");
        let path = js::get_str(&loc, "pathname");
        if path.contains("/blueprint/") || path.contains("/cycles/") {
            let team = js::get_str(s, "team");
            let slug = js::get_str(s, "slug");
            if !team.is_empty() && !slug.is_empty() && !path.ends_with(&format!("/{cycle_id}")) {
                let enc = |v: &str| js_sys::encode_uri_component(v).as_string().unwrap_or_default();
                let target = format!("/team/{}/activity/{}/cycles/{}", enc(&team), enc(&slug), enc(&cycle_id));
                js::call(&js::get(&js::global(), "history"), "replaceState", &[wasm_bindgen::JsValue::NULL, wasm_bindgen::JsValue::from_str(""), wasm_bindgen::JsValue::from_str(&target)]);
            }
        }
    }
    js::set(s, "blueprint", bp);
    SAVE_SEQ.with(|seq| seq.set(seq.get() + 1));
    let cb = wasm_bindgen::closure::Closure::once_into_js(move || {
        let doc = js::get(&js::global(), "document");
        let wrap = js::call(&doc, "querySelector", &[JsValue::from_str("#home .bp-graph-wrap")]);
        if !js::is_missing(&wrap) {
            let args = js_sys::Array::new();
            args.push(&wrap);
            fit_graph(JsValue::UNDEFINED, args);
        }
    });
    js::call_global("setTimeout", &[cb, JsValue::from_f64(100.0)]);
}

fn save_graph() {
    SAVE_SEQ.with(|seq| {
        let next = seq.get() + 1;
        seq.set(next);
        let cb = wasm_bindgen::closure::Closure::once_into_js(move || {
            if SAVE_SEQ.with(|seq| seq.get()) != next { return; }
            let s = mjs::store_ref(STORE);
            let bp = js::get(&s, "blueprint");
            let state = js::get(&bp, "graphState");
            let state = if js::is_missing(&state) { js::obj().into() } else { state };
            let pan = js::obj();
            js::set_num(&pan, "x", js::get_num(&s, "bpPanX"));
            js::set_num(&pan, "y", js::get_num(&s, "bpPanY"));
            let zoom = js::obj();
            js::set_num(&zoom, "z", js::get_num(&s, "bpZoom"));
            js::set(&state, "pan", &pan.into());
            js::set(&state, "zoom", &zoom.into());
            let graph = layout_cache();
            let nodes = js_sys::Array::try_from(js::get(&graph, "nodes")).unwrap_or_default();
            let positions = js::obj();
            for item in nodes.iter() {
                let p = js::obj();
                js::set_num(&p, "x", js::get_num(&item, "x"));
                js::set_num(&p, "y", js::get_num(&item, "y"));
                js::set(&positions, &js::get_str(&js::get(&item, "node"), "path"), &p.into());
            }
            js::set(&state, "nodes", &positions.into());
            js::set(&bp, "graphState", &state);
            let payload = js::obj();
            js::set_str(&payload, "team", &js::get_str(&s, "team"));
            js::set_str(&payload, "slug", &js::get_str(&s, "slug"));
            js::set(&payload, "state", &state);
            api::factory_post("graph-state", &payload.into(), |_| {});
        });
        js::call_global("setTimeout", &[cb, JsValue::from_f64(200.0)]);
    });
}

thread_local! {
    static SAVE_SEQ: std::cell::Cell<u32> = const { std::cell::Cell::new(0) };
    static DRAG: std::cell::RefCell<Option<(String, f64, f64, f64, f64)>> = const { std::cell::RefCell::new(None) };
    static MOVED: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    static BACKGROUND: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    static PAN: std::cell::RefCell<(f64, f64, f64, f64)> = const { std::cell::RefCell::new((0.0, 0.0, 0.0, 0.0)) };
}

fn bp_node(path: &str) -> JsValue {
    let s = mjs::store_ref(STORE);
    crate::components::blueprint_model::node_of(&js::get(&s, "blueprint"), path)
}

fn select_stage(_this: JsValue, args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    if MOVED.with(|m| m.replace(false)) { return JsValue::UNDEFINED; }
    js::set_str(&s, "bpHoverStage", "");
    js::set_str(&s, "bpHoverWorker", "");
    js::set_str(&s, "bpHoverEdge", "");
    let path = js::arg_str(&args, 0);
    if js::get_str(&s, "selectedStage") == path {
        js::set_str(&s, "selectedStage", "");
    } else {
        js::set_str(&s, "selectedStage", &path);
    }
    mjs::redraw();
    JsValue::UNDEFINED
}

fn clear_stage(_this: JsValue, _args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    js::set_str(&s, "selectedStage", "");
    mjs::redraw();
    JsValue::UNDEFINED
}

fn set_inspector_tab(_this: JsValue, args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    js::set_str(&s, "inspectorTab", &js::arg_str(&args, 0));
    mjs::redraw();
    JsValue::UNDEFINED
}

fn set_stage_tab(_this: JsValue, args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    js::set_str(&s, "stageTab", &js::arg_str(&args, 0));
    mjs::redraw();
    JsValue::UNDEFINED
}

fn toggle_inspector(_this: JsValue, _args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    js::set_bool(&s, "inspectorCollapsed", !js::get_bool(&s, "inspectorCollapsed"));
    mjs::redraw();
    JsValue::UNDEFINED
}

fn set_zoom(s: &JsValue, z: f64) {
    js::set_num(s, "bpZoom", z.clamp(0.05, 2.5));
}

fn zoom_in(_this: JsValue, _args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    let z = js::get_num(&s, "bpZoom");
    set_zoom(&s, if z <= 0.0 { 1.0 } else { z * 1.2 });
    save_graph();
    mjs::redraw();
    JsValue::UNDEFINED
}

fn zoom_out(_this: JsValue, _args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    let z = js::get_num(&s, "bpZoom");
    set_zoom(&s, if z <= 0.0 { 1.0 } else { z / 1.2 });
    save_graph();
    mjs::redraw();
    JsValue::UNDEFINED
}

fn fit_graph(_this: JsValue, args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    let el = js::arg(&args, 0);
    let wrap = js::call(&el, "closest", &[JsValue::from_str(".bp-graph-wrap")]);
    let page = js::call(&el, "closest", &[JsValue::from_str(".bp-page")]);
    // The inspector floats over the right edge; keep fitted content out from
    // under it.
    let panel_w = if js::is_missing(&page) {
        0.0
    } else {
        let panel = js::call(&page, "querySelector", &[JsValue::from_str(".bp-panel")]);
        if js::is_missing(&panel) { 0.0 } else { js::get_num(&panel, "offsetWidth") + 20.0 }
    };
    let w = if js::is_missing(&wrap) {
        0.0
    } else {
        (js::get_num(&wrap, "clientWidth") - panel_w).max(120.0)
    };
    let h = if js::is_missing(&wrap) { 0.0 } else { js::get_num(&wrap, "clientHeight") };
    let graph = layout_cache();
    let gw = js::get_num(&graph, "width");
    let gh = js::get_num(&graph, "height");
    if w <= 0.0 || h <= 0.0 || gw <= 0.0 || gh <= 0.0 {
        set_zoom(&s, 1.0);
        js::set_num(&s, "bpPanX", 10.0);
        js::set_num(&s, "bpPanY", 10.0);
        return JsValue::UNDEFINED;
    }
    let z = ((w - 24.0) / gw).min((h - 24.0) / gh).clamp(0.05, 2.5);
    set_zoom(&s, z);
    js::set_num(&s, "bpPanX", (w - gw * z) / 2.0 - js::get_num(&graph, "minX") * z);
    js::set_num(&s, "bpPanY", (h - gh * z) / 2.0 - js::get_num(&graph, "minY") * z);
    JsValue::UNDEFINED
}

fn fit_graph_user(this: JsValue, args: js_sys::Array) -> JsValue {
    let result = fit_graph(this, args);
    save_graph();
    result
}

fn layout_cache() -> JsValue {
    let s = mjs::store_ref(STORE);
    crate::components::blueprint_graph::layout(&js::get(&s, "blueprint"))
}

/// Wheel over the canvas zooms, anchored on the pointer: the point under the
/// cursor stays put. No modifier needed, and the page never scrolls underneath
/// (the handler is on the canvas only).
fn wheel(_this: JsValue, args: js_sys::Array) -> JsValue {
    let ev = js::arg(&args, 0);
    js::call(&ev, "preventDefault", &[]);
    let s = mjs::store_ref(STORE);
    let z0 = {
        let z = js::get_num(&s, "bpZoom");
        if z <= 0.0 { 1.0 } else { z }
    };
    let dy = js::get_num(&ev, "deltaY");
    let z1 = (if dy < 0.0 { z0 * 1.1 } else { z0 / 1.1 }).clamp(0.05, 2.5);
    if (z1 - z0).abs() < 1e-6 {
        return JsValue::UNDEFINED;
    }
    let wrap = js::get(&ev, "currentTarget");
    let rect = js::call(&wrap, "getBoundingClientRect", &[]);
    let mx = js::get_num(&ev, "clientX") - js::get_num(&rect, "left");
    let my = js::get_num(&ev, "clientY") - js::get_num(&rect, "top");
    let px = js::get_num(&s, "bpPanX");
    let py = js::get_num(&s, "bpPanY");
    let k = z1 / z0;
    js::set_num(&s, "bpPanX", mx - (mx - px) * k);
    js::set_num(&s, "bpPanY", my - (my - py) * k);
    set_zoom(&s, z1);
    save_graph();
    mjs::redraw();
    JsValue::UNDEFINED
}

fn pan_start(_this: JsValue, args: js_sys::Array) -> JsValue {
    let ev = js::arg(&args, 0);
    let target = js::get(&ev, "target");
    let node = js::call(&target, "closest", &[JsValue::from_str("[data-bp-node]")]);
    let ctl = js::call(&target, "closest", &[JsValue::from_str(".bp-controls")]);
    if !js::is_missing(&ctl) { return JsValue::UNDEFINED; }
    let s = mjs::store_ref(STORE);
    let x = js::get_num(&ev, "clientX");
    let y = js::get_num(&ev, "clientY");
    MOVED.with(|m| m.set(false));
    BACKGROUND.with(|b| b.set(crate::components::blueprint_graph::is_background(&target)));
    if !js::is_missing(&node) {
        let path = js::call(&node, "getAttribute", &[JsValue::from_str("data-path")]).as_string().unwrap_or_default();
        let graph = layout_cache();
        let nodes = js_sys::Array::try_from(js::get(&graph, "nodes")).unwrap_or_default();
        for item in nodes.iter() {
            if js::get_str(&js::get(&item, "node"), "path") == path {
                DRAG.with(|d| *d.borrow_mut() = Some((path.clone(), x, y, js::get_num(&item, "x"), js::get_num(&item, "y"))));
                break;
            }
        }
    } else {
        PAN.with(|p| *p.borrow_mut() = (x, y, js::get_num(&s, "bpPanX"), js::get_num(&s, "bpPanY")));
    }
    let capture = if js::is_missing(&node) { js::get(&ev, "currentTarget") } else { node };
    js::call(&capture, "setPointerCapture", &[js::get(&ev, "pointerId")]);
    JsValue::UNDEFINED
}

fn pan_move(_this: JsValue, args: js_sys::Array) -> JsValue {
    let ev = js::arg(&args, 0);
    let drag = DRAG.with(|d| d.borrow().clone());
    if let Some((path, x0, y0, px, py)) = drag {
        let dx = js::get_num(&ev, "clientX") - x0;
        let dy = js::get_num(&ev, "clientY") - y0;
        if dx.abs() + dy.abs() < 3.0 && !MOVED.with(|m| m.get()) { return JsValue::UNDEFINED; }
        MOVED.with(|m| m.set(true));
        let s = mjs::store_ref(STORE);
        let bp = js::get(&s, "blueprint");
        let state = js::get(&bp, "graphState");
        let state = if js::is_missing(&state) { js::obj().into() } else { state };
        let nodes = js::get(&state, "nodes");
        let nodes = if js::is_missing(&nodes) { js::obj().into() } else { nodes };
        let pos = js::obj();
        let z = js::get_num(&s, "bpZoom").max(0.05);
        js::set_num(&pos, "x", px + dx / z);
        js::set_num(&pos, "y", py + dy / z);
        js::set(&nodes, &path, &pos.into());
        js::set(&state, "nodes", &nodes);
        js::set(&bp, "graphState", &state);
        save_graph();
        mjs::redraw();
        return JsValue::UNDEFINED;
    }
    let (x0, y0, px, py) = PAN.with(|p| *p.borrow());
    if x0 == 0.0 && y0 == 0.0 {
        return JsValue::UNDEFINED;
    }
    let ev = js::arg(&args, 0);
    let dx = js::get_num(&ev, "clientX") - x0;
    let dy = js::get_num(&ev, "clientY") - y0;
    if dx.abs() + dy.abs() >= 3.0 {
        BACKGROUND.with(|b| b.set(false));
    }
    let s = mjs::store_ref(STORE);
    js::set_num(&s, "bpPanX", px + dx);
    js::set_num(&s, "bpPanY", py + dy);
    save_graph();
    mjs::redraw();
    JsValue::UNDEFINED
}

fn pan_end(_this: JsValue, args: js_sys::Array) -> JsValue {
    PAN.with(|p| *p.borrow_mut() = (0.0, 0.0, 0.0, 0.0));
    DRAG.with(|d| *d.borrow_mut() = None);
    if BACKGROUND.with(|b| b.replace(false)) && js::get_str(&js::arg(&args, 0), "type") == "pointerup" {
        clear_stage(JsValue::UNDEFINED, js_sys::Array::new());
    }
    JsValue::UNDEFINED
}

fn bp_key(_this: JsValue, args: js_sys::Array) -> JsValue {
    let ev = js::arg(&args, 0);
    let key = js::get_str(&ev, "key");
    let s = mjs::store_ref(STORE);
    let step = 40.0;
    match key.as_str() {
        "ArrowLeft" => js::set_num(&s, "bpPanX", js::get_num(&s, "bpPanX") + step),
        "ArrowRight" => js::set_num(&s, "bpPanX", js::get_num(&s, "bpPanX") - step),
        "ArrowUp" => js::set_num(&s, "bpPanY", js::get_num(&s, "bpPanY") + step),
        "ArrowDown" => js::set_num(&s, "bpPanY", js::get_num(&s, "bpPanY") - step),
        _ => return JsValue::UNDEFINED,
    }
    js::call(&ev, "preventDefault", &[]);
    save_graph();
    mjs::redraw();
    JsValue::UNDEFINED
}

fn bp_stage_node(_this: JsValue, _args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    let path = js::get_str(&s, "selectedStage");
    if path.is_empty() {
        return js::obj().into();
    }
    bp_node(&path)
}

fn bp_stage_runs(_this: JsValue, _args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    let path = js::get_str(&s, "selectedStage");
    let node = bp_stage_node(JsValue::UNDEFINED, js_sys::Array::new());
    let runs = js::get(&node, "runs");
    let out = js_sys::Array::new();
    if path == "start" || path.ends_with("/start") {
        let bp = js::get(&s, "blueprint");
        let run = js::get(&bp, "run");
        let session = js::get_str(&run, "sessionId");
        let run_id = js::get_num(&run, "runId");
        if !session.is_empty() && !js::is_missing(&run) && !run.is_null() {
            let row = js::obj();
            js::set_str(&row, "key", &format!("run:{}", run_id as i64));
            js::set_str(&row, "sessionId", &session);
            js::set_num(&row, "runId", run_id);
            let title = js::get_str(&run, "title");
            js::set_str(&row, "title", &if title.is_empty() { crate::components::scope::short_session(&session) } else { title });
            js::set_str(&row, "state", &js::get_str(&run, "state"));
            js::set_str(&row, "startedAt", &js::get_str(&run, "startedAt"));
            out.push(&row.into());
        }
    }
    if js_sys::Array::is_array(&runs) {
        for row in js_sys::Array::from(&runs).iter() {
            out.push(&row);
        }
    }
    out.into()
}

fn bp_stage_incoming(_this: JsValue, _args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    let path = js::get_str(&s, "selectedStage");
    crate::components::blueprint_model::edges_of(&js::get(&s, "blueprint"), "to", &path)
}

fn bp_stage_outgoing(_this: JsValue, _args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    let path = js::get_str(&s, "selectedStage");
    crate::components::blueprint_model::edges_of(&js::get(&s, "blueprint"), "from", &path)
}

fn bp_tree(_this: JsValue, _args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    crate::components::blueprint_model::stage_tree(&js::get(&s, "blueprint"))
}

fn bp_run_groups(_this: JsValue, _args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    crate::components::blueprint_model::run_groups(&js::get(&s, "blueprint"))
}

fn bp_workers(_this: JsValue, _args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    crate::components::blueprint_model::workers(&js::get(&s, "blueprint"))
}

/// A cycle row from the blueprint's Cycles tab: open the session when the stage ran
/// in one (its permalink is /runs/<session>), otherwise the pipeline run page.
fn open_session(_this: JsValue, args: js_sys::Array) -> JsValue {
    if js::arg_str(&args, 0).is_empty() {
        return JsValue::UNDEFINED;
    }
    crate::components::live::open_session_public(args);
    JsValue::UNDEFINED
}

fn open_run_row(_this: JsValue, args: js_sys::Array) -> JsValue {
    let session = js::arg_str(&args, 0);
    let raw = js::arg(&args, 1);
    let run_id = match raw.as_f64() {
        Some(n) => format!("{}", n as i64),
        None => js::arg_str(&args, 1),
    };
    if !session.is_empty() || (!run_id.is_empty() && run_id != "0") {
        let target = if !run_id.is_empty() && run_id != "0" { run_id } else { session };
        js::call(
            &mjs::store_ref("scope"),
            "showRunBlueprint",
            &[JsValue::from_str(&target)],
        );
        return JsValue::UNDEFINED;
    }
    let jobs = mjs::store_ref("jobs");
    js::call(&jobs, "openRun", &[JsValue::from_str(&run_id)]);
    JsValue::UNDEFINED
}

fn bp_run_age(_this: JsValue, args: js_sys::Array) -> JsValue {
    crate::components::live::rel_ago(JsValue::UNDEFINED, args)
}

fn worker_icon(this: JsValue, args: js_sys::Array) -> JsValue {
    let worker = js::arg_str(&args, 0);
    let bp = js::get(&mjs::store_ref(STORE), "blueprint");
    let icon = js::get_str(&js::get(&js::get(&bp, "workerStyles"), &worker), "icon");
    if icon.is_empty() { crate::components::live::icon_of(this, args) } else { icon.into() }
}

fn worker_accent(this: JsValue, args: js_sys::Array) -> JsValue {
    let worker = js::arg_str(&args, 0);
    let bp = js::get(&mjs::store_ref(STORE), "blueprint");
    let color = js::get_str(&js::get(&js::get(&bp, "workerStyles"), &worker), "accentColor");
    if color.is_empty() { crate::components::live::accent_of(this, args) } else { color.into() }
}

fn stage_appearance(_this: JsValue, args: js_sys::Array) -> JsValue {
    crate::components::blueprint_model::stage_appearance(&js::get(&mjs::store_ref(STORE), "blueprint"), &js::arg_str(&args, 0))
}

fn bp_graph(_this: JsValue, _args: js_sys::Array) -> JsValue {
    crate::components::blueprint_graph::layout_of(STORE, "blueprint").into()
}

std::thread_local! {
    static RUN_SEQ: std::cell::Cell<u64> = const { std::cell::Cell::new(0) };
}
fn run_seq_next() -> u64 {
    RUN_SEQ.with(|s| { let n = s.get() + 1; s.set(n); n })
}
fn run_seq() -> u64 {
    RUN_SEQ.with(|s| s.get())
}

fn load_run_blueprint() {
    let s = mjs::store_ref(STORE);
    let team = js::get_str(&s, "team");
    let slug = js::get_str(&s, "slug");
    let run = js::get_str(&s, "blueprintRun");
    if team.is_empty() || slug.is_empty() {
        return;
    }
    let q = if run.is_empty() {
        format!("team={team}&slug={slug}")
    } else {
        format!("team={team}&slug={slug}&run={run}")
    };
    let seq = run_seq_next();
    let want = run.clone();
    api::factory_get("blueprint", &q, move |v| {
        if seq != run_seq() || want != js::get_str(&mjs::store_ref(STORE), "blueprintRun") {
            return;
        }
        let s = mjs::store_ref(STORE);
        apply_blueprint(&s, &v);
    });
}

pub fn apply_blueprint_topic(v: &JsValue) {
    let s = mjs::store_ref(STORE);
    let runs = js::get(v, "runs");
    let want = js::get_str(&s, "blueprintRun");
    if !want.is_empty() {
        let mut row = js::get(&runs, &want);
        if js::is_missing(&row) || row.is_undefined() {
            if let Ok(id) = want.parse::<i64>() {
                let vals = js::call_global("Object.values", &[runs.clone()]);
                for item in js_sys::Array::from(&vals).iter() {
                    if js::get_num(&item, "runId") as i64 == id {
                        row = item;
                        break;
                    }
                }
            }
        }
        if !js::is_missing(&row) && !row.is_undefined() {
            let bp = js::get(&s, "blueprint");
            let nodes_value = js::get(&bp, "nodes");
            if js_sys::Array::is_array(&nodes_value) {
                let nodes = js_sys::Array::from(&nodes_value);
                let ask_stage = js::get_str(&row, "askStage");
                for node in nodes.iter() {
                    let path = js::get_str(&node, "path");
                    let leaf = path.rsplit('/').next().unwrap_or(&path).to_string();
                    let question = !ask_stage.is_empty()
                        && (path == ask_stage || ask_stage.rsplit('/').next() == Some(leaf.as_str()));
                    js::set_bool(&node, "question", question);
                    let stages = js::get(&row, "stages");
                    let mut entry = js::get(&stages, &path);
                    if js::is_missing(&entry) || entry.is_undefined() {
                        entry = js::get(&stages, &leaf);
                    }
                    let state = js::get_str(&entry, "state");
                    if !state.is_empty() {
                        js::set_str(&node, "state", &state);
                    }
                    js::set_bool(&node, "retryable", js::get_bool(&entry, "retryable"));
                    let runs = js::get(&entry, "runs");
                    if !js::is_missing(&runs) {
                        js::set(&node, "runs", &runs);
                        let rows = js_sys::Array::from(&runs);
                        js::set_num(&node, "runCount", rows.length() as f64);
                    }
                }
            }
            js::set(&bp, "run", &row);
            mjs::redraw();
        }
    }
}

fn set_blueprint_run(_this: JsValue, args: js_sys::Array) -> JsValue {
    let run = js::arg_str(&args, 0);
    js::set_str(&mjs::store_ref(STORE), "blueprintRun", &run);
    load_run_blueprint();
    JsValue::UNDEFINED
}

fn stop_cycle(_this: JsValue, args: js_sys::Array) -> JsValue {
    let raw = js::arg(&args, 0);
    let run_id = raw
        .as_f64()
        .map(|n| format!("{}", n as i64))
        .or_else(|| raw.as_string())
        .unwrap_or_default();
    if run_id.is_empty() || run_id == "0" {
        return JsValue::UNDEFINED;
    }
    let s = mjs::store_ref(STORE);
    let payload = js::obj();
    js::set_str(&payload, "team", &js::get_str(&s, "team"));
    js::set_str(&payload, "slug", &js::get_str(&s, "slug"));
    js::set_str(&payload, "runId", &run_id);
    js::set_str(&s, "runError", "");
    api::factory_post("cycle-stop", &payload.into(), move |v| {
        let s = mjs::store_ref(STORE);
        if js::get(&v, "ok").as_bool() == Some(false) {
            js::set_str(&s, "runError", &js::get_str(&v, "error"));
        }
        let team = js::get_str(&s, "team");
        let slug = js::get_str(&s, "slug");
        load_run_blueprint();
        load_runs(&team, &slug);
        mjs::redraw();
    });
    JsValue::UNDEFINED
}

fn retry_stage(_this: JsValue, args: js_sys::Array) -> JsValue {
    let stage = js::arg_str(&args, 0);
    let s = mjs::store_ref(STORE);
    let bp_run = js::get(&js::get(&s, "blueprint"), "run");
    let run_id = js::get_num(&bp_run, "runId");
    let run_session = js::get_str(&bp_run, "sessionId");
    if stage.is_empty() || (run_id <= 0.0 && run_session.is_empty()) {
        return JsValue::UNDEFINED;
    }
    let payload = js::obj();
    js::set_str(&payload, "team", &js::get_str(&s, "team"));
    js::set_str(&payload, "slug", &js::get_str(&s, "slug"));
    if run_id > 0.0 {
        js::set_num(&payload, "runId", run_id);
    } else {
        js::set_str(&payload, "session", &run_session);
    }
    js::set_str(&payload, "stage", &stage);
    api::factory_post("stage-retry", &payload.into(), |v| {
        let s = mjs::store_ref(STORE);
        let failed = js::get(&v, "ok").as_bool() == Some(false);
        let err = if failed { js::get_str(&v, "error") } else { String::new() };
        js::set_str(&s, "runError", &err);
        load_run_blueprint();
        load_runs(&js::get_str(&s, "team"), &js::get_str(&s, "slug"));
        mjs::redraw();
    });
    JsValue::UNDEFINED
}

fn workers(_this: JsValue, _args: js_sys::Array) -> JsValue {
    crate::components::samples::unique_workers(&mjs::store_ref(STORE), "blueprint")
}

pub fn kind_visible(s: &JsValue, run: &JsValue) -> bool {
    match js::get_str(s, "kindTab").as_str() {
        "all" => true,
        "runs" => js::get_str(run, "kind") == "run",
        tab => {
            if js::get_str(run, "kind") == "run" {
                return false;
            }
            if js::get_bool(run, "task") {
                tab == "tasks"
            } else {
                tab == js::get_str(run, "sessionKind")
            }
        }
    }
}

fn set_kind_tab(_this: JsValue, args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    js::set_str(&s, "kindTab", &js::arg_str(&args, 0));
    mjs::redraw();
    JsValue::UNDEFINED
}

fn rows(_this: JsValue, _args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    let tab = js::get_str(&s, "tab");
    let runs = js_sys::Array::try_from(js::get(&s, "runs")).unwrap_or_default();
    let out = js_sys::Array::new();
    for run in runs.iter() {
        if !kind_visible(&s, &run) {
            continue;
        }
        if tab.is_empty() || tab == "all" {
            out.push(&run);
            continue;
        }
        if js::get_str(&run, "phase") == tab {
            out.push(&run);
        }
    }
    out.into()
}

fn running_run(_this: JsValue, _args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    let runs = js_sys::Array::try_from(js::get(&s, "runs")).unwrap_or_default();
    for run in runs.iter() {
        if !kind_visible(&s, &run) {
            continue;
        }
        if js::get_str(&run, "phase") == "running" {
            return run;
        }
    }
    js::obj().into()
}

fn replace_select_run(_this: JsValue, args: js_sys::Array) -> JsValue {
    let key = js::arg_str(&args, 0);
    if key.is_empty() {
        return JsValue::UNDEFINED;
    }
    let s = mjs::store_ref(STORE);
    let arr = js_sys::Array::new();
    arr.push(&JsValue::from_str(&key));
    js::set(&s, "selRuns", &arr.into());
    js::set_str(&s, "runAnchor", &key);
    mjs::redraw();
    JsValue::UNDEFINED
}

fn toggle_run_sel(_this: JsValue, args: js_sys::Array) -> JsValue {
    let key = js::arg_str(&args, 0);
    if key.is_empty() {
        return JsValue::UNDEFINED;
    }
    let s = mjs::store_ref(STORE);
    let next = js_sys::Array::new();
    let mut found = false;
    for row in js_sys::Array::from(&js::get(&s, "selRuns")).iter() {
        if row.as_string().unwrap_or_default() == key {
            found = true;
        } else {
            next.push(&row);
        }
    }
    if !found {
        next.push(&JsValue::from_str(&key));
    }
    js::set(&s, "selRuns", &next.into());
    mjs::redraw();
    JsValue::UNDEFINED
}

fn range_select_run(_this: JsValue, args: js_sys::Array) -> JsValue {
    let target = js::arg_str(&args, 0);
    if target.is_empty() {
        return JsValue::UNDEFINED;
    }
    let rows = js::arg(&args, 1)
        .dyn_into::<js_sys::Array>()
        .unwrap_or_else(|_| js_sys::Array::new());
    let mut keys: Vec<String> = Vec::new();
    for row in rows.iter() {
        if js::get_str(&row, "kind") == "run" {
            let key = js::get_str(&row, "key");
            if !key.is_empty() {
                keys.push(key);
            }
        }
    }
    let s = mjs::store_ref(STORE);
    let anchor = js::get_str(&s, "runAnchor");
    let anchor_idx = if anchor.is_empty() { None } else { keys.iter().position(|k| *k == anchor) };
    let selected = js_sys::Array::new();
    match (keys.iter().position(|k| *k == target), anchor_idx) {
        (Some(t), Some(a)) => {
            let (lo, hi) = (a.min(t), a.max(t));
            for i in lo..=hi {
                selected.push(&JsValue::from_str(&keys[i]));
            }
        }
        _ => {
            selected.push(&JsValue::from_str(&target));
            js::set_str(&s, "runAnchor", &target);
        }
    }
    js::set(&s, "selRuns", &selected.into());
    mjs::redraw();
    JsValue::UNDEFINED
}

fn deselect_runs(_this: JsValue, _args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    js::set(&s, "selRuns", &js_sys::Array::new().into());
    js::set_str(&s, "runAnchor", "");
    mjs::redraw();
    JsValue::UNDEFINED
}

fn delete_runs(_this: JsValue, args: js_sys::Array) -> JsValue {
    let keys: Vec<String> = js::arg(&args, 0)
        .dyn_into::<js_sys::Array>()
        .map(|a| {
            a.iter()
                .filter_map(|v| v.as_string())
                .filter(|s| !s.is_empty())
                .collect()
        })
        .unwrap_or_default();
    let run_ids: Vec<i64> = keys
        .iter()
        .filter_map(|k| k.strip_prefix("run:").and_then(|n| n.parse().ok()))
        .collect();
    if run_ids.is_empty() {
        return JsValue::UNDEFINED;
    }
    let s = mjs::store_ref(STORE);
    let keep = js_sys::Array::new();
    for row in js_sys::Array::from(&js::get(&s, "runs")).iter() {
        let key = js::get_str(&row, "key");
        if !keys.iter().any(|k| *k == key) {
            keep.push(&row);
        }
    }
    js::set(&s, "runs", &keep.into());
    js::set(&s, "selRuns", &js_sys::Array::new().into());
    js::set_str(&s, "runAnchor", "");
    mjs::redraw();
    let team = js::get_str(&s, "team");
    let slug = js::get_str(&s, "slug");
    let left = std::rc::Rc::new(std::cell::Cell::new(run_ids.len() as u32));
    for id in run_ids {
        let payload = js::obj();
        js::set_str(&payload, "team", &team);
        js::set_str(&payload, "slug", &slug);
        js::set_num(&payload, "runId", id as f64);
        let left = std::rc::Rc::clone(&left);
        api::factory_post("cycle-delete", &payload, move |_| {
            let pending = left.get();
            if pending > 0 {
                left.set(pending - 1);
            }
            if pending == 1 {
                let s = mjs::store_ref(STORE);
                load_runs(&js::get_str(&s, "team"), &js::get_str(&s, "slug"));
                mjs::redraw();
            }
        });
    }
    JsValue::UNDEFINED
}

fn attach(_this: JsValue, args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    let team = js::get_str(&s, "team");
    let slug = js::get_str(&s, "slug");
    let session = js::arg_str(&args, 0);
    let payload = js::obj();
    js::set_str(&payload, "team", &team);
    js::set_str(&payload, "slug", &slug);
    js::set_str(&payload, "session", &session);
    api::factory_post("session-attach", &payload, |_| {
        refresh(JsValue::UNDEFINED, js_sys::Array::new());
    });
    JsValue::UNDEFINED
}

pub fn register() {
    let mut d = Def::new().named("factory store");
    let d = d
        .str("team", "")
        .str("slug", "")
        .str("tab", "all")
        .str("kindTab", "runs")
        .val("blueprint", &js::obj().into())
        .val("runs", &js_sys::Array::new().into())
        .val("scorers", &js_sys::Array::new().into())
        .val("scorer", &js::obj().into())
        .str("scorerSlug", "")
        .val("suggestions", &js_sys::Array::new().into())
        .val(
            "suggestionCounts",
            &js::obj().into(),
        )
        .str("suggestionTab", "review")
        .val("suites", &js_sys::Array::new().into())
        .val("runners", &js_sys::Array::new().into())
        .val("suite", &js::obj().into())
        .str("suiteSlug", "")
        .val("metrics", &js::obj().into())
        .val("metricsView", &js::obj().into())
        .val("metricHidden", &js::obj().into())
        .str("metricUser", "")
        .str("metricTrigger", "")
        .str("userName", "")
        .str("selectedStage", "")
        .str("bpHovered", "")
        .str("bpGraphEdge", "")
        .str("blueprintRun", "")
        .str("bpHoverEdge", "")
        .str("bpHoverStage", "")
        .str("bpHoverWorker", "")
        .str("inspectorTab", "overview")
        .str("stageTab", "overview")
        .bool("inspectorCollapsed", false)
        .num("bpZoom", 1.0)
        .num("bpPanX", 10.0)
        .num("bpPanY", 10.0)
        .str("metricTab", "spend")
        .str("metricRange", "90d")
        .val("selRuns", &js_sys::Array::new().into())
        .str("runAnchor", "")
        .method("load", load)
        .method("refresh", refresh)
        .method("setTab", set_tab)
        .method("setKindTab", set_kind_tab)
        .method("runRows", rows)
        .method("blueprintGraph", bp_graph)
        .method("setBlueprintRun", set_blueprint_run)
        .method("loadRunBlueprint", |_t, _a| { load_run_blueprint(); JsValue::UNDEFINED })
        .method("retryStage", retry_stage)
        .method("stopCycle", stop_cycle)
        .method("stageAppearance", stage_appearance)
        .method("iconOf", worker_icon)
        .method("accentOf", worker_accent)
        .method("workers", workers)
        .method("loadScorers", load_scorers)
        .method("loadSuggestions", load_suggestions)
        .method("loadSuites", load_suites)
        .method("loadRunners", load_runners)
        .method("loadMetrics", load_metrics)
        .method("selectStage", select_stage)
        .method("clearStage", clear_stage)
        .method("setInspectorTab", set_inspector_tab)
        .method("setStageTab", set_stage_tab)
        .method("toggleInspector", toggle_inspector)
        .method("zoomIn", zoom_in)
        .method("zoomOut", zoom_out)
        .method("fitGraph", fit_graph_user)
        .method("wheel", wheel)
        .method("panStart", pan_start)
        .method("panMove", pan_move)
        .method("panEnd", pan_end)
        .method("bpKey", bp_key)
        .method("stageNode", bp_stage_node)
        .method("stageRuns", bp_stage_runs)
        .method("stageIncoming", bp_stage_incoming)
        .method("stageOutgoing", bp_stage_outgoing)
        .method("stageTree", bp_tree)
        .method("runGroups", bp_run_groups)
        .method("workerList", bp_workers)
        .method("runAge", bp_run_age)
        .method("openRunRow", open_run_row)
        .method("openSession", open_session)
        .method("replaceSelectRun", replace_select_run)
        .method("toggleRunSel", toggle_run_sel)
        .method("rangeSelectRun", range_select_run)
        .method("deselectRuns", deselect_runs)
        .method("deleteRuns", delete_runs)
        .method("setMetricTab", set_metric_tab)
        .method("setMetricRange", set_metric_range)
        .method("setMetricFilter", set_metric_filter)
        .method("toggleSeries", toggle_series)
        .method("openSuite", open_suite)
        .method("closeSuite", close_suite)
        .method("runSuite", run_suite)
        .method("resultRows", result_rows)
        .method("suiteChart", suite_chart)
        .method("suggestionRows", suggestion_rows)
        .method("setSuggestionTab", suggestion_tab)
        .method("setSuggestion", set_suggestion)
        .method("runSelfImprovement", run_self_improvement)
        .method("openScorer", open_scorer)
        .method("closeScorer", close_scorer)
        .method("scoreRun", score_run)
        .method("scorerChart", scorer_chart)
        .method("runningRun", running_run)
        .method("attach", attach);
    crate::components::factory_defs::extend(d);
    mjs::store(STORE, &d.finish());
}
