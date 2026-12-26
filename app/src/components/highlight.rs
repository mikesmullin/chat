use std::cell::Cell;

use wasm_bindgen::prelude::*;
use wasm_bindgen::JsCast;

use rustex1_kit::{js, lifecycle, mjs};

use crate::css;

pub const CSS: &str = r#"
.mjs-chat .hi {
  background: rgba(250, 204, 21, 0.35);
  border-radius: 2px;
  cursor: pointer;
}
"#;

const HI_JS: &str = r#"
window.__chatHi = {
  scopeOf(node) {
    while (node && node !== document) {
      const cl = node.classList;
      if (cl && cl.contains('bubble-assistant') && !cl.contains('streaming')) return node;
      node = node.parentNode;
    }
    return null;
  },
  wrap() {
    const sel = window.getSelection();
    if (!sel || sel.isCollapsed || sel.rangeCount === 0) return '';
    const range = sel.getRangeAt(0);
    const scope = this.scopeOf(range.commonAncestorContainer);
    if (!scope) return '';
    const walker = document.createTreeWalker(scope, NodeFilter.SHOW_TEXT);
    const targets = [];
    while (walker.nextNode()) {
      const t = walker.currentNode;
      if (range.intersectsNode(t)) targets.push(t);
    }
    let text = '';
    const made = [];
    for (const t of targets) {
      let start = 0, end = t.length;
      if (range.startContainer === t) start = range.startOffset;
      if (range.endContainer === t) end = range.endOffset;
      if (start >= end) continue;
      const span = document.createElement('span');
      span.className = 'hi';
      made.push(span);
      const after = t.splitText(end);
      const mid = t.splitText(start);
      t.parentNode.insertBefore(span, after);
      span.appendChild(mid);
      text += mid.nodeValue;
    }
    for (const sp of made) sp.dataset.hi = text;
    sel.removeAllRanges();
    return text;
  },
  unwrap(el) {
    const parent = el.parentNode;
    if (!parent) return;
    while (el.firstChild) parent.insertBefore(el.firstChild, el);
    parent.removeChild(el);
    parent.normalize();
  },
  reapply(snippets) {
    for (const s of snippets) {
      if (!s) continue;
      for (const scope of document.querySelectorAll('.bubble-assistant:not(.streaming)')) {
        let guard = 0;
        while (guard++ < 50) {
          const walker = document.createTreeWalker(scope, NodeFilter.SHOW_TEXT);
          const nodes = [];
          while (walker.nextNode()) {
            const t = walker.currentNode;
            if (t.parentElement && t.parentElement.classList.contains('hi')) continue;
            nodes.push(t);
          }
          let full = '';
          const spans = nodes.map(t => { const st = full.length; full += t.nodeValue; return [st, full.length]; });
          const idx = full.indexOf(s);
          if (idx === -1) break;
          const end = idx + s.length;
          for (let i = 0; i < nodes.length; i++) {
            const st = spans[i][0], en = spans[i][1];
            const a = Math.max(idx, st), b = Math.min(end, en);
            if (a >= b) continue;
            const t = nodes[i];
            const span = document.createElement('span');
            span.className = 'hi';
            span.dataset.hi = s;
            const after = t.splitText(b - st);
            const mid = t.splitText(a - st);
            t.parentNode.insertBefore(span, after);
            span.appendChild(mid);
          }
        }
      }
    }
  }
};
"#;

thread_local! {
    static SCHEDULED: Cell<bool> = const { Cell::new(false) };
}

fn hi_key(session: &str) -> String {
    format!("chat.hi.{session}")
}

fn active_session() -> String {
    if mjs::has_store("live") {
        let id = js::get_str(&mjs::store_ref("live"), "activeId");
        if !id.is_empty() {
            return id;
        }
    }
    if mjs::has_store("samples") {
        let id = js::get_str(&mjs::store_ref("samples"), "activeId");
        if !id.is_empty() {
            return id;
        }
    }
    String::new()
}

fn hi_list(session: &str) -> Vec<String> {
    let Some(arr) = crate::helpers::ls_str_list(&hi_key(session)) else {
        return Vec::new();
    };
    js_sys::Array::from(&arr)
        .iter()
        .filter_map(|v| v.as_string())
        .collect()
}

fn hi_save(session: &str, list: &[String]) {
    let arr = js_sys::Array::new();
    for s in list {
        arr.push(&JsValue::from_str(s));
    }
    crate::helpers::ls_set_str_list(&hi_key(session), &arr.into());
}

fn inject_script() {
    let doc = js::document();
    let existing = js::call(&doc, "getElementById", &[JsValue::from_str("chat-hi-script")]);
    if !js::is_missing(&existing) && !existing.is_null() {
        js::set_str(&existing, "textContent", HI_JS);
        return;
    }
    let script = js::call(&doc, "createElement", &[JsValue::from_str("script")]);
    js::set_str(&script, "id", "chat-hi-script");
    js::set_str(&script, "textContent", HI_JS);
    let heads = js::call(&doc, "getElementsByTagName", &[JsValue::from_str("head")]);
    let head = js::get(&heads, "0");
    let _ = js::call(&head, "appendChild", &[script]);
}

