use wasm_bindgen::JsValue;

use rustex1_kit::mjs::Def;
use rustex1_kit::{js, mjs};

use crate::components::journal_tail;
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
    let changed = js::get_str(&s, "runId") != id;
    js::set_str(&s, "runId", &id);
    if changed {
        js::set_str(&s, "stageFilter", "");
        journal_tail::reset();
    }
    js::set_bool(&s, "runOpen", true);
    js::set(&s, "run", &js::obj());
    js::set(&s, "journal", &js_sys::Array::new().into());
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

fn iso_ms(s: &str) -> Option<f64> {
    if s.is_empty() {
        return None;
    }
    let ms = js_sys::Date::parse(s);
    if ms.is_nan() { None } else { Some(ms) }
}

fn fmt_duration_short(ms: f64) -> String {
    let s = (ms.max(0.0)) / 1000.0;
    if s < 10.0 {
        return format!("{s:.1}s");
    }
    let total = s.round() as i64;
    let h = total / 3600;
    let m = (total % 3600) / 60;
    let sec = total % 60;
    if h > 0 {
        format!("{h}h {m:02}m {sec:02}s")
    } else if m > 0 {
        format!("{m}m {sec:02}s")
    } else {
        format!("{total}s")
    }
}

/// Decimal seconds since the run started, Jenkins-console style
/// ('1.034s', then '1min 0.9s' / '1hr 1min 0.9s').
fn elapsed_label(at: &str, start: &str) -> String {
    let (Some(at), Some(start)) = (iso_ms(at), iso_ms(start)) else {
        return "—".to_string();
    };
    let secs = (at - start).max(0.0) / 1000.0;
    if secs < 60.0 {
        return format!("{secs:.3}s");
    }
    let whole = secs.floor() as i64;
    let frac = format!("{:.1}", secs - whole as f64);
    let frac = frac.trim_start_matches('0');
    let h = whole / 3600;
    let m = (whole % 3600) / 60;
    let s = whole % 60;
    let mut parts: Vec<String> = Vec::new();
    if h > 0 {
        parts.push(format!("{h}hr"));
    }
    if h > 0 || m > 0 {
        parts.push(format!("{m}min"));
    }
    parts.push(format!("{s}{frac}s"));
    parts.join(" ")
}

fn glyph_for(state: &str) -> &'static str {
    match state {
        "success" => "check",
        "failure" => "x",
        "aborted" => "prohibit",
        "skipped" => "caret-double-right",
        "running" => "play",
        "provisioning" => "plug",
        "blocked" => "pause",
        "posting" => "paper-plane-tilt",
        "stopping" => "stop",
        _ => "",
    }
}

/// Shallow copy of a plain JS object. Templates run during redraw and read
/// reactive store state, so enrichment must NEVER write back into store-owned
/// objects — doing that re-notifies m-js on every render and hard-locks the
/// tab in a redraw loop. Copies are plain (non-reactive) objects.
fn copy_object(src: &JsValue) -> js_sys::Object {
    let out = js::obj();
    if src.is_object() {
        let obj = js_sys::Object::from(src.clone());
        for k in js_sys::Object::keys(&obj).iter() {
            if let Some(k) = k.as_string() {
                js::set(&out, &k, &js::get(src, &k));
            }
        }
    }
    out
}

