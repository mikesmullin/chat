//! aigw catalog — the single source of models when `AIGW_URL` is set.
//!
//! Env:
//!   AIGW_URL      e.g. `http://127.0.0.1:1234` or `https://10.1.10.49:1234`.
//!                 Unset ⇒ chat keeps the legacy agl-config model list.
//!   AIGW_CA_FILE  PEM CA for a self-signed aigw TLS cert. Defaults to
//!                 `~/.config/aigw/ca.pem` when that file exists (the seed
//!                 copies it next to the config).
//!
//! The catalog is cached (TTL) and served stale-first on fetch failure, so a
//! transient aigw outage degrades instead of breaking the picker.

use std::time::{Duration, Instant};

use serde_json::{json, Value};

const TTL: Duration = Duration::from_secs(30);

pub fn url() -> Option<String> {
    std::env::var("AIGW_URL")
        .ok()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
}

fn ca_pem() -> Option<Vec<u8>> {
    let path = std::env::var("AIGW_CA_FILE")
        .ok()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .or_else(|| {
            let home = std::env::var("HOME").ok()?;
            let p = std::path::Path::new(&home).join(".config/aigw/ca.pem");
            p.is_file().then(|| p.to_string_lossy().to_string())
        })?;
    std::fs::read(&path).ok()
}

fn client() -> Option<reqwest::blocking::Client> {
    client_with(Duration::from_secs(5))
}

fn client_with(timeout: Duration) -> Option<reqwest::blocking::Client> {
    let mut b = reqwest::blocking::Client::builder()
        .timeout(timeout)
        .connect_timeout(Duration::from_secs(2));
    if let Some(pem) = ca_pem() {
        if let Ok(ca) = reqwest::Certificate::from_pem(&pem) {
            b = b.add_root_certificate(ca);
        }
    }
    b.build().ok()
}

/// Map aigw's `/v1/models` payload to the chat app contract:
/// `{default_model, models: [refs]}` (disabled entries dropped).
pub fn map_catalog(v: &Value) -> Value {
    let data = v.get("data").and_then(|d| d.as_array()).cloned().unwrap_or_default();
    let default_ref: Option<String> = data
        .iter()
        .find(|e| e.get("default").and_then(|d| d.as_bool()) == Some(true))
        .and_then(|e| e.get("id"))
        .and_then(|i| i.as_str())
        .map(str::to_string)
        .or_else(|| {
            data.first()
                .and_then(|e| e.get("root"))
                .and_then(|r| r.as_str())
                .map(str::to_string)
        });
    let models: Vec<String> = data
        .iter()
        .filter(|e| e.get("enabled").and_then(|x| x.as_bool()) != Some(false))
        .filter(|e| e.get("id").and_then(|i| i.as_str()) != Some("default"))
        .filter_map(|e| e.get("id").and_then(|i| i.as_str()).map(str::to_string))
        .collect();
    let mut models = models;
    if let Some(d) = default_ref.as_deref() {
        if d != "default"
            && !models.iter().any(|m| m == d)
            && data
                .iter()
                .any(|e| e.get("id").and_then(|i| i.as_str()) == Some(d))
        {
            models.push(d.to_string());
        }
    }
    json!({ "default_model": default_ref.unwrap_or_default(), "models": models })
}

struct Cache {
    at: Instant,
    body: Value,
}

static CACHE: std::sync::Mutex<Option<Cache>> = std::sync::Mutex::new(None);

fn fetch_from(base: &str) -> Option<Value> {
    let client = client()?;
    let resp = client
        .get(format!("{}/v1/models", base.trim_end_matches('/')))
        .send()
        .ok()?;
    if !resp.status().is_success() {
        return None;
    }
    let v: Value = resp.json().ok()?;
    Some(map_catalog(&v))
}

/// Fetch with TTL cache; returns None on failure (caller falls back).
pub fn catalog() -> Option<Value> {
    let base = url()?;
    if let Some(c) = CACHE.lock().unwrap().as_ref() {
        if c.at.elapsed() < TTL {
            return Some(c.body.clone());
        }
    }
    let body = fetch_from(&base)?;
    *CACHE.lock().unwrap() = Some(Cache {
        at: Instant::now(),
        body: body.clone(),
    });
    Some(body)
}

