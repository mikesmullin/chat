pub mod agent_tool;
pub mod bench;
pub mod grammar;
pub mod improve;
pub mod metrics;
pub mod registry;
pub mod scorers;
pub mod store;
pub mod suggestions;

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
        let from_query = crate::vcs::query_value(query, key);
        if from_query.is_empty() {
            body.get(key).and_then(Value::as_str).unwrap_or_default().to_string()
        } else {
            from_query
        }
    };
    let team = pick("team");
    let slug = pick("slug");
    let path = pick("path");
    // Everything except creating a team and listing your teams is scoped to a
    // team you belong to — reads included, so a guessed slug is refused at the
    // handler rather than merely hidden in the UI.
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
                let all = crate::vcs::query_value(query, "all") == "1";
                let mine = crate::vcs::query_value(query, "mine") != "0" && !all;
                let teams = crate::db::with(root, |c| {
                    store::list_teams(c)
                        .into_iter()
                        .filter(|t| {
                            if !mine {
                                return true;
                            }
                            let Some(user) = actor else { return true };
                            let id = t["id"].as_str().unwrap_or_default();
                            store::members(c, id).iter().any(|m| m["user"].as_str() == Some(user))
                        })
                        .map(|mut t| {
                            let id = t["id"].as_str().unwrap_or_default().to_string();
                            let slug = t["slug"].as_str().unwrap_or_default().to_string();
                            let factories = store::list_factories(c, Some(&slug));
                            if let Some(obj) = t.as_object_mut() {
                                obj.insert("factories".into(), json!(factories));
                            }
                            let _ = id;
                            t
                        })
                        .collect::<Vec<Value>>()
                })?;
                json!({ "teams": teams, "count": teams.len() })
            }
            "factories" => registry::list(root, &team, actor)?,
            "factory" => registry::get(root, &team, &slug)?,
            "factory-files" => registry::files(root, &team, &slug)?,
            "factory-file" => registry::read_file(root, &team, &slug, &path)?,
            "runs" => registry::runs(root, &team, &slug)?,
            "blueprint" => registry::blueprint(root, &team, &slug)?,
            "webhooks" => registry::list_webhooks(root, &team, &slug)?,
            "runners" => registry::runners(root, &team, &slug)?,
            "scorers" => scorers::list(root, &team, &slug)?,
            "benchmarks" => bench::list(root, &team, &slug)?,
            "metrics" => {
                let range = crate::vcs::query_value(query, "range");
                metrics::summary(root, &team, &slug, &range)?
            }
            "benchmark" => {
                let suite = crate::vcs::query_value(query, "suite");
                bench::detail(root, &team, &slug, &suite)?
            }
            "suggestions" => {
                let status = crate::vcs::query_value(query, "status");
                suggestions::list(root, &team, &slug, &status)?
            }
            "scorer" => {
                let scorer = crate::vcs::query_value(query, "scorer");
                scorers::detail(root, &team, &slug, &scorer)?
            }
            "team-members" => {
                let members = crate::db::with(root, |c| {
                    store::team_by_slug(c, &team)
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
            let slug = body
                .get("slug")
                .and_then(Value::as_str)
                .map(str::to_string)
                .unwrap_or_else(|| store::slugify(&name));
            let creator = actor.map(str::to_string);
            let team = crate::db::with(root, |c| -> Result<Value, ApiError> {
                let team = store::insert_team(c, &name, &slug)?;
                if let Some(user) = &creator {
                    let id = team["id"].as_str().unwrap_or_default().to_string();
                    store::add_member(c, &id, user, "admin")?;
                }
                Ok(team)
            })??;
            json!({ "team": team })
        }
        "member-add" | "member-remove" => {
            let user = body
                .get("user")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_string();
            if user.is_empty() {
                return Err(ApiError::validation("member needs a user"));
            }
            let role = body
                .get("role")
                .and_then(Value::as_str)
                .unwrap_or("member")
                .to_string();
            crate::db::with(root, |c| -> Result<Value, ApiError> {
                let t = store::team_by_slug(c, &team)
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
            let suite = body.get("suite").and_then(Value::as_str).unwrap_or_default();
            bench::start(root, &team, &slug, suite)?
        }
        "si-run" => {
            let scorer = body.get("scorer").and_then(Value::as_str).unwrap_or_default();
            let agent = body.get("agent").and_then(Value::as_str).unwrap_or_default();
            improve::start(root, &team, &slug, scorer, agent)?
        }
        "scorer-run" => {
            let actor_of = |k: &str| body.get(k).and_then(Value::as_str).unwrap_or_default().to_string();
            scorers::score(root, &team, &slug, &actor_of("scorer"), &actor_of("session"))?
        }
        "webhook-add" => registry::add_webhook(root, body)?,
        "webhook-enable" => registry::set_webhook_enabled(root, body)?,
        "webhook-delete" => registry::delete_webhook(root, body)?,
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
    scorer: &str,
    title: &str,
    body: &str,
    target: &str,
    run_session: &str,
    fails: i64,
) -> Result<Value, ApiError> {
    crate::db::with(root, |c| -> Result<Value, ApiError> {
        let factory_id = store::factory_id(c, team, slug).ok_or_else(|| {
            ApiError::not_found("factory_not_found", format!("factory '{slug}' not found"))
        })?;
        suggestions::insert(c, &factory_id, scorer, title, body, target, run_session, fails)
            .map_err(ApiError::validation)
    })?
}

fn hmac_sha256_hex(key: &str, msg: &[u8]) -> String {
    use sha2::{Digest, Sha256};
    let mut k = key.as_bytes().to_vec();
    if k.len() > 64 {
        k = Sha256::digest(&k).to_vec();
    }
    k.resize(64, 0);
    let ipad: Vec<u8> = k.iter().map(|b| b ^ 0x36).collect();
    let opad: Vec<u8> = k.iter().map(|b| b ^ 0x5c).collect();
    let mut inner = Sha256::new();
    inner.update(&ipad);
    inner.update(msg);
    let inner_d = inner.finalize();
    let mut outer = Sha256::new();
    outer.update(&opad);
    outer.update(&inner_d);
    format!("{:x}", outer.finalize())
}

fn signature_matches(expected: &str, provided: &str) -> bool {
    let e = expected.as_bytes();
    let p = provided.as_bytes();
    if e.len() != p.len() {
        return false;
    }
    let mut diff = 0u8;
    for (a, b) in e.iter().zip(p.iter()) {
        diff |= a ^ b;
    }
    diff == 0
}

pub fn deliver(
    root: &Path,
    team_slug: &str,
    name: &str,
    headers: &[(String, String)],
    query: &str,
    body: &Value,
    raw: &[u8],
) -> Result<(u16, Value), ApiError> {
    crate::db::with(root, |c| -> Result<(u16, Value), ApiError> {
        let mut found = None;
        for factory in store::list_factories(c, Some(team_slug)) {
            let fid = factory["id"].as_str().unwrap_or_default().to_string();
            if let Some(hook) = store::webhook_by_name(c, &fid, name) {
                found = Some(hook);
                break;
            }
        }
        let hook =
            found.ok_or_else(|| ApiError::not_found("webhook_not_found", format!("webhook '{name}'")))?;
        if !hook["enabled"].as_bool().unwrap_or(false) {
            return Err(ApiError::not_found("webhook_disabled", format!("webhook '{name}' is disabled")));
        }
        let mode = hook["authMode"].as_str().unwrap_or("token");
        let secret = hook["secretValue"].as_str().unwrap_or_default();
        let bearer = headers
            .iter()
            .find(|(k, _)| k.eq_ignore_ascii_case("authorization"))
            .map(|(_, v)| v.trim().trim_start_matches("Bearer ").trim_start_matches("bearer ").to_string())
            .unwrap_or_default();
        let qtoken = crate::vcs::query_value(query, "token");
        let ok = match mode {
            "token" => (!bearer.is_empty() && bearer == secret) || (!qtoken.is_empty() && qtoken == secret),
            "url_token" => !qtoken.is_empty() && qtoken == secret,
            "signature" => {
                let provided = headers
                    .iter()
                    .find(|(k, _)| k.eq_ignore_ascii_case("x-webhook-signature"))
                    .map(|(_, v)| v.trim().to_string())
                    .unwrap_or_default();
                !provided.is_empty()
                    && signature_matches(&hmac_sha256_hex(secret, raw), &provided)
            }
            _ => false,
        };
        if !ok {
            return Err(ApiError::new(
                401,
                "unauthorized",
                format!("webhook '{name}' rejected the delivery (authMode {mode})"),
            ));
        }
        let id = hook["id"].as_str().unwrap_or_default().to_string();
        store::touch_webhook_delivery(c, &id)?;
        let _ = c;
        let registry = crate::automations::list(root);
        let bound = registry
            .get("automations")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .find(|a| {
                a.get("enabled").and_then(Value::as_bool).unwrap_or(false)
                    && a.get("webhook").and_then(Value::as_str) == Some(name)
            });
        let mut enqueued = Value::Null;
        if let Some(a) = bound {
            if let Some(job) = a.get("job").and_then(Value::as_str) {
                let mut payload = json!({ "webhook": name, "delivery": body });
                if let Some(stage) = a.get("stage").and_then(Value::as_str) {
                    payload["params"] = json!({ "START_STAGE": stage });
                }
                enqueued = crate::jobs::queue::enqueue(root, job, "webhook", &payload, None, None, None, None)
                    .map_err(|e| e.to_json().to_string())?;
            }
        }
        Ok((
            200,
            json!({
                "delivered": true,
                "factory": team_slug,
                "webhook": name,
                "bytes": body.to_string().len(),
                "enqueued": enqueued,
            }),
        ))
    })?
}

fn require_member(root: &Path, actor: Option<&str>, team: &str) -> Result<(), ApiError> {
    let Some(user) = actor else { return Ok(()) };
    if team.is_empty() {
        return Err(ApiError::validation("factory actions require a team"));
    }
    let ok = crate::db::with(root, |c| {
        store::team_by_slug(c, team)
            .map(|t| {
                let id = t["id"].as_str().unwrap_or_default().to_string();
                store::members(c, &id)
                    .iter()
                    .any(|m| m["user"].as_str() == Some(user))
            })
            .unwrap_or(false)
    })?;
    if !ok {
        return Err(ApiError::new(
            403,
            "forbidden",
            format!("user '{user}' is not a member of team '{team}'"),
        ));
    }
    Ok(())
}
