pub mod coordinate;
pub mod query;
pub mod tasks;
pub mod agent_tool;
pub mod bench;
pub mod defs;
pub mod grammar;
pub mod improve;
pub mod intake;
pub mod invariants;
pub mod metrics;
pub mod plan;
pub mod run;
pub mod registry;
pub mod judges;
pub mod store;
pub mod suggestions;
pub mod teams_yaml;
pub mod workers;

use serde_json::{json, Value};
use std::path::Path;

use crate::err::ApiError;

pub fn handle(
    root: &Path,
    method: &str,
    action: &str,
    query: &str,
    body: &Value,
    actor: Option<&str>,
) -> Result<(u16, Value), ApiError> {
    let pick = |key: &str| {
        let from_query = crate::factory::query::query_value(query, key);
        if from_query.is_empty() {
            body.get(key).and_then(Value::as_str).unwrap_or_default().to_string()
        } else {
            from_query
        }
    };
    let team = pick("team");
    let slug = pick("slug");
    let path = pick("path");
    // Mirror teams.yaml members into the cache and pick up definition trees on disk.
    let _ = crate::db::with(root, |c| crate::factory::teams_yaml::sync(c, root));
    crate::factory::registry::sync_from_disk(root);
    // Everything except creating a team and listing your teams is scoped to a
    // team you belong to — reads included, so a guessed slug is refused at the
    // handler rather than merely hidden in the UI.
    if method == "POST" && action == "validate" {
        let files: Vec<(String, String)> = body
            .get("files")
            .and_then(Value::as_array)
            .map(|a| {
                a.iter()
                    .filter_map(|f| Some((f.get("path")?.as_str()?.to_string(), f.get("content")?.as_str()?.to_string())))
                    .collect()
            })
            .unwrap_or_default();
        if files.is_empty() {
            return Err(ApiError::validation("validate needs files: [{path, content}]"));
        }
        let problems = invariants::check(&files);
        let checked: Vec<Value> = files.iter().map(|(p, _)| json!({ "path": p, "kind": grammar::classify(p).0 })).collect();
        return Ok((200, json!({ "valid": problems.is_empty(), "problems": store::problems_json(&problems), "files": checked })));
    }
    if method == "GET" && matches!(action, "run-detail" | "cycle-detail") {
        let session = crate::factory::query::query_value(query, "session");
        let factory = crate::db::with(root, |c| {
            c.query_row(
                "SELECT f.team_id, f.slug FROM session_factory sf JOIN factories f ON f.id = sf.factory_id  WHERE sf.session_id = ?1",
                [&session],
                |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)),
            )
            .ok()
        })?;
        let Some((team, slug)) = factory else {
            return Ok((200, json!({ "run": null, "factory": null })));
        };
        require_member(root, actor, &team)?;
        let mut detail = registry::run_detail(root, &team, &session)?;
        detail["factory"] = json!({ "team": team, "slug": slug });
        return Ok((200, detail));
    }
    if method == "POST" && action == "session-judge" {
        let session = body.get("session").and_then(Value::as_str).unwrap_or_default().to_string();
        let factory = crate::db::with(root, |c| {
            c.query_row(
                "SELECT f.team_id, f.slug FROM session_factory sf JOIN factories f ON f.id = sf.factory_id WHERE sf.session_id = ?1",
                [&session],
                |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)),
            )
            .ok()
        })?;
        let Some((team, slug)) = factory else {
            return Err(ApiError::validation("This session is not part of a factory, so no judge applies to it."));
        };
        require_member(root, actor, &team)?;
        return Ok((200, judges::judge_session(root, &team, &slug, &session)?));
    }
    if !matches!(action, "team-create" | "teams") {
        if team.is_empty() {
            // Only the unscoped factory listing may omit the team; it filters
            // to the caller's memberships instead of refusing outright.
            if action != "factories" {
                return Err(ApiError::validation("factory actions require a team"));
            }
        } else {
            require_member(root, actor, &team)?;
        }
    }
    if method == "GET" {
        let value = match action {
            "teams" => {
                let all = crate::factory::query::query_value(query, "all") == "1";
                let mine = crate::factory::query::query_value(query, "mine") != "0" && !all;
                let teams_yaml = store::list_teams(root);
                let teams = crate::db::with(root, |c| {
                    teams_yaml
                        .into_iter()
                        .filter(|t| {
                            if !mine {
                                return true;
                            }
                            let Some(user) = actor else { return true };
                            let id = t["id"].as_str().unwrap_or_default();
                            store::is_member(c, id, user)
                        })
                        .map(|mut t| {
                            let slug = t["slug"].as_str().unwrap_or_default().to_string();
                            let factories = store::list_factories(c, Some(&slug));
                            if let Some(obj) = t.as_object_mut() {
                                obj.insert("factories".into(), json!(factories));
                            }
                            t
                        })
                        .collect::<Vec<Value>>()
                })?;
                json!({ "teams": teams, "count": teams.len() })
            }
            "factories" => registry::list_matching(root, &team, actor, &crate::factory::query::query_value(query, "search"))?,
            "automations" => intake::list_automations(root, &defs::resolve(root, &team, &slug)?),
            "workers" => workers::list(&defs::resolve(root, &team, &slug)?),
            "webhook-deliveries" => intake::deliveries(root, &defs::resolve(root, &team, &slug)?, &crate::factory::query::query_value(query, "name")),
            "factory" => registry::get(root, &team, &slug)?,
            "factory-files" => registry::files(root, &team, &slug)?,
            "factory-file" => registry::read_file(root, &team, &slug, &path)?,
            "runs" | "cycles" => registry::runs(root, &team, &slug)?,
            "blueprint" => {
                let run = crate::factory::query::query_value(query, "run");
                let run = if run.is_empty() { None } else { Some(run.as_str()) };
                registry::blueprint_view(root, &team, &slug, run)?
            }
            "webhooks" => registry::list_webhooks(root, &team, &slug)?,
            "runners" => registry::runners(root, &team, &slug)?,
            "judges" => judges::list(root, &team, &slug)?,
            "benchmarks" => bench::list(root, &team, &slug)?,
            "metrics" => {
                let range = crate::factory::query::query_value(query, "range");
                let user = crate::factory::query::query_value(query, "user");
                let trigger = crate::factory::query::query_value(query, "trigger");
                metrics::summary(root, &team, &slug, &range, &user, &trigger)?
            }
            "benchmark" => {
                let mut name = crate::factory::query::query_value(query, "benchmark");
                if name.is_empty() {
                    name = crate::factory::query::query_value(query, "suite");
                }
                bench::detail(root, &team, &slug, &name)?
            }
            "suggestions" => {
                let status = crate::factory::query::query_value(query, "status");
                suggestions::list(root, &team, &slug, &status)?
            }
            "si-settings" => improve::settings_get(root, &team, &slug)?,
            "judge" => {
                let judge = crate::factory::query::query_value(query, "judge");
                let worker = crate::factory::query::query_value(query, "worker");
                judges::detail(root, &team, &slug, &judge, &worker)?
            }
            "team-members" => {
                let members = crate::db::with(root, |c| {
                    store::team_by_slug(root, &team)
                        .map(|t| store::members(c, t["id"].as_str().unwrap_or_default()))
                        .unwrap_or_default()
                })?;
                json!({ "members": members, "count": members.len() })
            }
            _ => {
                return Err(ApiError::not_found(
                    "not_found",
                    format!("unknown factory action '{action}'"),
                ))
            }
        };
        return Ok((200, value));
    }
    let value = match action {
        "team-create" => {
            let name = body
                .get("name")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_string();
            if name.is_empty() {
                return Err(ApiError::validation("team needs a name"));
            }
            let creator = actor.map(str::to_string);
            let team = crate::db::with(root, |c| -> Result<Value, ApiError> {
                let team = store::insert_team(root, c, &name).map_err(ApiError::internal)?;
                if let Some(user) = &creator {
                    let id = team["id"].as_str().unwrap_or_default().to_string();
                    store::add_member(c, &id, user, "admin").map_err(ApiError::internal)?;
                }
                Ok(team)
            })??;
            // Mirror the new team to the harness so both teams.yaml files agree.
            if let Some(user) = &creator {
                if let Err(e) = crate::harness::team_upsert(&name, user) {
                    eprintln!("factory: harness upsert team {name}: {e}");
                }
            }
            json!({ "team": team })
        }
        "member-add" | "member-remove" => {
            let user = body
                .get("user")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .trim()
                .to_string();
            if user.is_empty() {
                return Err(ApiError::validation("member needs a user"));
            }
            let user = canonical_user(&user)
                .ok_or_else(|| ApiError::validation(format!("no such user '{user}'")))?;
            let role = body
                .get("role")
                .and_then(Value::as_str)
                .unwrap_or("member")
                .to_string();
            crate::db::with(root, |c| -> Result<Value, ApiError> {
                let t = store::team_by_slug(root, &team)
                    .ok_or_else(|| ApiError::not_found("team_not_found", format!("team '{team}' not found")))?;
                let id = t["id"].as_str().unwrap_or_default().to_string();
                if action == "member-add" {
                    store::add_member(c, &id, &user, &role)?;
                } else {
                    store::remove_member(c, &id, &user)?;
                }
                Ok(json!({ "team": t, "members": store::members(c, &id) }))
            })??
        }
        "graph-state" => registry::graph_state(root, &team, &slug, Some(body.get("state").ok_or_else(|| ApiError::validation("graph state is required"))?))?,
        "factory-register" => registry::register(root, body)?,
        "factory-path" => registry::set_path(root, body)?,
        "factory-delete" => registry::remove(root, body)?,
        "factory-enable" => registry::set_enabled(root, body)?,
        "factory-file-write" => registry::write_file(root, body)?,
        "session-attach" => registry::attach(root, body)?,
        "suggestion-set" => {
            let id = body.get("id").and_then(Value::as_str).unwrap_or_default();
            let status = body.get("status").and_then(Value::as_str).unwrap_or_default();
            suggestions::review(root, &team, &slug, id, status)?
        }
        "benchmark-run" => {
            let mut name = body.get("benchmark").and_then(Value::as_str).unwrap_or_default();
            if name.is_empty() {
                name = body.get("suite").and_then(Value::as_str).unwrap_or_default();
            }
            bench::start(root, &team, &slug, name)?
        }
        "si-run" => improve::start(root, &team, &slug)?,
        "si-settings" => {
            let agent = body.get("agent").and_then(Value::as_str).unwrap_or_default();
            improve::settings_set(root, &team, &slug, agent)?
        }
        "si-cycle" => {
            let id = body.get("id").and_then(Value::as_str).unwrap_or_default();
            improve::cycle(root, &team, &slug, id)?
        }
        "judge-save" => judges::save(root, &team, &slug, body)?,
        "judge-backfill" => judges::backfill(root, &team, &slug, body)?,
        "judge-run" => {
            let actor_of = |k: &str| body.get(k).and_then(Value::as_str).unwrap_or_default().to_string();
            judges::judge(root, &team, &slug, &actor_of("judge"), &actor_of("session"))?
        }
        "run-start" | "cycle-start" => run::dispatch(root, &defs::resolve(root, &team, &slug)?, &run::Request::from_body(body, "manual", actor))?,
        "run-delete" | "cycle-delete" => run::delete(root, &team, &slug, body)?,
        "run-stop" | "cycle-stop" => run::stop(root, &team, &slug, body)?,
        "stage-retry" => {
            require_member(root, actor, &team)?;
            let by_id = body.get("runId").or_else(|| body.get("id")).and_then(Value::as_i64).unwrap_or(0);
            let by_session = body
                .get("session")
                .or_else(|| body.get("run"))
                .and_then(Value::as_str)
                .filter(|s| !s.is_empty())
                .and_then(|s| {
                    crate::db::with(root, |c| crate::jobs::store::run_for_session(c, s))
                        .ok()
                        .flatten()
                        .and_then(|r| r["id"].as_i64())
                })
                .unwrap_or(0);
            let run_id = if by_id > 0 { by_id } else { by_session };
            let stage = body.get("stage").and_then(Value::as_str).unwrap_or_default();
            coordinate::retry_stage(root, run_id, stage).map_err(ApiError::validation)?
        }
        "factory-commit" => registry::commit(root, body, actor.unwrap_or("chat"))?,
        "factory-discard" => registry::discard(root, body)?,
        "factory-file-delete" => registry::delete_file(root, body)?,
        "webhook-add" => intake::add_webhook(&defs::resolve(root, &team, &slug)?, body, actor.unwrap_or("chat"))?,
        "webhook-save" => intake::save_webhook(&defs::resolve(root, &team, &slug)?, body, actor.unwrap_or("chat"))?,
        "webhook-enable" => intake::set_webhook_enabled(
            &defs::resolve(root, &team, &slug)?,
            body.get("name").and_then(Value::as_str).unwrap_or_default(),
            body.get("enabled").and_then(Value::as_bool).unwrap_or(true),
            actor.unwrap_or("chat"),
        )?,
        "webhook-delete" => intake::delete_webhook(&defs::resolve(root, &team, &slug)?, body.get("name").and_then(Value::as_str).unwrap_or_default(), actor.unwrap_or("chat"))?,
        "automation-save" => intake::save_automation(root, &defs::resolve(root, &team, &slug)?, body, actor.unwrap_or("chat"))?,
        "automation-delete" => intake::remove_automation(root, &defs::resolve(root, &team, &slug)?, body.get("name").or_else(|| body.get("id")).and_then(Value::as_str).unwrap_or_default(), actor.unwrap_or("chat"))?,
        "automation-toggle" => intake::toggle_automation(
            root,
            &defs::resolve(root, &team, &slug)?,
            body.get("name").or_else(|| body.get("id")).and_then(Value::as_str).unwrap_or_default(),
            body.get("enabled").and_then(Value::as_bool).unwrap_or(true),
            actor.unwrap_or("chat"),
        )?,
        "automation-simulate" => intake::simulate(root, &defs::resolve(root, &team, &slug)?, body.get("name").or_else(|| body.get("id")).and_then(Value::as_str).unwrap_or_default(), body, actor.unwrap_or("chat"))?,
        "worker-save" => workers::save(&defs::resolve(root, &team, &slug)?, body, actor.unwrap_or("chat"))?,
        "worker-delete" => workers::delete(&defs::resolve(root, &team, &slug)?, body.get("name").and_then(Value::as_str).unwrap_or_default(), actor.unwrap_or("chat"))?,
        _ => {
            return Err(ApiError::not_found(
                "not_found",
                format!("unknown factory action '{action}'"),
            ))
        }
    };
    Ok((200, value))
}

