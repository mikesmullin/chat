use std::path::{Path, PathBuf};

use serde_json::{json, Value};

pub fn slug_of(name: &str) -> String {
    name.trim().to_lowercase()
}

fn data_dir(root: &Path) -> PathBuf {
    angela::db::data_dir(root)
}

fn teams_root(root: &Path) -> PathBuf {
    data_dir(root).join("teams")
}

fn validate_part(raw: &str, team: bool) -> Result<String, String> {
    let name = raw.trim();
    if name.is_empty() {
        return Err("name is required".into());
    }
    if name == "." || name == ".." {
        return Err("names must not be '.' or '..'".into());
    }
    if name.contains('/') || name.contains('\\') || name.chars().any(char::is_control) {
        return Err("names must not contain path separators or control characters".into());
    }
    let slug = slug_of(name);
    if team && slug == "teams" {
        return Err("`teams` is reserved for the teams directory".into());
    }
    Ok(slug)
}

const RESERVED: &[&str] = &[
    "bin", "artifacts", "agents", "jobs", "automations", "webhooks", "worktrees", "projects",
];

fn reserved(name: &str) -> bool {
    name.starts_with('.') || RESERVED.contains(&name)
}

fn scalar(s: &str) -> String {
    let reserved_words = ["true", "false", "null", "~", "yes", "no", "on", "off"];
    let needs_quote = s.is_empty()
        || s.trim() != s
        || s.chars().any(|c| ":#{}[],&*!|>'\"%@`".contains(c))
        || s.contains(": ")
        || s.contains(" #")
        || reserved_words.contains(&s.to_ascii_lowercase().as_str());
    if needs_quote {
        serde_json::to_string(s).unwrap_or_else(|_| format!("\"{s}\""))
    } else {
        s.to_string()
    }
}

#[derive(Clone)]
struct TeamDef {
    name: String,
    activities: Vec<String>,
    members: Vec<(String, String)>,
}

#[derive(Clone)]
struct ScopeDef {
    team: String,
    activity: String,
    members: Vec<(String, String)>,
}

fn parse_members(doc: &Value) -> Vec<(String, String)> {
    let rows = crate::resources::field(doc, "members")
        .and_then(Value::as_array)
        .or_else(|| doc.get("members").and_then(Value::as_array))
        .or_else(|| doc.as_array());
    let Some(rows) = rows else { return Vec::new() };
    rows.iter()
        .filter_map(|m| {
            let user = m.get("user")?.as_str()?.trim().to_string();
            if user.is_empty() {
                return None;
            }
            let role = m
                .get("role")
                .and_then(Value::as_str)
                .unwrap_or("member")
                .trim()
                .to_string();
            Some((user, if role.is_empty() { "member".to_string() } else { role }))
        })
        .collect()
}

fn read_members_file(path: &Path) -> Vec<(String, String)> {
    let Ok(text) = std::fs::read_to_string(path) else { return Vec::new() };
    let Ok(docs) = crate::jobs::yaml::parse_documents(&text) else { return Vec::new() };
    let mut out = Vec::new();
    for doc in docs {
        if doc.get("apiVersion").and_then(Value::as_str) == Some(crate::resources::API_VERSION)
            && doc.get("kind").and_then(Value::as_str) == Some("Team")
        {
            out.extend(parse_members(&doc));
        }
    }
    out
}

/// Write every team as a single `kind: Team` document at the top-level
/// `.factory/teams.yaml`:
///
/// ```yaml
/// apiVersion: chat/v1
/// kind: Team
/// metadata:
/// spec:
///   teams:
///   - team: abroad
///     activities:
///       - traveling
///     members:
///       - user: Mike
///         role: admin
/// ```
///
/// This is the canonical write target; legacy per-activity
/// `teams/<team>/<activity>/teams.yaml` files are pruned so they cannot shadow
/// the top-level definition on the next read.
fn write_top_level_teams(root: &Path, teams: &[TeamDef]) -> Result<(), String> {
    write_teams_yaml(&data_dir(root), teams)?;
    prune_legacy_team_files(root);
    Ok(())
}

