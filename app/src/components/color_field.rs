use wasm_bindgen::{JsValue, closure::Closure};

use rustex1_kit::h::{lit, m, Node};
use rustex1_kit::mjs::Def;
use rustex1_kit::{js, mjs};

use crate::css;

const STORE: &str = "cpick";

pub const CSS: &str = r#"
:is(#sb, #home) .ae-field .cp-bar {
  width: 100%; box-sizing: border-box;
  height: 34px;
  background: var(--cp-color, var(--panel-2)); color: var(--cp-ink, var(--gray));
  border: 1px solid transparent; border-radius: 8px;
  padding: 7px 9px; font-size: 12px; line-height: 1.5;
  font-family: var(--mono, monospace); text-align: center;
  cursor: pointer;
}
:is(#sb, #home) .ae-field .cp-edit { cursor: text; }
.cp-demo { width: 320px; }
:is(#sb, #home) .ae-field .cp-bar:focus { outline: none; border-color: var(--gray-dim); }
:is(#sb, #home) .ae-field .cp-view:focus-visible { outline: 2px solid var(--accent); outline-offset: 1px; }
:is(#sb, #home) .ae-field .cp-bar.is-drag {
  color: #191919; cursor: ew-resize;
  user-select: none; -webkit-user-select: none;
}
:is(#sb, #home) .ae-field .cp-bar.cp-view { color: transparent; }
:is(#sb, #home) .ae-field .cp-wrap.is-drag .cp-bar.cp-view { color: var(--cp-ink); }
:is(#sb, #home) .ae-field .cp-wrap { position: relative; }
:is(#sb, #home) .ae-field .cp-wrap.is-drag::after {
  content: ""; position: absolute; top: -2px; bottom: -2px; width: 2px;
  left: var(--cp-pos, 50%); background: #000;
}
"#;

// d3-scale-chromatic's cyclical rainbow (the "less angry rainbow"): a cubehelix
// sweep whose saturation and lightness bow away from the ends.
// d3-color's cubehelix -> rgb constants.
const CH_A: f64 = -0.14861;
const CH_B: f64 = 1.78277;
const CH_C: f64 = -0.29227;
const CH_D: f64 = -0.90649;
const CH_E: f64 = 1.97294;

fn wrap01(t: f64) -> f64 {
    if t < 0.0 || t > 1.0 {
        t - t.floor()
    } else {
        t
    }
}

fn cubehelix_rgb(h_deg: f64, s: f64, l: f64) -> (u8, u8, u8) {
    let h = (h_deg + 120.0).to_radians();
    let a = s * l * (1.0 - l);
    let (cosh, sinh) = (h.cos(), h.sin());
    let px = |v: f64| (v.max(0.0).min(1.0) * 255.0).round() as u8;
    (
        px(l + a * (CH_A * cosh + CH_B * sinh)),
        px(l + a * (CH_C * cosh + CH_D * sinh)),
        px(l + a * (CH_E * cosh)),
    )
}

fn rainbow_rgb(t: f64) -> (u8, u8, u8) {
    let t = wrap01(t);
    let ts = (t - 0.5).abs();
    cubehelix_rgb(360.0 * t - 100.0, 1.5 - 1.5 * ts, 0.8 - 0.9 * ts)
}

pub(crate) fn rainbow_hex(t: f64) -> String {
    let (r, g, b) = rainbow_rgb(t);
    format!("#{r:02x}{g:02x}{b:02x}")
}

fn hex_rgb(hex: &str) -> Option<(u8, u8, u8)> {
    let h = hex.trim().strip_prefix('#')?;
    if h.len() < 6 {
        return None;
    }
    Some((
        u32::from_str_radix(h.get(0..2)?, 16).ok()? as u8,
        u32::from_str_radix(h.get(2..4)?, 16).ok()? as u8,
        u32::from_str_radix(h.get(4..6)?, 16).ok()? as u8,
    ))
}

fn pos_of(hex: &str) -> Option<f64> {
    let (r, g, b) = hex_rgb(hex)?;
    let mut best = (0.0f64, f64::MAX);
    for i in 0..=360 {
        let t = i as f64 / 360.0;
        let (pr, pg, pb) = rainbow_rgb(t);
        let d = ((pr as i32 - r as i32) as f64).powi(2)
            + ((pg as i32 - g as i32) as f64).powi(2)
            + ((pb as i32 - b as i32) as f64).powi(2);
        if d < best.1 {
            best = (t * 100.0, d);
        }
    }
    Some(best.0)
}

fn split(model: &str) -> Vec<&str> {
    model
        .strip_prefix("$store.")
        .unwrap_or(model)
        .split('.')
        .collect()
}

fn model_walk(model: &str) -> JsValue {
    let segs = split(model);
    let mut obj = mjs::store_ref(segs[0]);
    for s in &segs[1..segs.len() - 1] {
        obj = js::get(&obj, s);
    }
    obj
}

fn model_set(model: &str, value: &str) {
    js::set_str(&model_walk(model), split(model)[split(model).len() - 1], value);
}

fn model_get(model: &str) -> String {
    js::get_str(&model_walk(model), split(model)[split(model).len() - 1])
}

fn begin_edit() {
    js::set_bool(&mjs::store_ref(STORE), "editing", true);
    let later = Closure::once_into_js(move |_: JsValue| {
        if let Some(el) = js::query(".cp-edit") {
            js::call(&el, "focus", &[]);
        }
    });
    js::call(&js::global(), "setTimeout", &[later, JsValue::from_f64(50.0)]);
}

fn edit(_this: JsValue, _args: js_sys::Array) -> JsValue {
    begin_edit();
    mjs::redraw();
    JsValue::UNDEFINED
}

fn stop(_this: JsValue, _args: js_sys::Array) -> JsValue {
    js::set_bool(&mjs::store_ref(STORE), "editing", false);
    mjs::redraw();
    JsValue::UNDEFINED
}

fn down(_this: JsValue, args: js_sys::Array) -> JsValue {
    let model = js::arg_str(&args, 1);
    let s = mjs::store_ref(STORE);
    if let Some(pos) = pos_of(&model_get(&model)) {
        js::set_num(&s, "pos", pos);
    }
    js::set_bool(&s, "moved", false);
    js::set_bool(&s, "drag", true);
    let ev = js::arg(&args, 0);
    if js::get_bool(&ev, "isTrusted") {
        js::call(
            &js::get(&ev, "target"),
            "setPointerCapture",
            &[JsValue::from_f64(js::get_num(&ev, "pointerId"))],
        );
    }
    mjs::redraw();
    JsValue::UNDEFINED
}

fn move_(_this: JsValue, args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    if !js::get_bool(&s, "drag") {
        return JsValue::UNDEFINED;
    }
    let ev = js::arg(&args, 0);
    let el = js::get(&ev, "target");
    let r = js::call(&el, "getBoundingClientRect", &[]);
    let w = js::get_num(&r, "width");
    if w <= 0.0 {
        return JsValue::UNDEFINED;
    }
    let pos = ((js::get_num(&ev, "clientX") - js::get_num(&r, "left")) / w * 100.0).clamp(0.0, 100.0);
    js::set_num(&s, "pos", pos);
    js::set_bool(&s, "moved", true);
    let hex = rainbow_hex(pos / 100.0);
    model_set(&js::arg_str(&args, 1), &hex);
    js::set(&el, "value", &JsValue::from_str(&hex));
    mjs::redraw();
    JsValue::UNDEFINED
}

fn up(_this: JsValue, _args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    let moved = js::get_bool(&s, "moved");
    js::set_bool(&s, "drag", false);
    if moved {
        js::set_bool(&s, "editing", false);
    } else {
        begin_edit();
    }
    mjs::redraw();
    JsValue::UNDEFINED
}

pub fn field(label: &str, hint: &str, model: &str) -> Node {
    field_w(label, hint, model, "")
}

pub fn field_w(label: &str, hint: &str, model: &str, width: &str) -> Node {
    m("div").class("ae-field").kids(vec![
        m("label").class("ae-label").kids(vec![
            m("span").child(lit(label)),
            m("span").class("hint").child(lit(hint)),
        ]),
        bar(model, width),
    ])
}

pub fn bar(model: &str, width: &str) -> Node {
    let st = &format!("$store.{STORE}");
    let ink = format!(
        "(parseInt(({model}).slice(1, 3), 16) * .2126 + parseInt(({model}).slice(3, 5), 16) * .7152 + parseInt(({model}).slice(5, 7), 16) * .0722 > 150 ? '#191919' : '#f4f4f5')"
    );
    let on_drag = format!("({st}.drag ? ' is-drag' : '')");
    let width_css = if width.is_empty() {
        String::new()
    } else {
        format!(" + '; width: {width}'")
    };
    m("div")
        .class("cp-wrap")
        .bind("class", &format!("('cp-wrap' + {on_drag})"))
        .bind(
            "style",
            &format!(
                "('--cp-color: ' + {model} + '; --cp-pos: ' + {st}.pos + '%; --cp-ink: ' + {ink}{width_css})"
            ),
        )
        .kids(vec![
            m("div")
                .attr("tabindex", "0")
                .bind("class", &format!("('cp-bar cp-view' + {on_drag})"))
                .iff(&format!("!{st}.editing"))
                .text(model)
                .on("keydown.enter", &format!("{st}.edit()"))
                .on("pointerdown", &format!("{st}.down($event, '{model}')"))
                .on("pointermove", &format!("{st}.move($event, '{model}')"))
                .on("pointerup", &format!("{st}.up($event)"))
                .on("pointercancel", &format!("{st}.up($event)")),
            m("input")
                .attr("type", "text")
                .attr("spellcheck", "false")
                .attr("autocomplete", "off")
                .bind("class", &format!("('cp-bar cp-edit' + {on_drag})"))
                .iff(&format!("{st}.editing"))
                .model(model)
                .on("input", &format!("{model} = $event.target.value"))
                .on("blur", &format!("{st}.stop()"))
                .on("keydown.enter", &format!("{st}.stop()"))
                .on("keydown.enter", &format!("{st}.stop()"))
                .on("pointerdown", &format!("{st}.down($event, '{model}')"))
                .on("pointermove", &format!("{st}.move($event, '{model}')"))
                .on("pointerup", &format!("{st}.up($event)"))
                .on("pointercancel", &format!("{st}.up($event)")),
        ])
}

fn ramp_css() -> String {
    let stops: Vec<String> = (0..=36)
        .map(|i| {
            let t = i as f64 / 36.0;
            let (r, g, b) = rainbow_rgb(t);
            format!("rgb({r} {g} {b}) {:.4}%", t * 100.0)
        })
        .collect();
    format!(
        ":is(#sb, #home) .ae-field .cp-bar.is-drag {{ background: linear-gradient(90deg, {}); }}",
        stops.join(", ")
    )
}

pub fn register() {
    css::inject("color-field", CSS);
    css::inject("color-field-ramp", &ramp_css());
    let mut d = Def::new().named("store cpick");
    d.bool("drag", false).num("pos", 50.0);
    d.bool("editing", false).bool("moved", false);
    d.method("down", down)
        .method("move", move_)
        .method("up", up)
        .method("edit", edit)
        .method("stop", stop);
    mjs::store(STORE, &d.finish());
}
