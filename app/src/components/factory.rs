use wasm_bindgen::{JsCast, JsValue};

use rustex1_kit::mjs::Def;
use rustex1_kit::{js, mjs};

use crate::api;

pub const STORE: &str = "factory";
pub const EXPR: &str = "$store.factory";

/// Inspector collapse state, persisted per browser (blueprint view scope,
/// not per blueprint instance).
const INSPECTOR_COLLAPSED_KEY: &str = "chat.blueprint.inspectorCollapsed";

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
            js::set(&s, "judges", &js_sys::Array::new().into());
            js::set(&s, "suggestions", &js_sys::Array::new().into());
            js::set(&s, "benchmarks", &js_sys::Array::new().into());
            js::set(&s, "benchmark", &js::obj().into());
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

fn load_judges(_this: JsValue, _args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    let team = js::get_str(&s, "team");
    let slug = js::get_str(&s, "slug");
    if team.is_empty() || slug.is_empty() {
        return JsValue::UNDEFINED;
    }
    let q = format!("team={team}&slug={slug}");
    api::factory_get("judges", &q, |v| {
        let s = mjs::store_ref(STORE);
        js::set(&s, "judges", &js::get(&v, "judges"));
    });
    JsValue::UNDEFINED
}

fn open_judge(_this: JsValue, args: js_sys::Array) -> JsValue {
    open_judge_at(js::arg_str(&args, 0), "details".to_string())
}

fn open_judge_tab(_this: JsValue, args: js_sys::Array) -> JsValue {
    open_judge_at(js::arg_str(&args, 0), js::arg_str(&args, 1))
}

fn open_judge_at(slug: String, tab: String) -> JsValue {
    let tab = match tab.as_str() {
        "details" | "config" => tab,
        _ => "details".to_string(),
    };
    let s = mjs::store_ref(STORE);
    let team = js::get_str(&s, "team");
    let factory = js::get_str(&s, "slug");
    if team.is_empty() || factory.is_empty() || slug.is_empty() {
        return JsValue::UNDEFINED;
    }
    if js::get_str(&s, "judgeSlug") != slug {
        js::set_str(&s, "judgeSlug", &slug);
        js::set_str(&s, "judgeMetric", "passRate");
        js::set_str(&s, "judgeWorker", "");
        js::set_num(&s, "judgePage", 0.0);
        js::set(&s, "judge", &js::obj().into());
    }
    js::set_str(&s, "judgeTab", &tab);
    js::set_str(&s, "judgeNote", "");
    crate::components::factory_defs::push_judge_route(&slug, &tab);
    js::set_str(&mjs::store_ref("home"), "primary", "judge");
    load_judge(true);
    mjs::redraw();
    JsValue::UNDEFINED
}

fn load_judge(reset_draft: bool) {
    if !reset_draft && js::get_str(&mjs::store_ref("home"), "primary") != "judge" { return; }
    let s = mjs::store_ref(STORE);
    let slug = js::get_str(&s, "judgeSlug");
    let enc = |v: String| js_sys::encode_uri_component(&v).as_string().unwrap_or_default();
    let q = format!(
        "team={}&slug={}&judge={}&worker={}",
        js::get_str(&s, "team"),
        js::get_str(&s, "slug"),
        enc(slug.clone()),
        enc(js::get_str(&s, "judgeWorker"))
    );
    api::factory_get("judge", &q, move |v| {
        let s = mjs::store_ref(STORE);
        if js::get_str(&s, "judgeSlug") != slug || js::is_missing(&js::get(&v, "judge")) {
            return;
        }
        let changed = !crate::components::live::same_json(&js::get(&s, "judge"), &v);
        if changed { js::set(&s, "judge", &v); }
        let batch_running = !js::get(&v, "batch").is_null() && !js::is_missing(&js::get(&v, "batch"));
        if !batch_running && js::get_str(&s, "judgeNote").starts_with("Queued ") {
            js::set_str(&s, "judgeNote", "");
        }
        if batch_running {
            js::set_str(&s, "judgeNote", "");
            if !js::get_bool(&s, "judgePolling") {
                js::set_bool(&s, "judgePolling", true);
                let cb = js::cb_void(move |_this, _args| {
                    js::set_bool(&mjs::store_ref(STORE), "judgePolling", false);
                    load_judge(false);
                });
                js::call_global("setTimeout", &[cb, JsValue::from_f64(3000.0)]);
            }
        }
        if !changed && !reset_draft { return; }
        if reset_draft || js::get_str(&js::get(&s, "judgeDraft"), "slug") != slug {
            js::set(&s, "judgeDraft", &crate::components::judge_detail::draft(&v));
        }
        show_judge(&s);
    });
}