fn write_teams_yaml(data: &Path, teams: &[TeamDef]) -> Result<(), String> {
    let path = data.join("teams.yaml");
    let mut list: Vec<&TeamDef> = teams.iter().collect();
    list.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
    let mut out = String::new();
    out.push_str("apiVersion: chat/v1\nkind: Team\nmetadata:\nspec:\n");
    if list.is_empty() {
        out.push_str("  teams: []\n");
    } else {
        out.push_str("  teams:\n");
        for t in &list {
            out.push_str(&format!("  - team: {}\n", scalar(&t.name)));
            if t.activities.is_empty() {
                out.push_str("    activities: []\n");
            } else {
                out.push_str("    activities:\n");
                for a in &t.activities {
                    out.push_str(&format!("      - {}\n", scalar(a)));
                }
            }
            if t.members.is_empty() {
                out.push_str("    members: []\n");
            } else {
                out.push_str("    members:\n");
                for (user, role) in &t.members {
                    out.push_str(&format!("      - user: {}\n        role: {}\n", scalar(user), scalar(role)));
                }
            }
        }
    }
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    std::fs::write(&path, out).map_err(|e| e.to_string())?;
    Ok(())
}

/// Merge one `team`/`activity` scope into the top-level `.factory/teams.yaml`,
/// preserving any existing teams, activities, and members. Idempotent: adding
/// an existing team/activity is a no-op.
pub fn add_scope(data: &Path, team: &str, activity: &str) -> Result<(), String> {
    let team = validate_part(team, true)?;
    let activity = validate_part(activity, false)?;
    let mut defs: Vec<TeamDef> = Vec::new();
    let path = data.join("teams.yaml");
    if let Ok(text) = std::fs::read_to_string(&path) {
        if let Ok(docs) = crate::jobs::yaml::parse_documents(&text) {
            for doc in docs {
                if doc.get("kind").and_then(Value::as_str) != Some("Team") {
                    continue;
                }
                let Some(entries) = crate::resources::field(&doc, "teams").and_then(Value::as_array) else { continue };
                for e in entries {
                    let Some(name) = e
                        .get("team")
                        .or_else(|| e.get("name"))
                        .and_then(Value::as_str)
                        .map(str::trim)
                        .filter(|s| !s.is_empty())
                    else {
                        continue;
                    };
                    let activities = e
                        .get("activities")
                        .and_then(Value::as_array)
                        .map(|a| {
                            a.iter()
                                .filter_map(Value::as_str)
                                .map(str::trim)
                                .filter(|s| !s.is_empty())
                                .map(str::to_string)
                                .collect()
                        })
                        .unwrap_or_default();
                    defs.push(TeamDef { name: name.to_string(), activities, members: parse_members(e) });
                }
            }
        }
    }
    match defs.iter_mut().find(|t| slug_of(&t.name) == slug_of(&team)) {
        Some(t) => {
            if !t.activities.iter().any(|a| a.eq_ignore_ascii_case(&activity)) {
                t.activities.push(activity);
            }
        }
        None => defs.push(TeamDef { name: team, activities: vec![activity], members: Vec::new() }),
    }
    write_teams_yaml(data, &defs)
}

fn prune_legacy_team_files(root: &Path) {
    let base = teams_root(root);
    let Ok(teams) = std::fs::read_dir(&base) else { return };
    for team_entry in teams.flatten() {
        let tdir = team_entry.path();
        if !tdir.is_dir() {
            continue;
        }
        let _ = std::fs::remove_file(tdir.join("teams.yaml"));
        if let Ok(children) = std::fs::read_dir(&tdir) {
            for child in children.flatten() {
                let adir = child.path();
                if adir.is_dir() {
                    let _ = std::fs::remove_file(adir.join("teams.yaml"));
                }
            }
        }
    }
}

