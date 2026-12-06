use wasm_bindgen::JsValue;

use rustex1_kit::h::{lit, m, Node};

use crate::components::{samples, sparkline};
use crate::css;

pub const CSS: &str = r#"
:is(#sb, #home, #runtime) .metrics-panel {
  display: flex; flex-direction: column; gap: 10px;
  font-size: 12px; color: var(--gray);
}
:is(#sb, #home, #runtime) .met-head { display: flex; align-items: center; gap: 8px; min-width: 0; }
:is(#sb, #home, #runtime) .met-ico { color: var(--accent-soft); font-size: 14px; }
:is(#sb, #home, #runtime) .met-title {
  flex: 1 1 auto; min-width: 0; font-size: 13px; font-weight: 700; color: var(--fg);
}
:is(#sb, #home, #runtime) .met-when { font: 400 11px/1.6 var(--mono); color: var(--gray-dim); }
:is(#sb, #home, #runtime) .met-note {
  margin: 0; padding: 7px 10px; border-radius: 8px;
  border: 1px solid var(--border); background: var(--panel-2);
  color: var(--gray-dim); font-size: 11.5px;
}
:is(#sb, #home, #runtime) .met-charts {
  display: grid; grid-template-columns: repeat(auto-fit, minmax(160px, 1fr)); gap: 8px;
}
:is(#sb, #home, #runtime) .met-chart {
  display: flex; flex-direction: column; gap: 4px;
  padding: 8px 10px; border: 1px solid var(--border); border-radius: 9px;
  background: color-mix(in srgb, var(--panel-2) 60%, transparent);
  min-width: 0;
}
:is(#sb, #home, #runtime) .met-chart-head {
  display: flex; align-items: baseline; gap: 8px; min-width: 0;
}
:is(#sb, #home, #runtime) .met-chart-head span {
  flex: 1 1 auto; min-width: 0; color: var(--gray-dim); font-size: 11px;
  text-transform: uppercase; letter-spacing: .06em;
}
:is(#sb, #home, #runtime) .met-chart-head b { font: 600 12px/1.5 var(--mono); color: var(--fg); }
:is(#sb, #home, #runtime) .met-ring { width: 26px; height: 26px; flex: none; color: var(--accent); }
:is(#sb, #home, #runtime) .met-ring svg { width: 100%; height: 100%; display: block; }
:is(#sb, #home, #runtime) .met-tables { display: flex; flex-direction: column; gap: 8px; }
:is(#sb, #home, #runtime) .met-table {
  display: flex; flex-direction: column;
  border: 1px solid var(--border); border-radius: 9px; overflow: hidden;
}
:is(#sb, #home, #runtime) .met-row {
  display: grid; grid-template-columns: 1.2fr 1fr 1.4fr .8fr .8fr;
  gap: 8px; align-items: baseline;
  padding: 5px 10px; border-top: 1px solid var(--border);
  font: 400 11px/1.6 var(--mono); color: var(--gray);
}
:is(#sb, #home, #runtime) .met-row:first-child { border-top: 0; }
:is(#sb, #home, #runtime) .met-row-head {
  color: var(--gray-dim); font-size: 10px;
  text-transform: uppercase; letter-spacing: .07em;
  background: color-mix(in srgb, var(--panel-2) 70%, transparent);
}
:is(#sb, #home, #runtime) .met-row.met-disk { grid-template-columns: 1.6fr 1fr 1fr .8fr; }
:is(#sb, #home, #runtime) .met-row > span { min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
:is(#sb, #home, #runtime) .met-name { color: var(--fg); }
.metrics-panel-demo { width: min(680px, 100%); }
"#;

fn chart(title: &str, value: &str, fraction: &str, history: &str) -> Node {
    m("div")
        .class("met-chart")
        .kids(vec![
            m("div").class("met-chart-head").kids(vec![
                Node::host("uiPieRing", &[("color", "var(--accent)")])
                    .class("met-ring")
                    .bind("fraction", fraction),
                m("span").child(lit(title)),
                m("b").text(value),
            ]),
            sparkline::view(history),
        ])
}

pub fn parts(st: &str) -> Vec<Node> {
    let met = format!("{st}.metrics");
    let charts = m("div")
        .class("met-charts")
        .show(&format!("{met}.available"))
        .kids(vec![
            chart(
                "cpu",
                &format!("{st}.pct({met}.cpu)"),
                &format!("({met}.cpu || 0)"),
                &spark_points_expr(st, &met, "cpu", "1"),
            ),
            chart(
                "memory",
                &format!("{st}.gbPair({met}.mem.used, {met}.mem.total)"),
                &format!("({met}.mem.used / ({met}.mem.total || 1))", ),
                &spark_points_expr(st, &met, "memUsed", &format!("({met}.mem.total || 1)")),
            ),
            m("div")
                .class("met-chart")
                .for_each(&format!("(g, i) in ({met}.gpus || [])"))
                .key("g.gpu")
                .kids(vec![
                    m("div").class("met-chart-head").kids(vec![
                        m("span").text("'gpu ' + g.gpu"),
                        m("b").text(&format!("{st}.pct(g.util)")),
                    ]),
                    sparkline::view(&format!(
                        "{st}.spark((({met}.history && {met}.history.gpus[i] && {met}.history.gpus[i].util) || []), 1)"
                    )),
                ]),
        ]);

    let disks = m("div")
        .class("met-table")
        .show(&format!("{met}.available && ({met}.disks || []).length > 0"))
        .kids(vec![
            m("div").class("met-row met-disk met-row-head").kids(vec![
                m("span").child(lit("mount")),
                m("span").child(lit("used")),
                m("span").child(lit("total")),
                m("span").child(lit("use")),
            ]),
            m("div")
                .class("met-row met-disk")
                .for_each(&format!("d in ({met}.disks || [])"))
                .key("d.mount")
                .kids(vec![
                    m("span").class("met-name").text("d.mount"),
                    m("span").text(&format!("{st}.gib(d.used) + ' GiB'")),
                    m("span").text(&format!("{st}.gib(d.total) + ' GiB'")),
                    m("span").text(&format!("{st}.pct(d.used / (d.total || 1))")),
                ]),
        ]);

    let gpus = m("div")
        .class("met-table")
        .show(&format!("{met}.available && ({met}.gpus || []).length > 0"))
        .kids(vec![
            m("div").class("met-row met-row-head").kids(vec![
                m("span").child(lit("gpu")),
                m("span").child(lit("util")),
                m("span").child(lit("mem")),
                m("span").child(lit("temp")),
                m("span").child(lit("power")),
            ]),
            m("div")
                .class("met-row")
                .for_each(&format!("g in ({met}.gpus || [])"))
                .key("g.gpu")
                .kids(vec![
                    m("span").class("met-name").text("'#' + g.gpu"),
                    m("span").text(&format!("{st}.pct(g.util)")),
                    m("span").text(&format!("{st}.gbPair(g.memUsed, g.memTotal)")),
                    m("span").text("(g.temp == null ? '—' : Math.round(g.temp) + '°C')"),
                    m("span").text("(g.power == null ? '—' : Math.round(g.power) + ' W')"),
                ]),
        ]);

    vec![m("div").class("metrics-panel").kids(vec![
        m("div").class("met-head").kids(vec![
            Node::icon("gauge").class("ph ph-gauge met-ico"),
            m("span").class("met-title").child(lit("host")),
            m("span").class("met-when").text(&format!("'up ' + {st}.dur({met}.uptime)")),
            m("span")
                .class("met-when")
                .show(&format!("{met}.available"))
                .child(lit("live")),
        ]),
        m("p")
            .class("met-note")
            .show(&format!("!{met}.available"))
            .text(&format!("'metrics unavailable — ' + ({met}.error || 'aigw unreachable')")),
        charts,
        m("div").class("met-tables").kids(vec![disks, gpus]),
    ])]
}

fn spark_points_expr(st: &str, met: &str, key: &str, max: &str) -> String {
    format!("{st}.spark((({met}.history && {met}.history.{key}) || []), {max})")
}

pub fn demo() -> Node {
    m("div")
        .class("metrics-panel-demo")
        .kids(parts(samples::EXPR))
}

pub fn register() {
    css::inject("metrics-panel", CSS);
}
fn nums(list: &[f64]) -> JsValue {
    let arr = js_sys::Array::new();
    for v in list {
        arr.push(&JsValue::from(*v));
    }
    arr.into()
}

pub fn sample() -> JsValue {
    use rustex1_kit::js;
    let disk = |mount: &str, total: f64, used: f64| {
        let o = js::obj();
        js::set_str(&o, "mount", mount);
        js::set_num(&o, "total", total);
        js::set_num(&o, "used", used);
        o.into()
    };
    let disk_rows = js_sys::Array::new();
    disk_rows.push(&disk("/", 4.0e12, 2.9e12));
    disk_rows.push(&disk("/boot", 512.0e6, 268.0e6));

    let gpu = js::obj();
    js::set_str(&gpu, "gpu", "0");
    js::set_num(&gpu, "util", 0.62);
    js::set_num(&gpu, "memTotal", 32.0 * 1024.0 * 1024.0 * 1024.0);
    js::set_num(&gpu, "memUsed", 28.0 * 1024.0 * 1024.0 * 1024.0);
    js::set_num(&gpu, "temp", 61.0);
    js::set_num(&gpu, "power", 342.0);
    let gpus = js_sys::Array::new();
    gpus.push(&gpu);

    let hist_gpu = js::obj();
    js::set_str(&hist_gpu, "gpu", "0");
    js::set(
        &hist_gpu,
        "util",
        &nums(&[0.12, 0.48, 0.55, 0.7, 0.66, 0.62, 0.58, 0.74, 0.8, 0.62]),
    );
    js::set(
        &hist_gpu,
        "memUsed",
        &nums(&[
            24.1e9, 26.4e9, 27.2e9, 27.9e9, 28.2e9, 28.0e9, 27.8e9, 28.4e9, 28.6e9, 28.0e9,
        ]),
    );
    let hist_gpus = js_sys::Array::new();
    hist_gpus.push(&hist_gpu);

    let history = js::obj();
    js::set(
        &history,
        "cpu",
        &nums(&[0.18, 0.44, 0.52, 0.61, 0.37, 0.29, 0.41, 0.55, 0.34, 0.37]),
    );
    js::set(
        &history,
        "memUsed",
        &nums(&[
            19.8e9, 20.4e9, 21.0e9, 21.6e9, 22.1e9, 22.4e9, 22.0e9, 21.9e9, 22.3e9, 22.5e9,
        ]),
    );
    js::set(&history, "gpus", &hist_gpus);

    let mem = js::obj();
    js::set_num(&mem, "total", 32.0 * 1024.0 * 1024.0 * 1024.0);
    js::set_num(&mem, "used", 22.5 * 1024.0 * 1024.0 * 1024.0);

    let models = js_sys::Array::new();
    for (reference, in_flight, waiting) in [
        ("local:qwen4-35b-a3b-strata", 1.0, 4.0),
        ("openrouter:deepseek", 0.0, 0.0),
    ] {
        let row = js::obj();
        js::set_str(&row, "ref", reference);
        js::set_num(&row, "inFlight", in_flight);
        js::set_num(&row, "waiting", waiting);
        models.push(&row);
    }

    let out = js::obj();
    js::set_bool(&out, "available", true);
    js::set_num(&out, "cpu", 0.37);
    js::set(&out, "mem", &mem.into());
    js::set(&out, "disks", &disk_rows.into());
    js::set(&out, "gpus", &gpus.into());
    js::set(&out, "models", &models.into());
    js::set_num(&out, "uptime", 9300.0);
    js::set(&out, "history", &history.into());
    out.into()
}
