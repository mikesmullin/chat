use rustex1_kit::h::{m, Node};

use crate::css;

pub const CSS: &str = r#"
:is(#sb, #home) .turn-rail {
  flex: 0 0 auto;
  width: 18px;
  position: relative;
  display: flex;
  justify-content: center;
}
:is(#sb, #home) .turn-rail.in-turn::before {
  content: "";
  position: absolute;
  top: 0;
  bottom: calc(var(--turn-gap, 4px) * -1);
  left: 50%;
  width: 4px; margin-left: -2px;
  background: color-mix(in srgb, var(--agent-accent, #a78bfa) 45%, transparent);
}
:is(#sb, #home) .turn-rail.turn-first::before {
  top: var(--dot-center, 10px); border-radius: 2px 2px 0 0;
}
:is(#sb, #home) .turn-rail.turn-last::before {
  top: 0;
  bottom: auto;
  height: var(--dot-center, 10px);
  border-radius: 0 0 2px 2px;
}
:is(#sb, #home) .turn-rail.turn-first.turn-last::before { display: none; }
:is(#sb, #home) .turn-dot {
  position: absolute;
  top: calc(var(--dot-center, 10px) - 9px); left: 50%;
  width: 18px; height: 18px; margin-left: -9px;
  box-sizing: border-box;
  border: 2px solid var(--panel, #161616);
  border-radius: 50%;
  background: var(--agent-accent, #a78bfa);
}
:is(#sb, #home) .turn-rail.in-turn.no-dot::before {
  display: block; top: 0; bottom: calc(var(--turn-gap, 4px) * -1); height: auto;
  border-radius: 0;
}
:is(#sb, #home) .turn-rail.in-turn.no-dot.turn-first::before { border-radius: 2px 2px 0 0; }
:is(#sb, #home) .turn-rail.in-turn.no-dot.turn-last::before { bottom: 0; border-radius: 0 0 2px 2px; }
:is(#sb, #home) .turn-rail.in-turn.no-dot.turn-first.turn-last::before { border-radius: 2px; }
:is(#sb, #home) .turn-rail.no-turn .turn-dot,
:is(#sb, #home) .turn-rail.no-dot .turn-dot { display: none; }
"#;

pub fn rail(class_expr: &str) -> Node {
    m("div")
        .bind("class", &format!("('turn-rail ' + ({class_expr}))"))
        .child(m("span").class("turn-dot"))
}

pub fn register() {
    css::inject("rail", CSS);
}