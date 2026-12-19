use rustex1_kit::h::{lit, m, Node};
use rustex1_kit::{js, mjs};
use wasm_bindgen::{prelude::wasm_bindgen, JsCast, JsValue};

use crate::css;

pub const CSS: &str = r#"
:is(#sb, #home) .bp-graph-wrap {
  position: relative; flex: 1 1 auto; min-width: 0; overflow: hidden;
  height: 100%; min-height: 0; border-radius: 10px; touch-action: none;
  background-color: var(--panel-2);
  contain: layout paint; user-select: none; -webkit-user-select: none;
  overscroll-behavior: contain;
}
:is(#sb, #home) .bp-world, :is(#sb, #home) .bp-grid {
  position: absolute; top: 0; left: 0; transform-origin: 0 0;
}
:is(#sb, #home) .bp-graph-wrap[data-moving] > :is(.bp-world, .bp-grid) { will-change: transform; }
:is(#sb, #home) .bp-grid {
  bottom: -64px; right: -64px; pointer-events: none;
  background-image: radial-gradient(
    circle,
    color-mix(in srgb, var(--gray-dim) 38%, transparent) 1.1px,
    transparent 1.4px
  );
  background-size: 24px 24px;
}
:is(#sb, #home) .bp-graph { position: absolute; top: 0; left: 0; transform-origin: 0 0; }
:is(#sb, #home) .bp-scope {
  position: absolute; box-sizing: border-box; border: 1px dashed var(--gray-dim);
  border-radius: 14px; background: transparent; pointer-events: none;
}
:is(#sb, #home) .bp-node {
  position: absolute; width: 150px; height: 46px; box-sizing: border-box; padding: 5px 8px;
  border: 1px solid var(--border); border-radius: 10px; background: var(--panel);
  font-size: 11px; color: var(--fg); text-align: left; font: inherit; cursor: pointer;
}
:is(#sb, #home) .bp-node.is-dim { opacity: 0.25; }
:is(#sb, #home) .bp-node:hover { border-color: color-mix(in srgb, var(--accent) 45%, var(--border)); }
:is(#sb, #home) .bp-node.is-start { border-color: color-mix(in srgb, var(--accent) 55%, transparent); }
:is(#sb, #home) .bp-node.is-scope { border-style: dashed; }
:is(#sb, #home) .bp-node.is-reserved {
  width: 78px; padding: 5px 8px;
  background: color-mix(in srgb, var(--panel) 75%, var(--gray-dim));
  border-style: solid;
}
:is(#sb, #home) .bp-node.is-reserved .bp-node-id { font-size: 11px; font-weight: 600; }
:is(#sb, #home) .bp-node.is-on { background: var(--panel-2); border-color: var(--accent); box-shadow: 0 0 0 1px var(--accent) inset; }
:is(#sb, #home) .bp-node:focus-visible { outline: 2px solid var(--accent); outline-offset: 2px; }
:is(#sb, #home) .bp-node.st-pending { border: 1px dashed color-mix(in srgb, var(--gray-dim) 65%, transparent); }
:is(#sb, #home) .bp-node.st-idle, :is(#sb, #home) .bp-node.st-skipped { border: 1px solid var(--gray-dim); }
:is(#sb, #home) .bp-node.st-aborted { border: 1.5px solid #d9534f; }
:is(#sb, #home) .bp-si-skipped { color: var(--gray-dim); }
:is(#sb, #home) .bp-si-aborted { color: #d9534f; }

:is(#sb, #home) .bp-si-pending { color: var(--gray-dim); }
:is(#sb, #home) .bp-node.st-running { border: 1.5px solid var(--accent); box-shadow: 0 0 0 3px color-mix(in srgb, var(--accent) 22%, transparent); }
:is(#sb, #home) .bp-node.st-blocked { border: 1.5px solid #d9a441; }
:is(#sb, #home) .bp-node.st-fail, :is(#sb, #home) .bp-node.st-failure { border: 1.5px solid #d9534f; }
:is(#sb, #home) .bp-node.st-success { border: 1.5px solid #3fb950; }
:is(#sb, #home) .bp-state-icon { margin-left: auto; flex: none; width: 13px; height: 13px; display: inline-flex; align-items: center; justify-content: center; font-size: 13px; line-height: 1; }
:is(#sb, #home) .bp-node-question { margin-left: 4px; flex: none; font-size: 13px; line-height: 1; color: #d9a441; }
:is(#sb, #home) .bp-si-running { color: var(--accent); }
:is(#sb, #home) .bp-si-blocked { color: #d9a441; }
:is(#sb, #home) .bp-si-fail, :is(#sb, #home) .bp-si-failure { color: #d9534f; }
:is(#sb, #home) .bp-si-idle { color: var(--gray-dim); }
:is(#sb, #home) .bp-si-success { color: #3fb950; }
:is(#sb, #home) .bp-si-running {
  box-sizing: border-box;
  border: 2px solid var(--border);
  border-top-color: var(--accent);
  border-radius: 50%;
  animation: bp-spin 1s linear infinite;
}
:is(#sb, #home) .bp-si-running::before { content: none; }
:is(#sb, #home) .bp-si-success::before { content: '✓'; }
:is(#sb, #home) .bp-si-blocked::before { content: '⏸'; }
@keyframes bp-spin { from { transform: rotate(0) } to { transform: rotate(360deg) } }
:is(#sb, #home) .bp-retry {
  position: absolute; right: 4px; bottom: -22px; display: none; align-items: center; gap: 4px;
  padding: 2px 6px; border: 1px solid var(--border); border-radius: 7px;
  background: var(--panel); color: var(--gray); font: inherit; font-size: 10px; cursor: pointer;
}
:is(#sb, #home) .bp-node:hover .bp-retry { display: inline-flex; }
:is(#sb, #home) .bp-node-id { display: flex; align-items: center; gap: 5px; font-weight: 700; font-size: 12px; }
:is(#sb, #home) .bp-stage-icon { display: inline-flex; flex: none; font-size: 14px; line-height: 1; }
:is(#sb, #home) .bp-node-worker { overflow: hidden; white-space: nowrap; line-height: 16px; }
:is(#sb, #home) .bp-gate {
  position: absolute; top: -5px; right: -5px; width: 10px; height: 10px;
  border-radius: 50%; background: var(--accent);
}
:is(#sb, #home) .bp-edges { position: absolute; top: 0; left: 0; pointer-events: none; overflow: visible; }
:is(#sb, #home) .bp-edges .bp-edge {
  stroke: color-mix(in srgb, var(--gray-dim) 85%, transparent);
  stroke-width: 1.4;
  fill: none;
  transition: opacity 120ms ease;
}
:is(#sb, #home) .bp-edges .bp-edge.is-dim { opacity: 0.25; }
:is(#sb, #home) .bp-edges .bp-edge-hit { fill: none; stroke: transparent; stroke-width: 14; pointer-events: stroke; }

:is(#sb, #home) .bp-controls {
  position: absolute; left: 10px; bottom: 32px; z-index: 5;
  display: flex; gap: 4px; align-items: center;
  padding: 4px; border: 1px solid var(--border); border-radius: 10px;
  background: color-mix(in srgb, var(--panel) 88%, transparent);
}
:is(#sb, #home) .bp-ctl {
  width: 26px; height: 24px; display: inline-flex; align-items: center; justify-content: center;
  border: 0; border-radius: 7px; background: transparent; color: var(--gray-dim);
  font: inherit; font-size: 13px; cursor: pointer;
}
:is(#sb, #home) .bp-ctl:hover { background: var(--panel-2); color: var(--fg); }
:is(#sb, #home) .bp-ctl.is-wide { width: auto; padding: 0 8px; font-size: 11px; }
:is(#sb, #home) .bp-hint {
  position: absolute; left: 10px; bottom: 8px; z-index: 4;
  font-size: 10.5px; color: var(--gray-dim); max-width: calc(100% - 20px); pointer-events: none;
}
:is(#sb, #home) .bp-touch-hint { display: none; }
@media (any-pointer: coarse) {
  :is(#sb, #home) .bp-ctl { min-width: 44px; height: 44px; font-size: 18px; }
  :is(#sb, #home) .bp-ctl.is-wide { font-size: 14px; }
  :is(#sb, #home) .bp-mouse-hint { display: none; }
  :is(#sb, #home) .bp-touch-hint { display: inline; }
}
"#;

const CELL_W: f64 = 210.0;
const CELL_H: f64 = 110.0;
const NODE_W: f64 = 150.0;
const NODE_H: f64 = 46.0;
const CORNER: f64 = 6.0;
// Room around the row for wires that route above/below it (N/S ports).
const MARGIN: f64 = 44.0;
const STUB: f64 = 12.0;

fn node_path(n: &JsValue) -> String {
    let path = js::get_str(n, "path");
    if path.is_empty() {
        js::get_str(n, "id")
    } else {
        path
    }
}

/// A path through axis-aligned points with rounded corners, so routes read as
/// wires rather than as a chain of hard elbows.
fn rounded(raw: &[(f64, f64)], radius: f64) -> String {
    // Collapse points that sit on the line between their neighbours.
    let mut points: Vec<(f64, f64)> = Vec::new();
    for p in raw {
        if let Some(last) = points.last() {
            if (last.0 - p.0).abs() < 0.01 && (last.1 - p.1).abs() < 0.01 {
                continue;
            }
        }
        points.push(*p);
    }
    let mut i = 1;
    while points.len() > 2 && i + 1 < points.len() {
        let (a, b, c) = (points[i - 1], points[i], points[i + 1]);
        let collinear = ((a.0 - b.0).abs() < 0.01 && (b.0 - c.0).abs() < 0.01)
            || ((a.1 - b.1).abs() < 0.01 && (b.1 - c.1).abs() < 0.01);
        let forward = (b.0 - a.0) * (c.0 - b.0) + (b.1 - a.1) * (c.1 - b.1) >= 0.0;
        if collinear && forward {
            points.remove(i);
        } else {
            i += 1;
        }
    }
    if points.len() < 2 {
        return String::new();
    }
    let mut out = format!("M {:.1} {:.1}", points[0].0, points[0].1);
    for i in 1..points.len() - 1 {
        let (px, py) = points[i - 1];
        let (cx, cy) = points[i];
        let (nx, ny) = points[i + 1];
        let d1 = ((cx - px).powi(2) + (cy - py).powi(2)).sqrt();
        let d2 = ((nx - cx).powi(2) + (ny - cy).powi(2)).sqrt();
        let r = radius.min(d1 / 2.0).min(d2 / 2.0);
        if r <= 0.1 {
            out.push_str(&format!(" L {:.1} {:.1}", cx, cy));
            continue;
        }
        let a = (cx - (cx - px) / d1 * r, cy - (cy - py) / d1 * r);
        let b = (cx + (nx - cx) / d2 * r, cy + (ny - cy) / d2 * r);
        out.push_str(&format!(
            " L {:.1} {:.1} Q {:.1} {:.1} {:.1} {:.1}",
            a.0, a.1, cx, cy, b.0, b.1
        ));
    }
    let last = points[points.len() - 1];
    out.push_str(&format!(" L {:.1} {:.1}", last.0, last.1));
    out
}

fn route(
    start: (f64, f64),
    end: (f64, f64),
    from_side: &str,
    to_side: &str,
    positions: &std::collections::HashMap<String, (f64, f64, f64)>,
) -> Vec<(f64, f64)> {
    let offset = |point: (f64, f64), side: &str| match side {
        "top" => (point.0, point.1 - STUB),
        "right" => (point.0 + STUB, point.1),
        "bottom" => (point.0, point.1 + STUB),
        _ => (point.0 - STUB, point.1),
    };
    let a = offset(start, from_side);
    let b = offset(end, to_side);
    let mut xs = vec![(a.0 + b.0) / 2.0, a.0, b.0];
    let mut ys = vec![(a.1 + b.1) / 2.0, a.1, b.1];
    for (x, y, width) in positions.values() {
        xs.extend([x - STUB, x + width + STUB]);
        ys.extend([y - STUB, y + NODE_H + STUB]);
    }
    xs.sort_by(f64::total_cmp);
    xs.dedup();
    ys.sort_by(f64::total_cmp);
    ys.dedup();
    let mut candidates = vec![
        vec![start, a, (b.0, a.1), b, end],
        vec![start, a, (a.0, b.1), b, end],
    ];
    for x in xs {
        candidates.push(vec![start, a, (x, a.1), (x, b.1), b, end]);
    }
    for y in ys {
        candidates.push(vec![start, a, (a.0, y), (b.0, y), b, end]);
    }
    let score = |points: &Vec<(f64, f64)>| {
        let mut crossings = 0usize;
        let mut length = 0.0;
        let mut bends = 0usize;
        let mut last_dir = (0.0_f64, 0.0_f64);
        for pair in points.windows(2) {
            let (a, b) = (pair[0], pair[1]);
            let dx = b.0 - a.0;
            let dy = b.1 - a.1;
            if dx.abs() + dy.abs() < 0.01 { continue; }
            let dir = (dx.signum(), dy.signum());
            if last_dir != (0.0, 0.0) && last_dir != dir { bends += 1; }
            last_dir = dir;
            length += dx.abs() + dy.abs();
            for (x, y, width) in positions.values() {
                let intersects = if dx.abs() < 0.01 {
                    a.0 > *x + 0.01 && a.0 < x + width - 0.01 && a.1.min(b.1) < y + NODE_H - 0.01 && a.1.max(b.1) > y + 0.01
                } else {
                    a.1 > *y + 0.01 && a.1 < y + NODE_H - 0.01 && a.0.min(b.0) < x + width - 0.01 && a.0.max(b.0) > x + 0.01
                };
                if intersects { crossings += 1; }
            }
        }
        (crossings, length + bends as f64 * 12.0)
    };
    candidates.into_iter().map(|points| (score(&points), points))
        .min_by(|((ac, al), _), ((bc, bl), _)| ac.cmp(bc).then_with(|| al.total_cmp(bl)))
        .map(|(_, points)| points).unwrap_or_else(|| vec![start, end])
}

fn layout(bp: &JsValue) -> JsValue {
    let nodes = js::get(bp, "nodes").dyn_into::<js_sys::Array>().unwrap_or_default();
    let edges = js::get(bp, "edges").dyn_into::<js_sys::Array>().unwrap_or_default();
    let start = js::get_str(bp, "start");

    let mut pairs: Vec<(String, String, String)> = Vec::new();
    for e in edges.iter() {
        let from = js::get_str(&e, "from");
        let to = js::get_str(&e, "to");
        pairs.push((from, to, js::get_str(&e, "when")));
    }

    let mut depth: std::collections::HashMap<String, usize> = std::collections::HashMap::new();
    if !start.is_empty() {
        depth.insert(start.clone(), 0);
        let mut next: std::collections::HashMap<&str, Vec<&str>> = Default::default();
        for (from, to, _) in &pairs {
            next.entry(from).or_default().push(to);
        }
        let mut queue = std::collections::VecDeque::from([start.as_str()]);
        while let Some(id) = queue.pop_front() {
            let d = depth[id];
            for &to in next.get(id).into_iter().flatten() {
                if !depth.contains_key(to) {
                    depth.insert(to.to_owned(), d + 1);
                    queue.push_back(to);
                }
            }
        }
    }
    let max_depth = depth.values().max().copied().unwrap_or(0);
    let mut cols: Vec<Vec<JsValue>> = vec![Vec::new(); max_depth + 1];
    for n in nodes.iter() {
        let d = depth.get(&node_path(&n)).copied().unwrap_or(0);
        cols[d].push(n.clone());
    }

    let saved = js::get(bp, "graphState");
    let saved_nodes = js::get(&saved, "nodes");
    let mut positions: std::collections::HashMap<String, (f64, f64, f64)> = Default::default();
    let node_json = js_sys::Array::new();
    for (level, col) in cols.iter().enumerate() {
        for (index, n) in col.iter().enumerate() {
            let id = node_path(n);
            let saved_pos = js::get(&saved_nodes, &id);
            let (x, y) = if js::get(&saved_pos, "x").as_f64().is_some() && js::get(&saved_pos, "y").as_f64().is_some() {
                (js::get_num(&saved_pos, "x"), js::get_num(&saved_pos, "y"))
            } else {
                (MARGIN + index as f64 * CELL_W, MARGIN + level as f64 * CELL_H)
            };
            let width = if js::get(&n, "reserved").as_bool().unwrap_or(false) { 78.0 } else { NODE_W };
            positions.insert(id, (x, y, width));
            let item = js::obj();
            js::set(&item, "node", n);
            js::set_num(&item, "x", x);
            js::set_num(&item, "y", y);
            node_json.push(&item.into());
        }
    }
    let mut scope_paths: Vec<String> = nodes.iter()
        .filter(|n| js::get_bool(n, "scope"))
        .map(|n| node_path(&n))
        .collect();
    scope_paths.sort_by_key(|path| std::cmp::Reverse(path.matches('/').count()));
    let mut scope_bounds: Vec<(String, f64, f64, f64, f64)> = Vec::new();
    let padding = 22.0;
    for path in scope_paths {
        let prefix = format!("{path}/");
        let mut bounds: Option<(f64, f64, f64, f64)> = None;
        let mut include = |x: f64, y: f64, right: f64, bottom: f64| {
            bounds = Some(match bounds {
                Some((a, b, c, d)) => (a.min(x), b.min(y), c.max(right), d.max(bottom)),
                None => (x, y, right, bottom),
            });
        };
        for (id, (x, y, width)) in &positions {
            if id.starts_with(&prefix) { include(*x, *y, x + width, y + NODE_H); }
        }
        for (child, x, y, right, bottom) in &scope_bounds {
            if child.starts_with(&prefix) { include(*x, *y, *right, *bottom); }
        }
        if let Some((x, y, right, bottom)) = bounds {
            scope_bounds.push((path, x - padding, y - padding, right + padding, bottom + padding));
        }
    }
    let scope_json = js_sys::Array::new();
    for (path, x, y, right, bottom) in &scope_bounds {
        let item = js::obj();
        js::set_str(&item, "path", path);
        js::set_num(&item, "x", *x);
        js::set_num(&item, "y", *y);
        js::set_num(&item, "width", right - x);
        js::set_num(&item, "height", bottom - y);
        scope_json.push(&item.into());
    }
    let rect = |id: &str| -> (f64, f64) {
        positions.get(id).map(|p| (p.0, p.1)).unwrap_or((0.0, 0.0))
    };

    struct Plan {
        from: String,
        to: String,
        when: String,
        src_side: &'static str,
        dst_side: &'static str,
        src_off: f64,
        src_group: usize,
        dst_off: f64,
        dst_group: usize,
    }

    let chosen: Vec<(&str, &str)> = pairs.iter().map(|(from, to, _)| {
        if from == to { return ("right", "right"); }
        let (sx, sy, sw) = positions.get(from).copied().unwrap_or((0.0, 0.0, NODE_W));
        let (tx, ty, tw) = positions.get(to).copied().unwrap_or((0.0, 0.0, NODE_W));
        let target = (tx + tw / 2.0, ty + NODE_H / 2.0);
        let sides = [
            ("top", "bottom", sx + sw / 2.0, sy),
            ("right", "left", sx + sw, sy + NODE_H / 2.0),
            ("bottom", "top", sx + sw / 2.0, sy + NODE_H),
            ("left", "right", sx, sy + NODE_H / 2.0),
        ];
        let best = sides.iter().min_by(|a, b| {
            let distance = |side: &(&str, &str, f64, f64)| {
                (side.2 - target.0).powi(2) + (side.3 - target.1).powi(2)
            };
            distance(a).total_cmp(&distance(b))
        }).unwrap();
        (best.0, best.1)
    }).collect();

    let mut plans: Vec<Plan> = pairs
        .iter()
        .enumerate()
        .map(|(i, (from, to, when))| Plan {
            from: from.clone(),
            to: to.clone(),
            when: when.clone(),
            src_side: chosen[i].0,
            dst_side: chosen[i].1,
            src_off: 0.0,
            src_group: 1,
            dst_off: 0.0,
            dst_group: 1,
        })
        .collect();

    let mut ports: std::collections::HashMap<(String, &str), Vec<(usize, bool)>> = Default::default();
    for (i, plan) in plans.iter().enumerate() {
        ports.entry((plan.from.clone(), plan.src_side)).or_default().push((i, true));
        ports.entry((plan.to.clone(), plan.dst_side)).or_default().push((i, false));
    }
    for ((node, side), mut ends) in ports {
        let horizontal_side = side == "top" || side == "bottom";
        ends.sort_by(|a, b| {
            let center = |(i, source): (usize, bool)| {
                let other = if source { &plans[i].to } else { &plans[i].from };
                let (x, y, w) = positions.get(other).copied().unwrap_or((0.0, 0.0, NODE_W));
                if horizontal_side { x + w / 2.0 } else { y + NODE_H / 2.0 }
            };
            center(*a).total_cmp(&center(*b))
                .then_with(|| plans[a.0].from.cmp(&plans[b.0].from))
                .then_with(|| plans[a.0].to.cmp(&plans[b.0].to))
                .then_with(|| plans[a.0].when.cmp(&plans[b.0].when))
                .then_with(|| a.1.cmp(&b.1))
        });
        let count = ends.len();
        let length = if horizontal_side { positions.get(&node).map(|p| p.2).unwrap_or(NODE_W) } else { NODE_H };
        let step = if count > 1 { ((length - 12.0) / (count - 1) as f64).min(14.0) } else { 0.0 };
        for (slot, (i, source)) in ends.into_iter().enumerate() {
            let offset = (slot as f64 - (count - 1) as f64 / 2.0) * step;
            if source {
                plans[i].src_off = offset;
                plans[i].src_group = count;
            } else {
                plans[i].dst_off = offset;
                plans[i].dst_group = count;
            }
        }
    }

    let edge_json = js_sys::Array::new();
    let mut straight_lanes: std::collections::HashMap<(String, String), Vec<f64>> = Default::default();
    for plan in &plans {
        let (sx, sy) = rect(&plan.from);
        let (tx, ty) = rect(&plan.to);
        let port = |x: f64, y: f64, width: f64, side: &str, off: f64| -> (f64, f64) {
            match side {
                "right" => (x + width, y + NODE_H / 2.0 + off),
                "left" => (x, y + NODE_H / 2.0 + off),
                "bottom" => (x + (width / 2.0 + off).clamp(4.0, width - 4.0), y + NODE_H),
                _ => (x + (width / 2.0 + off).clamp(4.0, width - 4.0), y),
            }
        };
        let sw = positions.get(&plan.from).map(|p| p.2).unwrap_or(NODE_W);
        let tw = positions.get(&plan.to).map(|p| p.2).unwrap_or(NODE_W);
        let start = port(sx, sy, sw, plan.src_side, plan.src_off);
        let end = port(tx, ty, tw, plan.dst_side, plan.dst_off);
        let horizontal = matches!((plan.src_side, plan.dst_side), ("right", "left") | ("left", "right"));
        let vertical = matches!((plan.src_side, plan.dst_side), ("bottom", "top") | ("top", "bottom"));
        let forward = match plan.src_side {
            "right" => end.0 > start.0,
            "left" => end.0 < start.0,
            "bottom" => end.1 > start.1,
            _ => end.1 < start.1,
        };
        let (low, high, midpoint) = if horizontal {
            ((sy + 4.0).max(ty + 4.0), (sy + NODE_H - 4.0).min(ty + NODE_H - 4.0), (start.1 + end.1) / 2.0)
        } else {
            ((sx + 4.0).max(tx + 4.0), (sx + sw - 4.0).min(tx + tw - 4.0), (start.0 + end.0) / 2.0)
        };
        let pair = if plan.from <= plan.to { (plan.from.clone(), plan.to.clone()) } else { (plan.to.clone(), plan.from.clone()) };
        let mut line = None;
        if (horizontal || vertical) && forward && low <= high {
            let center = midpoint.clamp(low, high);
            let src_fixed = if horizontal { start.1 } else { start.0 };
            let dst_fixed = if horizontal { end.1 } else { end.0 };
            let mut candidates = if plan.src_group > 1 && plan.dst_group > 1 {
                if (src_fixed - dst_fixed).abs() < 0.01 { vec![src_fixed] } else { Vec::new() }
            } else if plan.src_group > 1 {
                vec![src_fixed]
            } else if plan.dst_group > 1 {
                vec![dst_fixed]
            } else {
                let mut options = vec![center, low, high];
                for delta in [8.0, 16.0, 24.0, 32.0] {
                    options.extend([(center - delta).clamp(low, high), (center + delta).clamp(low, high)]);
                }
                for (x, y, width) in positions.values() {
                    if horizontal { options.extend([y - 1.0, y + NODE_H + 1.0]); }
                    else { options.extend([x - 1.0, x + width + 1.0]); }
                }
                options
            };
            candidates.retain(|v| *v >= low && *v <= high);
            candidates.sort_by(|a, b| (a - center).abs().total_cmp(&(b - center).abs()).then_with(|| a.total_cmp(b)));
            let used = straight_lanes.get(&pair);
            let clear = |v: f64| positions.iter().all(|(id, (x, y, width))| {
                if id == &plan.from || id == &plan.to { return true; }
                if horizontal {
                    !(v > *y && v < y + NODE_H && start.0.min(end.0) < x + width && start.0.max(end.0) > *x)
                } else {
                    !(v > *x && v < x + width && start.1.min(end.1) < y + NODE_H && start.1.max(end.1) > *y)
                }
            });
            line = candidates.iter().copied().find(|v| clear(*v) && used.map(|lanes| lanes.iter().all(|x| (x - v).abs() >= 6.0)).unwrap_or(true))
                .or_else(|| candidates.iter().copied().find(|v| clear(*v)));
        }
        let points = if let Some(v) = line {
            straight_lanes.entry(pair).or_default().push(v);
            if horizontal { vec![(start.0, v), (end.0, v)] } else { vec![(v, start.1), (v, end.1)] }
        } else {
            route(start, end, plan.src_side, plan.dst_side, &positions)
        };

        let obj = js::obj();
        js::set_str(&obj, "key", &format!("{}>{}:{}", plan.from, plan.to, plan.when));
        js::set_str(&obj, "d", &rounded(&points, CORNER));
        js::set_str(&obj, "when", &plan.when);
        js::set_str(&obj, "from", &plan.from);
        js::set_str(&obj, "to", &plan.to);
        edge_json.push(&obj.into());
    }

    let min_x = scope_bounds.iter().map(|p| p.1).chain(positions.values().map(|p| p.0)).fold(0.0, f64::min) - MARGIN;
    let min_y = scope_bounds.iter().map(|p| p.2).chain(positions.values().map(|p| p.1)).fold(0.0, f64::min) - MARGIN;
    let max_x = scope_bounds.iter().map(|p| p.3).chain(positions.values().map(|p| p.0 + p.2)).fold(0.0, f64::max) + MARGIN;
    let max_y = scope_bounds.iter().map(|p| p.4).chain(positions.values().map(|p| p.1 + NODE_H)).fold(0.0, f64::max) + MARGIN;
    let out = js::obj();
    js::set(&out, "nodes", &node_json.into());
    js::set(&out, "scopes", &scope_json.into());
    js::set(&out, "edges", &edge_json.into());
    js::set_str(&out, "start", &start);
    js::set_num(&out, "width", max_x - min_x);
    js::set_num(&out, "height", max_y - min_y);
    js::set_num(&out, "minX", min_x);
    js::set_num(&out, "minY", min_y);
    out.into()
}

#[wasm_bindgen(raw_module = "/blueprint-viewport.js")]
extern "C" {
    #[wasm_bindgen(js_name = mountGraph)]
    fn mount_graph(wrap: &JsValue, store: &JsValue, field: &str, blueprint: &JsValue);
}

pub fn mount(store: JsValue, args: js_sys::Array) -> JsValue {
    mount_graph(&args.get(0), &store, &js::arg_str(&args, 1), &args.get(2));
    JsValue::UNDEFINED
}

pub fn layout_of(store: &str, field: &str) -> JsValue {
    thread_local! {
        static CACHE: std::cell::RefCell<Option<(JsValue, JsValue, JsValue)>> = const { std::cell::RefCell::new(None) };
    }
    let bp = js::get(&mjs::store_ref(store), field);
    let positions = js::get(&js::get(&bp, "graphState"), "nodes");
    CACHE.with(|cache| {
        let mut cache = cache.borrow_mut();
        if let Some((previous, saved, graph)) = &*cache {
            if previous == &bp && saved == &positions { return graph.clone(); }
        }
        let graph = layout(&bp);
        *cache = Some((bp, positions, graph.clone()));
        graph
    })
}

pub fn stage_icon(st: &str, path: &str) -> Node {
    let visual = format!("{st}.stageAppearance({path})");
    m("span")
        .class("bp-stage-icon")
        .attr("aria-hidden", "true")
        .bind("style", &format!("'color:' + {visual}.color"))
        .child(Node::icon_dyn(&format!("{visual}.icon")))
}

pub fn parts(st: &str, field: &str) -> Vec<Node> {
    let graph = format!("{st}.{field}Graph()");
    let node = m("div")
        .for_each(&format!("item in {graph}.nodes"))
        .key("item.node.path")
        .bind("style", "'left:' + item.x + 'px; top:' + item.y + 'px'")
        .attr("data-bp-node", "")
        .bind("data-path", "item.node.path")
        .class("bp-node")
        .attr("role", "button")
        .attr("tabindex", "0")
        .bind(
            "class",
            &format!(
                "('bp-node' + (item.node.path === {graph}.start ? ' is-start' : '') \
                 + (item.node.scope ? ' is-scope' : '') \
                 + (item.node.reserved ? ' is-reserved' : '') \
                 + ({st}.selectedStage === item.node.path ? ' is-on' : '') \
                 + (item.node.state ? ' st-' + item.node.state : '') \
                 + (({st}.bpHoverStage && {st}.bpHoverStage !== item.node.path) || ({st}.bpHoverWorker && {st}.bpHoverWorker !== item.node.worker) ? ' is-dim' : ''))"
            ),
        )
        .bind("aria-pressed", &format!("({st}.selectedStage === item.node.path ? 'true' : 'false')"))
        .bind("aria-label", "item.node.title + ': ' + item.node.worker")
        .bind("title", "item.node.path")
        .on("pointerenter", &format!("if ($event.pointerType === 'mouse' && !$event.buttons) {st}.bpHovered = item.node.path"))
        .on("pointerleave", &format!("if ({st}.bpHovered) {st}.bpHovered = ''"))
        .on("click", &format!("{st}.selectStage(item.node.path)"))
        .kids(vec![
            m("div").class("bp-node-id").kids(vec![
                stage_icon(st, "item.node.path"),
                m("span").text("item.node.title"),
                m("i")
                    .class("bp-state-icon")
                    .iff("item.node.state")
                    .bind("class", "'bp-state-icon bp-si-' + item.node.state + (item.node.state === 'running' ? ' is-spin' : '') + ((item.node.state === 'pending' || item.node.state === 'idle' || item.node.state === 'skipped') ? ' ph ph-circle' : '') + ((item.node.state === 'fail' || item.node.state === 'failure' || item.node.state === 'aborted') ? ' ph ph-x' : '')")
                    .bind("title", "item.node.state"),
                m("i")
                    .class("ph ph-seal-question bp-node-question")
                    .attr("title", "Waiting on a question")
                    .iff("item.node.question"),
            ]),
            m("div")
                .class("bp-node-worker")
                .show("item.node.worker")
                .child(crate::components::name_tag::inline(st, "item.node.worker")),
            m("div").class("bp-gate").show("item.node.gates.length > 0"),
            m("button")
                .class("bp-retry")
                .attr("type", "button")
                .attr("title", "Retry this stage with the same brief")
                .show("item.node.retryable")
                .on("click", &format!("$event.stopPropagation(); {st}.retryStage(item.node.path)"))
                .kids(vec![Node::icon("arrows-clockwise"), m("span").child(lit("Retry"))]),
        ]);
    let scopes = m("div")
        .class("bp-scope")
        .for_each(&format!("scope in {graph}.scopes"))
        .key("scope.path")
        .bind("data-scope", "scope.path")
        .attr("aria-hidden", "true")
        .bind("style", "'left:' + scope.x + 'px; top:' + scope.y + 'px; width:' + scope.width + 'px; height:' + scope.height + 'px'");
    let edges = m("svg")
        .class("bp-edges")
        .bind("width", &format!("'' + {graph}.width"))
        .bind("height", &format!("'' + {graph}.height"))
        .kids(vec![
            m("defs").kids(vec![
                m("marker")
                    .attr("id", "bp-dot")
                    .attr("viewBox", "0 0 8 8")
                    .attr("refX", "4")
                    .attr("refY", "4")
                    .attr("markerWidth", "6")
                    .attr("markerHeight", "6")
                    .attr("markerUnits", "userSpaceOnUse")
                    .kids(vec![m("circle")
                        .attr("cx", "4")
                        .attr("cy", "4")
                        .attr("r", "4")
                        .attr("fill", "context-stroke")]),
                m("marker")
                    .attr("id", "bp-arrow")
                    .attr("viewBox", "0 0 8 8")
                    .attr("refX", "8")
                    .attr("refY", "4")
                    .attr("markerWidth", "7")
                    .attr("markerHeight", "7")
                    .attr("orient", "auto-start-reverse")
                    .kids(vec![m("path")
                        .attr("d", "M 0 0 L 8 4 L 0 8 z")
                        .attr("fill", "context-stroke")
                        .attr("stroke", "none")]),
            ]),
            m("g")
                .for_each(&format!("e in {graph}.edges"))
                .key("e.key")
                .on("pointerenter", &format!("if ($event.pointerType === 'mouse' && !$event.buttons) {st}.bpGraphEdge = e.key"))
                .on("pointerleave", &format!("if ({st}.bpGraphEdge) {st}.bpGraphEdge = ''"))
                .kids(vec![m("path")
                    .class("bp-edge")
                    .bind("class", &format!("'bp-edge' + (({st}.bpHoverEdge && {st}.bpHoverEdge !== e.key) || {st}.bpHoverStage || {st}.bpHoverWorker || ({st}.bpHovered && {st}.bpHovered !== e.from) ? ' is-dim' : '')"))
                    .bind("data-from", "e.from")
                    .bind("data-to", "e.to")
                    .bind("d", "e.d")
                    .attr("marker-start", "url(#bp-dot)")
                    .attr("marker-end", "url(#bp-arrow)"),
                    m("path")
                        .class("bp-edge-hit")
                        .bind("data-edge", "e.key")
                        .bind("d", "e.d")]),
        ]);
    let canvas = m("div")
        .class("bp-graph")
        .bind("style", &format!("'width:' + {graph}.width + 'px; height:' + {graph}.height + 'px'"))
        .kids(vec![scopes, edges, node]);
    let controls = m("div").class("bp-controls").kids(vec![
        m("button")
            .class("bp-ctl")
            .attr("type", "button")
            .attr("title", "Zoom out")
            .attr("aria-label", "Zoom out")
            .attr("data-bp-control", "out")
            .child(lit("−")),
        m("button")
            .class("bp-ctl")
            .attr("type", "button")
            .attr("title", "Zoom in")
            .attr("aria-label", "Zoom in")
            .attr("data-bp-control", "in")
            .child(lit("+")),
        m("button")
            .class("bp-ctl is-wide")
            .attr("type", "button")
            .attr("title", "Fit graph")
            .attr("data-bp-control", "fit")
            .child(lit("Fit")),
    ]);
    let hint = m("div").class("bp-hint").kids(vec![
        m("span").class("bp-mouse-hint").child(lit(
            "Scroll to zoom · drag stages to move · drag canvas or arrow keys to pan · double-click to zoom in · Tab to focus stages",
        )),
        m("span").class("bp-touch-hint").child(lit(
            "Drag to pan · pinch to zoom · tap a stage to inspect",
        )),
    ]);
    vec![m("div")
        .class("bp-graph-wrap")
        .attr("tabindex", "0")
        .effect(&format!("{st}.mountGraph($el, '{field}', {st}.{field})"))
        .kids(vec![
            m("div").class("bp-grid").attr("aria-hidden", "true"),
            m("div").class("bp-world").child(canvas),
            hint,
            controls,
        ])]
}

pub fn demo() -> Node {
    m("div")
        .class("bp-graph-wrap-demo")
        .kids(parts(crate::components::samples::EXPR, "blueprintSample"))
}

pub fn register() {
    css::inject("blueprint-graph", CSS);
}