/// Fresh fetch, else stale cache (degrade, don't break).
pub fn catalog_or_stale() -> Option<Value> {
    if let Some(fresh) = catalog() {
        return Some(fresh);
    }
    CACHE.lock().unwrap().as_ref().map(|c| c.body.clone())
}

fn base() -> Option<String> {
    url().map(|u| u.trim_end_matches('/').to_string())
}

fn get(path: &str) -> Option<(u16, String)> {
    let base = base()?;
    let resp = client()?
        .get(format!("{base}{path}"))
        .send()
        .ok()?;
    let status = resp.status().as_u16();
    let text = resp.text().ok()?;
    Some((status, text))
}

pub fn state() -> Value {
    if base().is_none() {
        return json!({"available": false, "error": "AIGW_URL is not set"});
    }
    match get("/state") {
        Some((200, text)) => match serde_json::from_str::<Value>(&text) {
            Ok(v) => json!({"available": true, "state": v}),
            Err(e) => json!({"available": false, "error": e.to_string()}),
        },
        Some((status, text)) => json!({"available": false, "status": status, "error": text}),
        None => json!({"available": false, "error": "aigw unreachable"}),
    }
}

fn labels_of(raw: &str) -> Vec<(String, String)> {
    let mut out = Vec::new();
    for part in raw.split(',') {
        let Some((k, v)) = part.split_once('=') else { continue };
        let v = v.trim().trim_matches('"').replace("\\\"", "\"");
        out.push((k.trim().to_string(), v));
    }
    out
}

fn label<'a>(labels: &'a [(String, String)], name: &str) -> &'a str {
    labels
        .iter()
        .find(|(k, _)| k == name)
        .map(|(_, v)| v.as_str())
        .unwrap_or_default()
}

pub fn parse_prometheus(text: &str) -> Value {
    let mut cpu = 0.0f64;
    let mut mem_total = 0f64;
    let mut mem_used = 0f64;
    let mut uptime = 0f64;
    let mut disks: Vec<Value> = Vec::new();
    let mut gpus: Vec<Value> = Vec::new();
    let mut models: Vec<Value> = Vec::new();
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let Some((head, value)) = line.rsplit_once(' ') else {
            continue;
        };
        let Ok(value) = value.trim().parse::<f64>() else {
            continue;
        };
        let (name, labels) = match head.split_once('{') {
            Some((name, rest)) => (name, labels_of(rest.trim_end_matches('}'))),
            None => (head, Vec::new()),
        };
        match name {
            "host_cpu_usage_ratio" => cpu = value,
            "host_mem_bytes" => match label(&labels, "which") {
                "total" => mem_total = value,
                "used" => mem_used = value,
                _ => {}
            },
            "host_disk_bytes" => {
                let mp = label(&labels, "mountpoint").to_string();
                let idx = disks
                    .iter()
                    .position(|d| d.get("mount").and_then(Value::as_str) == Some(mp.as_str()));
                let idx = match idx {
                    Some(i) => i,
                    None => {
                        disks.push(json!({"mount": mp, "total": 0.0, "used": 0.0}));
                        disks.len() - 1
                    }
                };
                let key = label(&labels, "which");
                if disks[idx].get(key).is_some() {
                    disks[idx][key] = json!(value);
                }
            }
            "gpu_utilization_ratio" | "gpu_mem_bytes" | "gpu_temp_celsius" | "gpu_power_watts" => {
                let gpu = label(&labels, "gpu").to_string();
                let idx = match gpus
                    .iter()
                    .position(|g| g.get("gpu").and_then(Value::as_str) == Some(gpu.as_str()))
                {
                    Some(i) => i,
                    None => {
                        gpus.push(json!({"gpu": gpu}));
                        gpus.len() - 1
                    }
                };
                match name {
                    "gpu_utilization_ratio" => gpus[idx]["util"] = json!(value),
                    "gpu_temp_celsius" => gpus[idx]["temp"] = json!(value),
                    "gpu_power_watts" => gpus[idx]["power"] = json!(value),
                    _ => match label(&labels, "which") {
                        "total" => gpus[idx]["memTotal"] = json!(value),
                        "used" => gpus[idx]["memUsed"] = json!(value),
                        _ => {}
                    },
                }
            }
            "aigw_uptime_seconds" => uptime = value,
            "aigw_model_in_flight" | "aigw_model_waiting" => {
                let r = label(&labels, "ref").to_string();
                let idx = match models
                    .iter()
                    .position(|m| m.get("ref").and_then(Value::as_str) == Some(r.as_str()))
                {
                    Some(i) => i,
                    None => {
                        models.push(json!({"ref": r, "inFlight": 0.0, "waiting": 0.0}));
                        models.len() - 1
                    }
                };
                let key = if name == "aigw_model_in_flight" { "inFlight" } else { "waiting" };
                models[idx][key] = json!(value);
            }
            _ => {}
        }
    }
    json!({
        "cpu": cpu,
        "mem": {"total": mem_total, "used": mem_used},
        "disks": disks,
        "gpus": gpus,
        "models": models,
        "uptime": uptime,
    })
}

