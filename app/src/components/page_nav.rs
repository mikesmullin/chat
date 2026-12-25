use rustex1_kit::h::{lit, m, Node};

use crate::css;

pub const CSS: &str = r#"
:is(#sb, #home) .page-nav { display: flex; flex-direction: column; gap: 2px; padding: 0 6px; }
:is(#sb, #home) .page-nav-item {
  display: flex; align-items: center; gap: 8px; width: 100%;
  padding: 7px 8px; border: 0; border-radius: 8px;
  background: transparent; color: var(--gray-dim);
  font: inherit; font-size: 13px; text-align: left; cursor: pointer;
  white-space: nowrap; overflow: hidden; text-overflow: ellipsis;
}
:is(#sb, #home) .page-nav-item > span {
  min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap;
}
:is(#sb, #home) .page-nav-item:hover { background: var(--panel-2); color: var(--fg); }
:is(#sb, #home) .page-nav-item.is-active { background: var(--panel-2); color: var(--fg); }
:is(#sb, #home) .page-nav-group {
  font-size: 10.5px; color: var(--gray-dim); text-transform: uppercase;
  letter-spacing: .04em; padding: 10px 8px 3px;
}
.page-nav-demo { width: min(320px, 100%); }
"#;

fn item(icon: &str, label: &str, section: &str, active: &str, primary: &str) -> Node {
    m("button")
        .class("page-nav-item")
        .bind(
            "class",
            &format!("('page-nav-item' + ({active} == '{primary}' ? ' is-active' : ''))"),
        )
        .attr("type", "button")
        .attr("title", label)
        .on("click", &format!("$store.scope.go('{section}')"))
        .kids(vec![Node::icon(icon), m("span").child(lit(label))])
}

pub fn list() -> Vec<Node> {
    vec![
        m("div").class("page-nav-group").child(lit("Inference")),
        item("house", "Home", "home", "$store.home.primary", "home"),
        item("chat-circle", "Chats", "chats", "$store.home.primary", "chats"),
        item("robot", "Agents", "agents", "$store.home.primary", "agents"),
        item("cube", "Sandboxes", "sandboxes", "$store.home.primary", "sandboxes"),
        m("div").class("page-nav-group").child(lit("Version Control")),
        item("github-logo", "Repos", "repos", "$store.home.primary", "repos"),
        item("git-fork", "Worktrees", "worktrees", "$store.home.primary", "worktrees"),
        item("git-pull-request", "Pull Requests", "prs", "($store.home.primary == 'pr' ? 'prs' : $store.home.primary)", "prs"),
        m("div").class("page-nav-group").child(lit("Automation")),
        item("tray", "Queues", "queues", "$store.home.primary", "inbox"),
        item("clock", "Crons", "crons", "$store.home.primary", "crons"),
        item("webhooks-logo", "Webhooks", "webhooks", "$store.home.primary", "webhooks"),
        item("briefcase", "Jobs", "jobs", "$store.home.primary", "jobs"),
        m("div").class("page-nav-group").child(lit("Factory")),
        item("blueprint", "Blueprint", "blueprint", "$store.home.primary", "blueprint"),
        item("fan", "Cycles", "cycles", "$store.home.primary", "runs"),
        item("hard-hat", "Workers", "workers", "$store.home.primary", "workers"),
        item("gavel", "Judges", "judges", "$store.home.primary", "judges"),
        item("lightbulb-filament", "Self-Improvement", "self-improvement", "$store.home.primary", "self-improvement"),
        item("flag-checkered", "Benchmarks", "benchmarks", "$store.home.primary", "benchmarks"),
        item("chart-donut", "Metrics", "metrics", "$store.home.primary", "metrics"),
        m("div").class("page-nav-group").child(lit("Global")),
        item("plugs", "MCPs", "mcps", "$store.home.primary", "mcps"),
    ]
}

pub fn demo() -> Node {
    m("div").class("page-nav-demo").kids(list())
}

pub fn register() {
    css::inject("page-nav", CSS);
}
