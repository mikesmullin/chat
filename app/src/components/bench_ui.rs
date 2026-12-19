//! Benchmarks UI state: list/detail loading, create/edit form, dot-plot
//! factor aggregation, and the per-config results table.
//!
//! The definitions live on disk as `benchmarks/<slug>.yaml` (kind: Benchmark)
//! and `exercises/<slug>.yaml` (kind: Exercise); saving goes through the
//! `factory-file-write` action.

use rustex1_kit::mjs::Def;
use rustex1_kit::{js, mjs};
use wasm_bindgen::JsValue;

use crate::api;

const STORE: &str = crate::components::factory::STORE;

fn store() -> JsValue {
    mjs::store_ref(STORE)
}

fn close_dropdown() {
    js::set_str(&mjs::store_ref("dropdown"), "open", "");
}

/// A complete, stable layout object for the dot plot (so bound props never
/// change identity between renders).
pub fn empty_plot() -> JsValue {
    let p = js::obj();
    js::set_str(&p, "title", "");
    js::set_str(&p, "xLabel", "");
    js::set_str(&p, "yLabel", "");
    js::set_num(&p, "width", 640.0);
    js::set_num(&p, "height", 240.0);
    js::set_num(&p, "padL", 48.0);
    js::set_num(&p, "padB", 36.0);
    js::set_bool(&p, "empty", true);
    js::set(&p, "grid", &js_sys::Array::new().into());
    js::set(&p, "xTicks", &js_sys::Array::new().into());
    js::set(&p, "points", &js_sys::Array::new().into());
    js::set_num(&p, "plotLeft", 48.0);
    js::set_num(&p, "plotRight", 616.0);
    js::set_num(&p, "plotTop", 18.0);
    js::set_num(&p, "plotBottom", 204.0);
    p.into()
}

fn enc(v: &str) -> String {
    js_sys::encode_uri_component(v).as_string().unwrap_or_default()
}

// ---------------------------------------------------------------------------
// Loading
// ---------------------------------------------------------------------------

pub fn empty_draft() -> JsValue {
    let d = js::obj();
    js::set_str(&d, "original", "");
    js::set_str(&d, "slug", "");
    js::set_str(&d, "name", "");
    js::set_str(&d, "description", "");
    js::set_str(&d, "scopeMode", "worker");
    js::set_str(&d, "worker", "");
    js::set_num(&d, "trials", 1.0);
    js::set(&d, "configs", &js_sys::Array::new().into());
    js::set(&d, "exercises", &js_sys::Array::new().into());
    js::set(&d, "judges", &js_sys::Array::new().into());
    d.into()
}

pub fn empty_options() -> JsValue {
    let o = js::obj();
    js::set(&o, "exercises", &js_sys::Array::new().into());
    js::set(&o, "workers", &js_sys::Array::new().into());
    js::set(&o, "judges", &js_sys::Array::new().into());
    o.into()
}

pub fn load_benchmarks(_this: JsValue, _args: js_sys::Array) -> JsValue {
    let s = store();
    let team = js::get_str(&s, "team");
    let slug = js::get_str(&s, "slug");
    if team.is_empty() || slug.is_empty() {
        return JsValue::UNDEFINED;
    }
    let q = format!("team={team}&slug={slug}");
    api::factory_get("benchmarks", &q, |v| {
        let s = store();
        js::set(&s, "benchmarks", &js::get(&v, "benchmarks"));
        js::set(&s, "benchOptions", &js::get(&v, "options"));
    });
    JsValue::UNDEFINED
}

pub fn open_benchmark(_this: JsValue, args: js_sys::Array) -> JsValue {
    let slug = js::arg_str(&args, 0);
    let s = store();
    let team = js::get_str(&s, "team");
    let factory = js::get_str(&s, "slug");
    if team.is_empty() || factory.is_empty() || slug.is_empty() {
        return JsValue::UNDEFINED;
    }
    js::set_str(&s, "benchSlug", &slug);
    crate::components::factory_defs::push_route("benchmarks", &slug);
    let q = format!("team={team}&slug={factory}&benchmark={}", enc(&slug));
    api::factory_get("benchmark", &q, move |v| {
        let s = store();
        if js::is_missing(&js::get(&v, "benchmark")) {
            return;
        }
        js::set(&s, "benchmark", &v);
        js::set(&s, "benchOptions", &js::get(&v, "options"));
        js::set_bool(&s, "benchFormOpen", false);
        let shown = js::get_str(&s, "benchShown");
        let slug_now = js::get_str(&s, "benchSlug");
        if shown != slug_now {
            js::set_str(&s, "benchShown", &slug_now);
            js::set(&s, "benchOpen", &js_sys::Array::new().into());
        }
        js::set_str(&mjs::store_ref("home"), "primary", "benchmark");
        refresh_view(&s);
        let runs = js_sys::Array::try_from(js::get(&v, "runs")).unwrap_or_default();
        let latest = runs.get(0);
        let running = !latest.is_null()
            && !js::is_missing(&latest)
            && js::get_str(&latest, "state") == "running";
        if running {
            if !js::get_bool(&s, "benchPolling") {
                js::set_bool(&s, "benchPolling", true);
                let cb = js::cb_void(move |_t, _a| {
                    js::set_bool(&mjs::store_ref(STORE), "benchPolling", false);
                    if !viewing_benchmark(&slug_now) { return; }
                    let args = js_sys::Array::new();
                    args.push(&JsValue::from_str(&slug_now));
                    open_benchmark(JsValue::UNDEFINED, args);
                });
                js::call_global("setTimeout", &[cb, JsValue::from_f64(4000.0)]);
            }
        } else {
            js::set_bool(&s, "benchPolling", false);
        }
        mjs::redraw();
    });
    JsValue::UNDEFINED
}

