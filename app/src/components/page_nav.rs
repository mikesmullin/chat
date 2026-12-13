use rustex1_kit::h::{lit, m, Node};

use crate::css;

pub const CSS: &str = r#"
:is(#sb, #home) .page-nav { display: flex; flex-direction: column; gap: 2px; padding: 0 6px; }
:is(#sb, #home) .page-nav-item {
  display: flex; align-items: center; gap: 8px; width: 100%;
  padding: 7px 8px; border: 0; border-radius: 8px;
  background: transparent; color: var(--gray-dim);
  font: inherit; font-size: 13px; text-align: left; cursor: pointer;
}
:is(#sb, #home) .page-nav-item:hover { background: var(--panel-2); color: var(--fg); }
:is(#sb, #home) .page-nav-item.is-active { background: var(--panel-2); color: var(--fg); }
:is(#sb, #home) .page-nav-group {
  font-size: 10.5px; color: var(--gray-dim); text-transform: uppercase;
  letter-spacing: .04em; padding: 10px 8px 3px;
}
.page-nav-demo { width: min(320px, 100%); }
"#;

/// One rail item per page. The section name is the URL segment (warp's
/// vocabulary); `scope.go` maps it to the page that renders it and navigates.
fn item(icon: &str, label: &str, section: &str, active: &str, primary: &str) -> Node {
    m("button")
        .class("page-nav-item")
        .bind(
            "class",
            &format!("('page-nav-item' + ({active} == '{primary}' ? ' is-active' : ''))"),
        )
        .attr("type", "button")
        .on("click", &format!("$store.scope.go('{section}')"))
        .kids(vec![Node::icon(icon), m("span").child(lit(label))])
}

pub fn list() -> Vec<Node> {
    vec![
        m("div").class("page-nav-group").child(lit("Factory")),
        item("play", "Runs", "runs", "$store.home.primary", "runs"),
        item("blueprint", "Blueprint", "blueprint", "$store.home.primary", "blueprint"),
        item("robot", "Workers", "workers", "$store.home.primary", "workers"),
        item("lightning", "Automations", "automations", "$store.home.primary", "automations"),
        item("check-circle", "Scorers", "scorers", "$store.home.primary", "scorers"),
        item(
            "arrows-clockwise",
            "Self-improvement",
            "self-improvement",
            "$store.home.primary",
            "self-improvement",
        ),
        item("chart-bar", "Benchmarks", "benchmarks", "$store.home.primary", "benchmarks"),
        item("gauge", "Metrics", "dashboard", "$store.home.primary", "metrics"),
        item("file-text", "Factory", "definition", "$store.home.primary", "definition"),
        m("div").class("page-nav-group").child(lit("Harness")),
        item("chat-circle", "Chat", "chats", "$store.home.primary", "chats"),
        item("robot", "Agents", "agents", "$store.home.primary", "agents"),
        item("cube", "Sandboxes", "sandboxes", "$store.home.primary", "sandboxes"),
        item("github-logo", "Repos", "repos", "$store.home.primary", "repos"),
        item("git-fork", "Worktrees", "worktrees", "$store.home.primary", "worktrees"),
        item("git-pull-request", "Pull Requests", "prs", "($store.home.primary == 'pr' ? 'prs' : $store.home.primary)", "prs"),
        item("path", "Pipelines", "pipelines", "$store.home.primary", "pipelines"),
        item("wrench", "Jobs", "jobs", "$store.home.primary", "jobs"),
        item("tray", "Inbox", "inbox", "$store.home.primary", "inbox"),
        item("plugs", "MCPs", "mcps", "$store.home.primary", "mcps"),
    ]
}

pub fn demo() -> Node {
    m("div").class("page-nav-demo").kids(list())
}

pub fn register() {
    css::inject("page-nav", CSS);
}
