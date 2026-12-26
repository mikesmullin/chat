use rustex1_kit::h::{m, Node};

use crate::components::{action_menu, form_toolbar, notification_toggle, presence, session_state};
use crate::css;

pub const CSS: &str = r#"
:is(#sb, #home) .roster {
  display: flex; gap: 6px; align-items: center; flex-wrap: wrap;
  justify-content: flex-end;
  padding: 6px 10px; font-size: 11px;
}
:is(#sb, #home) .roster .roster-btn {
  width: 26px; height: 26px; padding: 0; border: 0; border-radius: 6px;
  display: inline-flex; align-items: center; justify-content: center;
  background: transparent; color: var(--muted); cursor: pointer; font-size: 16px;
}
:is(#sb, #home) .roster .roster-btn:hover { color: var(--text); background: var(--panel-2); }
:is(#sb, #home) .roster .roster-btn.is-on { color: var(--accent); background: var(--panel-2); }
:is(#sb, #home) .roster > :first-child { margin-right: auto; }
"#;

fn run_toggle(_st: &str, label: &str, icon: &str, on: &str, click: &str, show: &str) -> Node {
    m("button")
        .attr("type", "button")
        .attr("title", label)
        .attr("aria-label", label)
        .show(show)
        .bind("class", &format!("({on} ? 'roster-btn is-on' : 'roster-btn')"))
        .bind("aria-pressed", &format!("({on} ? 'true' : 'false')"))
        .on("click", click)
        .child(Node::icon(icon))
}

pub fn roster(st: &str) -> Node {
    m("div")
        .class("roster")
        .show(&format!("{st}.activeId"))
        .child(form_toolbar::tool("'Previous session'", "caret-left", &format!("{st}.prevSession()")))
        .child(run_toggle(
            st,
            "Toggle timeline",
            "chart-bar-horizontal",
            &format!("{st}.runTimeline"),
            &format!("{st}.toggleRunTimeline()"),
            &format!("{st}.runDetail.run"),
        ))
        .child(run_toggle(
            st,
            "Toggle pinned details",
            "paperclip",
            &format!("{st}.runTab"),
            &format!("{st}.toggleRunDetails()"),
            &format!("({st}.runDetail.run || {st}.runInfo.hasArtifacts)"),
        ))
        .child(notification_toggle::button(st))
        .child(
            presence::row(presence::cluster(st, &format!("{st}.presenceSeats"), 6.0, false, true)),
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
        .child(action_menu::menu(
            "'session-actions'",
            "right",
            m("button")
                .class("roster-btn")
                .attr("type", "button")
                .attr("title", "Session actions")
                .attr("aria-label", "Session actions")
                .child(Node::icon("dots-three-vertical")),
            vec![
                action_menu::item("'session-actions'", "New Chat", "", &format!("{st}.newSession()")),
                action_menu::item("'session-actions'", "Edit Session", "", &format!("{st}.editSession()")),
                action_menu::item("'session-actions'", "Copy to Clipboard", "", &format!("{st}.copySession()")),
                action_menu::item("'session-actions'", "Session Metrics", "", &format!("{st}.sessionMetrics()")),
                action_menu::item(
                    "'session-actions'",
                    "Judge Session",
                    "",
                    &format!("{st}.judgeSession()"),
                ),
            ],
        ))
        .child(form_toolbar::tool("'Next session'", "caret-right", &format!("{st}.nextSession()")))
}


pub fn register() {
    css::inject("roster", CSS);
}