pub fn close_benchmark(_this: JsValue, _args: js_sys::Array) -> JsValue {
    crate::components::factory_defs::push_route("benchmarks", "");
    js::set_str(&mjs::store_ref("home"), "primary", "benchmarks");
    mjs::redraw();
    JsValue::UNDEFINED
}

fn viewing_benchmark(slug: &str) -> bool {
    js::get_str(&mjs::store_ref("home"), "primary") == "benchmark"
        && js::get_str(&store(), "benchSlug") == slug
}

pub fn run_benchmark(_this: JsValue, _args: js_sys::Array) -> JsValue {
    let s = store();
    let team = js::get_str(&s, "team");
    let slug = js::get_str(&s, "slug");
    let bench = js::get_str(&s, "benchSlug");
    if team.is_empty() || slug.is_empty() || bench.is_empty() {
        return JsValue::UNDEFINED;
    }
    let payload = js::obj();
    js::set_str(&payload, "team", &team);
    js::set_str(&payload, "slug", &slug);
    js::set_str(&payload, "benchmark", &bench);
    api::factory_post("benchmark-run", &payload, |_| {});
    for ms in [4000.0, 20000.0, 60000.0] {
        let bench = bench.clone();
        let cb = js::cb_void(move |_t, _a| {
            if !viewing_benchmark(&bench) { return; }
            let args = js_sys::Array::new();
            args.push(&JsValue::from_str(&bench));
            open_benchmark(JsValue::UNDEFINED, args);
        });
        js::call_global("setTimeout", &[cb, JsValue::from_f64(ms)]);
    }
    JsValue::UNDEFINED
}

// ---------------------------------------------------------------------------
// Create / edit form
// ---------------------------------------------------------------------------

fn new_config(name: &str, worker: &str) -> JsValue {
    let o = js::obj();
    js::set_str(&o, "name", name);
    js::set_str(&o, "worker", worker);
    js::set_str(&o, "model", "");
    o.into()
}

pub fn new_benchmark(_this: JsValue, _args: js_sys::Array) -> JsValue {
    let s = store();
    let options = js::get(&s, "benchOptions");
    let workers = js_sys::Array::try_from(js::get(&options, "workers")).unwrap_or_default();
    let first_worker = js::get_str(&workers.get(0), "name");
    let draft = js::obj();
    js::set_str(&draft, "original", "");
    js::set_str(&draft, "slug", "");
    js::set_str(&draft, "name", "");
    js::set_str(&draft, "description", "");
    js::set_str(&draft, "scopeMode", "worker");
    js::set_str(&draft, "worker", &first_worker);
    js::set_num(&draft, "trials", 1.0);
    let configs = js_sys::Array::new();
    if !first_worker.is_empty() {
        configs.push(&new_config("Baseline", &first_worker));
    }
    js::set(&draft, "configs", &configs.into());
    js::set(&draft, "exercises", &js_sys::Array::new().into());
    js::set(&draft, "judges", &js_sys::Array::new().into());
    js::set(&s, "benchDraft", &draft.into());
    js::set_bool(&s, "benchFormOpen", true);
    js::set_str(&s, "benchError", "");
    js::set_str(&s, "benchExcName", "");
    js::set_str(&s, "benchExcPrompt", "");
    mjs::redraw();
    JsValue::UNDEFINED
}

pub fn edit_benchmark(_this: JsValue, _args: js_sys::Array) -> JsValue {
    let s = store();
    let detail = js::get(&s, "benchmark");
    let bm = js::get(&detail, "benchmark");
    if js::is_missing(&bm) {
        return JsValue::UNDEFINED;
    }
    let draft = js::obj();
    js::set_str(&draft, "original", &js::get_str(&bm, "slug"));
    js::set_str(&draft, "slug", &js::get_str(&bm, "slug"));
    js::set_str(&draft, "name", &js::get_str(&bm, "name"));
    js::set_str(&draft, "description", &js::get_str(&bm, "description"));
    js::set_str(&draft, "scopeMode", &js::get_str(&bm, "scopeMode"));
    js::set_str(&draft, "worker", &js::get_str(&bm, "worker"));
    js::set_num(&draft, "trials", js::get_num(&bm, "trials").max(1.0));
    let configs = js_sys::Array::new();
    let src = js_sys::Array::try_from(js::get(&bm, "configs")).unwrap_or_default();
    for c in src.iter() {
        let name = js::get_str(&c, "name");
        let workers = js_sys::Array::try_from(js::get(&c, "workers")).unwrap_or_default();
        if workers.length() == 0 {
            configs.push(&new_config(&name, &js::get_str(&bm, "worker")));
            continue;
        }
        for w in workers.iter() {
            let o = js::obj();
            js::set_str(&o, "name", &name);
            js::set_str(&o, "worker", &js::get_str(&w, "worker"));
            js::set_str(&o, "model", &js::get_str(&w, "model"));
            configs.push(&o.into());
        }
    }
    js::set(&draft, "configs", &configs.into());
    js::set(&draft, "exercises", &js::get(&bm, "exercises"));
    js::set(&draft, "judges", &js::get(&bm, "judges"));
    js::set(&s, "benchDraft", &draft.into());
    js::set_bool(&s, "benchFormOpen", true);
    js::set_str(&s, "benchError", "");
    js::set_str(&s, "benchExcName", "");
    js::set_str(&s, "benchExcPrompt", "");
    // The create/edit form lives on the list page, so bring it forward.
    js::set_str(&mjs::store_ref("home"), "primary", "benchmarks");
    mjs::redraw();
    JsValue::UNDEFINED
}

