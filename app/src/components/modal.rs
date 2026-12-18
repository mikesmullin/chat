use rustex1_kit::h::{lit, m, Node};

use crate::css;

pub const CSS: &str = r#"
.md-overlay {
  position: fixed; inset: 0; z-index: 210; display: flex; align-items: center; justify-content: center;
  padding: 16px; background: rgba(0, 0, 0, .62);
}
.md-card {
  width: min(var(--md-w, 440px), 100%); max-height: calc(100vh - 32px); overflow: auto;
  display: flex; flex-direction: column; gap: 14px; padding: 18px;
  border: 1px solid var(--border); border-radius: 12px; background: var(--panel);
  box-shadow: 0 18px 50px rgba(0, 0, 0, .55);
}
.md-head { display: flex; align-items: center; gap: 8px; }
.md-title { flex: 1 1 auto; margin: 0; font: 600 14px/1.4 var(--sans); color: var(--text); }
.md-close { border: 0; border-radius: 6px; padding: 3px; background: transparent; color: var(--muted); font-size: 16px; cursor: pointer; }
.md-close:hover { background: var(--panel-2); color: var(--text); }
.md-body { display: flex; flex-direction: column; gap: 14px; min-width: 0; }
.md-actions { display: flex; justify-content: flex-end; gap: 8px; }
.md-btn {
  display: inline-flex; align-items: center; gap: 6px; padding: 6px 14px; border: 1px solid var(--border); border-radius: 8px;
  background: var(--panel-2); color: var(--text); font: 500 12px/1.4 var(--sans); cursor: pointer;
}
.md-btn:hover { border-color: var(--accent); }
.md-btn.primary { background: var(--accent); border-color: var(--accent); color: #fff; }
.md-btn[disabled] { opacity: .45; cursor: default; border-color: var(--border); }
.md-btn.primary[disabled] { background: var(--accent); border-color: var(--accent); }
.md-error { margin: 0; font: 400 12px/1.4 var(--sans); color: var(--err); }
"#;

pub fn dialog(show: &str, title: &str, close: &str, body: Vec<Node>, actions: Vec<Node>) -> Node {
    m("div")
        .class("md-overlay")
        .show(show)
        .on("click", close)
        .kids(vec![m("div")
            .class("md-card")
            .attr("role", "dialog")
            .attr("aria-modal", "true")
            .attr("aria-label", title)
            .on("click.stop", "0")
            .kids(vec![
                m("div").class("md-head").kids(vec![
                    m("h2").class("md-title").child(lit(title)),
                    m("button")
                        .class("md-close")
                        .attr("type", "button")
                        .attr("aria-label", "Close")
                        .on("click", close)
                        .child(Node::icon("x")),
                ]),
                m("div").class("md-body").kids(body),
                m("div").class("md-actions").kids(actions),
            ])])
}

pub fn button(label_expr: &str, click: &str, primary: bool, disabled: &str) -> Node {
    m("button")
        .bind("class", if primary { "'md-btn primary'" } else { "'md-btn'" })
        .attr("type", "button")
        .bind("disabled", disabled)
        .on("click", click)
        .text(label_expr)
}

pub fn demo() -> Node {
    let key = "'modal-demo'";
    let open = format!("$store.dropdown.open === {key}");
    let close = format!("$store.dropdown.closeIf({key})");
    m("div").kids(vec![
        m("button")
            .class("md-btn")
            .attr("type", "button")
            .on("click", &format!("$store.dropdown.toggle({key})"))
            .child(lit("Open the dialog")),
        dialog(
            &open,
            "Judge past runs",
            &close,
            vec![m("p").class("md-error").child(lit("Dialog body goes here."))],
            vec![button("'Cancel'", &close, false, "false"), button("'Confirm'", &close, true, "false")],
        ),
    ])
}

pub fn register() {
    css::inject("modal", CSS);
}
