mod api;
mod ask;
mod assistant_text;
mod aigw;
mod auth;
mod automations;
mod db;
mod err;
mod events;
mod firewall;
mod hostgit;
mod inbox;
mod jobs;
mod mcp;
mod pats;
mod sbox;
mod tool_acl;
mod toolfns;
mod vcs;

use rustex1_devserver::{args_to_config, Config, Server};

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let root = std::env::current_dir().expect("current dir");
    let (config, rebuild) = args_to_config(&args, Config::discover(&root));

    const MCP_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(20);

    let factory = std::env::var("FACTORY")
        .ok()
        .map(|u| u.trim().to_string())
        .filter(|u| !u.is_empty())
        .and_then(|url| match angela::mcp::connect_http("factory", &url, MCP_TIMEOUT) {
            Ok(server) => {
                eprintln!(
                    "FACTORY MCP connected ({url}): tools={:?}",
                    server.tools.iter().map(|t| t.name.as_str()).collect::<Vec<_>>()
                );
                Some(server)
            }
            Err(e) => {
                eprintln!("FACTORY MCP connect failed ({url}): {e}");
                None
            }
        });

    angela::chat_tools::set_extra_tools(std::sync::Arc::new(
        move |agent: &mut agl::agent::Agent, gate: &angela::chat_tools::Gate| {
            crate::vcs::agent_tool::register(agent, gate);
            crate::inbox::agent_tool::register(agent, gate);
            let allow = gate.allow_text.clone();
            if crate::tool_acl::extra_included(&allow, crate::ask::TOOL_ASK) {
                crate::ask::register(agent, gate);
            }
            for name in [
                crate::vcs::agent_tool::TOOL_VCS_OPEN_PR,
                crate::vcs::agent_tool::TOOL_VCS_PR_DETACH,
                crate::inbox::agent_tool::TOOL_INBOX_ADD,
                crate::inbox::agent_tool::TOOL_INBOX_TRANSIT,
            ] {
                if !crate::tool_acl::extra_included(&allow, name) {
                    agent.tools.remove(name);
                }
            }
            if let Some(server) = &factory {
                for tool in &server.tools {
                    if !crate::tool_acl::extra_included(&allow, &tool.name) {
                        continue;
                    }
                    let server = std::sync::Arc::clone(server);
                    let call_name = tool.name.clone();
                    let stop = std::sync::Arc::clone(&gate.stop);
                    let session_id = gate.session.clone();
                    // Factory's MCP tools take a `session` argument the agent
                    // should not have to supply: hide it from the schema the
                    // model sees and inject the current session at call time.
                    let mut schema = tool.input_schema.clone();
                    if let Some(obj) = schema.as_object_mut() {
                        if let Some(props) = obj.get_mut("properties").and_then(|v| v.as_object_mut()) {
                            props.remove("session");
                        }
                        if let Some(req) = obj.get_mut("required").and_then(|v| v.as_array_mut()) {
                            req.retain(|v| v.as_str() != Some("session"));
                        }
                    }
                    let _ = angela::chat_tools::gate_tool(
                        agent,
                        &tool.name,
                        &tool.description,
                        &schema,
                        gate,
                        Box::new(move |args: &serde_json::Value| {
                            let mut args = args.clone();
                            if let Some(obj) = args.as_object_mut() {
                                obj.entry("session")
                                    .or_insert_with(|| serde_json::Value::String(session_id.clone()));
                            }
                            server.call_tool_cancellable(&call_name, &args, MCP_TIMEOUT, &stop)
                        }),
                    );
                }
            }
        },
    ));

    if let Err(e) = db::migrate(&api::project_root()) {
        eprintln!("chat schema migration failed: {e}");
        std::process::exit(1);
    }
    hostgit::import_legacy_registry(&api::project_root());

    hostgit::sweep(&api::project_root());
    jobs::scheduler::ensure_scheduled(&api::project_root());
    jobs::scheduler::start(&api::project_root());
    jobs::orchestrator::start(&api::project_root());
    inbox::pump::start(&api::project_root());

    let _ = api::angela(config.port);
    automations::recover_queue();
    let perimeter = std::sync::Arc::new(auth::Perimeter::load(&root));
    auth::init(std::sync::Arc::clone(&perimeter));
    let mut server = Server::new(config)
        .gate(perimeter.gate())
        .raw("/api/", api::handle_api)
        .raw("/media/", api::handle_api)
        .raw("/mcp", mcp::handle)
        .on_start(|state| {
            events::start(state);
            automations::start();
        });
    if rebuild {
        server = server.rebuild_on_start();
    }
    server.run();
}