fn legacy_scopes(root: &Path) -> Vec<ScopeDef> {
    let path = data_dir(root).join("teams.yaml");
    let Ok(text) = std::fs::read_to_string(&path) else { return Vec::new() };
    let Ok(doc) = crate::jobs::yaml::parse(&text) else { return Vec::new() };
    let Some(items) = doc.as_array() else { return Vec::new() };
    let mut out = Vec::new();
    for item in items {
        let Some(team) = item.get("team").and_then(Value::as_str).map(str::trim).filter(|s| !s.is_empty()) else { continue };
        let members = parse_members(item);
        let activities = item
            .get("activities")
            .and_then(Value::as_array)
            .map(|a| a.iter().filter_map(Value::as_str).map(str::trim).filter(|s| !s.is_empty()).map(str::to_string).collect::<Vec<_>>())
            .unwrap_or_default();
        if activities.is_empty() {
            out.push(ScopeDef { team: team.to_string(), activity: String::new(), members: members.clone() });
        } else {
            for a in activities {
                out.push(ScopeDef { team: team.to_string(), activity: a, members: members.clone() });
            }
        }
    }
    out
}

fn docs_scopes(root: &Path) -> Vec<ScopeDef> {
    let mut out: Vec<ScopeDef> = Vec::new();
    for r in crate::resources::kind(root, "Team") {
        let doc = &r.doc;
        // Multi-team bundle: `spec.teams` is a list of team entries.
        if let Some(entries) = crate::resources::field(doc, "teams").and_then(Value::as_array) {
            for entry in entries {
                let Some(team) = entry
                    .get("team")
                    .or_else(|| entry.get("name"))
                    .and_then(Value::as_str)
                    .map(str::trim)
                    .filter(|s| !s.is_empty())
                    .map(str::to_string)
                else {
                    continue;
                };
                let members = parse_members(entry);
                let activities: Vec<String> = entry
                    .get("activities")
                    .and_then(Value::as_array)
                    .map(|a| a.iter().filter_map(Value::as_str).map(str::trim).filter(|s| !s.is_empty()).map(str::to_string).collect())
                    .unwrap_or_default();
                if activities.is_empty() {
                    out.push(ScopeDef { team, activity: String::new(), members });
                } else {
                    for a in activities {
                        out.push(ScopeDef { team: team.clone(), activity: a, members: members.clone() });
                    }
                }
            }
            continue;
        }
        let team = crate::resources::meta(doc, "team")
            .map(str::to_string)
            .or_else(|| crate::resources::meta(doc, "name").map(str::to_string))
            .or_else(|| r.team.clone());
        let Some(team) = team else { continue };
        let members = parse_members(doc);
        let mut activities: Vec<String> = crate::resources::field(doc, "activities")
            .or_else(|| doc.get("activities"))
            .and_then(Value::as_array)
            .map(|a| a.iter().filter_map(Value::as_str).map(str::trim).filter(|s| !s.is_empty()).map(str::to_string).collect())
            .unwrap_or_default();
        if activities.is_empty() {
            if let Some(a) = crate::resources::meta(doc, "activity")
                .map(str::to_string)
                .or_else(|| doc.get("activity").and_then(Value::as_str).map(str::trim).filter(|s| !s.is_empty()).map(str::to_string))
            {
                activities.push(a);
            } else if let Some(a) = r.slot.clone().filter(|s| !s.is_empty()) {
                activities.push(a);
            }
        }
        if activities.is_empty() {
            out.push(ScopeDef { team, activity: String::new(), members });
        } else {
            for a in activities {
                out.push(ScopeDef { team: team.clone(), activity: a, members: members.clone() });
            }
        }
    }
    out
}

fn scan_scopes(root: &Path) -> Vec<ScopeDef> {
    let base = teams_root(root);
    let mut out: Vec<ScopeDef> = Vec::new();
    let Ok(teams) = std::fs::read_dir(&base) else { return legacy_scopes(root) };
    let mut team_dirs: Vec<(String, PathBuf)> = teams
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.is_dir())
        .filter_map(|p| {
            let name = p.file_name()?.to_string_lossy().to_string();
            (!reserved(&name)).then_some((name, p))
        })
        .collect();
    team_dirs.sort_by(|a, b| a.0.cmp(&b.0));
    for (team, dir) in team_dirs {
        let mut any = false;
        let pending_members = read_members_file(&dir.join("teams.yaml"));
        if let Ok(children) = std::fs::read_dir(&dir) {
            let mut child_dirs: Vec<(String, PathBuf)> = children
                .flatten()
                .map(|e| e.path())
                .filter(|p| p.is_dir())
                .filter_map(|p| {
                    let name = p.file_name()?.to_string_lossy().to_string();
                    (!reserved(&name)).then_some((name, p))
                })
                .collect();
            child_dirs.sort_by(|a, b| a.0.cmp(&b.0));
            for (activity, adir) in child_dirs {
                let tf = adir.join("teams.yaml");
                let rf = adir.join("repos.yaml");
                if tf.is_file() || rf.is_file() {
                    let mut members = if tf.is_file() { read_members_file(&tf) } else { pending_members.clone() };
                    if members.is_empty() && !pending_members.is_empty() {
                        members = pending_members.clone();
                    }
                    out.push(ScopeDef { team: team.clone(), activity, members });
                    any = true;
                }
            }
        }
        if !any && dir.is_dir() {
            out.push(ScopeDef { team, activity: String::new(), members: pending_members });
        }
    }
    if out.is_empty() {
        return legacy_scopes(root);
    }
    out
}

