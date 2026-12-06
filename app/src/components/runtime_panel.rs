use wasm_bindgen::JsValue;

use rustex1_kit::h::{lit, m, Node};

use crate::components::samples;
use crate::css;

pub const CSS: &str = r#"
:is(#sb, #home, #runtime) .runtime-panel {
  display: flex; flex-direction: column; gap: 10px;
  font-size: 12px; color: var(--gray);
}
:is(#sb, #home, #runtime) .rt-head { display: flex; align-items: center; gap: 8px; min-width: 0; }
:is(#sb, #home, #runtime) .rt-ico { color: var(--accent-soft); font-size: 14px; }
:is(#sb, #home, #runtime) .rt-title { font-size: 13px; font-weight: 700; color: var(--fg); }
:is(#sb, #home, #runtime) .rt-summary {
  flex: 1 1 auto; min-width: 0; text-align: right;
  font: 400 11px/1.6 var(--mono); color: var(--gray-dim);
  overflow: hidden; text-overflow: ellipsis; white-space: nowrap;
}
:is(#sb, #home, #runtime) .rt-note {
  margin: 0; padding: 7px 10px; border-radius: 8px;
  border: 1px solid var(--border); background: var(--panel-2);
  color: var(--gray-dim); font-size: 11.5px;
}
:is(#sb, #home, #runtime) .rt-section { display: flex; flex-direction: column; gap: 6px; }
:is(#sb, #home, #runtime) .rt-section-head {
  font: 600 10px/1.6 var(--mono); text-transform: uppercase; letter-spacing: .09em;
  color: var(--gray-dim);
}
:is(#sb, #home, #runtime) .rt-table {
  display: flex; flex-direction: column;
  border: 1px solid var(--border); border-radius: 9px; overflow: hidden;
}
:is(#sb, #home, #runtime) .rt-row {
  display: grid; gap: 8px; align-items: baseline;
  padding: 5px 10px; border-top: 1px solid var(--border);
  font: 400 11px/1.6 var(--mono); color: var(--gray);
}
:is(#sb, #home, #runtime) .rt-row:first-child { border-top: 0; }
:is(#sb, #home, #runtime) .rt-row-head {
  color: var(--gray-dim); font-size: 10px;
  text-transform: uppercase; letter-spacing: .07em;
  background: color-mix(in srgb, var(--panel-2) 70%, transparent);
}
:is(#sb, #home, #runtime) .rt-row > span { min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
:is(#sb, #home, #runtime) .rt-presets .rt-row { grid-template-columns: 1.6fr .55fr .95fr .8fr .6fr .55fr .45fr; }
:is(#sb, #home, #runtime) .rt-models .rt-row { grid-template-columns: 1.9fr .7fr .8fr .7fr .6fr; }
:is(#sb, #home, #runtime) .rt-sessions .rt-row { grid-template-columns: 1.7fr 1.3fr .7fr .9fr; }
:is(#sb, #home, #runtime) .rt-name { color: var(--fg); }
:is(#sb, #home, #runtime) .rt-dot { font-size: 9px; line-height: 1; margin-right: 5px; }
:is(#sb, #home, #runtime) .rt-dot.p-running { color: var(--pastel-green, #22c55e); }
:is(#sb, #home, #runtime) .rt-dot.p-starting { color: var(--pastel-amber, #f5d8a6); }
:is(#sb, #home, #runtime) .rt-dot.p-stopping { color: var(--pastel-amber, #f5d8a6); }
:is(#sb, #home, #runtime) .rt-dot.p-crashed { color: var(--danger, #d9534f); }
:is(#sb, #home, #runtime) .rt-dot.p-stopped { color: var(--gray-dim); }
:is(#sb, #home, #runtime) .rt-tag {
  display: inline-block; padding: 0 5px; border-radius: 5px;
  background: var(--panel-2); border: 1px solid var(--border);
  color: var(--gray-dim); font-size: 9.5px; letter-spacing: .04em;
}
:is(#sb, #home, #runtime) .rt-log-btn {
  border: 0; background: transparent; color: var(--accent-soft);
  font: inherit; font-size: 10.5px; cursor: pointer; padding: 0; text-align: right;
}
:is(#sb, #home, #runtime) .rt-log-btn:hover { text-decoration: underline; }
:is(#sb, #home, #runtime) .rt-presets .rt-row:not(.rt-row-head) { cursor: pointer; }
:is(#sb, #home, #runtime) .rt-presets .rt-row:not(.rt-row-head):hover {
  background: color-mix(in srgb, var(--panel-2) 55%, transparent);
}
:is(#sb, #home, #runtime) .rt-presets .rt-row.is-selected {
  background: var(--accent-tint);
  box-shadow: inset 2px 0 0 var(--accent);
}
:is(#sb, #home, #runtime) .rt-toolbar {
  display: flex; align-items: center; gap: 8px; flex-wrap: wrap;
  padding: 6px 10px; border: 1px solid var(--border); border-radius: 8px;
  background: var(--panel-2); min-width: 0;
}
:is(#sb, #home, #runtime) .rt-toolbar > i { color: var(--accent-soft); font-size: 13px; line-height: 1; }
:is(#sb, #home, #runtime) .rt-sel {
  font: 600 11.5px/1.6 var(--mono); color: var(--fg);
  overflow: hidden; text-overflow: ellipsis; white-space: nowrap;
}
:is(#sb, #home, #runtime) .rt-phase-tag {
  font: 400 10px/1.6 var(--mono); text-transform: uppercase; letter-spacing: .06em;
  color: var(--gray-dim); border: 1px solid var(--border); border-radius: 5px;
  padding: 0 5px;
}
:is(#sb, #home, #runtime) .rt-tbtn {
  display: inline-flex; align-items: center; gap: 5px;
  border: 1px solid var(--border); border-radius: 7px;
  background: var(--bg); color: var(--gray);
  padding: 3px 9px; font: 400 11px/1.6 var(--mono); cursor: pointer;
}
:is(#sb, #home, #runtime) .rt-tbtn:hover { color: var(--fg); border-color: var(--accent); }
:is(#sb, #home, #runtime) .rt-tbtn[disabled] { opacity: .5; cursor: default; }
:is(#sb, #home, #runtime) .rt-tbtn.is-stop { color: var(--danger, #d9534f); border-color: currentColor; }
:is(#sb, #home, #runtime) .rt-tnote { font: 400 10.5px/1.6 var(--mono); color: var(--gray-dim); }
:is(#sb, #home, #runtime) .rt-terr { font: 400 10.5px/1.6 var(--mono); color: var(--danger, #d9534f); }
:is(#sb, #home, #runtime) .rt-tclose {
  margin-left: auto; border: 0; background: transparent; color: var(--gray-dim);
  cursor: pointer; padding: 0; font-size: 12px; line-height: 1;
}
:is(#sb, #home, #runtime) .rt-tclose:hover { color: var(--fg); }
:is(#sb, #home, #runtime) .rt-logbox {
  display: flex; flex-direction: column; gap: 0;
  border: 1px solid var(--border); border-radius: 9px; overflow: hidden;
}
:is(#sb, #home, #runtime) .rt-log-head {
  display: flex; align-items: center; gap: 8px;
  padding: 5px 10px; background: color-mix(in srgb, var(--panel-2) 70%, transparent);
}
:is(#sb, #home, #runtime) .rt-log-alias { flex: 1 1 auto; font: 600 11px/1.6 var(--mono); color: var(--fg); }
:is(#sb, #home, #runtime) .rt-log-close {
  border: 0; background: transparent; color: var(--gray-dim);
  cursor: pointer; padding: 0; font-size: 12px; line-height: 1;
}
:is(#sb, #home, #runtime) .rt-log-close:hover { color: var(--fg); }
:is(#sb, #home, #runtime) .rt-logtext {
  margin: 0; padding: 8px 10px; max-height: 260px; overflow: auto;
  font: 400 10.5px/1.55 var(--mono); color: var(--gray); white-space: pre-wrap;
  background: var(--bg);
}
:is(#sb, #home, #runtime) .rt-gate-row { color: var(--pastel-amber, #f5d8a6); }
:is(#sb, #home, #runtime) .rt-pending { color: var(--pastel-amber, #f5d8a6); }
:is(#sb, #home, #runtime) .rt-deps { display: flex; flex-wrap: wrap; gap: 4px 6px; }
:is(#sb, #home, #runtime) .rt-dep {
  display: inline-flex; align-items: baseline; gap: 4px;
  padding: 0 6px; border-radius: 6px;
  border: 1px solid var(--border); background: var(--panel-2);
  font: 400 10.5px/1.7 var(--mono); color: var(--gray);
}
:is(#sb, #home, #runtime) .rt-dep.dep-running { border-color: color-mix(in srgb, var(--pastel-green, #22c55e) 45%, transparent); }
:is(#sb, #home, #runtime) .rt-dep.dep-crashed { border-color: color-mix(in srgb, var(--danger, #d9534f) 55%, transparent); color: var(--danger, #d9534f); }
:is(#sb, #home, #runtime) .rt-dep.dep-stopped { color: var(--gray-dim); }
:is(#sb, #home, #runtime) .rt-dep .rt-opt { color: var(--pastel-amber, #f5d8a6); font-size: 9px; }
:is(#sb, #home, #runtime) .rt-agent-row {
  display: flex; align-items: baseline; gap: 8px; min-width: 0;
  padding: 4px 0; border-top: 1px solid var(--border);
}
:is(#sb, #home, #runtime) .rt-agent-row:first-child { border-top: 0; }
:is(#sb, #home, #runtime) .rt-agent-name { width: 110px; flex: none; color: var(--fg); font-size: 11.5px; }
.runtime-panel-demo { width: min(760px, 100%); }
"#;

fn head(st: &str) -> Node {
    let rt = format!("{st}.runtime");
    m("div").class("rt-head").kids(vec![
        Node::icon("plug").class("ph ph-plug rt-ico"),
        m("span").class("rt-title").child(lit("runtime")),
        m("span")
            .class("rt-summary")
            .show(&format!("{rt}.available"))
            .text(&format!(
                "{st}.phaseCount({rt}.state.presets, 'running') + ' running · ' + \
                 ({rt}.state.queue.waiting || 0) + ' queued · default ' + ({rt}.state.default_model || '—')"
            )),
    ])
}

fn unavailable(st: &str) -> Node {
    let rt = format!("{st}.runtime");
    m("p")
        .class("rt-note")
        .show(&format!("!{rt}.available"))
        .text(&format!("'aigw unreachable — ' + ({rt}.error || 'no state')"))
}

fn toolbar(st: &str) -> Node {
    let rt = format!("{st}.runtime");
    let sel = format!("{st}.rtSelected");
    let running = format!("{st}.selRunning({rt}, {sel})");
    m("div")
        .class("rt-toolbar")
        .show(&sel)
        .kids(vec![
            Node::icon("cursor").class("ph ph-cursor rt-tico"),
            m("span").class("rt-sel").text(&sel),
            m("span")
                .class("rt-phase-tag")
                .text(&format!("{st}.selPhase({rt}, {sel})")),
            m("button")
                .attr("type", "button")
                .bind(
                    "class",
                    &format!("({running} ? 'rt-tbtn is-stop' : 'rt-tbtn')"),
                )
                .bind("disabled", &format!("{st}.rtBusy"))
                .on("click", &format!("{st}.togglePreset()"))
                .kids(vec![
                    Node::icon_dyn(&format!("({running} ? 'stop' : 'play')")),
                    m("span").text(&format!("({running} ? 'stop' : 'start')")),
                ]),
            m("span")
                .class("rt-tnote")
                .show(&format!("{st}.rtBusy"))
                .child(lit("working…")),
            m("span")
                .class("rt-terr")
                .show(&format!("{st}.rtError"))
                .text(&format!("{st}.rtError")),
            m("button")
                .class("rt-tclose")
                .attr("type", "button")
                .attr("title", "clear selection")
                .on("click", &format!("{st}.selectPreset('')"))
                .child(Node::icon("x")),
        ])
}

fn presets(st: &str) -> Node {
    let rt = format!("{st}.runtime");
    let row = |kids: Vec<Node>| m("div").class("rt-row").kids(kids);
    m("div").class("rt-section").kids(vec![
        m("div").class("rt-section-head").child(lit("presets")),
        toolbar(st),
        m("div").class("rt-table rt-presets").kids(vec![
            row(vec![
                m("span").child(lit("preset")),
                m("span").child(lit("port")),
                m("span").child(lit("phase")),
                m("span").child(lit("up")),
                m("span").child(lit("flight")),
                m("span").child(lit("rst")),
                m("span").child(lit("log")),
            ])
            .class("rt-row-head"),
            m("div")
                .bind(
                    "class",
                    &format!(
                        "('rt-row' + ({st}.rtSelected === p.alias ? ' is-selected' : ''))"
                    ),
                )
                .for_each(&format!("p in ({rt}.state.presets || [])"))
                .key("p.alias")
                .on("click", &format!("{st}.selectPreset(p.alias)"))
                .kids(vec![
                    m("span").class("rt-name").kids(vec![
                        m("span").text("p.alias"),
                        m("span").class("rt-tag").show("p.exclusive").child(lit("excl")),
                    ]),
                    m("span").text("p.port"),
                    m("span").kids(vec![
                        m("i")
                            .class("ph ph-circle rt-dot")
                            .bind("class", "'ph ph-circle rt-dot p-' + p.phase"),
                        m("span").text("p.phase"),
                    ]),
                    m("span").text(&format!(
                        "p.uptime_secs == null ? '—' : {st}.dur(p.uptime_secs)"
                    )),
                    m("span").text("p.in_flight + ' / ' + p.concurrency"),
                    m("span").text("p.restarts"),
                    m("button")
                        .class("rt-log-btn")
                        .attr("type", "button")
                        .attr("title", "tail this preset's log")
                        .on("click", &format!("$event.stopPropagation(); {st}.loadLog(p.alias)"))
                        .child(lit("tail")),
                ]),
        ]),
    ])
}

fn logbox(st: &str) -> Node {
    m("div")
        .class("rt-logbox")
        .show(&format!("{st}.logAlias"))
        .kids(vec![
            m("div").class("rt-log-head").kids(vec![
                Node::icon("terminal-window"),
                m("span").class("rt-log-alias").text(&format!("{st}.logAlias")),
                m("button")
                    .class("rt-log-close")
                    .attr("type", "button")
                    .attr("title", "close")
                    .on("click", &format!("{st}.closeLog()"))
                    .child(Node::icon("x")),
            ]),
            m("pre").class("rt-logtext").text(&format!("{st}.logText")),
        ])
}

fn pending(st: &str) -> Node {
    let rt = format!("{st}.runtime");
    m("div")
        .class("rt-section")
        .show(&format!("({rt}.state.pending_swaps || []).length > 0"))
        .kids(vec![
            m("div").class("rt-section-head").child(lit("pending swaps")),
            m("div")
                .class("rt-table")
                .kids(vec![m("div")
                    .class("rt-row rt-pending")
                    .for_each(&format!("op in {rt}.state.pending_swaps"))
                    .key("op.id")
                    .kids(vec![
                        m("span").class("rt-name").text("op.target"),
                        m("span").text("op.status"),
                        m("span").text("(op.blockers || []).join(', ')"),
                        m("span").text("op.requested_secs_ago + 's ago'"),
                    ])]),
        ])
}

fn models(st: &str) -> Node {
    let rt = format!("{st}.runtime");
    m("div").class("rt-section").kids(vec![
        m("div").class("rt-section-head").child(lit("models")),
        m("div").class("rt-table rt-models").kids(vec![
            m("div").class("rt-row rt-row-head").kids(vec![
                m("span").child(lit("ref")),
                m("span").child(lit("kind")),
                m("span").child(lit("flight")),
                m("span").child(lit("queue")),
                m("span").child(lit("state")),
            ]),
            m("div")
                .class("rt-row")
                .for_each(&format!("(m, ref) in ({rt}.state.models || {{}})"))
                .key("ref")
                .kids(vec![
                    m("span").class("rt-name").text("ref"),
                    m("span").text("m.kind"),
                    m("span").text("(m.in_flight || 0) + ' / ' + (m.limit || 0)"),
                    m("span").text("m.waiting || 0"),
                    m("span").text("(m.enabled === false ? 'disabled' : 'enabled')"),
                ]),
        ]),
    ])
}

fn sessions(st: &str) -> Node {
    let rt = format!("{st}.runtime");
    m("div")
        .class("rt-section")
        .show(&format!("Object.keys({rt}.state.sessions || {{}}).length > 0"))
        .kids(vec![
            m("div").class("rt-section-head").child(lit("tracked sessions")),
            m("div").class("rt-table rt-sessions").kids(vec![
                m("div").class("rt-row rt-row-head").kids(vec![
                    m("span").child(lit("session")),
                    m("span").child(lit("last model")),
                    m("span").child(lit("finish")),
                    m("span").child(lit("quiet in")),
                ]),
                m("div")
                    .class("rt-row")
                    .for_each(&format!("(s, sid) in ({rt}.state.sessions || {{}})"))
                    .key("sid")
                    .kids(vec![
                        m("span").class("rt-name").text("sid"),
                        m("span").text("s.last_ref || '—'"),
                        m("span").text("s.last_finish || (s.in_flight ? 'in flight' : '—')"),
                        m("span").text(&format!(
                            "s.active ? 'active' : Math.max(0, ({rt}.state.queue.quiet_timeout_secs || 0) - (s.idle_secs || 0)) + 's'"
                        )),
                    ]),
            ]),
        ])
}

fn gates(st: &str) -> Node {
    let rt = format!("{st}.runtime");
    m("div")
        .class("rt-section")
        .show(&format!("({rt}.state.gates || []).length > 0"))
        .kids(vec![
            m("div").class("rt-section-head").child(lit("retention gate")),
            m("div").class("rt-table").kids(vec![m("div")
                .class("rt-row rt-gate-row")
                .for_each(&format!("(g, gi) in ({rt}.state.gates || [])"))
                .key("gi")
                .show("g.open === false")
                .key("g.preset")
                .kids(vec![
                    m("span").class("rt-name").text("g.preset"),
                    m("span").text("(g.closed_because || []).join(', ') || 'closed'"),
                    m("span").text("(g.blockers || []).length ? 'blockers: ' + g.blockers.join(', ') : ''"),
                ])]),
        ])
}

fn deps(st: &str, agents: &str) -> Node {
    let rt = format!("{st}.runtime");
    m("div")
        .class("rt-section")
        .init(&format!("{agents}.loadAgents()"))
        .kids(vec![
            m("div").class("rt-section-head").child(lit("agents & deps")),
            m("div")
                .class("rt-agent-row")
                .for_each(&format!("a in ({agents}.agents || [])"))
                .key("a.name")
                .kids(vec![
                    m("span").class("rt-agent-name").text("a.name"),
                    m("span")
                        .class("rt-deps")
                        .for_each("d in (a.models || [])")
                        .key(&format!("{st}.depRef(d)"))
                        .kids(vec![m("span")
                            .class("rt-dep")
                            .bind(
                                "class",
                                &format!(
                                    "'rt-dep dep-' + {st}.phaseOf({rt}, {st}.depRef(d))"
                                ),
                            )
                            .kids(vec![
                                m("span").text(&format!("{st}.depRef(d)")),
                                m("span")
                                    .class("rt-opt")
                                    .show(&format!("{st}.depOptional(d)"))
                                    .child(lit("opt")),
                            ])]),
                ]),
        ])
}

pub fn parts(st: &str, agents: &str) -> Vec<Node> {
    vec![m("div").class("runtime-panel").kids(vec![
        head(st),
        unavailable(st),
        presets(st),
        logbox(st),
        pending(st),
        models(st),
        sessions(st),
        gates(st),
        deps(st, agents),
    ])]
}

pub fn demo() -> Node {
    m("div")
        .class("runtime-panel-demo")
        .kids(parts(samples::EXPR, samples::EXPR))
}

pub fn register() {
    css::inject("runtime-panel", CSS);
}
pub fn sample() -> JsValue {
    use rustex1_kit::js;
    let preset = |alias: &str, phase: &str, port: f64, flight: f64, restarts: f64, exclusive: bool| {
        let o = js::obj();
        js::set_str(&o, "alias", alias);
        js::set_str(&o, "phase", phase);
        js::set_str(&o, "host", "127.0.0.1");
        js::set_num(&o, "port", port);
        js::set_bool(&o, "enabled", true);
        js::set_num(&o, "concurrency", 1.0);
        js::set_num(&o, "in_flight", flight);
        js::set_bool(&o, "exclusive", exclusive);
        js::set_num(&o, "restarts", restarts);
        js::set_num(&o, "uptime_secs", 9300.0);
        o.into()
    };
    let presets = js_sys::Array::new();
    presets.push(&preset("qwen4-35b-a3b-strata", "running", 1241.0, 1.0, 0.0, true));
    presets.push(&preset("ternary-bonsai-2.5-q2-mtp", "starting", 1240.0, 0.0, 1.0, false));
    presets.push(&preset("paddleocr", "running", 1239.0, 0.0, 0.0, false));
    presets.push(&preset("liquid-450m", "stopped", 1246.0, 0.0, 0.0, false));
    presets.push(&preset("h2o-lightning-4b", "crashed", 1237.0, 0.0, 3.0, false));

    let model = |kind: &str, limit: f64, flight: f64, waiting: f64, enabled: bool| {
        let o = js::obj();
        js::set_str(&o, "kind", kind);
        js::set_num(&o, "limit", limit);
        js::set_num(&o, "in_flight", flight);
        js::set_num(&o, "waiting", waiting);
        js::set_bool(&o, "enabled", enabled);
        o.into()
    };
    let models = js::obj();
    js::set(&models, "local:qwen4-35b-a3b-strata", &model("local", 1.0, 1.0, 4.0, true));
    js::set(&models, "local:ternary-bonsai-2.5-q2-mtp", &model("local", 1.0, 0.0, 0.0, true));
    js::set(&models, "local:paddleocr", &model("local", 2.0, 0.0, 0.0, true));
    js::set(&models, "openrouter:deepseek", &model("remote", 4.0, 0.0, 0.0, true));

    let entry = |target: &str, status: &str, blockers: &[&str], ago: f64| {
        let o = js::obj();
        js::set_str(&o, "id", "op-7");
        js::set_str(&o, "target", target);
        js::set_str(&o, "status", status);
        let list = js_sys::Array::new();
        for b in blockers {
            list.push(&JsValue::from_str(b));
        }
        js::set(&o, "blockers", &list.into());
        js::set_num(&o, "requested_secs_ago", ago);
        o.into()
    };
    let pending = js_sys::Array::new();
    pending.push(&entry("liquid-450m", "pending", &["qwen4-35b-a3b-strata"], 12.0));

    let session = |last_ref: &str, finish: &str, active: bool, idle: f64| {
        let o = js::obj();
        js::set_str(&o, "last_ref", last_ref);
        js::set_str(&o, "last_finish", finish);
        js::set_num(&o, "in_flight", if active { 1.0 } else { 0.0 });
        js::set_bool(&o, "active", active);
        js::set_num(&o, "idle_secs", idle);
        o.into()
    };
    let sessions = js::obj();
    js::set(&sessions, "s-1a2b", &session("local:qwen4-35b-a3b-strata", "", true, 0.0));
    js::set(&sessions, "s-3c4d", &session("local:paddleocr", "length", false, 41.0));

    let gate = |preset: &str, open: bool, blockers: &[&str], because: &[&str]| {
        let o = js::obj();
        js::set_str(&o, "preset", preset);
        js::set_bool(&o, "open", open);
        let bl = js_sys::Array::new();
        for b in blockers {
            bl.push(&JsValue::from_str(b));
        }
        js::set(&o, "blockers", &bl.into());
        let bc = js_sys::Array::new();
        for b in because {
            bc.push(&JsValue::from_str(b));
        }
        js::set(&o, "closed_because", &bc.into());
        o.into()
    };
    let gates = js_sys::Array::new();
    gates.push(&gate("qwen4-35b-a3b-strata", false, &[], &["in-flight"]));
    gates.push(&gate("liquid-450m", true, &["qwen4-35b-a3b-strata"], &[]));

    let queue = js::obj();
    js::set_num(&queue, "waiting", 4.0);
    js::set_num(&queue, "quiet_timeout_secs", 60.0);
    js::set_num(&queue, "keep_warm_secs", 60.0);
    js::set_num(&queue, "max_wait_secs", 600.0);
    let per = js::obj();
    js::set_num(&per, "local:qwen4-35b-a3b-strata", 4.0);
    js::set(&queue, "per_model_waiting", &per.into());
    js::set_str(&queue, "untagged_priority", "low");

    let state = js::obj();
    js::set_str(&state, "service", "aigw");
    js::set_str(&state, "default_model", "local:qwen4-35b-a3b-strata");
    js::set_num(&state, "uptime_secs", 9300.0);
    js::set(&state, "presets", &presets.into());
    js::set(&state, "models", &models.into());
    js::set(&state, "pending_swaps", &pending.into());
    js::set(&state, "sessions", &sessions.into());
    js::set(&state, "gates", &gates.into());
    js::set(&state, "queue", &queue.into());

    let out = js::obj();
    js::set_bool(&out, "available", true);
    js::set(&out, "state", &state.into());
    out.into()
}
