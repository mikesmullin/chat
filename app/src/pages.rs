use crate::css;
use rustex1_kit::h::{lit, m};
use rustex1_kit::{mjs, Runtime};
use rustex1_kit::mjs::Def;

pub mod home;
pub mod storybook;

pub fn register(rt: &mut Runtime) {
    mjs::router_set_mode("path");
    home::register();
    rt.route("/", "Chat", |_params| {
        let mut d = Def::new().named("route /");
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
    rt.route("/sessions/group/:name", "Edit group", |_params| {
        let mut d = Def::new().named("route /sessions/group/:name");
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
