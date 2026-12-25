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
  display: flex; align-items: center; gap: 5px; width: 100%;
  border: 0; background: transparent; cursor: pointer;
  font: inherit; font-size: 10.5px; color: var(--gray-dim);
  text-transform: uppercase; letter-spacing: .04em;
  padding: 10px 8px 3px; text-align: left;
  white-space: nowrap;
}
:is(#sb, #home) .page-nav-group:hover { color: var(--fg); }
:is(#sb, #home) .page-nav-group .ph { font-size: 10px; line-height: 1; }
.page-nav-demo { width: min(320px, 100%); }
"#;

fn item(icon: &str, label: &str, section: &str, active: &str, primary: &str, open: &str) -> Node {
    m("button")
        .class("page-nav-item")
        .bind(
            "class",
            &format!("('page-nav-item' + ({active} == '{primary}' ? ' is-active' : ''))"),
        )
        .attr("type", "button")
        .attr("title", label)
        .on("click", &format!("$store.scope.go('{section}')"))
        .show(open)
        .kids(vec![Node::icon(icon), m("span").child(lit(label))])
}

fn group(label: &str, key: &str, field: &str) -> Node {
    m("button")
        .class("page-nav-group")
        .attr("type", "button")
        .attr("title", label)
        .bind("aria-expanded", &format!("($store.home.{field} ? 'true' : 'false')"))
        .on("click", &format!("$store.home.toggleNavGroup('{key}')"))
        .kids(vec![
            Node::icon_dyn(&format!("($store.home.{field} ? 'caret-down' : 'caret-right')")),
            m("span").child(lit(label)),
        ])
}

pub fn list() -> Vec<Node> {
    let inf = "$store.home.navInferenceOpen";
    let vcs = "$store.home.navVersionControlOpen";
    let automation = "$store.home.navAutomationOpen";
    let factory = "$store.home.navFactoryOpen";
    let global = "$store.home.navGlobalOpen";
    vec![
        group("Inference", "inference", "navInferenceOpen"),
        item("house", "Home", "home", "$store.home.primary", "home", inf),
        item("chat-circle", "Chats", "chats", "$store.home.primary", "chats", inf),
        item("robot", "Agents", "agents", "$store.home.primary", "agents", inf),
        item("cube", "Sandboxes", "sandboxes", "$store.home.primary", "sandboxes", inf),
        group("Version Control", "version-control", "navVersionControlOpen"),
        item("github-logo", "Repos", "repos", "$store.home.primary", "repos", vcs),
        item("git-fork", "Worktrees", "worktrees", "$store.home.primary", "worktrees", vcs),
        item("git-pull-request", "Pull Requests", "prs", "($store.home.primary == 'pr' ? 'prs' : $store.home.primary)", "prs", vcs),
        group("Automation", "automation", "navAutomationOpen"),
        item("tray", "Queues", "queues", "$store.home.primary", "inbox", automation),
        item("clock", "Crons", "crons", "$store.home.primary", "crons", automation),
        item("webhooks-logo", "Webhooks", "webhooks", "$store.home.primary", "webhooks", automation),
        item("briefcase", "Jobs", "jobs", "$store.home.primary", "jobs", automation),
        group("Factory", "factory", "navFactoryOpen"),
        item("blueprint", "Blueprint", "blueprint", "$store.home.primary", "blueprint", factory),
        item("fan", "Cycles", "cycles", "$store.home.primary", "runs", factory),
        item("hard-hat", "Workers", "workers", "$store.home.primary", "workers", factory),
        item("gavel", "Judges", "judges", "$store.home.primary", "judges", factory),
        item("lightbulb-filament", "Self-Improvement", "self-improvement", "$store.home.primary", "self-improvement", factory),
        item("flag-checkered", "Benchmarks", "benchmarks", "$store.home.primary", "benchmarks", factory),
        item("chart-donut", "Metrics", "metrics", "$store.home.primary", "metrics", factory),
        group("Global", "global", "navGlobalOpen"),
        item("chart-line", "Metrics", "global-metrics", "$store.home.primary", "global-metrics", global),
        item("plugs", "MCPs", "mcps", "$store.home.primary", "mcps", global),
    ]
}

pub fn demo() -> Node {
    m("div").class("page-nav-demo").kids(list())
}

pub fn register() {
    css::inject("page-nav", CSS);
}
