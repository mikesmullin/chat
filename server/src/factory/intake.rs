use std::collections::{HashMap, VecDeque};
use std::path::Path;
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

use serde_json::{json, Map, Value};

use super::defs::{self, Factory, Tree};
use crate::err::ApiError;

pub const MAX_BODY: usize = 256 * 1024;
pub const MAX_WEBHOOKS: usize = 20;
pub const RATE_PER_MIN: usize = 60;

pub struct Automation {
    pub name: String,
    pub path: String,
    pub front: Value,
    pub body: String,
}

impl Automation {
    pub fn enabled(&self) -> bool {
        self.front.get("enabled").and_then(Value::as_bool).unwrap_or(true)
    }
    pub fn triggers(&self) -> Vec<Value> {
        self.front.get("triggers").and_then(Value::as_array).cloned().unwrap_or_default()
    }
    pub fn stage(&self) -> String {
        self.front.get("stage").and_then(Value::as_str).unwrap_or_default().to_string()
    }
    pub fn worker(&self) -> String {
        self.front
            .get("worker")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_string()
    }
    /// Chat-targeted automations (`job:`, `project:`+`agent:`) belong to the
    /// activity path (automations.rs), never to a factory blueprint cycle.
    pub fn chat_targeted(&self) -> bool {
        self.front.get("job").is_some()
            || self.front.get("project").is_some()
            || self.front.get("agent").is_some()
    }
    pub fn display(&self) -> String {
        self.front
            .get("name")
            .or_else(|| self.front.get("displayName"))
            .and_then(Value::as_str)
            .unwrap_or(&self.name)
            .to_string()
    }
    pub fn activity(&self) -> String {
        self.front.get("activity").and_then(Value::as_str).unwrap_or_default().to_string()
    }
    pub fn cron(&self) -> Option<String> {
        self.triggers().iter().find_map(|t| {
            (t.get("provider").and_then(Value::as_str) == Some("schedule"))
                .then(|| t.pointer("/schedule/cron").and_then(Value::as_str).map(str::to_string))
                .flatten()
        })
    }
    pub fn webhooks(&self) -> Vec<String> {
        self.triggers()
            .iter()
            .filter(|t| t.get("provider").and_then(Value::as_str) == Some("webhook"))
            .flat_map(|t| matcher_values(t.pointer("/filter/webhook_ids")))
            .collect()
    }
}

pub fn automations(tree: &Tree) -> Vec<Automation> {
    tree.files
        .iter()
        .filter_map(|(path, text)| {
            let (kind, name) = super::grammar::classify(path);
            (kind == "automation").then(|| {
                let (front, body) = defs::split_frontmatter(text);
                Automation { name, path: path.clone(), front, body }
            })
        })
        .collect()
}

pub fn webhooks(tree: &Tree) -> Vec<(String, String, Value)> {
    tree.files
        .iter()
        .filter_map(|(path, text)| {
            let (kind, name) = super::grammar::classify(path);
            (kind == "webhook").then(|| (name, path.clone(), crate::jobs::yaml::parse(text).unwrap_or(Value::Null)))
        })
        .collect()
}

fn matcher_values(v: Option<&Value>) -> Vec<String> {
    match v {
        Some(Value::Array(a)) => a.iter().map(text_of).collect(),
        Some(Value::Object(m)) => m.get("in").map(|x| matcher_values(Some(x))).unwrap_or_default(),
        Some(Value::String(s)) => vec![s.clone()],
        _ => Vec::new(),
    }
}

fn text_of(v: &Value) -> String {
    match v {
        Value::String(s) => s.clone(),
        Value::Null => String::new(),
        other => other.to_string(),
    }
}

fn slug_name(name: &str) -> Result<String, ApiError> {
    let n = name.trim().to_ascii_lowercase().replace(' ', "-");
    if n.is_empty() || n.len() > 64 || !n.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_') {
        return Err(ApiError::validation(format!("'{name}' is not a valid name (letters, digits, - and _)")));
    }
    Ok(n)
}

fn aid(f: &Factory, a: &Automation) -> String {
    format!("{}/{}/{}/{}", f.team, a.activity(), f.slug, a.name)
}

pub fn list_automations(root: &Path, f: &Factory) -> Value {
    let tree = defs::committed(&f.dir);
    let state: HashMap<String, (String, i64, Option<i64>)> = crate::db::with(root, |c| {
        c.prepare("SELECT automation_id, COALESCE(last_run_at, ''), next_run_at, last_run_id FROM automation_state")
            .and_then(|mut st| {
                st.query_map([], |r| Ok((r.get::<_, String>(0)?, (r.get(1)?, r.get(2)?, r.get(3)?))))
                    .map(|it| it.flatten().collect())
            })
            .unwrap_or_default()
    })
    .unwrap_or_default();
    let rows: Vec<Value> = automations(&tree)
        .iter()
        .map(|a| {
            let (last, next, last_run) = state.get(&aid(f, a)).cloned().unwrap_or_default();
            let labels: Vec<String> = a.triggers().iter().map(trigger_label).collect();
            json!({
                "id": a.name,
                "name": a.display(),
                "displayName": a.display(),
                "path": a.path,
                "enabled": a.enabled(),
                "team": f.team,
                "activity": a.activity(),
                "prompt": a.body,
                "stage": a.stage(),
                "worker": a.worker(),
                "cron": a.cron().unwrap_or_default(),
                "webhook": a.webhooks().first().cloned().unwrap_or_default(),
                "webhooks": a.webhooks(),
                "triggers": a.triggers(),
                "params": a.front.get("params").or_else(|| a.front.pointer("/x-chat/params")).cloned().unwrap_or(json!({})),
                "request": a.front.get("request").cloned().unwrap_or(Value::Null),
                "requester": a.front.get("requester").cloned().unwrap_or(Value::Null),
                "note": a.front.get("note").cloned().unwrap_or(Value::Null),
                "trigger": labels.first().cloned().unwrap_or_default(),
                "triggerLabels": labels,
                "triggerDetail": labels.join(" · "),
                "lastRunIso": last,
                "lastRunId": last_run,
                "nextRun": if a.enabled() { next } else { 0 },
            })
        })
        .collect();
    json!({ "automations": rows, "count": rows.len(), "sha": tree.sha })
}

