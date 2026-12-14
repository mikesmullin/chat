use wasm_bindgen::{JsCast, JsValue};

use rustex1_kit::mjs::Def;
use rustex1_kit::{js, mjs};

pub const STORE: &str = "samples";
pub const EXPR: &str = "$store.samples";

pub fn row(kind: &str) -> String {
    format!("{EXPR}.row('{kind}')")
}

struct Row {
    id: &'static str,
    kind: &'static str,
    text: &'static str,
    handle: &'static str,
    turn: bool,
    first: bool,
    last: bool,
    open: bool,
    name: &'static str,
    from: &'static str,
    args: &'static str,
    ok: bool,
    group: &'static str,
    tid: &'static str,
    ms: f64,
    running: bool,
    finish: &'static str,
}

const BLANK: Row = Row {
    id: "",
    kind: "",
    text: "",
    handle: "",
    turn: false,
    first: false,
    last: false,
    open: false,
    name: "",
    from: "",
    args: "",
    ok: true,
    group: "",
    tid: "",
    ms: 0.0,
    running: false,
    finish: "",
};

fn rows() -> Vec<Row> {
    vec![
        Row {
            id: "u1",
            kind: "user",
            text: "Read https://example.com/config and tell me which model it points at.",
            ..BLANK
        },
        Row {
            id: "u2",
            kind: "user",
            from: "Alice",
            text: "While you are in there — what is the context window set to?",
            ..BLANK
        },
        Row {
            id: "sp1",
            kind: "system_prompt",
            handle: "fish",
            turn: true,
            first: true,
            text: "Your name is fish.\n\nYou answer about this project's own \
                   configuration from the files, not from memory.",
            ..BLANK
        },
        Row {
            id: "agent-prompt-1",
            kind: "agent_prompt",
            handle: "fish",
            turn: true,
            text: "--- Sun, Nov 15 ---\n09:12 [Bob] @fish Read the config and \
                   tell me which model it points at.",
            ..BLANK
        },
        Row {
            id: "d1",
            kind: "decision",
            handle: "fish",
            turn: true,
            text: "",
            ..BLANK
        },
        Row {
            id: "r1",
            kind: "reasoning",
            handle: "fish",
            turn: true,
            open: true,
            ms: 3200.0,
            text: "They want the default, not the session override — so the \
                   config file, not the composer. One read should settle it.",
            ..BLANK
        },
        Row {
            id: "c1",
            open: true,
            kind: "tool_call",
            handle: "fish",
            turn: true,
            name: "file_io__read_file",
            ..BLANK
        },
        Row {
            id: "t1",
            kind: "tool_result",
            handle: "fish",
            turn: true,
            open: true,
            ms: 410.0,
            name: "file_io__read_file",
            text: "default_model: muse:opus\ncontext_windows:\n  muse:\n    opus: 200000",
            ..BLANK
        },
        Row {
            id: "a1",
            kind: "assistant",
            handle: "fish",
            turn: true,
            last: true,
            finish: "stop",
            text: "It points at `muse:opus`, with a **200k** context window.\n\n\
                   Nothing in the session overrides it, so that is what the \
                   next turn will use. See https://example.com/models for details.\n\n\
                   | Setting | Value |\n|---|---|\n| Model | `muse:opus` |\n| Context | **200k** |",
            ..BLANK
        },
        Row {
            id: "rr2",
            kind: "reasoning",
            handle: "fish",
            turn: true,
            tid: "t-thought",
            ms: 2100.0,
            text: "Two things to settle before touching anything: which file owns the weapon table, and whether the secondary slot already exists.",
            ..BLANK
        },
        Row {
            id: "rr3",
            kind: "reasoning",
            handle: "fish",
            turn: true,
            tid: "t-thought",
            ms: 4700.0,
            text: "The table lives in one place, and the slot is free.\n\nA hand crossbow fits: short draw, low damage, no reload animation to author.\n\nPlan:\n1. add the weapon entry\n2. bind the fire key\n3. record a demo\n4. open a PR\n5. note the balance numbers\n6. wait for review",
            ..BLANK
        },
        Row {
            id: "gb1",
            kind: "tool_call",
            handle: "fish",
            turn: true,
            name: "bash",
            args: r#"{"command": "ls -la /work"}"#,
            open: true,
            group: "tg-open",
            ..BLANK
        },
        Row {
            id: "gb2",
            kind: "tool_result",
            handle: "fish",
            turn: true,
            ms: 25000.0,
            name: "bash",
            text: "total 12\ndrwxr-xr-x 2 root root 4096 Dec 12 05:15 work",
            ..BLANK
        },
        Row {
            id: "gb3",
            open: true,
            kind: "tool_call",
            handle: "fish",
            turn: true,
            name: "codemode",
            args: r#"{"code": "const rec = await tools.sandbox__browser_recording_start({path: '/work/demo-crossbow.mp4'});\n// aim, fire, record the result\nconst hit = await tools.sandbox__browser_evaluate({expression: 'dbg.tp(0,3)'});\nconsole.log('hit', JSON.stringify(hit));\nreturn { rec, frames: 12, ok: true };", "timeout_ms": 30000}"#,
            ..BLANK
        },
        Row {
            id: "gb4",
            kind: "tool_result",
            handle: "fish",
            turn: true,
            name: "codemode",
            ms: 52200.0,
            text: "Script completed\nWall time 52.2 seconds\nOutput:\n\n<console_output>\nhit {\"foes\":[{\"t\":\"skeleton\",\"hp\":11}]}\n</console_output>\n\n<return>\n{\"rec\":\"recording started (12s budget)\",\"frames\":12,\"ok\":true}\n</return>",
            ..BLANK
        },
        Row {
            id: "gb5",
            open: true,
            kind: "tool_call",
            handle: "fish",
            turn: true,
            name: "sandbox__browser_evaluate",
            args: r#"{"expression": "dbg.state()"}"#,
            ..BLANK
        },
        Row {
            id: "gb6",
            kind: "tool_result",
            handle: "fish",
            turn: true,
            name: "sandbox__browser_evaluate",
            text: r#"{"hp":37,"d":1.43,"fired":true}"#,
            ..BLANK
        },
        Row {
            id: "gb7",
            open: true,
            kind: "tool_call",
            handle: "fish",
            turn: true,
            name: "sandbox__browser_open",
            args: r#"{"url": "http://localhost:8130/darkmarch.html"}"#,
            ..BLANK
        },
        Row {
            id: "gb8",
            kind: "tool_result",
            handle: "fish",
            turn: true,
            name: "sandbox__browser_open",
            text: "opened http://localhost:8130/darkmarch.html",
            ..BLANK
        },
        Row {
            id: "gb9",
            open: true,
            kind: "tool_call",
            handle: "fish",
            turn: true,
            name: "chat__vcs_open_pr",
            args: r#"{"repo": "vibe-arcade", "sourceBranch": "chat/Sa67d505", "title": "hand crossbow secondary weapon"}"#,
            ..BLANK
        },
        Row {
            id: "gb10",
            kind: "tool_result",
            handle: "fish",
            turn: true,
            name: "chat__vcs_open_pr",
            text: r#"{"number":14,"state":"open"}"#,
            ..BLANK
        },
        Row {
            id: "rr1",
            kind: "reasoning",
            handle: "fish",
            turn: true,
            text: "The PR is open; now a second pass over the weapon table.",
            ..BLANK
        },
        Row {
            id: "gc1",
            kind: "tool_call",
            handle: "fish",
            turn: true,
            name: "bash",
            args: r#"{"command": "rg -n secondary /work/darkmarch.html"}"#,
            group: "tg-closed",
            ..BLANK
        },
        Row {
            id: "gc2",
            kind: "tool_result",
            handle: "fish",
            turn: true,
            name: "bash",
            text: "432: crusader:{name:'Crusader', tag:'Oathbound Blade', color:0xe4af4a}",
            ..BLANK
        },
        Row {
            id: "gc3",
            kind: "tool_call",
            handle: "fish",
            turn: true,
            name: "bash",
            args: r#"{"command": "git commit -am 'feat: hand crossbow'"}"#,
            ..BLANK
        },
        Row {
            id: "gc4",
            kind: "tool_result",
            handle: "fish",
            turn: true,
            ms: 820.0,
            name: "bash",
            ok: false,
            text: "nothing to commit, working tree clean",
            ..BLANK
        },
        Row {
            id: "lv0",
            kind: "reasoning",
            handle: "fish",
            turn: true,
            tid: "t-live",
            ms: 1800.0,
            text: "Run the test suite before opening the review.",
            ..BLANK
        },
        Row {
            id: "lv1",
            kind: "tool_call",
            handle: "fish",
            turn: true,
            tid: "t-live",
            name: "bash",
            args: r#"{"command": "cargo test --workspace", "timeout": 600}"#,
            running: true,
            ..BLANK
        },
        Row {
            id: "a2",
            kind: "assistant",
            handle: "fish",
            turn: true,
            tid: "t-length",
            last: true,
            finish: "length",
            text: "The summary got cut off at the token limit, so the last few",
            ..BLANK
        },
        Row {
            id: "task1",
            kind: "tool_result",
            handle: "fish",
            turn: true,
            name: "chat__transit_blueprint",
            text: r#"{"task":{"id":1,"sessionId":"samples","stage":"delivery/triage","stageTitle":"Triage","worker":"triage","prompt":"Add Klarna as a payment method"}}"#,
            ..BLANK
        },
        Row {
            id: "ev1",
            kind: "user",
            handle: "fish",
            from: "blueprint",
            turn: true,
            text: r#"Stage **Triage** completed. <!-- blueprint {"task":1,"stage":"delivery/triage","stageTitle":"Triage","worker":"triage","session":"samples","state":"success","error":"","ms":540000,"messages":[{"summary":"Triage findings","detail":"Klarna availability and terms differ by market; the plan needs a launch scope."}]} -->"#,
            ..BLANK
        },
        Row {
            id: "ask1",
            kind: "tool_result",
            handle: "fish",
            turn: true,
            name: "chat__ask",
            text: r#"{"ask":"ask-sample","status":"pending","questions":[{"question":"Which markets should the first release support?","options":["US only","US and UK","All EU markets"],"recommended":0,"allowOther":true},{"question":"Should the default model change for existing sessions too?","options":["Only new sessions","Every session"],"recommended":0,"allowOther":true}]}"#,
            ..BLANK
        },
        Row {
            id: "ap1",
            kind: "approval",
            handle: "fish",
            turn: true,
            open: true,
            name: "term_local__bash",
            text: "rm -rf build/",
            ..BLANK
        },
        Row {
            id: "ap-done",
            kind: "approval",
            handle: "fish",
            turn: true,
            name: "file_io__write_file",
            text: "{\"path\": \"src/auth.py\"}",
            ..BLANK
        },
        Row {
            id: "e1",
            kind: "error",
            text: "Error: dial tcp 127.0.0.1:1237: connection refused",
            ..BLANK
        },
        Row {
            id: "s1",
            kind: "system",
            text: "Invited @joker",
            ..BLANK
        },
    ]
}

fn queue_sample() -> JsValue {
    let items = js_sys::Array::new();
    for (id, text) in [
        ("q-sample-1", "re-record the spike trap demo with narration"),
        ("q-sample-2", "and bump the tomb's ember light"),
    ] {
        let item = js::obj();
        js::set_str(&item, "id", id);
        js::set_str(&item, "text", text);
        js::set_str(&item, "reason", "waiting for the session's workspace root and worktree");
        items.push(&item);
    }
    let q = js::obj();
    js::set(&q, "items", &items.into());
    js::set_str(
        &q,
        "reason",
        "waiting for the session's workspace root and worktree",
    );
    q.into()
}

fn dequeue_sample(_this: JsValue, args: js_sys::Array) -> JsValue {
    let id = js::arg_str(&args, 0);
    let s = mjs::store_ref(STORE);
    let queue = js::get(&s, "queue");
    let items = js_sys::Array::new();
    let mut text = String::new();
    for row in js_sys::Array::from(&js::get(&queue, "items")).iter() {
        if js::get_str(&row, "id") == id {
            text = js::get_str(&row, "text");
        } else {
            items.push(&row);
        }
    }
    let next = js::obj();
    js::set(&next, "items", &items.into());
    js::set_str(&next, "reason", &js::get_str(&queue, "reason"));
    js::set(&s, "queue", &next.into());
    if !text.is_empty() {
        js::set_str(&s, "draft", &text);
    }
    mjs::redraw();
    JsValue::UNDEFINED
}

fn messages() -> JsValue {
    let out = js_sys::Array::new();
    let all = rows();
    let base = js_sys::Date::now() - all.len() as f64 * 2500.0;
    for (i, r) in all.into_iter().enumerate() {
        let now = js_sys::Date::new(&JsValue::from_f64(base + i as f64 * 2500.0))
            .to_iso_string()
            .as_string()
            .unwrap_or_default();
        let o = js::obj();
        js::set_str(&o, "id", r.id);
        js::set_str(&o, "eventId", r.id);
        js::set_str(&o, "kind", r.kind);
        if r.kind == "system" { js::set_bool(&o, "commandNotice", true); }
        js::set_str(&o, "text", r.text);
        js::set_str(&o, "handle", r.handle);
        js::set_str(&o, "ts", &now);
        if r.tid.is_empty() {
            js::set_bool(&o, "turn", r.turn);
        } else {
            js::set_str(&o, "turn", r.tid);
        }
        js::set_bool(&o, "turnFirst", r.first);
        js::set_bool(&o, "turnLast", r.last);
        if crate::components::session::is_leveled(r.kind) {
            if r.open {
                js::set_str(&o, "level", "expanded");
            }
        } else {
            js::set_bool(&o, "expanded", r.open);
        }
        if !r.group.is_empty() {
            js::set_bool(&o, "groupOpen", r.open);
        }
        if r.ms > 0.0 {
            js::set_num(&o, "ms", r.ms);
        }
        if r.running {
            js::set_bool(&o, "demoRunning", true);
        }
        if !r.finish.is_empty() {
            js::set_str(&o, "finishReason", r.finish);
        }
        js::set_bool(&o, "ok", r.ok);
        js::set_str(&o, "from", r.from);
        if !r.name.is_empty() {
            js::set_str(&o, "name", r.name);
        }
        if !r.group.is_empty() {
            js::set_str(&o, "group", r.group);
        }
        if !r.args.is_empty() {
            if let Ok(parsed) = js_sys::JSON::parse(r.args) {
                js::set(&o, "args", &parsed);
            }
        } else if r.kind == "tool_call" {
            let args = js::obj();
            js::set_str(&args, "path", "~/.config/agl/config.yaml");
            js::set(&o, "args", &args);
        }
        if r.kind == "approval" {
            js::set_str(&o, "command", r.text);
            js::set_str(&o, "status", if r.id == "ap-done" { "always" } else { "pending" });
        }
        if r.kind == "agent_prompt" {
            js::set_num(&o, "historyTurns", 2.0);
        }
        if r.kind == "decision" {
            let verdict = js::obj();
            js::set_bool(&verdict, "speak", true);
            js::set_num(&verdict, "confidence", 0.92);
            js::set_str(&verdict, "why", "addressed by name");
            js::set(&o, "verdict", &verdict);
            js::set_bool(&o, "speak", true);
            js::set_str(&o, "reason", "addressed by name");
            js::set_num(&o, "confidence", 0.92);
        }
        if matches!(r.kind, "user" | "assistant" | "reasoning") {
            js::set_str(&o, "html", &crate::helpers::markdown_to_html(r.text));
        }
        crate::components::session::prepare_row(&o);
        out.push(&o);
    }
    let paired: JsValue = out.clone().into();
    crate::components::session::pair_tool_rows(&paired);
    let grouped = crate::components::session::build_rows(&paired, false, &|kind, id, members| {
        let gid = js::get_str(&members[0], "group");
        let g = js::obj();
        js::set_str(&g, "id", &if kind == "tool_group" && !gid.is_empty() { gid } else { id });
        js::set_str(&g, "kind", kind);
        if js::get_bool(&members[0], "groupOpen") {
            js::set_str(&g, "level", "expanded");
        }
        g.into()
    });
    let final_rows = js_sys::Array::new();
    for item in grouped {
        final_rows.push(&item);
    }
    final_rows.into()
}

const SESSIONS: &[(f64, &str, &str, &str, &str, f64, f64, f64, f64)] = &[
    (
        1.0,
        "samples",
        "Which model does the config point at?",
        "ready",
        "psicom/chat",
        6.0,
        12.0,
        200000.0,
        1975.0,
    ),
    (
        2.0,
        "s-2",
        "Migrate the auth service",
        "running",
        "psicom/chat",
        3.0,
        4.0,
        200000.0,
        82400.0,
    ),
    (
        3.0,
        "s-3",
        "Retry logic refactor",
        "ready",
        "psicom/sbox",
        9.0,
        45.0,
        200000.0,
        168000.0,
    ),
    (
        4.0,
        "s-4",
        "Scratch: regex for the log parser",
        "ready",
        "",
        0.0,
        130.0,
        200000.0,
        0.0,
    ),
    (
        5.0,
        "s-5",
        "Deploy check · Review",
        "error",
        "psicom/chat",
        2.0,
        200.0,
        200000.0,
        5400.0,
    ),
];

fn models() -> JsValue {
    let a = js_sys::Array::new();
    for m in ["muse:opus", "muse:sonnet", "llama-server:default"] {
        a.push(&JsValue::from_str(m));
    }
    a.into()
}

fn sessions() -> JsValue {
    let out = js_sys::Array::new();
    let now = js_sys::Date::new_0();
    let iso = |d: &js_sys::Date| d.to_iso_string().as_string().unwrap_or_default();
    for (ordinal, id, title, status, project, turns, minutes, context_window, total_tokens) in SESSIONS {
        let o = js::obj();
        js::set_num(&o, "ordinal", *ordinal);
        js::set_str(&o, "id", id);
        js::set_str(&o, "title", title);
        js::set_str(&o, "status", status);
        js::set_str(&o, "fsm", match *id { "s-2" => "running", "s-3" => "blocked", "s-4" => "idle", "s-5" => "fail", _ => "success" });
        if *id == "s-2" || *id == "s-3" {
            js::set_str(&o, "factoryId", "f-smoke");
        }
        js::set_str(&o, "project", project);
        js::set_str(&o, "agent", "fish");
        js::set_str(&o, "model", "muse:opus");
        js::set_num(&o, "turns", *turns);
        js::set_num(&o, "contextWindow", *context_window);
        js::set_num(&o, "totalTokens", *total_tokens);
        let created = js_sys::Date::new_0();
        created.set_time(now.get_time() - minutes * 60_000.0);
        js::set_str(&o, "createdAt", &iso(&created));
        js::set_str(&o, "updatedAt", &iso(&created));
        js::set_str(&o, "lastEventAt", &iso(&created));
        out.push(&o);
    }
    out.into()
}

