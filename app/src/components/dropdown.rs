use wasm_bindgen::JsValue;

use rustex1_kit::h::{lit, m, Node};
use rustex1_kit::mjs::Def;
use rustex1_kit::{js, mjs};

use crate::css;

const STORE: &str = "dropdown";

pub const CSS: &str = r#"
.dropdown { position: relative; display: inline-flex; flex: 0 0 auto; }
.dropdown-btn {
  display: inline-flex;
  align-items: center;
  gap: 6px;
  padding: 4px 6px;
  border: 1px solid transparent;
  border-radius: 7px;
  background: transparent;
  color: var(--text);
  font-family: var(--sans);
  font-size: 12px;
  line-height: 18px;
  cursor: pointer;
  white-space: nowrap;
  transition: border-color .13s, background-color .13s;
}
.dropdown-btn:hover { background: var(--panel-2); border-color: var(--border); }
.dropdown-btn:focus-visible { outline: 2px solid var(--accent); outline-offset: 2px; }
.dropdown.open .dropdown-btn { background: var(--panel-2); border-color: var(--border); }

.dropdown-icon {
  font-size: 14px;
  line-height: 18px;
  flex: 0 0 auto;
  color: var(--muted);
  transition: color .13s;
}
.dropdown:hover .dropdown-icon.tone-green { color: var(--pastel-green); }
.dropdown:hover .dropdown-icon.tone-accent { color: var(--accent); }

.dropdown-value { overflow: hidden; text-overflow: ellipsis; }
.dropdown-caret {
  font-size: 11px;
  line-height: 18px;
  color: var(--gray-dim);
  flex: 0 0 auto;
  transition: transform .13s;
}
.dropdown.open .dropdown-caret { transform: rotate(180deg); }

.dropdown-menu {
  position: absolute;
  bottom: calc(100% + 6px);
  left: 0;
  z-index: 40;
  min-width: 100%;
  width: max-content;
  max-width: 260px;
  padding: 4px;
  display: flex;
  flex-direction: column;
  gap: 1px;
  background: var(--panel-2);
  border: 1px solid var(--border);
  border-radius: 10px;
  box-shadow: 0 10px 28px rgba(0, 0, 0, .55);
}
.dropdown-menu.down { bottom: auto; top: calc(100% + 6px); }
.dropdown-item {
  display: flex;
  align-items: center;
  gap: 8px;
  width: 100%;
  padding: 6px 8px;
  border: 0;
  border-radius: 6px;
  background: transparent;
  color: var(--muted);
  font-family: var(--sans);
  font-size: 12px;
  line-height: 1.4;
  text-align: left;
  cursor: pointer;
  white-space: nowrap;
}
.dropdown-item:hover { background: var(--accent-glow); color: var(--text); }
.dropdown-item:focus-visible { outline: 2px solid var(--accent); outline-offset: -2px; }
.dropdown-item.on { color: var(--accent-soft); background: var(--accent-tint); }
.dropdown-item-label { flex: 1 1 auto; }
.dropdown-item-check {
  font-size: 12px;
  color: var(--accent);
  flex: 0 0 auto;
}

.dropdown-demo { display: flex; align-items: center; gap: 18px; }
"#;

pub const LEVELS: &[&str] = &["low", "medium", "high", "xhigh", "max"];

pub fn agent_option(field: &str, icon: &str) -> Node {
    let current = format!("$store.agents.draft.{field}");
    let pick = |value: &str| format!("$store.agents.pickOption('{field}', {value})");
    let mut rows = vec![option(&current, "''", "default", &pick)];
    if field == "model" {
        rows.push(model_rows(&current, &pick));
    } else {
        rows.extend(LEVELS.iter().map(|v| option(&current, &format!("'{v}'"), v, &pick)));
    }
    shell(&format!("agent-{field}"), &current, icon, "'default'", rows)
}

pub fn agent_sandbox() -> Node {
    let current = "$store.agents.draft.sandbox";
    let selected = format!("{current} === box.name");
    let rows = vec![
        m("button").class("dropdown-item").attr("type", "button")
            .for_each("box in $store.agents.sandboxDefinitions").key("box.name")
            .bind("class", &format!("({selected} ? 'on' : '')"))
            .on("click", "$store.agents.pickOption('sandbox', box.name)")
            .kids(vec![Node::icon("cube"), m("span").class("dropdown-item-label").text("box.name"),
                m("i").class("ph ph-check dropdown-item-check").show(&selected)]),
    ];
    shell("agent-sandbox", current, "cube", "'Choose a sandbox…'", rows)
}

pub fn model(key: &str, current: &str, icon: &str, fallback: &str, pick: &dyn Fn(&str) -> String) -> Node {
    let rows = vec![option(current, "''", "default", pick), model_rows(current, pick)];
    shell(key, current, icon, fallback, rows)
}