fn trigger_label(t: &Value) -> String {
    let provider = t.get("provider").and_then(Value::as_str).unwrap_or_default();
    let event = t.get("event").and_then(Value::as_str).unwrap_or_default();
    match provider {
        "schedule" => format!("Schedule: {}", t.pointer("/schedule/cron").and_then(Value::as_str).unwrap_or_default()),
        "webhook" => format!("Webhook: {}", matcher_values(t.pointer("/filter/webhook_ids")).join(", ")),
        _ => format!("{provider}: {event}"),
    }
}

pub fn save_automation(root: &Path, f: &Factory, body: &Value, actor: &str) -> Result<Value, ApiError> {
    let machine = slug_name(
        body.get("id")
            .and_then(Value::as_str)
            .filter(|s| !s.is_empty())
            .or_else(|| body.get("name").and_then(Value::as_str))
             .unwrap_or(""),
    )?;
    let path = format!("automations/{machine}.md");
    let tree = defs::committed(&f.dir);
    let previous = body.get("id").and_then(Value::as_str).filter(|s| !s.is_empty() && *s != machine).map(str::to_string);
    let existing = tree.get(&path).map(defs::split_frontmatter);
    let mut front = existing.as_ref().map(|(f, _)| f.clone()).unwrap_or_else(|| json!({}));
    if let Some(prev) = &previous {
        if let Some(t) = tree.get(&format!("automations/{prev}.md")) {
            front = defs::split_frontmatter(t).0;
        }
    }
    let obj = front.as_object_mut().ok_or_else(|| ApiError::validation("automation frontmatter is not a mapping"))?;
    let s = |k: &str| body.get(k).and_then(Value::as_str).map(str::trim).unwrap_or_default().to_string();
    let human = if !s("displayName").is_empty() { s("displayName") } else if !s("name").is_empty() { s("name") } else { machine.clone() };
    obj.insert("name".into(), json!(human));
    obj.remove("displayName");
    if let Some(e) = body.get("enabled").and_then(Value::as_bool) {
        obj.insert("enabled".into(), json!(e));
    }
    let team = if !s("team").is_empty() { s("team") } else { f.team.clone() };
    let activity = if !s("activity").is_empty() {
        s("activity")
    } else {
        obj.get("activity").and_then(Value::as_str).unwrap_or("").to_string()
    };
    obj.insert("team".into(), json!(team));
    obj.insert("activity".into(), json!(activity));
    obj.remove("agent");
    obj.remove("model");
    if !s("worker").is_empty() {
        obj.insert("worker".into(), json!(s("worker")));
    }
    if !s("stage").is_empty() {
        obj.insert("stage".into(), json!(s("stage")));
    }
    let triggers = match body.get("triggers").and_then(Value::as_array).filter(|t| !t.is_empty()) {
        Some(t) => t.clone(),
        None => {
            let mut t = Vec::new();
            if !s("cron").is_empty() {
                t.push(json!({ "provider": "schedule", "event": "cron_fired", "schedule": { "name": machine, "cron": s("cron") } }));
            }
            if !s("webhook").is_empty() {
                t.push(json!({ "provider": "webhook", "event": "received", "filter": { "webhook_ids": [s("webhook")] } }));
            }
            let explicit = body.get("cron").is_some() || body.get("webhook").is_some();
            if t.is_empty() && !explicit {
                obj.get("triggers").and_then(Value::as_array).cloned().unwrap_or_default()
            } else {
                let kept: Vec<Value> = obj
                    .get("triggers")
                    .and_then(Value::as_array)
                    .map(|a| a.iter().filter(|x| !matches!(x.get("provider").and_then(Value::as_str), Some("schedule" | "webhook"))).cloned().collect())
                    .unwrap_or_default();
                [kept, t].concat()
            }
        }
    };
    obj.insert("triggers".into(), Value::Array(triggers));
    for key in ["params", "request", "requester", "note"] {
        match body.get(key) {
            Some(Value::Object(m)) if m.is_empty() => { obj.remove(key); }
            Some(Value::Null) | None => {}
            Some(v) => { obj.insert(key.into(), v.clone()); }
        }
    }
    let prompt = body
        .get("prompt")
        .and_then(Value::as_str)
        .map(str::to_string)
        .or_else(|| existing.map(|(_, b)| b))
        .unwrap_or_default();
    let mut edits = vec![(path.clone(), Some(defs::markdown(&front, &prompt)))];
    if let Some(prev) = &previous {
        edits.push((format!("automations/{prev}.md"), None));
    }
    let verb = if tree.get(&path).is_some() { "update" } else { "create" };
    let out = defs::write_and_commit(&f.dir, &edits, &format!("automation: {verb} {machine}"), actor)?;
    schedule_all(root);
    Ok(json!({ "id": machine, "path": path, "commit": out }))
}

pub fn remove_automation(root: &Path, f: &Factory, name: &str, actor: &str) -> Result<Value, ApiError> {
    let path = format!("automations/{name}.md");
    if defs::committed(&f.dir).get(&path).is_none() {
        return Err(ApiError::not_found("automation_not_found", format!("automation '{name}' not found")));
    }
    let old_a = automations(&defs::committed(&f.dir)).into_iter().find(|a| a.name == name);
    let old_id = old_a.as_ref().map(|a| aid(f, a));
    let out = defs::write_and_commit(&f.dir, &[(path, None)], &format!("automation: delete {name}"), actor)?;
    if let Some(oid) = old_id {
        let _ = crate::db::with(root, |c| c.execute("DELETE FROM automation_state WHERE automation_id = ?1", rusqlite::params![oid]));
    }
    Ok(json!({ "deleted": name, "commit": out }))
}

