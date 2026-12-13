use js_sys::Array;
use wasm_bindgen::JsValue;

use rustex1_kit::h::{lit, m, Node};
use rustex1_kit::js;

use crate::css;

pub const CSS: &str = r#"
:is(#sb, #home) .rt {
  display: flex; flex-direction: column; gap: 4px;
  margin: 0 12px 8px; padding: 10px 12px;
  border: 1px solid var(--border); border-radius: 10px; background: var(--panel);
}
:is(#sb, #home) .rt-row { display: flex; align-items: center; gap: 10px; min-width: 0; }
:is(#sb, #home) .rt-label {
  flex: 0 0 130px; min-width: 0; font-size: 11.5px; color: var(--gray);
  overflow: hidden; text-overflow: ellipsis; white-space: nowrap;
}
:is(#sb, #home) .rt-track {
  position: relative; flex: 1 1 auto; height: 20px; border-radius: 6px;
  background: var(--panel-2);
}
:is(#sb, #home) .rt-bar {
  position: absolute; top: 2px; bottom: 2px; min-width: 4px; padding: 0 5px;
  border: 0; border-radius: 5px; overflow: hidden; white-space: nowrap; text-overflow: ellipsis;
  font: inherit; font-size: 10.5px; line-height: 16px; text-align: left; color: #111;
  background: var(--gray-dim); cursor: default;
}
:is(#sb, #home) .rt-bar.is-success { background: var(--pastel-green, #4ade80); }
:is(#sb, #home) .rt-bar.is-failure { background: var(--danger, #d9534f); color: #fff; }
:is(#sb, #home) .rt-bar.is-aborted { background: var(--gray-dim); }
:is(#sb, #home) .rt-bar.is-running { background: var(--accent); color: #fff; }
:is(#sb, #home) .rt-bar.is-blocked { background: var(--pastel-yellow, #facc15); }
:is(#sb, #home) .rt-bar.is-scope {
  background: transparent; color: var(--gray);
  border: 1px dashed color-mix(in srgb, var(--gray) 60%, transparent);
}
:is(#sb, #home) .rt-bar.has-session { cursor: pointer; }
:is(#sb, #home) .rt-bar.has-session:hover { outline: 2px solid var(--fg); outline-offset: 1px; }
:is(#sb, #home) .rt-axis {
  display: flex; justify-content: space-between; padding-left: 140px;
  font-size: 10.5px; color: var(--gray-dim);
}
.rt-demo { width: min(760px, 100%); }
"#;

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
    let m = (s / 60.0).floor();
    if m < 60.0 {
        return format!("{}m {}s", m as i64, (s - m * 60.0).round() as i64);
    }
    format!("{}h {}m", (m / 60.0).floor() as i64, (m % 60.0) as i64)
}

pub fn layout(detail: &JsValue) -> JsValue {
    let out = js::obj();
    let visits = Array::try_from(js::get(detail, "timeline")).unwrap_or_default();
    let now = js_sys::Date::now();
    let mut t0 = f64::INFINITY;
    let mut t1 = f64::NEG_INFINITY;
    let mut spans: Vec<(JsValue, f64, f64)> = Vec::new();
    for v in visits.iter() {
        let start = ms(&js::get_str(&v, "start"));
        if !start.is_finite() {
            continue;
        }
        let end = ms(&js::get_str(&v, "end"));
        let end = if end.is_finite() { end } else { now };
        t0 = t0.min(start);
        t1 = t1.max(end);
        spans.push((v, start, end));
    }
    let total = (t1 - t0).max(1.0);
    let mut rows: Vec<(String, Array)> = Vec::new();
    for (i, (v, start, end)) in spans.iter().enumerate() {
        let scope = js::get_bool(v, "scope");
        let stage = js::get_str(v, "stage");
        let worker = js::get_str(v, "worker");
        let label = if scope || worker.is_empty() { stage.clone() } else { worker };
        let state = js::get_str(v, "state");
        let visit = js::get_num(v, "visit");
        let session = js::get_str(v, "session");
        let open = js::is_missing(&js::get(v, "end"));
        let b = js::obj();
        js::set_str(&b, "key", &format!("b{i}"));
        js::set_str(&b, "text", &stage);
        js::set_str(&b, "session", &session);
        let mut class = format!("rt-bar is-{}", if scope { "scope" } else if state.is_empty() { "running" } else { &state });
        if !session.is_empty() {
            class.push_str(" has-session");
        }
        js::set_str(&b, "cls", &class);
        let left = (start - t0) / total * 100.0;
        let width = ((end - start) / total * 100.0).max(0.6).min(100.0 - left);
        js::set_str(&b, "style", &format!("left: {left:.3}%; width: {width:.3}%"));
        js::set_str(
            &b,
            "title",
            &format!(
                "{} · visit {} · {}{} · {}{}",
                js::get_str(v, "path"),
                visit as i64,
                if state.is_empty() { "running" } else { &state },
                if open { " (open)" } else { "" },
                duration(end - start),
                if session.is_empty() { "" } else { " · open its session" }
            ),
        );
        match rows.iter().find(|(l, _)| l == &label) {
            Some((_, bars)) => {
                bars.push(&b.into());
            }
            None => {
                let bars = Array::new();
                bars.push(&b.into());
                rows.push((label, bars));
            }
        }
    }
    let list = Array::new();
    for (label, bars) in rows {
        let r = js::obj();
        js::set_str(&r, "key", &label);
        js::set_str(&r, "label", &label);
        js::set(&r, "bars", &bars.into());
        list.push(&r.into());
    }
    js::set(&out, "rows", &list.into());
    js::set_str(&out, "span", &if spans.is_empty() { String::new() } else { duration(total) });
    out.into()
}

pub fn parts(st: &str) -> Vec<Node> {
    vec![m("div")
        .class("rt")
        .show(&format!("{st}.runTimeline && {st}.runDetail.run"))
        .kids(vec![
            m("div")
                .class("rt-row")
                .for_each(&format!("r in {st}.runTimelineLayout().rows"))
                .key("r.key")
                .kids(vec![
                    m("span").class("rt-label").bind("title", "r.label").text("r.label"),
                    m("div").class("rt-track").kids(vec![m("button")
                        .attr("type", "button")
                        .for_each("b in r.bars")
                        .key("b.key")
                        .bind("class", "b.cls")
                        .bind("style", "b.style")
                        .bind("title", "b.title")
                        .on("click", &format!("b.session && {st}.openSession(b.session)"))
                        .text("b.text")]),
                ]),
            m("div").class("rt-axis").kids(vec![
                m("span").child(lit("start")),
                m("span").text(&format!("{st}.runTimelineLayout().span")),
            ]),
        ])]
}

pub fn demo() -> Node {
    m("div").class("rt-demo").kids(parts(crate::components::samples::EXPR))
}

pub fn register() {
    css::inject("run-timeline", CSS);
}
