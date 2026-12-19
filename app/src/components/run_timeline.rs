use std::cell::RefCell;

use js_sys::Array;
use rustex1_kit::h::{m, Node};
use rustex1_kit::js;
use rustex1_kit::lifecycle;
use rustex1_kit::mjs;
use rustex1_kit::mjs::Def;
use wasm_bindgen::JsValue;

use crate::components::{list, name_tag};
use crate::css;

const STORE: &str = "timeline";

pub const CSS: &str = r#"
:is(#sb, #home) .tl {
  position: relative; margin: 0 12px 8px; border: 0; border-radius: 10px; overflow: hidden;
  background: var(--bg, #121212); color: var(--muted); font-size: 11.5px; user-select: none; -webkit-user-select: none;
}
:is(#sb, #home) .tl-view { contain: content; }
:is(#sb, #home) .tl-wrap { position: relative; }
:is(#sb, #home) .tl-scroll { touch-action: pan-y; max-height: 232px; overflow-x: hidden; overflow-y: auto; scrollbar-width: thin; overscroll-behavior: contain; }
:is(#sb, #home) .tl-row { display: grid; grid-template-columns: 132px minmax(0, 1fr); min-height: 32px; border-top: 1px solid #2a2a2a; }
:is(#sb, #home) .tl-row.is-head { position: sticky; top: 0; z-index: 4; min-height: 30px; border-top: 0; border-bottom: 1px solid #2a2a2a; background: var(--bg, #121212); }
:is(#sb, #home) .tl-row.is-stages { min-height: 24px; }
:is(#sb, #home) .tl-rows > .tl-row:nth-child(even) { background: color-mix(in srgb, #ffffff 3.5%, transparent); }
:is(#sb, #home) .tl-cell {
  display: flex; align-items: center; gap: 6px; min-width: 0; padding: 0 8px 0 10px;
  border-right: 1px solid #2a2a2a; color: var(--gray); white-space: nowrap;
}
:is(#sb, #home) .tl-cell .name-tag, :is(#sb, #home) .tl-cell .name-tag-who { min-width: 0; }
:is(#sb, #home) .tl-cell .name-tag-who > span { overflow: hidden; text-overflow: ellipsis; }
:is(#sb, #home) .tl-head-cell { justify-content: space-between; color: var(--gray-dim); font-variant-numeric: tabular-nums; }
:is(#sb, #home) .tl-head-text { min-width: 0; overflow: hidden; text-overflow: ellipsis; }
:is(#sb, #home) .tl-reset {
  display: inline-flex; align-items: center; justify-content: center; width: 20px; height: 20px; padding: 0;
  border: 0; border-radius: 4px; background: transparent; color: var(--gray); cursor: pointer;
}
:is(#sb, #home) .tl-reset:hover { background: var(--panel-2); color: var(--text); }
:is(#sb, #home) .tl-track { position: relative; min-width: 0; overflow: hidden; overflow: clip; cursor: crosshair; }
:is(#sb, #home) .tl-span {
  --l: calc((var(--a) - var(--w0)) * var(--z) * 100%);
  --r: calc((var(--b) - var(--w0)) * var(--z) * 100%);
  --x: max(var(--l), min(0%, var(--r) - 12px));
  position: absolute; top: 50%; left: var(--x); width: max(.2%, min(100%, var(--r)) - var(--x));
}
:is(#sb, #home) .tl-tick {
  position: absolute; top: 0; bottom: 0; left: calc((var(--t) - var(--w0)) * var(--z) * 100%); width: 0;
  border-left: 1px solid #2a2a2a;
}
:is(#sb, #home) .tl-tick > span {
  position: absolute; top: 8px; left: 5px; font-size: 11px; line-height: 14px; color: var(--gray-dim);
  font-variant-numeric: tabular-nums; white-space: nowrap;
}
:is(#sb, #home) .tl-tick.is-end > span { left: auto; right: 5px; }
:is(#sb, #home) .tl-tick.is-zero { border-left-color: transparent; }
:is(#sb, #home) .tl-seg {
  height: 4px; min-width: 3px; margin-top: -2px; border-radius: 99px;
  background: var(--c, var(--accent));
}
:is(#sb, #home) .tl-bar {
  height: 20px; min-width: 4px; margin-top: -10px;
  display: flex; align-items: center; gap: 4px; padding: 0 5px; overflow: hidden;
  border: 0; border-radius: 2px; background: var(--c, #6d6f7a); color: #fff; opacity: .8;
  font: inherit; font-size: 10.5px; line-height: 1; white-space: nowrap; text-align: left; cursor: default;
  transition: opacity .12s;
}
:is(#sb, #home) .tl-bar:hover, :is(#sb, #home) .tl-bar:focus-visible { opacity: 1; outline: 0; }
:is(#sb, #home) .tl-bar.has-session { cursor: pointer; }
:is(#sb, #home) .tl-bar > i { flex: 0 0 auto; font-size: 11px; }
:is(#sb, #home) .tl-bar > span { min-width: 0; overflow: hidden; text-overflow: ellipsis; }
:is(#sb, #home) .tl-bar.is-success { --c: #13875c; }
:is(#sb, #home) .tl-bar.is-failure { --c: #c8374f; }
:is(#sb, #home) .tl-bar.is-running { --c: #5b5ee0; }
:is(#sb, #home) .tl-bar.is-running > i { animation: tl-spin 1s linear infinite; }
:is(#sb, #home) .tl-bar.is-blocked { --c: #b27a08; }
:is(#sb, #home) .tl-bar.is-aborted { --c: #6d6f7a; }
:is(#sb, #home) .tl-bar.is-skipped { --c: #4a4c55; }
@keyframes tl-spin { to { transform: rotate(360deg); } }
:is(#sb, #home) .tl-brush {
  display: none; position: absolute; top: 0; bottom: 0; z-index: 6; pointer-events: none;
  border-left: 1px solid var(--accent); border-right: 1px solid var(--accent);
  background: color-mix(in srgb, var(--accent) 16%, transparent);
}
:is(#sb, #home) .tl-hair {
  display: none; position: absolute; top: 0; bottom: 0; z-index: 5; width: 2px; margin-left: -1px;
  pointer-events: none; background: #4a4de0;
}
:is(#sb, #home) .tl-pill {
  display: none; position: absolute; top: 5px; z-index: 7; padding: 1px 8px; border-radius: 99px; transform: translateX(-50%);
  pointer-events: none; background: #4a4de0; color: #fff; font-size: 11px; line-height: 16px; white-space: nowrap;
  font-variant-numeric: tabular-nums;
}
:is(#sb, #home) .tl-ov { display: grid; grid-template-columns: 132px minmax(0, 1fr); border-top: 1px solid #2a2a2a; }
:is(#sb, #home) .tl-ov-cell { min-width: 0; padding: 6px 0 5px; }
:is(#sb, #home) .tl-ov-track { position: relative; height: 16px; cursor: pointer; touch-action: none; }
:is(#sb, #home) .tl-ov-track::before {
  content: ""; position: absolute; left: 0; right: 0; top: 50%; height: 4px; margin-top: -2px; border-radius: 99px;
  background: color-mix(in srgb, #ffffff 10%, transparent);
}
:is(#sb, #home) .tl-ov-thumb {
  position: absolute; top: 50%; left: calc(var(--w0) * 100%); width: calc(100% / var(--z));
  height: 4px; margin-top: -2px; border-radius: 99px; background: var(--gray-dim);
  cursor: grab; touch-action: none;
}
:is(#sb, #home) .tl-ov-thumb::after { content: ""; position: absolute; left: 0; right: 0; top: -6px; bottom: -6px; }
:is(#sb, #home) .tl-ov-handle {
  position: absolute; top: 50%; width: 14px; height: 14px; margin: -7px 0 0 -7px; box-sizing: border-box;
  border: 0; border-radius: 50%; background: transparent; cursor: ew-resize; touch-action: none;
}
:is(#sb, #home) .tl-ov-handle.is-left { left: calc(var(--w0) * 100%); }
:is(#sb, #home) .tl-ov-handle.is-right { left: calc(var(--w0) * 100% + 100% / var(--z)); }
:is(#sb, #home) .tl-tip {
  position: fixed; z-index: 100000; width: 300px; max-width: calc(100vw - 16px); box-sizing: border-box; padding: 12px;
  border: 1px solid #2a2a2a; border-radius: 8px; background: #121212; color: var(--text);
  box-shadow: 0 12px 16px -4px rgba(0, 0, 0, .55), 0 4px 6px -2px rgba(0, 0, 0, .4); pointer-events: none;
}
:is(#sb, #home) .tl-tip-title { display: block; font-size: 13px; font-weight: 600; line-height: 1.3; }
:is(#sb, #home) .tl-tip-sub { display: flex; flex-wrap: wrap; align-items: center; gap: 2px 6px; margin-top: 4px; font-weight: 500; color: var(--gray-dim); }
:is(#sb, #home) .tl-tip-state { display: inline-flex; align-items: center; gap: 4px; font-weight: 600; color: var(--c); }
:is(#sb, #home) .tl-tip-state.is-success { --c: #3ecf8e; }
:is(#sb, #home) .tl-tip-state.is-failure { --c: #ff6b81; }
:is(#sb, #home) .tl-tip-state.is-running { --c: #8f91ff; }
:is(#sb, #home) .tl-tip-state.is-blocked { --c: #e0a526; }
:is(#sb, #home) .tl-tip-state.is-aborted, :is(#sb, #home) .tl-tip-state.is-skipped { --c: #9a9ca6; }
:is(#sb, #home) .tl-tip-body { display: flex; flex-direction: column; gap: 8px; margin-top: 10px; padding-top: 10px; border-top: 1px solid #2a2a2a; font-size: 12px; }
:is(#sb, #home) .tl-tip-none { color: var(--gray-dim); font-size: 12.5px; }
:is(#sb, #home) .tl-tip-use { display: flex; flex-direction: column; gap: 1px; min-width: 0; }
:is(#sb, #home) .tl-tip-use > b { font-weight: 500; font-family: var(--mono, monospace); font-size: 11px; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
:is(#sb, #home) .tl-tip-use > span { color: var(--gray-dim); }
:is(#sb, #home) .tl-tip-hint { color: var(--gray-dim); font-size: 11px; }
@media (pointer: coarse) {
  :is(#sb, #home) .tl-row { min-height: 42px; }
  :is(#sb, #home) .tl-row.is-head { min-height: 38px; }
  :is(#sb, #home) .tl-row.is-stages { min-height: 30px; }
  :is(#sb, #home) .tl-bar { height: 30px; margin-top: -15px; min-width: 10px; font-size: 11.5px; }
  :is(#sb, #home) .tl-reset { width: 34px; height: 34px; }
  :is(#sb, #home) .tl-ov-cell { padding: 8px 0; }
  :is(#sb, #home) .tl-ov-track { height: 32px; }
  :is(#sb, #home) .tl-ov-handle { width: 32px; height: 32px; margin: -16px 0 0 -16px; }
  :is(#sb, #home) .tl-ov-thumb { height: 6px; margin-top: -3px; }
  :is(#sb, #home) .tl-ov-thumb::after { top: -13px; bottom: -13px; }
}
.tl-demo { width: min(820px, 100%); }
"#;

#[derive(Default, Clone)]
struct Geo {
    key: String,
    total: f64,
}

#[derive(Clone, PartialEq)]
struct View {
    key: String,
    w0: f64,
    w1: f64,
}

struct Cached {
    detail: JsValue,
    now: f64,
    view: Option<View>,
    out: JsValue,
}

const SETTLE_MS: f64 = 180.0;
const MAX_STALE_MS: f64 = 1500.0;

#[derive(Clone, Copy, PartialEq)]
enum Part {
    Brush,
    Left,
    Right,
    Move,
}

#[derive(Clone)]
struct Drag {
    part: Part,
    x0: f64,
    left: f64,
    width: f64,
    w0: f64,
    w1: f64,
    moved: bool,
}

#[derive(Clone)]
struct Touch {
    id: f64,
    x: f64,
}

#[derive(Clone)]
struct Pinch {
    d0: f64,
    span0: f64,
    anchor: f64,
    left: f64,
    width: f64,
}

#[derive(Clone)]
struct Pan {
    x0: f64,
    w0: f64,
    w1: f64,
    width: f64,
    moved: bool,
}

thread_local! {
    static VIEW: RefCell<Option<View>> = const { RefCell::new(None) };
    static CACHE: RefCell<Option<Cached>> = const { RefCell::new(None) };
    static SETTLE: std::cell::Cell<Option<(f64, f64)>> = const { std::cell::Cell::new(None) };
    static TOUCHES: RefCell<Vec<Touch>> = const { RefCell::new(Vec::new()) };
    static PINCH: RefCell<Option<Pinch>> = const { RefCell::new(None) };
    static PAN: RefCell<Option<Pan>> = const { RefCell::new(None) };
    static TAP: std::cell::Cell<(f64, f64)> = const { std::cell::Cell::new((0.0, 0.0)) };
    static TOUCHING: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    static GEO: RefCell<Geo> = RefCell::new(Geo::default());
    static DRAG: RefCell<Option<Drag>> = const { RefCell::new(None) };
}

const STEPS: [f64; 22] = [
    100.0, 200.0, 500.0, 1_000.0, 2_000.0, 5_000.0, 10_000.0, 15_000.0, 30_000.0, 60_000.0, 120_000.0, 300_000.0, 600_000.0,
    900_000.0, 1_800_000.0, 3_600_000.0, 7_200_000.0, 10_800_000.0, 21_600_000.0, 43_200_000.0, 86_400_000.0, 172_800_000.0,
];

fn ms(iso: &str) -> f64 {
    if iso.is_empty() {
        return f64::NAN;
    }
    js_sys::Date::parse(iso)
}

pub fn duration(ms: f64) -> String {
    if !ms.is_finite() || ms < 0.0 {
        return String::new();
    }
    if ms < 1000.0 {
        return format!("{}ms", ms.round() as i64);
    }
    let s = ms / 1000.0;
    if s < 60.0 {
        return format!("{s:.1}s");
    }
    let whole = s.round() as i64;
    if whole < 3600 {
        return format!("{}m {}s", whole / 60, whole % 60);
    }
    format!("{}h {}m", whole / 3600, (whole % 3600) / 60)
}

fn trim(v: f64) -> String {
    let s = format!("{v:.1}");
    s.trim_end_matches('0').trim_end_matches('.').to_string()
}

fn rel(ms: f64, step: f64) -> String {
    if ms.abs() < 1.0 {
        return "0".to_string();
    }
    if step < 1000.0 {
        return format!("{}s", trim(ms / 1000.0));
    }
    let secs = (ms / 1000.0).round() as i64;
    let (h, mi, s) = (secs / 3600, (secs % 3600) / 60, secs % 60);
    let mut parts = Vec::new();
    if h > 0 {
        parts.push(format!("{h}h"));
    }
    if mi > 0 {
        parts.push(format!("{mi}m"));
    }
    if s > 0 {
        parts.push(format!("{s}s"));
    }
    parts.join(" ")
}

fn at_label(ms: f64) -> String {
    if ms < 50.0 {
        "0s".to_string()
    } else {
        duration(ms)
    }
}

fn tokens(n: f64) -> String {
    if n >= 1e6 {
        format!("{}M", trim(n / 1e6))
    } else if n >= 1e3 {
        format!("{}k", trim(n / 1e3))
    } else {
        format!("{}", n as i64)
    }
}

fn clock(t: f64) -> String {
    let d = js_sys::Date::new(&JsValue::from_f64(t));
    format!("{:02}:{:02}:{:02}", d.get_hours(), d.get_minutes(), d.get_seconds())
}

fn state_label(state: &str) -> &'static str {
    match state {
        "success" => "Completed",
        "failure" => "Failed",
        "aborted" => "Aborted",
        "blocked" => "Blocked",
        "skipped" => "Skipped",
        _ => "Running",
    }
}

fn state_icon(state: &str) -> &'static str {
    match state {
        "success" => "check",
        "failure" => "x",
        "aborted" => "prohibit",
        "blocked" => "pause",
        "skipped" => "minus",
        _ => "circle-notch",
    }
}

fn view(total: f64, key: &str) -> (f64, f64, bool) {
    if let Some(v) = VIEW.with(|v| v.borrow().clone()).filter(|v| v.key == key) {
        let w0 = v.w0.clamp(0.0, total);
        let w1 = v.w1.clamp(w0, total);
        if w1 - w0 > 1.0 && w1 - w0 < total - 1.0 {
            return (w0, w1, true);
        }
    }
    (0.0, total, false)
}

fn view_style(w0: f64, w1: f64, total: f64) -> String {
    format!("--w0: {:.8}; --z: {:.6}", w0 / total, total / (w1 - w0))
}

pub fn layout(detail: &JsValue) -> JsValue {
    let now = (js_sys::Date::now() / 1000.0).floor() * 1000.0;
    let view = VIEW.with(|v| v.borrow().clone());
    let hit = CACHE.with(|c| {
        c.borrow()
            .as_ref()
            .filter(|c| c.detail == *detail && c.view == view && (c.now == 0.0 || c.now == now))
            .map(|c| c.out.clone())
    });
    if let Some(out) = hit {
        return out;
    }
    let (out, open) = build(detail, now);
    CACHE.with(|c| {
        *c.borrow_mut() = Some(Cached { detail: detail.clone(), now: if open { now } else { 0.0 }, view, out: out.clone() })
    });
    out
}

fn build(detail: &JsValue, now: f64) -> (JsValue, bool) {
    let out = js::obj();
    let visits = list(&js::get(detail, "timeline"));
    let mut any_open = false;
    let mut t0 = f64::INFINITY;
    let mut t1 = f64::NEG_INFINITY;
    let mut spans: Vec<(JsValue, f64, f64)> = Vec::new();
    for v in visits.iter() {
        let start = ms(&js::get_str(&v, "start"));
        if !start.is_finite() {
            continue;
        }
        let end = ms(&js::get_str(&v, "end"));
        any_open |= !end.is_finite();
        let end = if end.is_finite() { end } else { now.max(start) };
        t0 = t0.min(start);
        t1 = t1.max(end);
        spans.push((v, start, end));
    }
    let out_rows = Array::new();
    if spans.is_empty() {
        js::set(&out, "rows", &out_rows.into());
        js::set(&out, "stages", &Array::new().into());
        js::set(&out, "ticks", &Array::new().into());
        js::set_str(&out, "span", "");
        js::set_bool(&out, "zoomed", false);
        js::set_str(&out, "view", &view_style(0.0, 1.0, 1.0));
        return (out.into(), false);
    }
    let total = (t1 - t0).max(1.0);
    let key = format!("{}|{}", js::get_str(&js::get(detail, "run"), "id"), t0 as i64);
    GEO.with(|g| *g.borrow_mut() = Geo { key: key.clone(), total });
    let (w0, w1, zoomed) = view(total, &key);
    let span = w1 - w0;
    let frac = |t: f64| (t - t0) / total;

    let mut rows: Vec<(String, bool, String, Array)> = Vec::new();
    let stages = Array::new();
    for (i, (v, start, end)) in spans.iter().enumerate() {
        let scope = js::get_bool(v, "scope");
        let coordinator = js::get_bool(v, "coordinator");
        let stage = js::get_str(v, "stage");
        let worker = js::get_str(v, "worker");
        let agent = !scope && !worker.is_empty();
        let label = if agent { worker.clone() } else { stage.clone() };
        let open = js::is_missing(&js::get(v, "end"));
        let raw = js::get_str(v, "state");
        let state = if raw.is_empty() || (open && raw != "blocked") { "running".to_string() } else { raw };
        let session = js::get_str(v, "session");
        let path = js::get_str(v, "path");
        let visit = js::get_num(v, "visit") as i64;
        let color = format!("var({}, var(--accent))", crate::helpers::stage_var(&path));

        let place = format!("--a: {:.8}; --b: {:.8}", frac(*start), frac(*end));
        if !scope && !coordinator {
            let seg = js::obj();
            js::set_str(&seg, "key", &format!("s{i}"));
            js::set_str(&seg, "style", &format!("{place}; --c: {color}"));
            js::set_str(&seg, "title", &format!("{stage} · {}", duration(end - start)));
            stages.push(&seg.into());
        }

        let tip = js::obj();
        let title = if coordinator {
            format!("{label} · run")
        } else if visit > 1 {
            format!("{label} · {stage} · visit {visit}")
        } else if agent {
            format!("{label} · {stage}")
        } else {
            stage.clone()
        };
        js::set_str(&tip, "title", &title);
        js::set_str(&tip, "state", &state);
        js::set_str(&tip, "stateLabel", state_label(&state));
        js::set_str(&tip, "icon", state_icon(&state));
        js::set_str(&tip, "range", &format!("{} → {}", at_label(start - t0), if open { "now".to_string() } else { at_label(end - t0) }));
        js::set_str(&tip, "duration", &duration(end - start));
        js::set_str(&tip, "clock", &format!("{} – {}", clock(*start), if open { "now".to_string() } else { clock(*end) }));
        js::set_str(&tip, "session", &session);
        let usage = Array::new();
        for u in list(&js::get(v, "usage")).iter() {
            let row = js::obj();
            js::set_str(&row, "model", &js::get_str(&u, "model"));
            js::set_str(
                &row,
                "tokens",
                &format!("{} in · {} out", tokens(js::get_num(&u, "inputTokens")), tokens(js::get_num(&u, "outputTokens"))),
            );
            usage.push(&row.into());
        }
        js::set(&tip, "usage", &usage.into());

        let b = js::obj();
        js::set_str(&b, "key", &format!("b{i}"));
        js::set_str(&b, "text", &if coordinator { "run".to_string() } else { stage.clone() });
        js::set_str(&b, "icon", state_icon(&state));
        js::set_str(&b, "session", &session);
        js::set_str(&b, "cls", &format!("tl-span tl-bar is-{state}{}", if session.is_empty() { "" } else { " has-session" }));
        js::set_str(&b, "style", &place);
        js::set(&b, "tip", &tip.into());
        match rows.iter().find(|(l, ..)| l == &label) {
            Some((_, _, _, bars)) => {
                bars.push(&b.into());
            }
            None => {
                let bars = Array::new();
                bars.push(&b.into());
                rows.push((label, agent, color, bars));
            }
        }
    }
    for (label, agent, color, bars) in rows {
        let r = js::obj();
        js::set_str(&r, "key", &label);
        js::set_str(&r, "label", &label);
        js::set_bool(&r, "agent", agent);
        js::set_str(&r, "accent", &color);
        js::set(&r, "bars", &bars.into());
        out_rows.push(&r.into());
    }

    let want = span / 6.0;
    let step = STEPS.iter().copied().find(|s| *s >= want).unwrap_or(STEPS[STEPS.len() - 1]);
    let ticks = Array::new();
    let mut k = ((w0 - span).max(0.0) / step).ceil();
    let last = (w1 + span).min(total);
    while k * step <= last {
        let t = k * step;
        let tick = js::obj();
        js::set_str(&tick, "key", &format!("t{}", k as i64));
        js::set_str(
            &tick,
            "cls",
            &format!("tl-tick{}{}", if t > total - span * 0.12 { " is-end" } else { "" }, if t < 1.0 { " is-zero" } else { "" }),
        );
        js::set_str(&tick, "style", &format!("--t: {:.8}", t / total));
        js::set_str(&tick, "label", &rel(t, step));
        ticks.push(&tick.into());
        k += 1.0;
    }

    js::set(&out, "rows", &out_rows.into());
    js::set(&out, "stages", &stages.into());
    js::set(&out, "ticks", &ticks.into());
    js::set_str(&out, "span", &duration(total));
    js::set_str(&out, "visible", &duration(span));
    js::set_bool(&out, "zoomed", zoomed);
    js::set_str(&out, "view", &view_style(w0, w1, total));
    (out.into(), any_open)
}

fn geo() -> Geo {
    GEO.with(|g| g.borrow().clone())
}

fn px(ev: &JsValue, key: &str) -> f64 {
    js::get_num(ev, key)
}

fn delta(ev: &JsValue, key: &str) -> f64 {
    let d = js::get_num(ev, key);
    match js::get_num(ev, "deltaMode") as i64 {
        1 => d * 16.0,
        2 => d * 120.0,
        _ => d,
    }
}

fn ruler_rect(scroll: &JsValue) -> Option<(f64, f64)> {
    let el = js::query_within(scroll, ".tl-ruler")?;
    let r = js::call(&el, "getBoundingClientRect", &[]);
    let w = js::get_num(&r, "width");
    if w <= 0.0 {
        return None;
    }
    Some((js::get_num(&r, "left"), w))
}

fn set_view(w0: f64, w1: f64) {
    let g = geo();
    let total = g.total;
    if total <= 0.0 {
        return;
    }
    let min = (total / 2000.0).max(200.0).min(total);
    let span = (w1 - w0).clamp(min, total);
    let w0 = w0.clamp(0.0, total - span);
    let next = (span < total - 1.0).then(|| View { key: g.key, w0, w1: w0 + span });
    VIEW.with(|v| *v.borrow_mut() = next);
    paint();
    set_tip_off();
    settle();
}

fn paint() {
    let g = geo();
    if g.total <= 0.0 {
        return;
    }
    let (w0, w1) = current(g.total);
    let style = JsValue::from_str(&view_style(w0, w1, g.total));
    let Some(nodes) = js::query_all(".tl-view") else {
        return;
    };
    for el in Array::from(&nodes).iter() {
        js::call(&el, "setAttribute", &[JsValue::from_str("style"), style.clone()]);
    }
}

fn settle() {
    let now = js_sys::Date::now();
    let waiting = SETTLE.with(|s| s.get());
    SETTLE.with(|s| s.set(Some((waiting.map_or(now, |w| w.0), now))));
    if waiting.is_none() {
        lifecycle::after(SETTLE_MS, settled);
    }
}

fn settled() {
    let Some((first, last)) = SETTLE.with(|s| s.get()) else {
        return;
    };
    let now = js_sys::Date::now();
    let idle = now - last;
    if idle < SETTLE_MS - 10.0 && now - first < MAX_STALE_MS {
        lifecycle::after(SETTLE_MS - idle, settled);
        return;
    }
    commit();
}

fn commit() {
    SETTLE.with(|s| s.set(None));
    mjs::redraw();
    paint();
}

fn current(total: f64) -> (f64, f64) {
    let g = geo();
    let (w0, w1, _) = view(total, &g.key);
    (w0, w1)
}

fn wheel(_this: JsValue, args: Array) -> JsValue {
    let ev = js::arg(&args, 0);
    let scroll = js::get(&ev, "currentTarget");
    let g = geo();
    if g.total <= 0.0 {
        return JsValue::UNDEFINED;
    }
    let Some((left, width)) = ruler_rect(&scroll) else {
        return JsValue::UNDEFINED;
    };
    let (w0, w1) = current(g.total);
    let span = w1 - w0;
    let ctrl = js::get_bool(&ev, "ctrlKey") || js::get_bool(&ev, "metaKey");
    let shift = js::get_bool(&ev, "shiftKey");
    let dx = delta(&ev, "deltaX");
    let dy = delta(&ev, "deltaY");
    if ctrl {
        js::call(&ev, "preventDefault", &[]);
        let f = ((px(&ev, "clientX") - left) / width).clamp(0.0, 1.0);
        let next = (span * (dy * 0.0022).exp()).clamp(1.0, g.total);
        let anchor = w0 + f * span;
        set_view(anchor - f * next, anchor + (1.0 - f) * next);
    } else if shift || dx.abs() > dy.abs() {
        js::call(&ev, "preventDefault", &[]);
        let d = if dx != 0.0 { dx } else { dy };
        let shift_ms = d / width * span;
        set_view(w0 + shift_ms, w1 + shift_ms);
    }
    JsValue::UNDEFINED
}

fn hide_overlay(scroll: &JsValue) {
    if let Some(wrap) = some(js::get(scroll, "parentElement")) {
        for sel in [".tl-hair", ".tl-pill"] {
            if let Some(el) = js::query_within(&wrap, sel) {
                js::set_str(&js::get(&el, "style"), "display", "none");
            }
        }
    }
}

fn some(v: JsValue) -> Option<JsValue> {
    if v.is_null() || v.is_undefined() {
        None
    } else {
        Some(v)
    }
}

fn place(scroll: &JsValue, x: f64) {
    let Some(wrap) = some(js::get(scroll, "parentElement")) else {
        return;
    };
    let Some((left, width)) = ruler_rect(scroll) else {
        return;
    };
    let g = geo();
    if g.total <= 0.0 {
        return;
    }
    let f = ((x - left) / width).clamp(0.0, 1.0);
    let (w0, w1) = current(g.total);
    let wr = js::call(&wrap, "getBoundingClientRect", &[]);
    let at = x.clamp(left, left + width) - js::get_num(&wr, "left");
    if let Some(el) = js::query_within(&wrap, ".tl-hair") {
        let st = js::get(&el, "style");
        js::set_str(&st, "display", "block");
        js::set_str(&st, "left", &format!("{at}px"));
    }
    if let Some(el) = js::query_within(&wrap, ".tl-pill") {
        let st = js::get(&el, "style");
        js::set_str(&st, "display", "block");
        js::set_str(&st, "left", &format!("{at}px"));
        js::set_text(&el, &at_label(w0 + f * (w1 - w0)));
    }
}

fn brush_to(scroll: &JsValue, x_a: f64, x_b: f64) {
    let Some(wrap) = some(js::get(scroll, "parentElement")) else {
        return;
    };
    let Some(el) = js::query_within(&wrap, ".tl-brush") else {
        return;
    };
    let wr = js::call(&wrap, "getBoundingClientRect", &[]);
    let base = js::get_num(&wr, "left");
    let (lo, hi) = (x_a.min(x_b), x_a.max(x_b));
    let st = js::get(&el, "style");
    js::set_str(&st, "display", "block");
    js::set_str(&st, "left", &format!("{}px", lo - base));
    js::set_str(&st, "width", &format!("{}px", hi - lo));
}

fn brush_off(scroll: &JsValue) {
    if let Some(wrap) = some(js::get(scroll, "parentElement")) {
        if let Some(el) = js::query_within(&wrap, ".tl-brush") {
            js::set_str(&js::get(&el, "style"), "display", "none");
        }
    }
}

fn is_touch(ev: &JsValue) -> bool {
    js::get_str(ev, "pointerType") == "touch"
}

fn capture(scroll: &JsValue, id: f64) {
    js::call(scroll, "setPointerCapture", &[JsValue::from_f64(id)]);
}

fn on_chrome(ev: &JsValue) -> bool {
    let target = js::get(ev, "target");
    !js::is_missing(&target)
        && !js::call(&target, "closest", &[JsValue::from_str(".tl-bar, .tl-cell, .tl-reset")]).is_null()
}

fn touch_down(ev: &JsValue) {
    let scroll = js::get(ev, "currentTarget");
    let Some((left, width)) = ruler_rect(&scroll) else {
        return;
    };
    let target = js::get(ev, "target");
    if !js::is_missing(&target) && js::call(&target, "closest", &[JsValue::from_str(".tl-bar")]).is_null() {
        set_tip_off();
    }
    let trusted = js::get_bool(ev, "isTrusted");
    let id = js::get_num(ev, "pointerId");
    let x = px(ev, "clientX");
    let count = TOUCHES.with(|t| {
        let mut t = t.borrow_mut();
        t.retain(|p| p.id != id);
        t.push(Touch { id, x });
        t.len()
    });
    let g = geo();
    let (w0, w1) = current(g.total);
    if count == 2 {
        let pts = TOUCHES.with(|t| t.borrow().clone());
        let d0 = (pts[0].x - pts[1].x).abs().max(1.0);
        let f = (((pts[0].x + pts[1].x) / 2.0 - left) / width).clamp(0.0, 1.0);
        PINCH.with(|p| *p.borrow_mut() = Some(Pinch { d0, span0: w1 - w0, anchor: w0 + f * (w1 - w0), left, width }));
        PAN.with(|p| *p.borrow_mut() = None);
        TAP.with(|t| t.set((0.0, 0.0)));
        if trusted {
            for p in &pts {
                capture(&scroll, p.id);
            }
        }
        set_tip_off();
    } else if count == 1 {
        PAN.with(|p| *p.borrow_mut() = Some(Pan { x0: x, w0, w1, width, moved: false }));
    }
}

fn touch_move(ev: &JsValue) {
    let id = js::get_num(ev, "pointerId");
    let x = px(ev, "clientX");
    TOUCHES.with(|t| {
        if let Some(p) = t.borrow_mut().iter_mut().find(|p| p.id == id) {
            p.x = x;
        }
    });
    let g = geo();
    if let Some(pi) = PINCH.with(|p| p.borrow().clone()) {
        let pts = TOUCHES.with(|t| t.borrow().clone());
        if pts.len() < 2 {
            return;
        }
        let d = (pts[0].x - pts[1].x).abs().max(1.0);
        let f = (((pts[0].x + pts[1].x) / 2.0 - pi.left) / pi.width).clamp(0.0, 1.0);
        let span = (pi.span0 * pi.d0 / d).clamp(1.0, g.total);
        set_view(pi.anchor - f * span, pi.anchor + (1.0 - f) * span);
        return;
    }
    let pan = PAN.with(|p| p.borrow().clone());
    if let Some(mut pan) = pan {
        let dx = x - pan.x0;
        if !pan.moved && dx.abs() > 6.0 {
            pan.moved = true;
            if js::get_bool(ev, "isTrusted") {
                capture(&js::get(ev, "currentTarget"), id);
            }
        }
        if pan.moved {
            let shift = -dx / pan.width * (pan.w1 - pan.w0);
            set_view(pan.w0 + shift, pan.w1 + shift);
        }
        PAN.with(|p| *p.borrow_mut() = Some(pan));
    }
}

fn touch_up(ev: &JsValue, cancelled: bool) {
    let id = js::get_num(ev, "pointerId");
    let remaining = TOUCHES.with(|t| {
        let mut t = t.borrow_mut();
        t.retain(|p| p.id != id);
        t.clone()
    });
    let g = geo();
    if PINCH.with(|p| p.borrow().is_some()) {
        if remaining.len() < 2 {
            PINCH.with(|p| *p.borrow_mut() = None);
            PAN.with(|p| *p.borrow_mut() = None);
            if let Some(last) = remaining.first() {
                let scroll = js::get(ev, "currentTarget");
                let width = ruler_rect(&scroll).map(|r| r.1).unwrap_or(1.0);
                let (w0, w1) = current(g.total);
                PAN.with(|p| *p.borrow_mut() = Some(Pan { x0: last.x, w0, w1, width, moved: true }));
            }
        }
        return;
    }
    if !remaining.is_empty() {
        return;
    }
    let pan = PAN.with(|p| p.borrow_mut().take());
    if cancelled {
        return;
    }
    let Some(pan) = pan.filter(|p| !p.moved) else {
        return;
    };
    if on_chrome(ev) {
        return;
    }
    let scroll = js::get(ev, "currentTarget");
    let Some((left, width)) = ruler_rect(&scroll) else {
        return;
    };
    let now = js_sys::Date::now();
    let (last, at) = TAP.with(|t| t.get());
    if now - last < 320.0 && (pan.x0 - at).abs() < 30.0 {
        TAP.with(|t| t.set((0.0, 0.0)));
        let (w0, w1) = current(g.total);
        let span = (w1 - w0) / 2.0;
        let f = ((pan.x0 - left) / width).clamp(0.0, 1.0);
        let anchor = w0 + f * (w1 - w0);
        set_view(anchor - f * span, anchor + (1.0 - f) * span);
        commit();
    } else {
        TAP.with(|t| t.set((now, pan.x0)));
    }
}

fn down(_this: JsValue, args: Array) -> JsValue {
    let ev = js::arg(&args, 0);
    if is_touch(&ev) {
        TOUCHING.with(|t| t.set(true));
        touch_down(&ev);
        return JsValue::UNDEFINED;
    }
    TOUCHING.with(|t| t.set(false));
    if js::get_num(&ev, "button") != 0.0 || !js::get_bool(&ev, "isPrimary") {
        return JsValue::UNDEFINED;
    }
    let scroll = js::get(&ev, "currentTarget");
    let Some((left, width)) = ruler_rect(&scroll) else {
        return JsValue::UNDEFINED;
    };
    let x = px(&ev, "clientX");
    if x < left || x > left + width {
        return JsValue::UNDEFINED;
    }
    let g = geo();
    let (w0, w1) = current(g.total);
    DRAG.with(|d| *d.borrow_mut() = Some(Drag { part: Part::Brush, x0: x, left, width, w0, w1, moved: false }));
    JsValue::UNDEFINED
}

fn move_(_this: JsValue, args: Array) -> JsValue {
    let ev = js::arg(&args, 0);
    if is_touch(&ev) {
        touch_move(&ev);
        return JsValue::UNDEFINED;
    }
    let scroll = js::get(&ev, "currentTarget");
    let x = px(&ev, "clientX");
    let drag = DRAG.with(|d| d.borrow().clone());
    let Some(mut drag) = drag.filter(|d| d.part == Part::Brush) else {
        match ruler_rect(&scroll) {
            Some((left, width)) if x >= left && x <= left + width => place(&scroll, x),
            _ => hide_overlay(&scroll),
        }
        return JsValue::UNDEFINED;
    };
    if !drag.moved && (x - drag.x0).abs() > 3.0 {
        drag.moved = true;
        js::call(&scroll, "setPointerCapture", &[JsValue::from_f64(js::get_num(&ev, "pointerId"))]);
        set_tip_off();
    }
    if drag.moved {
        let a = drag.x0.clamp(drag.left, drag.left + drag.width);
        let b = x.clamp(drag.left, drag.left + drag.width);
        brush_to(&scroll, a, b);
        place(&scroll, x);
        DRAG.with(|d| *d.borrow_mut() = Some(drag));
    }
    JsValue::UNDEFINED
}

fn up(_this: JsValue, args: Array) -> JsValue {
    let ev = js::arg(&args, 0);
    if is_touch(&ev) {
        touch_up(&ev, false);
        return JsValue::UNDEFINED;
    }
    let scroll = js::get(&ev, "currentTarget");
    let drag = DRAG.with(|d| d.borrow_mut().take());
    brush_off(&scroll);
    if let Some(d) = drag.filter(|d| d.part == Part::Brush && d.moved) {
        let x = px(&ev, "clientX").clamp(d.left, d.left + d.width);
        let span = d.w1 - d.w0;
        let ta = d.w0 + (d.x0.clamp(d.left, d.left + d.width) - d.left) / d.width * span;
        let tb = d.w0 + (x - d.left) / d.width * span;
        set_view(ta.min(tb), ta.max(tb));
        commit();
    }
    JsValue::UNDEFINED
}

fn cancel(_this: JsValue, args: Array) -> JsValue {
    let ev = js::arg(&args, 0);
    if is_touch(&ev) {
        touch_up(&ev, true);
        return JsValue::UNDEFINED;
    }
    let scroll = js::get(&ev, "currentTarget");
    DRAG.with(|d| *d.borrow_mut() = None);
    brush_off(&scroll);
    JsValue::UNDEFINED
}

fn leave(_this: JsValue, args: Array) -> JsValue {
    let ev = js::arg(&args, 0);
    if is_touch(&ev) {
        return JsValue::UNDEFINED;
    }
    if DRAG.with(|d| d.borrow().is_some()) {
        return JsValue::UNDEFINED;
    }
    hide_overlay(&js::get(&ev, "currentTarget"));
    JsValue::UNDEFINED
}

fn reset(_this: JsValue, args: Array) -> JsValue {
    let ev = js::arg(&args, 0);
    let target = js::get(&ev, "target");
    if !js::is_missing(&target) && !js::call(&target, "closest", &[JsValue::from_str(".tl-bar, .tl-cell")]).is_null() {
        return JsValue::UNDEFINED;
    }
    reset_view(JsValue::UNDEFINED, Array::new())
}

fn reset_view(_this: JsValue, _args: Array) -> JsValue {
    VIEW.with(|v| *v.borrow_mut() = None);
    set_tip_off();
    commit();
    JsValue::UNDEFINED
}

fn set_tip_off() -> bool {
    let s = mjs::store_ref(STORE);
    if js::get_bool(&js::get(&s, "tip"), "on") {
        let t = js::obj();
        js::set_bool(&t, "on", false);
        js::set(&s, "tip", &t.into());
        return true;
    }
    false
}

fn show_tip(el: &JsValue, bar: &JsValue) {
    let data = js::get(bar, "tip");
    if js::is_missing(&data) {
        return;
    }
    let r = js::call(el, "getBoundingClientRect", &[]);
    let (vw, vh) = (js::get_num(&js::global(), "innerWidth"), js::get_num(&js::global(), "innerHeight"));
    let w = 300.0_f64.min(vw - 16.0);
    let left = js::get_num(&r, "left").clamp(8.0, (vw - w - 8.0).max(8.0));
    let below = js::get_num(&r, "bottom") + 8.0;
    let est = 150.0;
    let style = if below + est > vh {
        format!("left: {left}px; bottom: {}px", vh - js::get_num(&r, "top") + 8.0)
    } else {
        format!("left: {left}px; top: {below}px")
    };
    let t = js::obj();
    js::set_bool(&t, "on", true);
    js::set_str(&t, "style", &style);
    js::set_str(&t, "key", &js::get_str(bar, "key"));
    for k in ["title", "state", "stateLabel", "icon", "range", "duration", "clock", "session"] {
        js::set_str(&t, k, &js::get_str(&data, k));
    }
    let verb = if TOUCHING.with(|t| t.get()) { "Tap again" } else { "Click" };
    js::set_str(&t, "hint", &format!("{verb} to open the worker session"));
    js::set(&t, "usage", &js::get(&data, "usage"));
    js::set(&mjs::store_ref(STORE), "tip", &t.into());
}

fn tip_on(_this: JsValue, args: Array) -> JsValue {
    let ev = js::arg(&args, 0);
    if DRAG.with(|d| d.borrow().is_some()) || TOUCHING.with(|t| t.get()) {
        return JsValue::UNDEFINED;
    }
    show_tip(&js::get(&ev, "currentTarget"), &js::arg(&args, 1));
    JsValue::UNDEFINED
}

fn bar_click(_this: JsValue, args: Array) -> JsValue {
    if !TOUCHING.with(|t| t.get()) {
        return JsValue::TRUE;
    }
    let ev = js::arg(&args, 0);
    let bar = js::arg(&args, 1);
    let tip = js::get(&mjs::store_ref(STORE), "tip");
    if js::get_bool(&tip, "on") && js::get_str(&tip, "key") == js::get_str(&bar, "key") {
        return JsValue::TRUE;
    }
    show_tip(&js::get(&ev, "currentTarget"), &bar);
    JsValue::FALSE
}

fn tip_off(_this: JsValue, _args: Array) -> JsValue {
    if TOUCHING.with(|t| t.get()) {
        return JsValue::UNDEFINED;
    }
    set_tip_off();
    JsValue::UNDEFINED
}

fn ov_down(_this: JsValue, args: Array) -> JsValue {
    let ev = js::arg(&args, 0);
    if js::get_num(&ev, "button") != 0.0 {
        return JsValue::UNDEFINED;
    }
    let part = match js::arg_str(&args, 1).as_str() {
        "l" => Part::Left,
        "r" => Part::Right,
        _ => Part::Move,
    };
    let el = js::get(&ev, "currentTarget");
    let track = js::call(&el, "closest", &[JsValue::from_str(".tl-ov-track")]);
    let r = js::call(&track, "getBoundingClientRect", &[]);
    let (left, width) = (js::get_num(&r, "left"), js::get_num(&r, "width"));
    let g = geo();
    if width <= 0.0 || g.total <= 0.0 {
        return JsValue::UNDEFINED;
    }
    let x = px(&ev, "clientX");
    let (mut w0, mut w1) = current(g.total);
    if js::arg_str(&args, 1) == "t" {
        let span = w1 - w0;
        let c = (x - left) / width * g.total;
        w0 = (c - span / 2.0).clamp(0.0, g.total - span);
        w1 = w0 + span;
        set_view(w0, w1);
    }
    js::call(&el, "setPointerCapture", &[JsValue::from_f64(js::get_num(&ev, "pointerId"))]);
    js::call(&ev, "preventDefault", &[]);
    DRAG.with(|d| *d.borrow_mut() = Some(Drag { part, x0: x, left, width, w0, w1, moved: true }));
    JsValue::UNDEFINED
}

fn ov_move(_this: JsValue, args: Array) -> JsValue {
    let ev = js::arg(&args, 0);
    let Some(d) = DRAG.with(|d| d.borrow().clone()).filter(|d| d.part != Part::Brush) else {
        return JsValue::UNDEFINED;
    };
    let g = geo();
    let dt = (px(&ev, "clientX") - d.x0) / d.width * g.total;
    match d.part {
        Part::Move => {
            let span = d.w1 - d.w0;
            let w0 = (d.w0 + dt).clamp(0.0, g.total - span);
            set_view(w0, w0 + span);
        }
        Part::Left => set_view(d.w0 + dt, d.w1),
        Part::Right => set_view(d.w0, d.w1 + dt),
        Part::Brush => {}
    }
    JsValue::UNDEFINED
}

fn ov_up(_this: JsValue, _args: Array) -> JsValue {
    DRAG.with(|d| *d.borrow_mut() = None);
    JsValue::UNDEFINED
}

pub fn parts(st: &str) -> Vec<Node> {
    let tl = format!("$store.{STORE}");
    let lay = format!("{st}.runTimelineLayout()");
    let bar = m("button")
        .attr("type", "button")
        .for_each("b in r.bars")
        .key("b.key")
        .bind("class", "b.cls")
        .bind("style", "b.style")
        .on("click", &format!("{tl}.barClick($event, b) && b.session && {st}.openSession(b.session)"))
        .on("pointerenter", &format!("{tl}.tipOn($event, b)"))
        .on("pointerleave", &format!("{tl}.tipOff()"))
        .on("focus", &format!("{tl}.tipOn($event, b)"))
        .on("blur", &format!("{tl}.tipOff()"))
        .kids(vec![Node::icon_dyn("b.icon"), m("span").text("b.text")]);
    let head = m("div").class("tl-row is-head").kids(vec![
        m("div").class("tl-cell tl-head-cell").attr("title", "Wheel scrolls rows · Shift+wheel pans · Ctrl+wheel zooms · Drag to zoom to a range · Double-click resets").kids(vec![
            m("span").class("tl-head-text").text(&format!("({lay}.zoomed ? {lay}.visible + ' / ' : '') + {lay}.span")),
            m("button")
                .class("tl-reset")
                .attr("type", "button")
                .attr("title", "Reset zoom")
                .attr("aria-label", "Reset zoom")
                .show(&format!("{lay}.zoomed"))
                .on("click", &format!("{tl}.resetView()"))
                .child(Node::icon("arrows-in-line-horizontal")),
        ]),
        m("div").class("tl-track tl-ruler").kids(vec![m("div")
            .bind("class", "k.cls")
            .bind("style", "k.style")
            .for_each(&format!("k in {lay}.ticks"))
            .key("k.key")
            .child(m("span").text("k.label"))]),
    ]);
    let stages = m("div").class("tl-row is-stages").kids(vec![
        m("div").class("tl-cell").child(m("span").text("'Stages'")),
        m("div").class("tl-track").kids(vec![m("span")
            .class("tl-span tl-seg")
            .bind("style", "g.style")
            .bind("title", "g.title")
            .for_each(&format!("g in {lay}.stages"))
            .key("g.key")]),
    ]);
    let rows = m("div").class("tl-rows").kids(vec![m("div")
        .class("tl-row")
        .for_each(&format!("r in {lay}.rows"))
        .key("r.key")
        .kids(vec![
            m("div").class("tl-cell").child(name_tag::labeled(
                &format!("(r.agent ? {st}.iconOf(r.label) : 'cube')"),
                &format!("(r.agent ? {st}.accentOf(r.label) : r.accent)"),
                "r.label",
            )),
            m("div").class("tl-track").kids(vec![bar]),
        ])]);
    let overview_track = m("div")
        .class("tl-ov-track")
        .on("pointerdown", &format!("{tl}.ovDown($event, 't')"))
        .on("pointermove", &format!("{tl}.ovMove($event)"))
        .on("pointerup", &format!("{tl}.ovUp($event)"))
        .on("pointercancel", &format!("{tl}.ovUp($event)"))
        .kids(vec![
            m("div")
                .class("tl-ov-thumb")
                .on("pointerdown.stop", &format!("{tl}.ovDown($event, 'm')"))
                .on("pointermove", &format!("{tl}.ovMove($event)"))
                .on("pointerup", &format!("{tl}.ovUp($event)"))
                .on("pointercancel", &format!("{tl}.ovUp($event)")),
            m("div")
                .class("tl-ov-handle is-left")
                .attr("title", "Drag to zoom")
                .on("pointerdown.stop", &format!("{tl}.ovDown($event, 'l')"))
                .on("pointermove", &format!("{tl}.ovMove($event)"))
                .on("pointerup", &format!("{tl}.ovUp($event)"))
                .on("pointercancel", &format!("{tl}.ovUp($event)")),
            m("div")
                .class("tl-ov-handle is-right")
                .attr("title", "Drag to zoom")
                .on("pointerdown.stop", &format!("{tl}.ovDown($event, 'r')"))
                .on("pointermove", &format!("{tl}.ovMove($event)"))
                .on("pointerup", &format!("{tl}.ovUp($event)"))
                .on("pointercancel", &format!("{tl}.ovUp($event)")),
        ]);
    let overview = m("div")
        .class("tl-ov")
        .kids(vec![m("div").class("tl-cell"), m("div").class("tl-ov-cell").child(overview_track)]);
    let tip = m("div")
        .class("tl-tip")
        .show(&format!("{tl}.tip.on"))
        .bind("style", &format!("{tl}.tip.style"))
        .kids(vec![
            m("span").class("tl-tip-title").text(&format!("{tl}.tip.title")),
            m("div").class("tl-tip-sub").kids(vec![
                m("span")
                    .bind("class", &format!("('tl-tip-state is-' + {tl}.tip.state)"))
                    .kids(vec![Node::icon_dyn(&format!("{tl}.tip.icon")), m("span").text(&format!("{tl}.tip.stateLabel"))]),
                m("span").text(&format!("'· ' + {tl}.tip.range")),
                m("span").text(&format!("'· ' + {tl}.tip.duration")),
            ]),
            m("div").class("tl-tip-body").kids(vec![
                m("span")
                    .class("tl-tip-none")
                    .show(&format!("!{tl}.tip.usage || {tl}.tip.usage.length === 0"))
                    .text("'No model usage recorded for this stage'"),
                m("div")
                    .class("tl-tip-use")
                    .for_each(&format!("u in ({tl}.tip.usage || [])"))
                    .key("u.model")
                    .kids(vec![m("b").bind("title", "u.model").text("u.model"), m("span").text("u.tokens")]),
                m("span").class("tl-tip-hint").text(&format!("{tl}.tip.clock")),
                m("span").class("tl-tip-hint").show(&format!("{tl}.tip.session")).text(&format!("{tl}.tip.hint")),
            ]),
        ]);
    vec![m("div")
        .class("tl")
        .show(&format!("{st}.runTimeline && {st}.runDetail.run"))
        .kids(vec![
            m("div").class("tl-view").bind("style", &format!("{lay}.view")).kids(vec![
                m("div").class("tl-wrap").kids(vec![
                    m("div")
                        .class("tl-scroll")
                        .on("wheel", &format!("{tl}.wheel($event)"))
                        .on("pointerdown", &format!("{tl}.down($event)"))
                        .on("pointermove", &format!("{tl}.move($event)"))
                        .on("pointerup", &format!("{tl}.up($event)"))
                        .on("pointercancel", &format!("{tl}.cancel($event)"))
                        .on("pointerleave", &format!("{tl}.leave($event)"))
                        .on("dblclick", &format!("{tl}.reset($event)"))
                        .kids(vec![head, stages, rows]),
                    m("div").class("tl-brush"),
                    m("div").class("tl-hair"),
                    m("div").class("tl-pill"),
                ]),
                overview,
            ]),
            tip,
        ])]
}

pub fn demo() -> Node {
    m("div").class("tl-demo").kids(parts(crate::components::samples::EXPR))
}

pub fn register() {
    css::inject("run-timeline", CSS);
    let mut d = Def::new().named("store timeline");
    d.val("tip", &{
            let t = js::obj();
            js::set_bool(&t, "on", false);
            t.into()
        });
    d.method("wheel", wheel)
        .method("down", down)
        .method("move", move_)
        .method("up", up)
        .method("cancel", cancel)
        .method("leave", leave)
        .method("reset", reset)
        .method("resetView", reset_view)
        .method("tipOn", tip_on)
        .method("tipOff", tip_off)
        .method("barClick", bar_click)
        .method("ovDown", ov_down)
        .method("ovMove", ov_move)
        .method("ovUp", ov_up);
    mjs::store(STORE, &d.finish());
}