pub fn toggle_automation(root: &Path, f: &Factory, name: &str, enabled: bool, actor: &str) -> Result<Value, ApiError> {
    let path = format!("automations/{name}.md");
    let tree = defs::committed(&f.dir);
    let text = tree.get(&path).ok_or_else(|| ApiError::not_found("automation_not_found", format!("automation '{name}' not found")))?;
    let (mut front, body) = defs::split_frontmatter(text);
    front["enabled"] = json!(enabled);
    let out = defs::write_and_commit(&f.dir, &[(path, Some(defs::markdown(&front, &body)))], &format!("automation: {} {name}", if enabled { "enable" } else { "disable" }), actor)?;
    schedule_all(root);
    Ok(json!({ "enabled": enabled, "commit": out }))
}

pub fn list_webhooks(root: &Path, f: &Factory) -> Value {
    let tree = defs::committed(&f.dir);
    let bound: Vec<(String, String)> = automations(&tree)
        .iter()
        .flat_map(|a| a.webhooks().into_iter().map(move |w| (w, a.name.clone())))
        .collect();
    let stats: HashMap<String, (i64, String)> = crate::db::with(root, |c| {
        c.prepare("SELECT webhook, COUNT(*), MAX(created_at) FROM webhook_log_entries WHERE team = ?1 GROUP BY webhook")
            .and_then(|mut st| {
                st.query_map([&f.team], |r| Ok((r.get::<_, String>(0)?, (r.get(1)?, r.get::<_, Option<String>>(2)?.unwrap_or_default()))))
                    .map(|it| it.flatten().collect())
            })
            .unwrap_or_default()
    })
    .unwrap_or_default();
    let rows: Vec<Value> = webhooks(&tree)
        .into_iter()
        .map(|(name, path, doc)| {
            let (count, last) = stats.get(&name).cloned().unwrap_or_default();
            let secret_name = doc.get("secretName").and_then(Value::as_str).unwrap_or_default().to_string();
            json!({
                "id": name,
                "name": name,
                "path": path,
                "anonymous": secret_name.is_empty(),
                "secretName": secret_name,
                "enabled": doc.get("enabled").and_then(Value::as_bool).unwrap_or(true),
                "url": format!("/wh/{}/{}", f.team, name),
                "deliveries": count,
                "lastDeliveryAt": last,
                "boundTo": bound.iter().filter(|(w, _)| w == &name).map(|(_, a)| a.clone()).collect::<Vec<_>>().join(", "),
            })
        })
        .collect();
    json!({ "webhooks": rows, "count": rows.len() })
}

fn random_secret() -> String {
    let mut seed = format!("{:?}{:?}", Instant::now(), std::thread::current().id());
    seed.push_str(&crate::db::now_iso());
    format!("whsec_{}", &super::registry::sha256(&seed)[..40])
}

pub fn add_webhook(f: &Factory, body: &Value, actor: &str) -> Result<Value, ApiError> {
    let name = slug_name(body.get("name").and_then(Value::as_str).unwrap_or_default())?;
    let tree = defs::committed(&f.dir);
    let path = format!("webhooks/{name}.yaml");
    if tree.get(&path).is_some() {
        return Err(ApiError::conflict("webhook_exists", format!("webhook '{name}' already exists")));
    }
    if webhooks(&tree).len() >= MAX_WEBHOOKS {
        return Err(ApiError::validation(format!("a factory holds at most {MAX_WEBHOOKS} webhooks")));
    }
    let s = |k: &str| body.get(k).and_then(Value::as_str).map(str::trim).unwrap_or_default().to_string();
    let mut doc = Map::new();
    doc.insert("enabled".into(), json!(body.get("enabled").and_then(Value::as_bool).unwrap_or(true)));
    let mut secret = String::new();
    let mut secret_name = s("secretName");
    if !secret_name.is_empty() {
        doc.insert("secretName".into(), json!(secret_name));
        secret = if s("secretValue").is_empty() { random_secret() } else { s("secretValue") };
        defs::set_secret(&f.dir, &secret_name, &secret)?;
    } else if !s("secretValue").is_empty() {
        secret_name = format!("WEBHOOK_{}", name.to_ascii_uppercase().replace('-', "_"));
        doc.insert("secretName".into(), json!(secret_name));
        secret = s("secretValue");
        defs::set_secret(&f.dir, &secret_name, &secret)?;
    }
    let out = defs::write_and_commit(&f.dir, &[(path.clone(), Some(defs::yaml_text(&Value::Object(doc))))], &format!("webhook: create {name}"), actor)?;
    Ok(json!({ "webhook": { "name": name, "path": path, "secretName": secret_name, "url": format!("/wh/{}/{}", f.team, name) }, "secret": secret, "commit": out }))
}

pub fn save_webhook(f: &Factory, body: &Value, actor: &str) -> Result<Value, ApiError> {
    let name = body.get("name").and_then(Value::as_str).unwrap_or_default().trim().to_string();
    let path = format!("webhooks/{name}.yaml");
    let tree = defs::committed(&f.dir);
    let text = tree.get(&path).ok_or_else(|| ApiError::not_found("webhook_not_found", format!("webhook '{name}' not found")))?;
    let mut doc = crate::jobs::yaml::parse(text).map_err(ApiError::validation)?;
    let obj = doc.as_object_mut().ok_or_else(|| ApiError::validation("webhook file is not a mapping"))?;
    obj.remove("authMode");
    obj.remove("signatureScheme");
    obj.remove("deliveryIdHeader");
    if let Some(secret) = body.get("secretName").and_then(Value::as_str) {
        if secret.trim().is_empty() {
            obj.remove("secretName");
        } else {
            obj.insert("secretName".into(), json!(secret.trim()));
        }
    }
    if let Some(e) = body.get("enabled").and_then(Value::as_bool) {
        obj.insert("enabled".into(), json!(e));
    }
    let out = defs::write_and_commit(&f.dir, &[(path.clone(), Some(defs::yaml_text(&doc)))], &format!("webhook: update {name}"), actor)?;
    Ok(json!({ "name": name, "path": path, "commit": out }))
}

