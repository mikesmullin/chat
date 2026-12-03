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
    let key = format!("agent-{field}");
    let current = format!("$store.agents.draft.{field}");
    let open = format!("$store.dropdown.open === '{key}'");
    let row = |value: &str, label: &str| {
        let selected = format!("{current} === '{value}'");
        m("button").class("dropdown-item").attr("type", "button")
            .bind("class", &format!("({selected} ? 'on' : '')"))
            .on("click", &format!("$store.agents.pickOption('{field}', '{value}')"))
            .kids(vec![m("span").class("dropdown-item-label").child(lit(label)),
                       m("i").class("ph ph-check dropdown-item-check").show(&selected)])
    };
    let mut rows = vec![row("", "default")];
    if field == "model" {
        rows.push(m("button").class("dropdown-item").attr("type", "button")
            .for_each("agentModel in $store.live.models")
            .bind("class", "($store.agents.draft.model === agentModel ? 'on' : '')")
            .on("click", "$store.agents.pickOption('model', agentModel)")
            .kids(vec![m("span").class("dropdown-item-label").text("agentModel"),
                m("i").class("ph ph-check dropdown-item-check").show("$store.agents.draft.model === agentModel")]));
    } else {
        rows.extend(LEVELS.iter().map(|v| row(v, v)));
    }
    m("div").class("dropdown")
        .bind("class", &format!("({open} ? 'open' : '')"))
        .on("click.outside", &format!("$store.dropdown.closeIf('{key}')"))
        .kids(vec![m("button").class("dropdown-btn").attr("type", "button")
            .on("click", &format!("$store.dropdown.toggle('{key}')"))
            .kids(vec![m("i").class(&format!("ph ph-{icon} dropdown-icon")),
                m("span").class("dropdown-value").text(&format!("{current} || 'default'")),
                m("i").class("ph ph-caret-down dropdown-caret")]),
            m("div").class("dropdown-menu").show(&open).kids(rows)])
}

pub fn demo() -> Node {
    m("div")
        .class("dropdown-demo")
        .kids(vec![
            agent_option("model", "cpu"),
            agent_option("reasoningEffort", "brain"),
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