pub fn suggests(
    root: &std::path::Path,
    team: &str,
    slug: &str,
    problem: &str,
    solution: &str,
    run_session: &str,
) -> Result<Value, ApiError> {
    crate::db::with(root, |c| -> Result<Value, ApiError> {
        let factory_id = store::factory_id(c, team, slug).ok_or_else(|| {
            ApiError::not_found("factory_not_found", format!("factory '{slug}' not found"))
        })?;
        suggestions::insert(c, &factory_id, problem, solution, run_session)
            .map_err(ApiError::validation)
    })?
}

/// Resolve a member reference — a user name or a numeric user id — to the
/// canonical name `team_members.user_id` stores and `require_member` compares.
fn canonical_user(raw: &str) -> Option<String> {
    let ident = crate::api::angela(0).state.store.identity();
    if let Some(user) = ident.user_by_name(raw) {
        return Some(user.name);
    }
    raw.parse::<i64>()
        .ok()
        .and_then(|id| ident.user_by_id(id))
        .map(|user| user.name)
}

fn require_member(root: &Path, actor: Option<&str>, team: &str) -> Result<(), ApiError> {
    let Some(user) = actor else { return Ok(()) };
    if team.is_empty() {
        return Err(ApiError::validation("factory actions require a team"));
    }
    let ok = crate::db::with(root, |c| store::is_member(c, team, user))?;
    if !ok {
        return Err(ApiError::new(
            403,
            "forbidden",
            format!("user '{user}' is not a member of team '{team}'"),
        ));
    }
    Ok(())
}