fn bind_mouseup() {
    let global = js::global();
    let doc = js::get(&global, "document");
    let old = js::get(&global, "__chatHiMouseup");
    if !js::is_missing(&old) && !old.is_null() {
        let _ = js::call(&doc, "removeEventListener", &[JsValue::from_str("mouseup"), old]);
    }
    let token = lifecycle::token();
    let handler = Closure::wrap(Box::new(move |_ev: JsValue| {
        if !lifecycle::am_current_token(&token) {
            return;
        }
        let hi = js::get(&js::global(), "__chatHi");
        if js::is_missing(&hi) {
            return;
        }
        let text = js::call(&hi, "wrap", &[]).as_string().unwrap_or_default();
        if text.trim().is_empty() {
            return;
        }
        let session = active_session();
        if session.is_empty() {
            return;
        }
        let mut list = hi_list(&session);
        if !list.contains(&text) {
            list.push(text);
            hi_save(&session, &list);
        }
    }) as Box<dyn FnMut(JsValue)>)
    .into_js_value();
    js::call(
        &doc,
        "addEventListener",
        &[JsValue::from_str("mouseup"), handler.clone()],
    );
    js::set(&global, "__chatHiMouseup", &handler);
}

fn bind_click() {
    let global = js::global();
    let doc = js::get(&global, "document");
    let old = js::get(&global, "__chatHiClick");
    if !js::is_missing(&old) && !old.is_null() {
        let _ = js::call(&doc, "removeEventListener", &[JsValue::from_str("click"), old]);
    }
    let token = lifecycle::token();
    let handler = Closure::wrap(Box::new(move |ev: JsValue| {
        if !lifecycle::am_current_token(&token) {
            return;
        }
        let target = js::get(&ev, "target");
        if js::is_missing(&target) || !js::get(&target, "closest").is_function() {
            return;
        }
        let el = js::call(&target, "closest", &[JsValue::from_str(".hi")]);
        if js::is_missing(&el) {
            return;
        }
        let stored = js::call(&el, "getAttribute", &[JsValue::from_str("data-hi")])
            .as_string()
            .unwrap_or_default();
        let hi = if stored.is_empty() {
            js::get_str(&el, "textContent")
        } else {
            stored
        };
        let root = js::get(&js::global(), "__chatHi");
        if !js::is_missing(&root) {
            let _ = js::call(&root, "unwrap", &[el]);
        }
        if let Some(all) = js::query_all(".hi") {
            let n = js::get_num(&all, "length") as usize;
            for i in 0..n {
                let s = js::get(&all, &i.to_string());
                let sh = js::call(&s, "getAttribute", &[JsValue::from_str("data-hi")])
                    .as_string()
                    .unwrap_or_default();
                if sh == hi && !js::is_missing(&root) {
                    let _ = js::call(&root, "unwrap", &[s]);
                }
            }
        }
        let session = active_session();
        if !session.is_empty() && !hi.is_empty() {
            let mut list = hi_list(&session);
            list.retain(|s| s != &hi && !s.contains(&hi));
            hi_save(&session, &list);
        }
    }) as Box<dyn FnMut(JsValue)>)
    .into_js_value();
    js::call(
        &doc,
        "addEventListener",
        &[JsValue::from_str("click"), handler.clone()],
    );
    js::set(&global, "__chatHiClick", &handler);
}

pub fn reapply() {
    let session = active_session();
    if session.is_empty() {
        return;
    }
    let list = hi_list(&session);
    if list.is_empty() {
        return;
    }
    let hi = js::get(&js::global(), "__chatHi");
    if js::is_missing(&hi) {
        return;
    }
    let refs: Vec<&str> = list.iter().map(String::as_str).collect();
    let arr = js::array_of(&refs);
    let _ = js::call(&hi, "reapply", &[arr.into()]);
}

fn schedule() {
    if SCHEDULED.with(|s| s.replace(true)) {
        return;
    }
    let cb = Closure::once_into_js(move || {
        SCHEDULED.with(|s| s.set(false));
        if !lifecycle::am_current() {
            return;
        }
        reapply();
    });
    js::call(&js::global(), "setTimeout", &[cb.into(), JsValue::from_f64(80.0)]);
}

fn arm_observer() {
    let global = js::global();
    let old = js::get(&global, "__chatHiObserver");
    if !js::is_missing(&old) && !old.is_null() {
        let _ = js::call(&old, "disconnect", &[]);
    }
    let ctor = js::get(&global, "MutationObserver");
    let Ok(ctor) = ctor.dyn_into::<js_sys::Function>() else {
        return;
    };
    let token = lifecycle::token();
    let callback = Closure::wrap(Box::new(move |_evs: JsValue, _obs: JsValue| {
        if !lifecycle::am_current_token(&token) {
            return;
        }
        schedule();
    }) as Box<dyn FnMut(JsValue, JsValue)>)
    .into_js_value();
    let args = js_sys::Array::new();
    args.push(&callback);
    let Ok(observer) = js_sys::Reflect::construct(&ctor, &args) else {
        return;
    };
    let body = js::get(&js::document(), "body");
    if js::is_missing(&body) || body.is_null() {
        return;
    }
    let settings = js::obj();
    js::set_bool(&settings, "childList", true);
    js::set_bool(&settings, "subtree", true);
    js::set_bool(&settings, "characterData", true);
    let _ = js::call(&observer, "observe", &[body, settings.into()]);
    js::set(&global, "__chatHiObserver", &observer);
}

pub fn start() {
    inject_script();
    bind_mouseup();
    bind_click();
    arm_observer();
}

pub fn register() {
    css::inject("highlight", CSS);
}