pub fn set_webhook_enabled(f: &Factory, name: &str, enabled: bool, actor: &str) -> Result<Value, ApiError> {
    let path = format!("webhooks/{name}.yaml");
    let tree = defs::committed(&f.dir);
    let text = tree.get(&path).ok_or_else(|| ApiError::not_found("webhook_not_found", format!("webhook '{name}' not found")))?;
    let mut doc = crate::jobs::yaml::parse(text).map_err(ApiError::validation)?;
    doc["enabled"] = json!(enabled);
    let out = defs::write_and_commit(&f.dir, &[(path, Some(defs::yaml_text(&doc)))], &format!("webhook: {} {name}", if enabled { "enable" } else { "disable" }), actor)?;
    Ok(json!({ "enabled": enabled, "commit": out }))
}

pub fn delete_webhook(f: &Factory, name: &str, actor: &str) -> Result<Value, ApiError> {
    let path = format!("webhooks/{name}.yaml");
    let tree = defs::committed(&f.dir);
    let text = tree.get(&path).ok_or_else(|| ApiError::not_found("webhook_not_found", format!("webhook '{name}' not found")))?;
    let secret_name = crate::jobs::yaml::parse(text)
        .ok()
        .and_then(|d| d.get("secretName").and_then(Value::as_str).map(str::to_string))
        .unwrap_or_default();
    let out = defs::write_and_commit(&f.dir, &[(path, None)], &format!("webhook: delete {name}"), actor)?;
    let still_used = webhooks(&defs::committed(&f.dir))
        .iter()
        .any(|(_, _, d)| d.get("secretName").and_then(Value::as_str) == Some(secret_name.as_str()));
    if !secret_name.is_empty() && !still_used {
        defs::remove_secret(&f.dir, &secret_name)?;
    }
    Ok(json!({ "deleted": name, "commit": out }))
}

pub fn deliveries(root: &Path, f: &Factory, name: &str) -> Value {
    let rows: Vec<Value> = crate::db::with(root, |c| {
        c.prepare(
            "SELECT delivery_id, status, outcome, run_id, bytes, created_at FROM webhook_log_entries
             WHERE team = ?1 AND activity = ?3 AND (?2 = '' OR webhook = ?2) ORDER BY id DESC LIMIT 100",
        )
        .and_then(|mut st| {
            st.query_map(rusqlite::params![f.team, name, f.slug], |r| {
                Ok(json!({
                    "deliveryId": r.get::<_, String>(0)?,
                    "status": r.get::<_, i64>(1)?,
                    "outcome": r.get::<_, String>(2)?,
                    "runId": r.get::<_, Option<i64>>(3)?,
                    "bytes": r.get::<_, i64>(4)?,
                    "createdAt": r.get::<_, String>(5)?,
                }))
            })
            .map(|it| it.flatten().collect())
        })
        .unwrap_or_default()
    })
    .unwrap_or_default();
    json!({ "deliveries": rows, "count": rows.len() })
}

fn header<'a>(headers: &'a [(String, String)], name: &str) -> Option<&'a str> {
    headers.iter().find(|(k, _)| k.eq_ignore_ascii_case(name)).map(|(_, v)| v.trim())
}

fn hmac(key: &[u8], msg: &[u8]) -> Vec<u8> {
    use sha2::{Digest, Sha256};
    let mut k = key.to_vec();
    if k.len() > 64 {
        k = Sha256::digest(&k).to_vec();
    }
    k.resize(64, 0);
    let mut inner = Sha256::new();
    inner.update(k.iter().map(|b| b ^ 0x36).collect::<Vec<u8>>());
    inner.update(msg);
    let mut outer = Sha256::new();
    outer.update(k.iter().map(|b| b ^ 0x5c).collect::<Vec<u8>>());
    outer.update(inner.finalize());
    outer.finalize().to_vec()
}

fn same(a: &[u8], b: &[u8]) -> bool {
    a.len() == b.len() && a.iter().zip(b).fold(0u8, |d, (x, y)| d | (x ^ y)) == 0
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn b64(bytes: &[u8]) -> String {
    const T: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::new();
    for chunk in bytes.chunks(3) {
        let n = chunk.iter().enumerate().fold(0u32, |n, (i, b)| n | (*b as u32) << (16 - 8 * i));
        for i in 0..4 {
            if i <= chunk.len() {
                out.push(T[(n >> (18 - 6 * i) & 63) as usize] as char);
            } else {
                out.push('=');
            }
        }
    }
    out
}

fn unb64(s: &str) -> Option<Vec<u8>> {
    let mut out = Vec::new();
    let mut buf = 0u32;
    let mut bits = 0;
    for c in s.trim_end_matches('=').bytes() {
        let v = match c {
            b'A'..=b'Z' => c - b'A',
            b'a'..=b'z' => c - b'a' + 26,
            b'0'..=b'9' => c - b'0' + 52,
            b'+' | b'-' => 62,
            b'/' | b'_' => 63,
            _ => return None,
        } as u32;
        buf = buf << 6 | v;
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push((buf >> bits & 0xff) as u8);
        }
    }
    Some(out)
}

