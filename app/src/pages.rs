use crate::css;
use rustex1_kit::h::{lit, m};
use rustex1_kit::{mjs, Runtime};
use rustex1_kit::mjs::Def;
use wasm_bindgen::prelude::*;

pub mod home;
pub mod storybook;

pub fn register(rt: &mut Runtime) {
    mjs::router_set_mode("path");
    // document.title is `{{title}} | Chat`; an empty route title (the home
    // route) falls back to the bare app name.
    mjs::router_set_title_format(|t: JsValue| match t.as_string() {
        Some(title) if !title.is_empty() => JsValue::from_str(&format!("{title} | Chat")),
        _ => JsValue::from_str("Chat"),
    });
    home::register();
    rt.route("/", "", |_params| {
        let mut d = Def::new().named("route /");
        d.tree(home::shell());
        d.finish()
    });
    rt.route("/home", "Home", |_params| {
        let mut d = Def::new().named("route /home");
        d.tree(home::shell());
        d.finish()
    });
    rt.route("/sessions", "Sessions", |_params| {
        let mut d = Def::new().named("route /sessions");
        d.tree(home::shell());
        d.finish()
    });
    rt.route("/sessions/:id", "Session", |_params| {
        let mut d = Def::new().named("route /sessions/:id");
        d.tree(home::shell());
        d.finish()
    });
    rt.route("/sessions/:id/edit", "Session Edit", |_params| {
        let mut d = Def::new().named("route /sessions/:id/edit");
        d.tree(home::shell());
        d.finish()
    });
    rt.route("/sessions/:id/metrics", "Session Metrics", |_params| {
        let mut d = Def::new().named("route /sessions/:id/metrics");
        d.tree(home::shell());
        d.finish()
    });
    rt.route("/sessions/group/:name", "Edit group", |_params| {
        let mut d = Def::new().named("route /sessions/group/:name");
        d.tree(home::shell());
        d.finish()
    });
    // Scoped permalinks: /team/:team/activity/:activity/<resource...>. The route
    // renders the shell; apply_uri syncs the store from the URL's scope and
    // dispatches the resource.
    let scoped = [
        ("/team/:team/activity/:activity/sessions", "Sessions"),
        ("/team/:team/activity/:activity/sessions/:id", "Session"),
        ("/team/:team/activity/:activity/sessions/:id/edit", "Session Edit"),
        ("/team/:team/activity/:activity/sessions/:id/metrics", "Session Metrics"),
        ("/team/:team/activity/:activity/sessions/group/:name", "Edit group"),
        ("/team/:team/activity/:activity/agents", "Agents"),
        ("/team/:team/activity/:activity/agents/:id", "Agent"),
        ("/team/:team/activity/:activity/sandboxes", "Sandboxes"),
        ("/team/:team/activity/:activity/sandboxes/:id", "Sandbox"),
        ("/team/:team/activity/:activity/repos", "Repos"),
        ("/team/:team/activity/:activity/repos/:id", "Repo"),
        ("/team/:team/activity/:activity/worktrees", "Worktrees"),
        ("/team/:team/activity/:activity/prs", "Pull Requests"),
        ("/team/:team/activity/:activity/prs/new", "New Pull Request"),
        ("/team/:team/activity/:activity/prs/new/:repo", "New Pull Request"),
        ("/team/:team/activity/:activity/prs/:repo/:number", "Pull Request"),
        ("/team/:team/activity/:activity/jobs", "Jobs"),
        ("/team/:team/activity/:activity/jobs/:id", "Job"),
        ("/team/:team/activity/:activity/inbox", "Inbox"),
        ("/team/:team/activity/:activity/inboxes", "Inboxes"),
        ("/team/:team/activity/:activity/queues", "Queues"),
        ("/team/:team/activity/:activity/queues/:id/items/:item", "Queue Item"),
        ("/team/:team/activity/:activity/queues/:id/new", "New Queue Item"),
        ("/team/:team/activity/:activity/queues/:id", "Queue Folder"),
        ("/team/:team/activity/:activity/mcps", "MCPs"),
        ("/team/:team/activity/:activity/settings", "Settings"),
        ("/team/:team/activity/:activity/automations", "Automations"),
        ("/team/:team/activity/:activity/crons", "Crons"),
        ("/team/:team/activity/:activity/crons/:id", "Cron"),
        ("/team/:team/activity/:activity/webhooks", "Webhooks"),
        ("/team/:team/activity/:activity/webhooks/:id", "Webhook"),
        ("/team/:team/activity/:activity/runs", "Runs"),
        ("/team/:team/activity/:activity/cycles", "Cycles"),
        ("/team/:team/activity/:activity/cycles/:id", "Cycle"),
        ("/team/:team/activity/:activity/cycles/:id/metrics", "Cycle Metrics"),
        ("/team/:team/activity/:activity/blueprint", "Blueprint"),
        ("/team/:team/activity/:activity/blueprint/:id", "Blueprint Run"),
        ("/team/:team/activity/:activity/workers", "Workers"),
        ("/team/:team/activity/:activity/workers/:id", "Worker"),
        ("/team/:team/activity/:activity/judges", "Judges"),
        ("/team/:team/activity/:activity/judges/:id", "Judge"),
        ("/team/:team/activity/:activity/judges/:id/:tab", "Judge"),
        ("/team/:team/activity/:activity/self-improvement", "Self-Improvement"),
        ("/team/:team/activity/:activity/benchmarks", "Benchmarks"),
        ("/team/:team/activity/:activity/benchmarks/:id", "Benchmark"),
        ("/team/:team/activity/:activity/metrics", "Metrics"),
        ("/team/:team/activity/:activity/metrics/:id", "Metrics"),
        ("/team/:team/activity/:activity/dashboard", "Metrics"),
        ("/team/:team/activity/:activity/dashboard/:id", "Metrics"),
    ];
    for (uri, title) in scoped {
        rt.route(uri, title, |_params| {
            let mut d = Def::new().named("route scoped");
            d.tree(home::shell());
            d.finish()
        });
    }
    rt.route("/runs/job/:id", "Job Run", |_params| {
        let mut d = Def::new().named("route /runs/job/:id");
        d.tree(home::shell());
        d.finish()
    });
    rt.route("/agents", "Agents", |_params| {
        let mut d = Def::new().named("route /agents");
        d.tree(home::shell());
        d.finish()
    });
    rt.route("/agents/:id", "Agent", |_params| {
        let mut d = Def::new().named("route /agents/:id");
        d.tree(home::shell());
        d.finish()
    });
    rt.route("/prs/new", "New Pull Request", |_params| {
        let mut d = Def::new().named("route /prs/new");
        d.tree(home::shell());
        d.finish()
    });
    rt.route("/prs/new/:repo", "New Pull Request", |_params| {
        let mut d = Def::new().named("route /prs/new/:repo");
        d.tree(home::shell());
        d.finish()
    });
    rt.route("/prs/:repo/:number", "Pull Request", |_params| {
        let mut d = Def::new().named("route /prs/:repo/:number");
        d.tree(home::shell());
        d.finish()
    });
    rt.route("/metrics", "Metrics", |_params| {
        let mut d = Def::new().named("route /metrics");
        d.tree(home::shell());
        d.finish()
    });
    rt.route("/settings", "Settings", |_params| {
        let mut d = Def::new().named("route /settings");
        d.tree(home::shell());
        d.finish()
    });

    storybook::register(rt);

    css::inject(
        "test",
        r#"#test {
  display: grid;
  place-items: center;
  min-height: 100vh;
  min-height: 100dvh;
  text-align: center;
  padding: 2rem;
}
#test h1 {
  font-size: 2.4rem;
  line-height: 1.2;
}
#test p {
  color: var(--muted);
  max-width: 34ch;
  line-height: 1.55;
  margin: 0 auto;
}
"#,
    );
    rt.route("/test", "Test", |_| {
        let mut d = Def::new().named("route /test");
        d.tree(
            m("div")
                .attr("id", "test")
                .class("test-page")
                .kids(vec![
                    m("h1").child(lit("Hello, World")),
                    m("p").child(lit(
                        "One tiny component. No stores, no fetches, no widgets. If this crashes on the Fire, it is the Rust + m-js + Chromium stack, not the heavy app.",
                    )),
                ]),
        );
        d.finish()
    });
}