fn show_judge(s: &JsValue) {
    let view = crate::components::judge_detail::view(
        &js::get(s, "judge"),
        &js::get_str(s, "judgeMetric"),
        js::get_num(s, "judgePage"),
    );
    js::set(s, "judgeView", &view);
}

fn set_judge_tab(_this: JsValue, args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    let tab = js::arg_str(&args, 0);
    js::set_str(&s, "judgeTab", &tab);
    js::set_str(&s, "judgeNote", "");
    crate::components::factory_defs::push_judge_route(&js::get_str(&s, "judgeSlug"), &tab);
    mjs::redraw();
    JsValue::UNDEFINED
}

fn set_judge_metric(_this: JsValue, args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    js::set_str(&s, "judgeMetric", &js::arg_str(&args, 0));
    show_judge(&s);
    mjs::redraw();
    JsValue::UNDEFINED
}

fn set_judge_worker(_this: JsValue, args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    js::set_str(&s, "judgeWorker", &js::arg_str(&args, 0));
    js::set_num(&s, "judgePage", 0.0);
    load_judge(false);
    mjs::redraw();
    JsValue::UNDEFINED
}

fn page_judge(_this: JsValue, args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    let page = js::get_num(&s, "judgePage") + js::arg_num(&args, 0, 0.0);
    js::set_num(&s, "judgePage", page.max(0.0));
    show_judge(&s);
    mjs::redraw();
    JsValue::UNDEFINED
}

fn draft_list(key: &str) -> (JsValue, js_sys::Array) {
    let draft = js::get(&mjs::store_ref(STORE), "judgeDraft");
    let items = crate::components::list(&js::get(&draft, key));
    (draft, items)
}

fn add_judge_worker(_this: JsValue, args: js_sys::Array) -> JsValue {
    let name = js::arg_str(&args, 0);
    if !name.is_empty() {
        let (draft, workers) = draft_list("workers");
        let next = workers.slice(0, workers.length());
        next.push(&name.into());
        js::set(&draft, "workers", &next.into());
        mjs::redraw();
    }
    JsValue::UNDEFINED
}

fn remove_judge_worker(_this: JsValue, args: js_sys::Array) -> JsValue {
    let name = js::arg_str(&args, 0);
    let (draft, workers) = draft_list("workers");
    let next = js_sys::Array::new();
    for w in workers.iter().filter(|w| w.as_string().as_deref() != Some(name.as_str())) {
        next.push(&w);
    }
    js::set(&draft, "workers", &next.into());
    mjs::redraw();
    JsValue::UNDEFINED
}

fn add_judge_label(_this: JsValue, _args: js_sys::Array) -> JsValue {
    let (draft, labels) = draft_list("labels");
    let label = js::obj();
    js::set_str(&label, "value", "");
    js::set_str(&label, "description", "");
    js::set_num(&label, "score", 0.0);
    let next = labels.slice(0, labels.length());
    next.push(&label);
    js::set(&draft, "labels", &next.into());
    mjs::redraw();
    JsValue::UNDEFINED
}

fn remove_judge_label(_this: JsValue, args: js_sys::Array) -> JsValue {
    let index = js::arg_num(&args, 0, -1.0);
    let (draft, labels) = draft_list("labels");
    let next = js_sys::Array::new();
    for (i, l) in labels.iter().enumerate() {
        if i as f64 != index {
            next.push(&l);
        }
    }
    js::set(&draft, "labels", &next.into());
    mjs::redraw();
    JsValue::UNDEFINED
}

fn backfill_payload(preview: bool) -> JsValue {
    let s = mjs::store_ref(STORE);
    let b = js::get(&s, "judgeBackfill");
    let payload = js::obj();
    for key in ["team", "slug"] {
        js::set_str(&payload, key, &js::get_str(&s, key));
    }
    js::set_str(&payload, "judge", &js::get_str(&s, "judgeSlug"));
    js::set_str(&payload, "from", &js::get_str(&b, "from"));
    js::set_str(&payload, "to", &js::get_str(&b, "to"));
    js::set_bool(&payload, "rejudge", js::get_str(&b, "rejudge") == "true");
    js::set_bool(&payload, "preview", preview);
    payload.into()
}

