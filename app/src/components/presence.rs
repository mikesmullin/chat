use wasm_bindgen::JsValue;

use rustex1_kit::h::{m, Node};
use rustex1_kit::mjs::{self, Def};

use crate::css;

pub const NAME: &str = "uiPresence";

pub const DEFAULT_ACCENT: &str = "#a78bfa";

pub const USER_ICON: &str = "user";
pub const USER_ACCENT: &str = "#aaaaaa";
pub fn user_name(st: &str) -> String { format!("({st}.userName || 'You')") }

pub const CSS: &str = r#"
:is(#sb, #home) .presence { display: flex; align-items: center; gap: 8px; }
:is(#sb, #home) .presence-seats {
  display: flex; align-items: center; flex-wrap: wrap; min-width: 0;
}
:is(#sb, #home) .presence-seats.ptree-presence { flex: 0 0 auto; }
:is(#sb, #home) .presence-seats.is-compact .seat-disc { width: 16px; height: 16px; }
:is(#sb, #home) .presence-seats.is-compact .seat-disc > i { font-size: 9px; }
:is(#sb, #home) .presence-seats.is-compact .presence-more { width: 16px; height: 16px; font-size: 9px; }
:is(#sb, #home) .presence-seat { position: relative; display: inline-flex; z-index: var(--z, 0); }
:is(#sb, #home) .presence-seat:hover { z-index: 999; }
:is(#sb, #home) .presence-seat + .presence-seat { margin-left: -6px; }
:is(#sb, #home) .presence-seat.is-clickable { cursor: pointer; }
:is(#sb, #home) .presence-seat.is-clickable:hover .seat-disc {
  box-shadow: 0 0 0 2px var(--panel), 0 0 0 3px var(--agent-accent);
}

:is(#sb, #home) .seat-disc {
  width: 22px; height: 22px; flex: 0 0 auto;
  display: inline-flex; align-items: center; justify-content: center;
  border-radius: 50%;
  background: color-mix(in srgb, var(--agent-accent) 14%, var(--panel-2));
  color: var(--agent-accent);
  box-shadow: 0 0 0 2px var(--panel);
}
:is(#sb, #home) .seat-disc > i { font-size: 12px; line-height: 1; }

:is(#sb, #home) .seat-disc.is-off { background: var(--panel); color: var(--gray-dim); }

:is(#sb, #home) .presence-more {
  position: relative;
  width: 22px; height: 22px; flex: 0 0 auto;
  display: inline-flex; align-items: center; justify-content: center;
  border: 0; border-radius: 50%;
  background: var(--panel-2); color: var(--muted);
  font-family: var(--mono); font-size: 10px; line-height: 1;
  cursor: pointer;
  margin-left: -6px;
  box-shadow: 0 0 0 2px var(--panel);
}
:is(#sb, #home) .presence-more:hover { color: var(--accent-soft); background: var(--accent-glow); }

.presence-demo { display: flex; flex-direction: column; gap: 22px; }
"#;

const ME: &str = "(p.current || (p.kind === 'user' && p.handle === 'user'))";

fn visible_expr() -> String {
    format!(
        "((participants || []).filter(p => !{ME}).slice(0, Math.max(0, (cap > 0 ? cap : (participants || []).length) - (participants || []).filter(p => {ME}).length)).concat((participants || []).filter(p => {ME})))"
    )
}

fn overflow_expr() -> String {
    format!("Math.max(0, (participants || []).length - {}.length)", visible_expr())
}

pub fn cluster(st: &str, participants: &str, cap: f64, compact: bool, clickable: bool) -> Node {
    Node::host(NAME, &[])
        .bind("participants", participants)
        .bind("cap", &format!("{cap:.0}"))
        .bind("compact", if compact { "true" } else { "false" })
        .bind("clickable", if clickable { "true" } else { "false" })
        .bind("iconof", &format!("{st}.iconOf"))
        .bind("accentof", &format!("{st}.accentOf"))
        .bind("openagent", &format!("{st}.openAgent"))
        .bind("username", &format!("({st}.userName || '')"))
}

pub fn row(cluster: Node) -> Node {
    m("div").class("presence").child(cluster)
}

pub fn demo() -> Node {
    let st = crate::components::samples::EXPR;
    m("div").class("presence-demo").kids(vec![
        row(cluster(st, &format!("{st}.presenceSeats"), 6.0, false, true)),
        row(cluster(st, &format!("{st}.sessions[1].seatList"), 4.0, true, true)),
        row(cluster(st, &format!("{st}.presenceEmpty"), 4.0, true, false)),
    ])
}

fn def() -> Def {
    let visible = visible_expr();
    let overflow = overflow_expr();
    let title = format!("({ME} ? (username || 'You') : p.handle)");
    let icon = format!("({ME} || p.kind === 'user' ? '{USER_ICON}' : (p.icon || (iconof ? iconof(p.handle) : 'robot')))");
    let accent = format!("({ME} || p.kind === 'user' ? '{USER_ACCENT}' : (p.accentColor || (accentof ? accentof(p.handle) : '{DEFAULT_ACCENT}')))");
    let style = format!("('--z:' + (100 - i) + ';--agent-accent:' + (({accent}) || '{DEFAULT_ACCENT}'))");
    let mut d = Def::new().named(NAME);
    d.prop("participants", &js_sys::Array::new().into())
        .prop("iconof", &JsValue::NULL)
        .prop("accentof", &JsValue::NULL)
        .prop("openagent", &JsValue::NULL)
        .prop_num("cap", 0.0)
        .prop_bool("compact", false)
        .prop_bool("clickable", false)
        .prop_str("username", "")
        .tree(
            m("div")
                .class("presence-seats")
                .bind("class", "(compact ? 'is-compact' : '')")
                .kids(vec![
                    m("span")
                        .class("presence-seat")
                        .bind("class", "((clickable && p.kind === 'agent' && openagent) ? 'is-clickable' : '')")
                        .bind("style", &style)
                        .bind("title", &title)
                        .on("click", "((clickable && p.kind === 'agent' && openagent) ? ($event.stopPropagation(), openagent(p.agentName || p.handle)) : null)")
                        .for_each(&format!("(p, i) in {visible}"))
                        .key("(p.id !== undefined && p.id !== null ? p.id : p.handle)")
                        .child(
                            m("span")
                                .class("seat-disc")
                                .bind("class", "(p.active === false ? 'is-off' : '')")
                                .child(Node::icon_dyn(&icon)),
                        ),
                    m("button")
                        .class("presence-more")
                        .attr("type", "button")
                        .show(&format!("({overflow} > 0)"))
                        .text(&format!("'+' + ({overflow})")),
                ]),
        );
    d
}

pub fn register() {
    css::inject("presence", CSS);
    mjs::component(NAME, &def().finish());
}
