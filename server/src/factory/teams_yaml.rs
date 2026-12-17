use std::path::{Path, PathBuf};

use serde_json::{json, Value};

pub fn yaml_path(root: &Path) -> PathBuf {
    crate::paths::data_dir(root).join("teams.yaml")
}

#[derive(Clone)]
pub struct TeamDef {
    pub name: String,
    pub activities: Vec<String>,
    pub members: Vec<(String, String)>,
}

pub fn load(root: &Path) -> Vec<TeamDef> {
    let Ok(value) = crate::teams::list(root) else { return Vec::new() };
    value
        .get("teams")
        .and_then(Value::as_array)
        .map(|items| {
            items
                .iter()
                .filter_map(|t| {
                    let name = t.get("name")?.as_str()?.to_string();
                    let activities = t
                        .get("activities")
                        .and_then(Value::as_array)
                        .map(|a| a.iter().filter_map(|x| x.get("name").and_then(Value::as_str).map(str::to_string)).collect())
                        .unwrap_or_default();
                    let members = t
                        .get("members")
                        .and_then(Value::as_array)
                        .map(|a| {
                            a.iter()
                                .filter_map(|m| Some((m.get("user")?.as_str()?.to_string(), m.get("role").and_then(Value::as_str).unwrap_or("member").to_string())))
                                .collect()
                        })
                        .unwrap_or_default();
                    Some(TeamDef { name, activities, members })
                })
                .collect()
        })
        .unwrap_or_default()
}

pub fn team_json(t: &TeamDef) -> Value {
    let slug = crate::factory::store::slugify(&t.name);
    json!({
        "id": slug, "name": t.name, "slug": slug,
        "members": t.members.iter().map(|(u, r)| json!({ "user": u, "role": r })).collect::<Vec<_>>()
    })
}

pub fn find(root: &Path, slug: &str) -> Option<TeamDef> {
    let want = slug.trim().to_ascii_lowercase();
    load(root)
        .into_iter()
        .find(|t| crate::factory::store::slugify(&t.name) == want || t.name.eq_ignore_ascii_case(slug))
}

pub fn ensure_team(root: &Path, name: &str) -> Result<(TeamDef, bool), String> {
    let name = name.trim();
    if name.is_empty() {
        return Err("team name is required".into());
    }
    let slug = crate::factory::store::slugify(name);
    if let Some(t) = find(root, &slug) {
        return Ok((t, false));
    }
    crate::teams::upsert_team(root, name)?;
    let t = find(root, &slug).ok_or_else(|| "team insert failed".to_string())?;
    Ok((t, true))
}

pub fn ensure_activity(root: &Path, team: &str, activity: &str) -> Result<bool, String> {
    let activity = activity.trim();
    if activity.is_empty() {
        return Err("activity name is required".into());
    }
    let (t, _) = ensure_team(root, team)?;
    let act_slug = crate::factory::store::slugify(activity);
    if t.activities.iter().any(|a| crate::factory::store::slugify(a) == act_slug) {
        return Ok(false);
    }
    crate::teams::upsert_activity(root, &t.name, activity)?;
    Ok(true)
}

pub fn sync(_c: &rusqlite::Connection, root: &Path) {
    crate::db::sync_team_members(root);
}
