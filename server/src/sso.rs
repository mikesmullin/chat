use std::collections::HashMap;
use std::path::Path;
use std::sync::{Mutex, OnceLock};

use base64::Engine as _;
use serde_json::Value;
use sha2::{Digest, Sha256};

pub struct Config {
    pub enabled: bool,
    pub provider: String,
    pub issuer: String,
    pub client_id: String,
    pub client_secret: String,
    pub redirect_uri: String,
    pub username_claim: String,
    pub groups_claim: String,
    pub allowed_groups: Vec<String>,
    pub allowed_teams: Vec<String>,
}

static INSTANCE: OnceLock<Option<std::sync::Arc<Sso>>> = OnceLock::new();

pub struct Sso {
    cfg: Config,
    endpoints: Mutex<Option<Value>>,
    states: Mutex<HashMap<String, String>>,
}

pub fn init(root: &Path) {
    let text = std::fs::read_to_string(crate::paths::data_dir(root).join("config.yaml"))
        .unwrap_or_default();
    let doc = crate::jobs::yaml::parse(&text).unwrap_or(Value::Null);
    let s = doc.get("sso").cloned().unwrap_or(Value::Null);
    let str_at = |k: &str, dft: &str| {
        s.get(k)
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|v| !v.is_empty())
            .unwrap_or(dft)
            .to_string()
    };
    let secret = str_at("client_secret", "");
    let client_secret = if let Some(name) = secret.strip_prefix("secret:") {
        crate::automations::secret_value(root, name.trim())
    } else {
        secret
    };
    let cfg = Config {
        enabled: s.get("enabled").and_then(Value::as_bool).unwrap_or(false),
        provider: str_at("provider", "oidc"),
        issuer: str_at("issuer", ""),
        client_id: str_at("client_id", ""),
        client_secret,
        redirect_uri: str_at("redirect_uri", ""),
        username_claim: str_at("username_claim", "preferred_username"),
        groups_claim: str_at("groups_claim", "groups"),
        allowed_groups: s
            .get("allowed_groups")
            .and_then(Value::as_array)
            .map(|a| {
                a.iter()
                    .filter_map(Value::as_str)
                    .map(str::to_string)
                    .collect()
            })
            .unwrap_or_default(),
        allowed_teams: s
            .get("allowed_teams")
            .and_then(Value::as_array)
            .map(|a| {
                a.iter()
                    .filter_map(Value::as_str)
                    .map(str::to_string)
                    .collect()
            })
            .unwrap_or_default(),
    };
    let usable =
        cfg.enabled && !cfg.issuer.is_empty() && !cfg.client_id.is_empty() && !cfg.redirect_uri.is_empty();
    let _ = INSTANCE.set(usable.then(|| {
        std::sync::Arc::new(Sso {
            cfg,
            endpoints: Mutex::new(None),
            states: Mutex::new(HashMap::new()),
        })
    }));
}

pub fn instance() -> Option<&'static std::sync::Arc<Sso>> {
    INSTANCE.get().and_then(|o| o.as_ref())
}

/// HTTP client that trusts an extra CA bundle when one is present (corp
/// services like keycloak.battle.net present internal-CA certs; scratch
/// containers ship no system trust store).
fn client() -> reqwest::blocking::Client {
    let mut b = reqwest::blocking::Client::builder();
    let paths = [
        std::env::var("SSO_CA_FILE").ok().filter(|s| !s.trim().is_empty()),
        Some("/etc/ssl/certs/ca-certificates.crt".to_string()),
    ];
    for p in paths.into_iter().flatten() {
        if let Ok(pem) = std::fs::read(p.trim()) {
            if let Ok(ca) = reqwest::Certificate::from_pem(&pem) {
                b = b.add_root_certificate(ca);
            }
        }
    }
    b.build().unwrap_or_default()
}

impl Sso {
    fn discovery(&self) -> Result<Value, String> {
        if let Some(v) = self.endpoints.lock().unwrap().clone() {
            return Ok(v);
        }
        let url = format!(
            "{}/.well-known/openid-configuration",
            self.cfg.issuer.trim_end_matches('/')
        );
        let v: Value = client()
            .get(&url)
            .send()
            .map_err(|e| format!("discovery request failed: {e}"))?
            .json()
            .map_err(|e| format!("discovery parse failed: {e}"))?;
        *self.endpoints.lock().unwrap() = Some(v.clone());
        Ok(v)
    }

    fn endpoint(&self, key: &str) -> Result<String, String> {
        let d = self.discovery()?;
        d.get(key)
            .and_then(Value::as_str)
            .map(str::to_string)
            .ok_or_else(|| format!("discovery missing {key}"))
    }

