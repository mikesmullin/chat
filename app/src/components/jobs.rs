use wasm_bindgen::JsValue;

use rustex1_kit::mjs::Def;
use rustex1_kit::{js, mjs};

use crate::api;

pub const STORE: &str = "jobs";
pub const EXPR: &str = "$store.jobs";

fn redraw() {
    mjs::redraw();
}

fn notice(s: &JsValue, text: &str) {
    crate::components::validation_info::note("jobs-notice", "jobs", text);
    js::set_str(s, "notice", text);
}

fn load_jobs(_this: JsValue, _args: js_sys::Array) -> JsValue {
    api::jobs_get("jobs", &api::scope_query(), |v| {
        let s = mjs::store_ref(STORE);
        js::set(&s, "jobs", &js::get(&v, "jobs"));
    });
    JsValue::UNDEFINED
}

fn load_runs(_this: JsValue, _args: js_sys::Array) -> JsValue {
    api::jobs_get("runs", &api::scoped_query("limit=60"), |v| {
        let s = mjs::store_ref(STORE);
        js::set(&s, "runs", &js::get(&v, "runs"));
    });
    JsValue::UNDEFINED
}

fn runs_for_job(_this: JsValue, args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    let name = js::arg_str(&args, 0);
    let out = js_sys::Array::new();
    for run in js_sys::Array::from(&js::get(&s, "runs")).iter() {
        if js::get_str(&run, "jobName") == name {
            out.push(&run);
        }
    }
    out.into()
}

fn jobs_for_basedir(_this: JsValue, args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    let basedir = js::arg_str(&args, 0);
    let out = js_sys::Array::new();
    for job in js_sys::Array::from(&js::get(&s, "jobs")).iter() {
        if js::get_str(&job, "basedir") == basedir {
            out.push(&job);
        }
    }
    out.into()
}

fn basedirs(_this: JsValue, _args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    let out = js_sys::Array::new();
    let mut seen: Vec<String> = Vec::new();
    for job in js_sys::Array::from(&js::get(&s, "jobs")).iter() {
        let basedir = js::get_str(&job, "basedir");
        if !seen.contains(&basedir) {
            seen.push(basedir.clone());
            out.push(&JsValue::from_str(&basedir));
        }
    }
    out.into()
}

fn runs_for_basedir(_this: JsValue, args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    let basedir = js::arg_str(&args, 0);
    let out = js_sys::Array::new();
    let jobs = js_sys::Array::from(&js::get(&s, "jobs"));
    for run in js_sys::Array::from(&js::get(&s, "runs")).iter() {
        let label = js::get_str(&run, "label");
        let job_name = js::get_str(&run, "jobName");
        let mut match_job = false;
        for job in jobs.iter() {
            if js::get_str(&job, "name") == job_name && js::get_str(&job, "basedir") == basedir {
                match_job = true;
                break;
            }
        }
        if match_job || label.starts_with(&format!("{basedir}:")) {
            out.push(&run);
        }
    }
    out.into()
}

fn open_run(_this: JsValue, args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    let id = js::arg_str(&args, 0);
    js::set_str(&s, "runId", &id);
    js::set_bool(&s, "runOpen", true);
    js::set(&s, "run", &js::obj());
    js::set_str(&mjs::store_ref("home"), "primary", "run");
    // The run page owns its URL, so a pipeline run is linkable like a session.
    mjs::router_set(&format!("/runs/job/{id}"));
    refresh_run();
    redraw();
    JsValue::UNDEFINED
}

fn toggle_run(_this: JsValue, args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    let id = js::arg_str(&args, 0);
    if id.is_empty() {
        return JsValue::UNDEFINED;
    }
    if js::get_bool(&s, "runOpen") && js::get_str(&s, "runId") == id {
        js::set_bool(&s, "runOpen", false);
        js::set_str(&s, "runId", "");
        redraw();
        return JsValue::UNDEFINED;
    }
    open_run(_this, args)
}