pub fn cancel_form(_this: JsValue, _args: js_sys::Array) -> JsValue {
    js::set_bool(&store(), "benchFormOpen", false);
    mjs::redraw();
    JsValue::UNDEFINED
}

fn toggle_in_draft(field: &str, value: &str) {    let s = store();
    let draft = js::get(&s, "benchDraft");
    let list = js_sys::Array::try_from(js::get(&draft, field)).unwrap_or_default();
    let mut found = false;
    let mut vals: Vec<String> = Vec::new();
    for item in list.iter() {
        if let Some(x) = item.as_string() {
            if x == value {
                found = true;
            } else {
                vals.push(x);
            }
        }
    }
    if !found {
        vals.push(value.to_string());
    }
    let next = js_sys::Array::new();
    for v in vals {
        next.push(&JsValue::from_str(&v));
    }
    js::set(&draft, field, &next.into());
    mjs::redraw();
}

pub fn toggle_exercise(_this: JsValue, args: js_sys::Array) -> JsValue {
    toggle_in_draft("exercises", &js::arg_str(&args, 0));
    JsValue::UNDEFINED
}

pub fn toggle_judge(_this: JsValue, args: js_sys::Array) -> JsValue {
    toggle_in_draft("judges", &js::arg_str(&args, 0));
    JsValue::UNDEFINED
}

pub fn add_config(_this: JsValue, _args: js_sys::Array) -> JsValue {
    let s = store();
    let draft = js::get(&s, "benchDraft");
    let configs = js_sys::Array::try_from(js::get(&draft, "configs")).unwrap_or_default();
    configs.push(&new_config("Candidate", ""));
    js::set(&draft, "configs", &configs.into());
    mjs::redraw();
    JsValue::UNDEFINED
}

pub fn remove_config(_this: JsValue, args: js_sys::Array) -> JsValue {
    let idx = js::arg_num(&args, 0, -1.0) as i32;
    let s = store();
    let draft = js::get(&s, "benchDraft");
    let configs = js_sys::Array::try_from(js::get(&draft, "configs")).unwrap_or_default();
    let next = js_sys::Array::new();
    for (i, c) in configs.iter().enumerate() {
        if i as i32 != idx {
            next.push(&c);
        }
    }
    js::set(&draft, "configs", &next.into());
    mjs::redraw();
    JsValue::UNDEFINED
}

pub fn set_draft_field(_this: JsValue, args: js_sys::Array) -> JsValue {
    let field = js::arg_str(&args, 0);
    let value = js::arg_str(&args, 1);
    let s = store();
    let draft = js::get(&s, "benchDraft");
    js::set_str(&draft, &field, &value);
    close_dropdown();
    mjs::redraw();
    JsValue::UNDEFINED
}

pub fn set_exercise_draft(_this: JsValue, args: js_sys::Array) -> JsValue {
    let field = js::arg_str(&args, 0);
    let value = js::arg_str(&args, 1);
    js::set_str(&store(), &field, &value);
    mjs::redraw();
    JsValue::UNDEFINED
}

pub fn set_config_field(_this: JsValue, args: js_sys::Array) -> JsValue {
    let idx = js::arg_num(&args, 0, 0.0) as u32;
    let field = js::arg_str(&args, 1);
    let value = js::arg_str(&args, 2);
    let s = store();
    let draft = js::get(&s, "benchDraft");
    let configs = js_sys::Array::try_from(js::get(&draft, "configs")).unwrap_or_default();
    let item = configs.get(idx);
    if !js::is_missing(&item) {
        js::set_str(&item, &field, &value);
    }
    close_dropdown();
    JsValue::UNDEFINED
}

fn yaml_scalar(s: &str) -> String {
    let t = s.trim();
    let simple = !t.is_empty()
        && t.chars()
            .all(|c| c.is_ascii_alphanumeric() || "._/-: ".contains(c))
        && !t.starts_with(' ')
        && !t.ends_with(' ')
        && !matches!(t, "true" | "false" | "null" | "yes" | "no");
    if simple {
        t.to_string()
    } else {
        let mut out = String::from("\"");
        for c in t.chars() {
            match c {
                '"' => out.push_str("\\\""),
                '\\' => out.push_str("\\\\"),
                '\n' => out.push_str("\\n"),
                '\r' => {}
                other => out.push(other),
            }
        }
        out.push('"');
        out
    }
}

fn slugify(s: &str) -> String {
    let mut out = String::new();
    for c in s.chars() {
        if c.is_ascii_alphanumeric() {
            out.push(c.to_ascii_lowercase());
        } else if (c == ' ' || c == '_' || c == '-') && !out.ends_with('-') {
            out.push('-');
        }
    }
    out.trim_matches('-').to_string()
}