fn option(current: &str, value: &str, label: &str, pick: &dyn Fn(&str) -> String) -> Node {
    let selected = format!("{current} === {value}");
    m("button").class("dropdown-item").attr("type", "button")
        .bind("class", &format!("({selected} ? 'on' : '')"))
        .on("click", &pick(value))
        .kids(vec![m("span").class("dropdown-item-label").child(lit(label)),
                   m("i").class("ph ph-check dropdown-item-check").show(&selected)])
}

fn model_rows(current: &str, pick: &dyn Fn(&str) -> String) -> Node {
    let selected = format!("{current} === agentModel");
    m("button").class("dropdown-item").attr("type", "button")
        .for_each("agentModel in $store.live.models")
        .bind("class", &format!("({selected} ? 'on' : '')"))
        .on("click", &pick("agentModel"))
        .kids(vec![m("span").class("dropdown-item-label").text("agentModel"),
            m("i").class("ph ph-check dropdown-item-check").show(&selected)])
}

fn shell(key: &str, current: &str, icon: &str, fallback: &str, rows: Vec<Node>) -> Node {
    let key_expr = format!("'{key}'");
    shell_expr(&key_expr, current, icon, fallback, rows, false)
}

/// A generic dropdown in the same style as the agent form's model picker:
/// a button showing the current value + a menu of options with a check on the
/// selected one.
///
/// `key_expr` is a JS expression for a unique dropdown key (e.g. `"'bench-x-agg'"`,
/// or `"'bench-cfg-' + $index + '-worker'"` inside an x-for row).
#[allow(clippy::too_many_arguments)]
pub fn picker(
    key_expr: &str,
    current: &str,
    icon: &str,
    fallback: &str,
    list: &str,
    item: &str,
    value: &str,
    label: &str,
    item_key: &str,
    pick: &dyn Fn(&str) -> String,
) -> Node {
    let selected = format!("{current} === {value}");
    let rows = vec![m("button")
        .class("dropdown-item")
        .attr("type", "button")
        .for_each(&format!("{item} in ({list} || [])"))
        .key(item_key)
        .bind("class", &format!("({selected} ? 'on' : '')"))
        .on("click", &pick(value))
        .kids(vec![
            m("span").class("dropdown-item-label").text(label),
            m("i").class("ph ph-check dropdown-item-check").show(&selected),
        ])];
    shell_expr(key_expr, current, icon, fallback, rows, true)
}

fn shell_expr(
    key_expr: &str,
    current: &str,
    icon: &str,
    fallback: &str,
    rows: Vec<Node>,
    down: bool,
) -> Node {
    let open = format!("$store.dropdown.open === ({key_expr})");
    m("div")
        .class("dropdown")
        .bind("class", &format!("({open} ? 'open' : '')"))
        .on("click.outside", &format!("$store.dropdown.closeIf({key_expr})"))
        .kids(vec![
            m("button")
                .class("dropdown-btn")
                .attr("type", "button")
                .on("click", &format!("$store.dropdown.toggle({key_expr})"))
                .kids(vec![
                    m("i").class(&format!("ph ph-{icon} dropdown-icon")),
                    m("span")
                        .class("dropdown-value")
                        .text(&format!("({current}) || {fallback}")),
                    m("i").class("ph ph-caret-down dropdown-caret"),
                ]),
            m("div")
                .class(if down { "dropdown-menu down" } else { "dropdown-menu" })
                .show(&open)
                .kids(rows),
        ])
}

pub fn demo() -> Node {
    m("div")
        .class("dropdown-demo")
        .kids(vec![
            agent_option("model", "cpu"),
            agent_option("reasoning", "brain"),
        ])
}

fn toggle(_this: JsValue, args: js_sys::Array) -> JsValue {
    let key = js::arg_str(&args, 0);
    let s = mjs::store_ref(STORE);
    let now = js::get_str(&s, "open");
    js::set_str(&s, "open", if now == key { "" } else { &key });
    mjs::redraw();
    JsValue::UNDEFINED
}

fn close_if(_this: JsValue, args: js_sys::Array) -> JsValue {
    let key = js::arg_str(&args, 0);
    let s = mjs::store_ref(STORE);
    if js::get_str(&s, "open") == key {
        js::set_str(&s, "open", "");
        mjs::redraw();
    }
    JsValue::UNDEFINED
}

pub fn register() {
    css::inject("dropdown", CSS);
    let mut d = Def::new().named("store dropdown");
    d.str("open", "")
        .method("toggle", toggle)
        .method("closeIf", close_if);
    mjs::store(STORE, &d.finish());
}