fn targets(rows: &[(&str, &str, &str, &str)]) -> JsValue {
    let out = js_sys::Array::new();
    for (id, name, icon, hint) in rows {
        let o = js::obj();
        js::set_str(&o, "id", id);
        js::set_str(&o, "name", name);
        js::set_str(&o, "icon", icon);
        js::set_str(&o, "hint", hint);
        if *id == "psicom/chat" {
            let props = js::obj();
            js::set_str(&props, "purpose", "Build the chat experience");
            js::set_str(&props, "workspaceRoot", "/workspace/example");
            js::set(&o, "props", &props.into());
        }
        out.push(&o);
    }
    out.into()
}

fn sandbox_rows() -> JsValue {
    const ROWS: &[(&str, &str, &str, &str, &str)] = &[
        ("sandbox2-4f1e88a1", "sbox-video:latest", "ready", "s-2", "video"),
        ("sandbox2-9c02d7b4", "sbox-video:latest", "starting", "s-1", "video"),
        ("sandbox2-b71ae305", "sbox-chewy:latest", "stopped", "", ""),
    ];
    let out = js_sys::Array::new();
    for (id, image, state, session, agent) in ROWS {
        let o = js::obj();
        js::set_str(&o, "id", id);
        js::set_str(&o, "image", image);
        js::set_str(&o, "state", state);
        js::set_str(&o, "session", session);
        js::set_str(&o, "agent", agent);
        out.push(&o);
    }
    out.into()
}

const SAMPLE_AUTOMATIONS: &[(&str, &str, &str, &str, &str, &str, &str, f64, bool)] = &[
    ("ci-failure", "CI failure intake", "test", "", "", "ci-builds", "Webhook: ci-builds", 25.0, true),
    ("issue-intake", "Labelled issue intake", "", "planner", "", "", "github: issue_labeled", 60.0, true),
    ("weekly-recap", "Weekly engineering recap", "", "implementer", "0 8 * * MON", "", "Schedule: 0 8 * * MON", 7200.0, false),
];

fn sample_automation(row: &(&str, &str, &str, &str, &str, &str, &str, f64, bool)) -> JsValue {
    let (name, display, stage, worker, cron, webhook, label, last_min, enabled) = *row;
    let o = js::obj();
    js::set_str(&o, "id", name);
    js::set_str(&o, "name", name);
    js::set_str(&o, "displayName", display);
    js::set_str(&o, "prompt", "Take the event through the blueprint.");
    js::set_str(&o, "stage", stage);
    js::set_str(&o, "worker", worker);
    js::set_str(&o, "cron", cron);
    js::set_str(&o, "webhook", webhook);
    js::set_str(&o, "trigger", label);
    js::set_str(&o, "triggerDetail", label);
    js::set(&o, "triggerLabels", &crate::helpers::str_array(&[label]));
    js::set(&o, "triggers", &js_sys::Array::new().into());
    let params = js::obj();
    if !webhook.is_empty() {
        js::set_str(&params, "BRANCH", "${payload.branch}");
    }
    js::set(&o, "params", &params.into());
    js::set_bool(&o, "enabled", enabled);
    let at = js_sys::Date::now() - last_min * 60_000.0;
    let iso = js_sys::Date::new(&JsValue::from_f64(at)).to_iso_string().as_string().unwrap_or_default();
    js::set_str(&o, "lastRunIso", &iso);
    o.into()
}

fn sample_automations() -> JsValue {
    let out = js_sys::Array::new();
    for row in SAMPLE_AUTOMATIONS {
        out.push(&sample_automation(row));
    }
    out.into()
}

const SCORERS: &[(&str, &str, &str, f64, f64, f64, i64, bool)] = &[
    (
        "pr-quality",
        "pr-quality",
        "Does the run end in a change a senior reviewer would approve?",
        0.7,
        1.0,
        0.86,
        12,
        true,
    ),
    (
        "spec-adherence",
        "spec-adherence",
        "Did the implementation match the approved spec, no more, no less?",
        0.8,
        0.25,
        0.74,
        5,
        false,
    ),
];

fn scorers_sample() -> JsValue {
    let out = js_sys::Array::new();
    for (slug, name, description, passing, sampling, avg, verdicts, si) in SCORERS {
        let stats = js::obj();
        js::set_num(&stats, "verdicts", *verdicts as f64);
        js::set_num(&stats, "passed", (*verdicts as f64 * avg).round());
        js::set_num(&stats, "passRate", *avg);
        js::set_num(&stats, "avgScore", *avg);
        js::set_num(&stats, "cost", 0.0);
        let o = js::obj();
        js::set_str(&o, "slug", slug);
        js::set_str(&o, "name", name);
        js::set_str(&o, "description", description);
        js::set_str(&o, "scopeMode", "worker");
        js::set_str(&o, "scopeRef", "implementer");
        js::set_num(&o, "passingScore", *passing);
        js::set_num(&o, "samplingRate", *sampling);
        js::set_str(&o, "model", "local:h2o-lightning-4b");
        js::set_bool(&o, "selfImprovement", *si);
        js::set(&o, "stats", &stats.into());
        out.push(&o);
    }
    out.into()
}

fn scorer_sample_series() -> JsValue {
    let out = js_sys::Array::new();
    for (label, rate, cost) in [
        ("2026-11-28", 0.62, 0.004),
        ("2026-11-29", 0.71, 0.006),
        ("2026-11-30", 0.68, 0.003),
        ("2026-12-01", 0.80, 0.009),
        ("2026-12-02", 0.75, 0.005),
        ("2026-12-03", 0.90, 0.011),
        ("2026-12-04", 0.86, 0.007),
        ("2026-12-05", 0.93, 0.012),
    ] {
        let p = js::obj();
        js::set_str(&p, "label", label);
        js::set_num(&p, "passRate", rate);
        js::set_num(&p, "cost", cost);
        js::set_num(&p, "n", 4.0);
        out.push(&p);
    }
    out.into()
}

fn scorer_sample() -> JsValue {
    let scorer = js::obj();
    js::set_str(&scorer, "slug", "pr-quality");
    js::set_str(&scorer, "name", "pr-quality");
    js::set_str(
        &scorer,
        "description",
        "Does the run end in a change a senior reviewer would approve?",
    );
    js::set_str(&scorer, "scopeMode", "worker");
    js::set_str(&scorer, "scopeRef", "implementer");
    js::set_num(&scorer, "passingScore", 0.7);
    js::set_num(&scorer, "samplingRate", 1.0);
    js::set_str(&scorer, "model", "local:h2o-lightning-4b");
    js::set_bool(&scorer, "selfImprovement", true);

    let verdicts = js_sys::Array::new();
    for (id, title, result, score, class, passed, ms) in [
        (
            3.0,
            "Fix cart rounding on multi-currency baskets",
            "clean (0.78) \u{b7} quality 0.91",
            0.91,
            "clean",
            true,
            268.0,
        ),
        (
            2.0,
            "Upgrade storefront to Vite 6.2",
            "needs-work (0.61) \u{b7} quality 0.54",
            0.54,
            "needs-work",
            false,
            241.0,
        ),
        (
            1.0,
            "Route Slack intake through the blueprint",
            "risky (0.55) \u{b7} quality 0.31",
            0.31,
            "risky",
            false,
            302.0,
        ),
    ] {
        let v = js::obj();
        js::set_num(&v, "id", id);
        js::set_str(&v, "sourceSession", "2026-12-09T09-00-00_alpha");
        js::set_str(&v, "sourceTitle", title);
        js::set_str(&v, "result", result);
        js::set_num(&v, "score", score);
        js::set_str(&v, "classification", class);
        js::set_bool(&v, "passed", passed);
        js::set_num(&v, "durationMs", ms);
        js::set_num(&v, "cost", 0.0);
        verdicts.push(&v);
    }

    let candidates = js_sys::Array::new();
    for (id, title) in [
        (
            "2026-12-10T02-02-36_a02da9",
            "@researcher in the context of jenkins ci/cd pipeline (sequential\u{2026}",
        ),
        (
            "2026-12-09T16-40-00_delta",
            "Add ember ring pickups to the arcade HUD",
        ),
    ] {
        let cand = js::obj();
        js::set_str(&cand, "sessionId", id);
        js::set_str(&cand, "title", title);
        candidates.push(&cand);
    }

    let stats = js::obj();
    js::set_num(&stats, "verdicts", 3.0);
    js::set_num(&stats, "passed", 1.0);
    js::set_num(&stats, "passRate", 0.34);
    js::set_num(&stats, "avgScore", 0.59);

    let out = js::obj();
    js::set(&out, "scorer", &scorer.into());
    js::set(&out, "stats", &stats.into());
    js::set(&out, "verdicts", &verdicts.into());
    js::set(&out, "candidates", &candidates.into());
    js::set(&out, "series", &scorer_sample_series());
    out.into()
}

fn scorer_sample_chart(_this: JsValue, _args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    let scorer = js::get(&s, "scorerSample");
    crate::components::chart_line::layout(js::get(&scorer, "series"))
}

fn scorer_sample_open(_this: JsValue, _args: js_sys::Array) -> JsValue {
    js::set_str(&mjs::store_ref("home"), "primary", "scorer");
    mjs::redraw();
    JsValue::UNDEFINED
}

fn scorer_sample_close(_this: JsValue, _args: js_sys::Array) -> JsValue {
    js::set_str(&mjs::store_ref("home"), "primary", "scorers");
    mjs::redraw();
    JsValue::UNDEFINED
}

const DEFINITION_FILES: &[&str] = &[
    "factory.yaml",
    "scorers/pr-quality/scorer.md",
    "benchmarks/code-worked/suite.yaml",
    "automations/linear-intake/automation.md",
    "agents/implementer/agent.md",
];

fn definition_files() -> JsValue {
    let out = js_sys::Array::new();
    for path in DEFINITION_FILES {
        out.push(&(*path).into());
    }
    out.into()
}

fn definition_files_groups() -> JsValue {
    let files = js_sys::Array::from(&definition_files());
    let groups = js_sys::Array::new();
    let mut dirs: Vec<String> = Vec::new();
    for f in files.iter() {
        let path = f.as_string().unwrap_or_default();
        let dir = match path.rsplit_once('/') {
            Some((d, _)) => d.to_string(),
            None => ".".to_string(),
        };
        let name = path.rsplit('/').next().unwrap_or(&path).to_string();
        let idx = match dirs.iter().position(|d| d == &dir) {
            Some(i) => i,
            None => {
                dirs.push(dir.clone());
                let g = js::obj();
                js::set_str(&g, "dir", &dir);
                js::set(&g, "files", &js_sys::Array::new().into());
                groups.push(&g.into());
                dirs.len() - 1
            }
        };
        let g = groups.get(idx as u32);
        let list = js_sys::Array::try_from(js::get(&g, "files")).unwrap_or_default();
        let o = js::obj();
        js::set_str(&o, "path", &path);
        js::set_str(&o, "name", &name);
        js::set_bool(&o, "dirty", path.starts_with("automations/") || path == "factory.yaml");
        list.push(&o.into());
        js::set(&g, "files", &list);
    }
    groups.into()
}

fn definition_file_sample() -> JsValue {
    let content = "# smoke-factory\nschemaVersion: v1alpha2\nname: smoke-factory\ndescription: Phase 0 smoke fixture\n\nrepositories:\n  - owner: acme\n    name: api-service\n\nworkerDefaults:\n  model: auto\n";
    let o = js::obj();
    js::set_str(&o, "path", "factory.yaml");
    js::set_str(&o, "content", content);
    js::set_bool(&o, "dirty", true);
    js::set_str(&o, "status", "saved to disk");
    let problems = js_sys::Array::new();
    let p = js::obj();
    js::set_str(&p, "key", "p0");
    js::set_str(&p, "path", "factory.yaml");
    js::set_str(&p, "message", "workerDefaults: unknown key (did you mean agentDefaults?)");
    problems.push(&p.into());
    js::set(&o, "problems", &problems.into());
    js::set_num(&o, "others", 1.0);
    o.into()
}

fn definition_line_numbers(_this: JsValue, _args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    let file = js::get(&s, "definitionFile");
    let content = js::get_str(&file, "content");
    let n = content.lines().count().max(1).clamp(1, 400);
    (1..=n).map(|i| i.to_string()).collect::<Vec<_>>().join("\n").into()
}

fn definition_open_sample(_this: JsValue, args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    let path = js::arg_str(&args, 0);
    js::set_str(&s, "definitionFilePath", &path);
    mjs::redraw();
    JsValue::UNDEFINED
}

fn definition_input_sample(_this: JsValue, args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    let file = js::get(&s, "definitionFile");
    js::set_str(&file, "content", &js::arg_str(&args, 0));
    js::set_str(&file, "status", "saved to disk");
    mjs::redraw();
    JsValue::UNDEFINED
}

fn runners_sample() -> JsValue {
    let out = js_sys::Array::new();
    for (name, image, desc, vcpus, mem) in [
        ("linux-standard", "alpine-desktop:spacesd", "Headless Linux desktop for the foreman, triage, planner and reviewer.", 4.0, 8.0),
        ("linux-build", "alpine-desktop:spacesd", "Standard desktop plus the toolchains the implementer needs.", 8.0, 16.0),
    ] {
        let o = js::obj();
        js::set_str(&o, "name", name);
        js::set_str(&o, "image", image);
        js::set_str(&o, "description", desc);
        let shape = js::obj();
        js::set_num(&shape, "vcpus", vcpus);
        js::set_num(&shape, "memoryGb", mem);
        js::set(&o, "shape", &shape.into());
        out.push(&o);
    }
    out.into()
}

fn scope_teams() -> JsValue {
    let teams = js_sys::Array::new();
    for (slug, name, activities) in [
        ("acme-engineering", "Acme Engineering", vec![("smoke-tests", "Smoke Tests"), ("payments-work", "Payments Work")]),
        ("studio", "Studio", vec![("arcade", "Arcade")]),
    ] {
        let t = js::obj();
        js::set_str(&t, "slug", slug);
        js::set_str(&t, "name", name);
        let acts = js_sys::Array::new();
        for (i, (activity_slug, activity_name)) in activities.iter().enumerate() {
            let ao = js::obj();
            js::set_str(&ao, "id", &format!("{slug}-{i}"));
            js::set_str(&ao, "slug", activity_slug);
            js::set_str(&ao, "name", activity_name);
            acts.push(&ao);
        }
        js::set(&t, "activities", &acts.into());
        teams.push(&t);
    }
    teams.into()
}

fn scope_rows(_this: JsValue, _args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    let filter = js::get_str(&s, "filter").to_lowercase();
    let teams = js_sys::Array::try_from(js::get(&s, "teams")).unwrap_or_default();
    let out = js_sys::Array::new();
    for t in teams.iter() {
        let slug = js::get_str(&t, "slug");
        let name = js::get_str(&t, "name");
        let team_matches = filter.is_empty() || name.to_lowercase().contains(&filter);
        let acts = js_sys::Array::try_from(js::get(&t, "activities")).unwrap_or_default();
        let matched = js_sys::Array::new();
        for a in acts.iter() {
            let aname = js::get_str(&a, "name");
            if team_matches || aname.to_lowercase().contains(&filter) || js::get_str(&a, "slug").to_lowercase().contains(&filter) {
                matched.push(&a);
            }
        }
        if !team_matches && matched.length() == 0 {
            continue;
        }
        let row = js::obj();
        js::set_str(&row, "slug", &slug);
        js::set_str(&row, "name", &name);
        js::set(&row, "activities", &matched.into());
        js::set_str(&row, "key", &format!("team-{slug}"));
        out.push(&row);
    }
    out.into()
}

fn scope_pick_sample(_this: JsValue, args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    js::set_str(&s, "team", &js::arg_str(&args, 0));
    js::set_str(&s, "slug", &js::arg_str(&args, 1));
    js::set_bool(&s, "open", false);
    mjs::redraw();
    JsValue::UNDEFINED
}

fn scope_toggle_sample(_this: JsValue, _args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    let next = !js::get_bool(&s, "open");
    js::set_bool(&s, "open", next);
    mjs::redraw();
    JsValue::UNDEFINED
}

fn scope_search_sample(_this: JsValue, args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    js::set_str(&s, "filter", &js::arg_str(&args, 0));
    mjs::redraw();
    JsValue::UNDEFINED
}

fn scope_go_sample(_this: JsValue, args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    let section = js::arg_str(&args, 0);
    let home = mjs::store_ref("home");
    let primary = match section.as_str() {
        "dashboard" => "metrics",
        other => other,
    };
    js::set_str(&home, "primary", primary);
    js::set_str(&s, "section", &section);
    mjs::redraw();
    JsValue::UNDEFINED
}

fn scope_route_sample(_this: JsValue, args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    js::set_str(&s, "team", &js::arg_str(&args, 0));
    js::set_str(&s, "section", &js::arg_str(&args, 1));
    mjs::redraw();
    JsValue::UNDEFINED
}

