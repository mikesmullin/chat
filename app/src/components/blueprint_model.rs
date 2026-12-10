use rustex1_kit::js;
use wasm_bindgen::JsValue;

/// Pure projections over the blueprint payload — shared by the factory store
/// and the samples store so the guide and the app cannot drift.

pub fn node_path(n: &JsValue) -> String {
    let p = js::get_str(n, "path");
    if p.is_empty() {
        js::get_str(n, "id")
    } else {
        p
    }
}

pub fn stage_appearance(bp: &JsValue, path: &str) -> JsValue {
    let nodes = js_sys::Array::try_from(js::get(bp, "nodes")).unwrap_or_default();
    let mut stages: Vec<String> = nodes.iter()
        .filter(|n| !js::get_bool(n, "reserved"))
        .map(|n| node_path(&n))
        .collect();
    stages.sort();
    stages.dedup();
    let node = node_of(bp, path);
    let reserved = js::get_bool(&node, "reserved");
    let kind = path.rsplit('/').next().unwrap_or(path);
    let icon = if reserved && kind == "start" { "chat" } else if reserved && kind == "end" { "check-circle" } else { "cube" };
    let color = if reserved {
        "var(--gray-dim)".to_string()
    } else {
        let index = stages.iter().position(|p| p == path).unwrap_or(0);
        crate::components::color_field::rainbow_hex(index as f64 / stages.len().max(1) as f64)
    };
    let out = js::obj();
    js::set_str(&out, "icon", icon);
    js::set_str(&out, "color", &color);
    out.into()
}

pub fn node_of(bp: &JsValue, path: &str) -> JsValue {
    let nodes = js_sys::Array::try_from(js::get(bp, "nodes")).unwrap_or_default();
    for n in nodes.iter() {
        if node_path(&n) == path {
            return n;
        }
    }
    js::obj().into()
}

pub fn edges_of(bp: &JsValue, key: &str, path: &str) -> JsValue {
    let edges = js_sys::Array::try_from(js::get(bp, "edges")).unwrap_or_default();
    let out = js_sys::Array::new();
    for e in edges.iter() {
        if js::get_str(&e, key) == path {
            out.push(&e);
        }
    }
    out.into()
}

pub fn stage_tree(bp: &JsValue) -> JsValue {
    let nodes = js_sys::Array::try_from(js::get(bp, "nodes")).unwrap_or_default();
    let out = js_sys::Array::new();
    let mut ordered: Vec<JsValue> = nodes.iter().collect();
    ordered.sort_by(|a, b| {
        let a_path = node_path(a);
        let b_path = node_path(b);
        let a_parts: Vec<&str> = a_path.split('/').collect();
        let b_parts: Vec<&str> = b_path.split('/').collect();
        for (a, b) in a_parts.iter().zip(b_parts.iter()) {
            let rank = |part: &str| match part { "start" => 0, "end" => 2, _ => 1 };
            let order = rank(a).cmp(&rank(b)).then_with(|| a.cmp(b));
            if !order.is_eq() { return order; }
        }
        a_parts.len().cmp(&b_parts.len())
    });
    for n in ordered {
        let path = node_path(&n);
        let depth = path.matches('/').count() as f64;
        let row = js::obj();
        js::set_str(&row, "path", &path);
        js::set_str(&row, "title", &js::get_str(&n, "title"));
        js::set_str(&row, "worker", &js::get_str(&n, "worker"));
        js::set_num(&row, "depth", depth);
        js::set_num(&row, "nested", js::get_num(&n, "nested"));
        js::set_num(&row, "runCount", js::get_num(&n, "runCount"));
        js::set_bool(&row, "scope", js::get_bool(&n, "scope"));
        js::set_str(&row, "key", &format!("stage-{path}"));
        js::set_str(&row, "indent", &format!("{}px", 10.0 + depth * 14.0));
        out.push(&row.into());
    }
    out.into()
}

pub fn run_groups(bp: &JsValue) -> JsValue {
    let nodes = js_sys::Array::try_from(js::get(bp, "nodes")).unwrap_or_default();
    let out = js_sys::Array::new();
    for n in nodes.iter() {
        let runs = js_sys::Array::try_from(js::get(&n, "runs")).unwrap_or_default();
        if runs.length() == 0 {
            continue;
        }
        let group = js::obj();
        js::set_str(&group, "path", &node_path(&n));
        js::set_str(&group, "title", &js::get_str(&n, "title"));
        let list = js_sys::Array::new();
        for (i, r) in runs.iter().enumerate() {
            let row = js::obj();
            let title = js::get_str(&r, "title");
            let label = if title.is_empty() {
                format!(
                    "{} #{}",
                    js::get_str(&r, "job"),
                    js::get_num(&r, "number") as i64
                )
            } else {
                title
            };
            js::set_str(&row, "key", &format!("{}-{i}", node_path(&n)));
            js::set_num(&row, "runId", js::get_num(&r, "runId"));
            js::set_str(&row, "sessionId", &js::get_str(&r, "sessionId"));
            js::set_str(&row, "title", &label);
            js::set_str(&row, "state", &js::get_str(&r, "state"));
            js::set_str(&row, "startedAt", &js::get_str(&r, "startedAt"));
            list.push(&row.into());
        }
        js::set(&group, "runs", &list);
        out.push(&group.into());
    }
    out.into()
}

pub fn workers(bp: &JsValue) -> JsValue {
    let w = js::get(bp, "workers");
    if js::is_missing(&w) {
        js_sys::Array::new().into()
    } else {
        w
    }
}