/// Copy of a stage record with the display-only fields the run view templates
/// read (glyph, node classes, duration text, artifact labels).
fn enrich_stage(st: &JsValue) -> JsValue {
    let out = copy_object(st);
    let state = js::get_str(st, "state");
    let started = js::get_str(st, "startedAt");
    let ended = js::get_str(st, "endedAt");
    let live = ended.is_empty()
        && !started.is_empty()
        && matches!(state.as_str(), "provisioning" | "running" | "blocked" | "posting" | "stopping");
    let live = live || matches!(state.as_str(), "provisioning");
    let mut node_cls = format!("st-{state}");
    if live {
        node_cls.push_str(" live");
    }
    if state == "blocked" {
        node_cls.push_str(" hold");
    }
    js::set_str(&out, "glyph", glyph_for(&state));
    js::set_bool(&out, "live", live);
    js::set_str(&out, "nodeCls", &node_cls);
    js::set_str(&out, "stateCls", &format!("st-{state}"));
    js::set_str(&out, "dotCls", &format!("d-{state}"));
    js::set_str(&out, "durCls", if live { "live" } else { "" });
    let dur = if matches!(state.as_str(), "pending" | "queued" | "skipped") {
        String::new()
    } else if let Some(start) = iso_ms(&started) {
        if let Some(end) = iso_ms(&ended) {
            fmt_duration_short(end - start)
        } else {
            format!("+{}", fmt_duration_short(js_sys::Date::now() - start))
        }
    } else {
        String::new()
    };
    js::set_str(&out, "durText", &dur);
    js::set_num(&out, "startedMs", iso_ms(&started).unwrap_or(0.0));
    let artifacts = js::get(st, "artifacts");
    let arr = js_sys::Array::new();
    if js_sys::Array::is_array(&artifacts) {
        for a in js_sys::Array::from(&artifacts).iter() {
            let na = copy_object(&a);
            let label = format!("{}#{}", js::get_str(&a, "repo"), js::get_num(&a, "number") as i64);
            js::set_str(&na, "label", &label);
            arr.push(&na);
        }
    }
    js::set(&out, "artifacts", &arr);
    out.into()
}

/// Enriched copies of a stage array (template loop source; never mutates the
/// reactive records from the store).
pub fn stage_rows(stages: &JsValue) -> JsValue {
    let out = js_sys::Array::new();
    if js_sys::Array::is_array(stages) {
        for st in js_sys::Array::from(stages).iter() {
            out.push(&enrich_stage(&st));
        }
    }
    out.into()
}

fn stage_rows_method(_this: JsValue, args: js_sys::Array) -> JsValue {
    let stages = js::arg(&args, 0);
    stage_rows(&stages)
}

fn log_line(lines: &js_sys::Array, text: &str, cls: &str) {
    log_line_at(lines, text, cls, 0);
}

fn log_line_at(lines: &js_sys::Array, text: &str, cls: &str, indent: usize) {
    let l = js::obj();
    js::set_str(&l, "text", text);
    js::set_str(&l, "cls", cls);
    if indent > 0 {
        js::set_num(&l, "indent", indent as f64);
    }
    lines.push(&l);
}

fn log_block(lines: &js_sys::Array, text: &str, cls: &str) {
    for line in text.trim_end().lines() {
        log_line(lines, line, cls);
    }
}

