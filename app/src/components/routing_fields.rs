use wasm_bindgen::closure::Closure;
use wasm_bindgen::JsValue;

use rustex1_kit::h::{lit, m, Node};
use rustex1_kit::mjs::Def;
use rustex1_kit::{js, mjs};

use crate::components::dropdown::LEVELS;
use crate::css;

const UI: &str = "$store.routeUi";
const STORE: &str = "routeUi";

pub const CSS: &str = r#"
.ae-combo.ae-agent-combo .ae-combo-input { font-family: var(--sans); }
.ae-combo-badge { display: inline-flex; align-items: center; min-width: 0; }
.ae-combo-badge .name-tag { min-width: 0; }
.ae-combo-badge .name-tag-who { min-width: 0; }
.ae-combo-badge .name-tag-who > span { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
"#;

fn levels_dd(key_expr: &str, cur_expr: &str, pick_expr: &str) -> Node {
    m("div")
        .class("dropdown ae-reasoning")
        .bind(
            "class",
            &format!("($store.dropdown.open === ({key_expr}) ? 'open' : '')"),
        )
        .on(
            "click.outside",
            &format!("$store.dropdown.closeIf({key_expr})"),
        )
        .kids(vec![
            m("button")
                .class("dropdown-btn ae-mini-dd")
                .attr("type", "button")
                .on("click", &format!("$store.dropdown.toggle({key_expr})"))
                .kids(vec![
                    m("span")
                        .class("dropdown-value")
                        .text(&format!("(({cur_expr}) || 'default')")),
                    m("i").class("ph ph-caret-down dropdown-caret"),
                ]),
            m("div")
                .class("dropdown-menu down")
                .show(&format!("$store.dropdown.open === ({key_expr})"))
                .kids(
                    LEVELS
                        .iter()
                        .map(|v| {
                            m("button")
                                .class("dropdown-item")
                                .attr("type", "button")
                                .bind(
                                    "class",
                                    &format!("(({cur_expr}) === '{v}' ? 'on' : '')"),
                                )
                                .on("click", &pick_expr.replace("{}", v))
                                .child(m("span").class("dropdown-item-label").child(lit(*v)))
                        })
                        .collect::<Vec<_>>(),
                ),
        ])
}

fn combo(ctx: &str, value_expr: &str, idx_expr: &str) -> Node {
    let key = format!("'{ctx}:' + {idx_expr}");
    m("div")
        .class("ae-combo ae-agent-combo")
        .bind(
            "style",
            &format!("('--combo-input-w: ' + {UI}.comboChars() + 'ch')"),
        )
        .bind(
            "class",
            &format!("('ae-combo ae-agent-combo' + ({UI}.comboOpen === ({key}) ? ' is-open' : ''))"),
        )
        .on(
            "click.outside",
            &format!("{UI}.comboCloseIf({key})"),
        )
        .on(
            "click",
            &format!("{UI}.comboOpenAt('{ctx}', {idx_expr})"),
        )
        .kids(vec![
            m("span")
                .class("ae-combo-badge")
                .show(&format!("{UI}.comboOpen !== ({key}) && ({value_expr} || '').trim()"))
                .child(crate::components::name_tag::labeled(
                    &format!("{UI}.agentIcon({value_expr})"),
                    &format!("{UI}.agentAccent({value_expr})"),
                    value_expr,
                )),
            m("input")
                .class("ae-combo-input")
                .attr("type", "text")
                .attr("spellcheck", "false")
                .attr("autocomplete", "off")
                .attr("placeholder", "Choose agent…")
                .show(&format!("{UI}.comboOpen === ({key}) || !({value_expr} || '').trim()"))
                .bind("value", value_expr)
                .on(
                    "focus",
                    &format!("{UI}.comboOpenAt('{ctx}', {idx_expr})"),
                )
                .on(
                    "click",
                    &format!("{UI}.comboOpenAt('{ctx}', {idx_expr})"),
                )
                .on(
                    "input",
                    &format!("{UI}.comboInput($event, '{ctx}', {idx_expr})"),
                )
                .on(
                    "keydown",
                    &format!("{UI}.comboKey($event, '{ctx}', {idx_expr})"),
                ),
            m("i").class("ph ph-caret-down ae-combo-caret"),
            m("div")
                .class("ae-combo-menu")
                .show(&format!("{UI}.comboOpen === ({key})"))
                .kids(vec![m("button")
                    .class("ae-combo-opt")
                    .attr("type", "button")
                    .for_each(&format!("opt in {UI}.comboFiltered()"))
                    .key("opt")
                    .bind(
                        "class",
                        &format!(
                            "($index === {UI}.comboActive ? 'ae-combo-opt is-active' : 'ae-combo-opt')"
                        ),
                    )
                    .on(
                        "click",
                        &format!("{UI}.comboPick(opt, '{ctx}', {idx_expr})"),
                    )
                    .child(
                        crate::components::name_tag::labeled(
                            &format!("{UI}.agentIcon(opt)"),
                            &format!("{UI}.agentAccent(opt)"),
                            "opt",
                        ),
                    )]),
        ])
}

/// Ordered participants field shown under Routing = Everyone.
pub fn participants_field(draft: &str, list_expr: &str, ctx: &str) -> Node {
    let key_ctx = ctx;
    let show = if ctx == "sp" {
        format!(
            "({draft}.routing === 'everyone' || ((!{draft}.routing) && (!{draft}.inherited || {draft}.inherited.routing !== 'lead')))"
        )
    } else {
        format!("({draft}.routing === 'everyone')")
    };
    m("div")
        .class("ae-field")
        .show(&show)
        .kids(vec![
            m("label")
                .class("ae-label")
                .child(m("span").child(lit("Participants"))),
            m("div")
                .class("ae-models")
                .on(
                    "dragover.prevent",
                    &format!("{UI}.dragOver($event, '{ctx}')"),
                )
                .on("drop.prevent", &format!("{UI}.drop($event, '{ctx}')"))
                .kids(vec![m("div")
                    .class("ae-model-item")
                    .for_each(&format!("(p, i) in {list_expr}"))
                    .key("i")
                    .kids(vec![m("div")
                        .class("ae-model-row")
                        .bind(
                            "class",
                            &format!(
                                "('ae-model-row' + (i > 0 ? ' is-extra' : '') + ({UI}.dragIndex >= 0 && {UI}.dragCtx === '{key_ctx}' && {UI}.dropTarget === i ? ({UI}.dropBefore ? ' drop-before' : ' drop-after') : ''))"
                            ),
                        )
                        .kids(vec![
                            m("button")
                                .class("ae-mini-btn ae-add")
                                .attr("type", "button")
                                .attr("title", "Add participant")
                                .show("i === 0")
                                .on("click", &format!("{UI}.addRow('{ctx}')"))
                                .child(Node::icon("plus")),
                            m("span")
                                .class("ae-grab")
                                .attr("title", "Drag to reorder")
                                .attr("draggable", "true")
                                .show(&format!("{list_expr}.length > 1"))
                                .on(
                                    "dragstart",
                                    &format!("{UI}.dragStart($event, '{ctx}', i)"),
                                )
                                .on("dragend", &format!("{UI}.dragEnd()"))
                                .child(Node::icon("dots-six-vertical")),
                            combo(ctx, "p.ref", "i"),
                            levels_dd(
                                &format!("'rl-{ctx}-' + i"),
                                "p.reasoning",
                                &format!("{UI}.setReasoning('{ctx}', i, '{{}}')"),
                            ),
                            m("div").class("ae-row-actions").kids(vec![m("button")
                                .class("ae-mini-btn ae-del")
                                .attr("type", "button")
                                .attr("title", "Remove participant")
                                .on("click", &format!("{UI}.removeRow('{ctx}', i)"))
                                .child(Node::icon("trash"))]),
                        ])]),
                    m("div")
                        .class("ae-model-row ae-empty-row")
                        .show(&format!("{list_expr}.length === 0"))
                        .kids(vec![m("button")
                            .class("ae-mini-btn ae-add")
                            .attr("type", "button")
                            .attr("title", "Add participant")
                            .on("click", &format!("{UI}.addRow('{ctx}')"))
                            .child(Node::icon("plus"))]),
                ]),
            m("p")
                .class("ae-mode-note")
                .child(lit("turns will occur in the order above")),
        ])
}

/// Single lead-agent picker shown under Routing = Lead.
pub fn lead_field(draft: &str, lead_expr: &str, ctx: &str) -> Node {
    let show = if ctx == "sl" {
        format!("({draft}.routing === 'lead' || ((!{draft}.routing) && {draft}.inherited && {draft}.inherited.routing === 'lead'))")
    } else {
        format!("({draft}.routing === 'lead')")
    };
    m("div")
        .class("ae-field")
        .show(&show)
        .kids(vec![
            m("label")
                .class("ae-label")
                .child(m("span").child(lit("Lead"))),
            m("div").class("ae-models").kids(vec![m("div")
                .class("ae-model-row")
                .kids(vec![combo(ctx, lead_expr, "0")])]),
        ])
}

fn load_options(_this: JsValue, _args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    if js_sys::Array::from(&js::get(&s, "options")).length() > 0 {
        return JsValue::UNDEFINED;
    }
    let q = crate::api::scope_query();
    let url = if q.is_empty() {
        "/api/agents?kind=all".to_string()
    } else {
        format!("/api/agents?kind=all&{q}")
    };
    rustex1_kit::api::get(&url, None, move |v| {
        let s = mjs::store_ref(STORE);
        let out = js_sys::Array::new();
        let meta = js::obj();
        for a in js_sys::Array::from(&js::get(&v, "agents")).iter() {
            let name = js::get_str(&a, "name");
            if !name.is_empty() {
                out.push(&JsValue::from_str(&name));
                let m = js::obj();
                js::set_str(&m, "icon", &js::get_str(&a, "icon"));
                js::set_str(&m, "accentColor", &js::get_str(&a, "accentColor"));
                js::set(&meta, &name, &m);
            }
        }
        out.sort();
        js::set(&s, "options", &out.into());
        js::set(&s, "meta", &meta);
        mjs::redraw();
    });
    JsValue::UNDEFINED
}

fn filtered_list(q: &str) -> Vec<String> {
    let s = mjs::store_ref(STORE);
    let mut out = Vec::new();
    let query = q.trim().to_lowercase();
    for o in js_sys::Array::from(&js::get(&s, "options")).iter() {
        if let Some(name) = o.as_string() {
            if query.is_empty() || name.to_lowercase().contains(&query) {
                out.push(name);
            }
        }
    }
    out
}

fn combo_filtered(_this: JsValue, _args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    let q = js::get_str(&s, "comboQuery");
    let out = js_sys::Array::new();
    for o in filtered_list(&q) {
        out.push(&JsValue::from_str(&o));
    }
    out.into()
}

fn agent_icon(_this: JsValue, args: js_sys::Array) -> JsValue {
    let name = js::arg_str(&args, 0);
    let s = mjs::store_ref(STORE);
    let meta = js::get(&s, "meta");
    let entry = js::get(&meta, &name);
    let icon = js::get_str(&entry, "icon");
    if icon.is_empty() {
        JsValue::from_str(crate::components::agents::DEFAULT_ICON)
    } else {
        JsValue::from_str(&icon)
    }
}

fn agent_accent(_this: JsValue, args: js_sys::Array) -> JsValue {
    let name = js::arg_str(&args, 0);
    let s = mjs::store_ref(STORE);
    let meta = js::get(&s, "meta");
    let entry = js::get(&meta, &name);
    let accent = js::get_str(&entry, "accentColor");
    if accent.is_empty() {
        JsValue::from_str(crate::components::agents::DEFAULT_ACCENT)
    } else {
        JsValue::from_str(&accent)
    }
}

fn combo_chars(_this: JsValue, _args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    let mut max = 16usize;
    for o in js_sys::Array::from(&js::get(&s, "options")).iter() {
        if let Some(n) = o.as_string() {
            max = max.max(n.chars().count());
        }
    }
    JsValue::from_f64((max + 1) as f64)
}

fn combo_key_for(ctx: &str, i: i64) -> String {
    format!("{ctx}:{i}")
}

fn combo_open_at(_this: JsValue, args: js_sys::Array) -> JsValue {
    let ctx = js::arg_str(&args, 0);
    let i = js::arg_num(&args, 1, 0.0) as i64;
    let key = combo_key_for(&ctx, i);
    let s = mjs::store_ref(STORE);
    if js::get_str(&s, "comboOpen") != key {
        js::set_str(&s, "comboOpen", &key);
        js::set_str(&s, "comboQuery", "");
        js::set_num(&s, "comboActive", 0.0);
        load_options(JsValue::UNDEFINED, js_sys::Array::new());
        mjs::redraw();
        let later = Closure::once_into_js(move |_: JsValue| {
            if let Some(el) = js::query(".ae-combo.is-open .ae-combo-input") {
                js::call(&el, "focus", &[]);
            }
        });
        js::call_global("setTimeout", &[later, JsValue::from_f64(40.0)]);
    }
    JsValue::UNDEFINED
}

fn combo_close(_this: JsValue, _args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    js::set_str(&s, "comboOpen", "");
    js::set_str(&s, "comboQuery", "");
    mjs::redraw();
    JsValue::UNDEFINED
}

fn combo_close_if(_this: JsValue, args: js_sys::Array) -> JsValue {
    let key = js::arg_str(&args, 0);
    let s = mjs::store_ref(STORE);
    if js::get_str(&s, "comboOpen") == key {
        js::set_str(&s, "comboOpen", "");
        js::set_str(&s, "comboQuery", "");
        mjs::redraw();
    }
    JsValue::UNDEFINED
}

fn reload_live_roster() {
    if mjs::has_store("live") {
        js::call(&mjs::store_ref("live"), "reloadRoster", &[]);
    }
}

fn ctx_store(ctx: &str) -> (JsValue, &'static str) {
    match ctx {
        "gp" | "gl" => (mjs::store_ref("groupDraft"), ""),
        _ => (mjs::store_ref("sessionDraft"), ""),
    }
}

fn write_pick(ctx: &str, i: usize, value: &str, persist: bool) {
    match ctx {
        "sp" => {
            let s = mjs::store_ref("sessionDraft");
            let rows = js_sys::Array::from(&js::get(&s, "participants"));
            if i >= rows.length() as usize {
                return;
            }
            let row = rows.get(i as u32);
            js::set_str(&row, "ref", value);
            if !persist { return; }
            let id = js::get_num(&row, "id") as i64;
            let live = mjs::store_ref("live");
            let sid = js::get_str(&live, "activeId");
            if id > 0 {
                let payload = js::obj();
                js::set_str(&payload, "agentName", value);
                let _ = rustex1_kit::api::post_json(
                    &format!("/api/participants/{id}"),
                    &payload.into(),
                    |_| reload_live_roster(),
                );
            } else if !sid.is_empty() && !value.is_empty() {
                let payload = js::obj();
                js::set_str(&payload, "name", value);
                let v = value.to_string();
                rustex1_kit::api::post_json(
                    &format!("/api/sessions/{sid}/participants"),
                    &payload.into(),
                    move |resp| {
                        let s = mjs::store_ref("sessionDraft");
                        let rows = js_sys::Array::from(&js::get(&s, "participants"));
                        for r in rows.iter() {
                            if js::get_str(&r, "ref") == v && js::get_num(&r, "id") <= 0.0 {
                                let p = js::get(&resp, "participant");
                                js::set(&r, "id", &js::get(&p, "id"));
                                break;
                            }
                        }
                        reload_live_roster();
                        mjs::redraw();
                    },
                );
            }
        }
        "gp" => {
            let s = mjs::store_ref("groupDraft");
            let rows = js_sys::Array::from(&js::get(&s, "agentsList"));
            if i < rows.length() as usize {
                js::set_str(&rows.get(i as u32), "ref", value);
            }
        }
        "sl" => {
            js::set_str(&mjs::store_ref("sessionDraft"), "leadAgent", value);
        }
        "gl" => {
            js::set_str(&mjs::store_ref("groupDraft"), "leadAgent", value);
        }
        _ => {}
    }
}

fn combo_input(_this: JsValue, args: js_sys::Array) -> JsValue {
    let ev = js::arg(&args, 0);
    let target = js::get(&ev, "target");
    let value = js::get_str(&target, "value");
    let ctx = js::arg_str(&args, 1);
    let i = js::arg_num(&args, 2, 0.0) as usize;
    let s = mjs::store_ref(STORE);
    js::set_str(&s, "comboQuery", &value);
    js::set_num(&s, "comboActive", 0.0);
    write_pick(&ctx, i, &value, false);
    mjs::redraw();
    JsValue::UNDEFINED
}

fn combo_pick(_this: JsValue, args: js_sys::Array) -> JsValue {
    let value = js::arg_str(&args, 0);
    let ctx = js::arg_str(&args, 1);
    let i = js::arg_num(&args, 2, 0.0) as usize;
    let s = mjs::store_ref(STORE);
    write_pick(&ctx, i, &value, true);
    js::set_str(&s, "comboOpen", "");
    js::set_str(&s, "comboQuery", "");
    mjs::redraw();
    JsValue::UNDEFINED
}

fn combo_key(_this: JsValue, args: js_sys::Array) -> JsValue {
    let ev = js::arg(&args, 0);
    let key = js::get_str(&ev, "key");
    let ctx = js::arg_str(&args, 1);
    let i = js::arg_num(&args, 2, 0.0) as usize;
    let s = mjs::store_ref(STORE);
    match key.as_str() {
        "ArrowDown" | "ArrowUp" => {
            let _ = js::call(&ev, "preventDefault", &[]);
            let q = js::get_str(&s, "comboQuery");
            let n = filtered_list(&q).len() as i64;
            if n > 0 {
                let cur = js::get_num(&s, "comboActive") as i64;
                let next = if key == "ArrowDown" {
                    if cur + 1 >= n { 0 } else { cur + 1 }
                } else if cur <= 0 {
                    n - 1
                } else {
                    cur - 1
                };
                js::set_num(&s, "comboActive", next as f64);
                mjs::redraw();
            }
        }
        "Enter" => {
            let _ = js::call(&ev, "preventDefault", &[]);
            let q = js::get_str(&s, "comboQuery");
            let list = filtered_list(&q);
            if !list.is_empty() {
                let idx = (js::get_num(&s, "comboActive") as usize).min(list.len() - 1);
                write_pick(&ctx, i, &list[idx], true);
            }
            js::set_str(&s, "comboOpen", "");
            js::set_str(&s, "comboQuery", "");
            mjs::redraw();
        }
        "Escape" => {
            js::set_str(&s, "comboOpen", "");
            js::set_str(&s, "comboQuery", "");
            mjs::redraw();
        }
        _ => {}
    }
    JsValue::UNDEFINED
}

fn list_array(ctx: &str) -> js_sys::Array {
    match ctx {
        "gp" => js_sys::Array::from(&js::get(&mjs::store_ref("groupDraft"), "agentsList")),
        "sp" => js_sys::Array::from(&js::get(&mjs::store_ref("sessionDraft"), "participants")),
        _ => js_sys::Array::new(),
    }
}

fn write_list(ctx: &str, rows: js_sys::Array) {
    match ctx {
        "gp" => {
            js::set(&mjs::store_ref("groupDraft"), "agentsList", &rows.into());
        }
        "sp" => {
            js::set(&mjs::store_ref("sessionDraft"), "participants", &rows.into());
        }
        _ => {}
    }
}

fn add_row(_this: JsValue, args: js_sys::Array) -> JsValue {
    let ctx = js::arg_str(&args, 0);
    let row = js::obj();
    js::set_str(&row, "ref", "");
    js::set_str(&row, "reasoning", "");
    if ctx == "sp" {
        js::set_num(&row, "id", 0.0);
    }
    let rows = list_array(&ctx);
    rows.push(&row);
    write_list(&ctx, rows);
    mjs::redraw();
    JsValue::UNDEFINED
}

fn remove_row(_this: JsValue, args: js_sys::Array) -> JsValue {
    let ctx = js::arg_str(&args, 0);
    let index = js::arg_num(&args, 1, -1.0) as i64;
    let rows = list_array(&ctx);
    if index < 0 || index >= rows.length() as i64 {
        return JsValue::UNDEFINED;
    }
    let removed = rows.get(index as u32);
    let kept = js_sys::Array::new();
    for (i, r) in rows.iter().enumerate() {
        if i as i64 != index {
            kept.push(&r);
        }
    }
    write_list(&ctx, kept);
    if ctx == "sp" {
        let id = js::get_num(&removed, "id") as i64;
        if id > 0 {
            rustex1_kit::api::get(
                &format!("/api/participants/{id}"),
                Some("DELETE"),
                move |_| reload_live_roster(),
            );
        }
    }
    mjs::redraw();
    JsValue::UNDEFINED
}

fn set_reasoning(_this: JsValue, args: js_sys::Array) -> JsValue {
    let ctx = js::arg_str(&args, 0);
    let i = js::arg_num(&args, 1, 0.0) as usize;
    let value = js::arg_str(&args, 2);
    match ctx.as_str() {
        "sl" => {
            js::set_str(&mjs::store_ref("sessionDraft"), "leadReasoning", &value);
        }
        "gl" => {
            js::set_str(&mjs::store_ref("groupDraft"), "leadReasoning", &value);
        }
        "sp" => {
            let rows = list_array("sp");
            if i < rows.length() as usize {
                let row = rows.get(i as u32);
                js::set_str(&row, "reasoning", &value);
                let id = js::get_num(&row, "id") as i64;
                if id > 0 {
                    let payload = js::obj();
                    js::set_str(&payload, "reasoningEffort", &value);
                    let _ = rustex1_kit::api::post_json(
                        &format!("/api/participants/{id}"),
                        &payload.into(),
                        |_| reload_live_roster(),
                    );
                }
            }
        }
        "gp" => {
            let rows = list_array("gp");
            if i < rows.length() as usize {
                js::set_str(&rows.get(i as u32), "reasoning", &value);
            }
        }
        _ => {}
    }
    js::set_str(&mjs::store_ref("dropdown"), "open", "");
    mjs::redraw();
    JsValue::UNDEFINED
}

fn drag_start(_this: JsValue, args: js_sys::Array) -> JsValue {
    let ev = js::arg(&args, 0);
    let ctx = js::arg_str(&args, 1);
    let index = js::arg_num(&args, 2, -1.0);
    let dt = js::get(&ev, "dataTransfer");
    if !dt.is_undefined() && !dt.is_null() {
        let _ = js::call(
            &dt,
            "setData",
            &[JsValue::from_str("text/plain"), JsValue::from_str(&format!("{index}"))],
        );
        js::set_str(&dt, "effectAllowed", "move");
    }
    let s = mjs::store_ref(STORE);
    js::set_num(&s, "dragIndex", index);
    js::set_str(&s, "dragCtx", &ctx);
    js::set_num(&s, "dropTarget", -1.0);
    js::set_bool(&s, "dropBefore", false);
    mjs::redraw();
    JsValue::UNDEFINED
}

fn list_drop_target(ev: &JsValue) -> Option<(i64, bool)> {
    let cur = js::get(ev, "currentTarget");
    let items = js::call(&cur, "querySelectorAll", &[JsValue::from_str(".ae-model-item")]);
    let len = js::get_num(&items, "length") as i64;
    if len == 0 {
        return None;
    }
    let y = js::get_num(ev, "clientY");
    let mut target = len - 1;
    let mut before = false;
    for idx in 0..len {
        let item = js::call(&items, "item", &[JsValue::from_f64(idx as f64)]);
        let row = js::call(&item, "querySelector", &[JsValue::from_str(".ae-model-row")]);
        if row.is_null() || row.is_undefined() {
            continue;
        }
        let rect = js::call(&row, "getBoundingClientRect", &[]);
        let mid = js::get_num(&rect, "top") + js::get_num(&rect, "height") / 2.0;
        if y < mid {
            target = idx;
            before = true;
            break;
        }
        target = idx;
        before = false;
    }
    Some((target, before))
}

fn drag_over(_this: JsValue, args: js_sys::Array) -> JsValue {
    let ev = js::arg(&args, 0);
    let ctx = js::arg_str(&args, 1);
    let s = mjs::store_ref(STORE);
    if js::get_num(&s, "dragIndex") < 0.0 {
        return JsValue::UNDEFINED;
    }
    let _ = js::call(&ev, "preventDefault", &[]);
    let Some((target, before)) = list_drop_target(&ev) else {
        return JsValue::UNDEFINED;
    };
    let prev_t = js::get_num(&s, "dropTarget") as i64;
    let prev_b = js::get_bool(&s, "dropBefore");
    if prev_t != target || prev_b != before || js::get_str(&s, "dragCtx") != ctx {
        js::set_num(&s, "dropTarget", target as f64);
        js::set_bool(&s, "dropBefore", before);
        js::set_str(&s, "dragCtx", &ctx);
        mjs::redraw();
    }
    JsValue::UNDEFINED
}

fn drop(_this: JsValue, args: js_sys::Array) -> JsValue {
    let ev = js::arg(&args, 0);
    let ctx = js::arg_str(&args, 1);
    let _ = js::call(&ev, "preventDefault", &[]);
    let s = mjs::store_ref(STORE);
    let from = js::get_num(&s, "dragIndex") as i64;
    let mut before = js::get_bool(&s, "dropBefore");
    let drag_ctx = js::get_str(&s, "dragCtx");
    let target = if drag_ctx == ctx {
        js::get_num(&s, "dropTarget") as i64
    } else {
        match list_drop_target(&ev) {
            Some((t, b)) => {
                before = b;
                t
            }
            None => -1,
        }
    };
    js::set_num(&s, "dragIndex", -1.0);
    js::set_num(&s, "dropTarget", -1.0);
    js::set_bool(&s, "dropBefore", false);
    js::set_str(&s, "dragCtx", "");
    if drag_ctx == ctx && from >= 0 && target >= 0 && from != target {
        let rows = list_array(&ctx);
        let n = rows.length() as i64;
        if from < n && target < n {
            let mut order: Vec<JsValue> = rows.iter().collect();
            let item = order.remove(from as usize);
            let mut insert_at = if from < target { target - 1 } else { target };
            if !before {
                insert_at += 1;
            }
            let pos = insert_at.clamp(0, order.len() as i64) as usize;
            order.insert(pos, item);
            let out = js_sys::Array::new();
            for r in order {
                out.push(&r);
            }
            write_list(&ctx, out);
            if ctx == "sp" {
                let rows = list_array("sp");
                for (idx, r) in rows.iter().enumerate() {
                    let id = js::get_num(&r, "id") as i64;
                    if id > 0 {
                        let payload = js::obj();
                        js::set_num(&payload, "seat", idx as f64);
                        let _ = rustex1_kit::api::post_json(
                            &format!("/api/participants/{id}"),
                            &payload.into(),
                            |_| reload_live_roster(),
                        );
                    }
                }
            }
        }
    }
    mjs::redraw();
    JsValue::UNDEFINED
}

fn drag_end(_this: JsValue, _args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    js::set_num(&s, "dragIndex", -1.0);
    js::set_num(&s, "dropTarget", -1.0);
    js::set_bool(&s, "dropBefore", false);
    js::set_str(&s, "dragCtx", "");
    mjs::redraw();
    JsValue::UNDEFINED
}

pub fn register() {
    css::inject("routing-fields", CSS);
    let mut d = Def::new().named("store routeUi");
    d.val("options", &js_sys::Array::new().into())
        .val("meta", &js::obj().into())
        .str("comboOpen", "")
        .str("comboQuery", "")
        .num("comboActive", 0.0)
        .num("dragIndex", -1.0)
        .num("dropTarget", -1.0)
        .bool("dropBefore", false)
        .str("dragCtx", "")
        .method("loadOptions", load_options)
        .method("comboOpenAt", combo_open_at)
        .method("comboClose", combo_close)
        .method("comboCloseIf", combo_close_if)
        .method("comboFiltered", combo_filtered)
        .method("comboChars", combo_chars)
        .method("agentIcon", agent_icon)
        .method("agentAccent", agent_accent)
        .method("comboInput", combo_input)
        .method("comboPick", combo_pick)
        .method("comboKey", combo_key)
        .method("addRow", add_row)
        .method("removeRow", remove_row)
        .method("setReasoning", set_reasoning)
        .method("dragStart", drag_start)
        .method("dragOver", drag_over)
        .method("drop", drop)
        .method("dragEnd", drag_end);
    mjs::store(STORE, &d.finish());
}