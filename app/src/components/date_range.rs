use js_sys::Date;
use rustex1_kit::h::{lit, m, Node};
use rustex1_kit::mjs::Def;
use rustex1_kit::{js, mjs};
use wasm_bindgen::JsValue;

use crate::components::samples;
use crate::css;

const STORE: &str = "daterange";
const ST: &str = "$store.daterange";
const MONTHS: [&str; 12] = [
    "January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December",
];

pub const CSS: &str = r#"
.dr { display: flex; flex-direction: column; gap: 10px; min-width: 0; }
.dr-presets { display: flex; gap: 6px; flex-wrap: wrap; }
.dr-preset {
  padding: 3px 10px; border: 1px solid var(--border); border-radius: 999px; background: transparent;
  color: var(--muted); font: 400 11.5px/1.4 var(--sans); cursor: pointer;
}
.dr-preset:hover { color: var(--text); border-color: var(--accent); }
.dr-head { display: flex; align-items: center; justify-content: space-between; gap: 8px; }
.dr-title { font: 600 13px/1.4 var(--sans); color: var(--text); }
.dr-nav { border: 0; border-radius: 6px; padding: 4px 6px; background: transparent; color: var(--muted); cursor: pointer; }
.dr-nav:hover { background: var(--panel-2); color: var(--text); }
.dr-week, .dr-grid { display: grid; grid-template-columns: repeat(7, minmax(0, 1fr)); }
.dr-week span { text-align: center; font: 400 11px/2 var(--sans); color: var(--gray-dim); }
.dr-day {
  position: relative; height: 32px; border: 0; background: transparent; color: var(--text);
  font: 400 12.5px/1 var(--sans); cursor: pointer; font-variant-numeric: tabular-nums;
}
.dr-day.out { color: var(--gray-dim); }
.dr-day.today::after { content: ''; position: absolute; left: 50%; bottom: 4px; width: 4px; height: 4px; margin-left: -2px; border-radius: 999px; background: var(--accent); }
.dr-day.mid, .dr-day.start, .dr-day.end { background: color-mix(in srgb, var(--accent) 22%, transparent); }
.dr-day.start { border-radius: 8px 0 0 8px; }
.dr-day.end { border-radius: 0 8px 8px 0; }
.dr-day.start.end { border-radius: 8px; }
.dr-day.start, .dr-day.end { background: var(--accent); color: #fff; }
.dr-day.off { color: var(--gray-dim); opacity: .35; cursor: default; }
.dr-day:not(.off):not(.start):not(.end):hover { background: var(--panel-2); border-radius: 8px; }
.dr-summary { font: 400 12px/1.4 var(--sans); color: var(--muted); }
.dr-demo { width: min(320px, 100%); }
"#;

fn iso(d: &Date) -> String {
    format!("{:04}-{:02}-{:02}", d.get_full_year(), d.get_month() + 1, d.get_date())
}

fn parse(s: &str) -> Option<Date> {
    let mut p = s.split('-').map(|v| v.parse::<i32>().ok());
    let (y, mo, d) = (p.next()??, p.next()??, p.next()??);
    Some(Date::new_with_year_month_day(y as u32, mo - 1, d))
}

pub fn days_ago(n: i32) -> String {
    let t = Date::new_0();
    iso(&Date::new_with_year_month_day(t.get_full_year(), t.get_month() as i32, t.get_date() as i32 - n))
}

fn short(s: &str) -> String {
    parse(s)
        .map(|d| format!("{} {}", &MONTHS[d.get_month() as usize][..3], d.get_date()))
        .unwrap_or_default()
}

fn shown(model: &JsValue) -> (u32, i32) {
    let view = js::get_str(&mjs::store_ref(STORE), "view");
    let anchor = if view.is_empty() {
        let to = js::get_str(model, "to");
        parse(&to).unwrap_or_else(Date::new_0)
    } else {
        parse(&format!("{view}-01")).unwrap_or_else(Date::new_0)
    };
    (anchor.get_full_year(), anchor.get_month() as i32)
}

fn grid(_this: JsValue, args: js_sys::Array) -> JsValue {
    let model = js::arg(&args, 0);
    let (from, to) = (js::get_str(&model, "from"), js::get_str(&model, "to"));
    let (year, month) = shown(&model);
    let first = Date::new_with_year_month_day(year, month, 1);
    let offset = first.get_day() as i32;
    let (today, limit) = (days_ago(0), days_ago(0));
    let cells = js_sys::Array::new();
    for i in 0..42 {
        let d = Date::new_with_year_month_day(year, month, 1 - offset + i);
        let day = iso(&d);
        let mut cls = String::from("dr-day");
        if d.get_month() as i32 != month.rem_euclid(12) {
            cls.push_str(" out");
        }
        if day == from {
            cls.push_str(" start");
        }
        if day == to {
            cls.push_str(" end");
        }
        if !from.is_empty() && day > from && day < to {
            cls.push_str(" mid");
        }
        if day == today {
            cls.push_str(" today");
        }
        let off = day > limit;
        if off {
            cls.push_str(" off");
        }
        let c = js::obj();
        js::set_str(&c, "key", &day);
        js::set_str(&c, "iso", &day);
        js::set_str(&c, "cls", &cls);
        js::set_num(&c, "day", d.get_date() as f64);
        js::set_bool(&c, "off", off);
        cells.push(&c);
    }
    cells.into()
}

fn title(_this: JsValue, args: js_sys::Array) -> JsValue {
    let (year, month) = shown(&js::arg(&args, 0));
    JsValue::from_str(&format!("{} {}", MONTHS[month.rem_euclid(12) as usize], year))
}

fn summary(_this: JsValue, args: js_sys::Array) -> JsValue {
    let model = js::arg(&args, 0);
    let (from, to) = (js::get_str(&model, "from"), js::get_str(&model, "to"));
    let text = match (parse(&from), parse(&to)) {
        (Some(_), Some(end)) if from == to => format!("{}, {}", short(&from), end.get_full_year()),
        (Some(_), Some(end)) => format!("{} – {}, {}", short(&from), short(&to), end.get_full_year()),
        _ => "Pick a start and an end date".to_string(),
    };
    JsValue::from_str(&text)
}

fn shift(_this: JsValue, args: js_sys::Array) -> JsValue {
    let (year, month) = shown(&js::arg(&args, 0));
    let next = Date::new_with_year_month_day(year, month + js::arg_num(&args, 1, 0.0) as i32, 1);
    js::set_str(
        &mjs::store_ref(STORE),
        "view",
        &format!("{:04}-{:02}", next.get_full_year(), next.get_month() + 1),
    );
    mjs::redraw();
    JsValue::UNDEFINED
}

fn pick(_this: JsValue, args: js_sys::Array) -> JsValue {
    let model = js::arg(&args, 0);
    let day = js::arg_str(&args, 1);
    let s = mjs::store_ref(STORE);
    let anchor = js::get_str(&s, "anchor");
    if anchor.is_empty() {
        js::set_str(&model, "from", &day);
        js::set_str(&model, "to", &day);
        js::set_str(&s, "anchor", &day);
    } else {
        let (a, b) = if anchor <= day { (anchor, day) } else { (day, anchor) };
        js::set_str(&model, "from", &a);
        js::set_str(&model, "to", &b);
        js::set_str(&s, "anchor", "");
    }
    mjs::redraw();
    JsValue::UNDEFINED
}

fn preset(_this: JsValue, args: js_sys::Array) -> JsValue {
    let model = js::arg(&args, 0);
    let days = js::arg_num(&args, 1, 30.0) as i32;
    js::set_str(&model, "from", &days_ago(days - 1));
    js::set_str(&model, "to", &days_ago(0));
    reset(JsValue::UNDEFINED, js_sys::Array::new());
    JsValue::UNDEFINED
}

fn reset(_this: JsValue, _args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    js::set_str(&s, "view", "");
    js::set_str(&s, "anchor", "");
    mjs::redraw();
    JsValue::UNDEFINED
}

pub fn picker(model: &str, on_change: &str) -> Node {
    let preset_button = |label: &str, days: u32| {
        m("button")
            .class("dr-preset")
            .attr("type", "button")
            .on("click", &format!("{ST}.preset({model}, {days}); {on_change}"))
            .child(lit(label))
    };
    m("div").class("dr").kids(vec![
        m("div").class("dr-presets").kids(vec![
            preset_button("Last 7 days", 7),
            preset_button("Last 30 days", 30),
            preset_button("Last 90 days", 90),
        ]),
        m("div").class("dr-head").kids(vec![
            m("button")
                .class("dr-nav")
                .attr("type", "button")
                .attr("aria-label", "Previous month")
                .on("click", &format!("{ST}.shift({model}, -1)"))
                .child(Node::icon("caret-left")),
            m("span").class("dr-title").text(&format!("{ST}.title({model})")),
            m("button")
                .class("dr-nav")
                .attr("type", "button")
                .attr("aria-label", "Next month")
                .on("click", &format!("{ST}.shift({model}, 1)"))
                .child(Node::icon("caret-right")),
        ]),
        m("div").class("dr-week").kids(vec![m("span")
            .for_each("(w, i) in ['S', 'M', 'T', 'W', 'T', 'F', 'S']")
            .key("i")
            .text("w")]),
        m("div").class("dr-grid").kids(vec![m("button")
            .for_each(&format!("c in {ST}.grid({model})"))
            .key("c.key")
            .attr("type", "button")
            .bind("class", "c.cls")
            .bind("disabled", "c.off")
            .bind("aria-label", "c.iso")
            .on("click", &format!("{ST}.pick({model}, c.iso); {on_change}"))
            .text("c.day")]),
        m("span").class("dr-summary").text(&format!("{ST}.summary({model})")),
    ])
}

pub fn demo() -> Node {
    m("div")
        .class("dr-demo")
        .child(picker(&format!("{}.rangeSample", samples::EXPR), "0"))
}

pub fn sample() -> JsValue {
    let o = js::obj();
    js::set_str(&o, "from", &days_ago(9));
    js::set_str(&o, "to", &days_ago(2));
    o.into()
}

pub fn register() {
    css::inject("date-range", CSS);
    let mut d = Def::new().named("store daterange");
    d.str("view", "")
        .str("anchor", "")
        .method("grid", grid)
        .method("title", title)
        .method("summary", summary)
        .method("shift", shift)
        .method("pick", pick)
        .method("preset", preset)
        .method("reset", reset);
    mjs::store(STORE, &d.finish());
}
