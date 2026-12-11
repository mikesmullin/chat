use rustex1_kit::h::{m, Node};

use crate::components::{notification_toggle, presence, session_state};
use crate::css;

pub const CSS: &str = r#"
:is(#sb, #home) .roster {
  display: flex; gap: 6px; align-items: center; flex-wrap: wrap;
  justify-content: flex-end;
  padding: 6px 10px; font-size: 11px;
}
:is(#sb, #home) .roster .presence-seat:nth-child(n+7) { display: none; }
:is(#sb, #home) .roster .browser-toggle {
  width: 26px; height: 26px; padding: 0; border: 0; border-radius: 6px;
  display: inline-flex; align-items: center; justify-content: center;
  background: transparent; color: var(--muted); cursor: pointer;
}
:is(#sb, #home) .roster .browser-toggle:hover { color: var(--text); background: var(--panel-2); }
:is(#sb, #home) .roster .browser-toggle.is-on { color: var(--pastel-cyan); }
:is(#sb, #home) .roster .browser-toggle:focus-visible { outline: 2px solid var(--accent); outline-offset: 1px; }
:is(#sb, #home) .roster .browser-toggle .ph { font-size: 16px; }
:is(#sb, #home) .roster .roster-btn {
  width: 26px; height: 26px; padding: 0; border: 0; border-radius: 6px;
  display: inline-flex; align-items: center; justify-content: center;
  background: transparent; color: var(--muted); cursor: pointer; font-size: 16px;
}
:is(#sb, #home) .roster .roster-btn:hover { color: var(--text); background: var(--panel-2); }
:is(#sb, #home) .roster .roster-btn.is-on { color: var(--accent); background: var(--panel-2); }
"#;

fn run_toggle(st: &str, label: &str, icon: &str, on: &str, click: &str) -> Node {
    m("button")
        .attr("type", "button")
        .attr("title", label)
        .attr("aria-label", label)
        .show(&format!("{st}.runDetail.run"))
        .bind("class", &format!("({on} ? 'roster-btn is-on' : 'roster-btn')"))
        .bind("aria-pressed", &format!("({on} ? 'true' : 'false')"))
        .on("click", click)
        .child(Node::icon(icon))
}

pub fn roster(st: &str) -> Node {
    m("div")
        .class("roster")
        .show(&format!("{st}.activeId"))
        .child(
            m("button")
                .attr("type", "button")
                .attr("aria-label", "Toggle sandbox desktop")
                .bind("class", "($store.home.browserOpen ? 'browser-toggle is-on' : 'browser-toggle')")
                .bind("aria-pressed", &format!("($store.home.browserOpen ? 'true' : 'false')"))
                .bind("title", &format!("($store.home.browserOpen ? 'Hide sandbox desktop' : 'Show sandbox desktop')"))
                .on("click", "$store.home.toggleBrowser()")
                .child(Node::icon("desktop"))
                .show("$store.live.browserSandboxes.length > 0")
        )
        .child(run_toggle(
            st,
            "Toggle timeline",
            "chart-bar-horizontal",
            &format!("{st}.runTimeline"),
            &format!("{st}.toggleRunTimeline()"),
        ))
        .child(run_toggle(
            st,
            "Toggle pinned details",
            "sidebar-simple",
            &format!("{st}.runTab"),
            &format!("{st}.toggleRunDetails()"),
        ))
        .child(notification_toggle::button(st))
        .child(
            presence::row(
                presence::seats(vec![
                    presence::seat(
                        &presence::user_name(st),
                        &format!("'{}'", presence::USER_ICON),
                        &format!("'{}'", presence::USER_ACCENT),
                        "false",
                        &format!("({st}.activeOthers.length + 100)"),
                    ),
                    presence::seat(
                        "p.handle",
                        &format!("{st}.iconOf(p.handle)"),
                        &format!("{st}.accentOf(p.handle)"),
                        "!p.active",
                        "(100 - i)",
                    )
                    .for_each(&format!("(p, i) in {st}.activeOthers"))
                    .key("p.id"),
                    presence::more(&format!("{st}.activeOthers.length - 5")),
                ]),
            ),
        )
        .child(
            Node::host("uiPieRing", &[("color", "var(--accent)")])
                .bind(
                    "fraction",
                    &session_state::ctx_fraction(
                        &format!("{st}.totalTokens"),
                        &format!("{st}.session.contextWindow"),
                    ),
                )
                .bind(
                    "title",
                    &session_state::ctx_hint(
                        &format!("{st}.totalTokens"),
                        &format!("{st}.session.contextWindow"),
                    ),
                ),
        )
        .child(
            m("button")
                .class("roster-btn")
                .attr("type", "button")
                .attr("title", "Edit session")
                .attr("aria-label", "Edit session")
                .on("click", &format!("{st}.openSessionEditor()"))
                .child(Node::icon("pencil-simple")),
        )
}

pub fn register() {
    css::inject("roster", CSS);
}