pub fn set_bench_trials(_this: JsValue, args: js_sys::Array) -> JsValue {
    let raw = js::arg_str(&args, 0);
    let n = raw.trim().parse::<f64>().unwrap_or(1.0).max(1.0).floor();
    let s = store();
    let draft = js::get(&s, "benchDraft");
    js::set_num(&draft, "trials", n);
    mjs::redraw();
    JsValue::UNDEFINED
}

pub fn save_benchmark(_this: JsValue, _args: js_sys::Array) -> JsValue {
    let s = store();
    let team = js::get_str(&s, "team");
    let factory = js::get_str(&s, "slug");
    let draft = js::get(&s, "benchDraft");
    let _original = js::get_str(&draft, "original");
    let name = js::get_str(&draft, "name").trim().to_string();
    let description = js::get_str(&draft, "description").trim().to_string();
    let scope_mode = js::get_str(&draft, "scopeMode");
    let worker = js::get_str(&draft, "worker").trim().to_string();
    let trials_val = js::get(&draft, "trials");
    let trials = trials_val
        .as_f64()
        .or_else(|| trials_val.as_string().and_then(|s| s.trim().parse::<f64>().ok()))
        .unwrap_or(1.0)
        .max(1.0)
        .floor() as i64;
    let mut slug = slugify(&js::get_str(&draft, "slug"));
    if slug.is_empty() {
        slug = slugify(&name);
    }
    if name.is_empty() {
        js::set_str(&s, "benchError", "A benchmark needs a name.");
        mjs::redraw();
        return JsValue::UNDEFINED;
    }
    if slug.is_empty() {
        js::set_str(&s, "benchError", "A benchmark needs a name or slug.");
        mjs::redraw();
        return JsValue::UNDEFINED;
    }
    let configs = js_sys::Array::try_from(js::get(&draft, "configs")).unwrap_or_default();
    if configs.length() == 0 {
        js::set_str(&s, "benchError", "Add at least one configuration (an agent, optionally with a model override).");
        mjs::redraw();
        return JsValue::UNDEFINED;
    }
    let mut yaml = String::new();
    yaml.push_str("apiVersion: chat/v1\nkind: Benchmark\nmetadata:\n");
    yaml.push_str(&format!("  name: {}\n", yaml_scalar(&name)));
    if !description.is_empty() {
        yaml.push_str(&format!("  description: {}\n", yaml_scalar(&description)));
    }
    yaml.push_str("spec:\n");
    if trials > 1 {
        yaml.push_str(&format!("  trials: {trials}\n"));
    }
    yaml.push_str("  blueprint:\n");
    match scope_mode.as_str() {
        "stage" => yaml.push_str(&format!("    stage: {}\n", yaml_scalar(&worker))),
        "scope_mode" => yaml.push_str(&format!("    scope_mode: {}\n", yaml_scalar(&worker))),
        _ => yaml.push_str(&format!("    worker: {}\n", yaml_scalar(&worker))),
    }
    yaml.push_str("  benchmarks:\n");
    for c in configs.iter() {
        let cname = js::get_str(&c, "name");
        let cworker = js::get_str(&c, "worker");
        let cmodel = js::get_str(&c, "model");
        if cworker.trim().is_empty() {
            js::set_str(&s, "benchError", "Every configuration needs a worker.");
            mjs::redraw();
            return JsValue::UNDEFINED;
        }
        yaml.push_str(&format!("  - name: {}\n", yaml_scalar(if cname.trim().is_empty() { "Candidate" } else { &cname })));
        yaml.push_str("    workers:\n");
        yaml.push_str(&format!("    - worker: {}\n", yaml_scalar(&cworker)));
        if !cmodel.trim().is_empty() {
            yaml.push_str(&format!("      model: {}\n", yaml_scalar(&cmodel)));
        }
    }
    for (key, field) in [("exercises", "exercises"), ("judges", "judges")] {
        let list = js_sys::Array::try_from(js::get(&draft, field)).unwrap_or_default();
        yaml.push_str(&format!("  {key}:\n"));
        for item in list.iter() {
            if let Some(v) = item.as_string() {
                yaml.push_str(&format!("  - {}\n", yaml_scalar(&v)));
            }
        }
    }
    let path = format!("benchmarks/{slug}.yaml");
    let payload = js::obj();
    js::set_str(&payload, "team", &team);
    js::set_str(&payload, "slug", &factory);
    js::set_str(&payload, "path", &path);
    js::set_str(&payload, "content", &yaml);
    let slug_for_cb = slug.clone();
    api::factory_post("factory-file-write", &payload, move |v| {
        let s = store();
        let ok = js::get_bool(&v, "saved");
        if !ok {
            let msg = js::get_str(&v, "error");
            js::set_str(&s, "benchError", if msg.is_empty() { "Could not save the benchmark." } else { &msg });
            mjs::redraw();
            return;
        }
        js::set_bool(&s, "benchFormOpen", false);
        js::set_str(&s, "benchError", "");
        load_benchmarks(JsValue::UNDEFINED, js_sys::Array::new());
        let args = js_sys::Array::new();
        args.push(&JsValue::from_str(&slug_for_cb));
        open_benchmark(JsValue::UNDEFINED, args);
    });
    JsValue::UNDEFINED
}

