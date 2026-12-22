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

fn client_with(base: &str, timeout: Duration) -> Option<reqwest::blocking::Client> {
    use reqwest::header::{HeaderMap, HeaderValue, AUTHORIZATION};

    let mut b = reqwest::blocking::Client::builder()
        .timeout(timeout)
        .connect_timeout(Duration::from_secs(5));
    if base.starts_with("https://") {
        if let Some(key) = std::env::var("AIGW_API_KEY").ok().filter(|k| !k.trim().is_empty()) {
            let Ok(mut value) = HeaderValue::from_str(&format!("Bearer {}", key.trim())) else {
                eprintln!("chat: invalid AIGW_API_KEY header value");
                return None;
            };
            value.set_sensitive(true);
            let mut headers = HeaderMap::new();
            headers.insert(AUTHORIZATION, value);
            b = b.default_headers(headers).redirect(reqwest::redirect::Policy::none());
        }
    }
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

/// The model the judges judge with. A System One decision model answers
/// typed questions in one forward pass: no prose, no agent session.
pub fn judge_model() -> String {
    "local:h2o-lightning-4b".to_string()
}

/// Which decision adapter a model needs: a System One (`jev`) preset answers
/// typed questions in one pass, while an LLM preset is asked the same questions
/// through agl's LLM decider. Preset capabilities come from aigw's `/state`;
/// remote models are LLMs.
pub fn model_via(model: &str) -> agl::agent::DecisionVia {
    let alias = model.strip_prefix("local:").unwrap_or(model);
    let st = state();
    if let Some(p) = st
        .pointer("/state/presets")
        .and_then(Value::as_array)
        .and_then(|list| {
            list.iter()
                .find(|p| p.get("alias").and_then(Value::as_str) == Some(alias))
        })
    {
        if p.get("jev").and_then(Value::as_bool) == Some(true) {
            return agl::agent::DecisionVia::SystemOne;
        }
        if p.get("llm").and_then(Value::as_bool) == Some(true) {
            return agl::agent::DecisionVia::Llm;
        }
    }
    if model == judge_model() || alias == "h2o-lightning-4b" {
        agl::agent::DecisionVia::SystemOne
    } else {
        agl::agent::DecisionVia::Llm
    }
}

/// Make sure the preset serving `model` is running (swapping if needed).
pub fn ensure_running(model: &str) -> Result<(), String> {
    let base = url().ok_or_else(|| "AIGW_URL is not set".to_string())?;
    ensure_preset(&base, model, 240)
}

/// Presets are exclusive on this host: asking for one may have to evict
/// whatever holds the GPU. `/admin/presets/<alias>/start` registers that swap
/// and (with `block_secs`) waits; `/v1/systemone` on its own only ever queues
/// behind the gate and gives up with `preset_not_running`.
fn ensure_preset(base: &str, model: &str, block_secs: u64) -> Result<(), String> {
    let Some(alias) = model.strip_prefix("local:") else {
        return Ok(());
    };
    if lifecycle_state()?.is_none() {
        return Ok(());
    }
    let client = client_with(base, Duration::from_secs(block_secs + 30))
        .ok_or_else(|| "could not build the aigw client".to_string())?;
    let mut last = String::new();
    for attempt in 0..6 {
        let resp = client
            .post(format!(
                "{}/admin/presets/{alias}/start?block_secs={block_secs}",
                base.trim_end_matches('/')
            ))
            .send()
            .map_err(|e| e.to_string())?;
        let status = resp.status();
        let text = resp.text().map_err(|e| e.to_string())?;
        if status.is_success() && !text.contains("pending_swap") {
            return Ok(());
        }
        last = format!("aigw preset start {}: {}", status.as_u16(), text);
        // A swap is in flight (`pending_swap`), or the preset we want was just
        // evicted while another finishes loading ("is stopping"). Both are
        // transient: wait for the phase to settle, then ask again.
        let deadline = Instant::now() + Duration::from_secs(block_secs.min(240));
        loop {
            std::thread::sleep(Duration::from_secs(3));
            let phase = phase_of(alias);
            if phase == "running" {
                return Ok(());
            }
            if Instant::now() > deadline {
                break;
            }
        }
        if attempt >= 5 {
            break;
        }
    }
    Err(last)
}

fn phase_of(alias: &str) -> String {
    let Ok(Some(v)) = lifecycle_state() else {
        return String::new();
    };
    v.get("presets")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .find(|p| p.get("alias").and_then(Value::as_str) == Some(alias))
        .and_then(|p| p.get("phase"))
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_string()
}

/// Is the preset already serving? Sampling uses this so a background judge
/// never evicts the model a person is chatting with.
pub fn preset_running(model: &str) -> bool {
    model.strip_prefix("local:").is_some_and(|alias| phase_of(alias) == "running")
}

/// POST `/v1/systemone` on aigw. A System One model answers typed questions in
/// one forward pass: no prose, no chat session. `session`/`turn` attribute the
/// flight to this run so the gate and `/admin/abort` can release it.
pub fn systemone(
    model: &str,
    session: &str,
    turn: &str,
    body: &Value,
) -> Result<Value, String> {
    let base = url().ok_or_else(|| "AIGW_URL is not set".to_string())?;
    ensure_preset(&base, model, 240)?;
    let client = client_with(&base, Duration::from_secs(300))
        .ok_or_else(|| "could not build the aigw client".to_string())?;
    let mut payload = body.clone();
    if let Some(obj) = payload.as_object_mut() {
        obj.insert("model".into(), Value::String(model.to_string()));
    }
    let url = format!("{}/v1/systemone", base.trim_end_matches('/'));
    let mut last = String::new();
    for attempt in 0..12 {
        let resp = client
            .post(&url)
            .header("x-aigw-model", model)
            .header("x-aigw-session", session)
            .header("x-aigw-turn", turn)
            .json(&payload)
            .send()
            .map_err(|e| e.to_string())?;
        let status = resp.status();
        let text = resp.text().map_err(|e| e.to_string())?;
        if status.is_success() {
            return serde_json::from_str(&text).map_err(|e| e.to_string());
        }
        last = format!("aigw {}: {}", status.as_u16(), text);
        if status.as_u16() != 503 || !text.contains("preset_not_running") {
            break;
        }
        if let Some(alias) = model.strip_prefix("local:") {
            if attempt == 0 || attempt % 4 == 0 {
                let _ = ensure_preset(&base, model, 60);
            }
            let _ = phase_of(alias);
        }
        std::thread::sleep(Duration::from_secs(5));
    }
    Err(last)
}

struct Cache {
    at: Instant,
    body: Value,
}

static CACHE: std::sync::Mutex<Option<Cache>> = std::sync::Mutex::new(None);

fn catalog_json(base: &str, path: &str) -> Option<Value> {
    let client = client_with(base, Duration::from_secs(20))?;
    let resp = client.get(format!("{}{path}", base.trim_end_matches('/')))
        .send().map_err(|e| eprintln!("chat: aigw GET {path}: {}", e.without_url())).ok()?;
    if !resp.status().is_success() {
        eprintln!("chat: aigw GET {path}: HTTP {}", resp.status());
        return None;
    }
    resp.json().map_err(|_| eprintln!("chat: aigw GET {path}: invalid JSON")).ok()
}

fn fetch_from(base: &str) -> Option<Value> {
    let v = catalog_json(base, "/v1/models")?;
    if !v["data"].is_array() {
        eprintln!("chat: aigw GET /v1/models: missing data array");
        return None;
    }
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

fn lifecycle_state() -> Result<Option<Value>, String> {
    use std::sync::{Arc, OnceLock};
    static GATEWAY: OnceLock<Option<Arc<angela::aigw::Aigw>>> = OnceLock::new();
    let gateway = GATEWAY.get_or_init(angela::aigw::from_env)
        .as_deref()
        .ok_or("AIGW_URL is not set")?;
    gateway.state().map(Some).ok_or_else(|| "could not fetch aigw state".to_string())
}

pub fn state() -> Value {
    match lifecycle_state() {
        Ok(Some(v)) => json!({"available": true, "state": v}),
        Ok(None) => json!({"available": false, "lifecycle": "gateway"}),
        Err(e) => json!({"available": false, "error": e}),
    }
}

static SPEC_CACHE: std::sync::Mutex<Option<(Instant, Value)>> = std::sync::Mutex::new(None);

/// Map model refs (e.g. `local:qwen4-...`) to their aigw preset capabilities
/// (`llm` / `vlm` / `jev`), sourced from aigw's `/state`.
pub fn specializations() -> Value {
    if let Some((at, body)) = SPEC_CACHE.lock().unwrap().as_ref() {
        if at.elapsed() < TTL {
            return body.clone();
        }
    }
    let Ok(Some(v)) = lifecycle_state() else { return json!({}); };
    let mut out = serde_json::Map::new();
    if let Some(presets) = v.get("presets").and_then(Value::as_array) {
        for p in presets {
            let alias = p.get("alias").and_then(Value::as_str).unwrap_or("");
            if alias.is_empty() {
                continue;
            }
            let flags = json!({
                "llm": p.get("llm").and_then(Value::as_bool).unwrap_or(false),
                "vlm": p.get("vlm").and_then(Value::as_bool).unwrap_or(false),
                "jev": p.get("jev").and_then(Value::as_bool).unwrap_or(false),
            });
            out.insert(format!("local:{alias}"), flags.clone());
            out.insert(alias.to_string(), flags);
        }
    }
    let body = Value::Object(out);
    *SPEC_CACHE.lock().unwrap() = Some((Instant::now(), body.clone()));
    body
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

/// A model's price, USD per million tokens.
#[derive(Debug, Clone, Copy, Default)]
pub struct Price {
    pub input: f64,
    pub output: f64,
    pub cache_read: f64,
}

impl Price {
    pub fn cost(&self, input_tokens: u64, output_tokens: u64, cache_read_tokens: u64) -> f64 {
        (input_tokens as f64 * self.input
            + output_tokens as f64 * self.output
            + cache_read_tokens as f64 * self.cache_read)
            / 1_000_000.0
    }
}

fn price_from(v: &Value) -> Price {
    Price {
        input: v.get("input").and_then(Value::as_f64).unwrap_or(0.0),
        output: v.get("output").and_then(Value::as_f64).unwrap_or(0.0),
        cache_read: v.get("cacheRead").and_then(Value::as_f64).unwrap_or(0.0),
    }
}

static PRICES: std::sync::Mutex<Option<(Instant, Value)>> = std::sync::Mutex::new(None);

/// `GET /v1/prices` — the whole price table, cached with the catalogue's TTL.
fn price_table() -> Option<Value> {
    let base = url()?;
    if let Some((at, body)) = PRICES.lock().unwrap().as_ref() {
        if at.elapsed() < TTL {
            return Some(body.clone());
        }
    }
    let body = catalog_json(&base, "/v1/prices")?;
    *PRICES.lock().unwrap() = Some((Instant::now(), body.clone()));
    Some(body)
}

/// Price for one model reference; free when aigw doesn't list it.
pub fn price_of(model: &str) -> Price {
    price_table()
        .and_then(|t| t.get("prices").and_then(|p| p.get(model)).cloned())
        .map(|v| price_from(&v))
        .unwrap_or_default()
}

/// One non-streaming completion straight to a model, bypassing the agent layer.
/// Benchmarks measure configurations, not agents — and this is the only path
/// that reports `usage` for the call, which is what spend is computed from.
pub fn completion(
    model: &str,
    session: &str,
    turn: &str,
    prompt: &str,
    max_tokens: u32,
) -> Result<Value, String> {
    let base = url().ok_or_else(|| "AIGW_URL is not set".to_string())?;
    ensure_preset(&base, model, 240)?;
    let client = client_with(&base, Duration::from_secs(600))
        .ok_or_else(|| "could not build the aigw client".to_string())?;
    let body = json!({
        "model": model,
        "messages": [{ "role": "user", "content": prompt }],
        "max_tokens": max_tokens,
        "temperature": 0,
        "stream": false,
    });
    let mut last = String::new();
    for attempt in 0..12 {
        let resp = client
            .post(format!("{}/v1/chat/completions", base.trim_end_matches('/')))
            .header("x-aigw-model", model)
            .header("x-aigw-session", session)
            .header("x-aigw-turn", turn)
            .json(&body)
            .send()
            .map_err(|e| e.to_string())?;
        let status = resp.status();
        let text = resp.text().map_err(|e| e.to_string())?;
        if status.is_success() {
            return serde_json::from_str(&text).map_err(|e| e.to_string());
        }
        last = format!("aigw {}: {}", status.as_u16(), text);
        if status.as_u16() != 503 || !text.contains("preset_not_running") {
            break;
        }
        if attempt == 0 || attempt % 4 == 0 {
            let _ = ensure_preset(&base, model, 60);
        }
        std::thread::sleep(Duration::from_secs(5));
    }
    Err(last)
}
