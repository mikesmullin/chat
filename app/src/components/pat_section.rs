use rustex1_kit::h::{lit, m, Node};

use crate::css;

pub const CSS: &str = r#"
:is(#sb, #home) .pats { display: flex; flex-direction: column; gap: 4px; }
:is(#sb, #home) .pats-head { display: flex; align-items: center; gap: 8px; padding: 0 4px 6px; }
:is(#sb, #home) .pats-title { flex: 1 1 auto; font-size: 13px; font-weight: 700; color: var(--fg); }
:is(#sb, #home) .pats-btn {
  display: inline-flex; align-items: center; gap: 5px;
  padding: 4px 10px; border: 1px solid var(--border); border-radius: 8px;
  background: var(--panel-2); color: var(--gray); font: inherit; font-size: 11.5px; cursor: pointer;
}
:is(#sb, #home) .pats-btn:hover { color: var(--fg); border-color: var(--accent); }
:is(#sb, #home) .pats-row {
  display: flex; align-items: center; gap: 10px;
  padding: 7px 8px; border-radius: 8px; font-size: 12.5px; color: var(--fg);
}
:is(#sb, #home) .pats-row:hover { background: var(--panel-2); }
:is(#sb, #home) .pats-row.is-revoked { opacity: .55; }
:is(#sb, #home) .pats-icon { color: var(--gray-dim); }
:is(#sb, #home) .pats-main { display: flex; flex-direction: column; gap: 1px; min-width: 0; }
:is(#sb, #home) .pats-alias { font-weight: 700; }
:is(#sb, #home) .pats-meta { font-size: 11px; color: var(--gray-dim); white-space: nowrap; }
:is(#sb, #home) .pats-chip {
  margin-left: auto; font-size: 10.5px; padding: 1px 7px; border-radius: 999px;
  border: 1px solid var(--border); color: var(--gray); white-space: nowrap;
}
:is(#sb, #home) .pats-del {
  margin-left: auto; display: inline-flex; align-items: center; justify-content: center;
  width: 24px; height: 22px; padding: 0; border: 0; border-radius: 6px;
  background: transparent; color: var(--gray-dim); cursor: pointer;
  opacity: 0; transition: opacity .12s;
}
:is(#sb, #home) .pats-row:hover .pats-del,
:is(#sb, #home) .pats-del:focus-visible { opacity: 1; }
:is(#sb, #home) .pats-del:hover { color: var(--danger, #d9534f); }
:is(#sb, #home) .pats-empty { margin: 0; font-size: 12px; color: var(--gray-dim); padding: 0 8px; }
:is(#sb, #home) .pats-error { margin: 0 4px; font-size: 11.5px; color: var(--danger, #d9534f); }
:is(#sb, #home) .pats-reveal {
  display: flex; flex-direction: column; gap: 7px;
  margin-top: 6px; padding: 11px 12px;
  border: 1px solid color-mix(in srgb, var(--pastel-amber, #f5d8a6) 45%, transparent);
  border-radius: 12px;
  background: color-mix(in srgb, var(--pastel-amber, #f5d8a6) 8%, transparent);
}
:is(#sb, #home) .pats-reveal-head {
  display: flex; align-items: center; gap: 6px;
  font-size: 11px; font-weight: 700; color: var(--pastel-amber, #f5d8a6);
  letter-spacing: .04em; text-transform: uppercase;
}
:is(#sb, #home) .pats-token-row { display: flex; align-items: center; gap: 6px; }
:is(#sb, #home) .pats-token {
  flex: 1 1 auto; min-width: 0;
  font-family: var(--mono, ui-monospace, monospace); font-size: 11.5px;
  color: var(--fg); background: var(--panel);
  border: 1px solid var(--border); border-radius: 6px;
  padding: 5px 7px; overflow: hidden; text-overflow: ellipsis; white-space: nowrap;
  user-select: all;
}
:is(#sb, #home) .pats-copy { flex: none; }
:is(#sb, #home) .pats-copy.is-copied { color: var(--pastel-green, var(--ok, #22c55e)); }
:is(#sb, #home) .pats-done { align-self: flex-end; }
.pats-overlay {
  position: fixed; inset: 0; z-index: 210;
  display: flex; align-items: center; justify-content: center;
  background: rgba(0, 0, 0, .62);
}
.pats-card {
  width: min(400px, calc(100vw - 32px));
  display: flex; flex-direction: column; gap: 9px;
  padding: 16px;
  border: 1px solid var(--border); border-radius: 12px;
  background: var(--panel);
  box-shadow: 0 18px 50px rgba(0, 0, 0, .55);
}
.pats-card-head { display: flex; align-items: center; gap: 8px; font: 600 13px/1.4 var(--sans); color: var(--text); }
.pats-card-head .ph { font-size: 16px; color: var(--accent); }
.pats-card-actions { display: flex; gap: 8px; justify-content: flex-end; padding-top: 5px; }
.pats-card-actions .pats-btn.primary { background: var(--accent); border-color: var(--accent); color: #fff; }
.pats-demo { width: min(560px, 100%); }
"#;

fn row(st: &str) -> Node {
    m("div")
        .class("pats-row")
        .bind(
            "class",
            "(p.revoked ? 'pats-row is-revoked' : 'pats-row')",
        )
        .kids(vec![
            m("i").class("ph ph-key pats-icon"),
            m("div").class("pats-main").kids(vec![
                m("span").class("pats-alias").text("p.alias"),
                m("span")
                    .class("pats-meta")
                    .text(
                        "('created ' + (p.createdAt || '').slice(0, 10) + ' · ' + (p.expiresAt ? 'expires ' + p.expiresAt.slice(0, 10) : 'never expires'))",
                    ),
            ]),
            m("span").class("pats-chip").show("p.revoked").child(lit("revoked")),
            m("button")
                .class("pats-del")
                .attr("type", "button")
                .attr("title", "Revoke this token")
                .attr("aria-label", "Revoke this token")
                .show("!p.revoked")
                .on("click", &format!("{st}.revokePat(p.id)"))
                .child(Node::icon("trash")),
        ])
}

fn reveal(st: &str) -> Node {
    m("div")
        .class("pats-reveal")
        .show(&format!("{st}.patToken"))
        .kids(vec![
            m("div").class("pats-reveal-head").kids(vec![
                Node::icon("key"),
                m("span").child(lit("copy it now — it is not shown again")),
            ]),
            m("div").class("pats-token-row").kids(vec![
                m("code")
                    .class("pats-token")
                    .text(&format!("{st}.patToken")),
                m("button")
                    .attr("type", "button")
                    .bind(
                        "class",
                        &format!("('pats-btn pats-copy' + ({st}.patCopied ? ' is-copied' : ''))"),
                    )
                    .bind("title", &format!("({st}.patCopied ? 'Copied' : 'Copy')"))
                    .on("click", &format!("{st}.copyPat()"))
                    .kids(vec![
                        Node::icon_dyn(&format!("({st}.patCopied ? 'check' : 'copy')")),
                        m("span").text(&format!("({st}.patCopied ? 'Copied' : 'Copy')")),
                    ]),
            ]),
            m("button")
                .class("pats-btn pats-done")
                .attr("type", "button")
                .on("click", &format!("{st}.dismissPat()"))
                .child(m("span").child(lit("Done"))),
        ])
}

fn form(st: &str) -> Node {
    m("div")
        .class("pats-overlay")
        .show(&format!("{st}.patFormOpen"))
        .attr("role", "dialog")
        .attr("aria-modal", "true")
        .on(
            "click",
            &format!("$event.target === $event.currentTarget && {st}.cancelPat()"),
        )
        .kids(vec![m("div").class("pats-card").kids(vec![
            m("div").class("pats-card-head").kids(vec![
                Node::icon("key"),
                m("span").child(lit("New personal access token")),
            ]),
            m("div").class("ae-field").kids(vec![
                m("label").class("ae-label").kids(vec![
                    m("span").child(lit("Alias")),
                    m("span").class("hint").child(lit("what this token is for")),
                ]),
                m("input")
                    .attr("type", "text")
                    .attr("placeholder", "factory")
                    .model(&format!("{st}.patAlias")),
            ]),
            m("div").class("ae-field").kids(vec![
                m("label").class("ae-label").kids(vec![
                    m("span").child(lit("Expires in weeks")),
                    m("span").class("hint").child(lit("0 = never")),
                ]),
                m("input")
                    .class("ae-num")
                    .attr("type", "number")
                    .attr("min", "0")
                    .attr("max", "520")
                    .attr("step", "1")
                    .attr("placeholder", "0")
                    .model(&format!("{st}.patWeeks")),
            ]),
            m("div").class("pats-card-actions").kids(vec![
                m("button")
                    .class("pats-btn")
                    .attr("type", "button")
                    .on("click", &format!("{st}.cancelPat()"))
                    .child(m("span").child(lit("Cancel"))),
                m("button")
                    .class("pats-btn primary")
                    .attr("type", "button")
                    .on("click", &format!("{st}.createPat()"))
                    .child(m("span").child(lit("Create"))),
            ]),
        ])])
}

pub fn parts(st: &str) -> Vec<Node> {
    vec![
        m("div")
            .class("pats")
            .init(&format!("{st}.loadPats()"))
            .kids(vec![
                m("div").class("pats-head").kids(vec![
                    m("span")
                        .class("pats-title")
                        .child(lit("Personal access tokens")),
                    m("button")
                        .class("pats-btn")
                        .attr("type", "button")
                        .on("click", &format!("{st}.newPat()"))
                        .kids(vec![Node::icon("plus"), m("span").child(lit("New token"))]),
                ]),
                m("p")
                    .class("pats-error")
                    .show(&format!("{st}.patError"))
                    .text(&format!("{st}.patError")),
                row(st).for_each(&format!("p in {st}.pats")).key("p.id"),
                m("p")
                    .class("pats-empty")
                    .show(&format!("{st}.pats.length === 0"))
                    .child(lit("No tokens yet.")),
                reveal(st),
            ]),
        form(st),
    ]
}

pub fn demo() -> Node {
    m("div")
        .class("pats-demo")
        .kids(parts(crate::components::samples::EXPR))
}

pub fn register() {
    css::inject("pat-section", CSS);
}