fn authenticate(mode: &str, secret: &str, headers: &[(String, String)], query: &str, raw: &[u8]) -> bool {
    if secret.is_empty() {
        return false;
    }
    let bearer = header(headers, "authorization").map(|v| v.trim_start_matches("Bearer ").trim_start_matches("bearer ").to_string()).unwrap_or_default();
    let qtoken = super::query::query_value(query, "token");
    match mode {
        "token" => same(bearer.as_bytes(), secret.as_bytes()),
        "url_token" | "url-token" => same(qtoken.as_bytes(), secret.as_bytes()),
        "signature" => {
            if let Some(sig) = header(headers, "x-webhook-signature") {
                let want = hex(&hmac(secret.as_bytes(), raw));
                return same(sig.trim_start_matches("sha256=").as_bytes(), want.as_bytes());
            }
            if let Some(sig) = header(headers, "x-hub-signature-256") {
                let want = hex(&hmac(secret.as_bytes(), raw));
                return same(sig.trim_start_matches("sha256=").as_bytes(), want.as_bytes());
            }
            let (Some(id), Some(ts), Some(sigs)) = (header(headers, "webhook-id"), header(headers, "webhook-timestamp"), header(headers, "webhook-signature")) else {
                return false;
            };
            let now = chrono::Utc::now().timestamp();
            if ts.parse::<i64>().map(|t| (now - t).abs() > 300).unwrap_or(true) {
                return false;
            }
            let key = secret.strip_prefix("whsec_").and_then(unb64).filter(|k| !k.is_empty()).unwrap_or_else(|| secret.as_bytes().to_vec());
            let mut msg = format!("{id}.{ts}.").into_bytes();
            msg.extend_from_slice(raw);
            let want = b64(&hmac(&key, &msg));
            sigs.split_whitespace().any(|s| s.strip_prefix("v1,").map(|v| same(v.as_bytes(), want.as_bytes())).unwrap_or(false))
        }
        _ => false,
    }
}

fn rate_ok(key: &str) -> Result<(), u64> {
    static WINDOWS: OnceLock<Mutex<HashMap<String, VecDeque<Instant>>>> = OnceLock::new();
    let mut map = WINDOWS.get_or_init(|| Mutex::new(HashMap::new())).lock().unwrap();
    let q = map.entry(key.to_string()).or_default();
    let now = Instant::now();
    while q.front().is_some_and(|t| now.duration_since(*t) > Duration::from_secs(60)) {
        q.pop_front();
    }
    if q.len() >= RATE_PER_MIN {
        let wait = 60 - now.duration_since(*q.front().unwrap()).as_secs();
        return Err(wait.max(1));
    }
    q.push_back(now);
    Ok(())
}

pub struct Reply {
    pub status: u16,
    pub body: Value,
    pub headers: Vec<(String, String)>,
}

fn reply(status: u16, code: &str, detail: String) -> Reply {
    Reply { status, body: json!({ "type": format!("https://docs.warp.dev/errors/{code}"), "title": code, "status": status, "detail": detail }), headers: vec![] }
}

pub fn event_of(headers: &[(String, String)], body: &Value) -> (String, String) {
    if let (Some(p), Some(e)) = (body.get("provider").and_then(Value::as_str), body.get("event").and_then(Value::as_str)) {
        return (p.to_string(), e.to_string());
    }
    if let Some(kind) = header(headers, "x-github-event") {
        let action = body.get("action").and_then(Value::as_str).unwrap_or_default();
        let event = match (kind, action) {
            ("issues", a) => format!("issue_{a}"),
            ("pull_request", a) => format!("pull_request_{a}"),
            ("issue_comment", _) => "issue_comment_created".to_string(),
            ("pull_request_review", a) => format!("pull_request_review_{a}"),
            ("workflow_run", a) => format!("workflow_run_{a}"),
            (k, "") => k.to_string(),
            (k, a) => format!("{k}_{a}"),
        };
        return ("github".into(), event);
    }
    if let Some(e) = body.pointer("/event/type").and_then(Value::as_str) {
        return ("slack".into(), e.to_string());
    }
    ("webhook".into(), "received".into())
}

fn field(body: &Value, key: &str) -> Vec<String> {
    let all = |ptrs: &[&str]| -> Vec<String> {
        ptrs.iter()
            .filter_map(|p| body.pointer(p))
            .flat_map(|v| match v {
                Value::Array(a) => a.iter().map(|x| x.get("name").map(text_of).unwrap_or_else(|| text_of(x))).collect(),
                other => vec![text_of(other)],
            })
            .filter(|s| !s.is_empty())
            .collect()
    };
    match key {
        "repos" => all(&["/repository/full_name"]),
        "labels" => all(&["/label/name", "/issue/labels", "/pull_request/labels", "/data/labels"]),
        "branches" => {
            let mut v = all(&["/workflow_run/head_branch", "/pull_request/base/ref"]);
            v.extend(all(&["/ref"]).into_iter().map(|r| r.trim_start_matches("refs/heads/").to_string()));
            v
        }
        "conclusions" => all(&["/workflow_run/conclusion", "/check_run/conclusion"]),
        "channels" => all(&["/event/channel"]),
        "emojis" => all(&["/event/reaction"]),
        "authors" => all(&["/sender/login", "/event/user"]),
        "reviewers" => {
            let mut v = all(&["/requested_reviewer/login"]);
            v.extend(
                body.pointer("/pull_request/requested_reviewers")
                    .and_then(Value::as_array)
                    .map(|a| a.iter().filter_map(|r| r.get("login").map(text_of)).collect::<Vec<_>>())
                    .unwrap_or_default(),
            );
            v
        }
        "teams" => all(&["/data/team/name", "/data/team/key"]),
        "keywords" => all(&["/issue/title", "/issue/body", "/comment/body", "/event/text"]),
        _ => Vec::new(),
    }
}

fn matches_list(values: &[String], m: &Value, case_insensitive: bool) -> bool {
    let norm = |s: &str| if case_insensitive { s.to_ascii_lowercase() } else { s.to_string() };
    let have: Vec<String> = values.iter().map(|v| norm(v)).collect();
    let list = |v: &Value| -> Vec<String> { v.as_array().map(|a| a.iter().map(|x| norm(&text_of(x))).collect()).unwrap_or_default() };
    match m {
        Value::Array(_) => {
            let want = list(m);
            want.is_empty() || have.iter().any(|h| want.contains(h))
        }
        Value::Object(o) if o.is_empty() => true,
        Value::Object(o) => {
            let mut ok = true;
            if let Some(v) = o.get("in") {
                let want = list(v);
                ok &= want.is_empty() || have.iter().any(|h| want.contains(h));
            }
            if let Some(v) = o.get("not_in") {
                ok &= !have.iter().any(|h| list(v).contains(h));
            }
            if let Some(v) = o.get("exists").and_then(Value::as_bool) {
                ok &= v == !have.is_empty();
            }
            if let Some(v) = o.get("contains") {
                ok &= list(v).iter().any(|needle| have.iter().any(|h| h.contains(needle.as_str())));
            }
            ok
        }
        Value::Null => true,
        other => have.contains(&norm(&text_of(other))),
    }
}