    pub fn authorize(&self) -> Result<String, String> {
        let endpoint = self.endpoint("authorization_endpoint")?;
        let state = random_hex(16);
        let verifier = random_hex(32);
        let mut h = Sha256::new();
        h.update(verifier.as_bytes());
        let challenge = base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(h.finalize());
        self.states.lock().unwrap().insert(state.clone(), verifier);
        Ok(format!(
            "{}?response_type=code&client_id={}&redirect_uri={}&state={}&scope=openid+profile+email&code_challenge={}&code_challenge_method=S256",
            endpoint,
            enc(&self.cfg.client_id),
            enc(&self.cfg.redirect_uri),
            enc(&state),
            enc(&challenge),
        ))
    }

    pub fn complete(&self, query: &str, ua: &str, ip: &str) -> Result<String, String> {
        let mut code = None;
        let mut state = None;
        let mut error = None;
        for part in query.split('&') {
            let (k, v) = part.split_once('=').unwrap_or((part, ""));
            match k {
                "code" => code = Some(dec(v)),
                "state" => state = Some(dec(v)),
                "error" => error = Some(dec(v)),
                _ => {}
            }
        }
        if let Some(e) = error {
            return Err(format!("identity provider returned an error: {e}"));
        }
        let code = code.ok_or("missing code")?;
        let state = state.ok_or("missing state")?;
        let verifier = self
            .states
            .lock()
            .unwrap()
            .remove(&state)
            .ok_or("unknown or expired state — sign in again")?;

        let token_endpoint = self.endpoint("token_endpoint")?;
        let client = client();
        let tok: Value = client
            .post(&token_endpoint)
            .form(&[
                ("grant_type", "authorization_code"),
                ("code", code.as_str()),
                ("redirect_uri", self.cfg.redirect_uri.as_str()),
                ("client_id", self.cfg.client_id.as_str()),
                ("client_secret", self.cfg.client_secret.as_str()),
                ("code_verifier", verifier.as_str()),
            ])
            .send()
            .map_err(|e| format!("token request failed: {e}"))?
            .json()
            .map_err(|e| format!("token parse failed: {e}"))?;
        let access = tok
            .get("access_token")
            .and_then(Value::as_str)
            .ok_or("identity provider did not return an access token")?;

        let userinfo_endpoint = self.endpoint("userinfo_endpoint")?;
        let claims: Value = client
            .get(&userinfo_endpoint)
            .bearer_auth(access)
            .send()
            .map_err(|e| format!("userinfo request failed: {e}"))?
            .json()
            .map_err(|e| format!("userinfo parse failed: {e}"))?;

        let mut username: Option<String> = None;
        for claim in [
            self.cfg.username_claim.as_str(),
            "preferred_username",
            "email",
            "sub",
        ] {
            if let Some(v) = claims.get(claim).and_then(Value::as_str).map(str::trim) {
                if !v.is_empty() {
                    username = Some(v.to_string());
                    break;
                }
            }
        }
        let username = username.ok_or("identity provider returned no usable username claim")?;

        let groups: Vec<String> = match claims.get(self.cfg.groups_claim.as_str()) {
            Some(Value::Array(a)) => a.iter().filter_map(Value::as_str).map(str::to_string).collect(),
            Some(Value::String(s)) => s.split(',').map(|g| g.trim().to_string()).filter(|g| !g.is_empty()).collect(),
            _ => Vec::new(),
        };
        if !self.cfg.allowed_groups.is_empty()
            && !groups.iter().any(|g| self.cfg.allowed_groups.iter().any(|w| w == g))
        {
            return Err(format!(
                "{username} is not a member of any required group"
            ));
        }

        if !self.cfg.allowed_teams.is_empty()
            && !crate::teams::is_member_of_any(&crate::api::project_root(), &self.cfg.allowed_teams, &username)
        {
            return Err(format!(
                "{username}: ask your admin to add you to the team members list"
            ));
        }

        let fingerprint = format!("sso:{}", self.cfg.provider);
        let cookie = crate::auth::establish(&username, &fingerprint, ua, ip)
            .map_err(|(_, e)| e)?
            .0;
        Ok(cookie)
    }
}

fn random_hex(bytes: usize) -> String {
    use rand::Rng as _;
    let mut buf = vec![0u8; bytes];
    rand::rng().fill_bytes(&mut buf);
    buf.iter().map(|b| format!("{b:02x}")).collect()
}

fn enc(s: &str) -> String {
    let mut out = String::new();
    for b in s.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(b as char)
            }
            _ => out.push_str(&format!("%{b:02X}")),
        }
    }
    out
}

fn dec(s: &str) -> String {
    let b = s.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        match b[i] {
            b'%' if i + 2 < b.len() => {
                if let Ok(v) = u8::from_str_radix(&s[i + 1..i + 3], 16) {
                    out.push(v);
                    i += 3;
                    continue;
                }
                out.push(b[i]);
                i += 1;
            }
            b'+' => {
                out.push(b' ');
                i += 1;
            }
            _ => {
                out.push(b[i]);
                i += 1;
            }
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}