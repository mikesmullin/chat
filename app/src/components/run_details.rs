use js_sys::Array;
use wasm_bindgen::{JsCast, JsValue};

use rustex1_kit::h::{lit, m, Node};
use rustex1_kit::{js, mjs};

use crate::components::{pr_state_pill, reltime, session_state};
use crate::components::run_timeline::duration;
use crate::css;

pub const CSS: &str = r#"
:is(#sb, #home) .rd {
  position: relative;
  flex: 0 0 var(--rd-w, 320px); width: var(--rd-w, 320px); min-width: 0; min-height: 0; overflow-y: auto;
  display: flex; flex-direction: column; gap: 10px; padding: 12px;
  border-left: 1px solid var(--border); background: var(--panel);
}
:is(#sb, #home) .rd-gutter {
  position: absolute; top: 0; bottom: 0; left: -4px; width: 7px;
  cursor: col-resize; touch-action: none; user-select: none; z-index: 40;
  background: transparent;
}
:is(#sb, #home) .rd-gutter:hover, :is(#sb, #home) .rd-gutter:active { background: var(--accent); opacity: .4; }
:is(#sb, #home) .rd-tabs { display: flex; gap: 4px; }
:is(#sb, #home) .rd-tab {
  padding: 4px 10px; border: 1px solid transparent; border-radius: 8px;
  background: transparent; color: var(--gray); font: inherit; font-size: 12px; cursor: pointer;
}
:is(#sb, #home) .rd-tab:hover { color: var(--fg); }
:is(#sb, #home) .rd-tab.is-on { color: var(--fg); background: var(--panel-2); border-color: var(--border); }
:is(#sb, #home) .rd-parent {
  display: flex; align-items: center; gap: 6px; padding: 6px 8px; border-radius: 8px;
  border: 1px solid color-mix(in srgb, var(--accent) 45%, var(--border));
  background: var(--panel-2); color: var(--fg); font: inherit; font-size: 12px;
  text-align: left; cursor: pointer;
}
:is(#sb, #home) .rd-parent:hover { border-color: var(--accent); }
:is(#sb, #home) .rd-head {
  font-size: 10.5px; font-weight: 700; color: var(--gray-dim);
  text-transform: uppercase; letter-spacing: .04em;
}
:is(#sb, #home) .rd-section { display: flex; flex-direction: column; gap: 4px; }
:is(#sb, #home) .rd-empty { margin: 0; font-size: 11.5px; color: var(--gray-dim); }
:is(#sb, #home) .rd-pr {
  display: flex; align-items: center; gap: 6px; width: 100%;
  padding: 4px 8px; border: 1px solid var(--border); border-radius: 8px;
  background: var(--panel-2); color: var(--fg); font: inherit; font-size: 12px;
  text-align: left; cursor: pointer;
}
:is(#sb, #home) .rd-pr:hover { border-color: var(--accent); background: color-mix(in srgb, var(--accent) 10%, var(--panel-2)); }
:is(#sb, #home) .rd-pr-title { flex: 1 1 auto; min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
:is(#sb, #home) .rd-pr > .ph { flex: none; font-size: 14px; line-height: 1; color: var(--muted); }
:is(#sb, #home) .rd-pr .pr-pill > .ph { display: none; }
:is(#sb, #home) .rd-link {
  display: flex; align-items: center; gap: 6px; padding: 2px 5px; border: 0; border-radius: 999px; background: transparent;
  color: var(--accent); font-family: var(--mono, ui-monospace, monospace); font-size: 11.5px;
  text-align: left; cursor: pointer; transition: background .12s ease, color .12s ease;
}
:is(#sb, #home) .rd-link:hover {
  text-decoration: none;
  background: color-mix(in srgb, var(--fg) 12%, transparent);
  color: var(--fg);
}
:is(#sb, #home) .rd-meta { display: flex; flex-direction: column; gap: 12px; }
:is(#sb, #home) .rd-row {
  display: grid; grid-template-columns: 116px minmax(0, 1fr); column-gap: 14px;
  align-items: start; font-size: 13px; line-height: 1.45;
}
:is(#sb, #home) .rd-key { color: var(--gray); font-size: 13px; }
:is(#sb, #home) .rd-val {
  display: flex; align-items: center; flex-wrap: nowrap; gap: 6px;
  min-width: 0; color: var(--fg); font-size: 13px; overflow: hidden;
}
:is(#sb, #home) .rd-val > span { min-width: 0; }
:is(#sb, #home) .rd-value {
  flex: 1 1 auto; min-width: 0; overflow: hidden;
  text-overflow: ellipsis; white-space: nowrap;
}
:is(#sb, #home) .rd-model { display: flex; flex-direction: column; gap: 2px; }
:is(#sb, #home) .rd-model-usage { color: var(--gray); }
:is(#sb, #home) .rd-chips { display: flex; flex-wrap: wrap; gap: 4px; }
:is(#sb, #home) .rd-score {
  display: flex; flex-direction: column; gap: 4px;
  padding: 8px 10px; border: 1px solid var(--border); border-left: 2px solid var(--border); border-radius: 8px;
  background: var(--panel-2);
}
:is(#sb, #home) .rd-score.is-ok { border-left-color: color-mix(in srgb, var(--ok) 65%, transparent); }
:is(#sb, #home) .rd-score.is-fail { border-left-color: color-mix(in srgb, var(--err) 65%, transparent); }
:is(#sb, #home) .rd-score-head { display: flex; align-items: center; gap: 5px; flex-wrap: wrap; min-width: 0; }
:is(#sb, #home) .rd-score-badge {
  flex: 0 0 auto; padding: 1px 6px; border: 1px solid; border-radius: 5px;
  font-size: 9.5px; font-weight: 700; letter-spacing: .04em;
}
:is(#sb, #home) .rd-score-badge.is-ok { color: var(--ok); border-color: color-mix(in srgb, var(--ok) 50%, transparent); }
:is(#sb, #home) .rd-score-badge.is-fail { color: var(--err); border-color: color-mix(in srgb, var(--err) 50%, transparent); background: color-mix(in srgb, var(--err) 12%, transparent); }
:is(#sb, #home) .rd-score-class { display: inline-flex; align-items: center; gap: 3px; font-size: 11px; font-weight: 600; color: var(--fg); }
:is(#sb, #home) .rd-score-class.is-ok { color: var(--ok); }
:is(#sb, #home) .rd-score-class.is-fail { color: var(--err); }
:is(#sb, #home) .rd-score.is-ok .rd-score-class { color: var(--ok); }
:is(#sb, #home) .rd-score.is-fail .rd-score-class { color: var(--err); }
:is(#sb, #home) .rd-score-class > .ph, :is(#sb, #home) .rd-score-name > .ph { font-size: 11px; line-height: 1; }
:is(#sb, #home) .rd-score-right { margin-left: auto; display: inline-flex; align-items: center; gap: 5px; flex: none; }
:is(#sb, #home) .rd-score-when { font-size: 10.5px; color: var(--gray-dim); white-space: nowrap; }
:is(#sb, #home) .rd-score-reason { margin: 0; font-size: 11.5px; color: var(--fg); line-height: 1.4; }
:is(#sb, #home) .rd-score-foot { display: flex; align-items: flex-end; justify-content: space-between; gap: 8px; min-width: 0; }
:is(#sb, #home) .rd-score-judge { display: flex; flex-direction: column; gap: 1px; min-width: 0; }
:is(#sb, #home) .rd-score-name { display: inline-flex; align-items: center; gap: 3px; font-size: 10.5px; font-weight: 600; color: var(--gray); }
:is(#sb, #home) .rd-score-desc { margin: 0; font-size: 10.5px; color: var(--gray-dim); line-height: 1.35;
  overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
:is(#sb, #home) .rd-score .rd-link { padding: 1px 5px; font-family: inherit; font-size: 10.5px; flex: 0 0 auto; white-space: nowrap; }
:is(#sb, #home) .rd-chip {
  font-family: var(--mono, ui-monospace, monospace); font-size: 10.5px;
  padding: 1px 7px; border-radius: 999px; border: 1px solid var(--border); color: var(--gray);
}
.rd-group { display: flex; flex-direction: column; gap: 6px; }
.rd-ghead { display: flex; align-items: center; gap: 4px; }
.rd-ghead { display: flex; align-items: center; justify-content: space-between; gap: 6px; }
.rd-gtoggle {
  display: flex; align-items: center; gap: 5px; padding: 3px 4px; border: 0;
  background: transparent; color: var(--gray-dim); font: inherit; font-size: 10.5px;
  font-weight: 700; text-transform: uppercase; letter-spacing: .04em; cursor: pointer;
}
.rd-gtoggle:hover { color: var(--fg); }
.rd-gtoggle > .ph { font-size: 12px; }
.rd-gcount {
  font-size: 10px; font-weight: 700; color: var(--gray); padding: 1px 6px;
  border-radius: 999px; border: 1px solid var(--border); text-transform: none;
}
.rd-gbody { display: flex; flex-direction: column; gap: 4px; }
.rd-chips { display: flex; flex-wrap: wrap; gap: 5px; align-items: center; }
.art-chip {
  display: inline-flex; align-items: center; gap: 6px; max-width: 100%;
  padding: 4px 8px; border: 1px solid var(--border); border-radius: 8px;
  background: var(--panel-2); color: var(--fg); font: inherit; font-size: 11.5px;
  text-align: left; cursor: pointer; text-decoration: none;
}
.art-chip:hover { border-color: var(--accent); background: color-mix(in srgb, var(--accent) 10%, var(--panel-2)); }
.art-pr-icon { color: #fff; font-size: 14px; line-height: 1; }
.art-pr-num { color: var(--gray-dim, #6e717a); font-family: var(--mono, ui-monospace, monospace); font-size: 11px; }
.art-pr { width: 100%; }
.art-pr-title { flex: 1 1 auto; min-width: 0; color: #fff; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
.art-chip .pr-pill { padding: 1px 7px; font-size: 9.5px; gap: 3px; }
.art-chip .pr-pill .ph { font-size: 10px; }
.art-file > .ph, .art-session > .ph { font-size: 13px; color: var(--gray); }
.art-name { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; max-width: 180px; }
.art-size { color: var(--gray-dim); font-size: 10px; }
.art-session { gap: 8px; padding: 5px 9px; background: var(--panel); color: var(--gray); width: 100%; }
.art-session > .ph { flex: none; font-size: 13px; line-height: 1; color: var(--gray-dim); }
.art-session-id { flex: none; font-family: var(--mono, ui-monospace, monospace); font-size: 10.5px; color: var(--gray-dim); }
.art-session-title { flex: 1 1 auto; min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; font-size: 13px; color: var(--gray); }
.art-session-state { flex: none; display: inline-flex; align-items: center; gap: 4px; font-size: 10.5px; padding: 1px 6px; border-radius: 6px; border: 1px solid var(--border); color: var(--gray); }
.art-session-stage { flex: none; display: inline-flex; align-items: center; gap: 4px; font-size: 10.5px; color: var(--gray-dim, #6e717a); white-space: nowrap; }
.art-session-stage > .ph { font-size: 12px; line-height: 1; }
.art-session-time { flex: none; font-size: 10.5px; color: var(--gray-dim); }
.art-session-time .ui-reltime { font-family: inherit; font-size: inherit; color: inherit; min-width: 0; }
.rd-viewtog { display: inline-flex; border: 1px solid var(--border); border-radius: 6px; overflow: hidden; }
.rd-vbtn {
  display: inline-flex; align-items: center; justify-content: center; width: 22px; height: 20px;
  padding: 0; border: 0; background: transparent; color: var(--gray); cursor: pointer; font-size: 12px;
}
.rd-vbtn + .rd-vbtn { border-left: 1px solid var(--border); }
.rd-vbtn.is-on { background: var(--panel-2); color: var(--fg); }
.rd-media { display: grid; gap: 4px; }
.rd-media.is-tile { grid-template-columns: repeat(auto-fill, 32px); }
.rd-media.is-thumb { grid-template-columns: repeat(auto-fill, minmax(92px, 1fr)); }
.rd-media-item {
  display: block; overflow: hidden; border-radius: 6px; border: 1px solid var(--border);
  background: var(--panel-2); aspect-ratio: 1 / 1; line-height: 0; padding: 0; cursor: zoom-in;
}
.rd-media-item:hover { border-color: var(--accent); }
.rd-media-item img, .rd-media-item video {
  width: 100%; height: 100%; object-fit: cover; display: block; background: #000;
}
.rd-demo { display: flex; height: 520px; }
"#;

fn row(out: &Array, label: &str, value: &str) {
    row_copy(out, label, value, "");
}

fn row_copy(out: &Array, label: &str, value: &str, copy: &str) {
    if value.trim().is_empty() {
        return;
    }
    let o = js::obj();
    js::set_str(&o, "key", label);
    js::set_str(&o, "label", label);
    js::set_str(&o, "value", value);
    if !copy.trim().is_empty() {
        js::set_str(&o, "copy", copy);
    }
    out.push(&o.into());
}

fn money(v: f64) -> String {
    format!("${v:.2}")
}

fn tokens(v: f64) -> String {
    let n = v.abs().round();
    let text = if n >= 999_950_000.0 {
        format!("{:.1}B", n / 1e9)
    } else if n >= 999_500.0 {
        format!("{:.1}M", n / 1e6)
    } else if n >= 1_000.0 {
        format!("{:.0}K", n / 1e3)
    } else {
        format!("{n:.0}")
    };
    if v < 0.0 {
        format!("-{text}")
    } else {
        text
    }
}

fn entries(v: &JsValue) -> Vec<(String, JsValue)> {
    if !v.is_object() {
        return Vec::new();
    }
    js_sys::Object::entries(&js_sys::Object::from(v.clone()))
        .iter()
        .map(|e| {
            let pair = Array::from(&e);
            (pair.get(0).as_string().unwrap_or_default(), pair.get(1))
        })
        .collect()
}

fn text(v: &JsValue) -> String {
    match v.as_string() {
        Some(s) => s,
        None if js::is_missing(v) => String::new(),
        None => js::describe(v),
    }
}

pub fn view(detail: &JsValue) -> JsValue {
    let out = js::obj();
    let run = js::get(detail, "run");
    let meta = js::get(detail, "metadata");
    js::set_str(&out, "title", &js::get_str(&run, "title"));
    js::set_str(&out, "runSession", &js::get_str(&run, "sessionId"));
    js::set_bool(&out, "worker", js::get_str(detail, "viewing") == "worker");
    js::set_str(&out, "requester", &js::get_str(&meta, "requester"));
    js::set_str(&out, "requestNote", &js::get_str(&meta, "requestNote"));
    let by = js::get_str(&meta, "createdBy");
    if let Some(name) = by.strip_prefix("automation:") {
        js::set_str(&out, "automation", name);
        js::set_str(&out, "requestFrom", &js::get_str(&meta, "source"));
        js::set_str(&out, "createdBy", &by);
    }

    let rows = Array::new();
    let run_id = text(&js::get(&run, "id"));
    let run_line = format!("{} · #{} · {}", run_id, text(&js::get(&run, "number")), js::get_str(&run, "state"));
    row_copy(&rows, "run", &run_line, &run_id);
    row(&rows, "error", &js::get_str(&run, "error"));
    let team = js::get_str(&meta, "team");
    let factory = js::get_str(&meta, "factory");
    let factory_line = format!("{team} / {factory}");
    row_copy(&rows, "factory", &factory_line, &factory_line);
    let sha = js::get_str(&meta, "definitionSha");
    row_copy(&rows, "definition", &sha.chars().take(7).collect::<String>(), &sha);
    let by = js::get_str(&meta, "createdBy");
    row(
        &rows,
        "source",
        &format!("{}{}", js::get_str(&meta, "source"), if by.is_empty() { String::new() } else { format!(" by {by}") }),
    );
    let coordinator = js::get_str(&meta, "coordinator");
    row_copy(&rows, "coordinator", &coordinator, &coordinator);
    let runner = js::get(&meta, "runner");
    let shape = entries(&js::get(&runner, "shape"))
        .into_iter()
        .map(|(k, v)| format!("{k} {}", text(&v)))
        .collect::<Vec<_>>()
        .join(", ");
    let runner_name = js::get_str(&runner, "name");
    let runner_text = [runner_name.clone(), js::get_str(&runner, "image"), shape]
        .into_iter()
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>()
        .join(" · ");
    row_copy(&rows, "runner", &runner_text, &runner_name);
    row(&rows, "harness", &js::get_str(&meta, "harness"));
    row(&rows, "total cost", &money(js::get_num(&meta, "cost")));
    row(&rows, "input tokens", &tokens(js::get_num(&meta, "inputTokens")));
    row(&rows, "cached tokens", &tokens(js::get_num(&meta, "cachedTokens")));
    row(&rows, "output tokens", &tokens(js::get_num(&meta, "outputTokens")));
    row(&rows, "run time", &duration(js::get_num(&meta, "runtimeMs")));
    let created = js::get_str(&meta, "createdAt");
    if !created.is_empty() {
        let date = js_sys::Date::new(&JsValue::from_str(&created));
        row(&rows, "created", &date.to_locale_string("default", &JsValue::UNDEFINED).as_string().unwrap_or(created));
    }
    js::set(&out, "rows", &rows.into());

    let params = Array::new();
    for (k, v) in entries(&js::get(&meta, "params")) {
        params.push(&JsValue::from_str(&format!("{k}={}", text(&v))));
    }
    js::set(&out, "params", &params.into());

    let models = Array::new();
    for mdl in js::get(&meta, "models").dyn_into::<Array>().unwrap_or_default().iter() {
        let o = js::obj();
        let name = js::get_str(&mdl, "model");
        js::set_str(&o, "key", &name);
        js::set_str(&o, "label", &name);
        js::set_str(&o, "copy", &name);
        js::set_str(
            &o,
            "value",
            &format!(
                "{} in · {} out · {}",
                js::get_num(&mdl, "inputTokens") as i64,
                js::get_num(&mdl, "outputTokens") as i64,
                money(js::get_num(&mdl, "cost"))
            ),
        );
        models.push(&o.into());
    }
    js::set(&out, "models", &models.into());

    let artifacts = js::get(detail, "artifacts");
    let prs = Array::new();
    for pr in js::get(&artifacts, "prs").dyn_into::<Array>().unwrap_or_default().iter() {
        let o = js::obj();
        let repo = js::get_str(&pr, "repo");
        let number = text(&js::get(&pr, "number"));
        let num = format!("{repo}#{number}");
        js::set_str(&o, "key", &num);
        js::set_str(&o, "num", &num);
        js::set_str(&o, "repo", &repo);
        js::set_str(&o, "number", &number);
        js::set_str(&o, "title", &js::get_str(&pr, "title"));
        js::set_str(&o, "state", &js::get_str(&pr, "state"));
        js::set_str(&o, "branch", &js::get_str(&pr, "branch"));
        prs.push(&o.into());
    }
    js::set(&out, "prs", &prs.clone().into());
    let sessions = Array::new();
    for s in js::get(&artifacts, "sessions").dyn_into::<Array>().unwrap_or_default().iter() {
        let o = js::obj();
        if let Some(id) = s.as_string() {
            let short_id: String = id.chars().take(8).collect();
            js::set_str(&o, "key", &id);
            js::set_str(&o, "id", &id);
            js::set_str(&o, "shortId", &short_id);
            js::set_str(&o, "title", &id);
            js::set_str(&o, "status", "ready");
            js::set_str(&o, "tone", "done");
            js::set_str(&o, "worker", "");
            js::set_str(&o, "stage", "");
            js::set_str(&o, "stageIcon", "");
            js::set_str(&o, "stageColor", "");
            js::set_str(&o, "prompt", "");
            js::set_str(&o, "at", "");
        } else {
            for key in ["key", "id", "shortId", "title", "status", "tone", "worker", "stage", "stageIcon", "stageColor", "prompt", "at"] {
                js::set_str(&o, key, &js::get_str(&s, key));
            }
            if js::get_str(&o, "key").is_empty() {
                js::set_str(&o, "key", &js::get_str(&o, "id"));
            }
        }
        sessions.push(&o.into());
    }
    js::set(&out, "sessions", &sessions.clone().into());
    let mut images = Array::new();
    let mut videos = Array::new();
    let mut files = Array::new();
    for f in js::get(&artifacts, "files").dyn_into::<Array>().unwrap_or_default().iter() {
        let size = js::get_num(&f, "size") as i64;
        let size_text = if size >= 1_048_576 {
            format!("{:.1} MB", size as f64 / 1_048_576.0)
        } else if size >= 1024 {
            format!("{:.0} KB", size as f64 / 1024.0)
        } else {
            format!("{size} B")
        };
        let o = js::obj();
        for key in ["key", "name", "kind", "mime", "url", "modifiedAt"] {
            js::set_str(&o, key, &js::get_str(&f, key));
        }
        js::set_str(&o, "sizeText", &size_text);
        let kind = js::get_str(&f, "kind");
        let target = match kind.as_str() {
            "image" => &mut images,
            "video" => &mut videos,
            _ => &mut files,
        };
        target.push(&o.into());
    }
    let has_artifacts = prs.length() > 0 || sessions.length() > 0 || images.length() > 0 || videos.length() > 0 || files.length() > 0;
    let visuals = Array::new();
    for (i, item) in images.iter().enumerate() {
        js::set_num(&item, "visualIndex", i as f64);
        visuals.push(&item);
    }
    let base = images.length() as f64;
    for (i, item) in videos.iter().enumerate() {
        js::set_num(&item, "visualIndex", base + i as f64);
        visuals.push(&item);
    }
    js::set(&out, "visuals", &visuals.into());
    js::set(&out, "images", &images.into());
    js::set(&out, "videos", &videos.into());
    js::set(&out, "files", &files.into());
    js::set_bool(&out, "hasArtifacts", has_artifacts);
    js::set(&out, "judgements", &js::get(detail, "judgements"));
    out.into()
}

fn tab(st: &str, id: &str, label: &str) -> Node {
    m("button")
        .attr("type", "button")
        .bind("class", &format!("({st}.runTab === '{id}' ? 'rd-tab is-on' : 'rd-tab')"))
        .on("click", &format!("{st}.setRunTab('{id}')"))
        .child(lit(label))
}

fn group_head(st: &str, key: &str, label: &str, count_expr: &str, extra: Vec<Node>) -> Node {
    m("div").class("rd-ghead").kids(vec![
        m("button")
            .class("rd-gtoggle")
            .attr("type", "button")
            .on("click", &format!("{st}.toggleRunGroup('{key}')"))
            .kids(vec![
                m("i").bind(
                    "class",
                    &format!("'ph ' + ({st}.runCollapsed && {st}.runCollapsed['{key}'] ? 'ph-caret-down' : 'ph-caret-up')"),
                ),
                m("span").child(lit(label)),
                m("span").class("rd-gcount").text(count_expr),
            ]),
        m("div").class("rd-ghead-extra").kids(extra),
    ])
}

fn media_toggle(st: &str) -> Node {
    let btn = |mode: &str, icon: &str, title: &str| {
        m("button")
            .bind("class", &format!("'rd-vbtn' + ({st}.mediaView === '{mode}' ? ' is-on' : '')"))
            .attr("type", "button")
            .attr("title", title)
            .attr("aria-label", title)
            .on("click", &format!("{st}.setMediaView('{mode}')"))
            .child(Node::icon(icon))
    };
    m("div").class("rd-viewtog").kids(vec![
        btn("tile", "squares-four", "Tiled view"),
        btn("thumb", "image-square", "Thumbnail view"),
    ])
}

fn media_group(st: &str, v: &str, key: &str, label: &str, list: &str, video: bool) -> Node {
    let count = format!("({v}.{list} || []).length");
    let item = m("button")
        .class("rd-media-item")
        .attr("type", "button")
        .bind("title", "f.name")
        .on("click", &format!("$store.lightbox.open(f.url, f.kind, {v}.visuals, f.visualIndex)"))
        .for_each(&format!("f in ({v}.{list} || [])"))
        .key("f.key");
    let inner = if video {
        m("video").bind("src", "f.url").attr("muted", "muted").attr("preload", "metadata").attr("playsinline", "playsinline")
    } else {
        m("img").bind("src", "f.url").bind("alt", "f.name").attr("loading", "lazy")
    };
    m("div")
        .class("rd-group")
        .show(&format!("{count} > 0"))
        .kids(vec![
            group_head(st, key, label, &count, vec![media_toggle(st)]),
            m("div")
                .class("rd-gbody")
                .show(&format!("!({st}.runCollapsed && {st}.runCollapsed['{key}'])"))
                .kids(vec![m("div")
                    .bind("class", &format!("'rd-media is-' + ({st}.mediaView || 'tile')"))
                    .kids(vec![item.child(inner)])]),
        ])
}

fn artifacts(st: &str) -> Node {
    let v = format!("{st}.runInfo");
    let pr_count = format!("({v}.prs || []).length");
    let ses_count = format!("({v}.sessions || []).length");
    let any = format!("(({v}.prs || []).length + ({v}.images || []).length + ({v}.videos || []).length + ({v}.files || []).length + ({v}.sessions || []).length)");
    m("div").class("rd-section").show(&format!("{st}.runTab === 'artifacts' || !{st}.runDetail.run")).kids(vec![
        m("div")
            .class("rd-group")
            .show(&format!("{pr_count} > 0"))
            .kids(vec![
                group_head(st, "prs", "Pull requests", &pr_count, vec![]),
                m("div")
                    .class("rd-gbody")
                    .show(&format!("!({st}.runCollapsed && {st}.runCollapsed['prs'])"))
                    .kids(vec![m("div")
                        .class("rd-chips")
                        .kids(vec![m("button")
                            .class("art-chip art-pr")
                            .attr("type", "button")
                            .for_each(&format!("p in ({v}.prs || [])"))
                            .key("p.key")
                            .bind("title", "p.title")
                            .on("click", "$store.vcs.openPr(p.repo, p.number)")
                            .kids(vec![
                                m("i").class("ph ph-github-logo art-pr-icon"),
                                m("span").class("art-pr-num").text("'#' + p.number"),
                                m("span").class("art-pr-title").text("p.title"),
                                Node::host(pr_state_pill::NAME, &[]).bind("state", "p.state"),
                            ])])]),
            ]),
        media_group(st, &v, "images", "Images", "images", false),
        media_group(st, &v, "videos", "Videos", "videos", true),
        m("div")
            .class("rd-group")
            .show(&format!("({v}.files || []).length > 0"))
            .kids(vec![
                group_head(st, "files", "Files", &format!("({v}.files || []).length"), vec![]),
                m("div")
                    .class("rd-gbody")
                    .show(&format!("!({st}.runCollapsed && {st}.runCollapsed['files'])"))
                    .kids(vec![m("div")
                        .class("rd-chips")
                        .kids(vec![m("a")
                            .class("art-chip art-file")
                            .attr("target", "_blank")
                            .attr("rel", "noopener")
                            .bind("href", "f.url")
                            .for_each(&format!("f in ({v}.files || [])"))
                            .key("f.key")
                            .kids(vec![
                                Node::icon("file"),
                                m("span").class("art-name").text("f.name"),
                                m("span").class("art-size").text("f.sizeText"),
                            ])])]),
            ]),
        m("div")
            .class("rd-group")
            .show(&format!("{ses_count} > 0"))
            .kids(vec![
                group_head(st, "sessions", "Worker sessions", &ses_count, vec![]),
                m("div")
                    .class("rd-gbody")
                    .show(&format!("!({st}.runCollapsed && {st}.runCollapsed['sessions'])"))
                    .kids(vec![m("div")
                        .class("rd-chips")
                        .kids(vec![m("button")
                            .class("art-chip art-session")
                            .attr("type", "button")
                            .for_each(&format!("s in ({v}.sessions || [])"))
                            .key("s.key")
                            .bind("title", "(s.prompt || s.title || s.id)")
                            .on("click", &format!("{st}.openSession(s.id)"))
                            .kids(vec![
                                m("i").class("ph ph-chat-circle"),
                                m("span")
                                    .class("art-session-title")
                                    .bind("title", "(s.prompt || s.title || s.id)")
                                    .text("(s.title || s.worker || s.id)"),
                                m("span").class("art-session-state").kids(vec![
                                    Node::host(session_state::NAME, &[])
                                        .bind("tone", "s.tone")
                                        .bind("title", "(s.prompt || s.status)"),
                                    m("span").text("s.status"),
                                ]),
                                m("span").class("art-session-stage").show("s.stage").kids(vec![
                                    m("i").bind("class", "'ph ph-' + (s.stageIcon || 'cube')").bind("style", "('color:' + (s.stageColor || 'inherit'))"),
                                    m("span").text("s.stage"),
                                ]),
                                m("span").class("art-session-time").child(
                                    Node::host(reltime::NAME, &[]).bind("at", "s.at"),
                                ),
                            ])])]),
            ]),
        m("p")
            .class("rd-empty")
            .show(&format!("{any} === 0"))
            .child(lit("No artifacts from this run yet.")),
    ])
}

fn copy_button(expr: &str) -> Node {
    crate::components::copy_button::mount(expr)
}

fn metadata(st: &str) -> Node {
    let v = format!("{st}.runInfo");
    m("div").class("rd-section").show(&format!("{st}.runTab === 'metadata'")).kids(vec![
        m("div").class("rd-meta").kids(vec![
            m("div")
                .class("rd-row")
                .for_each(&format!("r in {v}.rows"))
                .key("r.key")
                .kids(vec![
                    m("span").class("rd-key").text("r.label"),
                    m("span").class("rd-val").kids(vec![
                        m("span").class("rd-value").bind("title", "r.value").text("r.value"),
                        copy_button("r.copy"),
                    ]),
                ]),
            m("div")
                .class("rd-row")
                .show(&format!("{v}.params && {v}.params.length"))
                .kids(vec![
                    m("span").class("rd-key").child(lit("params")),
                    m("span").class("rd-val rd-chips").kids(vec![m("span")
                        .class("rd-chip")
                        .for_each(&format!("p in {v}.params"))
                        .key("p")
                        .text("p")]),
                ]),
            m("div")
                .class("rd-model")
                .for_each(&format!("x in {v}.models"))
                .key("x.key")
                .kids(vec![
                    m("div").class("rd-row").kids(vec![
                        m("span").class("rd-key").child(lit("model")),
                        m("span").class("rd-val").kids(vec![
                            m("span").class("rd-value").bind("title", "x.label").text("x.label"),
                            copy_button("x.copy"),
                        ]),
                    ]),
                    m("div")
                        .class("rd-row")
                        .show("x.value")
                        .kids(vec![
                            m("span").class("rd-key"),
                            m("span").class("rd-val").kids(vec![
                                m("span").class("rd-value rd-model-usage").bind("title", "x.value").text("x.value"),
                            ]),
                        ]),
                ]),
        ]),
    ])
}

fn judgements(st: &str) -> Node {
    let v = format!("{st}.runInfo");
    m("div").class("rd-section").show(&format!("{st}.runTab === 'judgements'")).kids(vec![
        m("div").class("rd-head").child(lit("Judgements")),
        m("article")
            .class("rd-score")
            .bind("class", &format!("('rd-score ' + (s.passed ? 'is-ok' : 'is-fail'))"))
            .for_each(&format!("s in ({v}.judgements || [])"))
            .key("s.key")
            .kids(vec![
                m("div").class("rd-score-head").kids(vec![
                    m("span")
                        .bind("class", "(s.passed ? 'rd-score-badge is-ok' : 'rd-score-badge is-fail')")
                        .bind("title", "s.result")
                        .text("(Number(s.score).toFixed(1) + ' ' + (s.passed ? 'PASS' : 'FAIL'))"),
                    m("span")
                        .class("rd-score-name")
                        .bind("title", "(s.judgeDescription || ('Judge definition: ' + (s.judgeSlug || s.judgeName)))")
                        .kids(vec![m("i").class("ph ph-gavel"), m("span").text("s.judgeName")]),
                    m("span")
                        .bind("class", "(s.passed ? 'rd-score-class is-ok' : 'rd-score-class is-fail')")
                        .show("s.classificationTitle && s.classificationTitle.toLowerCase() !== (s.passed ? 'pass' : 'fail')")
                        .bind("title", "('Judgement classification label chosen by the judge: ' + s.classification)")
                        .kids(vec![m("i").class("ph ph-tag"), m("span").text("s.classificationTitle")]),
                    m("span").class("rd-score-right").kids(vec![
                        m("button")
                            .class("rd-link")
                            .attr("type", "button")
                            .show("s.judgingSession")
                            .on("click", &format!("{st}.openSession(s.judgingSession)"))
                            .kids(vec![Node::icon("chat-circle"), m("span").child(lit("Chat"))]),
                        m("span")
                            .class("rd-score-when")
                            .show("s.createdAt")
                            .bind("title", "('Judged at ' + s.createdAt)")
                            .text(&format!("{st}.relAgo(s.createdAt)")),
                    ]),
                ]),
                m("p")
                    .class("rd-score-reason")
                    .show("s.labelDescription")
                    .text("s.labelDescription"),
            ]),
        m("p")
            .class("rd-empty")
            .show(&format!("!{v}.judgements || {v}.judgements.length === 0"))
            .child(lit("No judgements for this run yet.")),
    ])
}

pub fn panel(st: &str) -> Node {
    let v = format!("{st}.runInfo");
    m("aside")
        .class("rd")
        .attr("aria-label", "Run details")
        .bind("style", &format!("('--rd-w:' + ({st}.rdWidth ? {st}.rdWidth + 'px' : 'initial'))"))
        .show(&format!("{st}.runTab && ({st}.runDetail.run || {v}.hasArtifacts)"))
        .kids(vec![
            m("div")
                .class("rd-gutter")
                .attr("title", "drag to resize")
                .on("pointerdown", &format!("{st}.rdGutterDown($event)"))
                .on("pointermove", &format!("{st}.rdGutterMove($event)"))
                .on("pointerup", &format!("{st}.rdGutterUp($event)"))
                .on("pointercancel", &format!("{st}.rdGutterUp($event)")),
            m("button")
                .class("rd-parent")
                .attr("type", "button")
                .show(&format!("{v}.worker"))
                .on("click", &format!("{st}.openSession({v}.runSession)"))
                .kids(vec![Node::icon("arrow-bend-up-left"), m("span").text(&format!("'Part of run ' + {v}.title"))]),
            m("div").class("rd-tabs").kids(vec![
                tab(st, "artifacts", "Artifacts"),
                tab(st, "metadata", "Metadata").show(&format!("{st}.runDetail.run")),
                tab(st, "judgements", "Judgements").show(&format!("{st}.runDetail.run")),
            ]),
            artifacts(st),
            metadata(st),
            judgements(st),
        ])
}

pub fn demo() -> Node {
    m("div").class("rd-demo").child(panel(crate::components::samples::EXPR))
}

pub fn register() {
    css::inject("run-details", CSS);
}

const RD_WIDTH_KEY: &str = "chat.session.runSidebarWidth";

thread_local! {
    static RD_DRAG: std::cell::RefCell<(bool, f64, f64)> = const { std::cell::RefCell::new((false, 0.0, 0.0)) };
}

pub fn saved_width() -> f64 {
    let storage = js::get(&js::global(), "localStorage");
    let v = js::call(&storage, "getItem", &[JsValue::from_str(RD_WIDTH_KEY)]);
    if js::is_missing(&v) || v.is_null() {
        return 0.0;
    }
    v.as_string()
        .and_then(|s| s.trim().parse::<f64>().ok())
        .filter(|n| *n > 0.0)
        .unwrap_or(0.0)
}

pub fn rd_gutter_down(store: &str, args: &js_sys::Array) -> JsValue {
    let ev = args.get(0);
    js::call(&ev, "preventDefault", &[]);
    let doc = js::get(&js::global(), "document");
    let el = js::call(&doc, "querySelector", &[JsValue::from_str(".rd")]);
    let rect = if js::is_missing(&el) { JsValue::UNDEFINED } else { js::call(&el, "getBoundingClientRect", &[]) };
    let start_w = js::get_num(&rect, "width");
    RD_DRAG.with(|d| *d.borrow_mut() = (true, js::get_num(&ev, "clientX"), start_w));
    let _ = store;
    let target = js::get(&ev, "currentTarget");
    if !js::is_missing(&target) {
        js::call(&target, "setPointerCapture", &[js::get(&ev, "pointerId")]);
    }
    JsValue::UNDEFINED
}

pub fn rd_gutter_move(store: &str, args: &js_sys::Array) -> JsValue {
    let ev = args.get(0);
    let (active, x0, w0) = RD_DRAG.with(|d| *d.borrow());
    if !active {
        return JsValue::UNDEFINED;
    }
    let delta = js::get_num(&ev, "clientX") - x0;
    let w = (w0 - delta).clamp(220.0, 1000.0);
    let s = mjs::store_ref(store);
    js::set_num(&s, "rdWidth", w);
    mjs::redraw();
    JsValue::UNDEFINED
}

pub fn rd_gutter_up(store: &str, _args: &js_sys::Array) -> JsValue {
    let active = RD_DRAG.with(|d| std::mem::replace(&mut d.borrow_mut().0, false));
    if !active {
        return JsValue::UNDEFINED;
    }
    let s = mjs::store_ref(store);
    let v = js::get_num(&s, "rdWidth");
    if v > 0.0 {
        let storage = js::get(&js::global(), "localStorage");
        js::call(&storage, "setItem", &[JsValue::from_str(RD_WIDTH_KEY), JsValue::from_str(&format!("{v:.0}"))]);
    }
    mjs::redraw();
    JsValue::UNDEFINED
}