pub fn payload_matches(pattern: &Value, body: &Value, depth: usize) -> bool {
    if depth > 10 {
        return false;
    }
    let Some(map) = pattern.as_object() else { return false };
    for (key, want) in map {
        let got = body.get(key);
        let ok = match want {
            Value::Array(allowed) => match got {
                None => false,
                Some(Value::Array(items)) => items.iter().any(|i| allowed.contains(i) || allowed.iter().any(|a| num_eq(a, i))),
                Some(v) => allowed.contains(v) || allowed.iter().any(|a| num_eq(a, v)),
            },
            Value::Object(ops) if ops.keys().all(|k| matches!(k.as_str(), "in" | "not_in" | "exists" | "contains")) => {
                let mut ok = true;
                if let Some(Value::Array(allowed)) = ops.get("in") {
                    ok &= match got {
                        None => false,
                        Some(Value::Array(items)) => items.iter().any(|i| allowed.contains(i)),
                        Some(v) => allowed.contains(v) || allowed.iter().any(|a| num_eq(a, v)),
                    };
                }
                if let Some(Value::Array(denied)) = ops.get("not_in") {
                    ok &= match got {
                        None => true,
                        Some(Value::Array(items)) => !items.iter().any(|i| denied.contains(i)),
                        Some(v) => !denied.contains(v),
                    };
                }
                if let Some(Value::Bool(e)) = ops.get("exists") {
                    ok &= got.is_some() == *e;
                }
                if let Some(Value::Array(needles)) = ops.get("contains") {
                    let hay: Vec<&str> = match got {
                        Some(Value::String(s)) => vec![s.as_str()],
                        Some(Value::Array(items)) => items.iter().filter_map(Value::as_str).collect(),
                        _ => vec![],
                    };
                    ok &= !hay.is_empty() && needles.iter().filter_map(Value::as_str).any(|n| !n.is_empty() && hay.iter().any(|h| h.contains(n)));
                }
                ok
            }
            Value::Object(_) => match got {
                Some(Value::Array(items)) => items.iter().any(|i| payload_matches(want, i, depth + 1)),
                Some(v @ Value::Object(_)) => payload_matches(want, v, depth + 1),
                _ => false,
            },
            scalar => got.map(|g| g == scalar || num_eq(scalar, g)).unwrap_or(false),
        };
        if !ok {
            return false;
        }
    }
    true
}

fn num_eq(a: &Value, b: &Value) -> bool {
    matches!((a.as_f64(), b.as_f64()), (Some(x), Some(y)) if (x - y).abs() < f64::EPSILON)
}

pub fn trigger_matches(t: &Value, provider: &str, event: &str, webhook: &str, body: &Value) -> bool {
    let tp = t.get("provider").and_then(Value::as_str).unwrap_or_default();
    let filter = t.get("filter").cloned().unwrap_or(Value::Null);
    if tp == "webhook" {
        if !matcher_values(filter.get("webhook_ids")).iter().any(|w| w == webhook) {
            return false;
        }
        return match filter.get("payload") {
            Some(p) if !p.is_null() => payload_matches(p, body, 0),
            _ => true,
        };
    }
    if tp != provider || t.get("event").and_then(Value::as_str) != Some(event) {
        return false;
    }
    let Some(map) = filter.as_object() else { return true };
    for (key, m) in map {
        let ok = match key.as_str() {
            "skip_bots" => {
                let mode = m.as_str().unwrap_or("all");
                let is_bot = body.pointer("/sender/type").and_then(Value::as_str) == Some("Bot");
                mode == "none" || !is_bot
            }
            "keywords" => matches_list(&field(body, key), &json!({ "contains": m.as_array().cloned().unwrap_or_default() }), true),
            "paths" => true,
            other => {
                let values = field(body, other);
                if values.is_empty() && !m.is_null() && m.as_array().map(|a| !a.is_empty()).unwrap_or(true) && !matches!(m, Value::Object(o) if o.keys().all(|k| k == "not_in")) {
                    return false;
                }
                matches_list(&values, m, false)
            }
        };
        if !ok {
            return false;
        }
    }
    true
}

pub fn render_params(a: &Automation, body: &Value) -> Map<String, Value> {
    let mut out = Map::new();
    if let Some(map) = a.front.get("params").or_else(|| a.front.pointer("/x-chat/params")).and_then(Value::as_object) {
        for (k, v) in map {
            let template = text_of(v);
            let rendered = if let Some(path) = template.strip_prefix("${payload.").and_then(|r| r.strip_suffix('}')) {
                let ptr = format!("/{}", path.replace('.', "/"));
                body.pointer(&ptr).map(text_of).unwrap_or_default()
            } else {
                template
            };
            out.insert(k.clone(), json!(rendered));
        }
    }
    out
}

pub fn render_template(template: &str, body: &Value) -> String {
    let mut out = String::new();
    let mut rest = template;
    while let Some(at) = rest.find("${payload.") {
        let Some(end) = rest[at..].find('}') else { break };
        out.push_str(&rest[..at]);
        let path = &rest[at + "${payload.".len()..at + end];
        out.push_str(&body.pointer(&format!("/{}", path.replace('.', "/"))).map(text_of).unwrap_or_default());
        rest = &rest[at + end + 1..];
    }
    out.push_str(rest);
    out
}

