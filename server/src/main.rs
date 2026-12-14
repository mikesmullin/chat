mod api;
mod ask;
mod assistant_text;
mod aigw;
mod auth;
mod automations;
mod db;
mod err;
mod events;
mod factory;
mod firewall;
mod harness;
mod jobs;
mod mcp;
mod pats;
mod toolfns;

use rustex1_devserver::{args_to_config, Config, Server};

/// Clicking a run should land on its chat session, which lives in harness.
/// Redirect /sessions/<id> here to {CHAT}/sessions/<id>.
fn session_redirect(
    _state: &std::sync::Arc<rustex1_devserver::State>,
    req: &rustex1_devserver::Request,
    out: &mut rustex1_devserver::Stream<'_>,
) {
    let base = std::env::var("CHAT").unwrap_or_default();
    let base = base.trim().trim_end_matches('/').to_string();
    let rest = req.path.trim_start_matches("/sessions/").trim_matches('/');
    if !base.is_empty() && !rest.is_empty() {
        let loc = format!("{base}/sessions/{rest}");
        let _ = out.start(302, &[("location", loc.as_str())]);
        let _ = out.finish();
    } else {
        let _ = out.json(404, &serde_json::json!({ "error": "no harness (CHAT) configured" }));
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let root = std::env::current_dir().expect("current dir");
    let (config, rebuild) = args_to_config(&args, Config::discover(&root));

    angela::chat_tools::set_extra_tools(std::sync::Arc::new(
        |agent: &mut agl::agent::Agent, gate: &angela::chat_tools::Gate| {
            crate::factory::tasks::register(agent, gate);
            crate::factory::agent_tool::register(agent, gate);
        },
    ));

    if let Err(e) = db::migrate(&api::project_root()) {
        eprintln!("chat schema migration failed: {e}");
        std::process::exit(1);
    }
    jobs::scheduler::ensure_scheduled(&api::project_root());
    jobs::scheduler::start(&api::project_root());
    jobs::orchestrator::start(&api::project_root());
    factory::scorers::start(&api::project_root());

    let _ = api::angela(config.port);
    db::normalize_team_members(&api::project_root());
    automations::recover_queue();
    let perimeter = std::sync::Arc::new(auth::Perimeter::load(&root));
    auth::init(std::sync::Arc::clone(&perimeter));
    let mut server = Server::new(config)
        .gate(perimeter.gate())
        .raw("/api/", api::handle_api)
        .raw("/media/", api::handle_api)
        .raw("/wh/", api::handle_api)
        .raw("/mcp", mcp::handle)
        .raw("/sessions/", session_redirect)
        .on_start(|state| {
            events::start(state);
            automations::start();
            factory::run::install_agent_resolver();
            std::thread::spawn(|| {
                factory::run::prune_orphans(&api::project_root());
                factory::run::backfill_sessions(&api::project_root());
            });
            factory::intake::start(&api::project_root());
        });
    if rebuild {
        server = server.rebuild_on_start();
    }
    server.run();
}