fn load(root: &Path) -> Vec<TeamDef> {
    let mut scopes = scan_scopes(root);
    // `kind: Team` documents are authoritative for members wherever they live —
    // merge in the top-level `.factory/teams.yaml` (and any other location) so it
    // works alongside the per-activity `teams/<team>/<activity>/` layout. Members
    // are deduped by user and activities by slug below, so layouts that define
    // members per-activity are unaffected.
    scopes.extend(docs_scopes(root));
    let mut teams: Vec<TeamDef> = Vec::new();
    for s in scopes {
        let idx = match teams.iter().position(|t| slug_of(&t.name) == slug_of(&s.team)) {
            Some(i) => i,
            None => {
                teams.push(TeamDef { name: s.team.clone(), activities: Vec::new(), members: Vec::new() });
                teams.len() - 1
            }
        };
        if !s.activity.is_empty() && !teams[idx].activities.iter().any(|a| slug_of(a) == slug_of(&s.activity)) {
            teams[idx].activities.push(s.activity.clone());
        }
        for (user, role) in s.members {
            if let Some((_, r)) = teams[idx].members.iter_mut().find(|(u, _)| u.eq_ignore_ascii_case(&user)) {
                *r = role;
            } else {
                teams[idx].members.push((user, role));
            }
        }
    }
    teams.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
    teams
}

fn team_json(t: &TeamDef) -> Value {
    let slug = slug_of(&t.name);
    json!({
        "id": slug,
        "name": t.name,
        "slug": slug,
        "activities": t.activities.iter().map(|a| {
            let aslug = slug_of(a);
            json!({ "id": aslug, "name": a, "slug": aslug })
        }).collect::<Vec<_>>(),
        "members": t.members.iter().map(|(user, role)| json!({ "user": user, "role": role })).collect::<Vec<_>>(),
    })
}

fn team_by_slug(root: &Path, slug: &str) -> Option<TeamDef> {
    let want = slug_of(slug);
    load(root).into_iter().find(|t| slug_of(&t.name) == want || t.name.eq_ignore_ascii_case(slug))
}

pub fn list(root: &Path) -> Result<Value, String> {
    let teams = load(root);
    Ok(json!({ "teams": teams.iter().map(team_json).collect::<Vec<_>>() }))
}

pub fn upsert_team(root: &Path, name: &str) -> Result<Value, String> {
    let name = name.trim();
    if name.is_empty() {
        return Err("`name` is required".into());
    }
    let slug = validate_part(name, true)?;
    let mut teams = load(root);
    let created = !teams.iter().any(|t| slug_of(&t.name) == slug);
    if created {
        teams.push(TeamDef { name: slug.clone(), activities: Vec::new(), members: Vec::new() });
        write_top_level_teams(root, &teams)?;
    }
    let team = team_by_slug(root, &slug).unwrap_or(TeamDef {
        name: slug.clone(),
        activities: Vec::new(),
        members: Vec::new(),
    });
    Ok(team_json(&team))
}