pub fn fire(root: &Path, f: &Factory, a: &Automation, source: &str, body: &Value, extra: &Map<String, Value>, actor: &str) -> Result<Value, ApiError> {
    let mut params = render_params(a, body);
    for (k, v) in extra {
        params.insert(k.clone(), v.clone());
    }
    let tree = defs::committed(&f.dir);
    let has_blueprint = tree.factory().get("blueprint").is_some();
    if !has_blueprint {
        return Err(ApiError::validation("factory automations require a blueprint in factory.yaml"));
    }
    let ext = |k: &str| {
        a.front
            .get(k)
            .or_else(|| a.front.pointer(&format!("/x-chat/{k}")))
            .and_then(Value::as_str)
            .map(|t| render_template(t, body).trim().to_string())
            .unwrap_or_default()
    };
    let templated = ext("request");
    let mut request = if templated.is_empty() { a.body.clone() } else { templated.clone() };
    if templated.is_empty() && !body.is_null() && body.as_object().map(|o| !o.is_empty()).unwrap_or(true) {
        let event: String = serde_json::to_string(body).unwrap_or_default().chars().take(2000).collect();
        request.push_str(&format!("\n\nEvent payload: {event}"));
    }
    let req = super::run::Request {
        prompt: request,
        title: a.display(),
        params,
        stage: a.stage(),
        source: source.to_string(),
        created_by: format!("automation:{}", a.name),
        payload: body.clone(),
        requester: ext("requester"),
        note: ext("note"),
    };
    let out = super::run::dispatch(root, f, &req)?;
    let run_id = out.get("runId").and_then(Value::as_i64);
    let session_id = out.get("sessionId").and_then(Value::as_str).map(str::to_string);
    let trig = match source {
        "cron" => "cron",
        "webhook" => "webhook",
        _ => "manual",
    };
    let id = aid(f, a);
    let now = crate::db::now_iso();
    let _ = crate::db::with(root, |c| {
        c.execute(
            "INSERT INTO automation_state (automation_id, last_run_at, next_run_at, last_run_id, updated_at) VALUES (?1, ?2, 0, ?3, ?2)
             ON CONFLICT(automation_id) DO UPDATE SET last_run_at = excluded.last_run_at, last_run_id = COALESCE(excluded.last_run_id, automation_state.last_run_id), updated_at = excluded.updated_at",
            rusqlite::params![id, now, run_id],
        )?;
        c.execute(
            "INSERT INTO automation_runs (team, activity, automation, triggered_by, fired_at, session_id, run_id, outcome)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, 'ok')",
            rusqlite::params![f.team, a.activity(), a.name, trig, now, session_id, run_id],
        )
    });
    let _ = actor;
    Ok(out)
}

pub fn simulate(root: &Path, f: &Factory, name: &str, body: &Value, actor: &str) -> Result<Value, ApiError> {
    let tree = defs::committed(&f.dir);
    let a = automations(&tree)
        .into_iter()
        .find(|a| a.name == name)
        .ok_or_else(|| ApiError::not_found("automation_not_found", format!("automation '{name}' not found")))?;
    let event = body.get("event").cloned().unwrap_or_else(|| json!({ "user": body.get("user"), "text": body.get("text") }));
    let params = body.get("params").and_then(Value::as_object).cloned().unwrap_or_default();
    let out = fire(root, f, &a, "trigger", &event, &params, actor)?;
    Ok(json!({ "fired": name, "run": out }))
}

pub fn deliver(root: &Path, team: &str, name: &str, method: &str, headers: &[(String, String)], query: &str, raw: &[u8]) -> Reply {
    if method != "POST" {
        let mut r = reply(405, "method_not_allowed", "webhooks accept POST only".into());
        r.headers.push(("Allow".into(), "POST".into()));
        return r;
    }
    if raw.len() > MAX_BODY {
        return reply(413, "payload_too_large", format!("deliveries are limited to {} KB", MAX_BODY / 1024));
    }
    let found = defs::all(root).into_iter().filter(|f| f.team == team).find_map(|f| {
        let tree = defs::committed(&f.dir);
        webhooks(&tree).into_iter().find(|(n, ..)| n == name).map(|(_, _, doc)| (f, tree, doc))
    });
    let Some((f, tree, doc)) = found else {
        return reply(404, "resource_not_found", format!("webhook '{name}' not found"));
    };
    if !doc.get("enabled").and_then(Value::as_bool).unwrap_or(true) {
        return reply(404, "resource_not_found", format!("webhook '{name}' is disabled"));
    }
    let secret_name = doc.get("secretName").and_then(Value::as_str).unwrap_or_default();
    if !secret_name.is_empty() {
        let secret = defs::secrets(&f.dir).get(secret_name).cloned().unwrap_or_default();
        let bearer = header(headers, "authorization")
            .map(|v| v.trim_start_matches("Bearer ").trim_start_matches("bearer ").to_string())
            .unwrap_or_default();
        if secret.is_empty() || !same(bearer.as_bytes(), secret.as_bytes()) {
            return reply(401, "not_authorized", format!("webhook '{name}' rejected the delivery"));
        }
    }
    let _ = query;
    let body: Value = match serde_json::from_slice(raw) {
        Ok(v @ (Value::Object(_) | Value::Array(_))) => v,
        _ => return reply(400, "invalid_request", "the delivery body must be a JSON object or array".into()),
    };
    if let Err(wait) = rate_ok(&format!("{}/{name}", f.id)) {
        let mut r = reply(429, "rate_limited", format!("at most {RATE_PER_MIN} deliveries per minute"));
        r.headers.push(("Retry-After".into(), wait.to_string()));
        return r;
    }
    let delivery_id = header(headers, "x-github-delivery")
        .or_else(|| header(headers, "webhook-id"))
        .map(str::to_string)
        .unwrap_or_else(|| format!("sha256:{}", &super::registry::sha256(&String::from_utf8_lossy(raw))[..32]));
    let activity = automations(&tree).first().map(|a| a.activity()).unwrap_or_default();
    let (provider, event) = event_of(headers, &body);
    let claiming: Vec<Automation> = automations(&tree)
        .into_iter()
        .filter(|a| a.enabled() && !a.chat_targeted())
        .filter(|a| a.triggers().iter().any(|t| trigger_matches(t, &provider, &event, name, &body)))
        .collect();
    if claiming.is_empty() {
        // Nothing factory-side claims this delivery; 404 lets the router fall
        // through to the activity automation path (chat sessions / jobs).
        return reply(404, "resource_not_found", format!("no factory automation matched webhook '{name}'"));
    }
    let inserted = crate::db::with(root, |c| {
        c.execute(
            "INSERT OR IGNORE INTO webhook_log_entries (team, activity, webhook, delivery_id, status, outcome, bytes, created_at)
             VALUES (?1, ?2, ?3, ?4, 202, 'accepted', ?5, ?6)",
            rusqlite::params![f.team, activity, name, delivery_id, raw.len() as i64, crate::db::now_iso()],
        )
        .unwrap_or(0)
    })
    .unwrap_or(0);
    if inserted == 0 {
        return Reply { status: 202, body: json!({ "accepted": true, "duplicate": true, "deliveryId": delivery_id, "runs": [] }), headers: vec![] };
    }
    let (provider, event) = event_of(headers, &body);
    let explicit: Map<String, Value> = body.get("params").and_then(Value::as_object).cloned().unwrap_or_default();
    let mut matched = Vec::new();
    let mut runs = Vec::new();
    let mut errors = Vec::new();
    for a in &claiming {
        matched.push(a.name.clone());
        match fire(root, &f, a, "webhook", &body, &explicit, &format!("webhook:{name}")) {
            Ok(v) => runs.push(v),
            Err(e) => errors.push(json!({ "automation": a.name, "error": e.message })),
        }
    }
    let outcome = format!("matched {}", matched.join(", "));
    let first_run = runs.iter().find_map(|r| r.get("runId").and_then(Value::as_i64));
    let session_id = runs.iter().find_map(|r| r.get("sessionId").and_then(Value::as_str).map(str::to_string));
    let _ = crate::db::with(root, |c| {
        c.execute(
            "UPDATE webhook_log_entries SET outcome = ?5, run_id = ?6, session_id = ?7 WHERE team = ?1 AND activity = ?2 AND webhook = ?3 AND delivery_id = ?4",
            rusqlite::params![f.team, activity, name, delivery_id, outcome, first_run, session_id],
        )
    });
    Reply {
        status: 202,
        body: json!({ "accepted": true, "deliveryId": delivery_id, "event": { "provider": provider, "event": event }, "matched": matched, "runs": runs, "errors": errors }),
        headers: vec![],
    }
}