pub fn save_exercise(_this: JsValue, _args: js_sys::Array) -> JsValue {
    let s = store();
    let team = js::get_str(&s, "team");
    let factory = js::get_str(&s, "slug");
    let name = js::get_str(&s, "benchExcName").trim().to_string();
    let prompt = js::get_str(&s, "benchExcPrompt");
    let slug = slugify(&name);
    if slug.is_empty() || prompt.trim().is_empty() {
        js::set_str(&s, "benchError", "An exercise needs a name and a prompt.");
        mjs::redraw();
        return JsValue::UNDEFINED;
    }
    let mut yaml = String::new();
    yaml.push_str("apiVersion: chat/v1\nkind: Exercise\nmetadata:\n");
    yaml.push_str(&format!("  name: {}\n", yaml_scalar(&slug)));
    yaml.push_str("spec:\n  prompt: |\n");
    for line in prompt.replace("\r\n", "\n").lines() {
        yaml.push_str(&format!("    {line}\n"));
    }
    let path = format!("exercises/{slug}.yaml");
    js::set_str(&s, "benchError", "");
    let payload = js::obj();
    js::set_str(&payload, "team", &team);
    js::set_str(&payload, "slug", &factory);
    js::set_str(&payload, "path", &path);
    js::set_str(&payload, "content", &yaml);
    let slug_for_cb = slug.clone();
    api::factory_post("factory-file-write", &payload, move |v| {
        let s = store();
        if !js::get_bool(&v, "saved") {
            let msg = js::get_str(&v, "error");
            js::set_str(&s, "benchError", if msg.is_empty() { "Could not save the exercise." } else { &msg });
            mjs::redraw();
            return;
        }
        js::set_str(&s, "benchExcName", "");
        js::set_str(&s, "benchExcPrompt", "");
        if js::get_bool(&s, "benchFormOpen") {
            toggle_in_draft("exercises", &slug_for_cb);
        }
        api::factory_get(
            "benchmarks",
            &format!("team={team}&slug={factory}"),
            |v| {
                let s = store();
                js::set(&s, "benchOptions", &js::get(&v, "options"));
                mjs::redraw();
            },
        );
    });
    JsValue::UNDEFINED
}

// ---------------------------------------------------------------------------
// Dot plot + table computation
// ---------------------------------------------------------------------------

fn num_of(obj: &JsValue, key: &str) -> Option<f64> {
    let v = js::get(obj, key);
    if v.is_null() || js::is_missing(&v) {
        return None;
    }
    v.as_f64()
}

fn str_arr(v: JsValue) -> Vec<String> {
    js_sys::Array::try_from(v)
        .unwrap_or_default()
        .iter()
        .filter_map(|x| x.as_string())
        .collect()
}

fn factor_value(trial: &JsValue, factor: &str) -> Option<f64> {
    if factor == "overall" {
        return num_of(trial, "overall");
    }
    if let Some(v) = num_of(&js::get(trial, "scores"), factor) {
        return Some(v);
    }
    match factor {
        "cost" => num_of(trial, "cost"),
        "time" => num_of(trial, "durationMs"),
        "inputTokens" => num_of(trial, "inputTokens"),
        "cachedTokens" => num_of(trial, "cachedTokens"),
        "outputTokens" => num_of(trial, "outputTokens"),
        "toolCalls" => num_of(trial, "toolCalls"),
        _ => None,
    }
}

fn aggregate(vals: &[f64], agg: &str) -> Option<f64> {
    if vals.is_empty() {
        return None;
    }
    match agg {
        "min" => vals.iter().cloned().fold(f64::INFINITY, f64::min).into(),
        "max" => vals.iter().cloned().fold(f64::NEG_INFINITY, f64::max).into(),
        "median" | "95p" => {
            let mut v = vals.to_vec();
            v.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
            let n = v.len();
            if agg == "median" {
                if n % 2 == 1 {
                    Some(v[n / 2])
                } else {
                    Some((v[n / 2 - 1] + v[n / 2]) / 2.0)
                }
            } else {
                let rank = ((0.95 * n as f64).ceil() as usize).max(1);
                Some(v[rank - 1])
            }
        }
        _ => Some(vals.iter().sum::<f64>() / vals.len() as f64),
    }
}

fn fmt_factor(v: f64, factor: &str) -> String {
    match factor {
        "cost" => {
            if v == 0.0 {
                "$0".to_string()
            } else if v < 0.001 {
                format!("${v:.6}")
            } else if v < 0.01 {
                format!("${v:.4}")
            } else {
                format!("${v:.3}")
            }
        }
        "time" => {
            if v >= 60000.0 {
                format!("{:.1}m", v / 60000.0)
            } else {
                format!("{:.1}s", v / 1000.0)
            }
        }
        "inputTokens" | "cachedTokens" | "outputTokens" => {
            if v >= 1000.0 {
                format!("{:.1}k", v / 1000.0)
            } else {
                format!("{v:.0}")
            }
        }
        "toolCalls" => format!("{v:.0}"),
        _ => format!("{:.0}%", v * 100.0),
    }
}

fn is_score_factor(id: &str) -> bool {
    !matches!(
        id,
        "cost" | "time" | "inputTokens" | "cachedTokens" | "outputTokens" | "toolCalls"
    )
}

fn factor_label(id: &str) -> String {
    match id {
        "overall" => "Overall".to_string(),
        "cost" => "Cost".to_string(),
        "time" => "Time".to_string(),
        "inputTokens" => "Input tokens".to_string(),
        "cachedTokens" => "Cache tokens".to_string(),
        "outputTokens" => "Output tokens".to_string(),
        "toolCalls" => "Tool calls".to_string(),
        other => other.to_string(),
    }
}

