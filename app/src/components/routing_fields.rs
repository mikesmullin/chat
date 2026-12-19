use wasm_bindgen::closure::Closure;
use wasm_bindgen::JsValue;

use rustex1_kit::h::{lit, m, Node};
use rustex1_kit::mjs::Def;
use rustex1_kit::{js, mjs};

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
                .bind(
                    "value",
                    &format!("({UI}.comboOpen === ({key}) && {UI}.comboQuery ? {UI}.comboQuery : ({value_expr}))"),
                )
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
    let show = format!("({draft}.routing === 'everyone')");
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
                            combo(ctx, "(p.handle || p.ref || '')", "i"),
                            m("div").class("ae-row-actions").kids(vec![m("button")
                                .class("ae-mini-btn ae-del")
                                .attr("type", "button")
                                .attr("title", "Remove participant")
                                .on("click", &format!("{UI}.removeRow('{ctx}', i)"))
                                .child(Node::icon("trash"))]),
                        ])]),
                    m("div")
                        .class("ae-model-row ae-empty-row")
                        .show(&format!("{list_expr}.length === 0 && !({UI}.adding && '{ctx}' === 'sp')"))
                        .kids(vec![m("button")
                            .class("ae-mini-btn ae-add")
                            .attr("type", "button")
                            .attr("title", "Add participant")
                            .on("click", &format!("{UI}.addRow('{ctx}')"))
                            .child(Node::icon("plus"))]),
                    m("div")
                        .class("ae-model-row ae-add-row")
                        .show(&format!("'{ctx}' === 'sp' && {UI}.adding"))
                        .kids(vec![
                            m("span").class("ae-grab").attr("style", "visibility:hidden").child(Node::icon("dots-six-vertical")),
                            combo("sp", &format!("{UI}.newRef"), "-1"),
                            m("div").class("ae-row-actions").kids(vec![m("button")
                                .class("ae-mini-btn ae-del")
                                .attr("type", "button")
                                .attr("title", "Cancel")
                                .on("click", &format!("{UI}.cancelAdd()"))
                                .child(Node::icon("x"))]),
                        ]),
                ]),
            m("p")
                .class("ae-mode-note")
                .child(lit("turns will occur in the order above")),
        ])
}

/// Single lead-agent picker shown under Routing = Lead.
pub fn lead_field(draft: &str, lead_expr: &str, ctx: &str) -> Node {
    let show = format!("({draft}.routing === 'lead')");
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
    let agents_url = if q.is_empty() {
        "/api/agents?kind=all".to_string()
    } else {
        format!("/api/agents?kind=all&{q}")
    };
    rustex1_kit::api::get(&agents_url, None, move |v| {
        let s = mjs::store_ref(STORE);
        let out = js_sys::Array::new();
        let meta = js::obj();
        for a in js_sys::Array::from(&js::get(&v, "agents")).iter() {
            let name = js::get_str(&a, "name");
            if !name.is_empty() {
                out.push(&JsValue::from_str(&name));
                let m = js::obj();
                js::set_str(&m, "kind", "agent");
                js::set_str(&m, "icon", &js::get_str(&a, "icon"));
                js::set_str(&m, "accentColor", &js::get_str(&a, "accentColor"));
                js::set(&meta, &name, &m);
            }
        }
        rustex1_kit::api::get("/api/users", None, move |uv| {
            let s = mjs::store_ref(STORE);
            let out = out.clone();
            let meta = meta.clone();
            for u in js_sys::Array::from(&js::get(&uv, "users")).iter() {
                if js::get_bool(&u, "disabled") {
                    continue;
                }
                let mut handle = js::get_str(&u, "handle");
                if handle.is_empty() {
                    handle = js::get_str(&u, "name").to_lowercase();
                }
                if handle.is_empty() {
                    continue;
                }
                if !js_sys::Array::from(&out).iter().any(|x| x.as_string().as_deref() == Some(handle.as_str())) {
                    out.push(&JsValue::from_str(&handle));
                }
                let m = js::obj();
                js::set_str(&m, "kind", "user");
                js::set_str(&m, "icon", crate::components::presence::USER_ICON);
                js::set_str(&m, "accentColor", crate::components::presence::USER_ACCENT);
                js::set(&meta, &handle, &m);
            }
            let mut names: Vec<String> = out.iter().filter_map(|x| x.as_string()).collect();
            names.sort();
            let sorted = js_sys::Array::new();
            for n in names {
                sorted.push(&JsValue::from_str(&n));
            }
            js::set(&s, "options", &sorted.into());
            js::set(&s, "meta", &meta);
            mjs::redraw();
        });
    });
    JsValue::UNDEFINED
}

