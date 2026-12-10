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

    // The scoped shell. `:section` is warp's section name (`dashboard`, `runs`,
    // `blueprint`, `workers`, `automations`, `scorers`, `self-improvement`,
    // `benchmarks`, `definition`, `webhooks`); the scope store maps it to the
    // page that renders it, and seeds team/factory before the loaders run.
    rt.route("/factory/:team/:section", "Factory", |params| {
        let team = rustex1_kit::js::get_str(&params, "team");
        let section = rustex1_kit::js::get_str(&params, "section");
        let seed = format!("$store.scope.route('{team}', '{section}'); ");
        let mut d = Def::new().named("route /factory");
        d.tree(home::shell_with(&seed));
        d.finish()
    });

    rt.route("/runs", "Runs", |_params| {
        let mut d = Def::new().named("route /runs");
        d.tree(home::shell_with("$store.home.setPrimary('runs'); "));
        d.finish()
    });

    // A run *is* a session: `/runs/<id>` is the transcript page. The session id
    // in the path is what `permalink` restores, so the route itself only has to
    // render chat.
    // A pipeline run's page. Distinct from `/runs/<session>`: a job run is the
    // container above its stage sessions, not one of them.
    rt.route("/runs/job/:id", "Run", |params| {
        let id = rustex1_kit::js::get_str(&params, "id");
        let mut d = Def::new().named("route /runs/job");
        d.tree(home::shell_with(&format!("$store.jobs.openRun('{id}'); ")));
        d.finish()
    });

    rt.route("/runs/:id", "Run", |_params| {
        let mut d = Def::new().named("route /runs/:id");
        d.tree(home::shell_with("$store.home.setPrimary(''); "));
        d.finish()
    });

    rt.route("/settings", "Settings", |_params| {
        let mut d = Def::new().named("route /settings");
        d.tree(home::shell_with("$store.settings.openPanel(); "));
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
