use wasm_bindgen::JsValue;

use rustex1_kit::mjs::Def;
use rustex1_kit::{js, mjs};

use crate::api;

pub const STORE: &str = "factory";
pub const EXPR: &str = "$store.factory";

fn set_runs(list: js_sys::Array) {
    let s = mjs::store_ref(STORE);
    js::set(&s, "runs", &list.into());
}

fn load_runs(team: &str, slug: &str) {
    let query = format!("team={team}&slug={slug}");
    api::factory_get("runs", &query, |v| {
        let runs = js::get(&v, "runs");
        let list = js_sys::Array::try_from(runs).unwrap_or_default();
        set_runs(list);
        mjs::redraw();
    });
}

fn load(_this: JsValue, _args: js_sys::Array) -> JsValue {
    // The scope store owns which factory is open; this only seeds a scope when
    // none is set yet, so a later boot must not clobber the routed one.
    if !js::get_str(&mjs::store_ref(STORE), "team").is_empty() {
        reload_scope();
        return JsValue::UNDEFINED;
    }
    api::factory_get("factories", "", |v| {
        let factories = js::get(&v, "factories");
        let list = js_sys::Array::try_from(factories).unwrap_or_default();
        let first = list.get(0);
        if first.is_undefined() {
            set_runs(js_sys::Array::new());
        } else {
            let team = js::get_str(&first, "teamSlug");
            let slug = js::get_str(&first, "slug");
            let s = mjs::store_ref(STORE);
            js::set_str(&s, "team", &team);
            js::set_str(&s, "slug", &slug);
            js::set_str(&s, "pathDraft", &js::get_str(&first, "sourcePath"));
            load_runs(&team, &slug);
            let q = format!("team={team}&slug={slug}");
            api::factory_get("blueprint", &q, |v| {
                let s = mjs::store_ref(STORE);
                apply_blueprint(&s, &v);
                mjs::redraw();
            });
            api::factory_get("webhooks", &q, |v| {
                let s = mjs::store_ref(STORE);
                let list = js::get(&v, "webhooks");
                js::set(&s, "webhooks", &list);
                mjs::redraw();
            });
            reload_scope();
        }
        mjs::redraw();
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

fn load_webhooks(_this: JsValue, _args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    let team = js::get_str(&s, "team");
    let slug = js::get_str(&s, "slug");
    if team.is_empty() || slug.is_empty() {
        return JsValue::UNDEFINED;
    }
    let q = format!("team={team}&slug={slug}");
    api::factory_get("webhooks", &q, |v| {
        let s = mjs::store_ref(STORE);
        let list = js::get(&v, "webhooks");
        js::set(&s, "webhooks", &list);
        mjs::redraw();
    });
    JsValue::UNDEFINED
}

fn toggle_webhook(_this: JsValue, args: js_sys::Array) -> JsValue {
    let name = js::arg_str(&args, 0);
    let enabled = js::arg_str(&args, 1) == "true";
    let s = mjs::store_ref(STORE);
    let team = js::get_str(&s, "team");
    let slug = js::get_str(&s, "slug");
    let payload = js::obj();
    js::set_str(&payload, "team", &team);
    js::set_str(&payload, "slug", &slug);
    js::set_str(&payload, "name", &name);
    js::set_bool(&payload, "enabled", enabled);
    api::factory_post("webhook-enable", &payload, |v| {
        let _ = v;
        load_webhooks(JsValue::UNDEFINED, js_sys::Array::new());
    });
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
        mjs::redraw();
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
    js::set_str(&s, "suggestionTab", &js::arg_str(&args, 0));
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
        mjs::redraw();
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
    let q = format!("team={team}&slug={slug}");
    api::factory_get("blueprint", &q, |v| {
        let s = mjs::store_ref(STORE);
        apply_blueprint(&s, &v);
    });
    api::factory_get("webhooks", &q, |v| {
        let s = mjs::store_ref(STORE);
        js::set(&s, "webhooks", &js::get(&v, "webhooks"));
    });
    load_scorers(JsValue::UNDEFINED, js_sys::Array::new());
    load_suggestions(JsValue::UNDEFINED, js_sys::Array::new());
    load_suites(JsValue::UNDEFINED, js_sys::Array::new());
    load_metrics(JsValue::UNDEFINED, js_sys::Array::new());
    load_files(JsValue::UNDEFINED, js_sys::Array::new());
    load_runners(JsValue::UNDEFINED, js_sys::Array::new());
    mjs::redraw();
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
        mjs::redraw();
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
    let q = format!("team={team}&slug={slug}&range={range}");
    api::factory_get("metrics", &q, |v| {
        let s = mjs::store_ref(STORE);
        js::set(&s, "metrics", &v);
        mjs::redraw();
    });
    JsValue::UNDEFINED
}

fn set_metric_tab(_this: JsValue, args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    js::set_str(&s, "metricTab", &js::arg_str(&args, 0));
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

fn metrics_stack(_this: JsValue, _args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    let m = js::get(&s, "metrics");
    crate::components::chart_stack::layout(js::get(&m, "spendByDay"))
}

fn metrics_chart(_this: JsValue, _args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    let m = js::get(&s, "metrics");
    crate::components::chart_line::layout(js::get(&m, "series"))
}

fn group_files(paths: &[String]) -> JsValue {
    let mut groups: Vec<(String, Vec<(String, String)>)> = Vec::new();
    for path in paths {
        let dir = match path.rsplit_once('/') {
            Some((d, _)) => d.to_string(),
            None => ".".to_string(),
        };
        let name = path.rsplit('/').next().unwrap_or(path).to_string();
        match groups.iter_mut().find(|(d, _)| d == &dir) {
            Some((_, files)) => files.push((path.clone(), name)),
            None => groups.push((dir, vec![(path.clone(), name)])),
        }
    }
    let out = js_sys::Array::new();
    for (dir, files) in groups {
        let g = js::obj();
        js::set_str(&g, "dir", &dir);
        let list = js_sys::Array::new();
        for (path, name) in files {
            let f = js::obj();
            js::set_str(&f, "path", &path);
            js::set_str(&f, "name", &name);
            list.push(&f.into());
        }
        js::set(&g, "files", &list);
        out.push(&g.into());
    }
    out.into()
}

fn load_files(_this: JsValue, _args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    let team = js::get_str(&s, "team");
    let slug = js::get_str(&s, "slug");
    if team.is_empty() || slug.is_empty() {
        return JsValue::UNDEFINED;
    }
    let q = format!("team={team}&slug={slug}");
    api::factory_get("factory-files", &q, move |v| {
        let s = mjs::store_ref(STORE);
        let files = js_sys::Array::try_from(js::get(&v, "files")).unwrap_or_default();
        let mut paths: Vec<String> = Vec::new();
        for f in files.iter() {
            paths.push(js::get_str(&f, "path"));
        }
        paths.sort();
        let flat = js_sys::Array::new();
        for p in &paths {
            flat.push(&p.as_str().into());
        }
        js::set(&s, "definitionFiles", &flat.into());
        js::set(&s, "definitionFilesGroups", &group_files(&paths));
        mjs::redraw();
    });
    JsValue::UNDEFINED
}

fn open_file(_this: JsValue, args: js_sys::Array) -> JsValue {
    let path = js::arg_str(&args, 0);
    let s = mjs::store_ref(STORE);
    let team = js::get_str(&s, "team");
    let slug = js::get_str(&s, "slug");
    if path.is_empty() || team.is_empty() || slug.is_empty() {
        return JsValue::UNDEFINED;
    }
    js::set_str(&s, "definitionFilePath", &path);
    let q = format!("team={team}&slug={slug}&path={path}");
    api::factory_get("factory-file", &q, |v| {
        let s = mjs::store_ref(STORE);
        let file = js::obj();
        js::set_str(&file, "path", &js::get_str(&v, "path"));
        js::set_str(&file, "content", &js::get_str(&v, "content"));
        js::set_bool(&file, "dirty", false);
        js::set(&file, "problems", &js_sys::Array::new().into());
        js::set(&s, "definitionFile", &file.into());
        mjs::redraw();
    });
    JsValue::UNDEFINED
}

fn reload_file(_this: JsValue, _args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    let path = js::get_str(&s, "definitionFilePath");
    let args = js_sys::Array::new();
    args.push(&path.into());
    open_file(JsValue::UNDEFINED, args)
}

fn on_editor_input(_this: JsValue, args: js_sys::Array) -> JsValue {
    let value = js::arg_str(&args, 0);
    let s = mjs::store_ref(STORE);
    let file = js::get(&s, "definitionFile");
    js::set_str(&file, "content", &value);
    js::set_bool(&file, "dirty", true);
    mjs::redraw();
    JsValue::UNDEFINED
}

fn save_file(_this: JsValue, _args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    let team = js::get_str(&s, "team");
    let slug = js::get_str(&s, "slug");
    let file = js::get(&s, "definitionFile");
    let path = js::get_str(&file, "path");
    let content = js::get_str(&file, "content");
    if path.is_empty() {
        return JsValue::UNDEFINED;
    }
    let payload = js::obj();
    js::set_str(&payload, "team", &team);
    js::set_str(&payload, "slug", &slug);
    js::set_str(&payload, "path", &path);
    js::set_str(&payload, "content", &content);
    api::factory_post("factory-file-write", &payload, |v| {
        let s = mjs::store_ref(STORE);
        let file = js::get(&s, "definitionFile");
        let ok = js::get(&v, "ok").as_bool().unwrap_or(true);
        if ok {
            js::set_bool(&file, "dirty", false);
            js::set(&file, "problems", &js_sys::Array::new().into());
        } else {
            let problems = js_sys::Array::new();
            let detail = js::get(&js::get(&v, "error"), "detail");
            let list = js_sys::Array::try_from(js::get(&detail, "problems")).unwrap_or_default();
            let list = if js::is_missing(&js::get(&detail, "problems")) {
                js_sys::Array::new()
            } else {
                list
            };
            let mut i = 0;
            for p in list.iter() {
                let o = js::obj();
                js::set_str(&o, "message", &js::get_str(&p, "message"));
                js::set_str(&o, "key", &format!("p{i}"));
                i += 1;
                problems.push(&o.into());
            }
            js::set(&file, "problems", &problems.into());
        }
        mjs::redraw();
    });
    JsValue::UNDEFINED
}

fn set_path(_this: JsValue, args: js_sys::Array) -> JsValue {
    let path = js::arg_str(&args, 0).trim().to_string();
    let s = mjs::store_ref(STORE);
    let team = js::get_str(&s, "team");
    let slug = js::get_str(&s, "slug");
    if path.is_empty() || team.is_empty() || slug.is_empty() {
        return JsValue::UNDEFINED;
    }
    let payload = js::obj();
    js::set_str(&payload, "team", &team);
    js::set_str(&payload, "slug", &slug);
    js::set_str(&payload, "path", &path);
    api::factory_post("factory-path", &payload, |v| {
        let s = mjs::store_ref(STORE);
        let ok = js::get(&v, "ok").as_bool().unwrap_or(true);
        if ok {
            js::set_str(&s, "pathError", "");
            js::set(&s, "definitionFile", &js::obj().into());
            js::set_str(&s, "definitionFilePath", "");
            load_files(JsValue::UNDEFINED, js_sys::Array::new());
        } else {
            let message = js::get_str(&js::get(&v, "error"), "message");
            js::set_str(&s, "pathError", &message);
        }
        mjs::redraw();
    });
    JsValue::UNDEFINED
}

fn line_numbers(_this: JsValue, _args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    let file = js::get(&s, "definitionFile");
    let content = js::get_str(&file, "content");
    let n = content.lines().count().max(1).clamp(1, 400);
    let out: Vec<String> = (1..=n).map(|i| i.to_string()).collect();
    out.join("\n").into()
}

fn apply_blueprint(s: &JsValue, bp: &JsValue) {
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
        mjs::redraw();
        return JsValue::UNDEFINED;
    }
    let z = ((w - 24.0) / gw).min((h - 24.0) / gh).clamp(0.05, 2.5);
    set_zoom(&s, z);
    js::set_num(&s, "bpPanX", (w - gw * z) / 2.0 - js::get_num(&graph, "minX") * z);
    js::set_num(&s, "bpPanY", (h - gh * z) / 2.0 - js::get_num(&graph, "minY") * z);
    mjs::redraw();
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
    let s = mjs::store_ref(STORE);
    js::set_num(&s, "bpPanX", px + dx);
    js::set_num(&s, "bpPanY", py + dy);
    save_graph();
    mjs::redraw();
    JsValue::UNDEFINED
}

fn pan_end(_this: JsValue, _args: js_sys::Array) -> JsValue {
    PAN.with(|p| *p.borrow_mut() = (0.0, 0.0, 0.0, 0.0));
    DRAG.with(|d| *d.borrow_mut() = None);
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
    let node = bp_stage_node(JsValue::UNDEFINED, js_sys::Array::new());
    let runs = js::get(&node, "runs");
    if js::is_missing(&runs) { js_sys::Array::new().into() } else { runs }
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

/// A run row from the blueprint's Runs tab: open the session when the stage ran
/// in one (its permalink is /runs/<session>), otherwise the pipeline run page.
fn open_run_row(_this: JsValue, args: js_sys::Array) -> JsValue {
    let session = js::arg_str(&args, 0);
    if !session.is_empty() {
        let call = js_sys::Array::new();
        call.push(&session.into());
        crate::components::live::open_session_public(call);
        return JsValue::UNDEFINED;
    }
    let raw = js::arg(&args, 1);
    let run_id = match raw.as_f64() {
        Some(n) => format!("{}", n as i64),
        None => js::arg_str(&args, 1),
    };
    if run_id.is_empty() || run_id == "0" {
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

fn workers(_this: JsValue, _args: js_sys::Array) -> JsValue {
    crate::components::samples::unique_workers(&mjs::store_ref(STORE), "blueprint")
}

fn rows(_this: JsValue, _args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    let tab = js::get_str(&s, "tab");
    let runs = js_sys::Array::try_from(js::get(&s, "runs")).unwrap_or_default();
    let out = js_sys::Array::new();
    for run in runs.iter() {
        if tab.is_empty() || tab == "all" {
            out.push(&run);
            continue;
        }
        let status = js::get_str(&run, "status");
        let run_state = js::get_str(&run, "runState");
        if status == tab || run_state == tab {
            out.push(&run);
        }
    }
    out.into()
}

fn running_run(_this: JsValue, _args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    let runs = js_sys::Array::try_from(js::get(&s, "runs")).unwrap_or_default();
    for run in runs.iter() {
        let status = js::get_str(&run, "status");
        let run_state = js::get_str(&run, "runState");
        if status == "running" || run_state == "running" {
            return run;
        }
    }
    js::obj().into()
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
        .val("blueprint", &js::obj().into())
        .val("webhooks", &js_sys::Array::new().into())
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
        .str("userName", "")
        .str("selectedStage", "")
        .str("bpHovered", "")
        .str("bpGraphEdge", "")
        .str("bpHoverEdge", "")
        .str("bpHoverStage", "")
        .str("bpHoverWorker", "")
        .str("inspectorTab", "overview")
        .str("stageTab", "overview")
        .num("bpZoom", 1.0)
        .num("bpPanX", 10.0)
        .num("bpPanY", 10.0)
        .val("definitionFiles", &js_sys::Array::new().into())
        .val("definitionFilesGroups", &js_sys::Array::new().into())
        .str("definitionFilePath", "")
        .str("pathDraft", "")
        .str("pathError", "")
        .val("definitionFile", &js::obj().into())
        .str("metricTab", "spend")
        .str("metricRange", "90d")
        .method("load", load)
        .method("refresh", refresh)
        .method("setTab", set_tab)
        .method("rows", rows)
        .method("blueprintGraph", bp_graph)
        .method("stageAppearance", stage_appearance)
        .method("iconOf", worker_icon)
        .method("accentOf", worker_accent)
        .method("workers", workers)
        .method("loadWebhooks", load_webhooks)
        .method("loadScorers", load_scorers)
        .method("loadSuggestions", load_suggestions)
        .method("loadSuites", load_suites)
        .method("loadRunners", load_runners)
        .method("loadMetrics", load_metrics)
        .method("selectStage", select_stage)
        .method("clearStage", clear_stage)
        .method("setInspectorTab", set_inspector_tab)
        .method("setStageTab", set_stage_tab)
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
        .method("loadFiles", load_files)
        .method("setPath", set_path)
        .method("openFile", open_file)
        .method("reloadFile", reload_file)
        .method("onEditorInput", on_editor_input)
        .method("saveFile", save_file)
        .method("lineNumbers", line_numbers)
        .method("setMetricTab", set_metric_tab)
        .method("setMetricRange", set_metric_range)
        .method("metricsStack", metrics_stack)
        .method("metricsChart", metrics_chart)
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
        .method("toggleWebhook", toggle_webhook)
        .method("runningRun", running_run)
        .method("attach", attach);
    mjs::store(STORE, &d.finish());
}