pub fn upsert_activity(root: &Path, team: &str, name: &str) -> Result<Value, String> {
    if name.trim().is_empty() {
        return Err("`name` is required".into());
    }
    let want = team.trim();
    if want.is_empty() {
        return Err("`team` is required".into());
    }
    let act_slug = validate_part(name, false)?;
    let team_slug = slug_of(want);
    let mut teams = load(root);
    let Some(t) = teams.iter_mut().find(|t| slug_of(&t.name) == team_slug) else {
        return Err(format!("no team `{team}`"));
    };
    let created = !t.activities.iter().any(|a| slug_of(a) == act_slug);
    if created {
        t.activities.push(name.trim().to_string());
        write_top_level_teams(root, &teams)?;
    }
    Ok(json!({
        "id": act_slug,
        "teamId": team_slug,
        "name": name,
        "slug": act_slug,
    }))
}

pub fn upsert_team_member(root: &Path, name: &str, member: &str) -> Result<(), String> {
    let name = name.trim();
    if name.is_empty() {
        return Err("`name` is required".into());
    }
    let slug = validate_part(name, true)?;
    let mut teams = load(root);
    let team = match teams.iter_mut().find(|t| slug_of(&t.name) == slug) {
        Some(t) => t,
        None => {
            teams.push(TeamDef { name: slug.clone(), activities: Vec::new(), members: Vec::new() });
            teams.last_mut().unwrap()
        }
    };
    let member = member.trim();
    if !member.is_empty() && !team.members.iter().any(|(u, _)| u.eq_ignore_ascii_case(member)) {
        team.members.push((member.to_string(), "member".to_string()));
    }
    write_top_level_teams(root, &teams)?;
    sync_cache(root);
    Ok(())
}

pub fn scope_pairs(root: &Path) -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = Vec::new();
    for s in scan_scopes(root).into_iter().chain(docs_scopes(root)) {
        if s.activity.is_empty() {
            continue;
        }
        let pair = (slug_of(&s.team), slug_of(&s.activity));
        if !out.contains(&pair) {
            out.push(pair);
        }
    }
    out
}

pub fn members_of(root: &Path, team: &str) -> Vec<(String, String)> {
    team_by_slug(root, team).map(|t| t.members).unwrap_or_default()
}

/// Username is a member of any of `teams` (case-insensitive).
pub fn is_member_of_any(root: &Path, teams: &[String], user: &str) -> bool {
    teams.iter().any(|t| {
        members_of(root, t)
            .iter()
            .any(|(u, _)| u.eq_ignore_ascii_case(user))
    })
}

/// Admin is defined solely by `role: admin` in teams.yaml — not by user id.
pub fn is_admin(root: &Path, user: &str) -> bool {
    for t in load(root) {
        if t.members
            .iter()
            .any(|(u, r)| u.eq_ignore_ascii_case(user) && r.eq_ignore_ascii_case("admin"))
        {
            return true;
        }
    }
    false
}

pub fn add_member(root: &Path, team: &str, user: &str, role: &str) -> Result<(), String> {
    let slug = slug_of(team);
    let mut teams = load(root);
    let Some(t) = teams.iter_mut().find(|t| slug_of(&t.name) == slug) else {
        return Err(format!("team `{team}` not found"));
    };
    t.members.retain(|(u, _)| !u.eq_ignore_ascii_case(user));
    t.members.push((user.to_string(), role.to_string()));
    write_top_level_teams(root, &teams)?;
    sync_cache(root);
    Ok(())
}

pub fn remove_member(root: &Path, team: &str, user: &str) -> Result<(), String> {
    let slug = slug_of(team);
    let mut teams = load(root);
    let Some(t) = teams.iter_mut().find(|t| slug_of(&t.name) == slug) else {
        return Ok(());
    };
    t.members.retain(|(u, _)| !u.eq_ignore_ascii_case(user));
    write_top_level_teams(root, &teams)?;
    sync_cache(root);
    Ok(())
}

pub fn sync_cache(root: &Path) {
    let teams = load(root);
    let _ = crate::db::with(root, |c| {
        let _ = c.execute("DELETE FROM team_members", []);
        let now = crate::db::now_iso();
        for t in &teams {
            let slug = slug_of(&t.name);
            for (user, role) in &t.members {
                let _ = c.execute(
                    "INSERT OR REPLACE INTO team_members (team_id, user_id, role, created_at) VALUES (?1, ?2, ?3, ?4)",
                    rusqlite::params![slug, user, role, now],
                );
            }
        }
        Ok::<(), String>(())
    });
}