const HISTORY: usize = 120;

fn history() -> &'static std::sync::Mutex<std::collections::VecDeque<Value>> {
    static H: std::sync::OnceLock<std::sync::Mutex<std::collections::VecDeque<Value>>> =
        std::sync::OnceLock::new();
    H.get_or_init(|| std::sync::Mutex::new(std::collections::VecDeque::new()))
}

fn history_of(samples: &std::collections::VecDeque<Value>) -> Value {
    let mut cpu: Vec<Value> = Vec::new();
    let mut mem_used: Vec<Value> = Vec::new();
    let mut gpus: Vec<Value> = Vec::new();
    for s in samples {
        cpu.push(s.get("cpu").cloned().unwrap_or(json!(0.0)));
        mem_used.push(s.pointer("/mem/used").cloned().unwrap_or(json!(0.0)));
        if let Some(rows) = s.get("gpus").and_then(Value::as_array) {
            for g in rows {
                let id = g.get("gpu").and_then(Value::as_str).unwrap_or_default().to_string();
                let idx = match gpus
                    .iter()
                    .position(|x| x.get("gpu").and_then(Value::as_str) == Some(id.as_str()))
                {
                    Some(i) => i,
                    None => {
                        gpus.push(json!({"gpu": id, "util": [], "memUsed": []}));
                        gpus.len() - 1
                    }
                };
                let util = g.get("util").cloned().unwrap_or(json!(0.0));
                let used = g.get("memUsed").cloned().unwrap_or(json!(0.0));
                if let Some(arr) = gpus[idx].get_mut("util").and_then(Value::as_array_mut) {
                    arr.push(util);
                }
                if let Some(arr) = gpus[idx].get_mut("memUsed").and_then(Value::as_array_mut) {
                    arr.push(used);
                }
            }
        }
    }
    json!({"cpu": cpu, "memUsed": mem_used, "gpus": gpus})
}

pub fn metrics() -> Value {
    if base().is_none() {
        return json!({"available": false, "error": "AIGW_URL is not set"});
    }
    let Some((status, text)) = get("/metrics") else {
        return json!({"available": false, "error": "aigw unreachable"});
    };
    if status != 200 {
        return json!({"available": false, "status": status, "error": text});
    }
    let sample = parse_prometheus(&text);
    let mut guard = history().lock().unwrap();
    if guard.len() >= HISTORY {
        guard.pop_front();
    }
    guard.push_back(sample.clone());
    let hist = history_of(&guard);
    drop(guard);
    let mut out = sample;
    if let Some(map) = out.as_object_mut() {
        map.insert("available".into(), json!(true));
        map.insert("history".into(), hist);
    }
    out
}

