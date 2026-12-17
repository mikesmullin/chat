// sandbox-dot — a solid Phosphor `circle` whose colour reflects the container
// status (looked up from `$store.jobs.sandboxState`), with the status in the
// browser-native tooltip. Deleted containers read "deleted".
use rustex1_kit::h::{m, Node};
use rustex1_kit::mjs::{self, Def};

use crate::css;

pub const NAME: &str = "uiSandboxDot";

pub const CSS: &str = r#"
:is(#sb, #home) .sbx-dot {
  display: inline-block;
  font-size: 9px; line-height: 1; vertical-align: middle;
  color: var(--gray-dim);
}
:is(#sb, #home) .sbx-dot.sbx-ready { color: #6faa84; }
:is(#sb, #home) .sbx-dot.sbx-busy { color: var(--pastel-amber, #f5d8a6); }
:is(#sb, #home) .sbx-dot.sbx-error { color: var(--pastel-red, #f2adab); }
:is(#sb, #home) .sbx-dot.sbx-stopped { color: var(--muted); }
:is(#sb, #home) .sbx-dot.sbx-deleted { color: var(--gray-dim); opacity: .55; }
:is(#sb, #home) .sbx-dot.sbx-unknown { color: var(--gray-dim); }
.sbx-dot-demo { display: flex; gap: 10px; align-items: center; }
"#;

pub fn mount(id_expr: &str) -> Node {
    Node::host(NAME, &[]).bind("id", id_expr)
}

#[allow(dead_code)]
pub fn demo() -> Node {
    m("div")
        .class("sbx-dot-demo")
        .kids(vec![
            mount("'ready'"),
            mount("'creating'"),
            mount("'stopped'"),
            mount("'error'"),
            mount("'deleted'"),
        ])
}

pub fn register() {
    css::inject(NAME, CSS);
    let mut d = Def::new().named(NAME);
    d.prop_str("id", "").tree(
        m("i")
            .class("ph ph-fill ph-circle")
            .bind("class", "('sbx-dot sbx-' + $store.jobs.sandboxTone(id))")
            .bind(
                "title",
                "('sandbox ' + id + ' — ' + $store.jobs.sandboxState(id))",
            )
            .bind(
                "aria-label",
                "('sandbox ' + id + ' — ' + $store.jobs.sandboxState(id))",
            ),
    );
    mjs::component(NAME, &d.finish());
}
