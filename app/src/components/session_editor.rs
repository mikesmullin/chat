use wasm_bindgen::JsValue;

use rustex1_kit::h::{lit, m, Node};
use rustex1_kit::mjs::Def;
use rustex1_kit::{js, mjs};

use crate::components::{form_toolbar, page, picker, presence, validation_info};
use crate::css;

const STORE: &str = "sessionDraft";
const ST: &str = "$store.sessionDraft";

const KNOWN: &[(&str, &str, &str)] = &[
    ("researcher", "flask", "#0091ff"),
    ("joker", "mask-happy", "#be5cff"),
    ("fish", "fish", "#3af89f"),
    ("homie", "house", "#de4a91"),
    ("phony", "phone", "#2bc5c2"),
    ("bowser", "browser", "#96949e"),
    ("dummy", "lego-smiley", "#eeff00"),
];

pub const CSS: &str = r#"
:is(#sb, #home) .se-participants { display: flex; flex-direction: column; gap: 8px; }
:is(#sb, #home) .se-invite { display: flex; align-items: center; gap: 8px; }
:is(#sb, #home) .se-invite input {
  flex: 1 1 auto; min-width: 0; box-sizing: border-box;
  background: var(--panel-2); color: var(--text);
  border: 1px solid transparent; border-radius: 8px;
  padding: 7px 9px; font: inherit; line-height: 1.5;
}
:is(#sb, #home) .se-invite input:focus { outline: none; border-color: var(--gray-dim); }
:is(#sb, #home) .se-invite input::placeholder { color: var(--gray-dim); }
:is(#sb, #home) .se-invite-field { position: relative; flex: 1 1 auto; min-width: 0; }
:is(#sb, #home) .se-invite-field > i {
  position: absolute; left: 9px; top: 50%; transform: translateY(-50%);
  font-size: 13px; color: var(--gray-dim); pointer-events: none;
}
:is(#sb, #home) .se-invite-field input { padding-left: 30px; }
:is(#sb, #home) .ae-ws-row { display: flex; align-items: center; gap: 6px; }
:is(#sb, #home) .ae-ws-row input { flex: 1 1 auto; min-width: 0; width: auto; }
:is(#sb, #home) .ae-icon-btn {
  flex: 0 0 auto; display: inline-flex; align-items: center; justify-content: center;
  width: 30px; height: 30px; border: 1px solid var(--border); border-radius: 8px;
  background: var(--panel-2); color: var(--gray); cursor: pointer;
}
:is(#sb, #home) .ae-icon-btn:hover { color: var(--fg); border-color: var(--accent); }
:is(#sb, #home) .ae-icon-btn i { font-size: 15px; }
:is(#sb, #home) .ae-icon-btn .ae-check { display: none; }
:is(#sb, #home) .ae-icon-btn.is-done .ae-act { display: none; }
:is(#sb, #home) .ae-icon-btn.is-done .ae-check {
  display: inline-block; color: var(--pastel-green, var(--ok, #22c55e));
  animation: ui-copy-pop .45s cubic-bezier(.2, .9, .3, 1.3);
}
:is(#sb, #home) .ae-icon-btn.is-done { color: var(--pastel-green, var(--ok, #22c55e)); }
:is(#sb, #home) .ae-icon-btn.is-off { opacity: .4; cursor: default; pointer-events: none; }
@media (prefers-reduced-motion: reduce) {
  :is(#sb, #home) .ae-icon-btn.is-done .ae-check { animation: none; }
}
:is(#sb, #home) .hint.ws-status-ok { color: var(--pastel-green, var(--ok, #22c55e)); }
:is(#sb, #home) .hint.ws-status-err { color: var(--pastel-red, var(--err, #ef4444)); }

:is(#sb, #home) .se-worktree { display: flex; flex-direction: column; gap: 8px; }
:is(#sb, #home) .se-worktree .picker { display: flex; width: 100%; }
:is(#sb, #home) .se-worktree .dropdown-btn {
  flex: 1 1 auto; box-sizing: border-box; width: 100%;
  background: var(--panel-2); color: var(--fg);
  border: 1px solid transparent; border-radius: 8px;
  padding: 7px 9px; font-size: 13px; line-height: 1.5;
}
:is(#sb, #home) .se-worktree .dropdown-btn:hover { background: var(--panel-2); border-color: transparent; }
:is(#sb, #home) .se-worktree .dropdown-value { flex: 1 1 auto; color: var(--fg); }
:is(#sb, #home) .se-worktree .picker .picker-menu,
:is(#sb, #home) .se-project .picker .picker-menu { left: auto; right: 0; }
:is(#sb, #home) .se-project .dropdown { display: flex; width: 100%; }
:is(#sb, #home) .se-project .dropdown-btn {
  flex: 1 1 auto; box-sizing: border-box; width: 100%;
  background: var(--panel-2); color: var(--fg);
  border: 1px solid transparent; border-radius: 8px;
  padding: 7px 9px; font-size: 13px; line-height: 1.5;
}
:is(#sb, #home) .se-project .dropdown-btn:hover { background: var(--panel-2); border-color: transparent; }
:is(#sb, #home) .se-project .dropdown-value { flex: 1 1 auto; color: var(--fg); }
:is(#sb, #home) .se-worktree-path {
  margin: 0; font-family: var(--mono); font-size: 11px; line-height: 1.6;
  color: var(--gray-dim); overflow-wrap: anywhere;
}
:is(#sb, #home) .se-worktree-actions { display: flex; }

.se-editor-demo { width: 340px; }
:is(#sb, #home) .ae-mode[disabled] { opacity: .45; cursor: not-allowed; }
:is(#sb, #home) .ae-mode[disabled]:hover { color: var(--gray-dim); }

:is(#sb, #home) .ae-id-text {
  margin: 0; box-sizing: border-box;
  background: var(--panel-2); color: var(--gray-dim);
  border: 1px solid transparent; border-radius: 8px;
  padding: 7px 9px; font-family: var(--mono);
  font-size: 11px; line-height: 1.5; overflow-wrap: anywhere;
}
"#;

pub(crate) fn field(label: &str, hint: &str, model: &str, placeholder: &str, rows: usize) -> Node {
    let input = if rows == 0 {
        m("input")
            .attr("type", "text")
            .attr("placeholder", placeholder)
            .model(model)
    } else {
        m("textarea")
            .attr("rows", &rows.to_string())
            .attr("placeholder", placeholder)
            .model(model)
    };
    let mut head = vec![m("span").child(lit(label))];
    if !hint.is_empty() {
        head.push(m("span").class("hint").child(lit(hint)));
    }
    m("div").class("ae-field").kids(vec![
        m("label").class("ae-label").kids(head),
        input,
    ])
}

fn mode(draft: &str, value: &str, label: &str, icon: &str, on_expr: &str, disabled_expr: &str) -> Node {
    let mut btn = m("button")
        .class("ae-mode")
        .attr("type", "button")
        .bind("class", on_expr)
        .on("click", &format!("{draft}.setRouting('{value}')"))
        .kids(vec![m("i").class(&format!("ph {icon}")), m("span").child(lit(label))]);
    if !disabled_expr.is_empty() {
        btn = btn.bind("disabled", disabled_expr);
    }
    btn
}

pub(crate) fn routing_modes(draft: &str) -> Node {
    let on = |v: &str| format!("({draft}.routing === '{v}' ? 'is-on' : '')");
    m("div").class("ae-modes").kids(vec![
        mode(draft, "everyone", "Everyone", "ph-chats-circle", &on("everyone"), ""),
        mode(draft, "lead", "Lead", "ph-megaphone", &on("lead"), ""),
    ])
}
fn participants() -> Node {

    m("div").class("se-participants").kids(vec![
        m("label").class("ae-label").kids(vec![
            m("span").child(lit("Participants")),
            m("span").class("hint").child(lit("seated, then unseated — they keep their messages")),
        ]),
        presence::cluster(ST, &format!("{ST}.seats"), 0.0, false, false),
        m("div").class("se-invite").kids(vec![
            m("div").class("se-invite-field").kids(vec![
                Node::icon("magnifying-glass"),
                m("input")
                    .attr("type", "text")
                    .attr("placeholder", "@name")
                    .attr("spellcheck", "false")
                    .model(&format!("{ST}.inviteHandle"))
                    .on("keydown.enter", &format!("{ST}.invite()")),
            ]),
            m("button")
                .class("ae-btn primary")
                .attr("type", "button")
                .on("click", &format!("{ST}.invite()"))
                .kids(vec![Node::icon("user-plus"), m("span").child(lit("Invite"))]),
        ]),
    ])
}

fn project_block(st: &str) -> Node {
    m("div").class("ae-field se-project").kids(vec![
        m("label").class("ae-label").child(m("span").child(lit("Project"))),
        picker::project(st),
    ])
}

pub(crate) fn worktree_config(_st: &str, draft: &str) -> Vec<Node> {
    vec![
        m("label").class("ae-label").kids(vec![
            m("span").child(lit("Worktree")),
            m("span").class("hint").child(lit("dedicated git checkout for this session")),
        ]),
        crate::components::switch::switch(
            &format!("{draft}.worktreeEnabled"),
            &format!("{draft}.toggleWorktree()"),
            Some("'use worktrees'"),
            None,
        ),
        field("Branch pattern", "the branch to check out; {{hex}} draws a fresh suffix", &format!("{draft}.worktreeBranchPattern"), "wt/{{hex}}", 0).show(&format!("{draft}.worktreeEnabled")),
        field("Path pattern", "where the checkout lands", &format!("{draft}.worktreePathPattern"), "{{parent}}/{{repo}}/{{prefix}}-{{hash}}", 0).show(&format!("{draft}.worktreeEnabled")),
    ]
}

fn worktree_section(st: &str) -> Node {
    m("div").class("se-worktree").kids(worktree_config(st, ST))
}

pub fn panel(st: &str) -> Node {
    m("div")
        .class("agent-editor session-editor")
        .show(&format!("{ST}.open"))
        .init("$store.routeUi.loadOptions()")
        .kids(vec![
        form_toolbar::bar(vec![
            form_toolbar::tool_save("'Save'", "sessionDraft", &format!("{ST}.save()")),
            form_toolbar::tool_label("users-three", "Share…", "$store.share.openForActive()"),
            form_toolbar::tool(
                &format!("({ST}.confirmDelete ? 'Really delete?' : 'Delete')"),
                "trash",
                &format!("{ST}.delete()"),
            )
            .class("ae-tool danger")
            .bind("class", &format!("({ST}.confirmDelete ? ' is-confirm' : '')")),
        ]),
        page::title("Edit session", "chat-circle"),
        validation_info::error(&format!(
            "({ST}.messageTone === 'error' ? {ST}.message : '')"
        )),
        m("div").class("ae-field").kids(vec![
            m("label").class("ae-label").child(m("span").child(lit("Session id"))),
            m("div")
                .class("ae-id-text")
                .attr("title", &format!("({ST}.id)"))
                .text(&format!("chatShortSession({ST}.id)")),
        ]),
        field("Title", "", &format!("{ST}.title"), "iran war status", 0),
        field("Purpose", "", &format!("{ST}.purpose"), "track the ceasefire talks", 0),
        m("div").class("ae-field").kids(vec![
            m("label").class("ae-label").child(m("span").child(lit("Notes"))),
            crate::components::auto_textarea::auto_textarea(
                &format!("{ST}.notes"),
                "",
                4,
                "var(--mono, monospace)",
            ),
        ]),
        m("div").class("ae-field").kids(vec![
            m("label").class("ae-label").child(m("span").child(lit("Soul appendage"))),
            crate::components::auto_textarea::auto_textarea(
                &format!("{ST}.soulAppendage"),
                "",
                4,
                "var(--mono, monospace)",
            ),
        ]),
        m("div").class("ae-field").kids(vec![
            m("label").class("ae-label").child(m("span").child(lit("Routing"))),
            routing_modes(ST),
            m("p").class("ae-mode-note").text(&format!("{ST}.routingNote()")),
        ]),
        crate::components::routing_fields::participants_field(
            ST,
            "$store.live.activeOthers",
            "sp",
        ),
        crate::components::routing_fields::lead_field(
            ST,
            &format!("{ST}.leadAgent"),
            "sl",
        ),
        m("div").class("ae-field").kids(vec![
            m("label").class("ae-label").kids(vec![
                m("span").child(lit("Memory budget")),
                m("span").class("hint").child(lit("bytes before a thread is summarised")),
            ]),
            m("input")
                .class("ae-num")
                .attr("type", "number")
                .attr("placeholder", "512")
                .model(&format!("{ST}.memoryHigh")),
        ]),
        project_block(st),
        m("div").class("ae-field").kids(vec![
            m("label").class("ae-label").kids(vec![
                m("span").child(lit("Workspace root")),
                m("span")
                    .bind("class", &format!("('hint' + ({ST}.wsStatus ? (' ws-status-' + {ST}.wsStatusTone) : ''))"))
                    .text(&format!("({ST}.wsStatus ? {ST}.wsStatus : 'agent will not be able to read/write files outside this path. (default is chat cwd)')")),
            ]),
            m("div").class("ae-ws-row").kids(vec![
                m("input")
                    .attr("type", "text")
                    .attr("placeholder", "/workspace/vibe-arcade")
                    .model(&format!("{ST}.workspaceRoot"))
                    .on("input", &format!("{ST}.wsDebounce($event.target.value)")),
                m("button")
                    .bind("class", &format!("('ae-icon-btn' + ({ST}.wsDirExists ? ' is-off' : '') + ({ST}.wsDirDone ? ' is-done' : ''))"))
                    .attr("type", "button")
                    .attr("title", "Create directory")
                    .on("click", &format!("{ST}.ensureDir()"))
                    .kids(vec![
                        m("i").class("ph ph-folder-plus ae-act"),
                        m("i").class("ph ph-check ae-check"),
                    ]),
                m("button")
                    .bind("class", &format!("('ae-icon-btn' + ({ST}.wsRepoExists ? ' is-off' : '') + ({ST}.wsGitDone ? ' is-done' : ''))"))
                    .attr("type", "button")
                    .attr("title", "git init")
                    .on("click", &format!("{ST}.gitInit()"))
                    .kids(vec![
                        m("i").class("ph ph-git-branch ae-act"),
                        m("i").class("ph ph-check ae-check"),
                    ]),
            ]),
        ]),
        worktree_section(st),
    ])
}

pub fn demo() -> Node {
    m("div")
        .class("se-editor-demo")
        .init("$store.sessionDraft.open = true; $store.sessionDraft.seed($store.samples.session, 'samples'); $store.sessionDraft.workspaceRoot = ''")
        .child(panel(crate::components::samples::EXPR))
}

fn say(s: &JsValue, tone: &str, message: &str) {
    js::set_str(s, "messageTone", tone);
    crate::components::validation_info::note(STORE, "message", message);
}

fn invite(_this: JsValue, _args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    let raw = js::get_str(&s, "inviteHandle").trim().to_string();
    let handle = raw.trim_start_matches('@').trim().to_lowercase();
    if handle.is_empty() {
        say(&s, "error", "Name is required");
        mjs::redraw();
        return JsValue::UNDEFINED;
    }
    let Some((_, icon, accent)) = KNOWN.iter().find(|(n, _, _)| *n == handle) else {
        say(&s, "error", &format!("no agent named {handle}"));
        mjs::redraw();
        return JsValue::UNDEFINED;
    };

    let seats = js_sys::Array::from(&js::get(&s, "seats"));
    let mut max_id = 0.0;
    for i in 0..seats.length() {
        let p = seats.get(i);
        let id = js::get(&p, "id").as_f64().unwrap_or(0.0);
        if id > max_id {
            max_id = id;
        }
        if js::get_str(&p, "handle") == handle {
            js::set_bool(&p, "active", true);
            js::set_str(&s, "inviteHandle", "");
            say(&s, "ok", &format!("{handle} is already here"));
            mjs::redraw();
            return JsValue::UNDEFINED;
        }
    }

    let p = js::obj();
    js::set_num(&p, "id", max_id + 1.0);
    js::set_str(&p, "handle", &handle);
    js::set_str(&p, "icon", icon);
    js::set_str(&p, "accentColor", accent);
    js::set_bool(&p, "active", true);
    seats.push(&p);
    js::set(&s, "seats", &seats.into());
    js::set_str(&s, "inviteHandle", "");
    say(&s, "ok", &format!("{handle} joined"));
    mjs::redraw();
    JsValue::UNDEFINED
}

fn set_routing(_this: JsValue, args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    js::set_str(&s, "routing", &js::arg_str(&args, 0));
    mjs::redraw();
    JsValue::UNDEFINED
}

pub(crate) fn routing_note_text(routing: &str) -> &'static str {
    match routing {
        "lead" => "one agent decides who speaks each round",
        "everyone" => "every seated agent takes a turn",
        _ => "",
    }
}

fn routing_note(_this: JsValue, _args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    JsValue::from_str(routing_note_text(&js::get_str(&s, "routing")))
}

fn save(_this: JsValue, _args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    let title = js::get_str(&s, "title").trim().to_string();
    if title.is_empty() {
        say(&s, "error", "Title is required");
        mjs::redraw();
        return JsValue::UNDEFINED;
    }
    let live = mjs::store_ref("live");
    let id = js::get_str(&live, "activeId");
    if id.is_empty() {
        say(&s, "error", "No active session");
        mjs::redraw();
        return JsValue::UNDEFINED;
    }
    let payload = js::obj();
    js::set_str(&payload, "title", &title);
    js::set_str(&payload, "purpose", &js::get_str(&s, "purpose").trim().to_string());
    js::set_str(&payload, "notes", &js::get_str(&s, "notes").trim().to_string());
    js::set_str(&payload, "soulAppendage", &js::get_str(&s, "soulAppendage"));
    let routing_now = js::get_str(&s, "routing");
    let routing_now = if routing_now == "lead" { routing_now } else { "everyone".to_string() };
    js::set_str(&payload, "routing", &routing_now);
    let lead_value = if routing_now == "lead" { js::get_str(&s, "leadAgent") } else { String::new() };
    js::set_str(&payload, "lead", &lead_value);
    let mh = js::get(&s, "memoryHigh");
    if mh.is_null() || mh.is_undefined() || mh.as_f64().is_none() {
        js::set(&payload, "memoryHigh", &JsValue::NULL);
    } else {
        js::set(&payload, "memoryHigh", &mh);
    }
    js::set_str(&payload, "workspaceRoot", &js::get_str(&s, "workspaceRoot").trim().to_string());
    if !js::get_bool(&s, "worktreeEnabled") {
        js::set(&payload, "worktree", &JsValue::NULL);
    } else {
        let wt = js::obj();
        js::set_str(&wt, "branchPattern", &js::get_str(&s, "worktreeBranchPattern").trim().to_string());
        js::set_str(&wt, "pathPattern", &js::get_str(&s, "worktreePathPattern").trim().to_string());
        js::set(&payload, "worktree", &wt);
    }
    rustex1_kit::api::post_json(
        &format!("/api/sessions/{id}/settings"),
        &payload.into(),
        move |v| {
            let live = mjs::store_ref("live");
            let s = mjs::store_ref(STORE);
            if js::get(&v, "ok").as_bool() == Some(false) {
                say(&s, "error", &js::get_str(&v, "error"));
                mjs::redraw();
                return;
            }
            if js::get_str(&live, "activeId") == id {
                js::set(&live, "session", &js::get(&v, "session"));
            }
            js::call(&live, "loadSessions", &[]);
            say(&s, "ok", "Saved");
            crate::components::form_toolbar::saved_flash("sessionDraft");
            mjs::redraw();
        },
    );
    JsValue::UNDEFINED
}

fn close(_this: JsValue, _args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    js::set_bool(&s, "open", false);
    js::set_bool(&s, "confirmDelete", false);
    let home = mjs::store_ref("home");
    if js::get_str(&home, "primary") == "session-edit" {
        js::set_str(&home, "primary", "");
    }
    mjs::redraw();
    JsValue::UNDEFINED
}

fn delete(_this: JsValue, _args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    let live = mjs::store_ref("live");
    let id = js::get_str(&live, "activeId");
    if id.is_empty() {
        say(&s, "error", "No active session");
        mjs::redraw();
        return JsValue::UNDEFINED;
    }
    if !js::get_bool(&s, "confirmDelete") {
        js::set_bool(&s, "confirmDelete", true);
        mjs::redraw();
        return JsValue::UNDEFINED;
    }
    js::set_bool(&s, "confirmDelete", false);
    js::call(&live, "deleteSession", &[JsValue::from_str(&id)]);
    js::set_bool(&s, "open", false);
    mjs::redraw();
    JsValue::UNDEFINED
}


fn seed(_this: JsValue, args: js_sys::Array) -> JsValue {
    let meta = args.get(0);
    let from = args.get(1).as_string().unwrap_or_else(|| "live".to_string());
    let s = mjs::store_ref(STORE);
    let mut title = js::get_str(&meta, "title");
    if title.is_empty() {
        let row_id = js::get_str(&meta, "id");
        for r in js_sys::Array::from(&js::get(&mjs::store_ref(&from), "sessions")).iter() {
            if js::get_str(&r, "id") == row_id {
                title = js::get_str(&r, "title");
                break;
            }
        }
        if title.is_empty() { title = row_id; }
    }
    js::set_str(&s, "title", &title);
    let mid = js::get_str(&meta, "id");
    js::set_bool(&s, "hydrated", !mid.is_empty());
    js::set_str(&s, "id", &mid);
    js::set_str(&s, "project", &js::get_str(&meta, "project"));
    js::set_str(&s, "purpose", &js::get_str(&meta, "purpose"));
    js::set_str(&s, "notes", &js::get_str(&meta, "notes"));
    js::set_str(&s, "soulAppendage", &js::get_str(&meta, "soulAppendage"));
    let routing = js::get_str(&meta, "routing");
    let routing = if routing.is_empty() { "everyone".to_string() } else { routing };
    js::set_str(&s, "routing", &routing);
    js::set_str(&s, "leadAgent", &js::get_str(&meta, "lead"));
    js::set_str(&s, "leadReasoning", &js::get_str(&meta, "leadReasoning"));
    let mh = js::get(&meta, "memoryHigh");
    if mh.is_null() || mh.is_undefined() || mh.as_f64().is_none() {
        js::set(&s, "memoryHigh", &JsValue::NULL);
    } else {
        js::set(&s, "memoryHigh", &mh);
    }
    js::set_str(&s, "workspaceRoot", &js::get_str(&meta, "workspaceRoot"));
    let wt = js::get(&meta, "worktree");
    js::set_bool(&s, "worktreeEnabled", wt.is_object());
    js::set_str(&s, "worktreeRepoId", &js::get_str(&wt, "repoId"));
    let bp = js::get_str(&wt, "branchPattern");
    js::set_str(&s, "worktreeBranchPattern", if bp.trim().is_empty() { "wt/{{hex}}" } else { &bp });
    let pp = js::get_str(&wt, "pathPattern");
    js::set_str(&s, "worktreePathPattern", if pp.trim().is_empty() { "{{parent}}/{{repo}}/{{prefix}}-{{hash}}" } else { &pp });
    js::set_str(&s, "message", "");
    js::set_str(&s, "messageTone", "");
    mjs::redraw();
    JsValue::UNDEFINED
}

fn pick_repo(_this: JsValue, args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    let id = args.get(0).as_string().unwrap_or_default();
    js::set_str(&s, "worktreeRepoId", &id);
    js::call(&mjs::store_ref("dropdown"), "closeIf", &[JsValue::from_str("repo")]);
    mjs::redraw();
    JsValue::UNDEFINED
}

fn remove_worktree(_this: JsValue, _args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    let live = mjs::store_ref("live");
    let id = js::get_str(&live, "activeId");
    if id.is_empty() {
        say(&s, "error", "No active session");
        mjs::redraw();
        return JsValue::UNDEFINED;
    }
    let payload = js::obj();
    js::set(&payload, "worktree", &JsValue::NULL);
    rustex1_kit::api::post_json(&format!("/api/sessions/{id}/settings"), &payload.into(), move |v| {
        let live = mjs::store_ref("live");
        let s = mjs::store_ref(STORE);
        if js::get(&v, "ok").as_bool() == Some(false) {
            say(&s, "error", &js::get_str(&v, "error"));
        } else {
            if js::get_str(&live, "activeId") == id {
                js::set(&live, "session", &js::get(&v, "session"));
            }
            say(&s, "ok", "Worktree removed");
        }
        mjs::redraw();
    });
    JsValue::UNDEFINED
}

fn ensure_dir(_this: JsValue, _args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    let draft = js::get_str(&s, "wsDraft");
    let path = if draft.trim().is_empty() { js::get_str(&s, "workspaceRoot") } else { draft }.trim().to_string();
    if path.is_empty() {
        ws_status(&s, "err", "please provide a value");
        mjs::redraw();
        return JsValue::UNDEFINED;
    }
    let probe = js::obj();
    js::set_str(&probe, "path", &path);
    rustex1_kit::api::post_json("/api/workspace/state", &probe.into(), move |v| {
        let s = mjs::store_ref(STORE);
        if js::get_bool(&v, "dirExists") {
            js::set_bool(&s, "wsDirExists", true);
            ws_status(&s, "ok", "directory already exists");
            mjs::redraw();
            return;
        }
        let p = path.clone();
        let payload = js::obj();
        js::set_str(&payload, "path", &p);
        rustex1_kit::api::post_json("/api/workspace/ensure-dir", &payload.into(), move |v| {
            let s = mjs::store_ref(STORE);
            if js::get(&v, "ok").as_bool() == Some(false) {
                ws_status(&s, "err", &js::get_str(&v, "error"));
            } else {
                ws_status(&s, "ok", "directory created");
                js::set_bool(&s, "wsDirDone", true);
                let cb = wasm_bindgen::closure::Closure::once_into_js(move |_: JsValue| {
                    let s = mjs::store_ref(STORE);
                    js::set_bool(&s, "wsDirDone", false);
                    js::set_bool(&s, "wsDirExists", true);
                    mjs::redraw();
                });
                js::call_global("setTimeout", &[cb, JsValue::from_f64(1400.0)]);
            }
            mjs::redraw();
        });
    });
    JsValue::UNDEFINED
}

fn git_init(_this: JsValue, _args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    let draft = js::get_str(&s, "wsDraft");
    let path = if draft.trim().is_empty() { js::get_str(&s, "workspaceRoot") } else { draft }.trim().to_string();
    if path.is_empty() {
        ws_status(&s, "err", "please provide a value");
        mjs::redraw();
        return JsValue::UNDEFINED;
    }
    let probe = js::obj();
    js::set_str(&probe, "path", &path);
    rustex1_kit::api::post_json("/api/workspace/state", &probe.into(), move |v| {
        let s = mjs::store_ref(STORE);
        if js::get_bool(&v, "repoExists") {
            js::set_bool(&s, "wsRepoExists", true);
            ws_status(&s, "ok", "git repo already exists");
            mjs::redraw();
            return;
        }
        let p = path.clone();
        let payload = js::obj();
        js::set_str(&payload, "path", &p);
        rustex1_kit::api::post_json("/api/workspace/git-init", &payload.into(), move |v| {
            let s = mjs::store_ref(STORE);
            if js::get(&v, "ok").as_bool() == Some(false) {
                ws_status(&s, "err", &js::get_str(&v, "error"));
            } else if js::get_bool(&v, "initialized") {
                ws_status(&s, "ok", "git repo initialized");
                js::set_bool(&s, "wsGitDone", true);
                let scope = mjs::store_ref("scope");
                let rp = js::obj();
                js::set_str(&rp, "path", &p);
                js::set_str(&rp, "team", &js::get_str(&scope, "team"));
                js::set_str(&rp, "activity", &js::get_str(&scope, "slug"));
                crate::api::vcs_post("repo-add", &rp.into(), move |_| {
                    js::call(&mjs::store_ref("live"), "loadTargets", &[]);
                });
                let cb = wasm_bindgen::closure::Closure::once_into_js(move |_: JsValue| {
                    let s = mjs::store_ref(STORE);
                    js::set_bool(&s, "wsGitDone", false);
                    js::set_bool(&s, "wsRepoExists", true);
                    mjs::redraw();
                });
                js::call_global("setTimeout", &[cb, JsValue::from_f64(1400.0)]);
            } else {
                ws_status(&s, "ok", "git repo already exists");
            }
            mjs::redraw();
        });
    });
    JsValue::UNDEFINED
}

fn toggle_worktree(_this: JsValue, _args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    js::set_bool(&s, "worktreeEnabled", !js::get_bool(&s, "worktreeEnabled"));
    mjs::redraw();
    JsValue::UNDEFINED
}

fn ws_status(s: &JsValue, tone: &str, msg: &str) {
    js::set_str(s, "wsStatus", msg);
    js::set_str(s, "wsStatusTone", tone);
    let old = js::get_num(s, "wsTimerStatus");
    if old != 0.0 {
        js::call_global("clearTimeout", &[JsValue::from_f64(old)]);
    }
    let cb = wasm_bindgen::closure::Closure::once_into_js(move |_: JsValue| {
        let s = mjs::store_ref(STORE);
        js::set_str(&s, "wsStatus", "");
        mjs::redraw();
    });
    let t = js::call_global("setTimeout", &[cb, JsValue::from_f64(3000.0)]);
    js::set_num(s, "wsTimerStatus", t.as_f64().unwrap_or(0.0));
}

fn ws_query(_this: JsValue, _args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    let draft = js::get_str(&s, "wsDraft");
    let path = if draft.trim().is_empty() { js::get_str(&s, "workspaceRoot") } else { draft }.trim().to_string();
    if path.is_empty() {
        js::set_bool(&s, "wsDirExists", false);
        js::set_bool(&s, "wsRepoExists", false);
        js::set_str(&s, "wsStatus", "");
        mjs::redraw();
        return JsValue::UNDEFINED;
    }
    let payload = js::obj();
    js::set_str(&payload, "path", &path);
    rustex1_kit::api::post_json("/api/workspace/state", &payload.into(), move |v| {
        let s = mjs::store_ref(STORE);
        let dir = js::get_bool(&v, "dirExists");
        js::set_bool(&s, "wsDirExists", dir);
        js::set_bool(&s, "wsRepoExists", js::get_bool(&v, "repoExists"));
        ws_status(&s, if dir { "ok" } else { "err" }, if dir { "directory already exists" } else { "directory does not exist" });
        mjs::redraw();
    });
    JsValue::UNDEFINED
}

fn ws_debounce(_this: JsValue, args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    let v = js::arg_str(&args, 0);
    js::set_str(&s, "wsDraft", &v);
    js::set_str(&s, "workspaceRoot", &v);
    let old = js::get_num(&s, "wsTimer");
    if old != 0.0 {
        js::call_global("clearTimeout", &[JsValue::from_f64(old)]);
    }
    let cb = wasm_bindgen::closure::Closure::once_into_js(move |_: JsValue| {
        ws_query(JsValue::UNDEFINED, js_sys::Array::new());
    });
    let t = js::call_global("setTimeout", &[cb, JsValue::from_f64(500.0)]);
    js::set_num(&s, "wsTimer", t.as_f64().unwrap_or(0.0));
    JsValue::UNDEFINED
}

fn store_register() {
    let seats = js_sys::Array::new();
    for (i, (name, icon, accent)) in KNOWN.iter().enumerate() {
        let p = js::obj();
        js::set_num(&p, "id", (i + 1) as f64);
        js::set_str(&p, "handle", name);
        js::set_str(&p, "icon", icon);
        js::set_str(&p, "accentColor", accent);
        js::set_bool(&p, "active", i + 1 < KNOWN.len());
        seats.push(&p);
    }
    let mut d = Def::new().named("store sessionDraft");
    d.bool("open", false)
        .bool("hydrated", false)
        .bool("confirmDelete", false)
        .bool("wsDirExists", false)
        .bool("wsRepoExists", false)
        .bool("wsDirDone", false)
        .bool("wsGitDone", false)
        .str("wsDraft", "")
        .str("wsStatus", "")
        .str("wsStatusTone", "")
        .num("wsTimer", 0.0)
        .num("wsTimerStatus", 0.0)
        .str("id", "")
        .str("title", "iran war status")
        .str("project", "").str("purpose", "")
        .str("notes", "")
        .str("soulAppendage", "")
        .str("routing", "everyone")
        .str("leadAgent", "")
        .str("leadReasoning", "")
        .str("memoryHigh", "")
        .str("workspaceRoot", "")
        .str("worktreeRepoId", "")
        .bool("worktreeEnabled", false)
        .str("worktreeBranchPattern", "wt/{{hex}}")
        .str("worktreePathPattern", "{{parent}}/{{repo}}/{{prefix}}-{{hash}}")
        .str("inviteHandle", "")
        .str("message", "")
        .str("messageTone", "")
        .val("seats", &seats.into())
        .method("invite", invite)
        .method("seed", seed)
        .method("pickRepo", pick_repo)
        .method("removeWorktree", remove_worktree)
        .method("setRouting", set_routing)
        .method("routingNote", routing_note)
        .method("save", save)
        .method("delete", delete)
        .method("close", close)
        .method("ensureDir", ensure_dir)
        .method("gitInit", git_init)
        .method("wsDebounce", ws_debounce)
        .method("wsQuery", ws_query)
        .method("toggleWorktree", toggle_worktree);
    mjs::store(STORE, &d.finish());
}

pub fn register() {
    css::inject("session-editor", CSS);
    store_register();
}