pub fn logs_index() -> Value {
    if base().is_none() {
        return json!({"available": false, "error": "AIGW_URL is not set"});
    }
    match get("/logs") {
        Some((200, text)) => match serde_json::from_str::<Value>(&text) {
            Ok(v) => {
                let mut out = v;
                if let Some(map) = out.as_object_mut() {
                    map.insert("available".into(), json!(true));
                }
                out
            }
            Err(e) => json!({"available": false, "error": e.to_string()}),
        },
        Some((status, text)) => json!({"available": false, "status": status, "error": text}),
        None => json!({"available": false, "error": "aigw unreachable"}),
    }
}

pub fn log_tail(alias: &str, lines: u32) -> (u16, String) {
    if base().is_none() {
        return (503, "AIGW_URL is not set".to_string());
    }
    let path = format!("/logs/{}?lines={}", alias.replace('/', ""), lines.clamp(1, 2000));
    match get(&path) {
        Some((status, text)) => (status, text),
        None => (502, "aigw unreachable".to_string()),
    }
}

fn admin_post(path: &str) -> (u16, Value) {
    let Some(base) = base() else {
        return (503, json!({"ok": false, "error": "AIGW_URL is not set"}));
    };
    let Some(client) = client_with(std::time::Duration::from_secs(70)) else {
        return (503, json!({"ok": false, "error": "aigw client unavailable"}));
    };
    match client.post(format!("{base}{path}")).send() {
        Ok(resp) => {
            let status = resp.status().as_u16();
            let body = resp.json::<Value>().unwrap_or(Value::Null);
            (status, body)
        }
        Err(e) => (502, json!({"ok": false, "error": e.to_string()})),
    }
}

pub fn preset_start(alias: &str, block_secs: u32) -> (u16, Value) {
    admin_post(&format!("/admin/presets/{alias}/start?block_secs={block_secs}"))
}

pub fn preset_stop(alias: &str) -> (u16, Value) {
    admin_post(&format!("/admin/presets/{alias}/stop"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{BufRead, BufReader, Write};
    use std::net::TcpListener;

    /// Canned aigw `/v1/models` payload (shape verified against the smoke test).
    fn canned() -> Value {
        json!({
            "object": "list",
            "data": [
                {"id": "default", "object": "model", "created": 0, "owned_by": "aigw", "root": "local:fake1"},
                {"id": "local:fake1", "object": "model", "created": 0, "owned_by": "aigw", "kind": "local", "enabled": true, "default": true},
                {"id": "local:fake2", "object": "model", "created": 0, "owned_by": "aigw", "kind": "local", "enabled": false},
                {"id": "fakremote:echo", "object": "model", "created": 0, "owned_by": "aigw", "kind": "remote", "enabled": true}
            ]
        })
    }

    #[test]
    fn maps_catalog_to_app_contract() {
        let v = map_catalog(&canned());
        assert_eq!(v["default_model"], json!("local:fake1"));
        let models = v["models"].as_array().unwrap();
        let ids: Vec<&str> = models.iter().map(|m| m.as_str().unwrap()).collect();
        assert_eq!(ids, vec!["local:fake1", "fakremote:echo"]); // disabled fake2 dropped, synthetic default dropped
    }

    #[test]
    fn fetches_from_mock_server() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();
        let body = canned().to_string();
        std::thread::spawn(move || {
            for stream in listener.incoming() {
                let Ok(mut stream) = stream else { continue };
                let mut reader = BufReader::new(stream.try_clone().unwrap());
                let mut line = String::new();
                let _ = reader.read_line(&mut line);
                // drain headers
                loop {
                    let mut h = String::new();
                    if reader.read_line(&mut h).unwrap_or(0) <= 2 {
                        break;
                    }
                    if h.trim().is_empty() {
                        break;
                    }
                }
                let resp = format!(
                    "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                    body.len(),
                    body
                );
                let _ = stream.write_all(resp.as_bytes());
                let _ = stream.flush();
            }
        });
        let got = fetch_from(&format!("http://{addr}"));
        let got = got.expect("mock fetch");
        assert_eq!(got["default_model"], json!("local:fake1"));
        assert_eq!(got["models"].as_array().unwrap().len(), 2);
    }
}