fn error_text(v: &JsValue) -> String {
    let error = js::get(v, "error");
    error.as_string().unwrap_or_else(|| js::get_str(&error, "message"))
}

fn open_backfill(_this: JsValue, _args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    let b = js::obj();
    js::set_bool(&b, "open", true);
    js::set_str(&b, "from", &crate::components::date_range::days_ago(29));
    js::set_str(&b, "to", &crate::components::date_range::days_ago(0));
    js::set_str(&b, "rejudge", "false");
    js::set_bool(&b, "busy", false);
    js::set_str(&b, "error", "");
    js::set_num(&b, "seq", 0.0);
    js::set(&b, "preview", &JsValue::NULL);
    js::set(&s, "judgeBackfill", &b.into());
    js::call(&mjs::store_ref("daterange"), "reset", &[]);
    preview_backfill(JsValue::UNDEFINED, js_sys::Array::new());
    mjs::redraw();
    JsValue::UNDEFINED
}

fn close_backfill(_this: JsValue, _args: js_sys::Array) -> JsValue {
    let b = js::get(&mjs::store_ref(STORE), "judgeBackfill");
    js::set_bool(&b, "open", false);
    mjs::redraw();
    JsValue::UNDEFINED
}

fn preview_backfill(_this: JsValue, _args: js_sys::Array) -> JsValue {
    let b = js::get(&mjs::store_ref(STORE), "judgeBackfill");
    let seq = js::get_num(&b, "seq") + 1.0;
    js::set_num(&b, "seq", seq);
    js::set(&b, "preview", &JsValue::NULL);
    js::set_str(&b, "error", "");
    let cb = js::cb_void(move |_this, _args| {
        let b = js::get(&mjs::store_ref(STORE), "judgeBackfill");
        if js::get_num(&b, "seq") != seq {
            return;
        }
        api::factory_post("judge-backfill", &backfill_payload(true), move |v| {
            let b = js::get(&mjs::store_ref(STORE), "judgeBackfill");
            if js::get_num(&b, "seq") != seq {
                return;
            }
            if js::get_num(&v, "total").is_nan() || !js::get(&v, "error").is_undefined() {
                js::set_str(&b, "error", &error_text(&v));
            } else {
                js::set(&b, "preview", &v);
            }
            mjs::redraw();
        });
    });
    js::call_global("setTimeout", &[cb, JsValue::from_f64(60.0)]);
    mjs::redraw();
    JsValue::UNDEFINED
}

fn run_backfill(_this: JsValue, _args: js_sys::Array) -> JsValue {
    let b = js::get(&mjs::store_ref(STORE), "judgeBackfill");
    js::set_bool(&b, "busy", true);
    js::set_str(&b, "error", "");
    api::factory_post("judge-backfill", &backfill_payload(false), |v| {
        let s = mjs::store_ref(STORE);
        let b = js::get(&s, "judgeBackfill");
        js::set_bool(&b, "busy", false);
        if !js::get(&v, "error").is_undefined() {
            js::set_str(&b, "error", &error_text(&v));
        } else {
            js::set_bool(&b, "open", false);
            js::set_str(&s, "judgeNote", &format!("Queued {} runs for judging.", js::get_num(&v, "queued")));
            let cb = js::cb_void(|_this, _args| load_judge(false));
            js::call_global("setTimeout", &[cb, JsValue::from_f64(1200.0)]);
        }
        mjs::redraw();
    });
    mjs::redraw();
    JsValue::UNDEFINED
}