fn refresh_run() {
    let s = mjs::store_ref(STORE);
    let id = js::get_str(&s, "runId");
    if id.is_empty() {
        return;
    }
    api::jobs_get("run", &api::scoped_query(&format!("id={id}&journal=60")), move |v| {
        let s = mjs::store_ref(STORE);
        if js::get_str(&s, "runId") != id {
            return;
        }
        js::set(&s, "run", &js::get(&v, "run"));
        let tail = js::get(&v, "journalTail");
        let list = js_sys::Array::from(&tail);
        let mut rows = Vec::new();
        for entry in list.iter() {
            let row = entry.clone();
            let data = js::get(&entry, "data");
            let message = js::get_str(&entry, "message");
            js::set_str(&row, "messageHtml", &crate::helpers::markdown_to_html(&message));
            js::set(&row, "data", &data);
            rows.push(row);
        }
        let arr = js_sys::Array::new();
        for r in rows.iter().rev() {
            arr.push(r);
        }
        js::set(&s, "journal", &arr);
        redraw();
    });
}

fn poll_run(_this: JsValue, _args: js_sys::Array) -> JsValue {
    refresh_run();
    JsValue::UNDEFINED
}

fn close_run(_this: JsValue, _args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    js::set_bool(&s, "runOpen", false);
    js::set_str(&mjs::store_ref("home"), "primary", "");
    mjs::router_set("/");
    redraw();
    JsValue::UNDEFINED
}

fn enc_job(v: &str) -> String {
    js_sys::encode_uri_component(v).as_string().unwrap_or_default()
}

fn jobs_base() -> String {
    if mjs::has_store("scope") {
        let sc = mjs::store_ref("scope");
        let team = js::get_str(&sc, "team");
        let slug = js::get_str(&sc, "slug");
        if !team.is_empty() && !slug.is_empty() {
            return format!("/team/{}/activity/{}/jobs", enc_job(&team), enc_job(&slug));
        }
    }
    "/jobs".to_string()
}

fn job_edit_path(name: &str) -> String {
    format!("{}/{}", jobs_base(), enc_job(name))
}

fn set_job_route(path: &str) {
    let current = js::get_str(&js::get(&js::global(), "location"), "pathname");
    if current != path {
        mjs::router_set(path);
    }
}

fn leave_job_edit() {
    let path = js::get_str(&js::get(&js::global(), "location"), "pathname");
    let parts: Vec<&str> = path.trim_matches('/').split('/').collect();
    let tail: &[&str] = if parts.len() >= 4 && parts[0] == "team" && parts[2] == "activity" {
        &parts[4..]
    } else {
        &parts[..]
    };
    if tail.len() > 1 && tail[0] == "jobs" {
        let base = jobs_base();
        set_job_route(&base);
    }
}

fn error_message(v: &JsValue) -> String {
    let err = js::get(v, "error");
    let mut msg = if err.is_object() {
        js::get_str(&err, "message")
    } else {
        err.as_string().unwrap_or_default()
    };
    if msg.is_empty() {
        msg = js::get_str(v, "error");
    }
    if err.is_object() {
        let errors = js::get(&js::get(&err, "detail"), "errors");
        if let Ok(rows) = js_sys::Array::try_from(errors) {
            for row in rows.iter() {
                let path = js::get_str(&row, "path");
                let message = js::get_str(&row, "message");
                if !message.is_empty() {
                    msg.push_str(&format!("\n{path}: {message}"));
                }
            }
        }
    }
    if msg.is_empty() { "request failed".to_string() } else { msg }
}