fn metrics_sample() -> JsValue {
    let totals = js::obj();
    js::set_num(&totals, "spend", 12.4812);
    js::set_num(&totals, "agentSpend", 11.2043);
    js::set_num(&totals, "scoringSpend", 0.0412);
    js::set_num(&totals, "benchmarkSpend", 1.2357);
    js::set_num(&totals, "inputTokens", 4812000.0);
    js::set_num(&totals, "outputTokens", 612400.0);
    js::set_num(&totals, "sessions", 34.0);
    js::set_num(&totals, "verdicts", 128.0);
    js::set_num(&totals, "passRate", 0.71);
    js::set_num(&totals, "avgScore", 0.74);
    js::set_num(&totals, "benchmarkRuns", 6.0);
    js::set_num(&totals, "suggestions", 4.0);

    let by_model = js_sys::Array::new();
    for (model, turns, input, output, spend) in [
        ("local:qwen4-35b-a3b-strata", 22.0, 3120000.0, 402000.0, 0.0),
        ("local:bonsai-2.5", 8.0, 1100000.0, 141000.0, 0.0),
        ("openrouter:deepseek", 4.0, 592000.0, 69400.0, 12.4400),
        ("local:h2o-lightning-4b", 128.0, 0.0, 0.0, 0.0412),
    ] {
        let m = js::obj();
        js::set_str(&m, "model", model);
        js::set_num(&m, "turns", turns);
        js::set_num(&m, "inputTokens", input);
        js::set_num(&m, "outputTokens", output);
        js::set_num(&m, "spend", spend);
        by_model.push(&m);
    }

    let spend_by_day = js_sys::Array::new();
    for (day, model, spend) in [
        ("2026-12-04", "openrouter:deepseek", 3.12),
        ("2026-12-04", "local:h2o-lightning-4b", 0.004),
        ("2026-12-05", "openrouter:deepseek", 4.4021),
        ("2026-12-05", "local:h2o-lightning-4b", 0.0061),
        ("2026-12-06", "openrouter:deepseek", 2.1099),
        ("2026-12-07", "openrouter:deepseek", 0.4802),
        ("2026-12-07", "local:h2o-lightning-4b", 0.0072),
        ("2026-12-08", "openrouter:deepseek", 2.379),
    ] {
        let d = js::obj();
        js::set_str(&d, "day", day);
        js::set_str(&d, "model", model);
        js::set_num(&d, "spend", spend);
        spend_by_day.push(&d);
    }

    let series = js_sys::Array::new();
    for (label, rate, cost, n) in [
        ("2026-12-04", 0.62, 3.124, 9.0),
        ("2026-12-05", 0.71, 4.4082, 12.0),
        ("2026-12-06", 0.68, 2.1099, 8.0),
        ("2026-12-07", 0.80, 0.4874, 11.0),
        ("2026-12-08", 0.75, 2.379, 7.0),
    ] {
        let p = js::obj();
        js::set_str(&p, "label", label);
        js::set_num(&p, "passRate", rate);
        js::set_num(&p, "cost", cost);
        js::set_num(&p, "n", n);
        series.push(&p);
    }

    let scorers = js_sys::Array::new();
    for (slug, verdicts, rate, avg, spend) in [
        ("pr-quality", 96.0, 0.74, 0.78, 0.031),
        ("spec-adherence", 32.0, 0.62, 0.66, 0.0102),
    ] {
        let s = js::obj();
        js::set_str(&s, "scorer", slug);
        js::set_num(&s, "verdicts", verdicts);
        js::set_num(&s, "passRate", rate);
        js::set_num(&s, "avgScore", avg);
        js::set_num(&s, "spend", spend);
        scorers.push(&s);
    }

    let background = js::obj();
    js::set_num(&background, "scoring", 0.0412);
    js::set_num(&background, "benchmarking", 1.2357);
    js::set_num(&background, "selfImprovement", 0.8412);

    let out = js::obj();
    js::set(&out, "totals", &totals.into());
    js::set(&out, "byModel", &by_model.into());
    js::set(&out, "spendByDay", &spend_by_day.into());
    js::set(&out, "series", &series.into());
    js::set(&out, "scorers", &scorers.into());
    js::set(&out, "background", &background.into());
    out.into()
}

fn metrics_sample_stack(_this: JsValue, _args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    let m = js::get(&s, "metricsSample");
    crate::components::chart_stack::layout(js::get(&m, "spendByDay"))
}

fn metrics_sample_chart(_this: JsValue, _args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    let m = js::get(&s, "metricsSample");
    crate::components::chart_line::layout(js::get(&m, "series"))
}

fn metrics_tab_sample(_this: JsValue, args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    js::set_str(&s, "metricTab", &js::arg_str(&args, 0));
    mjs::redraw();
    JsValue::UNDEFINED
}

fn metrics_range_sample(_this: JsValue, args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    js::set_str(&s, "metricRange", &js::arg_str(&args, 0));
    mjs::redraw();
    JsValue::UNDEFINED
}

fn suites_sample() -> JsValue {
    let out = js_sys::Array::new();
    for (slug, name, tasks, runs, state, summary) in [
        (
            "code-worked",
            "Code worked",
            6.0,
            3.0,
            "success",
            "qwen4 strata 0.91 (5/6) · bonsai 2.5 0.74 (4/6)",
        ),
        (
            "spec-adherence",
            "Spec adherence",
            4.0,
            1.0,
            "failure",
            "qwen4 strata 0.55 (2/4)",
        ),
    ] {
        let last = js::obj();
        js::set_str(&last, "state", state);
        js::set_str(&last, "summary", summary);
        let o = js::obj();
        js::set_str(&o, "slug", slug);
        js::set_str(&o, "name", name);
        js::set_str(&o, "description", "Two local models, one task set.");
        js::set_str(&o, "scopeMode", "task");
        js::set_str(&o, "scopeRef", "coder");
        js::set_num(&o, "tasks", tasks);
        js::set_num(&o, "runs", runs);
        js::set(&o, "lastRun", &last.into());
        out.push(&o);
    }
    out.into()
}

fn suite_sample() -> JsValue {
    let suite = js::obj();
    js::set_str(&suite, "slug", "code-worked");
    js::set_str(&suite, "name", "Code worked");
    js::set_str(
        &suite,
        "description",
        "Two small tasks a worker should finish without a review loop.",
    );
    js::set_str(&suite, "scopeMode", "task");
    js::set_str(&suite, "scopeRef", "coder");
    js::set_str(&suite, "correctnessScorer", "pr-quality");

    let tasks = js_sys::Array::new();
    for (slug, title) in [
        ("off-by-one", "Fix an off-by-one in a page slice"),
        ("null-deref", "Guard a null deref on an empty cart"),
    ] {
        let t = js::obj();
        js::set_str(&t, "slug", slug);
        js::set_str(&t, "title", title);
        js::set_str(&t, "prompt", "…");
        js::set_str(&t, "successCriteria", "…");
        tasks.push(&t);
    }

    let runs = js_sys::Array::new();
    for (id, state, summary, results) in [
        (
            "br-aa11bb",
            "success",
            "qwen4 strata 0.91 (5/6) · bonsai 2.5 0.74 (4/6)",
            [
                ("local:qwen4-35b-a3b-strata", 0.91, 0.0, 6.0, 5.0, 412000.0),
                ("local:bonsai-2.5", 0.74, 0.0, 6.0, 4.0, 268000.0),
            ],
        ),
        (
            "br-cc22dd",
            "success",
            "qwen4 strata 0.83 (5/6) · bonsai 2.5 0.66 (4/6)",
            [
                ("local:qwen4-35b-a3b-strata", 0.83, 0.0, 6.0, 5.0, 398000.0),
                ("local:bonsai-2.5", 0.66, 0.0, 6.0, 4.0, 251000.0),
            ],
        ),
    ] {
        let run = js::obj();
        js::set_str(&run, "id", id);
        js::set_str(&run, "state", state);
        js::set_str(&run, "summary", summary);
        js::set_num(&run, "tasks", 6.0);
        js::set_str(&run, "startedAt", "2026-12-09T10:00:00Z");
        let res = js_sys::Array::new();
        for (config, correctness, cost, trials, passed, ms) in results {
            let r = js::obj();
            js::set_str(&r, "config", config);
            js::set_num(&r, "correctness", correctness);
            js::set_num(&r, "cost", cost);
            js::set_num(&r, "trials", trials);
            js::set_num(&r, "passed", passed);
            js::set_num(&r, "durationMs", ms);
            res.push(&r);
        }
        js::set(&run, "results", &res.into());
        runs.push(&run);
    }

    let configs = js_sys::Array::new();
    for c in ["local:qwen4-35b-a3b-strata", "local:bonsai-2.5"] {
        configs.push(&c.into());
    }

    let out = js::obj();
    js::set(&out, "suite", &suite.into());
    js::set(&out, "tasks", &tasks.into());
    js::set(&out, "runs", &runs.into());
    js::set(&out, "configs", &configs.into());
    out.into()
}

fn suite_sample_chart(_this: JsValue, _args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    let suite = js::get(&s, "suiteSample");
    let runs = js_sys::Array::from(&js::get(&suite, "runs"));
    let latest = js::get(&runs.get(0), "results");
    crate::components::dot_plot::layout(latest)
}