fn save_judge(_this: JsValue, _args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    let draft = js::get(&s, "judgeDraft");
    let payload: JsValue = js_sys::Object::assign(&js::obj(), &js_sys::Object::from(draft)).into();
    for key in ["team", "slug"] {
        js::set_str(&payload, key, &js::get_str(&s, key));
    }
    js::set_str(&payload, "judge", &js::get_str(&s, "judgeSlug"));
    js::set_str(&s, "judgeNote", "Saving…");
    api::factory_post("judge-save", &payload, |v| {
        let s = mjs::store_ref(STORE);
        if js::get_bool(&v, "saved") {
            js::set_str(&s, "judgeNote", "Saved to the judge file.");
            load_judge(true);
        } else {
            let error = js::get(&v, "error");
            let message = error.as_string().unwrap_or_else(|| js::get_str(&error, "message"));
            let message = if message.is_empty() { "The judge was not saved.".to_string() } else { message };
            js::set_str(&s, "judgeNote", &message);
        }
        mjs::redraw();
    });
    mjs::redraw();
    JsValue::UNDEFINED
}

fn judge_run(_this: JsValue, args: js_sys::Array) -> JsValue {
    let judge = js::arg_str(&args, 0);
    let session = js::arg_str(&args, 1);
    let s = mjs::store_ref(STORE);
    let payload = js::obj();
    js::set_str(&payload, "team", &js::get_str(&s, "team"));
    js::set_str(&payload, "slug", &js::get_str(&s, "slug"));
    js::set_str(&payload, "judge", &judge);
    js::set_str(&payload, "session", &session);
    js::set_str(&s, "judgeNote", "Judging queued. The result appears here when the judge answers.");
    api::factory_post("judge-run", &payload, |_| {});
    for ms in [1500.0, 4000.0, 10000.0, 30000.0, 90000.0] {
        let cb = js::cb_void(move |_this, _args| load_judge(false));
        js::call_global("setTimeout", &[cb, JsValue::from_f64(ms)]);
    }
    mjs::redraw();
    JsValue::UNDEFINED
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
        filter_suggestion_rows(&s);
    });
    JsValue::UNDEFINED
}

fn suggestion_tab(_this: JsValue, args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    let tab = js::arg_str(&args, 0);
    js::set_str(&s, "suggestionTab", &tab);
    filter_suggestion_rows(&s);
    mjs::redraw();
    JsValue::UNDEFINED
}