fn fetch_jobfile(name: &str) {
    let s = mjs::store_ref(STORE);
    let n = name.to_string();
    let query = api::scoped_query(&format!("name={}", enc_job(&n)));
    api::jobs_get("jobfile", &query, move |v| {
        let s = mjs::store_ref(STORE);
        if js::get_str(&s, "jobName") != n || !js::get_bool(&s, "jobOpen") {
            return;
        }
        if js::get(&v, "ok").as_bool() == Some(false) || js::get(&v, "error").is_string() {
            js::set_str(&s, "jobError", &error_message(&v));
            redraw();
            return;
        }
        js::set_str(&s, "jobError", "");
        js::set_str(&s, "jobPath", &js::get_str(&v, "path"));
        js::set_str(&s, "jobText", &js::get_str(&v, "text"));
        js::set_bool(&s, "jobDirty", false);
        redraw();
    });
    let _ = s;
}

fn open_job(_this: JsValue, args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    let name = js::arg_str(&args, 0);
    if name.is_empty() {
        return JsValue::UNDEFINED;
    }
    js::set_str(&s, "jobName", &name);
    js::set_bool(&s, "jobOpen", true);
    js::set_bool(&s, "jobFormOpen", false);
    js::set_str(&s, "jobError", "");
    js::set_str(&s, "jobPath", "");
    js::set_str(&s, "jobText", "");
    js::set_bool(&s, "jobDirty", false);
    let path = job_edit_path(&name);
    set_job_route(&path);
    fetch_jobfile(&name);
    redraw();
    JsValue::UNDEFINED
}

fn toggle_job_panel(_this: JsValue, args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    let name = js::arg_str(&args, 0);
    if name.is_empty() {
        return JsValue::UNDEFINED;
    }
    if js::get_bool(&s, "jobOpen") && !js::get_bool(&s, "jobFormOpen") && js::get_str(&s, "jobName") == name {
        js::set_bool(&s, "jobOpen", false);
        js::set_str(&s, "jobName", "");
        js::set_str(&s, "jobText", "");
        js::set_str(&s, "jobPath", "");
        js::set_str(&s, "jobError", "");
        leave_job_edit();
        redraw();
        return JsValue::UNDEFINED;
    }
    open_job(_this, args)
}

fn open_job_form(_this: JsValue, _args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    js::set_bool(&s, "jobFormOpen", true);
    js::set_bool(&s, "jobOpen", false);
    js::set_str(&s, "jobName", "");
    js::set_str(&s, "formError", "");
    js::set_str(&s, "formPath", "");
    let path = format!("{}/new", jobs_base());
    set_job_route(&path);
    redraw();
    JsValue::UNDEFINED
}

fn set_job_text(_this: JsValue, args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    js::set_str(&s, "jobText", &js::arg_str(&args, 0));
    js::set_bool(&s, "jobDirty", true);
    JsValue::UNDEFINED
}

fn save_job(_this: JsValue, _args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    let text = js::get_str(&s, "jobText");
    let old = js::get_str(&s, "jobName");
    if text.trim().is_empty() {
        js::set_str(&s, "jobError", "the Jobfile is empty");
        redraw();
        return JsValue::UNDEFINED;
    }
    let payload = js::obj();
    js::set_str(&payload, "text", &text);
    js::set_bool(&s, "jobSaving", true);
    js::set_str(&s, "jobError", "");
    redraw();
    api::jobs_post("job-register", &payload.into(), move |v| {
        let s = mjs::store_ref(STORE);
        js::set_bool(&s, "jobSaving", false);
        if js::get(&v, "ok").as_bool() == Some(false) || js::get(&v, "error").is_string() {
            js::set_str(&s, "jobError", &error_message(&v));
            redraw();
            return;
        }
        let saved = js::get(&js::get(&v, "job"), "name").as_string().filter(|s| !s.is_empty()).unwrap_or_else(|| old.clone());
        js::set_str(&s, "jobName", &saved);
        js::set_bool(&s, "jobOpen", true);
        js::set_bool(&s, "jobFormOpen", false);
        js::set_bool(&s, "jobDirty", false);
        js::set_str(&s, "jobError", "");
        let path = job_edit_path(&saved);
        set_job_route(&path);
        fetch_jobfile(&saved);
        load_jobs(JsValue::UNDEFINED, js_sys::Array::new());
        crate::components::form_toolbar::saved_flash("jobs");
        redraw();
    });
    JsValue::UNDEFINED
}