fn suite_result_rows(_this: JsValue, _args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    let suite = js::get(&s, "suiteSample");
    let runs = js_sys::Array::from(&js::get(&suite, "runs"));
    let out = js_sys::Array::new();
    for run in runs.iter() {
        let run_id = js::get_str(&run, "id");
        let short = run_id.chars().rev().take(6).collect::<String>().chars().rev().collect::<String>();
        for r in js_sys::Array::from(&js::get(&run, "results")).iter() {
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

fn suite_open_sample(_this: JsValue, _args: js_sys::Array) -> JsValue {
    js::set_str(&mjs::store_ref("home"), "primary", "benchmark");
    mjs::redraw();
    JsValue::UNDEFINED
}

fn suite_close_sample(_this: JsValue, _args: js_sys::Array) -> JsValue {
    js::set_str(&mjs::store_ref("home"), "primary", "benchmarks");
    mjs::redraw();
    JsValue::UNDEFINED
}

fn suggestions_sample() -> JsValue {
    let out = js_sys::Array::new();
    for (id, scorer, target, title, body, fails, status) in [
        (
            "si-1",
            "pr-quality",
            "definition",
            "Scope pr-quality scoring to runs that actually produce a code change",
            "A third of the failing verdicts are personal conversations, not code tasks. Add a `when` guard to the scorer so it only considers runs that opened a PR or touched a worktree.",
            3.0,
            "review",
        ),
        (
            "si-2",
            "spec-adherence",
            "code",
            "Show the approved spec in the implementer's context",
            "Five runs drifted from the spec because the implementer never saw it. Pass the spec stage's `outputs` into the implement stage's prompt.",
            5.0,
            "review",
        ),
        (
            "si-3",
            "pr-quality",
            "definition",
            "Require a test run before a PR is opened",
            "The reviewer rejected two changes for missing tests. Make `implement` fail when no test file changed.",
            2.0,
            "approved",
        ),
        (
            "si-4",
            "spec-adherence",
            "code",
            "Stop truncating the diff in the reviewer prompt",
            "The reviewer approved a change it could not see. The diff is cut at 8k characters; raise it or summarise instead.",
            1.0,
            "rejected",
        ),
    ] {
        let o = js::obj();
        js::set_str(&o, "id", id);
        js::set_str(&o, "scorer", scorer);
        js::set_str(&o, "target", target);
        js::set_str(&o, "title", title);
        js::set_str(&o, "body", body);
        js::set_num(&o, "fails", fails);
        js::set_str(&o, "status", status);
        js::set_str(&o, "createdAt", "2026-12-09T10:00:00Z");
        out.push(&o);
    }
    out.into()
}

fn suggestion_counts() -> JsValue {
    let o = js::obj();
    js::set_num(&o, "review", 2.0);
    js::set_num(&o, "approved", 1.0);
    js::set_num(&o, "rejected", 1.0);
    js::set_num(&o, "total", 4.0);
    o.into()
}

fn suggestion_rows_sample(_this: JsValue, _args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    let tab = js::get_str(&s, "suggestionTab");
    let rows = js_sys::Array::from(&js::get(&s, "suggestionsSample"));
    let out = js_sys::Array::new();
    for row in rows.iter() {
        if tab.is_empty() || js::get_str(&row, "status") == tab {
            out.push(&row);
        }
    }
    out.into()
}

fn suggestion_tab_sample(_this: JsValue, args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    js::set_str(&s, "suggestionTab", &js::arg_str(&args, 0));
    mjs::redraw();
    JsValue::UNDEFINED
}

fn suggestion_set_sample(_this: JsValue, args: js_sys::Array) -> JsValue {
    let id = js::arg_str(&args, 0);
    let status = js::arg_str(&args, 1);
    let s = mjs::store_ref(STORE);
    let next = js_sys::Array::new();
    let mut counts = [0.0f64; 3];
    for row in js_sys::Array::from(&js::get(&s, "suggestionsSample")).iter() {
        if js::get_str(&row, "id") == id {
            js::set_str(&row, "status", &status);
        }
        match js::get_str(&row, "status").as_str() {
            "approved" => counts[0] += 1.0,
            "rejected" => counts[1] += 1.0,
            _ => counts[2] += 1.0,
        }
        next.push(&row);
    }
    let c = js::obj();
    js::set_num(&c, "approved", counts[0]);
    js::set_num(&c, "rejected", counts[1]);
    js::set_num(&c, "review", counts[2]);
    js::set_num(&c, "total", counts[0] + counts[1] + counts[2]);
    js::set(&s, "suggestionsSample", &next.into());
    js::set(&s, "suggestionCounts", &c.into());
    mjs::redraw();
    JsValue::UNDEFINED
}

fn automation_draft_of(row: &JsValue) -> JsValue {
    let d = js::obj();
    for key in ["name", "displayName", "prompt", "stage", "worker", "cron", "webhook"] {
        js::set_str(&d, key, &js::get_str(row, key));
    }
    js::set_str(&d, "id", &js::get_str(row, "name"));
    js::set_bool(&d, "enabled", js::flag(row, "enabled", true));
    js::set_str(&d, "target", if js::get_str(row, "stage").is_empty() { "worker" } else { "stage" });
    js::set_str(&d, "origCron", &js::get_str(row, "cron"));
    js::set_str(&d, "origWebhook", &js::get_str(row, "webhook"));
    js::set(&d, "triggers", &js_sys::Array::new().into());
    let labels = js::get(row, "triggerLabels");
    js::set(&d, "triggerLabels", &if js::is_missing(&labels) { js_sys::Array::new().into() } else { labels });
    let params = js_sys::Array::new();
    let given = js::get(row, "params");
    if given.is_object() {
        for entry in js_sys::Object::entries(&js_sys::Object::from(given)).iter() {
            let pair = js_sys::Array::from(&entry);
            let p = js::obj();
            let name = pair.get(0).as_string().unwrap_or_default();
            js::set_str(&p, "key", &format!("param-{name}"));
            js::set_str(&p, "name", &name);
            js::set_str(&p, "value", &pair.get(1).as_string().unwrap_or_default());
            params.push(&p.into());
        }
    }
    js::set(&d, "params", &params.into());
    d.into()
}

fn automation_draft() -> JsValue {
    automation_draft_of(&sample_automation(&SAMPLE_AUTOMATIONS[0]))
}

fn automation_edit_sample(_this: JsValue, args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    let id = js::arg_str(&args, 0);
    for row in js_sys::Array::from(&js::get(&s, "automations")).iter() {
        if js::get_str(&row, "name") == id {
            js::set(&s, "automationDraft", &automation_draft_of(&row));
        }
    }
    js::set_bool(&s, "automationFormOpen", true);
    js::set_bool(&s, "automationConfirmDelete", false);
    mjs::redraw();
    JsValue::UNDEFINED
}

fn automation_new_sample(_this: JsValue, _args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    let blank = js::obj();
    js::set_bool(&blank, "enabled", true);
    js::set(&s, "automationDraft", &automation_draft_of(&blank));
    js::set_bool(&s, "automationFormOpen", true);
    js::set_bool(&s, "automationConfirmDelete", false);
    mjs::redraw();
    JsValue::UNDEFINED
}

fn automation_save_sample(_this: JsValue, _args: js_sys::Array) -> JsValue {
    crate::components::form_toolbar::saved_flash("automationDraft");
    JsValue::UNDEFINED
}

fn delete_automation_sample(_this: JsValue, _args: js_sys::Array) -> JsValue {
    flip("automationConfirmDelete")
}

fn cron_description_of_sample(_this: JsValue, args: js_sys::Array) -> JsValue {
    JsValue::from_str(&crate::cron::description_of(&js::arg_str(&args, 0)))
}

fn cron_next_of_sample(_this: JsValue, args: js_sys::Array) -> JsValue {
    JsValue::from_str(&crate::cron::next_line_of(&js::arg_str(&args, 0)))
}

fn picker_items(rows: &[(&str, &str, &str)], icon: &str) -> JsValue {
    let out = js_sys::Array::new();
    for (id, name, hint) in rows {
        let o = js::obj();
        js::set_str(&o, "id", id);
        js::set_str(&o, "name", name);
        js::set_str(&o, "hint", hint);
        js::set_str(&o, "icon", icon);
        out.push(&o);
    }
    out.into()
}

fn automation_stage_items_sample(_this: JsValue, _args: js_sys::Array) -> JsValue {
    picker_items(
        &[
            ("triage", "Triage", "delivery/triage"),
            ("plan", "Plan", "delivery/plan"),
            ("implement", "Implement", "delivery/implement"),
            ("test", "Test", "delivery/test"),
            ("review", "Review", "delivery/review"),
        ],
        "tree-structure",
    )
}

fn automation_worker_items_sample(_this: JsValue, _args: js_sys::Array) -> JsValue {
    picker_items(
        &[
            ("planner", "planner", "writes the plan"),
            ("implementer", "implementer", "implements and opens the PR"),
            ("reviewer", "reviewer", "reviews the change"),
        ],
        "robot",
    )
}

fn automation_webhook_items_sample(_this: JsValue, _args: js_sys::Array) -> JsValue {
    picker_items(&[("ci-builds", "ci-builds", "token"), ("deploys", "deploys", "signature")], "webhooks-logo")
}

fn pick_automation_field_sample(_this: JsValue, args: js_sys::Array) -> JsValue {
    let field = js::arg_str(&args, 0);
    let draft = js::get(&mjs::store_ref(STORE), "automationDraft");
    js::set_str(&draft, &field, &js::arg_str(&args, 1));
    js::call(
        &mjs::store_ref("dropdown"),
        "closeIf",
        &[JsValue::from_str(&format!("automation-{field}"))],
    );
    mjs::redraw();
    JsValue::UNDEFINED
}

fn toggle_draft_enabled_sample(_this: JsValue, _args: js_sys::Array) -> JsValue {
    let draft = js::get(&mjs::store_ref(STORE), "automationDraft");
    js::set_bool(&draft, "enabled", !js::get_bool(&draft, "enabled"));
    mjs::redraw();
    JsValue::UNDEFINED
}

fn add_param_sample(_this: JsValue, _args: js_sys::Array) -> JsValue {
    let draft = js::get(&mjs::store_ref(STORE), "automationDraft");
    let rows = js_sys::Array::from(&js::get(&draft, "params"));
    let p = js::obj();
    js::set_str(&p, "key", &format!("param-new-{}", rows.length()));
    js::set_str(&p, "name", "");
    js::set_str(&p, "value", "");
    rows.push(&p.into());
    js::set(&draft, "params", &rows.into());
    mjs::redraw();
    JsValue::UNDEFINED
}

fn remove_param_sample(_this: JsValue, args: js_sys::Array) -> JsValue {
    let key = js::arg_str(&args, 0);
    let draft = js::get(&mjs::store_ref(STORE), "automationDraft");
    let next = js_sys::Array::new();
    for p in js_sys::Array::from(&js::get(&draft, "params")).iter() {
        if js::get_str(&p, "key") != key {
            next.push(&p);
        }
    }
    js::set(&draft, "params", &next.into());
    mjs::redraw();
    JsValue::UNDEFINED
}

fn run_automation_sample(_this: JsValue, args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    let name = js::arg_str(&args, 0);
    let name = if name.is_empty() { js::get_str(&js::get(&s, "automationDraft"), "id") } else { name };
    js::set_str(&s, "automationRunStatus", &format!("{name} started run 42"));
    js::set_str(&s, "automationRunId", "42");
    mjs::redraw();
    JsValue::UNDEFINED
}

fn toggle_automation_sample(_this: JsValue, args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    let id = js::arg_str(&args, 0);
    let on = js::arg_str(&args, 1) == "true";
    let next = js_sys::Array::new();
    for row in js_sys::Array::from(&js::get(&s, "automations")).iter() {
        if js::get_str(&row, "name") == id {
            js::set_bool(&row, "enabled", on);
        }
        next.push(&row);
    }
    js::set(&s, "automations", &next.into());
    mjs::redraw();
    JsValue::UNDEFINED
}

fn flip(field: &str) -> JsValue {
    let s = mjs::store_ref(STORE);
    js::set_bool(&s, field, !js::get_bool(&s, field));
    mjs::redraw();
    JsValue::UNDEFINED
}

fn set_from_arg(field: &str, args: &js_sys::Array) -> JsValue {
    js::set(&mjs::store_ref(STORE), field, &js::arg(args, 0));
    mjs::redraw();
    JsValue::UNDEFINED
}

const SAMPLE_WEBHOOKS: &[(&str, &str, &str, f64, &str, bool)] = &[
    ("ci-builds", "token", "CI_BUILDS_SECRET", 3.0, "ci-failure", true),
    ("deploys", "signature", "DEPLOYS_SECRET", 0.0, "", false),
];

fn sample_webhooks() -> JsValue {
    let out = js_sys::Array::new();
    for (name, mode, secret, deliveries, bound, enabled) in SAMPLE_WEBHOOKS {
        let o = js::obj();
        js::set_str(&o, "name", name);
        js::set_str(&o, "authMode", mode);
        js::set_str(&o, "secretName", secret);
        js::set_str(&o, "url", &format!("/wh/acme-engineering/{name}"));
        js::set_num(&o, "deliveries", *deliveries);
        js::set_str(&o, "boundTo", bound);
        js::set_bool(&o, "enabled", *enabled);
        out.push(&o.into());
    }
    out.into()
}

const SAMPLE_PATS: &[(&str, &str, Option<&str>, bool)] = &[
    ("factory", "2026-11-18T09:12:00.000Z", None, false),
    ("ci", "2026-10-02T14:31:00.000Z", Some("2026-12-25T14:31:00.000Z"), false),
    ("old-laptop", "2026-08-01T07:05:00.000Z", None, true),
];

fn sample_pats() -> JsValue {
    let out = js_sys::Array::new();
    for (id, (alias, created, expires, revoked)) in SAMPLE_PATS.iter().enumerate() {
        let o = js::obj();
        js::set_num(&o, "id", id as f64 + 1.0);
        js::set_str(&o, "alias", alias);
        js::set_str(&o, "createdAt", created);
        if let Some(expires) = expires {
            js::set_str(&o, "expiresAt", expires);
        } else {
            js::set(&o, "expiresAt", &JsValue::NULL);
        }
        js::set_bool(&o, "revoked", *revoked);
        out.push(&o.into());
    }
    out.into()
}

fn pat_new_sample(_this: JsValue, _args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    js::set_str(&s, "patAlias", "");
    js::set_num(&s, "patWeeks", 0.0);
    js::set_bool(&s, "patFormOpen", true);
    mjs::redraw();
    JsValue::UNDEFINED
}

fn pat_cancel_sample(_this: JsValue, _args: js_sys::Array) -> JsValue {
    js::set_bool(&mjs::store_ref(STORE), "patFormOpen", false);
    mjs::redraw();
    JsValue::UNDEFINED
}

fn pat_create_sample(_this: JsValue, _args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    let alias = js::get_str(&s, "patAlias");
    let alias = if alias.trim().is_empty() { "factory".to_string() } else { alias.trim().to_string() };
    let pats = js_sys::Array::from(&js::get(&s, "pats"));
    let o = js::obj();
    js::set_num(&o, "id", pats.length() as f64 + 1.0);
    js::set_str(&o, "alias", &alias);
    js::set_str(&o, "createdAt", "2026-12-13T12:00:00.000Z");
    js::set(&o, "expiresAt", &JsValue::NULL);
    js::set_bool(&o, "revoked", false);
    pats.push(&o.into());
    js::set(&s, "pats", &pats.into());
    js::set_str(&s, "patToken", "pat_9f2c4d8e1a6b7c3d5e0f9a2b4c6d8e1f");
    js::set_str(&s, "patAlias", "");
    js::set_num(&s, "patWeeks", 0.0);
    js::set_bool(&s, "patFormOpen", false);
    mjs::redraw();
    JsValue::UNDEFINED
}

fn pat_revoke_sample(_this: JsValue, args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    let id = js::arg(&args, 0).as_f64().unwrap_or(0.0);
    let pats = js_sys::Array::from(&js::get(&s, "pats"));
    for row in pats.iter() {
        if js::get_num(&row, "id") == id {
            js::set_bool(&row, "revoked", true);
        }
    }
    js::set(&s, "pats", &pats.into());
    mjs::redraw();
    JsValue::UNDEFINED
}

fn pat_dismiss_sample(_this: JsValue, _args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    js::set_str(&s, "patToken", "");
    js::set_bool(&s, "patCopied", false);
    mjs::redraw();
    JsValue::UNDEFINED
}

fn sample_deliveries() -> JsValue {
    let out = js_sys::Array::new();
    for (i, (status, outcome, run)) in [("202", "run_started", 41.0), ("202", "duplicate", 0.0), ("401", "rejected", 0.0)].iter().enumerate() {
        let o = js::obj();
        js::set_str(&o, "deliveryId", &format!("dlv-{}", 3 - i));
        js::set_str(&o, "status", status);
        js::set_str(&o, "outcome", outcome);
        if *run > 0.0 {
            js::set_num(&o, "runId", *run);
        }
        js::set_num(&o, "bytes", 412.0);
        let at = js_sys::Date::now() - (i as f64 + 1.0) * 600_000.0;
        js::set_str(&o, "createdAt", &js_sys::Date::new(&JsValue::from_f64(at)).to_iso_string().as_string().unwrap_or_default());
        out.push(&o.into());
    }
    out.into()
}

fn webhook_secret_sample() -> JsValue {
    let o = js::obj();
    js::set_str(&o, "name", "ci-builds");
    js::set_str(&o, "secretName", "CI_BUILDS_SECRET");
    js::set_str(&o, "url", "/wh/acme-engineering/ci-builds");
    js::set_str(&o, "secret", "whsec_3f9c1a7e5b2d48c6a0e1f7d2b9c4a6e8");
    o.into()
}

fn webhook_draft_sample() -> JsValue {
    let o = js::obj();
    js::set_str(&o, "original", "ci-builds");
    js::set_str(&o, "name", "ci-builds");
    js::set_str(&o, "path", "webhooks/ci-builds.yaml");
    js::set_str(&o, "url", "/wh/acme-engineering/ci-builds");
    js::set_str(&o, "authMode", "token");
    js::set_str(&o, "signatureScheme", "");
    js::set_str(&o, "deliveryIdHeader", "X-Delivery-Id");
    js::set_bool(&o, "enabled", true);
    o.into()
}

fn webhook_enabled_sample(_this: JsValue, _args: js_sys::Array) -> JsValue {
    let d = js::get(&mjs::store_ref(STORE), "webhookDraft");
    js::set_bool(&d, "enabled", !js::get_bool(&d, "enabled"));
    mjs::redraw();
    JsValue::UNDEFINED
}

fn webhook_automations_sample(_this: JsValue, _args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    let name = js::get_str(&js::get(&s, "webhookDraft"), "original");
    let out = js_sys::Array::new();
    for a in js_sys::Array::from(&js::get(&s, "automations")).iter() {
        if js::get_str(&a, "webhook") == name {
            out.push(&a);
        }
    }
    out.into()
}

fn webhook_mode_sample(_this: JsValue, args: js_sys::Array) -> JsValue {
    js::set_str(&js::get(&mjs::store_ref(STORE), "webhookDraft"), "authMode", &js::arg_str(&args, 0));
    mjs::redraw();
    JsValue::UNDEFINED
}

fn webhook_toggle_sample(_this: JsValue, args: js_sys::Array) -> JsValue {
    let name = js::arg_str(&args, 0);
    for w in js_sys::Array::from(&js::get(&mjs::store_ref(STORE), "webhooks")).iter() {
        if js::get_str(&w, "name") == name {
            js::set_bool(&w, "enabled", js::arg_str(&args, 1) == "true");
        }
    }
    mjs::redraw();
    JsValue::UNDEFINED
}

fn webhook_delete_sample(_this: JsValue, args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    let name = js::arg_str(&args, 0);
    let next = if js::get_str(&s, "webhookConfirmDelete") == name { String::new() } else { name };
    js::set_str(&s, "webhookConfirmDelete", &next);
    mjs::redraw();
    JsValue::UNDEFINED
}

fn webhook_dismiss_sample(_this: JsValue, _args: js_sys::Array) -> JsValue {
    js::set(&mjs::store_ref(STORE), "webhookSecret", &js::obj().into());
    mjs::redraw();
    JsValue::UNDEFINED
}

const SAMPLE_WORKERS: &[(&str, &str, &str, &str, &str, &str, bool)] = &[
    ("planner", "Writes the plan for a change.", "muse:opus", "lab", "map-trifold", "#60a5fa", true),
    ("implementer", "Implements the plan and opens the PR.", "muse:sonnet", "lab", "hammer", "#a78bfa", true),
    ("reviewer", "Reviews the change before merge.", "muse:opus", "", "", "", false),
];

fn sample_worker(row: &(&str, &str, &str, &str, &str, &str, bool)) -> JsValue {
    let (name, description, model, runner, icon, accent, used) = *row;
    let o = js::obj();
    js::set_str(&o, "name", name);
    js::set_str(&o, "description", description);
    js::set_str(&o, "model", model);
    js::set_bool(&o, "modelInherited", name == "reviewer");
    js::set_str(&o, "runner", runner);
    js::set_str(&o, "icon", icon);
    js::set_str(&o, "accentColor", accent);
    js::set_bool(&o, "inBlueprint", used);
    js::set_str(&o, "path", &format!("agents/{name}/agent.md"));
    js::set_str(&o, "prompt", "You do one stage of the blueprint at a time.");
    o.into()
}

fn sample_workers() -> JsValue {
    let out = js_sys::Array::new();
    for row in SAMPLE_WORKERS {
        out.push(&sample_worker(row));
    }
    out.into()
}

fn worker_draft_of(row: &JsValue) -> JsValue {
    let d = js::obj();
    for key in ["name", "description", "runner", "icon", "accentColor", "prompt", "path"] {
        js::set_str(&d, key, &js::get_str(row, key));
    }
    js::set_str(&d, "original", &js::get_str(row, "name"));
    let inherited = js::get_bool(row, "modelInherited");
    js::set_str(&d, "model", &if inherited { String::new() } else { js::get_str(row, "model") });
    js::set_str(&d, "inheritedModel", &if inherited { js::get_str(row, "model") } else { String::new() });
    d.into()
}

fn worker_edit_sample(_this: JsValue, args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    let name = js::arg_str(&args, 0);
    for row in js_sys::Array::from(&js::get(&s, "workerDefs")).iter() {
        if js::get_str(&row, "name") == name {
            js::set(&s, "workerDraft", &worker_draft_of(&row));
        }
    }
    js::set_bool(&s, "workerFormOpen", true);
    js::set_bool(&s, "workerConfirmDelete", false);
    mjs::redraw();
    JsValue::UNDEFINED
}

fn worker_new_sample(_this: JsValue, _args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    js::set(&s, "workerDraft", &worker_draft_of(&js::obj().into()));
    js::set_bool(&s, "workerFormOpen", true);
    js::set_bool(&s, "workerConfirmDelete", false);
    mjs::redraw();
    JsValue::UNDEFINED
}

fn worker_save_sample(_this: JsValue, _args: js_sys::Array) -> JsValue {
    crate::components::form_toolbar::saved_flash("workerDraft");
    JsValue::UNDEFINED
}

fn agent_select_sample(_this: JsValue, args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    js::set_str(&s, "editing", &js::arg_str(&args, 0));
    js::set_bool(&s, "open", true);
    mjs::redraw();
    JsValue::UNDEFINED
}

fn agent_new_sample(_this: JsValue, _args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    js::set_str(&s, "editing", "");
    js::set_bool(&s, "open", true);
    mjs::redraw();
    JsValue::UNDEFINED
}

fn run_detail_sample() -> JsValue {
    let base = js_sys::Date::now() - 95_000.0;
    let iso = |offset: f64| js_sys::Date::new(&JsValue::from_f64(base + offset)).to_iso_string().as_string().unwrap_or_default();
    let timeline = js_sys::Array::new();
    let visits: &[(&str, &str, &str, f64, f64, f64, &str, &str)] = &[
        ("triage", "triage", "foreman", 1.0, 0.0, 6_000.0, "success", ""),
        ("plan", "delivery/plan", "planner", 1.0, 7_000.0, 21_000.0, "success", "s-plan"),
        ("implement", "delivery/implement", "implementer", 1.0, 22_000.0, 48_000.0, "failure", "s-impl-1"),
        ("implement", "delivery/implement", "implementer", 2.0, 50_000.0, 78_000.0, "success", "s-impl-2"),
        ("review", "delivery/review", "reviewer", 1.0, 80_000.0, -1.0, "running", "s-review"),
    ];
    for (stage, path, worker, visit, start, end, state, session) in visits {
        let v = js::obj();
        js::set_str(&v, "stage", stage);
        js::set_str(&v, "path", path);
        js::set_str(&v, "worker", worker);
        js::set_num(&v, "visit", *visit);
        js::set_bool(&v, "scope", false);
        js::set_str(&v, "start", &iso(*start));
        js::set(&v, "end", &if *end < 0.0 { JsValue::NULL } else { JsValue::from_str(&iso(*end)) });
        js::set_str(&v, "state", state);
        js::set(&v, "session", &if session.is_empty() { JsValue::NULL } else { JsValue::from_str(session) });
        timeline.push(&v.into());
    }
    let tasks = js_sys::Array::new();
    for (id, state) in [(1.0, "success"), (2.0, "blocked")] {
        let t = js::obj();
        js::set_num(&t, "id", id);
        js::set_str(&t, "state", state);
        tasks.push(&t);
    }
    let run = js::obj();
    js::set_num(&run, "id", 61.0);
    js::set_num(&run, "number", 22.0);
    js::set_str(&run, "title", "Ship the run-session view");
    js::set_str(&run, "state", "running");
    js::set_str(&run, "sessionId", "samples");
    js::set(&run, "endedAt", &JsValue::NULL);
    let pr = js::obj();
    js::set_str(&pr, "repo", "acme/api-service");
    js::set_num(&pr, "number", 412.0);
    js::set_str(&pr, "title", "Run-session view");
    js::set_str(&pr, "state", "open");
    let prs = js_sys::Array::new();
    prs.push(&pr.into());
    let artifacts = js::obj();
    js::set(&artifacts, "prs", &prs.into());
    js::set(&artifacts, "sessions", &crate::helpers::str_array(&["s-plan", "s-impl-1", "s-impl-2", "s-review"]));
    let meta = js_sys::JSON::parse(
        r#"{"id":61,"factory":"smoke-factory","team":"acme-engineering","definitionSha":"3d768f08f6cc5cce4e327484fb2e23c796e6b509","source":"manual","createdBy":"Alice","coordinator":"foreman","params":{"BRANCH":"feature-rs","MODE":"normal"},"runner":{"name":"lab","image":"alpine-desktop:spacesd","shape":{"vcpus":2,"memoryGb":4}},"harness":"angela","models":[{"model":"muse:opus","inputTokens":21550,"outputTokens":2110,"cost":0.4123},{"model":"muse:sonnet","inputTokens":8800,"outputTokens":930,"cost":0.0412}],"cost":0.4535,"runtimeMs":95000}"#,
    )
    .unwrap_or_else(|_| js::obj().into());
    js::set_str(&meta, "createdAt", &iso(-2_000.0));
    let d = js::obj();
    js::set(&d, "run", &run.into());
    js::set_str(&d, "viewing", "worker");
    js::set(&d, "timeline", &timeline.into());
    js::set(&d, "artifacts", &artifacts.into());
    js::set(&d, "metadata", &meta);
    js::set(&d, "tasks", &tasks.into());
    d.into()
}

fn toggle_run_details_sample(_this: JsValue, _args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    let tab = js::get_str(&s, "runTab");
    js::set_str(&s, "runTab", if tab.is_empty() { "artifacts" } else { "" });
    mjs::redraw();
    JsValue::UNDEFINED
}

fn commit_problems_sample() -> JsValue {
    let out = js_sys::Array::new();
    let p = js::obj();
    js::set_str(&p, "key", "p0");
    js::set_str(&p, "path", "automations/linear-intake/automation.md");
    js::set_str(&p, "message", "stage 'triage' is not in the blueprint");
    out.push(&p.into());
    out.into()
}

const MCPS: &[(&str, &str, bool, bool)] = &[
    (
        "zen",
        "Control the Zen browser through mcp-zen: DOM snapshots, text search, tabs, navigation, screenshots.",
        true,
        false,
    ),
    (
        "computer-use",
        "Native desktop control by observation-scoped targets: DOM + OCR discovery, verified typing, native clicks.",
        false,
        false,
    ),
    ("file-io", "Read and write files under the project root.", false, false),
    (
        "video-transcribe",
        "YouTube subtitles via yt-dlp auto-subtitles (fast, no download, no API key).",
        false,
        true,
    ),
];

fn sample_agent_deps() -> JsValue {
    let agent = |name: &str, description: &str, model: &str, engagement: &str, icon: &str, priority: &str, deps: &[(&str, &[&str], bool)]| {
        let o = js::obj();
        js::set_str(&o, "name", name);
        js::set_str(&o, "description", description);
        js::set_str(&o, "model", model);
        js::set_str(&o, "engagement", engagement);
        js::set_str(&o, "icon", icon);
        js::set_str(&o, "priority", priority);
        let models = js_sys::Array::new();
        for (reference, fallbacks, optional) in deps {
            if fallbacks.is_empty() && !*optional {
                models.push(&JsValue::from_str(reference));
                continue;
            }
            let d = js::obj();
            js::set_str(&d, "ref", reference);
            let fb = js_sys::Array::new();
            for f in *fallbacks {
                fb.push(&JsValue::from_str(f));
            }
            js::set(&d, "fallback", &fb.into());
            js::set_bool(&d, "optional", *optional);
            models.push(&d);
        }
        js::set(&o, "models", &models.into());
        o.into()
    };
    let out = js_sys::Array::new();
    out.push(&agent(
        "scout",
        "an ops engineer who reads deploy logs",
        "local:qwen4-35b-a3b-strata",
        "engaged",
        "robot",
        "normal",
        &[("local:qwen4-35b-a3b-strata", &["openrouter:deepseek"], false)],
    ));
    out.push(&agent(
        "browser",
        "drives the browser to check a page and report back",
        "local:liquid-450m",
        "invoked",
        "globe-hemisphere-west",
        "normal",
        &[
            ("local:liquid-450m", &[], false),
            ("local:paddleocr", &[], false),
            ("local:ternary-bonsai-2.5-q2-mtp", &["openrouter:deepseek"], true),
        ],
    ));
    out.into()
}

fn sample_mcps() -> JsValue {
    let out = js_sys::Array::new();
    for (name, description, connected, disabled) in MCPS {
        let o = js::obj();
        js::set_str(&o, "name", name);
        js::set_str(&o, "description", description);
        js::set(&o, "connected", &JsValue::from_bool(*connected));
        js::set(&o, "disabled", &JsValue::from_bool(*disabled));
        out.push(&o);
    }
    out.into()
}

fn sample_tool_acl() -> JsValue {
    let acl = js::obj();
    js::set_str(&acl, "chat__sessions_list", "always");
    js::set_str(&acl, "sandbox__bash", "ask");
    acl.into()
}

fn sample_tool_groups() -> JsValue {
    let groups = js_sys::Array::new();
    let rows: &[(&str, &[(&str, &str, &str)])] = &[
        (
            "chat",
            &[
                (
                    "chat__sessions_list",
                    "List the conversations in this workspace, with their metadata: id, title, project, agent, model, status, turn count and context window cap.",
                    r#"{"type":"object","properties":{"query":{"type":"string","description":"optional substring to filter titles/ids by"}}}"#,
                ),
                (
                    "chat__sessions_prompt",
                    "Send a prompt into another conversation. The target agent replies there; this turn does not wait for it.",
                    r#"{"type":"object","properties":{"sessionId":{"type":"string","description":"the conversation to prompt"},"content":{"type":"string","description":"the prompt text"}},"required":["sessionId","content"]}"#,
                ),
            ],
        ),
        (
            "sandbox",
            &[(
                "sandbox__bash",
                "Run a shell command inside the active sandbox. Returns combined stdout and stderr.",
                r#"{"type":"object","properties":{"command":{"type":"string"},"cwd":{"type":"string","description":"working directory; defaults to /work"},"timeout":{"type":"integer","description":"seconds"}},"required":["command"]}"#,
            )],
        ),
        (
            "file-io",
            &[(
                "file_io__read_file",
                "Read a file from the project. Text comes back as text; images come back as a picture the model can see.",
                r#"{"type":"object","properties":{"path":{"type":"string"},"offset":{"type":"integer"},"limit":{"type":"integer"}},"required":["path"]}"#,
            )],
        ),
    ];
    for (group, tools) in rows {
        let g = js::obj();
        js::set_str(&g, "group", group);
        let list = js_sys::Array::new();
        for (name, description, params) in *tools {
            let t = js::obj();
            js::set_str(&t, "name", name);
            js::set_str(&t, "description", description);
            js::set(&t, "params", &js_sys::JSON::parse(params).unwrap_or(JsValue::NULL));
            list.push(&t);
        }
        js::set(&g, "tools", &list.into());
        groups.push(&g);
    }
    let out: JsValue = groups.into();
    crate::components::tool_access::prepare(&out);
    out
}

fn toggle_mcp_sample(_this: JsValue, args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    let name = js::arg_str(&args, 0);
    let next = js_sys::Array::new();
    for row in js_sys::Array::from(&js::get(&s, "mcps")).iter() {
        let row = row.clone();
        if js::get_str(&row, "name") == name {
            js::set_bool(&row, "connected", !js::get_bool(&row, "connected"));
        }
        next.push(&row);
    }
    js::set(&s, "mcps", &next.into());
    mjs::redraw();
    JsValue::UNDEFINED
}

const PROJECTS: &[(&str, &str, &str, &str)] = &[
    ("psicom/chat", "psicom/chat", "brackets-angle", ""),
    ("psicom/sbox", "psicom/sbox", "brackets-angle", ""),
    ("scratch", "scratch", "brackets-angle", ""),
];

const REPOS: &[(&str, &str, &str, &str)] = &[
    ("r-chat", "chat", "folder-open", "main"),
    ("r-angela", "angela-rs", "folder-open", "rust"),
];

const WORKTREES: &[(&str, &str, &str, &str)] = &[
    ("wt-onboarding", "onboarding-flow", "git-fork", "psicom/chat"),
    ("wt-billing", "billing-replay", "git-fork", "psicom/chat"),
];

const BRANCHES: &[(&str, &str, &str, &str)] = &[
    ("br-chat-main", "main", "git-branch", "psicom/chat"),
    ("br-chat-sbox", "sbox-a", "git-branch", "psicom/chat"),
    ("br-angela-main", "main", "git-branch", "angela-rs"),
    ("br-angela-rust", "rust", "git-branch", "angela-rs"),
    ("br-agl-rust", "rust", "git-branch", "agl-rs"),
];

fn create_target(_this: JsValue, args: js_sys::Array) -> JsValue {
    js::call(
        &mjs::store_ref("tform"),
        "openCreate",
        &[
            JsValue::from_str(&js::arg_str(&args, 0)),
            JsValue::from_str(STORE),
        ],
    );
    JsValue::UNDEFINED
}

fn edit_target(_this: JsValue, args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    js::set_str(&s, "sboxConfirmId", "");
    js::set_str(&s, "sboxError", "");
    js::call(
        &mjs::store_ref("tform"),
        "openEdit",
        &[
            JsValue::from_str(&js::arg_str(&args, 0)),
            JsValue::from_str(&js::arg_str(&args, 1)),
            JsValue::from_str(STORE),
        ],
    );
    JsValue::UNDEFINED
}

fn drop_session(_this: JsValue, args: js_sys::Array) -> JsValue {
    let ids: Vec<String> = match js::arg(&args, 0).dyn_into::<js_sys::Array>() {
        Ok(a) => a.iter().filter_map(|v| v.as_string()).filter(|s| !s.is_empty()).collect(),
        Err(_) => {
            let one = js::arg_str(&args, 0);
            if one.is_empty() { Vec::new() } else { vec![one] }
        }
    };
    let project = js::arg_str(&args, 1);
    if ids.is_empty() {
        return JsValue::UNDEFINED;
    }
    let sessions = js_sys::Array::from(&js::get(&mjs::store_ref(STORE), "sessions"));
    for row in sessions.iter() {
        if ids.iter().any(|id| id == &js::get_str(&row, "id")) {
            js::set_str(&row, "project", &project);
        }
    }
    mjs::redraw();
    JsValue::UNDEFINED
}

fn pick_target(_this: JsValue, args: js_sys::Array) -> JsValue {
    let field = match js::arg_str(&args, 0).as_str() {
        "project" => "projectId",
        "worktree" => "worktreeId",
        "branch" => "branchId",
        _ => return JsValue::UNDEFINED,
    };
    let s = mjs::store_ref(STORE);
    js::set_str(&s, field, &js::arg_str(&args, 1));
    js::call(&mjs::store_ref("picker"), "close", &[]);
    mjs::redraw();
    JsValue::UNDEFINED
}

fn pick_browser_sandbox(_this: JsValue, args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    js::set_str(&s, "browserSandboxId", &js::arg_str(&args, 0));
    js::call(&mjs::store_ref("picker"), "close", &[]);
    mjs::redraw();
    JsValue::UNDEFINED
}

fn toggle_browser_collapsed(_this: JsValue, _args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    js::set_bool(&s, "browserCollapsed", !js::get_bool(&s, "browserCollapsed"));
    mjs::redraw();
    JsValue::UNDEFINED
}

fn browser_rows() -> JsValue {
    let rows = js_sys::Array::new();
    for id in ["sbox-sample-1", "sbox-sample-2"] {
        let r = js::obj();
        js::set_str(&r, "id", id);
        js::set_str(&r, "name", id);
        js::set_str(&r, "icon", "desktop");
        js::set_str(&r, "hint", "ready");
        rows.push(&r);
    }
    rows.into()
}

fn save_target_sample(_this: JsValue, args: js_sys::Array) -> JsValue {
    let action = js::arg_str(&args, 0);
    let payload = args.get(1);
    let host = mjs::store_ref(STORE);
    if action == "sandbox-remove" {
        let id = js::get_str(&payload, "id");
        let rows = js_sys::Array::new();
        for row in js_sys::Array::from(&js::get(&host, "sandboxes")).iter() {
            if js::get_str(&row, "id") != id { rows.push(&row); }
        }
        let rows_js: JsValue = rows.into();
        js::set(&host, "sandboxes", &rows_js);
        js::set(
            &host,
            "sandboxGroups",
            &crate::components::sandboxes_menu::group_rows(&rows_js),
        );
        js::set_bool(&mjs::store_ref("tform"), "open", false);
    } else if action == "automation-save" {
        let id = js::get_str(&payload, "id");
        let id = if id.trim().is_empty() { "a-sample-created" } else { &id };
        let rows = js_sys::Array::from(&js::get(&host, "automations"));
        let mut replaced = false;
        for row in rows.iter() {
            if js::get_str(&row, "id") == id {
                for key in ["name", "cron", "prompt", "agent", "model", "timeoutMin"] {
                    let v = js::get(&payload, key);
                    if !v.is_undefined() { js::set(&row, key, &v); }
                }
                let enabled = js::get(&payload, "enabled");
                if !enabled.is_undefined() { js::set_bool(&row, "enabled", enabled.as_bool().unwrap_or(true)); }
                replaced = true;
            }
        }
        if !replaced {
            let o = js::obj();
            js::set_str(&o, "id", id);
            for key in ["name", "cron", "prompt", "agent", "model"] {
                js::set_str(&o, key, &js::get_str(&payload, key));
            }
            let timeout = js::get(&payload, "timeoutMin");
            js::set(&o, "timeoutMin", &if timeout.is_undefined() { JsValue::from_f64(60.0) } else { timeout });
            js::set_bool(&o, "enabled", js::get(&payload, "enabled").as_bool().unwrap_or(true));
            rows.push(&o.into());
        }
        js::set(&host, "automations", &rows.into());
        js::set_bool(&mjs::store_ref("tform"), "open", false);
    } else if action == "automation-remove" {
        let id = js::get_str(&payload, "id");
        let rows = js_sys::Array::new();
        for row in js_sys::Array::from(&js::get(&host, "automations")).iter() {
            if js::get_str(&row, "id") != id { rows.push(&row); }
        }
        js::set(&host, "automations", &rows.into());
        js::set_bool(&mjs::store_ref("tform"), "open", false);
    } else if action == "automation-toggle" {
        let id = js::get_str(&payload, "id");
        let enabled = js::get(&payload, "enabled").as_bool().unwrap_or(true);
        for row in js_sys::Array::from(&js::get(&host, "automations")).iter() {
            if js::get_str(&row, "id") == id { js::set_bool(&row, "enabled", enabled); }
        }
    }
    JsValue::UNDEFINED
}

fn chat_rows(_this: JsValue, _args: js_sys::Array) -> JsValue {
    crate::components::live::chat_rows_of(&js::get(&mjs::store_ref(STORE), "sessions"))
}

fn open_session(_this: JsValue, args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    let id = js::arg_str(&args, 0);
    if js::get_str(&s, "activeId") != id { crate::components::composer::reset_history(&s); }
    let preview = js::get_str(&s, "previewId");
    if !preview.is_empty() && preview != id && js::get_str(&s, "activeId") == preview {
        let tabs = js_sys::Array::new();
        for row in js_sys::Array::from(&js::get(&s, "tabs")).iter() {
            if js::get_str(&row, "id") != preview { tabs.push(&row); }
        }
        js::set(&s, "tabs", &tabs.into());
        js::set_str(&s, "previewId", "");
    }
    js::set_str(&s, "activeId", &id);
    mjs::redraw();
    JsValue::UNDEFINED
}

fn history_move(_this: JsValue, args: js_sys::Array) -> JsValue {
    crate::components::composer::history_move(&mjs::store_ref(STORE), args)
}

fn sample_tree() -> JsValue {
    let nodes = js_sys::Array::new();
    for (id, parent, role, content) in [
        ("zero", "", "", "Session started"),
        ("one", "zero", "user", "Hi"),
        ("two", "one", "assistant", "How can I help?"),
        ("three", "two", "user", "What is the status?"),
        ("four", "three", "assistant", "Here is the current status."),
        ("five", "two", "user", "Show me another approach."),
        ("six", "five", "assistant", "Here is another approach."),
    ] {
        let n = js::obj();
        js::set_str(&n, "id", id); js::set_str(&n, "parentId", parent);
        js::set_str(&n, "kind", if role.is_empty() { "system" } else { "context_window" });
        js::set_str(&n, "role", role); js::set_str(&n, "content", content);
        nodes.push(&n);
    }
    crate::components::history_tree::flatten(&nodes, "four")
}

fn tree_close(_this: JsValue, _args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    js::set_bool(&s, "treeOpen", false); js::set_num(&s, "treeEscapeAt", 0.0);
    mjs::redraw(); crate::components::history_tree::focus_composer(); JsValue::UNDEFINED
}

fn tree_escape(_this: JsValue, args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    let e = js::arg(&args, 0);
    if js::get_bool(&e, "repeat") { return JsValue::UNDEFINED; }
    if js::get_bool(&s, "treeOpen") { return tree_close(JsValue::UNDEFINED, js_sys::Array::new()); }
    let now = js_sys::Date::now();
    let previous = js::get(&s, "treeEscapeAt").as_f64().unwrap_or(0.0);
    js::set_num(&s, "treeEscapeAt", now);
    if previous > 0.0 && now - previous <= 750.0 {
        js::call(&e, "preventDefault", &[]);
        js::set(&s, "treeRows", &sample_tree());
        js::set_num(&s, "treeIndex", 4.0);
        js::set_bool(&s, "treeOpen", true);
        js::set_num(&s, "treeEscapeAt", 0.0);
        mjs::redraw();
    }
    JsValue::UNDEFINED
}

fn tree_reset_escape(_this: JsValue, _args: js_sys::Array) -> JsValue {
    js::set_num(&mjs::store_ref(STORE), "treeEscapeAt", 0.0);
    JsValue::UNDEFINED
}

fn tree_select(_this: JsValue, args: js_sys::Array) -> JsValue {
    crate::components::history_tree::select(&mjs::store_ref(STORE), js::arg_num(&args, 0, 0.0) as i64);
    JsValue::UNDEFINED
}
fn tree_move(_this: JsValue, args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    let i = js::get(&s, "treeIndex").as_f64().unwrap_or(0.0) as i64;
    crate::components::history_tree::select(&s, i + js::arg_num(&args, 0, 0.0) as i64);
    JsValue::UNDEFINED
}
fn tree_choose(_this: JsValue, args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    js::set_str(&s, "cursor", &js::arg_str(&args, 0));
    tree_close(JsValue::UNDEFINED, js_sys::Array::new())
}
fn tree_choose_selected(_this: JsValue, _args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    let rows = js_sys::Array::from(&js::get(&s, "treeRows"));
    let i = js::get(&s, "treeIndex").as_f64().unwrap_or(0.0) as u32;
    let args = js_sys::Array::new(); args.push(&JsValue::from_str(&js::get_str(&rows.get(i), "id")));
    tree_choose(JsValue::UNDEFINED, args)
}

fn draft_input(_this: JsValue, args: js_sys::Array) -> JsValue {
    crate::components::composer::draft_input(&mjs::store_ref(STORE), args)
}

fn send_sample(_this: JsValue, _args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    let text = js::get_str(&s, "draft");
    if !text.trim().is_empty() {
        let rows = js_sys::Array::from(&js::get(&s, "messages"));
        let row = js::obj();
        js::set_str(&row, "kind", "user");
        js::set_str(&row, "text", text.trim());
        js::set_str(&row, "id", &format!("sample-user-{}", rows.length()));
        rows.push(&row);
        js::set(&s, "messages", &rows.into());
        crate::components::composer::reset_history(&s);
        js::set_str(&s, "draft", "");
        mjs::redraw();
    }
    JsValue::UNDEFINED
}

fn preview_session(_this: JsValue, args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    let id = js::arg_str(&args, 0);
    let tabs = js_sys::Array::from(&js::get(&s, "tabs"));
    if !tabs.iter().any(|row| js::get_str(&row, "id") == id) {
        let preview = js::get_str(&s, "previewId");
        let next = js_sys::Array::new();
        let session = js_sys::Array::from(&js::get(&s, "sessions"))
            .iter().find(|row| js::get_str(row, "id") == id);
        if let Some(session) = session {
            let mut replaced = false;
            for row in tabs.iter() {
                if !preview.is_empty() && js::get_str(&row, "id") == preview {
                    next.push(&session);
                    replaced = true;
                } else { next.push(&row); }
            }
            if !replaced { next.push(&session); }
            js::set(&s, "tabs", &next.into());
            js::set_str(&s, "previewId", &id);
        }
    }
    open_session(JsValue::UNDEFINED, args)
}

fn pin_tab(_this: JsValue, args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    if js::get_str(&s, "previewId") == js::arg_str(&args, 0) {
        js::set_str(&s, "previewId", "");
        mjs::redraw();
    }
    JsValue::UNDEFINED
}

fn close_tab(_this: JsValue, args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    let id = js::arg_str(&args, 0);
    let tabs = js_sys::Array::new();
    for row in js_sys::Array::from(&js::get(&s, "tabs")).iter() {
        if js::get_str(&row, "id") != id { tabs.push(&row); }
    }
    if js::get_str(&s, "previewId") == id { js::set_str(&s, "previewId", ""); }
    if js::get_str(&s, "activeId") == id {
        js::set_str(&s, "activeId", &js::get_str(&tabs.get(0), "id"));
    }
    js::set(&s, "tabs", &tabs.into());
    mjs::redraw();
    JsValue::UNDEFINED
}

fn flatten(rows: &JsValue, out: &mut Vec<JsValue>) {
    for r in js_sys::Array::from(rows).iter() {
        out.push(r.clone());
        let kids = js::get(&r, "rows");
        if js_sys::Array::is_array(&kids) {
            flatten(&kids, out);
        }
    }
}

fn row_of(_this: JsValue, args: js_sys::Array) -> JsValue {
    let want = js::arg_str(&args, 0);
    let s = mjs::store_ref(STORE);
    let mut all: Vec<JsValue> = Vec::new();
    flatten(&js::get(&s, "messages"), &mut all);
    for r in &all {
        if js::get_str(r, "id") == want {
            return r.clone();
        }
    }
    for r in &all {
        if js::get_str(r, "kind") == want {
            return r.clone();
        }
    }
    js::obj().into()
}

fn decide_approval(_this: JsValue, args: js_sys::Array) -> JsValue {
    let id = js::arg_str(&args, 0);
    let verdict = js::arg_str(&args, 1);
    let rows = js_sys::Array::from(&js::get(&mjs::store_ref(STORE), "messages"));
    for i in 0..rows.length() {
        let r = rows.get(i);
        if js::get_str(&r, "id") == id {
            js::set_str(&r, "status", &verdict);
            js::set_bool(&r, "expanded", false);
        }
    }
    mjs::redraw();
    JsValue::UNDEFINED
}

fn toggle_card(_this: JsValue, args: js_sys::Array) -> JsValue {
    let id = js::arg_str(&args, 0);
    let s = mjs::store_ref(STORE);
    if let Some(row) = crate::components::session::find_row(&js::get(&s, "messages"), &id) {
        crate::components::session::toggle_row(&row);
    }
    mjs::redraw();
    JsValue::UNDEFINED
}

fn thread_edge(_this: JsValue, args: js_sys::Array) -> JsValue {
    let pr = js::get(&mjs::store_ref(STORE), "prSample");
    JsValue::from_str(&crate::components::vcs::thread_edges(&pr, &js::arg_str(&args, 0), js::arg_num(&args, 1, 0.0)))
}

fn accent_of(_this: JsValue, args: js_sys::Array) -> JsValue {
    let found = js::get_str(
        &js::get(&mjs::store_ref(STORE), "accents"),
        &js::arg_str(&args, 0),
    );
    JsValue::from_str(if found.is_empty() {
        crate::components::agents::DEFAULT_ACCENT
    } else {
        &found
    })
}

fn icon_of(_this: JsValue, args: js_sys::Array) -> JsValue {
    let found = js::get_str(
        &js::get(&mjs::store_ref(STORE), "icons"),
        &js::arg_str(&args, 0),
    );
    JsValue::from_str(if found.is_empty() {
        crate::components::agents::DEFAULT_ICON
    } else {
        &found
    })
}

fn toggle_notifications(this: JsValue, _args: js_sys::Array) -> JsValue {
    js::set_bool(&this, "notifyEnabled", !js::get_bool(&this, "notifyEnabled"));
    JsValue::UNDEFINED
}

fn mark_session_read(this: JsValue, args: js_sys::Array) -> JsValue {
    let id = js::arg_str(&args, 0);
    let old = js_sys::Array::from(&js::get(&this, "unreadSessions"));
    let next = js_sys::Array::new();
    for row in old.iter() { if row.as_string().as_deref() != Some(&id) { next.push(&row); } }
    if old.length() != next.length() { js::set(&this, "unreadSessions", &next.into()); }
    JsValue::UNDEFINED
}

fn inert(_this: JsValue, _args: js_sys::Array) -> JsValue {
    JsValue::UNDEFINED
}

fn ask_delete(_this: JsValue, _args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    let ids = js_sys::Array::new();
    for row in js_sys::Array::from(&js::get(&s, "sessions")).iter().take(3) {
        let id = js::get_str(&row, "id");
        if !id.is_empty() {
            ids.push(&JsValue::from_str(&id));
        }
    }
    let prompt = mjs::store_ref("confirmDelete");
    js::call(&prompt, "prompt", &[ids.into()]);
    JsValue::UNDEFINED
}

fn refresh_stream(this: JsValue, args: js_sys::Array) -> JsValue {
    let answer = crate::helpers::markdown_to_html(&js::get_str(&this, "streamText"));
    let reasoning = crate::helpers::markdown_to_html(&js::get_str(&this, "streamReasoning"));
    crate::components::session::refresh_stream_nodes(&js::arg(&args, 0), &answer, &reasoning);
    JsValue::UNDEFINED
}

pub fn register() {
    let accents = js::obj();
    js::set_str(&accents, "fish", "#38bdf8");
    js::set_str(&accents, "joker", "#be5cff");
    let icons = js::obj();
    js::set_str(&icons, "fish", "fish");
    js::set_str(&icons, "joker", "mask-happy");

    let others = js_sys::Array::new();
    for (i, (handle, icon, accent)) in
        [("fish", "fish", "#38bdf8"), ("joker", "mask-happy", "#be5cff")]
            .iter()
            .enumerate()
    {
        let seat = js::obj();
        js::set_num(&seat, "id", (i + 1) as f64);
        js::set_str(&seat, "handle", handle);
        js::set_str(&seat, "icon", icon);
        js::set_str(&seat, "accentColor", accent);
        js::set_bool(&seat, "active", true);
        others.push(&seat);
    }

    let metrics = crate::helpers::metrics_html(&crate::helpers::SessionMetrics {
        tok_per_sec: 42.0,
        duration_ms: 3100.0,
        input_tokens: 1761.0,
        output_tokens: 214.0,
        bytes: 9400.0,
    });

    let session = js::obj();
    js::set_num(&session, "contextWindow", 200000.0);
    js::set_str(&session, "id", "s-1");
    js::set_str(&session, "title", "darkmarch run");
    js::set_str(&session, "purpose", "two features, two worktrees, no stepping on toes");
    js::set_str(&session, "notes", "the guide's sample; inert");
    js::set_str(&session, "routing", "everyone");
    js::set_num(&session, "memoryHigh", 67108864.0);
    js::set_str(&session, "workspaceRoot", "/home/Bob/src/vibe-arcade");
    let worktree = js::obj();
    js::set_str(&worktree, "repoId", "r-sample");
    js::set_str(&worktree, "repoName", "vibe-arcade");
    js::set_str(&worktree, "branch", "chat/1a2b3c4d");
    js::set_str(&worktree, "path", "/home/Bob/.angela/worktrees/vibe-arcade/chat-1a2b3c4d-0b82d9328e39ec99");
    js::set_str(&worktree, "branchPattern", "chat/{{hex}}");
    js::set_str(&worktree, "pathPattern", "{{parent}}/{{repo}}/{{prefix}}-{{hash}}");
    js::set_bool(&worktree, "provisioned", true);
    js::set(&session, "worktree", &worktree);
    let sample_sessions = sessions();
    let initial_tabs = js_sys::Array::new();
    let all = js_sys::Array::from(&sample_sessions);
    initial_tabs.push(&all.get(0));
    initial_tabs.push(&all.get(1));

    let sample_messages = messages();
    let mut d = Def::new().named("store samples");
    d
        .val("messages", &sample_messages)
        .val("runtime", &js_sys::JSON::parse(r#"{"state":{"queue":{"waiting":2,"per_model_waiting":{"local:sample":2}}}}"#).unwrap())
        .val("window", &sample_messages)
        .val("queue", &queue_sample())
        .val("threads", &js_sys::Array::new().into())
        .val("approvals", &js_sys::Array::new().into())
        .val("session", &session.into())
        .val("accents", &accents.into())
        .val("icons", &icons.into())
        .val("sandboxes", &sandbox_rows())
        .val("browserSandboxes", &browser_rows())
        .val("stageActivities", &js::obj().into())
        .bool("browserCollapsed", true)
        .str("browserSandboxId", "sbox-sample-1")
        .str("color", "#a78bfa")
        .str("browserViewerUrl", "")
        .bool("viewerFetching", false)
        .val("sandboxGroups", &crate::components::sandboxes_menu::group_rows(&sandbox_rows()))
        .val("sandboxOpen", &js::obj().into())
        .str("sboxConfirmId", "")
        .str("sboxError", "")
        .val("automations", &sample_automations())
        .val("scorersSample", &scorers_sample())
        .val("scorerSample", &scorer_sample())
        .val("suggestionsSample", &suggestions_sample())
        .val("suggestionCounts", &suggestion_counts())
        .val("suitesSample", &suites_sample())
        .val("suiteSample", &suite_sample())
        .val("metricsSample", &metrics_sample())
        .val("runnersSample", &runners_sample())
        .val("teams", &scope_teams())
        .str("team", "acme-engineering")
        .str("slug", "smoke-tests")
        .str("section", "runs")
        .str("filter", "")
        .bool("open", true)
        .method("scopeRows", scope_rows)
        .method("scopeRows", scope_rows)
        .method("pick", scope_pick_sample)
        .method("toggle", scope_toggle_sample)
        .method("search", scope_search_sample)
        .method("go", scope_go_sample)
        .method("route", scope_route_sample)
        .val("definitionFiles", &definition_files())
        .val("definitionFilesGroups", &definition_files_groups())
        .val("definitionFile", &definition_file_sample())
        .str("definitionFilePath", "factory.yaml")
        .num("definitionPending", 2.0)
        .str("definitionHead", "5216063")
        .str("pathDraft", "/srv/factories/smoke-factory")
        .str("pathError", "")
        .bool("commitOpen", true)
        .str("commitMessage", "")
        .bool("commitPush", false)
        .bool("commitBusy", false)
        .str("commitResult", "Not committed: the definition has 1 problem")
        .val("commitProblems", &commit_problems_sample())
        .bool("discardConfirm", false)
        .method("loadFiles", inert)
        .method("setPath", inert)
        .method("openFile", definition_open_sample)
        .method("onEditorInput", definition_input_sample)
        .method("lineNumbers", definition_line_numbers)
        .method("openCommit", |_, _| { js::set_bool(&mjs::store_ref(STORE), "commitOpen", true); mjs::redraw(); JsValue::UNDEFINED })
        .method("closeCommit", |_, _| { js::set_bool(&mjs::store_ref(STORE), "commitOpen", false); mjs::redraw(); JsValue::UNDEFINED })
        .method("setCommitMessage", |_, a| set_from_arg("commitMessage", &a))
        .method("setCommitPush", |_, a| set_from_arg("commitPush", &a))
        .method("commitDefinition", inert)
        .method("discardDefinition", |_, _| flip("discardConfirm"))
        .method("cancelDiscard", |_, _| { js::set_bool(&mjs::store_ref(STORE), "discardConfirm", false); mjs::redraw(); JsValue::UNDEFINED })
        .str("metricTab", "spend")
        .str("metricRange", "90d")
        .method("setMetricTab", metrics_tab_sample)
        .method("setMetricRange", metrics_range_sample)
        .method("metricsSampleStack", metrics_sample_stack)
        .method("metricsSampleChart", metrics_sample_chart)
        .method("openSuite", suite_open_sample)
        .method("closeSuite", suite_close_sample)
        .method("runSuite", inert)
        .method("resultRows", suite_result_rows)
        .method("suiteSampleChart", suite_sample_chart)
        .str("suggestionTab", "review")
        .method("suggestionRows", suggestion_rows_sample)
        .method("setSuggestionTab", suggestion_tab_sample)
        .method("setSuggestion", suggestion_set_sample)
        .method("runSelfImprovement", inert)
        .method("openScorer", scorer_sample_open)
        .method("closeScorer", scorer_sample_close)
        .method("scoreRun", inert)
        .method("scorerSampleChart", scorer_sample_chart)
        .val("automationDraft", &automation_draft())
        .bool("automationFormOpen", true)
        .bool("automationConfirmDelete", false)
        .bool("automationBusy", false)
        .str("automationError", "")
        .str("automationEvent", "")
        .str("automationRunStatus", "ci-failure started run 42")
        .str("automationRunId", "42")
        .method("loadAutomations", inert)
        .method("editAutomation", automation_edit_sample)
        .method("newAutomation", automation_new_sample)
        .method("saveAutomation", automation_save_sample)
        .method("deleteAutomation", delete_automation_sample)
        .method("toggleAutomation", toggle_automation_sample)
        .method("toggleDraftEnabled", toggle_draft_enabled_sample)
        .method("runAutomation", run_automation_sample)
        .method("runDraftAutomation", run_automation_sample)
        .method("cronDescriptionOf", cron_description_of_sample)
        .method("cronNextOf", cron_next_of_sample)
        .method("automationStageItems", automation_stage_items_sample)
        .method("automationWorkerItems", automation_worker_items_sample)
        .method("automationWebhookItems", automation_webhook_items_sample)
        .method("pickAutomationField", pick_automation_field_sample)
        .method("addAutomationParam", add_param_sample)
        .method("removeAutomationParam", remove_param_sample)
        .val("webhooks", &sample_webhooks())
        .val("webhookDraft", &webhook_draft_sample())
        .bool("webhookFormOpen", true)
        .str("webhookError", "")
        .val("webhookSecret", &webhook_secret_sample())
        .str("webhookConfirmDelete", "")
        .val("webhookDeliveries", &sample_deliveries())
        .method("loadWebhooks", inert)
        .method("newWebhook", |_, _| flip("webhookFormOpen"))
        .method("setWebhookMode", webhook_mode_sample)
        .method("editWebhook", inert)
        .method("saveWebhook", inert)
        .method("flipWebhookEnabled", webhook_enabled_sample)
        .method("webhookAutomations", webhook_automations_sample)
        .method("newAutomationForWebhook", inert)
        .method("copySecret", inert)
        .method("dismissSecret", webhook_dismiss_sample)
        .method("toggleWebhook", webhook_toggle_sample)
        .method("deleteWebhook", webhook_delete_sample)
        .val("pats", &sample_pats())
        .bool("patFormOpen", false)
        .str("patAlias", "")
        .num("patWeeks", 0.0)
        .str("patToken", "")
        .bool("patCopied", false)
        .str("patError", "")
        .method("loadPats", inert)
        .method("newPat", pat_new_sample)
        .method("cancelPat", pat_cancel_sample)
        .method("createPat", pat_create_sample)
        .method("revokePat", pat_revoke_sample)
        .method("copyPat", inert)
        .method("dismissPat", pat_dismiss_sample)
        .val("workerDefs", &sample_workers())
        .val("workerDraft", &worker_draft_of(&sample_worker(&SAMPLE_WORKERS[1])))
        .bool("workerFormOpen", true)
        .bool("workerConfirmDelete", false)
        .str("workerError", "")
        .method("loadWorkers", inert)
        .method("newWorker", worker_new_sample)
        .method("editWorker", worker_edit_sample)
        .method("saveWorker", worker_save_sample)
        .method("deleteWorker", |_, _| flip("workerConfirmDelete"))
        .str("editing", "")
        .method("select", agent_select_sample)
        .method("newAgent", agent_new_sample)
        .val("runDetail", &run_detail_sample())
        .val("runInfo", &crate::components::run_details::view(&run_detail_sample()))
        .str("stageVars", &crate::components::live::stage_vars(&blueprint_sample()))
        .bool("runTimeline", true)
        .str("runTab", "metadata")
        .method("toggleRunTimeline", |_, _| flip("runTimeline"))
        .method("toggleRunDetails", toggle_run_details_sample)
        .method("setRunTab", |_, a| set_from_arg("runTab", &a))
        .method("runTimelineLayout", |_, _| crate::components::run_timeline::layout(&js::get(&mjs::store_ref(STORE), "runDetail")))
        .bool("runPromptOpen", true)
        .str("runPrompt", "")
        .bool("runBusy", false)
        .str("runError", "")
        .method("toggleRunPrompt", |_, _| flip("runPromptOpen"))
        .method("setRunPrompt", |_, a| set_from_arg("runPrompt", &a))
        .method("startRun", inert)
        .method("chatRows", chat_rows)
        .val("mcps", &sample_mcps())
        .str("mcpBusy", "computer-use")
        .val("toolGroups", &sample_tool_groups())
        .val("toolAcl", &sample_tool_acl())
        .bool("toolDescriptions", true)
        .bool("toolParams", false)
        .method("toggleToolAcl", crate::components::tool_access::toggle_acl(STORE))
        .method("toggleToolDescriptions", crate::components::tool_access::toggle_descriptions(STORE))
        .method("toggleToolParams", crate::components::tool_access::toggle_params(STORE))
        .str("activeProject", "")
        .val("projects", &targets(PROJECTS))
        .val("worktrees", &targets(WORKTREES))
        .val("repos", &targets(REPOS))
        .bool("sboxUp", true)
        .val("repoBranches", &targets(BRANCHES))
        .str("projectId", "psicom/chat")
        .str("worktreeId", "")
        .str("branchId", "br-chat-main")
        .str("activeId", "samples")
        .bool("notifyEnabled", false)
        .val("unreadSessions", &js_sys::Array::new().into())
        .str("model", "muse:opus")
        .val("models", &models())
        .val("sessions", &sample_sessions)
        .val("tabs", &initial_tabs.into())
        .str("previewId", "s-2")
        .bool("compacted", false)
        .bool("treeOpen", false)
        .bool("treeLoading", false)
        .num("treeEscapeAt", 0.0)
        .num("treeIndex", 4.0)
        .val("treeRows", &sample_tree())
        .str("cursor", "four")
        .val("others", &others.clone().into())
        .val("activeOthers", &others.into())
        .str("userName", "Bob")
        .val("agents", &sample_agent_deps())
        .num("agentCount", 2.0)
        .bool("isGroup", true)
        .bool("compacting", false)
        .str("draft", "")
        .str("replyTo", "fish")
        .str("replyToEvent", "a1")
        .num("historyPosition", -1.0)
        .str("historyDraft", "")
        .bool("waiting", false)
        .bool("stopping", false)
        .bool("stopUnconfirmed", false)
        .str("lastMetrics", &metrics)
        .num("promptTokens", 1761.0)
        .num("totalTokens", 1975.0)
        .str("streamText", "")
        .str("streamReasoning", "")
        .str("streamHandle", "")
        .val("streamRow", &crate::components::reasoning_card::stream_row())
        .val("prSample", &pr_sample())
        .val("repoSample", &repo_sample())
        .val("jobSample", &job_sample())
        .val("folders", &inbox_folders_sample())
        .val("items", &inbox_items_sample())
        .str("selectedFolder", "bookmarks")
        .val("itemFilters", &crate::helpers::str_array(&["idle", "running"]))
        .bool("filtersOpen", false)
        .bool("folderOpen", true)
        .bool("folderFormOpen", false)
        .bool("itemFormOpen", false)
        .str("itemEditing", "")
        .bool("confirmDelete", false)
        .bool("confirmFolderDelete", false)
        .bool("tokenShown", false)
        .str("formError", "")
        .str("notice", "")
        .str("formName", "")
        .str("formProject", "")
        .str("formInteraction", "manual")
        .str("formConcurrency", "1")
        .str("formBody", "")
        .str("editBody", "")
        .str("editState", "idle")
        .str("reassignProject", "")
        .val("openFolders", &inbox_sample_open())
        .val("diffFiles", &crate::components::diff_view::parse_json(SAMPLE_DIFF))
        .val("journal", &journal_sample())
        .val("runSample", &run_sample())
        .val("runsSample", &runs_sample())
        .val("blueprintSample", &blueprint_sample())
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
        .method("selectStage", bp_select_sample)
        .method("clearStage", bp_clear_sample)
        .method("setInspectorTab", bp_inspector_tab_sample)
        .method("setStageTab", bp_stage_tab_sample)
        .method("zoomIn", zoom_sample)
        .method("zoomOut", zoom_sample)
        .method("fitGraph", inert)
        .method("wheel", inert)
        .method("panStart", inert)
        .method("panMove", inert)
        .method("panEnd", bp_background_sample)
        .method("bpKey", inert)
        .method("stageNode", bp_stage_node_sample)
        .method("stageRuns", bp_stage_runs_sample)
        .method("stageIncoming", bp_incoming_sample)
        .method("stageOutgoing", bp_outgoing_sample)
        .method("stageTree", bp_tree_sample)
        .method("runGroups", bp_groups_sample)
        .method("workerList", bp_workers_sample)
        .method("runAge", crate::components::live::rel_ago)
        .method("blueprintSampleGraph", bp_graph)
        .method("stageAppearance", stage_appearance)
        .method("workers", workers)
        .str("tab", "all")
                .method("openRunRow", inert)
        .method("openSessionEditor", inert)
        .method("setTab", runs_set_tab)
        .str("kindTab", "all")
        .method("setKindTab", |_, a| {
            let s = mjs::store_ref(STORE);
            js::set_str(&s, "kindTab", &js::arg_str(&a, 0));
            mjs::redraw();
            JsValue::UNDEFINED
        })
        .method("runningRun", runs_running)
        .method("sample", sample_of)
        .method("row", row_of)
        .method("decideApproval", decide_approval)
        .method("openSession", open_session)
        .method("toggleNotifications", toggle_notifications)
        .method("markSessionRead", mark_session_read)
        .method("previewSession", preview_session)
        .method("pinTab", pin_tab)
        .method("deleteSession", inert)
        .method("deleteSessions", inert)
        .method("askDelete", ask_delete)
        .method("closeTab", close_tab)
        .method("newSession", inert)
        .method("newSessionProject", inert)
        .method("refresh", inert)
        .method("toggleCard", toggle_card)
        .method("accentOf", accent_of)
        .method("iconOf", icon_of)
        .method("threadEdge", thread_edge)
        .method("statusParts", crate::components::system_card::status_parts)
        .method("turnEdges", crate::components::session::turn_edges)
        .method("streamEdges", crate::components::session::stream_edges)
        .method("refreshStream", refresh_stream)
        .method("relAgo", crate::components::live::rel_ago)
        .val("asks", &js::obj().into())
        .val("askDrafts", &js::obj().into())
        .method("askView", ask_view_sample)
        .method("taskState", crate::components::live::task_state)
        .method("taskLabel", crate::components::live::task_label)
        .method("askChoose", ask_choose_sample)
        .method("askType", ask_type_sample)
        .method("askSubmit", ask_submit_sample)
        .method("topWait", crate::components::live::top_wait)
        .method("onScroll", inert)
        .method("forkPrompt", inert)
        .method("send", send_sample)
        .method("startReply", crate::components::live::start_reply)
        .method("cancelReply", crate::components::live::cancel_reply)
        .method("cancelDirectReply", crate::components::live::cancel_direct_reply)
        .method("draftInput", draft_input)
        .method("historyMove", history_move)
        .method("treeEscape", tree_escape)
        .method("treeResetEscape", tree_reset_escape)
        .method("treeClose", tree_close)
        .method("treeSelect", tree_select)
        .method("treeMove", tree_move)
        .method("treeChoose", tree_choose)
        .method("treeChooseSelected", tree_choose_selected)
        .method("stop", inert)
        .method("compact", inert)
        .method("toggleThread", inert)
        .method("removeAgent", inert)
        .method("openGroupEditor", crate::components::group_editor::open)
        .method("openTreeFolder", crate::components::group_editor::open_folder)
        .method("dropSession", drop_session)
        .method("loadAgents", inert)
        .method("loadProjects", inert)
        .method("loadTargets", inert)
        .method("loadMcps", inert)
        .method("toggleMcp", toggle_mcp_sample)
        .method("saveTarget", save_target_sample)
        .method("saveProject", inert)
        .method("renameTreeRow", rename_tree_row)
        .method("pickTarget", pick_target)
        .method("dequeue", dequeue_sample)
        .method("pickBrowserSandbox", pick_browser_sandbox)
        .method("toggleBrowserCollapsed", toggle_browser_collapsed)
        .method("loadViewerUrl", inert)
        .method("editTarget", edit_target)
        .method("createTarget", create_target)
        .method("noop", inert)
        .method("toggleSandboxGroup", crate::components::sandboxes_menu::toggle_group)
        .method("sboxRemove", sbox_remove_sample)
        .method("loadFolders", inert)
        .method("loadItems", inert)
        .method("openFolderEdit", inert)
        .method("toggleFolder", crate::components::inbox::toggle_folder)
        .method("toggleItemFilter", crate::components::inbox::toggle_item_filter)
        .method("toggleAllFilters", crate::components::inbox::toggle_all_filters)
        .method("toggleFiltersOpen", crate::components::inbox::toggle_filters_open)
        .method("rows", crate::components::inbox::rows)
        .method("close", crate::components::inbox::close)
        .method("toggleToken", crate::components::inbox::toggle_token)
        .method("copyToken", crate::components::inbox::copy_token)
        .method("plus", inert)
        .method("openCreate", inert)
        .method("openItemForm", inert)
        .method("toggleItemEdit", inert)
        .method("saveFolder", inert)
        .method("saveItem", inert)
        .method("saveItemUpdate", inert)
        .method("deleteItem", inert)
        .method("deleteFolder", inert)
        .method("rotateToken", inert)
        .method("saveFolderSettings", inert)
        .method("setInteraction", inert)
        .method("setFormProject", inert)
        .method("setEditingState", inert)
        .method("setReassignProject", inert)
        .method("tokenDisplay", crate::components::inbox::token_display)
        .method("setConcurrency", inert)
        .method("assignProject", inert)
        .method("playItem", inert);
    mjs::store(STORE, &d.finish());
}

fn sbox_remove_sample(_this: JsValue, args: js_sys::Array) -> JsValue {
    let id = js::arg_str(&args, 0);
    if id.is_empty() {
        return JsValue::UNDEFINED;
    }
    let s = mjs::store_ref(STORE);
    if js::get_str(&s, "sboxConfirmId") != id {
        crate::components::sandboxes_menu::arm_row(STORE, &id);
        return JsValue::UNDEFINED;
    }
    js::set_str(&s, "sboxConfirmId", "");
    js::set_str(&s, "sboxError", "");
    let rows = js_sys::Array::new();
    for row in js_sys::Array::from(&js::get(&s, "sandboxes")).iter() {
        if js::get_str(&row, "id") != id { rows.push(&row); }
    }
    let rows_js: JsValue = rows.into();
    js::set(&s, "sandboxes", &rows_js);
    js::set(
        &s,
        "sandboxGroups",
        &crate::components::sandboxes_menu::group_rows(&rows_js),
    );
    mjs::redraw();
    JsValue::UNDEFINED
}

fn rename_tree_row(_this: JsValue, args: js_sys::Array) -> JsValue {
    let kind = js::arg_str(&args, 0);
    let old = js::arg_str(&args, 1);
    let id = js::arg_str(&args, 2);
    let name = js::arg_str(&args, 3).trim().to_string();
    if name.is_empty() { return JsValue::UNDEFINED; }
    let s = mjs::store_ref(STORE);
    if kind == "session" {
        for row in js_sys::Array::from(&js::get(&s, "sessions")).iter() {
            if js::get_str(&row, "id") == id { js::set_str(&row, "title", &name); }
        }
    } else if kind == "project" && !name.contains('/') && name != "." && name != ".." {
        let new = match old.rsplit_once('/') {
            Some((parent, _)) => format!("{parent}/{name}"),
            None => name,
        };
        for (list, field) in [("projects", "name"), ("sessions", "project")] {
            for row in js_sys::Array::from(&js::get(&s, list)).iter() {
                let value = js::get_str(&row, field);
                if value == old || value.starts_with(&format!("{old}/")) {
                    js::set_str(&row, field, &format!("{new}{}", &value[old.len()..]));
                }
            }
        }
    }
    mjs::redraw();
    JsValue::UNDEFINED
}

pub fn sample(kind: &str) -> String {
    format!("{EXPR}.sample('{kind}')")
}

fn sample_of(_this: JsValue, args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    match js::arg_str(&args, 0).as_str() {
        "pr" => js::get(&s, "prSample"),
        "repo" => js::get(&s, "repoSample"),
        "job" => js::get(&s, "jobSample"),
        _ => js::obj().into(),
    }
}

const SAMPLE_DIFF: &str = "diff --git a/darkmarch.html b/darkmarch.html
index 111612e..87b90b7 100644
--- a/darkmarch.html
+++ b/darkmarch.html
@@ -18,6 +18,8 @@
 #wave-label{margin-top:8px;font-size:15px;letter-spacing:3px}
+#ember-label{font-size:12px;letter-spacing:1.5px;margin-top:5px}
+#ember-label.hidden{display:none}
 #gold-label{position:absolute;top:16px;right:20px}
diff --git a/README.md b/README.md
index 4dd30d1..9c22ee4 100644
--- a/README.md
+++ b/README.md
@@ -1,3 +1,7 @@
 # darkmarch
+
+## Ember rings
+
+Rare elite drops stack a damage multiplier.
 The tomb fights back.";
 
fn pr_sample() -> JsValue {
    let description =
        "Adds the **ember ring** pickup: rare elite drops that stack a `+15%` damage multiplier.\n\n- HUD chip shows the stack count\n- demo video attached";
    let pr = js::obj();
    js::set_num(&pr, "id", 1.0);
    js::set_num(&pr, "number", 7.0);
    js::set_str(&pr, "repo", "vibe-arcade");
    js::set_str(&pr, "sourceBranch", "chat/ember-f701ab9a");
    js::set_str(&pr, "targetBranch", "main");
    js::set_str(&pr, "title", "Add ember ring pickups");
    js::set_str(&pr, "description", description);
    js::set_str(&pr, "descriptionHtml", &crate::helpers::markdown_to_html(description));
    js::set_str(&pr, "author", "Bob");
    js::set_str(&pr, "state", "merged");
    js::set_str(&pr, "createdAt", "2026-11-27T22:04:00.000Z");
    js::set_str(&pr, "updatedAt", "2026-11-27T22:31:00.000Z");
    js::set_str(&pr, "mergeCommit", "9f2c41ab77de00112233445566778899aabbccdd");
    js::set_str(&pr, "mergedBy", "Alice");
    let reviews = js_sys::Array::new();
    let r1 = js::obj();
    js::set_num(&r1, "id", 11.0);
    js::set_str(&r1, "reviewer", "Alice");
    js::set_str(&r1, "decision", "approve");
    js::set_str(&r1, "comment", "Nice — the HUD chip reads well at 720p.");
    js::set_str(&r1, "createdAt", "2026-11-27T22:12:00.000Z");
    reviews.push(&r1);
    let r2 = js::obj();
    js::set_num(&r2, "id", 12.0);
    js::set_str(&r2, "reviewer", "ajcs-bot");
    js::set_str(&r2, "decision", "comment");
    js::set_str(&r2, "comment", "");
    js::set_str(&r2, "createdAt", "2026-11-27T22:13:00.000Z");
    reviews.push(&r2);
    js::set(&pr, "reviews", &reviews);
    let events = js_sys::Array::new();
    let e1 = js::obj();
    js::set_num(&e1, "id", 31.0);
    js::set_str(&e1, "kind", "worktree_removed");
    js::set_str(&e1, "actor", "Alice");
    js::set_str(&e1, "detail", "wde0aca0eda856ce");
    js::set_str(&e1, "createdAt", "2026-11-27T22:40:00.000Z");
    events.push(&e1);
    let e2 = js::obj();
    js::set_num(&e2, "id", 32.0);
    js::set_str(&e2, "kind", "branch_deleted");
    js::set_str(&e2, "actor", "Alice");
    js::set_str(&e2, "detail", "chat/ember-f701ab9a");
    js::set_str(&e2, "createdAt", "2026-11-27T22:40:01.000Z");
    events.push(&e2);
    js::set(&pr, "events", &events);
    let attachments = js_sys::Array::new();
    let at = js::obj();
    js::set_num(&at, "id", 3.0);
    js::set_str(&at, "name", "demo-ember-ring.mp4");
    js::set_str(&at, "mime", "video/mp4");
    js::set_num(&at, "size", 9029974.0);
    attachments.push(&at);
    js::set(&pr, "attachments", &attachments);
    pr.into()
}

fn repo_sample() -> JsValue {
    let repo = js::obj();
    js::set_str(&repo, "id", "r-sample");
    js::set_str(&repo, "name", "vibe-arcade");
    js::set_str(&repo, "path", "/home/Bob/src/vibe-arcade");
    js::set_str(&repo, "description", "the arcade of small games");
    js::set_str(&repo, "defaultBranch", "main");
    js::set_str(&repo, "createdAt", "2026-11-20T00:00:00.000Z");
    repo.into()
}

fn job_sample() -> JsValue {
    let job = js::obj();
    js::set_str(&job, "id", "1");
    js::set_str(&job, "name", "verify");
    js::set_str(&job, "basedir", "vibe-arcade");
    js::set_str(&job, "display", "vibe-arcade:verify");
    js::set_str(&job, "description", "syntax-check the inline game scripts");
    js::set_str(&job, "cron", "0 9 * * 1-5");
    js::set_bool(&job, "enabled", true);
    js::set_str(&job, "sourcePath", "/home/Bob/src/vibe-arcade/.psicom/Jobfile.yaml");
    js::set_str(&job, "sourceSha", "9c22ee44ab");
    job.into()
}

fn inbox_folders_sample() -> JsValue {
    let counts = |idle: f64, running: f64, success: f64, fail: f64| {
        let c = js::obj();
        js::set_num(&c, "idle", idle);
        js::set_num(&c, "running", running);
        js::set_num(&c, "success", success);
        js::set_num(&c, "fail", fail);
        c.into()
    };
    let out = js_sys::Array::new();
    let bookmarks = js::obj();
    js::set_str(&bookmarks, "name", "bookmarks");
    js::set_str(&bookmarks, "project", "psicom/chat");
    js::set_num(&bookmarks, "concurrency", 1.0);
    js::set_str(&bookmarks, "interaction", "manual");
    js::set_str(&bookmarks, "ingestToken", "sample-bookmark-token");
    js::set_str(&bookmarks, "createdAt", "2026-11-20T09:00:00.000Z");
    js::set_str(&bookmarks, "updatedAt", "2026-12-01T10:00:00.000Z");
    js::set(&bookmarks, "counts", &counts(1.0, 1.0, 1.0, 1.0));
    out.push(&bookmarks);
    let email = js::obj();
    js::set_str(&email, "name", "email");
    js::set_str(&email, "project", "scratch");
    js::set_num(&email, "concurrency", 2.0);
    js::set_str(&email, "interaction", "automatic");
    js::set_str(&email, "ingestToken", "sample-email-token");
    js::set_str(&email, "createdAt", "2026-11-22T09:00:00.000Z");
    js::set_str(&email, "updatedAt", "2026-12-01T10:00:00.000Z");
    js::set(&email, "counts", &counts(1.0, 0.0, 0.0, 0.0));
    out.push(&email);
    out.into()
}

fn inbox_sample_open() -> JsValue {
    // The guide's tree starts with both folder groups expanded.
    let o = js::obj();
    js::set_bool(&o, "bookmarks", true);
    js::set_bool(&o, "email", true);
    o.into()
}

fn inbox_items_sample() -> JsValue {
    // Newest first, matching the server's list order.
    let item = |id: f64, folder: &str, body: &str, state: i64, queued: bool, session: &str, error: &str, created: &str| -> JsValue {
        let o = js::obj();
        js::set_num(&o, "id", id);
        js::set_str(&o, "folder", folder);
        js::set_str(&o, "body", body);
        js::set_num(&o, "state", state as f64);
        if queued {
            js::set_str(&o, "queuedAt", created);
        } else {
            js::set(&o, "queuedAt", &JsValue::NULL);
        }
        js::set_str(&o, "sessionId", session);
        js::set_str(&o, "error", error);
        js::set_str(&o, "createdAt", created);
        js::set_str(&o, "updatedAt", created);
        o.into()
    };
    let out = js_sys::Array::new();
    out.push(&item(6.0, "email", "digest from the arcade list", 0, true, "", "", "2026-12-02T09:00:00.000Z"));
    out.push(&item(4.0, "bookmarks", "not-even-a-url", 3, false, "s-sample-fail", "fetch failed: 404", "2026-11-30T18:20:00.000Z"));
    out.push(&item(3.0, "bookmarks", "https://example.com/old-link", 2, false, "s-sample-done", "", "2026-11-28T12:00:00.000Z"));
    out.push(&item(2.0, "bookmarks", "https://example.com/release-checklist", 1, true, "s-sample-run", "", "2026-12-01T09:40:00.000Z"));
    out.push(&item(1.0, "bookmarks", "https://example.com/config-notes", 0, true, "", "", "2026-12-01T08:00:00.000Z"));
    out.into()
}

fn journal_sample() -> JsValue {
    let rows = js_sys::Array::new();
    for (i, (kind, stage, message)) in [
        ("stage_start", "build", "stage 'build' started"),
        ("step_start", "build", "shell step 1"),
        ("note", "build", "$ node --check game.js\nok"),
        ("step_end", "build", "shell step 1 succeeded"),
        ("stage_end", "build", "stage 'build' success"),
        ("qa", "test", "which browser should the smoke test drive?"),
        ("qa", "test", "chromium — it is what the arcade serves", ),
        ("artifact", "open", "PR opened: vibe-arcade#7"),
        ("error", "lint", "eslint: 2 warnings"),
    ]
    .iter()
    .enumerate()
    {
        let e = js::obj();
        js::set_num(&e, "id", (i + 1) as f64);
        js::set_str(&e, "kind", kind);
        js::set_str(&e, "stage", stage);
        js::set_str(&e, "level", if *kind == "error" { "error" } else { "info" });
        js::set_str(&e, "message", message);
        js::set_str(&e, "createdAt", "2026-11-27T22:31:00.000Z");
        rows.push(&e);
    }
    rows.into()
}

fn blueprint_run(state: &str, job: &str, number: f64, at: &str, title: &str) -> JsValue {
    let r = js::obj();
    js::set_str(&r, "state", state);
    js::set_str(&r, "job", job);
    js::set_num(&r, "number", number);
    js::set_str(&r, "startedAt", at);
    js::set_str(&r, "title", title);
    js::set_str(&r, "sessionId", "");
    r.into()
}

fn blueprint_sample() -> JsValue {
    let nodes = js_sys::Array::new();
    for (path, title, worker, prompt, gates, scope, nested, runs) in [
        (
            "triage",
            "Triage",
            "triage",
            "Reproduce the problem, find the code involved, and decide the next step.",
            vec![],
            false,
            0.0,
            vec![
                blueprint_run("success", "sdlc-smoke", 2.0, "2026-12-10T04:40:00Z", ""),
                blueprint_run("success", "sdlc-smoke", 1.0, "2026-12-10T03:10:00Z", ""),
            ],
        ),
        (
            "implement",
            "Implement",
            "implementer",
            "Implement against the approved spec.",
            vec![],
            false,
            0.0,
            vec![blueprint_run(
                "success",
                "sdlc-smoke",
                2.0,
                "2026-12-10T04:41:00Z",
                "Add saved carts for signed-in users",
            )],
        ),
        (
            "review",
            "Review",
            "reviewer",
            "Review the diff adversarially.",
            vec!["human-decision"],
            false,
            0.0,
            vec![blueprint_run(
                "blocked",
                "sdlc-smoke",
                2.0,
                "2026-12-10T04:44:00Z",
                "Add saved carts for signed-in users",
            )],
        ),
        (
            "delivery",
            "Delivery",
            "foreman",
            "",
            vec![],
            true,
            2.0,
            vec![],
        ),
        (
            "delivery/start", "Start", "foreman", "", vec![], false, 0.0, vec![],
        ),
        (
            "delivery/end", "End", "foreman", "", vec![], false, 0.0, vec![],
        ),
        (
            "delivery/spec",
            "Spec",
            "planner",
            "Turn the request into an approved spec.",
            vec![],
            false,
            0.0,
            vec![],
        ),
    ] {
        let n = js::obj();
        js::set_str(&n, "id", path);
        js::set_str(&n, "path", path);
        js::set_str(&n, "title", title);
        js::set_str(&n, "worker", worker);
        js::set_str(&n, "prompt", prompt);
        let g = js_sys::Array::new();
        for gate in gates {
            g.push(&gate.into());
        }
        js::set(&n, "gates", &g.into());
        js::set_bool(&n, "scope", scope);
        js::set_bool(&n, "reserved", path.ends_with("/start") || path.ends_with("/end"));
        js::set_num(&n, "nested", nested);
        js::set_num(&n, "runCount", runs.len() as f64);
        let list = js_sys::Array::new();
        for r in runs {
            list.push(&r);
        }
        js::set(&n, "runs", &list.into());
        nodes.push(&n.into());
    }
    let edges = js_sys::Array::new();
    for (from, to, when, from_title, to_title) in [
        ("triage", "implement", "", "Triage", "Implement"),
        ("implement", "review", "", "Implement", "Review"),
        (
            "review",
            "implement",
            "changes requested",
            "Review",
            "Implement",
        ),
        ("review", "delivery", "", "Review", "Delivery"),
        ("delivery", "delivery/start", "", "Delivery", "Start"),
        ("delivery/start", "delivery/spec", "", "Start", "Spec"),
        ("delivery/spec", "delivery/end", "", "Spec", "End"),
    ] {
        let e = js::obj();
        js::set_str(&e, "from", from);
        js::set_str(&e, "to", to);
        js::set_str(&e, "when", when);
        js::set_str(&e, "fromTitle", from_title);
        js::set_str(&e, "toTitle", to_title);
        edges.push(&e.into());
    }
    let workers = js_sys::Array::new();
    for w in ["triage", "planner", "implementer", "reviewer", "foreman"] {
        workers.push(&JsValue::from_str(w));
    }
    let bp = js::obj();
    js::set(&bp, "nodes", &nodes.into());
    js::set(&bp, "edges", &edges.into());
    js::set_str(&bp, "start", "triage");
    js::set(&bp, "workers", &workers.into());
    js::set_num(&bp, "runCount", 4.0);
    bp.into()
}

fn bp_stage_node_sample(_this: JsValue, _args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    let path = js::get_str(&s, "selectedStage");
    if path.is_empty() {
        return js::obj().into();
    }
    crate::components::blueprint_model::node_of(&js::get(&s, "blueprintSample"), &path)
}

fn bp_tree_sample(_this: JsValue, _args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    crate::components::blueprint_model::stage_tree(&js::get(&s, "blueprintSample"))
}

fn bp_groups_sample(_this: JsValue, _args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    crate::components::blueprint_model::run_groups(&js::get(&s, "blueprintSample"))
}

fn bp_workers_sample(_this: JsValue, _args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    crate::components::blueprint_model::workers(&js::get(&s, "blueprintSample"))
}

fn bp_incoming_sample(_this: JsValue, _args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    let path = js::get_str(&s, "selectedStage");
    crate::components::blueprint_model::edges_of(&js::get(&s, "blueprintSample"), "to", &path)
}

fn bp_outgoing_sample(_this: JsValue, _args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    let path = js::get_str(&s, "selectedStage");
    crate::components::blueprint_model::edges_of(&js::get(&s, "blueprintSample"), "from", &path)
}

fn ask_view_sample(this: JsValue, args: js_sys::Array) -> JsValue {
    crate::components::ask_card::view(&js::arg(&args, 0), &js::get(&this, "asks"), &js::get(&this, "askDrafts"))
}

fn ask_choose_sample(this: JsValue, args: js_sys::Array) -> JsValue {
    let next = crate::components::ask_card::choose(&js::get(&this, "askDrafts"), &js::arg_str(&args, 0), js::arg(&args, 1).as_f64().unwrap_or(0.0) as u32, js::arg(&args, 2).as_f64().unwrap_or(0.0));
    js::set(&mjs::store_ref(STORE), "askDrafts", &next);
    mjs::redraw();
    JsValue::UNDEFINED
}

fn ask_type_sample(this: JsValue, args: js_sys::Array) -> JsValue {
    let next = crate::components::ask_card::typed(&js::get(&this, "askDrafts"), &js::arg_str(&args, 0), js::arg(&args, 1).as_f64().unwrap_or(0.0) as u32, &js::arg_str(&args, 2));
    js::set(&mjs::store_ref(STORE), "askDrafts", &next);
    mjs::redraw();
    JsValue::UNDEFINED
}

fn ask_submit_sample(this: JsValue, args: js_sys::Array) -> JsValue {
    let id = js::arg_str(&args, 0);
    let row = js_sys::Array::from(&js::get(&this, "messages")).iter().find(|m| js::get_str(m, "askId") == id).unwrap_or(JsValue::UNDEFINED);
    let view = crate::components::ask_card::view(&row, &js::get(&this, "asks"), &js::get(&this, "askDrafts"));
    if !js::get_bool(&view, "complete") {
        return JsValue::UNDEFINED;
    }
    let answers = js_sys::Array::new();
    for (q, a) in js_sys::Array::try_from(js::get(&view, "questions")).unwrap_or_default().iter().zip(js_sys::Array::from(&js::get(&crate::components::ask_card::payload(&view), "answers")).iter()) {
        let entry = js::obj();
        if js::get_bool(&q, "otherPicked") {
            js::set_bool(&entry, "other", true);
            js::set_str(&entry, "text", &js::get_str(&q, "otherText"));
        } else {
            js::set(&entry, "choice", &js::get(&a, "choice"));
        }
        answers.push(&entry);
    }
    let record = js::obj();
    js::set_str(&record, "status", "answered");
    js::set(&record, "answers", &answers.into());
    js::set_str(&record, "answeredBy", "Alice");
    let asks = js::obj();
    js::set(&asks, &id, &record.into());
    js::set(&mjs::store_ref(STORE), "asks", &asks.into());
    mjs::redraw();
    JsValue::UNDEFINED
}

fn bp_background_sample(this: JsValue, args: js_sys::Array) -> JsValue {
    if crate::components::blueprint_graph::is_background(&js::get(&js::arg(&args, 0), "target")) {
        return bp_clear_sample(this, args);
    }
    JsValue::UNDEFINED
}

fn bp_clear_sample(_this: JsValue, _args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    js::set_str(&s, "selectedStage", "");
    mjs::redraw();
    JsValue::UNDEFINED
}

fn bp_inspector_tab_sample(_this: JsValue, args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    js::set_str(&s, "inspectorTab", &js::arg_str(&args, 0));
    mjs::redraw();
    JsValue::UNDEFINED
}

fn bp_stage_tab_sample(_this: JsValue, args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    js::set_str(&s, "stageTab", &js::arg_str(&args, 0));
    mjs::redraw();
    JsValue::UNDEFINED
}

fn bp_stage_runs_sample(_this: JsValue, _args: js_sys::Array) -> JsValue {
    let node = bp_stage_node_sample(JsValue::UNDEFINED, js_sys::Array::new());
    let runs = js::get(&node, "runs");
    if js::is_missing(&runs) { js_sys::Array::new().into() } else { runs }
}

fn bp_select_sample(_this: JsValue, args: js_sys::Array) -> JsValue {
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

fn zoom_sample(_this: JsValue, args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    let z = js::get_num(&s, "bpZoom");
    let factor = if js::arg_str(&args, 0) == "in" { 1.2 } else { 1.0 / 1.2 };
    js::set_num(&s, "bpZoom", (if z <= 0.0 { 1.0 } else { z * factor }).clamp(0.3, 2.5));
    mjs::redraw();
    JsValue::UNDEFINED
}

fn stage_appearance(_this: JsValue, args: js_sys::Array) -> JsValue {
    crate::components::blueprint_model::stage_appearance(&js::get(&mjs::store_ref(STORE), "blueprintSample"), &js::arg_str(&args, 0))
}

fn bp_graph(_this: JsValue, _args: js_sys::Array) -> JsValue {
    crate::components::blueprint_graph::layout_of("samples", "blueprintSample").into()
}

fn workers(_this: JsValue, _args: js_sys::Array) -> JsValue {
    unique_workers(&mjs::store_ref("samples"), "blueprintSample")
}

pub fn unique_workers(s: &JsValue, field: &str) -> JsValue {
    let bp = js::get(s, field);
    let nodes = js_sys::Array::try_from(js::get(&bp, "nodes")).unwrap_or_default();
    let mut seen: Vec<String> = Vec::new();
    for n in nodes.iter() {
        let w = js::get_str(&n, "worker");
        if w.is_empty() || seen.contains(&w) {
            continue;
        }
        seen.push(w);
    }
    let out = js_sys::Array::new();
    for w in seen {
        out.push(&w.into());
    }
    out.into()
}

fn runs_sample() -> JsValue {
    let rows = js_sys::Array::new();
    for (id, title, status, run_state, agent, updated) in [
        (
            "2026-12-09T09-00-00_alpha",
            "Route Slack intake through the blueprint",
            "running",
            "running",
            "foreman",
            "2026-12-09T10:12:00Z",
        ),
        (
            "2026-12-08T16-40-00_beta",
            "Fix cart rounding on multi-currency baskets",
            "ready",
            "",
            "implementer",
            "2026-12-08T17:02:00Z",
        ),
        (
            "2026-12-08T11-05-00_gamma",
            "Upgrade storefront to Vite 6.2",
            "error",
            "failure",
            "reviewer",
            "2026-12-08T11:41:00Z",
        ),
    ] {
        let row = js::obj();
        js::set_str(&row, "sessionId", id);
        js::set_str(&row, "title", title);
        js::set_str(&row, "status", status);
        js::set_str(&row, "runState", run_state);
        js::set_str(&row, "jobName", "sdlc");
        js::set_str(&row, "agent", agent);
        js::set_str(&row, "updatedAt", updated);
        js::set_str(&row, "stageStarted", updated);
        js::set_str(&row, "kind", "session");
        js::set_str(&row, "key", &format!("session:{id}"));
        let phase = match status {
            "running" => "running",
            "error" => "failed",
            _ => "complete",
        };
        js::set_str(&row, "phase", phase);
        js::set_bool(&row, "task", agent == "implementer");
        rows.push(&row);
    }
    rows.into()
}

fn runs_set_tab(_this: JsValue, args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref("samples");
    js::set_str(&s, "tab", &js::arg_str(&args, 0));
    mjs::redraw();
    JsValue::UNDEFINED
}

fn runs_running(_this: JsValue, _args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref("samples");
    let runs = js_sys::Array::try_from(js::get(&s, "runsSample")).unwrap_or_default();
    for row in runs.iter() {
        if js::get_str(&row, "phase") == "running" {
            return row;
        }
    }
    js::obj().into()
}

fn run_sample() -> JsValue {
    let run = js::obj();
    js::set_str(&run, "id", "2");
    js::set_str(&run, "jobName", "verify");
    js::set_num(&run, "number", 3.0);
    js::set_str(&run, "label", "vibe-arcade:verify#3");
    js::set_str(&run, "state", "running");
    js::set_str(&run, "triggerSource", "trigger");
    let stages = js_sys::Array::new();
    for (i, (name, state, group, sandbox, session)) in [
        ("build", "success", "", "sbox-0a1b2c3d", ""),
        ("test", "running", "", "", "2026-11-27T22-31-00_ab12cd"),
        ("lint", "pending", "fork-a", "", ""),
        ("smoke", "blocked", "fork-a", "", ""),
    ]
    .iter()
    .enumerate()
    {
        let st = js::obj();
        js::set_str(&st, "name", name);
        js::set_str(&st, "state", state);
        js::set_str(&st, "group", group);
        if sandbox.is_empty() {
            js::set(&st, "sandboxId", &JsValue::NULL);
        } else {
            js::set_str(&st, "sandboxId", sandbox);
        }
        if session.is_empty() {
            js::set(&st, "sessionId", &JsValue::NULL);
        } else {
            js::set_str(&st, "sessionId", session);
        }
        js::set_num(&st, "position", i as f64);
        let artifacts = js_sys::Array::new();
        if i == 0 {
            let a = js::obj();
            js::set_str(&a, "repo", "vibe-arcade");
            js::set_num(&a, "number", 7.0);
            artifacts.push(&a);
        }
        js::set(&st, "artifacts", &artifacts);
        stages.push(&st);
    }
    js::set(&run, "stages", &stages);
    run.into()
}