/// The rows the table renders: `suggestions` filtered by the active tab.
/// A plain field (not a method) so the template's for_each and the empty
/// check can read it.
fn filter_suggestion_rows(s: &JsValue) {
    let tab = js::get_str(s, "suggestionTab");
    let rows = js_sys::Array::try_from(js::get(s, "suggestions")).unwrap_or_default();
    let out = js_sys::Array::new();
    for row in rows.iter() {
        if tab.is_empty() || js::get_str(&row, "status") == tab {
            out.push(&row);
        }
    }
    js::set(s, "suggestionRows", &out.into());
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

fn load_si_settings(_this: JsValue, _args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    let team = js::get_str(&s, "team");
    let slug = js::get_str(&s, "slug");
    if team.is_empty() || slug.is_empty() {
        return JsValue::UNDEFINED;
    }
    let q = format!("team={team}&slug={slug}");
    api::factory_get("si-settings", &q, |v| {
        let s = mjs::store_ref(STORE);
        let agent = js::get_str(&v, "agent");
        js::set_str(&s, "siAgent", &agent);
        js::set_str(&s, "siAgentDraft", &agent);
    });
    JsValue::UNDEFINED
}

fn load_si_workers(_this: JsValue, _args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    let team = js::get_str(&s, "team");
    let slug = js::get_str(&s, "slug");
    if team.is_empty() || slug.is_empty() {
        return JsValue::UNDEFINED;
    }
    let q = format!("team={team}&slug={slug}");
    api::factory_get("workers", &q, |v| {
        let s = mjs::store_ref(STORE);
        js::set(&s, "siWorkers", &js::get(&v, "workers"));
    });
    JsValue::UNDEFINED
}

fn toggle_si_form(_this: JsValue, _args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    let open = js::flag(&s, "siFormOpen", false);
    js::set_bool(&s, "siFormOpen", !open);
    if !open {
        load_si_workers(JsValue::UNDEFINED, js_sys::Array::new());
    }
    mjs::redraw();
    JsValue::UNDEFINED
}

fn set_si_agent_draft(_this: JsValue, args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    js::set_str(&s, "siAgentDraft", &js::arg_str(&args, 0));
    mjs::redraw();
    JsValue::UNDEFINED
}

fn save_si_agent(_this: JsValue, _args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    let team = js::get_str(&s, "team");
    let slug = js::get_str(&s, "slug");
    let agent = js::get_str(&s, "siAgentDraft");
    let payload = js::obj();
    js::set_str(&payload, "team", &team);
    js::set_str(&payload, "slug", &slug);
    js::set_str(&payload, "agent", &agent);
    api::factory_post("si-settings", &payload, |v| {
        let s = mjs::store_ref(STORE);
        let agent = js::get_str(&v, "agent");
        js::set_str(&s, "siAgent", &agent);
        js::set_str(&s, "siAgentDraft", &agent);
        js::set_bool(&s, "siFormOpen", false);
        mjs::redraw();
    });
    JsValue::UNDEFINED
}

/// One click on a suggestion row: send it as the input prompt of a new
/// blueprint cycle, then jump to the Jobs page to watch it.
fn cycle_suggestion(_this: JsValue, args: js_sys::Array) -> JsValue {
    let id = js::arg_str(&args, 0);
    let s = mjs::store_ref(STORE);
    let team = js::get_str(&s, "team");
    let slug = js::get_str(&s, "slug");
    let payload = js::obj();
    js::set_str(&payload, "team", &team);
    js::set_str(&payload, "slug", &slug);
    js::set_str(&payload, "id", &id);
    api::factory_post("si-cycle", &payload, |_v| {
        js::call(&mjs::store_ref("scope"), "go", &[JsValue::from_str("jobs")]);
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
    refresh_section(&js::get_str(&mjs::store_ref("home"), "primary"));
    crate::components::factory_defs::reload_defs();
    load_runners(JsValue::UNDEFINED, js_sys::Array::new());
    crate::components::factory_defs::try_pending();
}

pub fn refresh_section(section: &str) {
    let s = mjs::store_ref(STORE);
    let team = js::get_str(&mjs::store_ref("scope"), "team");
    if !team.is_empty() && js::get_str(&s, "team") != team { return; }
    let args = js_sys::Array::new();
    match section {
        "judges" | "judge" => load_judges(JsValue::UNDEFINED, args),
        "benchmarks" | "benchmark" => load_benchmarks(JsValue::UNDEFINED, args),
        "metrics" | "dashboard" => load_metrics(JsValue::UNDEFINED, args),
        "self-improvement" => {
            load_suggestions(JsValue::UNDEFINED, args.clone());
            load_si_settings(JsValue::UNDEFINED, args.clone());
            if js::get_bool(&s, "siFormOpen") { load_si_workers(JsValue::UNDEFINED, args); }
            JsValue::UNDEFINED
        }
        _ => JsValue::UNDEFINED,
    };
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

fn load_benchmarks(this: JsValue, args: js_sys::Array) -> JsValue {
    crate::components::bench_ui::load_benchmarks(this, args)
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
}

fn save_graph(_this: JsValue, args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    let state = js::obj();
    let pan = js::obj();
    js::set_num(&pan, "x", js::arg_num(&args, 0, 0.0));
    js::set_num(&pan, "y", js::arg_num(&args, 1, 0.0));
    let zoom = js::obj();
    js::set_num(&zoom, "z", js::arg_num(&args, 2, 1.0));
    js::set(&state, "pan", &pan.into());
    js::set(&state, "zoom", &zoom.into());
    let graph = crate::components::blueprint_graph::layout_of(STORE, "blueprint");
    let positions = js::obj();
    for item in js_sys::Array::from(&js::get(&graph, "nodes")).iter() {
        let p = js::obj();
        js::set_num(&p, "x", js::get_num(&item, "x"));
        js::set_num(&p, "y", js::get_num(&item, "y"));
        js::set(&positions, &js::get_str(&js::get(&item, "node"), "path"), &p.into());
    }
    js::set(&state, "nodes", &positions.into());
    let payload = js::obj();
    js::set_str(&payload, "team", &js::get_str(&s, "team"));
    js::set_str(&payload, "slug", &js::get_str(&s, "slug"));
    js::set(&payload, "state", &state.into());
    api::factory_post("graph-state", &payload.into(), |_| {});
    JsValue::UNDEFINED
}

fn bp_node(path: &str) -> JsValue {
    let s = mjs::store_ref(STORE);
    crate::components::blueprint_model::node_of(&js::get(&s, "blueprint"), path)
}

fn select_stage(_this: JsValue, args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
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
    let collapsed = !js::get_bool(&s, "inspectorCollapsed");
    js::set_bool(&s, "inspectorCollapsed", collapsed);
    crate::helpers::ls_set_bool(INSPECTOR_COLLAPSED_KEY, collapsed);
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
        .val("judges", &js_sys::Array::new().into())
        .val("judge", &js::obj().into())
        .val("judgeView", &js::obj().into())
        .val("judgeDraft", &js::obj().into())
        .val("judgeBackfill", &js::obj().into())
        .bool("judgePolling", false)
        .str("judgeTab", "details")
        .str("judgeMetric", "passRate")
        .str("judgeWorker", "")
        .num("judgePage", 0.0)
        .str("judgeNote", "")
        .str("judgeSlug", "")
        .val("suggestions", &js_sys::Array::new().into())
        .val(
            "suggestionCounts",
            &js::obj().into(),
        )
        .str("suggestionTab", "review")
        .str("siAgent", "")
        .str("siAgentDraft", "")
        .bool("siFormOpen", false)
        .val("siWorkers", &js_sys::Array::new().into())
        .val("benchmarks", &js_sys::Array::new().into())
        .val("benchmark", &js::obj().into())
        .val("benchDraft", &crate::components::bench_ui::empty_draft())
        .val("benchOptions", &crate::components::bench_ui::empty_options())
        .val("benchPlot", &crate::components::bench_ui::empty_plot())
        .val("benchRows", &js_sys::Array::new().into())
        .val("benchIncomplete", &js_sys::Array::new().into())
        .val("benchFactors", &js_sys::Array::new().into())
        .bool("benchFormOpen", false)
        .str("benchError", "")
        .str("benchSlug", "")
        .str("benchShown", "")
        .bool("benchPolling", false)
        .str("benchXAgg", "mean")
        .str("benchXFactor", "time")
        .str("benchYAgg", "mean")
        .str("benchYFactor", "overall")
        .val("benchOpen", &js_sys::Array::new().into())
        .str("benchExcName", "")
        .str("benchExcPrompt", "")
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
        .bool("inspectorCollapsed", crate::helpers::ls_bool(INSPECTOR_COLLAPSED_KEY, false))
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
        .method("loadJudges", load_judges)
        .method("loadSuggestions", load_suggestions)
        .method("loadBenchmarks", load_benchmarks)
        .method("loadRunners", load_runners)
        .method("loadMetrics", load_metrics)
        .method("selectStage", select_stage)
        .method("clearStage", clear_stage)
        .method("setInspectorTab", set_inspector_tab)
        .method("setStageTab", set_stage_tab)
        .method("toggleInspector", toggle_inspector)
        .method("mountGraph", crate::components::blueprint_graph::mount)
        .method("saveGraph", save_graph)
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
        .val("suggestionRows", &js_sys::Array::new().into())
        .method("setSuggestionTab", suggestion_tab)
        .method("setSuggestion", set_suggestion)
        .method("runSelfImprovement", run_self_improvement)
        .method("loadSiSettings", load_si_settings)
        .method("loadSiWorkers", load_si_workers)
        .method("toggleSiForm", toggle_si_form)
        .method("setSiAgentDraft", set_si_agent_draft)
        .method("saveSiAgent", save_si_agent)
        .method("cycleSuggestion", cycle_suggestion)
        .method("openJudge", open_judge)
        .method("openJudgeTab", open_judge_tab)
        .method("judgeRun", judge_run)
        .method("setJudgeTab", set_judge_tab)
        .method("setJudgeMetric", set_judge_metric)
        .method("setJudgeWorker", set_judge_worker)
        .method("pageJudge", page_judge)
        .method("addJudgeWorker", add_judge_worker)
        .method("removeJudgeWorker", remove_judge_worker)
        .method("addJudgeLabel", add_judge_label)
        .method("removeJudgeLabel", remove_judge_label)
        .method("saveJudge", save_judge)
        .method("openBackfill", open_backfill)
        .method("closeBackfill", close_backfill)
        .method("previewBackfill", preview_backfill)
        .method("runBackfill", run_backfill)
        .method("runningRun", running_run)
        .method("attach", attach);
    crate::components::factory_defs::extend(d);
    crate::components::bench_ui::extend(d);
    mjs::store(STORE, &d.finish());
}