fn next_fire(cron: &str, from: i64) -> i64 {
    let c = cron.trim();
    if let Some(d) = c.strip_prefix("@every ") {
        let d = d.trim();
        let (num, unit) = d.split_at(d.find(|ch: char| !ch.is_ascii_digit()).unwrap_or(d.len()));
        let n: i64 = num.parse().unwrap_or(0);
        let ms = match unit {
            "s" => n * 1000,
            "m" => n * 60_000,
            "h" => n * 3_600_000,
            "d" => n * 86_400_000,
            _ => 0,
        };
        return if ms > 0 { from + ms } else { 0 };
    }
    let expanded = match c {
        "@yearly" | "@annually" => "0 0 1 1 *",
        "@monthly" => "0 0 1 * *",
        "@weekly" => "0 0 * * 0",
        "@daily" | "@midnight" => "0 0 * * *",
        "@hourly" => "0 * * * *",
        other => other,
    };
    crate::jobs::registry::next_after(expanded, from).unwrap_or(0)
}

pub fn schedule_all(root: &Path) {
    let now = crate::jobs::registry::now_ms();
    for f in defs::all(root) {
        let tree = defs::committed(&f.dir);
        for a in automations(&tree) {
            let next = match (a.enabled(), a.cron()) {
                (true, Some(cron)) if !a.chat_targeted() => next_fire(&cron, now),
                _ => 0,
            };
            let id = aid(&f, &a);
            let now_iso = crate::db::now_iso();
            let _ = crate::db::with(root, |c| {
                c.execute(
                    "INSERT INTO automation_state (automation_id, next_run_at, updated_at) VALUES (?1, ?2, ?3)
                     ON CONFLICT(automation_id) DO UPDATE SET next_run_at = CASE
                       WHEN excluded.next_run_at = 0 THEN 0
                       WHEN automation_state.next_run_at = 0 OR automation_state.next_run_at > excluded.next_run_at THEN excluded.next_run_at
                       ELSE automation_state.next_run_at END,
                       updated_at = excluded.updated_at",
                    rusqlite::params![id, next, now_iso],
                )
            });
        }
    }
}

fn tick(root: &Path) {
    let now = crate::jobs::registry::now_ms();
    for f in defs::all(root) {
        let tree = defs::committed(&f.dir);
        for a in automations(&tree).iter().filter(|a| a.enabled() && !a.chat_targeted()) {
            let Some(cron) = a.cron() else { continue };
            let id = aid(&f, a);
            let next: i64 = crate::db::with(root, |c| {
                c.query_row("SELECT next_run_at FROM automation_state WHERE automation_id = ?1", [&id], |r| r.get(0))
                    .unwrap_or(0)
            })
            .unwrap_or(0);
            if next > 0 && next <= now {
                let following = next_fire(&cron, now);
                let now_iso = crate::db::now_iso();
                let _ = crate::db::with(root, |c| {
                    c.execute("UPDATE automation_state SET next_run_at = ?2, updated_at = ?3 WHERE automation_id = ?1", rusqlite::params![id, following, now_iso])
                });
                if let Err(e) = fire(root, &f, a, "cron", &json!({ "schedule": cron }), &Map::new(), "schedule") {
                    eprintln!("automation {}/{}: {}", f.slug, a.name, e.message);
                }
            }
        }
    }
}

pub fn start(root: &Path) {
    let root = root.to_path_buf();
    std::thread::spawn(move || {
        schedule_all(&root);
        loop {
            std::thread::sleep(Duration::from_secs(20));
            tick(&root);
        }
    });
}