/// Add what the console shows for one entry: its coloured lines, when it was
/// emitted (`at`) and when the next thing happened (`next`: the following entry,
/// or the end of the run; absent while the run is still going).
fn enrich_journal(e: &JsValue, started: &str, next: &str) -> JsValue {
    let out = copy_object(e);
    let kind = js::get_str(e, "kind");
    let level = js::get_str(e, "level");
    let level = if level.is_empty() { "info".to_string() } else { level };
    let message = js::get_str(e, "message");
    let created = js::get_str(e, "createdAt");
    let data = js::get(e, "data");
    let phase = js::get_str(&data, "phase");
    let role = js::get_str(&data, "role");
    let label = match kind.as_str() {
        "llm" => match role.as_str() {
            "system" => "system prompt",
            "user" => "user prompt",
            "reasoning" => "thinking",
            _ => "assistant",
        },
        "tool" if phase == "start" => "tool_call",
        "tool" if phase == "end" => "tool_response",
        other => other,
    };

    let plain_cls = match level.as_str() {
        _ if kind == "error" => "t-err",
        "error" => "t-err",
        "warn" => "t-warn",
        "debug" => "t-dim",
        _ => "t-info",
    };
    let code = js::get(&data, if kind == "tool" { "exit_code" } else { "code" }).as_f64();
    let lines = js_sys::Array::new();
    if kind == "llm" {
        let text = js::get_str(&data, "text");
        let cls = match role.as_str() {
            "system" => "t-dim",
            "user" => "t-info",
            "reasoning" => "t-think",
            _ => "t-out",
        };
        log_block(&lines, if text.is_empty() { &message } else { &text }, cls);
    } else if kind == "tool" {
        let mut cmd = js::get_str(&js::get(&data, "args"), "command");
        if cmd.is_empty() {
            cmd = if message.is_empty() { js::get_str(&data, "name") } else { message.clone() };
        }
        log_block(&lines, &format!("$ {cmd}"), "t-cmd");
        log_block(&lines, &js::get_str(&data, "output_tail"), "t-out");
        if js::get(&data, "truncated").as_bool() == Some(true) {
            log_line(&lines, "output truncated — full copy on the host", "t-warn");
        }
    } else if message.starts_with("$ ") {
        // shell step: "$ <command>\n<output>"
        let cmd_lines = js::get(&data, "cmdLines").as_f64().unwrap_or(1.0) as usize;
        for (i, line) in message.trim_end().lines().enumerate() {
            log_line(&lines, line, if i < cmd_lines { "t-cmd" } else { "t-out" });
        }
    } else if kind == "qa" {
        let q = js::get_str(&data, "question");
        let a = js::get_str(&data, "answer");
        let responder = js::get_str(&data, "responder");
        if !a.is_empty() {
            // The answer entry repeats the gate question in its data; the
            // question already has its own row above, so only log the answer.
            let by = if responder.is_empty() { String::new() } else { format!("  — {responder}") };
            for line in format!("{a}{by}").trim_end().lines() {
                log_line_at(&lines, line, "t-out", 1);
            }
        } else if !q.is_empty() {
            log_block(&lines, &q, "t-info");
        } else {
            log_block(&lines, &message, plain_cls);
        }
    } else {
        log_block(&lines, &message, plain_cls);
    }
    if let Some(code) = code.filter(|c| *c != 0.0) {
        log_line(&lines, &format!("ERROR: exit code {}", code as i64), "t-err");
    }
    js::set(&out, "lines", &lines);

    for (key, value) in [("at", iso_ms(&created)), ("next", iso_ms(next))] {
        js::set(&out, key, &value.map(JsValue::from_f64).unwrap_or(JsValue::UNDEFINED));
    }

    let mut title = vec![format!("{created} (+{} into the run)", elapsed_label(&created, started))];
    let stage = js::get_str(e, "stage");
    if !stage.is_empty() {
        title.push(format!("stage: {stage}"));
    }
    title.push(format!("{label} · level: {level}"));
    for (key, name) in [("output_path", "full output"), ("guest_full_output_path", "guest copy"), ("transcript_path", "transcript")] {
        let path = js::get_str(&data, key);
        if !path.is_empty() {
            title.push(format!("{name}: {path}"));
        }
    }
    js::set_str(&out, "title", &title.join(" · "));
    out.into()
}

fn enrich_all(entries: &JsValue, started: &str, ended: &str) -> js_sys::Array {
    let out = js_sys::Array::new();
    if js_sys::Array::is_array(entries) {
        let list: Vec<JsValue> = js_sys::Array::from(entries).iter().collect();
        for (i, e) in list.iter().enumerate() {
            let next = list.get(i + 1).map(|n| js::get_str(n, "createdAt")).unwrap_or_else(|| ended.to_string());
            out.push(&enrich_journal(e, started, &next));
        }
    }
    out
}

fn journal_rows_method(_this: JsValue, args: js_sys::Array) -> JsValue {
    let entries = js::arg(&args, 0);
    let started = js::arg_str(&args, 1);
    // the storybook sample counts as a finished run
    let ended = js_sys::Array::from(&entries)
        .iter()
        .last()
        .map(|e| js::get_str(&e, "createdAt"))
        .unwrap_or_default();
    enrich_all(&entries, &started, &ended).into()
}