fn form_input(_this: JsValue, args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    let field = js::arg_str(&args, 0);
    let value = js::arg_str(&args, 1);
    js::set_str(&s, &field, &value);
    JsValue::UNDEFINED
}

fn register_job(_this: JsValue, _args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    let path = js::get_str(&s, "formPath");
    if path.trim().is_empty() {
        js::set_str(&s, "formError", "a job needs the path to its Jobfile on disk");
        redraw();
        return JsValue::UNDEFINED;
    }
    let payload = js::obj();
    js::set_str(&payload, "path", &path);
    api::jobs_post("job-register", &payload.into(), move |v| {
        let s = mjs::store_ref(STORE);
        if js::get(&v, "ok").as_bool() == Some(false) {
            js::set_str(&s, "formError", &error_message(&v));
            redraw();
            return;
        }
        js::set_bool(&s, "jobFormOpen", false);
        js::set_str(&s, "formPath", "");
        if let Some(name) = js::get(&js::get(&v, "job"), "name").as_string().filter(|s| !s.is_empty()) {
            js::set_str(&s, "jobName", &name);
            js::set_bool(&s, "jobOpen", true);
            let path = job_edit_path(&name);
            set_job_route(&path);
            fetch_jobfile(&name);
        }
        load_jobs(JsValue::UNDEFINED, js_sys::Array::new());
    });
    redraw();
    JsValue::UNDEFINED
}

fn delete_job(_this: JsValue, args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    let name = js::arg_str(&args, 0);
    if js::get_str(&s, "deleteArmed") != name {
        js::set_str(&s, "deleteArmed", &name);
        notice(&s, "press delete again to unregister this job");
        redraw();
        return JsValue::UNDEFINED;
    }
    js::set_str(&s, "deleteArmed", "");
    let payload = js::obj();
    js::set_str(&payload, "name", &name);
    api::jobs_post("job-delete", &payload.into(), move |v| {
        let s = mjs::store_ref(STORE);
        if js::get(&v, "ok").as_bool() == Some(false) {
            notice(&s, &js::get_str(&v, "error"));
        }
        js::set_bool(&s, "jobOpen", false);
        js::set_bool(&s, "jobFormOpen", false);
        js::set_str(&s, "jobName", "");
        leave_job_edit();
        load_jobs(JsValue::UNDEFINED, js_sys::Array::new());
    });
    redraw();
    JsValue::UNDEFINED
}

fn toggle_job(_this: JsValue, args: js_sys::Array) -> JsValue {
    let name = js::arg_str(&args, 0);
    let enabled = js::arg_str(&args, 1) == "1";
    let payload = js::obj();
    js::set_str(&payload, "name", &name);
    js::set_bool(&payload, "enabled", !enabled);
    api::jobs_post("job-enable", &payload.into(), move |_| {
        load_jobs(JsValue::UNDEFINED, js_sys::Array::new());
    });
    JsValue::UNDEFINED
}

fn trigger_job(_this: JsValue, args: js_sys::Array) -> JsValue {
    let name = js::arg_str(&args, 0);
    let payload = js::obj();
    js::set_str(&payload, "name", &name);
    api::jobs_post("run-enqueue", &payload.into(), move |v| {
        let s = mjs::store_ref(STORE);
        if js::get(&v, "ok").as_bool() == Some(false) {
            notice(&s, &js::get_str(&v, "error"));
        } else {
            notice(&s, "run enqueued");
        }
        load_runs(JsValue::UNDEFINED, js_sys::Array::new());
    });
    JsValue::UNDEFINED
}

