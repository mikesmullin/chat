use rustex1_kit::h::{lit, m, Node};

use crate::css;

pub const CSS: &str = r#"
:is(#sb, #home) .rl { display: flex; flex-direction: column; gap: 8px; }
:is(#sb, #home) .rl-head { display: flex; align-items: baseline; gap: 8px; padding: 0 4px; }
:is(#sb, #home) .rl-title { flex: 1 1 auto; font-size: 13px; font-weight: 700; color: var(--fg); }
:is(#sb, #home) .rl-count { font-size: 11px; color: var(--gray-dim); }
:is(#sb, #home) .rl-note { font-size: 10.5px; color: var(--gray-dim); padding: 0 4px; }
:is(#sb, #home) .rl-row {
  display: grid; grid-template-columns: minmax(0, 1.1fr) minmax(0, 1fr) minmax(0, 1.6fr);
  gap: 10px; align-items: baseline; padding: 6px 8px; border-radius: 8px;
  border: 1px solid var(--border); background: var(--panel-2); font-size: 11.5px;
}
:is(#sb, #home) .rl-name { font-weight: 700; color: var(--fg); }
:is(#sb, #home) .rl-image {
  font-family: var(--mono, ui-monospace, monospace); font-size: 11px; color: var(--accent);
}
:is(#sb, #home) .rl-desc { color: var(--gray-dim); min-width: 0; }
:is(#sb, #home) .rl-shape { font-size: 10.5px; color: var(--gray-dim); }
:is(#sb, #home) .rl-empty { font-size: 11.5px; color: var(--gray-dim); padding: 0 4px; }
"#;

/// The definition's **runners** — sandbox classes a stage's run is instantiated
/// from. Each names the container image; running a stage creates an instance.
pub fn parts(st: &str, field: &str) -> Vec<Node> {
    let r = format!("{st}.{field}");
    vec![
        m("div").class("rl-head").kids(vec![
            m("span").class("rl-title").child(lit("Runners")),
            m("span").class("rl-count").text(&format!("'' + {r}.length")),
        ]),
        m("p")
            .class("rl-note")
            .child(lit("Classes from runners/*.yaml — running a stage instantiates a sandbox from one.")),
        m("div").show(&format!("{r}.length > 0")).kids(vec![m("div")
            .class("rl-row")
            .for_each(&format!("x in {r}"))
            .key("x.name")
            .kids(vec![
                m("span").class("rl-name").text("x.name"),
                m("span").class("rl-image").attr("title", "container image").text("x.image"),
                m("span").class("rl-desc").attr("title", "x.description").text("x.description"),
            ])
            .kids(vec![m("span")
                .class("rl-shape")
                .bind(
                    "style",
                    "'grid-column: 1 / -1'",
                )
                .show("x.shape && x.shape.vcpus")
                .text("'shape: ' + x.shape.vcpus + ' vCPU · ' + x.shape.memoryGb + ' GB'")])]),
        m("p")
            .class("rl-empty")
            .show(&format!("{r}.length === 0"))
            .child(lit("No runners in this factory's definition.")),
    ]
}

pub fn demo() -> Node {
    m("div")
        .class("rl")
        .kids(parts(crate::components::samples::EXPR, "runnersSample"))
}

pub fn register() {
    css::inject("runners-list", CSS);
}
