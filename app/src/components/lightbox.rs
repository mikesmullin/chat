use rustex1_kit::h::{m, Node};
use rustex1_kit::{js, mjs};
use wasm_bindgen::JsValue;

use crate::css;

pub const CSS: &str = r#"
.lightbox {
  position: fixed; inset: 0; z-index: 200;
  display: flex; align-items: center; justify-content: center;
  background: rgba(0, 0, 0, .84);
  cursor: zoom-out;
  overscroll-behavior: contain;
}
.lightbox img, .lightbox video {
  max-width: 92vw; max-height: 92vh;
  object-fit: contain;
  border-radius: 6px;
  cursor: inherit;
  transition: transform .12s ease-out;
}
.lightbox video { background: #000; cursor: default; }
.lightbox-nav {
  position: fixed; top: 50%; transform: translateY(-50%); z-index: 1;
  width: 40px; height: 40px; padding: 0; border-radius: 50%;
  border: 1px solid rgba(255, 255, 255, .18); background: rgba(20, 20, 20, .55);
  color: #fff; display: flex; align-items: center; justify-content: center;
  font-size: 22px; line-height: 1; cursor: pointer;
}
.lightbox-nav:hover { background: rgba(48, 48, 48, .85); }
.lightbox-nav.is-prev { left: 24px; }
.lightbox-nav.is-next { right: 24px; }
"#;

pub fn lightbox() -> Node {
    m("div")
        .class("lightbox")
        .show("$store.lightbox.src")
        .attr("tabindex", "-1")
        .on("click", "($event.target === $el || $event.target.tagName === 'IMG') && $store.lightbox.close()")
        .on("wheel", "$event.preventDefault(); $store.lightbox.zoom($event.deltaY)")
        .kids(vec![
            m("button")
                .class("lightbox-nav is-prev")
                .attr("type", "button")
                .attr("aria-label", "Previous attachment")
                .show("$store.lightbox.items.length > 1")
                .on("click", "$event.stopPropagation(); $store.lightbox.prev()")
                .child(Node::icon("caret-left")),
            m("button")
                .class("lightbox-nav is-next")
                .attr("type", "button")
                .attr("aria-label", "Next attachment")
                .show("$store.lightbox.items.length > 1")
                .on("click", "$event.stopPropagation(); $store.lightbox.next()")
                .child(Node::icon("caret-right")),
            m("img")
                .show("$store.lightbox.kind !== 'video'")
                .bind("src", "$store.lightbox.src")
                .attr("alt", "attachment")
                .bind("style", "('transform: scale(' + $store.lightbox.scale + ')')"),
            m("video")
                .show("$store.lightbox.kind === 'video'")
                .bind("src", "$store.lightbox.src")
                .attr("controls", "controls")
                .attr("playsinline", "playsinline")
                .bind("style", "('transform: scale(' + $store.lightbox.scale + ')')"),
        ])
}

pub fn register() {
    css::inject("lightbox", CSS);
    let mut d = mjs::Def::new().named("store lightbox");
    d.str("src", "")
        .str("kind", "image")
        .num("scale", 1.0)
        .val("items", &js_sys::Array::new().into())
        .num("index", 0.0)
        .method("open", open)
        .method("close", close)
        .method("zoom", zoom)
        .method("prev", prev)
        .method("next", next);
    mjs::store("lightbox", &d.finish());
    let token = rustex1_kit::lifecycle::token();
    let callback = wasm_bindgen::closure::Closure::wrap(Box::new(
        move |event: JsValue| {
            if !rustex1_kit::lifecycle::am_current_token(&token) {
                return;
            }
            let key = js::get_str(&event, "key");
            let open = !js::get_str(&mjs::store_ref("lightbox"), "src").is_empty();
            if !open {
                return;
            }
            if key == "Escape" {
                close(JsValue::UNDEFINED, js_sys::Array::new());
            } else if key == "ArrowLeft" {
                prev(JsValue::UNDEFINED, js_sys::Array::new());
            } else if key == "ArrowRight" {
                next(JsValue::UNDEFINED, js_sys::Array::new());
            }
        },
    ) as Box<dyn FnMut(JsValue)>);
    let doc = js::get(&js::global(), "document");
    js::call(
        &doc,
        "addEventListener",
        &[JsValue::from_str("keydown"), callback.into_js_value()],
    );
}

fn normalize_kind(src: &str, raw: &str) -> String {
    if raw == "video" || raw == "image" {
        return raw.to_string();
    }
    let lower = src.to_ascii_lowercase();
    if [".mp4", ".webm", ".mov", ".mkv"].iter().any(|ext| lower.contains(ext)) {
        "video".to_string()
    } else {
        "image".to_string()
    }
}

fn play_video() {
    let doc = js::get(&js::global(), "document");
    let video = js::call(&doc, "querySelector", &[JsValue::from_str(".lightbox video")]);
    if video.is_null() || video.is_undefined() {
        return;
    }
    js::set(&video, "muted", &JsValue::FALSE);
    js::set_num(&video, "volume", 1.0);
    let _ = js::call(&video, "play", &[]);
}

fn kick_video() {
    play_video();
    let cb = wasm_bindgen::closure::Closure::once_into_js(play_video);
    js::call_global("setTimeout", &[cb, JsValue::from_f64(40.0)]);
}

fn apply_index(s: &JsValue, items: &js_sys::Array, index: usize) {
    let item = items.get(index as u32);
    let src = js::get_str(&item, "url");
    let kind = normalize_kind(&src, &js::get_str(&item, "kind"));
    js::set_num(s, "index", index as f64);
    js::set_str(s, "src", &src);
    js::set_str(s, "kind", &kind);
    js::set_num(s, "scale", 1.0);
}

fn open(_this: JsValue, args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref("lightbox");
    let src = js::arg_str(&args, 0);
    if src.is_empty() {
        return JsValue::UNDEFINED;
    }
    let kind = normalize_kind(&src, &args.get(1).as_string().unwrap_or_default());
    let items_arg = args.get(2);
    let items = if js_sys::Array::is_array(&items_arg) {
        js_sys::Array::from(&items_arg)
    } else {
        let arr = js_sys::Array::new();
        let o = js::obj();
        js::set_str(&o, "url", &src);
        js::set_str(&o, "kind", &kind);
        js::set_str(&o, "name", "");
        arr.push(&o.into());
        arr
    };
    let idx = args.get(3).as_f64().unwrap_or(0.0).max(0.0) as u32;
    let len = items.length();
    let index = if len == 0 { 0 } else { (idx % len) as usize };
    js::set(&s, "items", &items.clone().into());
    if len == 0 {
        js::set_str(&s, "src", &src);
        js::set_str(&s, "kind", &kind);
        js::set_num(&s, "scale", 1.0);
        js::set_num(&s, "index", 0.0);
    } else {
        apply_index(&s, &items, index);
    }
    mjs::redraw();
    if js::get_str(&s, "kind") == "video" {
        kick_video();
    }
    JsValue::UNDEFINED
}

fn step(delta: i32) -> JsValue {
    let s = mjs::store_ref("lightbox");
    let items = js_sys::Array::from(&js::get(&s, "items"));
    let len = items.length();
    if len <= 1 {
        return JsValue::UNDEFINED;
    }
    let index = js::get_num(&s, "index") as i64;
    let next = (index + delta as i64).rem_euclid(len as i64) as usize;
    apply_index(&s, &items, next);
    mjs::redraw();
    if js::get_str(&s, "kind") == "video" {
        kick_video();
    }
    JsValue::UNDEFINED
}

fn prev(_this: JsValue, _args: js_sys::Array) -> JsValue {
    step(-1)
}

fn next(_this: JsValue, _args: js_sys::Array) -> JsValue {
    step(1)
}

fn close(_this: JsValue, _args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref("lightbox");
    js::set_str(&s, "src", "");
    js::set_num(&s, "scale", 1.0);
    mjs::redraw();
    JsValue::UNDEFINED
}

fn zoom(_this: JsValue, args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref("lightbox");
    let delta = args.get(0).as_f64().unwrap_or(0.0);
    let scale = js::get_num(&s, "scale");
    let factor = if delta > 0.0 { 0.9 } else { 1.1 };
    js::set_num(&s, "scale", (scale * factor).clamp(0.5, 8.0));
    mjs::redraw();
    JsValue::UNDEFINED
}