fn fetch_sandbox_states(run: &JsValue) {
    let stages = js::get(run, "stages");
    if !js_sys::Array::is_array(&stages) {
        return;
    }
    let mut ids: Vec<String> = Vec::new();
    for st in js_sys::Array::from(&stages).iter() {
        let sid = js::get_str(&st, "sandboxId");
        if !sid.is_empty() && !ids.contains(&sid) {
            ids.push(sid);
        }
    }
    for sid in ids {
        let key = sid.clone();
        let enc = js_sys::encode_uri_component(&sid).as_string().unwrap_or_default();
        rustex1_kit::api::get(&format!("/api/sandbox-status?id={enc}"), None, move |v| {
            let s = mjs::store_ref(STORE);
            let state = js::get_str(&v, "state");
            if state.is_empty() {
                return;
            }
            let old = js::get(&s, "sandboxStates");
            if js::get_str(&old, &key) == state {
                return;
            }
            let next = copy_object(&old);
            js::set_str(&next, &key, &state);
            js::set(&s, "sandboxStates", &next.into());
            redraw();
        });
    }
}

fn sandbox_state(_this: JsValue, args: js_sys::Array) -> JsValue {
    let id = js::arg_str(&args, 0);
    let s = mjs::store_ref(STORE);
    let st = js::get_str(&js::get(&s, "sandboxStates"), &id);
    JsValue::from_str(if st.is_empty() { "unknown" } else { &st })
}

fn sandbox_tone(_this: JsValue, args: js_sys::Array) -> JsValue {
    let id = js::arg_str(&args, 0);
    let s = mjs::store_ref(STORE);
    let st = js::get_str(&js::get(&s, "sandboxStates"), &id);
    let tone = match st.as_str() {
        "ready" | "running" => "ready",
        "creating" | "cloning" | "starting" | "provisioning" | "restarting" | "pending" => "busy",
        "error" | "failed" | "exited" | "dead" => "error",
        "stopped" => "stopped",
        "deleted" => "deleted",
        _ => "unknown",
    };
    JsValue::from_str(tone)
}

