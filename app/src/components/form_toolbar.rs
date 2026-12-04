use wasm_bindgen::{JsValue, closure::Closure};

use rustex1_kit::h::{lit, m, Node};
use rustex1_kit::mjs::Def;
use rustex1_kit::{js, mjs};
use std::sync::atomic::{AtomicU32, Ordering};

use crate::css;

pub const CSS: &str = r#"
:is(#sb, #home) .ae-toolbar {
  position: sticky; top: -12px; z-index: 30;
  display: flex; align-items: center; gap: 6px;
  margin: -8px -12px 0; padding: 8px 12px;
  background: var(--panel);
}
:is(#sb, #home) .ae-tool {
  display: inline-flex; align-items: center; justify-content: center;
  width: 30px; height: 28px; padding: 0; flex: 0 0 auto;
  border: 0; border-radius: 7px; background: var(--panel-2); color: var(--muted);
  cursor: pointer; font-size: 15px; line-height: 1;
}
:is(#sb, #home) .ae-tool:hover { color: var(--text); }
:is(#sb, #home) .ae-tool.primary,
:is(#sb, #home) .ae-tool.primary:hover { color: var(--accent); }
:is(#sb, #home) .ae-tool.danger { margin-left: auto; color: var(--danger, #d9534f); }
:is(#sb, #home) .ae-tool.danger:hover { color: var(--danger, #d9534f); }
:is(#sb, #home) .ae-tool.danger.is-confirm {
  background: color-mix(in srgb, var(--danger, #d9534f) 18%, var(--panel-2));
}
:is(#sb, #home) .ae-tool[disabled] { opacity: .5; cursor: default; }
:is(#sb, #home) .ae-tool.has-label { width: auto; padding: 0 10px; gap: 5px; font-size: 12px; }
:is(#sb, #home) .ae-tool.has-label i { font-size: 14px; }
:is(#sb, #home) .ae-tool.is-saved { color: var(--pastel-green, var(--ok, #22c55e)); }
:is(#sb, #home) .ae-tool.is-saved i { animation: ae-saved-pop .45s ease; }
@keyframes ae-saved-pop {
  0% { transform: scale(.3); opacity: 0; }
  55% { transform: scale(1.25); opacity: 1; }
  100% { transform: scale(1); }
}
@media (prefers-reduced-motion: reduce) {
  :is(#sb, #home) .ae-tool.is-saved i { animation: none; }
}
"#;

pub const FLASH_STORE: &str = "formToolbar";

static FLASH_GEN: AtomicU32 = AtomicU32::new(0);

pub fn saved_flash(store: &str) {
    js::set_str(&mjs::store_ref(FLASH_STORE), "flash", store);
    let gen = FLASH_GEN.fetch_add(1, Ordering::Relaxed) + 1;
    let later = Closure::once_into_js(move |_: JsValue| {
        if FLASH_GEN.load(Ordering::Relaxed) == gen {
            js::set_str(&mjs::store_ref(FLASH_STORE), "flash", "");
            mjs::redraw();
        }
    });
    js::call(&js::global(), "setTimeout", &[later, JsValue::from_f64(700.0)]);
}

pub fn bar(kids: Vec<Node>) -> Node {
    m("div").class("ae-toolbar").kids(kids)
}

fn tool_base(title: &str, click: &str) -> Node {
    m("button")
        .attr("type", "button")
        .bind("title", title)
        .bind("aria-label", title)
        .on("click", click)
}

pub fn tool(title: &str, glyph: &str, click: &str) -> Node {
    tool_base(title, click)
        .class("ae-tool")
        .child(Node::icon(glyph))
}

pub fn tool_label(glyph: &str, label: &str, click: &str) -> Node {
    tool_base(&format!("'{label}'"), click)
        .class("ae-tool has-label")
        .child(Node::icon(glyph))
        .child(m("span").child(lit(label)))
}

pub fn tool_save(title: &str, store: &str, click: &str) -> Node {
    let on = &format!("($store.{FLASH_STORE}.flash === '{store}')");
    tool_base(title, click)
        .bind("class", &format!("('ae-tool primary' + ({on} ? ' is-saved' : ''))"))
        .child(Node::icon_dyn(&format!("({on} ? 'check' : 'floppy-disk')")))
}

pub fn register() {
    css::inject("form-toolbar", CSS);
    let mut d = Def::new().named("store formToolbar");
    d.str("flash", "");
    mjs::store(FLASH_STORE, &d.finish());
}