fn filtered_list(q: &str) -> Vec<String> {
    let s = mjs::store_ref(STORE);
    let mut out = Vec::new();
    let query = q.trim().to_lowercase();
    let ctx = js::get_str(&s, "comboCtx");
    let agents_only = ctx == "sl" || ctx == "gl";
    let meta = js::get(&s, "meta");
    for o in js_sys::Array::from(&js::get(&s, "options")).iter() {
        if let Some(name) = o.as_string() {
            if agents_only {
                let entry = js::get(&meta, &name);
                if js::get_str(&entry, "kind") == "user" {
                    continue;
                }
            }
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
        js::set_str(&s, "comboCtx", &ctx);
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

fn ops_url(sid: &str) -> String {
    format!("/api/sessions/{sid}/participants/ops")
}

fn ops_invite(sid: &str, name: &str, seat: Option<f64>) {
    let payload = js::obj();
    js::set_str(&payload, "op", "invite");
    js::set_str(&payload, "name", name);
    if let Some(seat) = seat {
        js::set_num(&payload, "seat", seat);
    }
    rustex1_kit::api::post_json(&ops_url(sid), &payload.into(), |_| {
        reload_live_roster();
        mjs::redraw();
    });
}

fn ops_kick(sid: &str, id: f64) {
    let payload = js::obj();
    js::set_str(&payload, "op", "kick");
    js::set_num(&payload, "id", id);
    rustex1_kit::api::post_json(&ops_url(sid), &payload.into(), |_| {
        reload_live_roster();
        mjs::redraw();
    });
}

fn write_pick(ctx: &str, i: i64, value: &str) {
    match ctx {
        "sp" => {
            let live = mjs::store_ref("live");
            let sid = js::get_str(&live, "activeId");
            if sid.is_empty() || value.is_empty() {
                return;
            }
            let ui = mjs::store_ref(STORE);
            if i < 0 {
                js::set_bool(&ui, "adding", false);
                js::set_str(&ui, "newRef", "");
                ops_invite(&sid, value, None);
                return;
            }
            let rows = js_sys::Array::from(&js::get(&live, "activeOthers"));
            if i as u32 >= rows.length() {
                return;
            }
            let p = rows.get(i as u32);
            let old_handle = js::get_str(&p, "handle");
            if old_handle == value {
                return;
            }
            let old_id = js::get_num(&p, "id");
            let seat = js::get_num(&p, "seat");
            let payload = js::obj();
            js::set_str(&payload, "op", "invite");
            js::set_str(&payload, "name", value);
            js::set_num(&payload, "seat", seat);
            let sid2 = sid.clone();
            rustex1_kit::api::post_json(&ops_url(&sid), &payload.into(), move |v| {
                if js::get_bool(&v, "ok") && old_id > 0.0 {
                    ops_kick(&sid2, old_id);
                } else {
                    reload_live_roster();
                    mjs::redraw();
                }
            });
        }
        "gp" => {
            let s = mjs::store_ref("groupDraft");
            let rows = js_sys::Array::from(&js::get(&s, "participants"));
            if i < 0 || i as u32 >= rows.length() {
                return;
            }
            let row = rows.get(i as u32);
            js::set_str(&row, "handle", value);
            let ui = mjs::store_ref(STORE);
            let meta = js::get(&ui, "meta");
            let entry = js::get(&meta, value);
            let kind = js::get_str(&entry, "kind");
            js::set_str(&row, "kind", if kind.is_empty() { "agent" } else { &kind });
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
    let s = mjs::store_ref(STORE);
    js::set_str(&s, "comboQuery", &value);
    js::set_num(&s, "comboActive", 0.0);
    mjs::redraw();
    JsValue::UNDEFINED
}

fn combo_pick(_this: JsValue, args: js_sys::Array) -> JsValue {
    let value = js::arg_str(&args, 0);
    let ctx = js::arg_str(&args, 1);
    let i = js::arg_num(&args, 2, 0.0) as i64;
    let s = mjs::store_ref(STORE);
    js::set_str(&s, "comboOpen", "");
    js::set_str(&s, "comboQuery", "");
    write_pick(&ctx, i, &value);
    mjs::redraw();
    JsValue::UNDEFINED
}

fn combo_key(_this: JsValue, args: js_sys::Array) -> JsValue {
    let ev = js::arg(&args, 0);
    let key = js::get_str(&ev, "key");
    let ctx = js::arg_str(&args, 1);
    let i = js::arg_num(&args, 2, 0.0) as i64;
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
            let value = if !list.is_empty() {
                let idx = (js::get_num(&s, "comboActive") as usize).min(list.len() - 1);
                list[idx].clone()
            } else {
                js::get_str(&s, "comboQuery")
            };
            js::set_str(&s, "comboOpen", "");
            js::set_str(&s, "comboQuery", "");
            if !value.is_empty() {
                write_pick(&ctx, i, &value);
            }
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

fn group_rows() -> js_sys::Array {
    js_sys::Array::from(&js::get(&mjs::store_ref("groupDraft"), "participants"))
}

fn group_write(rows: js_sys::Array) {
    js::set(&mjs::store_ref("groupDraft"), "participants", &rows.into());
}

fn focus_add_row() {
    let later = Closure::once_into_js(move |_: JsValue| {
        if let Some(el) = js::query(".ae-add-row .ae-combo-input") {
            js::call(&el, "focus", &[]);
        }
    });
    js::call_global("setTimeout", &[later, JsValue::from_f64(40.0)]);
}

fn add_row(_this: JsValue, args: js_sys::Array) -> JsValue {
    let ctx = js::arg_str(&args, 0);
    if ctx == "sp" {
        let ui = mjs::store_ref(STORE);
        js::set_bool(&ui, "adding", true);
        js::set_str(&ui, "newRef", "");
        js::set_str(&ui, "comboOpen", "");
        js::set_str(&ui, "comboQuery", "");
        mjs::redraw();
        focus_add_row();
        return JsValue::UNDEFINED;
    }
    if ctx == "gp" {
        let rows = group_rows();
        let row = js::obj();
        js::set_str(&row, "kind", "agent");
        js::set_str(&row, "handle", "");
        rows.push(&row);
        group_write(rows);
        mjs::redraw();
    }
    JsValue::UNDEFINED
}

fn cancel_add(_this: JsValue, _args: js_sys::Array) -> JsValue {
    let ui = mjs::store_ref(STORE);
    js::set_bool(&ui, "adding", false);
    js::set_str(&ui, "newRef", "");
    js::set_str(&ui, "comboOpen", "");
    js::set_str(&ui, "comboQuery", "");
    mjs::redraw();
    JsValue::UNDEFINED
}

fn remove_row(_this: JsValue, args: js_sys::Array) -> JsValue {
    let ctx = js::arg_str(&args, 0);
    let index = js::arg_num(&args, 1, -1.0) as i64;
    if index < 0 {
        return JsValue::UNDEFINED;
    }
    if ctx == "sp" {
        let live = mjs::store_ref("live");
        let sid = js::get_str(&live, "activeId");
        let rows = js_sys::Array::from(&js::get(&live, "activeOthers"));
        if !sid.is_empty() && (index as u32) < rows.length() {
            let id = js::get_num(&rows.get(index as u32), "id");
            if id > 0.0 {
                ops_kick(&sid, id);
            }
        }
        return JsValue::UNDEFINED;
    }
    if ctx == "gp" {
        let rows = group_rows();
        if (index as u32) >= rows.length() {
            return JsValue::UNDEFINED;
        }
        let kept = js_sys::Array::new();
        for (i, r) in rows.iter().enumerate() {
            if i as i64 != index {
                kept.push(&r);
            }
        }
        group_write(kept);
        mjs::redraw();
    }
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
        let rows: js_sys::Array = if ctx == "sp" {
            js_sys::Array::from(&js::get(&mjs::store_ref("live"), "activeOthers"))
        } else {
            group_rows()
        };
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
            if ctx == "gp" {
                let out = js_sys::Array::new();
                for r in order {
                    out.push(&r);
                }
                group_write(out);
                mjs::redraw();
            } else if ctx == "sp" {
                let live = mjs::store_ref("live");
                let sid = js::get_str(&live, "activeId");
                let payload = js::obj();
                js::set_str(&payload, "op", "reorder");
                let ids = js_sys::Array::new();
                for r in order {
                    ids.push(&JsValue::from_f64(js::get_num(&r, "id")));
                }
                js::set(&payload, "ids", &ids.into());
                if !sid.is_empty() {
                    rustex1_kit::api::post_json(&ops_url(&sid), &payload.into(), |_| {
                        reload_live_roster();
                        mjs::redraw();
                    });
                }
            }
        }
    }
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
        .str("comboCtx", "")
        .str("comboQuery", "")
        .bool("adding", false)
        .str("newRef", "")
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
        .method("cancelAdd", cancel_add)
        .method("dragStart", drag_start)
        .method("dragOver", drag_over)
        .method("drop", drop)
        .method("dragEnd", drag_end);
    mjs::store(STORE, &d.finish());
}