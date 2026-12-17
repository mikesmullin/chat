use rustex1_kit::h::{m, Node};
use rustex1_kit::mjs;
use rustex1_kit::mjs::Def;

use crate::css;

pub const NAME: &str = "uiRunStateBadge";

pub const CSS: &str = r#"
.run-badge {
  display: inline-flex; align-items: center; justify-content: center;
  white-space: nowrap;
}
.run-badge .ph { font-size: 12px; line-height: 1; }
.run-badge.rs-queued, .run-badge.rs-pending { color: var(--gray-dim); }
.run-badge.rs-provisioning, .run-badge.rs-posting, .run-badge.rs-stopping { color: var(--mjs-yellow); }
.run-badge.rs-running { color: var(--accent-soft); }
.run-badge.rs-blocked { color: var(--pastel-amber, #f5d8a6); }
.run-badge.rs-success { color: var(--pastel-green, #22c55e); }
.run-badge.rs-failure, .run-badge.rs-aborted { color: var(--danger, #d9534f); }
.run-badge.rs-skipped { color: var(--gray-dim); opacity: .7; }
.run-badge-demo { display: flex; gap: 10px; flex-wrap: wrap; }
"#;

pub fn mount(state: &str) -> Node {
    Node::host(NAME, &[("state", state)])
}

pub fn demo() -> Node {
    m("div").class("run-badge-demo").kids(vec![
        mount("queued"),
        mount("provisioning"),
        mount("running"),
        mount("blocked"),
        mount("posting"),
        mount("success"),
        mount("failure"),
        mount("aborted"),
        mount("skipped"),
    ])
}

pub fn register() {
    css::inject(NAME, CSS);
    let mut d = Def::new().named(NAME);
    d.prop_str("state", "queued").tree(
        m("span")
            .bind("class", "('run-badge rs-' + (state || 'queued'))")
            .bind("title", "state")
            .kids(vec![
                m("i").class("ph").bind(
                    "class",
                    "'ph ' + ({queued:'ph-inbox',pending:'ph-circle',provisioning:'ph-cube',running:'ph-circle-notch',blocked:'ph-pause-circle',posting:'ph-paper-plane-tilt',stopping:'ph-stop-circle',success:'ph-seal-check',failure:'ph-x-circle',aborted:'ph-prohibit',skipped:'ph-minus-circle'}[state] || 'ph-question')",
                ),
            ]),
    );
    mjs::component(NAME, &d.finish());
}