const DOT_COLORS: [&str; 8] = [
    "var(--accent)",
    "#00a888",
    "#d28e05",
    "#e24d8b",
    "#338ced",
    "#e76624",
    "var(--pastel-violet)",
    "var(--pastel-green)",
];

fn dot_color(config_names: &[String], label: &str) -> &'static str {
    let i = config_names.iter().position(|c| c == label).unwrap_or(0);
    DOT_COLORS[i % DOT_COLORS.len()]
}

pub fn refresh_view(s: &JsValue) {
    let detail = js::get(s, "benchmark");
    let bm = js::get(&detail, "benchmark");
    let runs = js_sys::Array::try_from(js::get(&detail, "runs")).unwrap_or_default();
    let latest = runs.get(0);
    let has_run = !js::is_missing(&latest) && !latest.is_null();
    let judges = str_arr(js::get(&bm, "judges"));

    let mut_factors = js_sys::Array::new();
    {
        let id = "overall";
        let f = js::obj();
        js::set_str(&f, "id", id);
        js::set_str(&f, "label", &factor_label(id));
        mut_factors.push(&f.into());
    }
    for j in &judges {
        let f = js::obj();
        js::set_str(&f, "id", j);
        js::set_str(&f, "label", j);
        mut_factors.push(&f.into());
    }
    for id in ["cost", "time", "inputTokens", "cachedTokens", "outputTokens", "toolCalls"] {
        let f = js::obj();
        js::set_str(&f, "id", id);
        js::set_str(&f, "label", &factor_label(id));
        mut_factors.push(&f.into());
    }
    js::set(s, "benchFactors", &mut_factors.clone().into());

    // Make sure the selected factors still exist.
    let factor_ids: Vec<String> = mut_factors.iter().filter_map(|f| Some(js::get_str(&f, "id"))).collect();
    for key in ["benchXFactor", "benchYFactor"] {
        if !factor_ids.contains(&js::get_str(s, key)) {
            js::set_str(s, key, "overall");
        }
    }
    for key in ["benchXAgg", "benchYAgg"] {
        if !["min", "max", "mean", "median", "95p"].contains(&js::get_str(s, key).as_str()) {
            js::set_str(s, key, "mean");
        }
    }

    let x_factor = js::get_str(s, "benchXFactor");
    let y_factor = js::get_str(s, "benchYFactor");
    let x_agg = js::get_str(s, "benchXAgg");
    let y_agg = js::get_str(s, "benchYAgg");

    let trials = if has_run {
        js_sys::Array::try_from(js::get(&latest, "trials")).unwrap_or_default()
    } else {
        js_sys::Array::new()
    };

    // Config order: latest run's configs, else benchmark configs.
    let mut config_names: Vec<String> = Vec::new();
    if has_run {
        config_names = str_arr(js::get(&latest, "configs"));
    }
    if config_names.is_empty() {
        let cfgs = js_sys::Array::try_from(js::get(&bm, "configs")).unwrap_or_default();
        for c in cfgs.iter() {
            config_names.push(js::get_str(&c, "name"));
        }
    }

    // Compute plotted points per config.
    struct Pt {
        label: String,
        x: f64,
        y: f64,
        value: String,
    }
    let mut pts: Vec<Pt> = Vec::new();
    for cfg in &config_names {
        let mine: Vec<JsValue> = trials
            .iter()
            .filter(|t| js::get_str(t, "configName") == *cfg && js::get_str(t, "state") == "success")
            .collect();
        let xs: Vec<f64> = mine.iter().filter_map(|t| factor_value(t, &x_factor)).collect();
        let ys: Vec<f64> = mine.iter().filter_map(|t| factor_value(t, &y_factor)).collect();
        let (Some(xv), Some(yv)) = (aggregate(&xs, &x_agg), aggregate(&ys, &y_agg)) else {
            continue;
        };
        pts.push(Pt {
            label: cfg.clone(),
            x: xv,
            y: yv,
            value: fmt_factor(yv, &y_factor),
        });
    }

    let plot = js::obj();
    js::set_str(&plot, "title", &format!("{} vs {}", factor_label(&y_factor), factor_label(&x_factor)));
    js::set_str(&plot, "xLabel", &format!("{} {}", x_agg, factor_label(&x_factor)));
    js::set_str(&plot, "yLabel", &format!("{} {}", y_agg, factor_label(&y_factor)));
    let width = 640.0;
    let height = 240.0;
    let pad_l = 48.0;
    let pad_r = 24.0;
    let pad_t = 18.0;
    let pad_b = 36.0;
    js::set_num(&plot, "width", width);
    js::set_num(&plot, "height", height);
    js::set_num(&plot, "padL", pad_l);
    js::set_num(&plot, "padB", pad_b);
    js::set_bool(&plot, "empty", pts.is_empty());
    let grid = js_sys::Array::new();
    let xticks = js_sys::Array::new();
    let points = js_sys::Array::new();
    if !pts.is_empty() {
        let xmin0 = pts.iter().map(|p| p.x).fold(f64::INFINITY, f64::min);
        let xmax0 = pts.iter().map(|p| p.x).fold(f64::NEG_INFINITY, f64::max);
        let ymin0 = pts.iter().map(|p| p.y).fold(f64::INFINITY, f64::min);
        let ymax0 = pts.iter().map(|p| p.y).fold(f64::NEG_INFINITY, f64::max);
        let mut xmin = xmin0;
        let mut xmax = xmax0;
        let mut ymin = ymin0;
        let mut ymax = ymax0;
        if (xmax - xmin).abs() < 1e-9 {
            let pad = if xmax.abs() > 0.0 { xmax.abs() * 0.1 } else { 1.0 };
            xmin -= pad;
            xmax += pad;
        } else {
            let d = (xmax - xmin) * 0.08;
            xmin -= d;
            xmax += d;
        }
        if (ymax - ymin).abs() < 1e-9 {
            let pad = if ymax.abs() > 0.0 { ymax.abs() * 0.1 } else { 1.0 };
            ymin -= pad;
            ymax += pad;
        } else {
            let d = (ymax - ymin) * 0.08;
            ymin -= d;
            ymax += d;
        }
        // All factors are non-negative; start the axis at zero so a padded
        // minimum never dips below it (e.g. a negative cost tick).
        if xmin0 >= 0.0 {
            xmin = 0.0;
        }
        if ymin0 >= 0.0 {
            ymin = 0.0;
        }
        // Percentage (score) axes use a fixed 0%..100% range rather than
        // scaling to the highest data point.
        if is_score_factor(&x_factor) {
            xmin = 0.0;
            xmax = 1.0;
        }
        if is_score_factor(&y_factor) {
            ymin = 0.0;
            ymax = 1.0;
        }
        let plot_w = width - pad_l - pad_r;
        let plot_h = height - pad_t - pad_b;
        let px = |v: f64| pad_l + ((v - xmin) / (xmax - xmin)) * plot_w;
        let py = |v: f64| pad_t + (1.0 - (v - ymin) / (ymax - ymin)) * plot_h;
        for i in 0..=4 {
            let v = ymin + (ymax - ymin) * ((4 - i) as f64 / 4.0);
            let g = js::obj();
            js::set_str(&g, "key", &format!("g{i}"));
            js::set_num(&g, "y", py(v));
            js::set_num(&g, "x1", pad_l);
            js::set_num(&g, "x2", width - pad_r);
            js::set_str(&g, "label", &fmt_factor(v, &y_factor));
            grid.push(&g.into());
        }
        for i in 0..=4 {
            let v = xmin + (xmax - xmin) * (i as f64 / 4.0);
            let t = js::obj();
            js::set_str(&t, "key", &format!("x{i}"));
            js::set_num(&t, "x", px(v));
            js::set_num(&t, "labelY", height - pad_b + 16.0);
            js::set_str(&t, "label", &fmt_factor(v, &x_factor));
            xticks.push(&t.into());
        }
        for (i, p) in pts.iter().enumerate() {
            let cx = px(p.x);
            let cy = py(p.y);
            let o = js::obj();
            js::set_str(&o, "key", &format!("p{i}"));
            js::set_num(&o, "cx", cx);
            js::set_num(&o, "cy", cy);
            js::set_str(&o, "color", dot_color(&config_names, &p.label));
            js::set_str(&o, "label", &p.label);
            js::set_num(&o, "labelX", cx);
            js::set_num(&o, "labelY", (cy - 10.0).max(12.0));
            js::set_str(&o, "value", &p.value);
            js::set_num(&o, "valueY", cy + 16.0);
            points.push(&o.into());
        }
    }
    js::set(&plot, "grid", &grid.into());
    js::set(&plot, "xTicks", &xticks.into());
    js::set(&plot, "points", &points.into());
    js::set_num(&plot, "plotLeft", pad_l);
    js::set_num(&plot, "plotRight", width - pad_r);
    js::set_num(&plot, "plotTop", pad_t);
    js::set_num(&plot, "plotBottom", height - pad_b);
    js::set(s, "benchPlot", &plot.into());

    // Incomplete-results warning lines (server-computed per run).
    let warn_lines = js_sys::Array::new();
    if has_run {
        let warnings = js_sys::Array::try_from(js::get(&latest, "warnings")).unwrap_or_default();
        for w in warnings.iter() {
            let mut line = format!("{} · {} failed", js::get_str(&w, "config"), js::get_num(&w, "failed"));
            let unscored = js_sys::Array::try_from(js::get(&w, "unscored")).unwrap_or_default();
            for u in unscored.iter() {
                line.push_str(&format!(
                    " · {} unscored {}",
                    js::get_str(&u, "judge"),
                    js::get_num(&u, "count") as i64
                ));
            }
            warn_lines.push(&JsValue::from_str(&line));
        }
    }
    js::set(s, "benchIncomplete", &warn_lines.into());

    // Results table rows: one per config, expandable to its trials.
    let open_list: Vec<String> = js_sys::Array::try_from(js::get(s, "benchOpen")).unwrap_or_default()
        .iter()
        .filter_map(|x| x.as_string())
        .collect();
    let rows = js_sys::Array::new();
    for (i, cfg) in config_names.iter().enumerate() {
        let all: Vec<JsValue> = trials
            .iter()
            .filter(|t| js::get_str(t, "configName") == *cfg)
            .collect();
        let ok: Vec<&JsValue> = all.iter().filter(|t| js::get_str(t, "state") == "success").collect();
        let cells = js_sys::Array::new();
        for (j, judge) in judges.iter().enumerate() {
            let vals: Vec<f64> = ok.iter().filter_map(|t| num_of(&js::get(t, "scores"), judge)).collect();
            let cell = js::obj();
            js::set_str(&cell, "key", &format!("c{i}-{j}"));
            js::set_str(
                &cell,
                "text",
                &match aggregate(&vals, "mean") {
                    Some(v) => format!("{:.0}%", v * 100.0),
                    None => "—".to_string(),
                },
            );
            cells.push(&cell.into());
        }
        let overall_vals: Vec<f64> = ok.iter().filter_map(|t| num_of(t, "overall")).collect();
        let overall = aggregate(&overall_vals, "mean");
        let trial_rows = js_sys::Array::new();
        for t in all.iter() {
            let tr = js::obj();
            js::set_str(&tr, "key", &format!("t{}", js::get_num(t, "id") as i64));
            js::set_str(&tr, "exercise", &js::get_str(t, "exercise"));
            let session = js::get_str(t, "sessionId");
            let short: String = if session.len() == 32 && session.chars().all(|c| c.is_ascii_hexdigit()) {
                session[..6].to_string()
            } else {
                session.clone()
            };
            js::set_str(&tr, "session", &session);
            js::set_str(&tr, "sessionText", &short);
            let worker = js::get_str(t, "worker");
            let model = js::get_str(t, "model");
            let agent = if model.is_empty() {
                worker
            } else {
                format!("{worker} · {model}")
            };
            js::set_str(&tr, "agent", &agent);
            let state = js::get_str(t, "state");
            js::set_str(&tr, "state", if state == "success" { "ok" } else { &state });
            let overall_t = num_of(t, "overall").map(|v| format!("{:.0}%", v * 100.0)).unwrap_or_else(|| "—".to_string());
            let value = format!(
                "{overall_t} · {} · {}",
                fmt_factor(js::get_num(t, "cost"), "cost"),
                fmt_factor(js::get_num(t, "durationMs"), "time")
            );
            js::set_str(&tr, "value", &value);
            trial_rows.push(&tr.into());
        }
        let row = js::obj();
        js::set_str(&row, "key", cfg);
        js::set_str(&row, "config", cfg);
        js::set_str(&row, "color", DOT_COLORS[i % DOT_COLORS.len()]);
        js::set(&row, "cells", &cells.into());
        js::set_str(
            &row,
            "overallText",
            &overall.map(|v| format!("{:.0}%", v * 100.0)).unwrap_or_else(|| "—".to_string()),
        );
        js::set_str(&row, "trialsText", &format!("{}/{}", ok.len(), all.len()));
        js::set_bool(&row, "open", open_list.contains(cfg));
        js::set(&row, "trials", &trial_rows.into());
        rows.push(&row.into());
    }
    js::set(s, "benchRows", &rows.into());
}