fn trigger_pr_check(_this: JsValue, args: js_sys::Array) -> JsValue {
    let name = js::arg_str(&args, 0);
    let repo = js::arg_str(&args, 1);
    let branch = js::arg_str(&args, 2);
    let pr_id = js::arg_str(&args, 3);
    let payload = js::obj();
    js::set_str(&payload, "name", &name);
    js::set_str(&payload, "repo", &repo);
    js::set_str(&payload, "branch", &branch);
    if let Ok(id) = pr_id.parse::<f64>() {
        js::set_num(&payload, "prId", id);
    }
    api::jobs_post("run-enqueue", &payload.into(), move |_| {
        load_runs(JsValue::UNDEFINED, js_sys::Array::new());
    });
    JsValue::UNDEFINED
}

fn answer_run(_this: JsValue, _args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    let id = js::get_str(&s, "runId");
    let answer = js::get_str(&s, "answerDraft");
    if answer.trim().is_empty() {
        notice(&s, "type an answer first");
        redraw();
        return JsValue::UNDEFINED;
    }
    let payload = js::obj();
    js::set_str(&payload, "runId", &id);
    js::set_str(&payload, "answer", &answer);
    api::jobs_post("run-answer", &payload.into(), move |_| {
        let s = mjs::store_ref(STORE);
        js::set_str(&s, "answerDraft", "");
        refresh_run();
    });
    JsValue::UNDEFINED
}

fn stop_run(_this: JsValue, args: js_sys::Array) -> JsValue {
    let id = js::arg_str(&args, 0);
    let payload = js::obj();
    js::set_str(&payload, "runId", &id);
    js::set_bool(&payload, "force", false);
    api::jobs_post("run-stop", &payload.into(), move |_| {
        refresh_run();
        load_runs(JsValue::UNDEFINED, js_sys::Array::new());
    });
    JsValue::UNDEFINED
}

fn job_of(_this: JsValue, args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    let name = js::arg_str(&args, 0);
    for job in js_sys::Array::from(&js::get(&s, "jobs")).iter() {
        if js::get_str(&job, "name") == name {
            return job;
        }
    }
    js::obj().into()
}

fn run_label(_this: JsValue, args: js_sys::Array) -> JsValue {
    let run = js::arg(&args, 0);
    let label = js::get_str(&run, "label");
    if !label.is_empty() {
        return JsValue::from_str(&label);
    }
    JsValue::from_str(&format!(
        "{}#{}",
        js::get_str(&run, "jobName"),
        js::get_str(&run, "number")
    ))
}

fn run_active(_this: JsValue, args: js_sys::Array) -> JsValue {
    let run = js::arg(&args, 0);
    let state = js::get_str(&run, "state");
    JsValue::from_bool(matches!(
        state.as_str(),
        "queued" | "running" | "blocked" | "posting" | "stopping"
    ))
}

fn stages_of_run(_this: JsValue, _args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    js::get(&js::get(&s, "run"), "stages")
}

fn journal_of_run(_this: JsValue, _args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    js::get(&s, "journal")
}

fn pending_session(_this: JsValue, _args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    let run = js::get(&s, "run");
    let mut sid = js::get_str(&run, "sessionId");
    if sid.is_empty() {
        let stages = js_sys::Array::from(&js::get(&run, "stages"));
        let mut fallback = String::new();
        for stage in stages.iter() {
            let cand = js::get_str(&stage, "sessionId");
            if cand.is_empty() {
                continue;
            }
            if js::get_str(&stage, "state") == "blocked" {
                sid = cand;
                break;
            }
            if fallback.is_empty() {
                fallback = cand;
            }
        }
        if sid.is_empty() {
            sid = fallback;
        }
    }
    JsValue::from_str(&sid)
}

fn pending_question(_this: JsValue, _args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    js::get(&js::get(&s, "run"), "pendingQuestion")
}

