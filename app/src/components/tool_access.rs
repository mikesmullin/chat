use std::cell::Cell;

use rustex1_kit::h::{lit, m, Node};
use rustex1_kit::{js, mjs};
use wasm_bindgen::closure::Closure;
use wasm_bindgen::JsValue;

use crate::css;
use crate::helpers::{highlight_json, markdown_to_html};

pub const CSS: &str = r#"
:is(#sb, #home) .tool-access { display: flex; flex-direction: column; gap: 10px; }
:is(#sb, #home) .ta-flags { display: flex; flex-wrap: wrap; gap: 14px; align-items: center; }
:is(#sb, #home) .ta-search {
  margin-left: auto; display: inline-flex; align-items: center; gap: 5px;
  border: 1px solid var(--border); border-radius: 7px; background: var(--panel-2);
  padding: 2px 7px; min-width: 190px;
}
:is(#sb, #home) .ta-search:focus-within { border-color: var(--accent); }
:is(#sb, #home) .ta-search .ph { font-size: 12px; color: var(--gray-dim); }
:is(#sb, #home) .ta-search input {
  flex: 1 1 auto; min-width: 0; border: 0; background: transparent; color: var(--fg);
  font: inherit; font-size: 11px; outline: none; padding: 2px 0;
}
:is(#sb, #home) .ta-warn {
  display: inline-flex; align-items: center; gap: 5px;
  font-size: 11px; color: var(--pastel-amber, #f0b072);
}
:is(#sb, #home) .ta-flag {
  display: inline-flex; align-items: center; gap: 6px;
  color: var(--gray-dim); font-size: 11px; line-height: 18px; cursor: pointer;
}
:is(#sb, #home) .ta-flag:hover { color: var(--fg); }
:is(#sb, #home) .ta-flag input {
  appearance: none; width: 15px; height: 15px; margin: 0;
  border: 1px solid var(--gray-dim); border-radius: 4px;
  background: var(--panel-2); cursor: pointer;
  display: inline-flex; align-items: center; justify-content: center;
}
:is(#sb, #home) .ta-flag input:checked {
  border-color: var(--accent); background: var(--accent);
}
:is(#sb, #home) .ta-flag input:checked::after {
  content: ""; width: 7px; height: 4px;
  border-left: 2px solid var(--panel);
  border-bottom: 2px solid var(--panel);
  transform: translateY(-1px) rotate(-45deg);
}
:is(#sb, #home) .ta-groups { display: flex; flex-direction: column; gap: 12px; }
:is(#sb, #home) .ta-group { display: flex; flex-direction: column; gap: 5px; }
:is(#sb, #home) .ta-group-head { display: flex; align-items: center; gap: 6px; }
:is(#sb, #home) .ta-group-name {
  font: 600 10px/1.5 var(--mono, monospace); letter-spacing: .08em; text-transform: uppercase;
  color: var(--gray-dim);
}
:is(#sb, #home) .ta-all {
  border: 0; background: transparent; padding: 0 2px; cursor: pointer;
  color: var(--gray-dim); font: 500 10px/1.5 var(--mono, monospace);
  text-decoration: underline; text-decoration-color: color-mix(in srgb, currentColor 40%, transparent);
}
:is(#sb, #home) .ta-all:hover { color: var(--accent); }
:is(#sb, #home) .ta-table {
  display: flex; flex-direction: column;
  border: 1px solid var(--line, var(--border)); border-radius: 8px; overflow: hidden;
}
:is(#sb, #home) .ta-row {
  display: grid; grid-template-columns: minmax(0, 1fr) 96px;
  gap: 8px; align-items: start; padding: 7px 9px;
  border-top: 1px solid var(--line-soft, var(--line, var(--border)));
  background: var(--panel-2);
}
:is(#sb, #home) .ta-row:first-child { border-top: 0; }
:is(#sb, #home) .ta-rows { column-width: 300px; column-gap: 8px; padding: 6px; }
:is(#sb, #home) .ta-rows .ta-row {
  break-inside: avoid;
  border: 1px solid var(--line-soft, var(--line, var(--border)));
  border-radius: 7px;
  margin: 0 0 6px;
  padding: 6px 8px;
}
:is(#sb, #home) .ta-row.ta-head {
  background: transparent; color: var(--gray-dim);
  font: 10px/1.5 var(--mono, monospace); letter-spacing: .06em; text-transform: uppercase;
}
:is(#sb, #home) .ta-fn { min-width: 0; display: flex; flex-direction: column; gap: 4px; }
:is(#sb, #home) .ta-name {
  font: 400 11px/1.6 var(--mono, monospace); color: var(--fg);
  overflow-wrap: anywhere;
}
:is(#sb, #home) .ta-desc blockquote {
  margin: 0; padding: 2px 0 2px 9px;
  border-left: 2px solid var(--line, var(--border));
  color: var(--gray); font-size: 11px; line-height: 1.55;
}
:is(#sb, #home) .ta-desc blockquote > :first-child { margin-top: 0; }
:is(#sb, #home) .ta-desc blockquote > :last-child { margin-bottom: 0; }
:is(#sb, #home) .ta-desc p { margin: 0.3em 0; }
:is(#sb, #home) .ta-desc code {
  font-family: var(--mono, monospace); font-size: 0.9em;
  background: var(--panel); border: 1px solid var(--line, var(--border));
  border-radius: 4px; padding: 0.05em 0.3em;
}
:is(#sb, #home) .ta-params {
  margin: 0; padding: 7px 9px;
  background: var(--panel); border: 1px solid var(--line, var(--border));
  border-radius: 7px; overflow-x: auto;
  font: 400 10.5px/1.55 var(--mono, monospace); color: var(--gray);
}
:is(#sb, #home) .ta-params .js-k { color: #c792ea; }
:is(#sb, #home) .ta-params .js-key { color: #82aaff; }
:is(#sb, #home) .ta-params .js-s { color: #a5d6a7; }
:is(#sb, #home) .ta-params .js-n { color: #f0b072; }
:is(#sb, #home) .ta-params .js-c { color: #6e7a8a; font-style: italic; }
:is(#sb, #home) .ta-access { display: flex; justify-content: flex-end; }
:is(#sb, #home) .ta-acl {
  display: inline-flex; align-items: center; gap: 5px;
  border: 1px solid var(--line, var(--border)); border-radius: 7px;
  background: transparent; color: var(--gray-dim);
  padding: 3px 7px; cursor: pointer;
  font: 500 10px/1.5 var(--mono, monospace); letter-spacing: .03em;
}
:is(#sb, #home) .ta-acl:hover { color: var(--fg); background: var(--panel); }
:is(#sb, #home) .ta-acl i { font-size: 12px; line-height: 1; }
:is(#sb, #home) .ta-acl.is-always { color: #4ade80; border-color: currentColor; }
:is(#sb, #home) .ta-acl.is-ask { color: var(--pastel-amber, #f0b072); border-color: currentColor; }
:is(#sb, #home) .ta-acl.is-none { color: var(--gray-dim); }
:is(#sb, #home) .ta-empty { margin: 0; color: var(--gray-dim); font-size: 11px; }
.ta-demo { width: min(560px, 100%); }
"#;

fn flag(st: &str, field: &str, method: &str, label: &str, hint: &str) -> Node {
    m("label").class("ta-flag").attr("title", hint).kids(vec![
        m("input")
            .attr("type", "checkbox")
            .bind("checked", &format!("{st}.{field}"))
            .on("change", &format!("{st}.{method}()")),
        m("span").child(lit(label)),
    ])
}

fn acl_button(st: &str) -> Node {
    let acl = format!("({st}.toolAcl[t.name] || 'none')");
    m("button")
        .class("ta-acl")
        .attr("type", "button")
        .attr(
            "title",
            "none hides the tool from the model · always lets it run · ask holds each call for approval",
        )
        .bind(
            "class",
            &format!("('ta-acl is-' + {acl})"),
        )
        .on("click", &format!("{st}.toggleToolAcl(t.name)"))
        .kids(vec![
            m("i").bind(
                "class",
                &format!(
                    "('ph ' + ({acl} === 'always' ? 'ph-check-circle' : ({acl} === 'ask' ? 'ph-question' : 'ph-circle')))"
                ),
            ),
            m("span").text(&acl),
        ])
}

pub fn table(st: &str) -> Node {
    m("div").class("tool-access").kids(vec![
        m("div").class("ta-flags").kids(vec![
            flag(
                st,
                "toolEnabledOnly",
                "toggleToolEnabled",
                "enabled",
                "show only tools that are always or ask",
            ),
            flag(
                st,
                "toolDescriptions",
                "toggleToolDescriptions",
                "descriptions",
                "show what each tool does",
            ),
            flag(
                st,
                "toolParams",
                "toggleToolParams",
                "params",
                "show the tool's parameter schema",
            ),
            m("label").class("ta-search").kids(vec![
                Node::icon("magnifying-glass"),
                m("input")
                    .attr("type", "text")
                    .attr("placeholder", "Search fns…")
                    .attr("aria-label", "Search functions")
                    .bind("value", &format!("{st}.toolFilterInput"))
                    .on("input", &format!("{st}.onToolSearch($event.target.value)")),
            ]),
        ]),
        m("div")
            .class("ta-warn")
            .show(&format!(
                "({st}.toolGroups.length > 0 && Object.keys({st}.toolAcl || {{}}).some(n => !{st}.toolGroups.some(g => g.tools.some(t => t.name === n))))"
            ))
            .kids(vec![
                Node::icon("warning"),
                m("span").text(&format!(
                    "((ns => ns.length ? ns.length + ' tools missing MCP: ' + [...new Set(ns.map(n => n.split('__')[0]))].join(', ') : '')(Object.keys({st}.toolAcl || {{}}).filter(n => !{st}.toolGroups.some(g => g.tools.some(t => t.name === n)))))"
                )),
            ]),
        m("div").class("ta-groups").kids(vec![
            m("div")
                .class("ta-group")
                .for_each(&format!("(g, gi) in {st}.toolGroups"))
                .key("g.group")
                .show(&format!("(!{st}.toolEnabledOnly || {st}.hasEnabled(g)) && {st}.toolGroupMatch(g)"))
                .kids(vec![
                    m("div")
                        .class("ta-group-head")
                        .kids(vec![
                            m("span").class("ta-group-name").text("g.group"),
                            m("button")
                                .class("ta-all")
                                .attr("type", "button")
                                .attr("title", "cycle every tool in this group: none → ask → always")
                                .on("click", &format!("{st}.toggleGroupAcl(g)"))
                                .child(lit("all")),
                        ]),
                    m("div").class("ta-table").kids(vec![
                        m("div").class("ta-row ta-head").kids(vec![
                            m("span").class("ta-fn").child(lit("fn")),
                            m("span").class("ta-access").child(lit("access")),
                        ]),
                        m("div").class("ta-rows").kids(vec![
                        m("div")
                            .class("ta-row")
                            .for_each("(t, ti) in g.tools")
                            .key("t.name")
                            .show(&format!("(!{st}.toolEnabledOnly || (({st}.toolAcl[t.name] || 'none') !== 'none')) && {st}.toolMatch(t)"))
                            .kids(vec![
                                m("div").class("ta-fn").kids(vec![
                                    m("code").class("ta-name").bind("title", "t.name").text("t.name.split('__').pop()"),
                                    m("div")
                                        .class("ta-desc")
                                        .show(&format!("{st}.toolDescriptions"))
                                        .inner_html("t.descriptionHtml"),
                                    m("div")
                                        .class("ta-params-wrap")
                                        .show(&format!("{st}.toolDescriptions && {st}.toolParams"))
                                        .inner_html("t.paramsHtml"),
                                ]),
                                m("div").class("ta-access").child(acl_button(st)),
                            ]),
                        ]),
                    ]),
                ]),
            m("p")
                .class("ta-empty")
                .show(&format!("{st}.toolGroups.length === 0"))
                .child(lit("No tools available.")),
            m("p")
                .class("ta-empty")
                .show(&format!("{st}.toolGroups.length > 0 && !{st}.anyToolMatch()"))
                .child(lit("No matching fns.")),
        ]),
    ])
}

pub fn prepare(groups: &JsValue) {
    if !js_sys::Array::is_array(groups) {
        return;
    }
    for group in js_sys::Array::from(groups).iter() {
        for tool in js_sys::Array::from(&js::get(&group, "tools")).iter() {
            let description = js::get_str(&tool, "description");
            let description_html = if description.trim().is_empty() {
                String::new()
            } else {
                format!(
                    "<blockquote>{}</blockquote>",
                    markdown_to_html(description.trim())
                )
            };
            js::set_str(&tool, "descriptionHtml", &description_html);

            let params = js::get(&tool, "params");
            let text = if params.is_undefined() || params.is_null() {
                "{}".to_string()
            } else {
                js_sys::JSON::stringify_with_replacer_and_space(
                    &params,
                    &JsValue::NULL,
                    &JsValue::from_f64(2.0),
                )
                .ok()
                .and_then(|v| v.as_string())
                .unwrap_or_else(|| "{}".to_string())
            };
            js::set_str(
                &tool,
                "paramsHtml",
                &format!("<pre class=\"ta-params\">{}</pre>", highlight_json(&text)),
            );
        }
    }
}

fn flag_key(field: &str) -> String {
    format!("chat.toolAccess.{field}")
}

pub fn stored_flag(field: &str, default: bool) -> bool {
    let storage = js::get(&js::global(), "localStorage");
    if js::is_missing(&storage) {
        return default;
    }
    let key = flag_key(field);
    let v = js::call(&storage, "getItem", &[JsValue::from_str(&key)]);
    match v.as_string().as_deref() {
        Some("1") | Some("true") => true,
        Some("0") | Some("false") => false,
        _ => default,
    }
}

fn remember_flag(field: &str, value: bool) {
    let storage = js::get(&js::global(), "localStorage");
    if js::is_missing(&storage) {
        return;
    }
    let key = flag_key(field);
    js::call(
        &storage,
        "setItem",
        &[
            JsValue::from_str(&key),
            JsValue::from_str(if value { "1" } else { "0" }),
        ],
    );
}

fn flip(store: &'static str, field: &str) -> JsValue {
    let s = mjs::store_ref(store);
    let next = !js::get_bool(&s, field);
    js::set_bool(&s, field, next);
    remember_flag(field, next);
    mjs::redraw();
    JsValue::UNDEFINED
}

pub fn toggle_descriptions(store: &'static str) -> impl FnMut(JsValue, js_sys::Array) -> JsValue {
    move |_this, _args| flip(store, "toolDescriptions")
}

pub fn toggle_enabled(store: &'static str) -> impl FnMut(JsValue, js_sys::Array) -> JsValue {
    move |_this, _args| flip(store, "toolEnabledOnly")
}

pub fn toggle_group_acl(store: &'static str) -> impl FnMut(JsValue, js_sys::Array) -> JsValue {
    move |_this, args| {
        let group = args.get(0);
        let tools = js_sys::Array::from(&js::get(&group, "tools"));
        let s = mjs::store_ref(store);
        let mut map = js::get(&s, "toolAcl");
        if !map.is_object() {
            map = js::obj().into();
        }
        let mut names: Vec<String> = Vec::new();
        let mut all_none = true;
        let mut all_always = true;
        for tool in tools.iter() {
            let name = js::get_str(&tool, "name");
            if name.is_empty() {
                continue;
            }
            let cur = js::get_str(&map, &name);
            let cur = if cur.is_empty() { "none".to_string() } else { cur };
            if cur != "none" { all_none = false; }
            if cur != "always" { all_always = false; }
            names.push(name);
        }
        if names.is_empty() {
            return JsValue::UNDEFINED;
        }
        let next = if all_none { "ask" } else if all_always { "none" } else { "always" };
        for name in names {
            js::set_str(&map, &name, next);
        }
        js::set(&s, "toolAcl", &map);
        mjs::redraw();
        JsValue::UNDEFINED
    }
}

pub fn has_enabled(store: &'static str) -> impl FnMut(JsValue, js_sys::Array) -> JsValue {
    move |_this, args| {
        let group = args.get(0);
        let tools = js_sys::Array::from(&js::get(&group, "tools"));
        let s = mjs::store_ref(store);
        let acl = js::get(&s, "toolAcl");
        for tool in tools.iter() {
            let name = js::get_str(&tool, "name");
            let access = js::get_str(&acl, &name);
            if !access.is_empty() && access != "none" {
                return JsValue::TRUE;
            }
        }
        JsValue::FALSE
    }
}

pub fn toggle_params(store: &'static str) -> impl FnMut(JsValue, js_sys::Array) -> JsValue {
    move |_this, _args| flip(store, "toolParams")
}

thread_local! {
    static SEARCH_SEQ: Cell<u32> = const { Cell::new(0) };
}

pub fn set_search(store: &'static str) -> impl FnMut(JsValue, js_sys::Array) -> JsValue {
    move |_this, args| {
        let query = js::arg_str(&args, 0);
        let seq = SEARCH_SEQ.with(|c| {
            let next = c.get().wrapping_add(1);
            c.set(next);
            next
        });
        let s = mjs::store_ref(store);
        js::set_str(&s, "toolFilterInput", &query);
        let cb = Closure::once_into_js(move || {
            if SEARCH_SEQ.with(|c| c.get()) != seq {
                return;
            }
            let s = mjs::store_ref(store);
            js::set_str(&s, "toolSearch", &query);
            mjs::redraw();
        });
        js::call_global("setTimeout", &[cb, JsValue::from_f64(500.0)]);
        JsValue::UNDEFINED
    }
}

fn matches_query(s: &JsValue, tool: &JsValue) -> bool {
    let q = js::get_str(s, "toolSearch").trim().to_lowercase();
    if q.is_empty() {
        return true;
    }
    if js::get_str(tool, "name").to_lowercase().contains(&q) {
        return true;
    }
    js::get_str(tool, "description").to_lowercase().contains(&q)
}

pub fn tool_match(store: &'static str) -> impl FnMut(JsValue, js_sys::Array) -> JsValue {
    move |_this, args| {
        let s = mjs::store_ref(store);
        JsValue::from_bool(matches_query(&s, &args.get(0)))
    }
}

pub fn group_match(store: &'static str) -> impl FnMut(JsValue, js_sys::Array) -> JsValue {
    move |_this, args| {
        let s = mjs::store_ref(store);
        let group = args.get(0);
        let tools = js_sys::Array::from(&js::get(&group, "tools"));
        let any = tools.iter().any(|tool| matches_query(&s, &tool));
        JsValue::from_bool(any)
    }
}

pub fn any_match(store: &'static str) -> impl FnMut(JsValue, js_sys::Array) -> JsValue {
    move |_this, _args| {
        let s = mjs::store_ref(store);
        let groups = js_sys::Array::from(&js::get(&s, "toolGroups"));
        let any = groups.iter().any(|group| {
            let tools = js_sys::Array::from(&js::get(&group, "tools"));
            tools.iter().any(|tool| matches_query(&s, &tool))
        });
        JsValue::from_bool(any)
    }
}

pub fn toggle_acl(store: &'static str) -> impl FnMut(JsValue, js_sys::Array) -> JsValue {
    move |_this, args| {
        let name = js::arg_str(&args, 0);
        if name.is_empty() {
            return JsValue::UNDEFINED;
        }
        let s = mjs::store_ref(store);
        let mut map = js::get(&s, "toolAcl");
        if !map.is_object() {
            map = js::obj().into();
        }
        let current = js::get_str(&map, &name);
        let next = match current.as_str() {
            "always" => "ask",
            "ask" => "none",
            _ => "always",
        };
        js::set_str(&map, &name, next);
        js::set(&s, "toolAcl", &map);
        mjs::redraw();
        JsValue::UNDEFINED
    }
}

pub fn demo() -> Node {
    m("div")
        .class("ta-demo")
        .child(table(crate::components::samples::EXPR))
}

pub fn register() {
    css::inject("tool-access", CSS);
}