pub fn set_agg(_this: JsValue, args: js_sys::Array) -> JsValue {
    let axis = js::arg_str(&args, 0);
    let value = js::arg_str(&args, 1);
    let s = store();
    let key = if axis == "x" { "benchXAgg" } else { "benchYAgg" };
    js::set_str(&s, key, &value);
    close_dropdown();
    refresh_view(&s);
    mjs::redraw();
    JsValue::UNDEFINED
}

pub fn set_factor(_this: JsValue, args: js_sys::Array) -> JsValue {
    let axis = js::arg_str(&args, 0);
    let value = js::arg_str(&args, 1);
    let s = store();
    let key = if axis == "x" { "benchXFactor" } else { "benchYFactor" };
    js::set_str(&s, key, &value);
    close_dropdown();
    refresh_view(&s);
    mjs::redraw();
    JsValue::UNDEFINED
}

pub fn toggle_config(_this: JsValue, args: js_sys::Array) -> JsValue {
    let config = js::arg_str(&args, 0);
    let s = store();
    let list = js_sys::Array::try_from(js::get(&s, "benchOpen")).unwrap_or_default();
    let mut vals: Vec<String> = Vec::new();
    let mut found = false;
    for item in list.iter() {
        if let Some(x) = item.as_string() {
            if x == config {
                found = true;
            } else {
                vals.push(x);
            }
        }
    }
    if !found {
        vals.push(config);
    }
    let next = js_sys::Array::new();
    for v in vals {
        next.push(&JsValue::from_str(&v));
    }
    js::set(&s, "benchOpen", &next.into());
    refresh_view(&s);
    mjs::redraw();
    JsValue::UNDEFINED
}

pub fn extend(d: &mut Def) {
    d.method("loadBenchmarks", load_benchmarks)
        .method("openBenchmark", open_benchmark)
        .method("closeBenchmark", close_benchmark)
        .method("runBenchmark", run_benchmark)
        .method("newBenchmark", new_benchmark)
        .method("editBenchmark", edit_benchmark)
        .method("cancelBenchForm", cancel_form)
        .method("toggleBenchExercise", toggle_exercise)
        .method("toggleBenchJudge", toggle_judge)
        .method("addBenchConfig", add_config)
        .method("removeBenchConfig", remove_config)
        .method("setBenchConfigField", set_config_field)
        .method("setBenchDraftField", set_draft_field)
        .method("setBenchTrials", set_bench_trials)
        .method("setBenchExerciseDraft", set_exercise_draft)
        .method("saveBenchmark", save_benchmark)
        .method("saveExercise", save_exercise)
        .method("setBenchAgg", set_agg)
        .method("setBenchFactor", set_factor)
        .method("toggleBenchConfig", toggle_config);
}
