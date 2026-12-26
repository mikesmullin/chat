use rustex1_kit::h::{lit, m, Node};

use crate::components::metrics_shared;
use crate::css;

pub const CSS: &str = r#"
:is(#sb, #home) .tp-body { display: flex; flex-direction: column; gap: 12px; min-width: 0; }
:is(#sb, #home) .tp-lens-bar { display: flex; gap: 4px; flex-wrap: wrap; align-items: center; }
:is(#sb, #home) .tp-cols { display: flex; align-items: flex-start; gap: 12px; width: 100%; min-width: 0; }
:is(#sb, #home) .tp-col { flex: 1 1 0%; min-width: 0; display: flex; flex-direction: column; gap: 12px; }
@media (max-width: 980px) {
  :is(#sb, #home) .tp-cols { flex-direction: column; align-items: stretch; }
  :is(#sb, #home) .tp-col { width: 100%; }
}
:is(#sb, #home) .tp-section { display: flex; flex-direction: column; gap: 7px; min-width: 0; }
:is(#sb, #home) .tp-section-head { display: flex; align-items: center; gap: 8px; flex-wrap: wrap; min-width: 0; }
:is(#sb, #home) .tp-section-title { font-size: 10.5px; font-weight: 700; letter-spacing: .05em; text-transform: uppercase; color: var(--gray-dim); }
:is(#sb, #home) .tp-filter-wrap { position: relative; flex: 1 1 180px; min-width: 140px; max-width: 320px; margin-left: auto; display: flex; align-items: center; }
:is(#sb, #home) .tp-filter {
  width: 100%; padding: 4px 26px 4px 8px;
  border: 1px solid var(--border); border-radius: 8px; background: var(--panel-2);
  color: var(--text); font: inherit; font-size: 12px;
}
:is(#sb, #home) .tp-filter:focus { outline: none; border-color: var(--accent); }
:is(#sb, #home) .tp-filter-clear {
  position: absolute; right: 4px; top: 50%; transform: translateY(-50%);
  width: 18px; height: 18px; padding: 0; border: 0; border-radius: 6px;
  display: inline-flex; align-items: center; justify-content: center;
  background: transparent; color: var(--gray-dim); cursor: pointer;
}
:is(#sb, #home) .tp-filter-clear:hover { color: var(--text); background: transparent; }
:is(#sb, #home) .tp-filter-clear .ph { font-size: 12px; line-height: 1; }
:is(#sb, #home) .tp-summary { display: grid; grid-template-columns: repeat(auto-fit, minmax(132px, 1fr)); gap: 8px; }
:is(#sb, #home) .tp-tile { font: inherit; color: inherit; text-align: left; cursor: pointer; gap: 3px; }
:is(#sb, #home) .tp-tile:hover { border-color: var(--accent); }
:is(#sb, #home) .tp-tile.is-on { border-color: var(--accent); box-shadow: 0 0 0 1px color-mix(in srgb, var(--accent) 55%, transparent) inset; }
:is(#sb, #home) .tp-tile .mc-stat-value { font-size: 17px; }
:is(#sb, #home) .tp-tile-line { display: flex; align-items: baseline; gap: 6px; min-width: 0; }
:is(#sb, #home) .tp-tile-line .mc-stat-sub { flex: 1 1 auto; min-width: 0; font-size: 10.5px; }
:is(#sb, #home) .tp-attn-list { display: flex; flex-direction: column; gap: 0; min-width: 0; }
:is(#sb, #home) .tp-attn-row {
  display: flex; align-items: center; gap: 8px; width: 100%; padding: 5px 6px;
  border: 0; border-bottom: 1px solid color-mix(in srgb, var(--border) 55%, transparent);
  background: transparent; color: inherit; font: inherit; text-align: left; cursor: pointer;
  white-space: nowrap; min-width: 0;
}
:is(#sb, #home) .tp-attn-row:last-child { border-bottom: 0; }
:is(#sb, #home) .tp-attn-row:hover { background: color-mix(in srgb, var(--text) 5%, transparent); }
:is(#sb, #home) .tp-attn-row.is-empty { cursor: default; opacity: .62; }
:is(#sb, #home) .tp-attn-label { flex: 0 0 auto; font-size: 9.5px; text-transform: uppercase; letter-spacing: .04em; color: var(--gray-dim); }
:is(#sb, #home) .tp-attn-name { flex: 1 1 auto; min-width: 0; font-size: 12px; font-weight: 650; color: var(--text); overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
:is(#sb, #home) .tp-attn-value { flex: 0 0 auto; font-size: 13px; font-weight: 700; color: var(--c); font-variant-numeric: tabular-nums; }
:is(#sb, #home) .tp-attn-sub { flex: 0 0 auto; font-size: 10.5px; color: var(--gray-dim); white-space: nowrap; }
:is(#sb, #home) .tp-scroll { overflow-x: auto; min-width: 0; }
:is(#sb, #home) .tp-fn-scroll { max-height: 200px; overflow-y: scroll; }
:is(#sb, #home) .tp-table { display: flex; flex-direction: column; gap: 2px; min-width: 680px; }
:is(#sb, #home) .tp-row {
  display: grid; grid-template-columns: minmax(170px, 2fr) 72px 86px 86px 86px 90px 90px;
  gap: 8px; align-items: center; font-size: 12px; color: var(--muted);
  padding: 4px 0; border-bottom: 1px solid color-mix(in srgb, var(--border) 50%, transparent);
}
:is(#sb, #home) .tp-row-click { cursor: pointer; }
:is(#sb, #home) .tp-row-click:hover { background: color-mix(in srgb, var(--text) 5%, transparent); }
:is(#sb, #home) .tp-row:last-child { border-bottom: 0; }
:is(#sb, #home) .tp-head { font-size: 10px; text-transform: uppercase; letter-spacing: .04em; color: var(--gray-dim); }
:is(#sb, #home) .tp-name { display: inline-flex; align-items: center; gap: 6px; min-width: 0; color: var(--text); }
:is(#sb, #home) .tp-name > span { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
:is(#sb, #home) .tp-num { text-align: right; font-variant-numeric: tabular-nums; white-space: nowrap; }
:is(#sb, #home) .tp-fail.has-err { color: var(--err); }
:is(#sb, #home) .tp-slow.has-slow { color: var(--warn); }
:is(#sb, #home) .tp-calls { display: flex; flex-direction: column; gap: 4px; max-height: 460px; overflow-y: auto; padding-right: 2px; }
:is(#sb, #home) .tp-call { border: 1px solid color-mix(in srgb, var(--border) 65%, transparent); border-radius: 8px; background: color-mix(in srgb, var(--bg) 35%, var(--panel)); }
:is(#sb, #home) .tp-call > summary {
  display: flex; align-items: center; gap: 7px; padding: 5px 8px; cursor: pointer; list-style: none;
  font-size: 11.5px; color: var(--text);
}
:is(#sb, #home) .tp-call > summary::-webkit-details-marker { display: none; }
:is(#sb, #home) .tp-call-chev { flex: none; font-size: 11px; color: var(--gray-dim); transition: transform .15s; }
:is(#sb, #home) .tp-call[open] .tp-call-chev { transform: rotate(90deg); }
:is(#sb, #home) .tp-call-status { flex: none; font-size: 14px; line-height: 1; }
:is(#sb, #home) .tp-call-status.ok { color: var(--ok); }
:is(#sb, #home) .tp-call-status.error { color: var(--err); }
:is(#sb, #home) .tp-call-name { flex: 1 1 auto; min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
:is(#sb, #home) .tp-call-dur { flex: none; color: var(--muted); font-variant-numeric: tabular-nums; }
:is(#sb, #home) .tp-call-when { flex: none; color: var(--gray-dim); font-size: 10px; }
:is(#sb, #home) .tp-call-sess { flex: none; color: var(--accent); font-family: var(--mono); font-size: 10px; }
:is(#sb, #home) .tp-call-body { padding: 0 8px 8px; display: flex; flex-direction: column; gap: 6px; }
:is(#sb, #home) .tp-call-meta { font-size: 10.5px; color: var(--gray-dim); }
:is(#sb, #home) .tp-call-lbl { display: block; font-size: 10px; text-transform: uppercase; letter-spacing: .04em; color: var(--gray-dim); margin-bottom: 2px; }
:is(#sb, #home) .tp-pre { margin: 0; padding: 7px; border-radius: 7px; background: var(--bg); border: 1px solid var(--border); color: var(--muted); font: 11px/1.5 var(--mono); white-space: pre-wrap; overflow-wrap: anywhere; max-height: 180px; overflow: auto; }
"#;

pub fn card(st: &str, key: &str, v: &str) -> Node {
    let data = format!("(({st}.perfKind === 'commands' ? {v}.commandPerf : {v}.toolPerf) || {{}})");
    let lens = format!("({st}.perfLens || 'all')");
    let summary = format!("((({data}.summary.lenses && {data}.summary.lenses[{lens}]) || {data}.summary))");
    let fn_query = format!("({st}.perfFnQuery || '')");
    let call_query = format!("({st}.perfCallQuery || '')");
    let kind_btn = |label: &str, kind: &str| {
        m("button")
            .attr("type", "button")
            .bind("class", &format!("'mc-pill' + ({st}.perfKind === '{kind}' ? ' is-on' : '')"))
            .on("click", &format!("{st}.gmPerfKind('{kind}')"))
            .child(lit(label))
    };
    let lens_btn = |label: &str, key: &str, count: &str| {
        m("button")
            .attr("type", "button")
            .bind("class", &format!("'mc-pill' + ({st}.perfLens === '{key}' ? ' is-on' : '')"))
            .on("click", &format!("{st}.gmPerfLens('{key}')"))
            .text(&format!("'{label} ' + {count}"))
    };
    let stat_btn = |label: &str, value: &str, sub: &str, lens_key: &str, filt: bool| {
        let sub_node = if sub.is_empty() {
            m("span").class("mc-stat-sub").show("false").text("''")
        } else {
            m("span").class("mc-stat-sub").text(sub)
        };
        let mut b = m("button")
            .attr("type", "button")
            .class("mc-stat tp-tile")
            .on("click", &format!("{st}.gmPerfLens('{lens_key}')"))
            .kids(vec![
                m("span").class("mc-stat-label").child(lit(label)),
                m("span").class("tp-tile-line").kids(vec![
                    m("span").class("mc-stat-value").text(value),
                    sub_node,
                ]),
            ]);
        if filt {
            b = b.bind(
                "class",
                &format!("'mc-stat tp-tile' + ({st}.perfLens === '{lens_key}' ? ' is-on' : '')"),
            );
        }
        b
    };
    let attn_row = |label: &str, field: &str, slot: &str, show: &str, pickable: bool| {
        let expr = format!("{data}.attention.{field}");
        let name = format!("({expr} && ({expr}).name) || ''");
        let value = format!("({expr} && ({expr}).value) || '—'");
        let sub = format!("({expr} && ({expr}).sub) || ''");
        let detail = format!("({expr} && ({expr}).detail) || ''");
        let mut row = m("button")
            .attr("type", "button")
            .class("tp-attn-row")
            .bind(
                "class",
                &format!("'tp-attn-row mc-c{slot}' + ({expr} ? '' : ' is-empty')"),
            )
            .show(&format!("({show})"))
            .kids(vec![
                m("span").class(&format!("mc-swatch mc-c{slot}")),
                m("span").class("tp-attn-label").child(lit(label)),
                m("span")
                    .class("tp-attn-name")
                    .bind("title", &format!("({detail}).trim() || ({name})"))
                    .text(&format!("{name} || '—'")),
                m("span").class("tp-attn-value").text(&value),
                m("span").class("tp-attn-sub").text(&sub),
            ]);
        if pickable {
            row = row.on("click", &format!("({expr} && ({expr}).name) ? {st}.gmPerfPickAttn({expr}.name) : 0"));
        }
        row
    };
    let fn_rows = format!(
        "(({data}.functions || []).filter(function(r){{ var lens = {lens}; if (lens === 'failures' && !(r.failures > 0)) return false; if (lens === 'slow' && !(r.slowCount > 0)) return false; var q = ({fn_query}).toLowerCase(); return !q || r.label.toLowerCase().indexOf(q) >= 0; }}))"
    );
    let call_rows = format!(
        "(({data}.calls || []).filter(function(c){{ var lens = {lens}; if (lens === 'failures' && c.status !== 'error') return false; if (lens === 'slow' && !((c.durationMs || 0) >= 10000)) return false; var q = ({call_query}).toLowerCase(); return !q || (c.name + ' ' + c.input + ' ' + c.output).toLowerCase().indexOf(q) >= 0; }}))"
    );

    let filter_input = |query: &str, method: &str, placeholder: &str| {
        m("div").class("tp-filter-wrap").kids(vec![
            m("input")
                .class("tp-filter")
                .attr("type", "text")
                .attr("placeholder", placeholder)
                .bind("value", query)
                .on("input", &format!("{st}.{method}($event.target.value)")),
            m("button")
                .class("tp-filter-clear")
                .attr("type", "button")
                .attr("aria-label", "Clear filter")
                .show(&format!("({query})"))
                .on("click", &format!("{st}.{method}('')"))
                .child(Node::icon("x")),
        ])
    };

    m("div")
        .class("mc-card")
        .bind("class", &metrics_shared::collapsed(st, key))
        .kids(vec![
            m("div").class("mc-card-head").kids(vec![
                m("div")
                    .class("mc-card-titles")
                    .on("click", &metrics_shared::toggle(st, key))
                    .kids(vec![
                        m("span").class("mc-card-title").kids(vec![
                            Node::icon("wrench"),
                            m("span").child(lit("Execution Performance")),
                        ]),
                        m("span")
                            .class("mc-card-sub")
                            .child(lit("Calls, elapsed time, failures and slow runs (≥10s)")),
                    ]),
                m("div").class("mc-card-tools").kids(vec![
                    kind_btn("Tool Calls", "tools"),
                    kind_btn("Commands", "commands"),
                ]),
            ]),
            m("div").class("tp-body").kids(vec![
                m("div").class("tp-lens-bar").kids(vec![
                    lens_btn("All", "all", &format!("{data}.summary.totalCallsDisplay")),
                    lens_btn("Failed", "failures", &format!("{data}.summary.failuresDisplay")),
                    lens_btn("Slow", "slow", &format!("{data}.summary.slowDisplay")),
                ]),
                m("div").class("tp-cols").kids(vec![
                    m("div").class("tp-col").kids(vec![
                        m("div").class("tp-section").kids(vec![
                            m("div").class("tp-section-head").kids(vec![
                                m("span").class("tp-section-title").child(lit("Summary")),
                            ]),
                            m("div").class("tp-summary").kids(vec![
                                stat_btn(
                                    "Total Runs",
                                    &format!("{summary}.totalCallsDisplay"),
                                    &format!("{summary}.uniqueDisplay + ' unique'"),
                                    "all",
                                    false,
                                ),
                                stat_btn(
                                    "Unique",
                                    &format!("{summary}.uniqueDisplay"),
                                    &format!("{data}.noun"),
                                    "all",
                                    false,
                                ),
                                stat_btn(
                                    "Failures",
                                    &format!("{summary}.failuresDisplay"),
                                    &format!("{summary}.failureRate"),
                                    "failures",
                                    true,
                                ),
                                stat_btn(
                                    "Total Time",
                                    &format!("{summary}.totalDisplay"),
                                    &format!("{summary}.avgDisplay + ' avg'"),
                                    "all",
                                    false,
                                ),
                                stat_btn(
                                    "Average",
                                    &format!("{summary}.avgDisplay"),
                                    &format!("'per ' + {data}.noun"),
                                    "all",
                                    false,
                                ),
                                stat_btn(
                                    "Slow ≥10s",
                                    &format!("{summary}.slowDisplay"),
                                    &format!("{summary}.totalCallsDisplay + ' runs'"),
                                    "slow",
                                    true,
                                ),
                            ]),
                        ]),
                        m("div").class("tp-section").kids(vec![
                            m("div").class("tp-section-head").kids(vec![
                                m("span").class("tp-section-title").child(lit("Attention")),
                            ]),
                            m("div").class("tp-attn-list").kids(vec![
                                attn_row("Slowest call", "slowest", "2", &format!("{lens} !== 'failures'"), true),
                                attn_row("Most failures", "mostFailed", "6", &format!("{lens} !== 'slow'"), true),
                                attn_row("Most repeated", "mostRepeated", "0", &format!("{lens} === 'all'"), true),
                                attn_row("Most backgrounded", "mostBackgrounded", "5", &format!("{lens} === 'all'"), false),
                            ]),
                        ]),
                        m("div").class("tp-section").kids(vec![
                            m("div").class("tp-section-head").kids(vec![
                                m("span").class("tp-section-title").child(lit("Functions")),
                                filter_input(&fn_query, "gmPerfFnQuery", "Filter functions…"),
                            ]),
                            m("div").class("tp-scroll tp-fn-scroll").child(m("div").class("tp-table").kids(vec![
                                m("div").class("tp-row tp-head").kids(vec![
                                    m("span").child(lit("Name")),
                                    m("span").class("tp-num").child(lit("Calls")),
                                    m("span").class("tp-num").child(lit("Failures")),
                                    m("span").class("tp-num").child(lit("Avg")),
                                    m("span").class("tp-num").child(lit("Total")),
                                    m("span").class("tp-num").child(lit("Slowest")),
                                    m("span").class("tp-num").child(lit("Slow ≥10s")),
                                ]),
                                m("div")
                                    .class("tp-row tp-row-click")
                                    .for_each(&format!("r in {fn_rows}"))
                                    .key("r.key")
                                    .on("click", &format!("{st}.gmPerfPickFn(r.label)"))
                                    .kids(vec![
                                        m("span").class("tp-name").kids(vec![
                                            m("span").bind("class", "('mc-swatch mc-c' + (r.slot || 0))"),
                                            m("span").bind("title", "r.label + ' · last ' + (r.lastDisplay || '')").text("r.label"),
                                        ]),
                                        m("span").class("tp-num").text("r.callsDisplay"),
                                        m("span")
                                            .bind("class", "('tp-num tp-fail' + (r.failures > 0 ? ' has-err' : ''))")
                                            .bind("title", "r.failureRate + ' failed'")
                                            .text("r.failuresDisplay"),
                                        m("span").class("tp-num").text("r.avgDisplay"),
                                        m("span").class("tp-num").text("r.totalDisplay"),
                                        m("span").class("tp-num").text("r.slowestDisplay"),
                                        m("span")
                                            .bind("class", "('tp-num tp-slow' + (r.slowCount > 0 ? ' has-slow' : ''))")
                                            .text("r.slowDisplay"),
                                    ]),
                                m("p")
                                    .class("mc-empty")
                                    .show(&format!("{fn_rows}.length === 0"))
                                    .child(lit("No matching functions.")),
                            ])),
                        ]),
                    ]),
                    m("div").class("tp-col").kids(vec![
                        m("div").class("tp-section").kids(vec![
                            m("div").class("tp-section-head").kids(vec![
                                m("span").class("tp-section-title").child(lit("Calls")),
                                filter_input(&call_query, "gmPerfCallQuery", "Filter calls…"),
                            ]),
                            m("div").class("tp-calls").kids(vec![
                                m("details")
                                    .class("tp-call")
                                    .for_each(&format!("c in {call_rows}"))
                                    .key("c.key")
                                    .kids(vec![
                                        m("summary").kids(vec![
                                            Node::icon("caret-right").class("ph ph-caret-right tp-call-chev"),
                                            m("i")
                                                .class("ph tp-call-status")
                                                .bind(
                                                    "class",
                                                    "('ph tp-call-status ' + (c.status === 'error' ? 'ph-x-circle error' : 'ph-check-circle ok'))",
                                                )
                                                .bind("title", "c.status"),
                                            m("span").class("tp-call-name").bind("title", "c.name").text("c.name"),
                                            m("span").class("tp-call-dur").text("c.durationDisplay"),
                                            m("span").class("tp-call-when").text("c.atLabel"),
                                            m("span").class("tp-call-sess").text("'#' + c.sessionShort"),
                                        ]),
                                        m("div").class("tp-call-body").kids(vec![
                                            m("div")
                                                .class("tp-call-meta")
                                                .text("(c.sessionTitle || '') + ' · ' + c.status + ' · ' + c.atLabel"),
                                            m("div").kids(vec![
                                                m("span").class("tp-call-lbl").child(lit("Input")),
                                                m("pre").class("tp-pre").text("c.input"),
                                            ]),
                                            m("div").kids(vec![
                                                m("span").class("tp-call-lbl").child(lit("Output")),
                                                m("pre").class("tp-pre").text("c.output || '(no output)'"),
                                            ]),
                                        ]),
                                    ]),
                                m("p")
                                    .class("mc-empty")
                                    .show(&format!("{call_rows}.length === 0"))
                                    .child(lit("No matching calls.")),
                            ]),
                        ]),
                    ]),
                ]),
            ]),
        ])
}

#[allow(dead_code)]
pub fn demo() -> Node {
    card("$store.samples", "tool-perf", "$store.samples")
}

pub fn register() {
    css::inject("metrics-tool-perf", CSS);
}
