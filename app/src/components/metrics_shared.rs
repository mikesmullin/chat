use rustex1_kit::{js, mjs};

use crate::css;

pub const CSS: &str = r#"
:is(#sb, #home) .mc-page { display: flex; flex-direction: column; gap: 12px; min-width: 0; width: 100%; }
:is(#sb, #home) .mc-c0 { --c: #3b82f6; }
:is(#sb, #home) .mc-c1 { --c: #00a888; }
:is(#sb, #home) .mc-c2 { --c: #d28e05; }
:is(#sb, #home) .mc-c3 { --c: #e24d8b; }
:is(#sb, #home) .mc-c4 { --c: #338ced; }
:is(#sb, #home) .mc-c5 { --c: #7c7ef8; }
:is(#sb, #home) .mc-c6 { --c: #e76624; }
:is(#sb, #home) .mc-c7 { --c: #14b8a6; }
:is(#sb, #home) .mc-card {
  min-width: 0; display: flex; flex-direction: column; gap: 10px; padding: 12px 14px;
  border: 1px solid var(--border); border-radius: 12px;
  background: color-mix(in srgb, var(--bg) 55%, var(--panel));
}
:is(#sb, #home) .mc-card-head { display: flex; align-items: flex-start; gap: 10px; flex-wrap: wrap; }
:is(#sb, #home) .mc-card-head .mc-card-titles { cursor: pointer; user-select: none; }
:is(#sb, #home) .mc-card-head .mc-card-title::before {
  content: "\e136"; font-family: "Phosphor" !important; font-style: normal; font-weight: normal;
  font-size: 14px; line-height: 1; display: inline-flex; align-items: center; justify-content: center;
  flex: 0 0 auto; align-self: center; width: 14px; height: 14px; margin-right: -1.5px;
  color: var(--gray-dim); transition: transform .15s, color .15s;
}
:is(#sb, #home) .mc-card.is-collapsed > :not(.mc-card-head) { display: none; }
:is(#sb, #home) .mc-card.is-collapsed .mc-card-head .mc-card-title::before { transform: rotate(-90deg); }
:is(#sb, #home) .mc-card-head .mc-card-titles:hover .mc-card-title { color: var(--text); }
:is(#sb, #home) .mc-card-head .mc-card-titles:hover .mc-card-title::before { color: var(--text); }
:is(#sb, #home) .gm-list-title { cursor: pointer; }
:is(#sb, #home) .mc-card-titles { flex: 1 1 180px; min-width: 0; display: flex; flex-direction: column; gap: 2px; }
:is(#sb, #home) .mc-card-title { display: flex; align-items: center; gap: 6px; font-size: 13px; font-weight: 600; color: var(--muted); }
:is(#sb, #home) .mc-card-title .ph { font-size: 14px; color: var(--accent); }
:is(#sb, #home) .mc-card-sub { font-size: 11.5px; color: var(--gray-dim); overflow: hidden; text-overflow: ellipsis; }
:is(#sb, #home) .mc-card-tools { display: flex; align-items: center; gap: 5px; flex-wrap: wrap; }
:is(#sb, #home) .mc-pill {
  display: inline-flex; align-items: center; gap: 4px; padding: 3px 9px; border-radius: 999px;
  border: 1px solid var(--border); background: transparent; color: var(--muted);
  font: inherit; font-size: 11.5px; cursor: pointer; white-space: nowrap;
}
:is(#sb, #home) .mc-pill:hover { color: var(--text); border-color: var(--accent); }
:is(#sb, #home) .mc-pill.is-on { color: var(--bg); background: var(--text); border-color: var(--text); }
:is(#sb, #home) .mc-btn {
  display: inline-flex; align-items: center; gap: 5px; padding: 4px 9px; border-radius: 8px;
  border: 1px solid var(--border); background: var(--panel-2); color: var(--muted);
  font: inherit; font-size: 12px; cursor: pointer; white-space: nowrap;
}
:is(#sb, #home) .mc-btn:hover { color: var(--text); border-color: var(--accent); }
:is(#sb, #home) .mc-btn.is-on { color: var(--accent); border-color: var(--accent); }
:is(#sb, #home) .mc-empty { margin: 0; font-size: 12px; color: var(--gray-dim); }
:is(#sb, #home) .mc-note { margin: 0; font-size: 12px; color: var(--warn); }
:is(#sb, #home) .mc-scroll { overflow: auto; min-width: 0; }
:is(#sb, #home) .mc-legend { display: flex; gap: 8px 16px; flex-wrap: wrap; font-size: 11.5px; color: var(--muted); }
:is(#sb, #home) .mc-legend-key { display: inline-flex; align-items: center; gap: 6px; min-width: 0; }
:is(#sb, #home) .mc-swatch { width: 8px; height: 8px; border-radius: 999px; background: var(--c); flex: 0 0 auto; }
:is(#sb, #home) .mc-kv { display: grid; grid-template-columns: 112px minmax(0, 1fr); gap: 5px 12px; font-size: 12.5px; }
:is(#sb, #home) .mc-kv-key { color: var(--gray-dim); }
:is(#sb, #home) .mc-kv-val { color: var(--text); min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
:is(#sb, #home) .mc-kv-val.is-mono { font-family: var(--mono); font-size: 11.5px; }
:is(#sb, #home) .mc-stat-row { display: grid; grid-template-columns: repeat(auto-fit, minmax(118px, 1fr)); gap: 8px; }
:is(#sb, #home) .mc-stat { display: flex; flex-direction: column; gap: 2px; padding: 8px 10px; border: 1px solid var(--border); border-radius: 10px; background: color-mix(in srgb, var(--bg) 40%, var(--panel)); min-width: 0; }
:is(#sb, #home) .mc-stat-label { font-size: 10.5px; text-transform: uppercase; letter-spacing: .04em; color: var(--gray-dim); overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
:is(#sb, #home) .mc-stat-value { font-size: 18px; font-weight: 700; line-height: 1.2; color: var(--text); font-variant-numeric: tabular-nums; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
:is(#sb, #home) .mc-stat-sub { font-size: 11px; color: var(--gray-dim); overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
:is(#sb, #home) .mc-pre { margin: 0; padding: 8px; border-radius: 8px; background: var(--bg); border: 1px solid var(--border); color: var(--muted); font: 11px/1.5 var(--mono); white-space: pre-wrap; overflow-wrap: anywhere; max-height: 220px; overflow: auto; }
:is(#sb, #home) .mc-two { display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); gap: 12px; align-items: start; }
@media (max-width: 980px) { :is(#sb, #home) .mc-two { grid-template-columns: minmax(0, 1fr); } }
"#;

pub fn collapsed(st: &str, key: &str) -> String {
    format!("(({st}.mcCollapsed && {st}.mcCollapsed['{key}']) ? ' is-collapsed' : '')")
}

pub fn toggle(st: &str, key: &str) -> String {
    format!("{st}.mcToggle('{key}')")
}

pub fn toggle_card(store: &str, args: &js_sys::Array) -> wasm_bindgen::JsValue {
    let s = mjs::store_ref(store);
    let key = js::arg_str(args, 0);
    if key.is_empty() {
        return wasm_bindgen::JsValue::UNDEFINED;
    }
    let map = js::get(&s, "mcCollapsed");
    if js::is_missing(&map) || !map.is_object() {
        js::set(&s, "mcCollapsed", &js::obj().into());
    }
    let map = js::get(&s, "mcCollapsed");
    let next = !js::get_bool(&map, &key);
    js::set_bool(&map, &key, next);
    mjs::redraw();
    wasm_bindgen::JsValue::UNDEFINED
}

pub fn hover_map(store: &str, field: &str, args: &js_sys::Array) -> wasm_bindgen::JsValue {
    let s = mjs::store_ref(store);
    let owner = js::arg_str(args, 0);
    let key = js::arg_str(args, 1);
    if owner.is_empty() {
        return wasm_bindgen::JsValue::UNDEFINED;
    }
    let map = js::get(&s, field);
    if js::is_missing(&map) || !map.is_object() {
        js::set(&s, field, &js::obj().into());
    }
    let map = js::get(&s, field);
    js::set_str(&map, &owner, &key);
    mjs::redraw();
    wasm_bindgen::JsValue::UNDEFINED
}

pub fn hover_seg(store: &str, args: &js_sys::Array) -> wasm_bindgen::JsValue {
    hover_map(store, "hoverSeg", args)
}

pub fn register() {
    css::inject("metrics-shared", CSS);
}
