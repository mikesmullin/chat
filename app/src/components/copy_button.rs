use rustex1_kit::h::{m, Node};
use rustex1_kit::mjs::Def;
use rustex1_kit::{js, mjs};
use wasm_bindgen::{JsCast, JsValue};

use crate::css;

pub const NAME: &str = "uiCopyButton";

pub const CSS: &str = r#"
.ui-copy {
  flex: 0 0 auto;
  display: inline-flex; align-items: center; justify-content: center;
  width: 18px; height: 18px; padding: 0; border: 0; border-radius: 5px;
  background: transparent; color: var(--gray-dim); cursor: pointer; font-size: 12px;
}
.ui-copy:hover { color: var(--fg); background: var(--panel-2); }
.ui-copy .ph { font-size: 12px; line-height: 1; }
.ui-copy .ui-copy-check { display: none; }
.ui-copy.is-copied .ui-copy-copy { display: none; }
.ui-copy.is-copied .ui-copy-check {
  display: inline-block; color: var(--pastel-green, var(--ok, #22c55e));
  animation: ui-copy-pop .45s cubic-bezier(.2, .9, .3, 1.3);
}
.ui-copy.is-copied { color: var(--pastel-green, var(--ok, #22c55e)); }
@keyframes ui-copy-pop {
  0% { transform: scale(.4); opacity: 0; }
  60% { transform: scale(1.25); opacity: 1; }
  100% { transform: scale(1); opacity: 1; }
}
@media (prefers-reduced-motion: reduce) {
  .ui-copy.is-copied .ui-copy-check { animation: none; }
}
.ui-copy-demo { display: flex; align-items: center; gap: 10px; }
"#;

pub fn mount(value_expr: &str) -> Node {
    Node::host(NAME, &[]).bind("value", value_expr)
}

pub fn demo() -> Node {
    m("div").class("ui-copy-demo").kids(vec![
        m("code").text("'local:qwen4-35b-a3b-basalt'"),
        Node::host(NAME, &[("value", "local:qwen4-35b-a3b-basalt")]),
    ])
}

pub fn register() {
    css::inject(NAME, CSS);
    let mut d = Def::new().named(NAME);
    d.prop_str("value", "")
        .prop_str("title", "Copy")
        .tree(
            m("button")
                .class("ui-copy")
                .attr("type", "button")
                .attr("aria-label", "Copy")
                .bind("title", "title || 'Copy'")
                .on("click", "copy($el)")
                .kids(vec![
                    m("i").class("ph ph-copy ui-copy-copy"),
                    m("i").class("ph ph-check ui-copy-check"),
                ]),
        )
        .method("copy", |this, args| {
            let el = js::arg(&args, 0);
            let value = js::get_str(&this, "value");
            let nav = js::get(&js::global(), "navigator");
            let clip = js::get(&nav, "clipboard");
            if js::is_missing(&el) || js::is_missing(&clip) {
                return JsValue::UNDEFINED;
            }
            let promise = js::call(&clip, "writeText", &[JsValue::from_str(&value)]);
            let old = js::get(&el, "__copyTimer");
            if !js::is_missing(&old) && !old.is_null() {
                js::call_global("clearTimeout", &[old]);
            }
            js::call(&el, "classList.add", &[JsValue::from_str("is-copied")]);
            let fail_el = el.clone();
            if let Ok(catch) = js::get(&promise, "catch").dyn_into::<js_sys::Function>() {
                let cb = wasm_bindgen::closure::Closure::once_into_js(move |_: JsValue| {
                    js::call(&fail_el, "classList.remove", &[JsValue::from_str("is-copied")]);
                });
                let _ = catch.call1(&promise, &cb);
            }
            let el2 = el.clone();
            let cb = wasm_bindgen::closure::Closure::once_into_js(move |_: JsValue| {
                js::call(&el2, "classList.remove", &[JsValue::from_str("is-copied")]);
            });
            let timer = js::call_global("setTimeout", &[cb, JsValue::from_f64(1400.0)]);
            js::set(&el, "__copyTimer", &timer);
            JsValue::UNDEFINED
        });
    mjs::component(NAME, &d.finish());
}
