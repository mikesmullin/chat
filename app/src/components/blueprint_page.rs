use rustex1_kit::h::{m, Node};

use crate::components::{blueprint_graph, blueprint_inspector};
use crate::css;

pub const CSS: &str = r#"
:is(#sb, #home) .bp-page {
  position: relative; flex: 1 1 auto; min-height: 0; height: 100%;
  display: flex;
}
:is(#sb, #home) .bp-slot { flex: 1 1 auto; min-width: 0; min-height: 0; display: flex; }
:is(#sb, #home) .bp-panel {
  position: absolute; top: 10px; right: 10px; z-index: 6;
  display: flex; flex-direction: column; gap: 10px;
  width: min(380px, 46%);
  height: fit-content;
  max-height: calc(100% - 20px);
  padding: 12px;
  overflow-y: auto;
  border: 1px solid var(--border); border-radius: 14px;
  background: var(--panel);
  box-shadow: 0 18px 48px rgba(0, 0, 0, .45);
}
.bp-page-demo { width: 100%; min-width: min(100%, 720px); height: 520px; display: flex; }
"#;

/// The Blueprint page: a full-height graph with the inspector floating over it
/// on the right. Both halves are their own brick; this only places them.
pub fn parts(st: &str, field: &str) -> Vec<Node> {
    vec![m("div").class("bp-page").kids(vec![
        m("div")
            .class("bp-slot")
            .kids(blueprint_graph::parts(st, field)),
        m("div")
            .class("bp-panel")
            .kids(blueprint_inspector::parts(st, field)),
    ])]
}

pub fn demo() -> Node {
    m("div")
        .class("bp-page-demo")
        .kids(parts(crate::components::samples::EXPR, "blueprintSample"))
}

pub fn register() {
    css::inject("blueprint-page", CSS);
}