pub fn apply_topic(v: JsValue) {
    let s = mjs::store_ref(STORE);
    let jobs = js::get(&v, "jobs");
    if !js_sys::Array::is_array(&jobs) {
        return;
    }
    let scope = mjs::store_ref("scope");
    let (team, activity) = (js::get_str(&scope, "team"), js::get_str(&scope, "slug"));
    if team.is_empty() || activity.is_empty() {
        js::set(&s, "jobs", &jobs);
        js::set(&s, "runs", &js::get(&v, "runs"));
        return;
    }
    let keep = js_sys::Array::new();
    let ids = js_sys::Array::new();
    for j in js_sys::Array::from(&jobs).iter() {
        if js::get_str(&j, "team") == team && js::get_str(&j, "activity") == activity {
            ids.push(&js::get(&j, "id"));
            keep.push(&j);
        }
    }
    let runs = js_sys::Array::new();
    for r in js_sys::Array::from(&js::get(&v, "runs")).iter() {
        let jid = js::get(&r, "jobId");
        if ids.iter().any(|id| id.as_f64() == jid.as_f64()) {
            runs.push(&r);
        }
    }
    js::set(&s, "jobs", &keep.into());
    js::set(&s, "runs", &runs.into());
}

fn poll_tick(_this: JsValue, _args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    if js::get_bool(&s, "runOpen") {
        refresh_run();
    }
    JsValue::UNDEFINED
}

pub fn register() {
    let mut d = Def::new().named("store jobs");
    d.val("jobs", &js_sys::Array::new().into())
        .val("runs", &js_sys::Array::new().into())
        .val("run", &js::obj().into())
        .val("journal", &js_sys::Array::new().into())
        .str("runId", "")
        .str("jobName", "")
        .str("formPath", "")
        .str("formError", "")
        .str("jobPath", "")
        .str("jobText", "")
        .str("jobError", "")
        .bool("jobDirty", false)
        .bool("jobSaving", false)
        .str("answerDraft", "")
        .str("deleteArmed", "")
        .str("notice", "")
        .bool("runOpen", false)
        .bool("jobOpen", false)
        .bool("jobFormOpen", false)
        .method("loadJobs", load_jobs)
        .method("loadRuns", load_runs)
        .method("runsForJob", runs_for_job)
        .method("jobsForBasedir", jobs_for_basedir)
        .method("basedirs", basedirs)
        .method("runsForBasedir", runs_for_basedir)
        .method("openRun", open_run)
        .method("toggleRun", toggle_run)
        .method("pollRun", poll_run)
        .method("closeRun", close_run)
        .method("openJob", open_job)
        .method("toggleJobPanel", toggle_job_panel)
        .method("openJobForm", open_job_form)
        .method("setJobText", set_job_text)
        .method("saveJob", save_job)
        .method("formInput", form_input)
        .method("registerJob", register_job)
        .method("deleteJob", delete_job)
        .method("toggleJob", toggle_job)
        .method("triggerJob", trigger_job)
        .method("triggerPrCheck", trigger_pr_check)
        .method("answerRun", answer_run)
        .method("stopRun", stop_run)
        .method("jobOf", job_of)
        .method("runLabel", run_label)
        .method("runActive", run_active)
        .method("stagesOfRun", stages_of_run)
        .method("journalOfRun", journal_of_run)
        .method("pendingQuestion", pending_question)
        .method("pendingSession", pending_session)
        .method("pollTick", poll_tick);
    let store = mjs::store(STORE, &d.finish());
    let tick = wasm_bindgen::closure::Closure::wrap(Box::new(move || {
        poll_tick(JsValue::UNDEFINED, js_sys::Array::new());
    }) as Box<dyn FnMut()>)
    .into_js_value();
    js::set(&store, "__pollTick", &tick);
    js::call(&js::global(), "setInterval", &[tick, JsValue::from_f64(2000.0)]);
}