fn refresh_run() {
    let s = mjs::store_ref(STORE);
    let id = js::get_str(&s, "runId");
    if id.is_empty() {
        return;
    }
    api::jobs_get("run", &api::scoped_query(&format!("id={id}&journal=200")), move |v| {
        let s = mjs::store_ref(STORE);
        if js::get_str(&s, "runId") != id {
            return;
        }
        let run = js::get(&v, "run");
        let started = js::get_str(&run, "startedAt");
        let ended = js::get_str(&run, "endedAt");
        let journal = enrich_all(&js::get(&v, "journalTail"), &started, &ended).into();
        if crate::components::live::same_json(&js::get(&s, "run"), &run)
            && crate::components::live::same_json(&js::get(&s, "journal"), &journal) { return; }
        journal_tail::before_refresh(js_sys::Array::from(&js::get(&s, "journal")).length() == 0);
        js::set(&s, "run", &run);
        js::set(&s, "journal", &journal);
        fetch_sandbox_states(&run);
        redraw();
        rustex1_kit::lifecycle::after(30.0, crate::components::ui_duration::fill_empty);
        journal_tail::after_refresh();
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
        if js_sys::Array::is_array(&errors) {
            let rows = js_sys::Array::from(&errors);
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

/// From the run detail view: jump to the sandbox edit form for this container.
fn open_sandbox_from_run(_this: JsValue, args: js_sys::Array) -> JsValue {
    let id = js::arg_str(&args, 0);
    if id.is_empty() {
        return JsValue::UNDEFINED;
    }
    let s = mjs::store_ref(STORE);
    js::set_bool(&s, "runOpen", false);
    js::set_str(&s, "runId", "");
    js::set_str(&s, "stageFilter", "");
    js::set_str(&mjs::store_ref("home"), "primary", "sandboxes");
    let scope = mjs::store_ref("scope");
    js::set_str(&scope, "section", "sandboxes");
    let team = js::get_str(&scope, "team");
    let activity = js::get_str(&scope, "slug");
    let target = format!(
        "/team/{}/activity/{}/sandboxes/{}",
        enc_job(&team),
        enc_job(&activity),
        enc_job(&id)
    );
    mjs::router_set(&target);
    let live = mjs::store_ref("live");
    js::call(&live, "editTarget", &[JsValue::from_str("sandbox"), JsValue::from_str(&id)]);
    js::call(&live, "loadTargets", &[]);
    redraw();
    JsValue::UNDEFINED
}

/// From the run detail view: jump to the Jobs page and open that job's YAML
/// editor (closing the run view).
fn open_job_from_run(_this: JsValue, args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    js::set_bool(&s, "runOpen", false);
    js::set_str(&s, "runId", "");
    js::set_str(&s, "stageFilter", "");
    js::set_str(&mjs::store_ref("home"), "primary", "jobs");
    js::set_str(&mjs::store_ref("scope"), "section", "jobs");
    open_job(_this, args)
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
            load_runs(JsValue::UNDEFINED, js_sys::Array::new());
            return;
        }
        notice(&s, "run enqueued");
        load_runs(JsValue::UNDEFINED, js_sys::Array::new());
        let rid = js::get(&v, "runId");
        let id = rid
            .as_f64()
            .map(|n| (n as i64).to_string())
            .or_else(|| rid.as_string())
            .unwrap_or_default();
        if !id.is_empty() {
            let args = js_sys::Array::new();
            args.push(&JsValue::from_str(&id));
            open_run(JsValue::UNDEFINED, args);
        }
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
    if answer.trim().is_empty() || js::get_bool(&s, "answerBusy") {
        return JsValue::UNDEFINED;
    }
    js::set_bool(&s, "answerBusy", true);
    redraw();
    let payload = js::obj();
    js::set_str(&payload, "runId", &id);
    js::set_str(&payload, "answer", &answer);
    api::jobs_post("run-answer", &payload.into(), move |_| {
        let s = mjs::store_ref(STORE);
        js::set_bool(&s, "answerBusy", false);
        js::set_str(&s, "answerDraft", "");
        refresh_run();
    });
    JsValue::UNDEFINED
}

/// The pending gate question without the trailing "Expect: …" hint (the
/// expected answers are rendered as options instead).
fn pending_prompt(_this: JsValue, _args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    let q = js::get_str(&js::get(&js::get(&s, "run"), "pendingQuestion"), "question");
    let text = match q.find(" Expect:") {
        Some(i) => q[..i].to_string(),
        None => q,
    };
    JsValue::from_str(&text)
}

/// Expected answers parsed from the pending question's "Expect: a or b" tail.
fn pending_options(_this: JsValue, _args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    let q = js::get_str(&js::get(&js::get(&s, "run"), "pendingQuestion"), "question");
    let out = js_sys::Array::new();
    if let Some(pos) = q.find("Expect:") {
        let tail = q[pos + 7..].trim().trim_end_matches('.');
        for part in tail.split(" or ") {
            let label = part.trim();
            if !label.is_empty() {
                out.push(&JsValue::from_str(label));
            }
        }
    }
    out.into()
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
    let stages = js::get(&js::get(&s, "run"), "stages");
    stage_rows(&stages)
}

fn journal_of_run(_this: JsValue, _args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    let list = js_sys::Array::from(&js::get(&s, "journal"));
    let filter = js::get_str(&s, "stageFilter");
    if filter.is_empty() {
        return list.into();
    }
    let out = js_sys::Array::new();
    for e in list.iter() {
        if js::get_str(&e, "stage") == filter {
            out.push(&e);
        }
    }
    out.into()
}

fn pipeline_blocks_of(_this: JsValue, args: js_sys::Array) -> JsValue {
    let stages_val = js::arg(&args, 0);
    let stages = stage_rows(&stages_val);
    let arr: Vec<JsValue> = if js_sys::Array::is_array(&stages) {
        js_sys::Array::from(&stages).iter().collect()
    } else {
        Vec::new()
    };
    let out = js_sys_blocks(&arr);
    out.into()
}

fn js_sys_blocks(arr: &[JsValue]) -> js_sys::Array {
    let out = js_sys::Array::new();
    if arr.is_empty() {
        return out;
    }
    let name = |s: &JsValue| js::get_str(s, "name");
    let group = |s: &JsValue| js::get_str(s, "group");
    let state = |s: &JsValue| js::get_str(s, "state");
    let reached = |s: &JsValue| !matches!(state(s).as_str(), "pending" | "queued" | "skipped");
    let done = |s: &JsValue| matches!(state(s).as_str(), "success" | "failure" | "aborted");
    let spine: Vec<String> = arr.iter().filter(|s| group(s).is_empty()).map(name).collect();
    let mut by_group: Vec<(String, Vec<JsValue>)> = Vec::new();
    for s in arr {
        let g = group(s);
        if g.is_empty() {
            continue;
        }
        if let Some(e) = by_group.iter_mut().find(|(k, _)| *k == g) {
            e.1.push(s.clone());
        } else {
            by_group.push((g, vec![s.clone()]));
        }
    }
    enum Seq {
        Stage { rec: JsValue, n: usize },
        Par { fork: String, recs: Vec<JsValue> },
    }
    let mut seq: Vec<Seq> = Vec::new();
    let mut placed: Vec<String> = Vec::new();
    for s in arr {
        let g = group(s);
        if g.is_empty() {
            let nm = name(s);
            let n = by_group.iter().find(|(k, _)| *k == nm).map(|(_, v)| v.len()).unwrap_or(0);
            seq.push(Seq::Stage { rec: s.clone(), n });
            if n > 0 {
                placed.push(nm.clone());
                if let Some((_, recs)) = by_group.iter().find(|(k, _)| *k == nm) {
                    seq.push(Seq::Par { fork: nm, recs: recs.clone() });
                }
            }
        } else if !spine.contains(&g) && !placed.contains(&g) {
            placed.push(g.clone());
            let recs = by_group.iter().find(|(k, _)| *k == g).map(|(_, v)| v.clone()).unwrap_or_default();
            seq.push(Seq::Par { fork: g, recs });
        }
    }
    let first = match &seq[0] {
        Seq::Stage { rec, .. } => rec.clone(),
        Seq::Par { recs, .. } => recs.first().cloned().unwrap_or_else(|| JsValue::from(js::obj())),
    };
    let cap_start = js::obj();
    js::set_str(&cap_start, "kind", "cap");
    js::set_str(&cap_start, "key", "cap:start");
    js::set_bool(&cap_start, "end", false);
    js::set_bool(&cap_start, "on", reached(&first));
    out.push(&cap_start);
    for (i, b) in seq.iter().enumerate() {
        let next = seq.get(i + 1);
        match b {
            Seq::Stage { rec, n } => {
                let next_on = match next {
                    Some(Seq::Par { recs, .. }) => recs.iter().any(reached),
                    Some(Seq::Stage { rec, .. }) => reached(rec),
                    None => done(rec),
                };
                let o = js::obj();
                js::set_str(&o, "kind", "stage");
                js::set_str(&o, "key", &format!("s:{}", name(rec)));
                js::set(&o, "rec", rec);
                js::set_bool(&o, "bOn", reached(rec));
                js::set_bool(&o, "aOn", next_on);
                js::set_num(&o, "n", *n as f64);
                out.push(&o);
            }
            Seq::Par { fork, recs } => {
                let fork_rec = arr.iter().find(|s| group(s).is_empty() && name(s) == *fork);
                let joined = match fork_rec {
                    Some(r) => done(r),
                    None => recs.iter().all(done),
                };
                let o = js::obj();
                js::set_str(&o, "kind", "par");
                js::set_str(&o, "key", &format!("p:{fork}"));
                js::set_str(&o, "fork", fork);
                js::set_num(&o, "n", recs.len() as f64);
                js::set_bool(&o, "joined", joined);
                js::set_str(&o, "parCls", if joined { "joined" } else { "" });
                js::set_str(&o, "parStyle", &format!("--n:{}", recs.len()));
                let items = js_sys::Array::new();
                for (idx, rec) in recs.iter().enumerate() {
                    let item = js::obj();
                    js::set_str(&item, "key", &format!("{fork}/{}", name(rec)));
                    js::set(&item, "rec", rec);
                    js::set_num(&item, "i", idx as f64);
                    let top_on = reached(rec);
                    let bot_on = done(rec);
                    js::set_bool(&item, "topOn", top_on);
                    js::set_bool(&item, "botOn", bot_on);
                    js::set_str(
                        &item,
                        "wireCls",
                        &format!("{}{}", if top_on { "t-on " } else { "" }, if bot_on { "b-on" } else { "" }),
                    );
                    js::set_str(&item, "wireStyle", &format!("--i:{idx}"));
                    js::set_str(&item, "laneStyle", &format!("grid-column: {}", idx + 2));
                    items.push(&item);
                }
                js::set(&o, "items", &items);
                out.push(&o);
            }
        }
    }
    let end_on = match seq.last().unwrap() {
        Seq::Par { recs, .. } => recs.iter().all(done),
        Seq::Stage { rec, .. } => done(rec),
    };
    let cap_end = js::obj();
    js::set_str(&cap_end, "kind", "cap");
    js::set_str(&cap_end, "key", "cap:end");
    js::set_bool(&cap_end, "end", true);
    js::set_bool(&cap_end, "on", end_on);
    out.push(&cap_end);
    out
}

fn pick_stage(_this: JsValue, args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    let name = js::arg_str(&args, 0);
    let cur = js::get_str(&s, "stageFilter");
    if cur == name {
        js::set_str(&s, "stageFilter", "");
    } else {
        js::set_str(&s, "stageFilter", &name);
    }
    redraw();
    JsValue::UNDEFINED
}

fn pick_stage_key(_this: JsValue, args: js_sys::Array) -> JsValue {
    let ev = js::arg(&args, 0);
    let key = js::get_str(&ev, "key");
    if key != "Enter" && key != " " {
        return JsValue::UNDEFINED;
    }
    js::call(&ev, "preventDefault", &[]);
    let name = js::arg_str(&args, 1);
    let arr = js_sys::Array::new();
    arr.push(&JsValue::from_str(&name));
    pick_stage(JsValue::UNDEFINED, arr)
}

fn clear_stage_filter(_this: JsValue, _args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    js::set_str(&s, "stageFilter", "");
    redraw();
    JsValue::UNDEFINED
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
        if viewing_run(&s) {
            refresh_run();
        }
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
    // SSE jobs-topic push: keep the open run detail in sync (state/stage changes).
    if viewing_run(&s) {
        refresh_run();
    }
}

fn viewing_run(s: &JsValue) -> bool {
    js::get_bool(s, "runOpen") && crate::events::visible()
        && js::get_str(&mjs::store_ref("home"), "primary") == "run"
}

fn poll_tick(_this: JsValue, _args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    if viewing_run(&s) && js::is_missing(&js::get(&js::get(&s, "run"), "endedAt")) {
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
        .bool("answerBusy", false)
        .str("stageFilter", "")
        .val("sandboxStates", &js::obj().into())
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
        .method("openJobFromRun", open_job_from_run)
        .method("openSandboxFromRun", open_sandbox_from_run)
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
        .method("pendingPrompt", pending_prompt)
        .method("pendingOptions", pending_options)
        .method("stopRun", stop_run)
        .method("jobOf", job_of)
        .method("runLabel", run_label)
        .method("runActive", run_active)
        .method("stagesOfRun", stages_of_run)
        .method("stageRows", stage_rows_method)
        .method("pipelineBlocksOf", pipeline_blocks_of)
        .method("sandboxState", sandbox_state)
        .method("sandboxTone", sandbox_tone)
        .method("pickStage", pick_stage)
        .method("pickStageKey", pick_stage_key)
        .method("clearStageFilter", clear_stage_filter)
        .method("journalRows", journal_rows_method)
        .method("journalOfRun", journal_of_run)
        .method("pendingQuestion", pending_question)
        .method("pendingSession", pending_session)
        .method("pollTick", poll_tick);
    mjs::store(STORE, &d.finish());
    rustex1_kit::lifecycle::every(2000.0, || {
        poll_tick(JsValue::UNDEFINED, js_sys::Array::new());
    });
}
