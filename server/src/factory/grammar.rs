use std::collections::{BTreeMap, BTreeSet};

use serde_json::{Map, Value};

use crate::err::ApiError;

pub fn parse_factory_yaml(text: &str) -> Result<Value, ApiError> {
    crate::jobs::yaml::parse(text).map_err(ApiError::validation)
}

pub struct Problem {
    pub path: String,
    pub message: String,
}

impl Problem {
    pub fn new(path: impl Into<String>, message: impl Into<String>) -> Self {
        Self {
            path: path.into(),
            message: message.into(),
        }
    }
    pub fn json(&self) -> Value {
        serde_json::json!({ "path": self.path, "message": self.message })
    }
}

pub const SCHEMA_VERSIONS: &[&str] = &["v1alpha1", "v1alpha2", "0.1"];

pub const RESERVED_STAGES: &[&str] = &["start", "end", "foreman"];

const FACTORY_KEYS: &[&str] = &[
    "apiVersion",
    "kind",
    "networkPolicy",
    "schemaVersion",
    "benchmarkRepoSubstitutions",
    "name",
    "description",
    "github",
    "experimental",
    "alias",
    "credentialStrategy",
    "compactOnCacheTTLExpiry",
    "restrictFollowupsToStarter",
    "allowServiceAccountFollowups",
    "automations",
    "codeForges",
    "repositories",
    "secrets",
    "mcpServers",
    "hooks",
    "cloudProviders",
    "providers",
    "integrations",
    "workerDefaults",
    "agentDefaults",
    "judgeDefaults",
    "selfImprovement",
    "blueprint",
    "coordinatorAgent",
    "harnessProject",
    "params",
    "env",
    "routing",
    "decision",
];

const AGENT_KEYS: &[&str] = &[
    "mcp",
    "tools",
    "allowlist",
    "toolAcl",
    "isolation",
    "sandbox",
    "accentColor",
    "icon",
    "extends",
    "params",
    "networkPolicy",
    "prewarmedPool",
    "description",
    "workerRole",
    "agentType",
    "credentialStrategy",
    "spawnableBy",
    "model",
    "harness",
    "runner",
    "environmentId",
    "secrets",
    "mcpServers",
    "workerHost",
    "computerUseModel",
    "idleTimeoutMinutes",
    "required_repos",
    "requiredRepos",
    "hooks",
];

const AUTOMATION_KEYS: &[&str] = &[
    "name",
    "enabled",
    "team",
    "activity",
    "params",
    "request",
    "requester",
    "note",
    "continueExistingConversation",
    "worker",
    "harness",
    "runner",
    "environmentId",
    "secrets",
    "mcpServers",
    "workerHost",
    "computerUseModel",
    "idleTimeoutMinutes",
    "required_repos",
    "requiredRepos",
    "triggers",
    "stage",
    "extends",
];

pub const STAGE_TARGET_FORBIDDEN: &[&str] = &[
    "model",
    "harness",
    "runner",
    "secrets",
    "mcpServers",
    "requiredRepos",
    "required_repos",
];

const JUDGE_KEYS: &[&str] = &[
    "scope_mode",
    "scopeMode",
    "name",
    "description",
    "runner",
    "secrets",
    "mcpServers",
    "workers",
    "agents",
    "output",
    "labels",
    "passingScore",
    "samplingRate",
    "model",
    "selfImprovement",
    "stages",
    "extends",
];

const BENCHMARK_KEYS: &[&str] = &[
    "apiVersion",
    "kind",
    "metadata",
    "spec",
];

const EXERCISE_KEYS: &[&str] = &[
    "apiVersion",
    "kind",
    "metadata",
    "spec",
];

const RUNNER_KEYS: &[&str] = &[
    "apiVersion",
    "kind",
    "prewarmedPool",
    "workerHost",
    "capabilities",
    "description",
    "setupCommands",
    "instanceShape",
    "failureSessionRetentionMinutes",
    "platform",
    "extends",
];

const ROUTER_KEYS: &[&str] = &["name", "type", "default", "routing", "extends"];

const SKILL_REF_KEYS: &[&str] = &["source", "include", "exclude"];

const SI_AGENT_KEYS: &[&str] = &["model", "runner", "secrets", "mcpServers", "spawnableBy"];

const WEBHOOK_KEYS: &[&str] = &["apiVersion", "kind", "secretName", "enabled"];

pub const WEBHOOK_AUTH_MODES: &[&str] = &["token", "url_token", "url-token", "signature"];

const CREDENTIAL_HEADERS: &[&str] = &["authorization", "cookie", "proxy-authorization", "set-cookie"];

const CRON_DESCRIPTORS: &[&str] = &[
    "@yearly",
    "@annually",
    "@monthly",
    "@weekly",
    "@daily",
    "@midnight",
    "@hourly",
];

pub fn classify(path: &str) -> (&'static str, String) {
    let segments: Vec<&str> = path.split('/').collect();
    if segments.iter().any(|s| s.starts_with('.') || s.is_empty()) {
        return ("unrelated", String::new());
    }
    if path == "factory.yaml" {
        return ("factory", String::new());
    }
    if segments.len() == 2 && segments[0] == "stages" && segments[1].ends_with(".md") {
        return ("stage_prompt", segments[1].trim_end_matches(".md").to_string());
    }
    if segments.len() == 2 && segments[0] == "skills" && segments[1].ends_with(".yaml") {
        return ("skill_reference", String::new());
    }
    if segments.len() >= 2 && segments[0] == "skills" {
        return ("skill", String::new());
    }
    if segments.len() == 4 && (segments[0] == "agents" || segments[0] == "workers") && segments[2] == "skills" && segments[3].ends_with(".yaml") {
        return ("skill_reference", segments[1].to_string());
    }
    if segments.len() >= 4 && (segments[0] == "agents" || segments[0] == "workers") && segments[2] == "skills" {
        return ("skill", String::new());
    }
    if segments.len() == 3 && segments[0] == "agents" && segments[2] == "agent.md" {
        return ("agent", segments[1].to_string());
    }
    if segments.len() == 3 && segments[0] == "workers" && (segments[2] == "worker.md" || segments[2] == "agent.md") {
        return ("worker", segments[1].to_string());
    }
    if segments.len() == 2 && segments[0] == "workers" && segments[1].ends_with(".md") {
        return ("worker", segments[1].trim_end_matches(".md").to_string());
    }
    if segments.len() == 2 && segments[0] == "agents" && segments[1].ends_with(".md") {
        return ("agent", segments[1].trim_end_matches(".md").to_string());
    }
    if segments.len() == 3 && segments[0] == "automations" && segments[2] == "automation.md" {
        return ("automation", segments[1].to_string());
    }
    if segments.len() == 2 && segments[0] == "automations" && segments[1].ends_with(".md") {
        let name = segments[1].trim_end_matches(".md");
        return ("automation", name.to_string());
    }
    if segments.len() == 2 && segments[0] == "runners" && segments[1].ends_with(".yaml") {
        let name = segments[1].trim_end_matches(".yaml");
        return ("runner", name.to_string());
    }
    if segments.len() == 3 && segments[0] == "judges" && segments[2] == "judge.md" {
        return ("judge", segments[1].to_string());
    }
    if segments.len() == 2 && segments[0] == "judges" && segments[1].ends_with(".md") {
        return ("judge", segments[1].trim_end_matches(".md").to_string());
    }
    if segments.len() == 2 && segments[0] == "benchmarks" && segments[1].ends_with(".yaml") {
        return ("benchmark", segments[1].trim_end_matches(".yaml").to_string());
    }
    if segments.len() == 2 && segments[0] == "exercises" && segments[1].ends_with(".yaml") {
        return ("exercise", segments[1].trim_end_matches(".yaml").to_string());
    }
    if segments.len() == 2 && segments[0] == "webhooks" && segments[1].ends_with(".yaml") {
        let name = segments[1].trim_end_matches(".yaml");
        return ("webhook", name.to_string());
    }
    if segments[0] == "self-improvement" && segments.len() == 2 && segments[1] == "agent.md" {
        return ("self_improvement_agent", String::new());
    }
    if path.ends_with(".md") || path.ends_with(".txt") {
        return ("prompt_file", String::new());
    }
    ("unrelated", String::new())
}

pub fn parse_frontmatter(text: &str) -> Option<Value> {
    let body = frontmatter(text)?;
    crate::jobs::yaml::parse(&body).ok()
}

pub fn split_frontmatter(text: &str) -> Option<(String, String)> {
    let text = text.replace("\r\n", "\n").replace('\r', "\n");
    let mut lines = text.split('\n');
    if lines.next()?.trim() != "---" {
        return None;
    }
    let mut head = String::new();
    let mut rest = lines.clone();
    while let Some(line) = rest.next() {
        if line.trim() == "---" {
            let body: Vec<&str> = rest.collect();
            return Some((head, body.join("\n")));
        }
        head.push_str(line);
        head.push('\n');
    }
    None
}

fn frontmatter(text: &str) -> Option<String> {
    split_frontmatter(text).map(|(head, _)| head)
}

pub fn parse_markdown(path: &str, text: &str, out: &mut Vec<Problem>) -> Option<(Value, String)> {
    let Some((head, body)) = split_frontmatter(text) else {
        out.push(Problem::new(path, "must begin with a '---' YAML frontmatter block closed by a second '---'"));
        return None;
    };
    if head.trim().is_empty() {
        return Some((Value::Object(Map::new()), body));
    }
    match crate::jobs::yaml::parse(&head) {
        Ok(Value::Null) => Some((Value::Object(Map::new()), body)),
        Ok(v) => Some((v, body)),
        Err(e) => {
            out.push(Problem::new(path, e));
            None
        }
    }
}

pub fn is_extension(key: &str) -> bool {
    key.starts_with("x-")
}

fn unknown_keys(doc: &Value, allowed: &[&str], path: &str, out: &mut Vec<Problem>) {
    let Some(map) = doc.as_object() else {
        out.push(Problem::new(path, "expected a mapping"));
        return;
    };
    for key in map.keys() {
        if !allowed.contains(&key.as_str()) && !is_extension(key) {
            out.push(Problem::new(
                path,
                format!("unknown key '{key}' (not part of the factory grammar; chat-specific fields belong under x-chat)"),
            ));
        }
    }
}

pub fn str_list(v: Option<&Value>) -> Vec<String> {
    match v {
        Some(Value::String(s)) => vec![s.clone()],
        Some(Value::Array(items)) => items.iter().filter_map(Value::as_str).map(str::to_string).collect(),
        Some(Value::Object(m)) => str_list(m.get("in")),
        _ => Vec::new(),
    }
}

pub fn present(map: &Map<String, Value>, key: &str) -> bool {
    map.get(key).is_some_and(|v| !v.is_null())
}

pub fn edges(to: Option<&Value>, path: &str, label: &str, out: &mut Vec<Problem>) -> Vec<String> {
    let mut targets = Vec::new();
    match to {
        None | Some(Value::Null) => {}
        Some(Value::String(s)) => targets.push(s.clone()),
        Some(Value::Array(items)) => {
            if items.is_empty() {
                out.push(Problem::new(path, format!("{label}: 'to' must list at least one edge")));
            }
            for item in items {
                match item {
                    Value::String(s) => targets.push(s.clone()),
                    Value::Object(m) => match m.get("stage").and_then(Value::as_str) {
                        Some(s) => targets.push(s.to_string()),
                        None => out.push(Problem::new(path, format!("{label}: every conditional edge needs a 'stage'"))),
                    },
                    _ => out.push(Problem::new(path, format!("{label}: an edge must be a stage name or {{stage, when}}"))),
                }
            }
        }
        Some(_) => out.push(Problem::new(path, format!("{label}: 'to' must be a stage name or a list of {{stage, when}}"))),
    }
    targets
}

fn check_stage(name: &str, stage: &Value, path: &str, out: &mut Vec<Problem>) {
    let Some(map) = stage.as_object() else {
        out.push(Problem::new(path, format!("stage '{name}' must be a mapping")));
        return;
    };
    if !map.contains_key("to") {
        out.push(Problem::new(path, format!("stage '{name}' is missing required 'to'")));
    }
    let has_prompt = map.contains_key("prompt");
    let has_stages = map.contains_key("stages");
    let has_extends = map.contains_key("extends");
    let variants = has_prompt as u8 + has_stages as u8 + has_extends as u8;
    if variants == 0 {
        out.push(Problem::new(path, format!("stage '{name}' must declare one of 'prompt', 'stages' or 'extends'")));
    } else if variants > 1 {
        out.push(Problem::new(path, format!("stage '{name}' declares more than one of 'prompt', 'stages', 'extends'")));
    }
    if has_stages && !map.contains_key("start") {
        out.push(Problem::new(path, format!("stage '{name}': an inline scope ('stages') requires 'start'")));
    }
    if map.contains_key("start") && !has_stages {
        out.push(Problem::new(path, format!("stage '{name}': 'start' requires 'stages'")));
    }
    if let Some(prompt) = map.get("prompt") {
        match prompt {
            Value::String(s) if !s.trim().is_empty() => {}
            Value::Object(p) => match p.get("file").and_then(Value::as_str) {
                Some(f) if !f.trim().is_empty() => {
                    if f.starts_with('/') || f.split('/').any(|seg| seg == "..") {
                        out.push(Problem::new(path, format!("stage '{name}': prompt file '{f}' must be a relative path inside the factory")));
                    }
                }
                _ => out.push(Problem::new(path, format!("stage '{name}': prompt must be text or {{file: <path>}}"))),
            },
            _ => out.push(Problem::new(path, format!("stage '{name}': prompt must be non-empty text or {{file: <path>}}"))),
        }
    }
    if let Some(gates) = map.get("gates").and_then(Value::as_object) {
        for (gname, gate) in gates {
            let Some(g) = gate.as_object() else { continue };
            for required in ["prompt", "outputs"] {
                if !g.contains_key(required) {
                    out.push(Problem::new(path, format!("stage '{name}': gate '{gname}' is missing required '{required}'")));
                }
            }
        }
    }
    if let Some(x) = map.get("x-chat") {
        check_stage_x_chat(name, x, path, out);
    }
    let mut first = Map::new();
    for k in ["steps", "isolation", "env", "budget", "retries"] {
        if let Some(v) = map.get(k) { first.insert(k.into(), v.clone()); }
    }
    if !first.is_empty() {
        check_stage_x_chat(name, &Value::Object(first), path, out);
    }
}

fn check_scope(
    scope: &str,
    start: Option<&Value>,
    stages: &Map<String, Value>,
    path: &str,
    names: &mut BTreeMap<String, usize>,
    out: &mut Vec<Problem>,
) {
    let label = if scope.is_empty() { "blueprint".to_string() } else { format!("scope '{scope}'") };
    let siblings: BTreeSet<&str> = stages.keys().map(String::as_str).collect();
    let mut adjacency: BTreeMap<&str, Vec<String>> = BTreeMap::new();
    let starts = match start {
        Some(s) => {
            let to = s.as_object().and_then(|m| m.get("to"));
            if to.is_none() {
                out.push(Problem::new(path, format!("{label}: 'start' is missing required 'to'")));
            }
            edges(to, path, &format!("{label} start"), out)
        }
        None => Vec::new(),
    };
    for target in &starts {
        if target == "end" {
            out.push(Problem::new(path, format!("{label}: start.to must name a stage in the same scope, never 'end'")));
        } else if !siblings.contains(target.as_str()) {
            out.push(Problem::new(path, format!("{label}: start.to targets '{target}', which is not a stage of this scope")));
        }
    }
    for (sname, stage) in stages {
        *names.entry(sname.clone()).or_default() += 1;
        if sname.trim().is_empty() {
            out.push(Problem::new(path, format!("{label}: stage names must be non-empty")));
        }
        if sname.contains('/') {
            out.push(Problem::new(path, format!("stage name '{sname}' must not contain '/'")));
        }
        if RESERVED_STAGES.contains(&sname.as_str()) {
            out.push(Problem::new(path, format!("stage name '{sname}' is reserved")));
        }
        check_stage(sname, stage, path, out);
        let Some(map) = stage.as_object() else { continue };
        let targets = edges(map.get("to"), path, &format!("stage '{sname}'"), out);
        for target in &targets {
            if target != "end" && !siblings.contains(target.as_str()) {
                out.push(Problem::new(
                    path,
                    format!("stage '{sname}' goes to '{target}', which is neither 'end' nor a stage of {label}"),
                ));
            }
        }
        adjacency.insert(sname.as_str(), targets);
        if let Some(inner) = map.get("stages").and_then(Value::as_object) {
            check_scope(sname, map.get("start"), inner, path, names, out);
        } else if map.contains_key("stages") {
            out.push(Problem::new(path, format!("stage '{sname}': 'stages' must be a mapping of stage name to stage")));
        }
    }
    if start.is_none() || stages.is_empty() {
        return;
    }
    let mut seen: BTreeSet<String> = BTreeSet::new();
    let mut queue: Vec<String> = starts.into_iter().filter(|t| siblings.contains(t.as_str())).collect();
    let mut reaches_end = false;
    while let Some(next) = queue.pop() {
        if !seen.insert(next.clone()) {
            continue;
        }
        for target in adjacency.get(next.as_str()).into_iter().flatten() {
            if target == "end" {
                reaches_end = true;
            } else if siblings.contains(target.as_str()) {
                queue.push(target.clone());
            }
        }
        if stages.get(&next).and_then(|s| s.get("extends")).is_some() && adjacency.get(next.as_str()).is_none_or(Vec::is_empty) {
            reaches_end = true;
        }
    }
    if !reaches_end {
        out.push(Problem::new(path, format!("{label}: 'end' is not reachable from 'start'")));
    }
}

pub fn blueprint_stage_names(factory: &Value) -> Vec<String> {
    fn walk(stages: Option<&Value>, out: &mut Vec<String>) {
        let Some(map) = stages.and_then(Value::as_object) else { return };
        for (name, stage) in map {
            out.push(name.clone());
            walk(stage.get("stages"), out);
        }
    }
    let mut out = Vec::new();
    walk(factory.get("blueprint").and_then(|b| b.get("stages")), &mut out);
    out
}

fn param_name_ok(name: &str) -> bool {
    let mut chars = name.chars();
    match chars.next() {
        Some(c) if c.is_ascii_alphabetic() || c == '_' => {}
        _ => return false,
    }
    chars.all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
}

fn check_env(env: &Value, path: &str, label: &str, out: &mut Vec<Problem>) {
    let Some(map) = env.as_object() else {
        out.push(Problem::new(path, format!("{label}: 'env' must be a mapping of NAME to string")));
        return;
    };
    for (k, v) in map {
        if !param_name_ok(k) {
            out.push(Problem::new(path, format!("{label}: env name '{k}' is not a valid variable name")));
        }
        if !v.is_string() {
            out.push(Problem::new(path, format!("{label}: env '{k}' must be a string")));
        }
    }
}

fn check_factory_x_chat(x: &Value, path: &str, out: &mut Vec<Problem>) {
    let Some(map) = x.as_object() else {
        out.push(Problem::new(path, "x-chat must be a mapping"));
        return;
    };
    if let Some(params) = map.get("params") {
        let Some(params) = params.as_object() else {
            out.push(Problem::new(path, "x-chat.params must be a mapping of NAME to {default, description, required, choices}"));
            return;
        };
        for (name, spec) in params {
            if !param_name_ok(name) {
                out.push(Problem::new(path, format!("x-chat.params: '{name}' is not a valid parameter name")));
            }
            if spec.is_null() {
                continue;
            }
            let Some(spec) = spec.as_object() else {
                out.push(Problem::new(path, format!("x-chat.params.{name} must be a mapping")));
                continue;
            };
            if spec.get("description").is_some_and(|d| !d.is_string()) {
                out.push(Problem::new(path, format!("x-chat.params.{name}.description must be a string")));
            }
            if spec.get("required").is_some_and(|r| !r.is_boolean()) {
                out.push(Problem::new(path, format!("x-chat.params.{name}.required must be true or false")));
            }
            if spec.get("default").is_some_and(|d| d.is_array() || d.is_object()) {
                out.push(Problem::new(path, format!("x-chat.params.{name}.default must be a scalar")));
            }
            if let Some(choices) = spec.get("choices") {
                match choices.as_array() {
                    Some(list) if !list.is_empty() => {
                        if let Some(d) = spec.get("default").filter(|d| !d.is_null()) {
                            if !list.contains(d) {
                                out.push(Problem::new(path, format!("x-chat.params.{name}.default is not one of its choices")));
                            }
                        }
                    }
                    _ => out.push(Problem::new(path, format!("x-chat.params.{name}.choices must be a non-empty list"))),
                }
            }
        }
    }
    if let Some(env) = map.get("env") {
        check_env(env, path, "x-chat", out);
    }
}

fn check_steps(steps: &Value, path: &str, label: &str, allow_parallel: bool, out: &mut Vec<Problem>) {
    let Some(list) = steps.as_array() else {
        out.push(Problem::new(path, format!("{label}: steps must be a list of single-key step maps")));
        return;
    };
    let kinds = crate::jobs::jobfile::step_kinds();
    for (i, step) in list.iter().enumerate() {
        let at = format!("{label}: steps[{i}]");
        let Some(map) = step.as_object().filter(|m| m.len() == 1) else {
            out.push(Problem::new(path, format!("{at} must be a single-key map naming one step kind ({})", kinds.join("|"))));
            continue;
        };
        let (kind, value) = map.iter().next().expect("one key");
        if !kinds.contains(&kind.as_str()) {
            out.push(Problem::new(path, format!("{at}: unknown step kind '{kind}' (allowed: {})", kinds.join(", "))));
            continue;
        }
        match kind.as_str() {
            "agent" | "shell" => {
                if !value.as_str().is_some_and(|s| !s.trim().is_empty()) {
                    out.push(Problem::new(path, format!("{at}.{kind} must be a non-empty string")));
                }
            }
            "input" => {
                let ok = value.as_object().is_some_and(|m| {
                    m.keys().all(|k| k == "question") && m.get("question").and_then(Value::as_str).is_some_and(|q| !q.trim().is_empty())
                });
                if !ok {
                    out.push(Problem::new(path, format!("{at}.input must be {{question: <non-empty text>}}")));
                }
            }
            "pr" => match value.as_object() {
                Some(m) => {
                    for key in m.keys() {
                        if !matches!(key.as_str(), "repo" | "branch" | "title" | "path") {
                            out.push(Problem::new(path, format!("{at}.pr.{key}: unknown field (allowed: repo, branch, title, path)")));
                        }
                    }
                    for field in ["repo", "branch", "title"] {
                        if !m.get(field).and_then(Value::as_str).is_some_and(|s| !s.trim().is_empty()) {
                            out.push(Problem::new(path, format!("{at}.pr.{field} is required and must be a non-empty string")));
                        }
                    }
                }
                None => out.push(Problem::new(path, format!("{at}.pr must be a map: {{repo, branch, title, path?}}"))),
            },
            _ => {
                if !allow_parallel {
                    out.push(Problem::new(path, format!("{at}: parallel steps cannot nest")));
                } else {
                    check_steps(value, path, &format!("{at}.parallel"), false, out);
                }
            }
        }
    }
}

fn check_stage_x_chat(stage: &str, x: &Value, path: &str, out: &mut Vec<Problem>) {
    let label = format!("stage '{stage}' x-chat");
    let Some(map) = x.as_object() else {
        out.push(Problem::new(path, format!("{label} must be a mapping")));
        return;
    };
    if let Some(steps) = map.get("steps") {
        check_steps(steps, path, &label, true, out);
    }
    if let Some(iso) = map.get("isolation") {
        if !matches!(iso.as_str(), Some("host" | "sandbox")) {
            out.push(Problem::new(path, format!("{label}: isolation must be 'host' or 'sandbox'")));
        }
    }
    if let Some(env) = map.get("env") {
        check_env(env, path, &label, out);
    }
    if map.get("budget").is_some_and(|b| !b.is_object()) {
        out.push(Problem::new(path, format!("{label}: budget must be a mapping")));
    }
    if let Some(r) = map.get("retries") {
        if !r.as_i64().is_some_and(|n| (0..=10).contains(&n)) {
            out.push(Problem::new(path, format!("{label}: retries must be an integer from 0 to 10")));
        }
    }
}

pub fn template_ok(value: &str) -> bool {
    let mut rest = value;
    while let Some(i) = rest.find("${") {
        let after = &rest[i + 2..];
        let Some(j) = after.find('}') else { return false };
        let expr = after[..j].trim();
        let mut parts = expr.split('.');
        if parts.next() != Some("payload") {
            return false;
        }
        let mut any = false;
        for part in parts {
            if part.is_empty() || !part.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-') {
                return false;
            }
            any = true;
        }
        if !any {
            return false;
        }
        rest = &after[j + 1..];
    }
    true
}

pub fn validate_factory_text(path: &str, text: &str) -> Vec<Problem> {
    let mut out = Vec::new();
    let doc = match crate::jobs::yaml::parse(text) {
        Ok(v) => v,
        Err(e) => {
            out.push(Problem::new(path, e));
            return out;
        }
    };
    let Some(map) = doc.as_object() else {
        out.push(Problem::new(path, "factory.yaml must be a mapping"));
        return out;
    };
    for required in ["schemaVersion", "name", "repositories"] {
        if !map.contains_key(required) {
            out.push(Problem::new(path, format!("missing required '{required}'")));
        }
    }
    if let Some(v) = map.get("schemaVersion") {
        let version = match v {
            Value::String(s) => s.clone(),
            Value::Number(n) => n.to_string(),
            other => other.to_string(),
        };
        if !SCHEMA_VERSIONS.contains(&version.as_str()) {
            out.push(Problem::new(path, format!("unsupported schemaVersion '{version}' (supported: {})", SCHEMA_VERSIONS.join(", "))));
        }
    }
    unknown_keys(&doc, FACTORY_KEYS, path, &mut out);
    if let Some(x) = map.get("x-chat") {
        check_factory_x_chat(x, path, &mut out);
    }
    if map.contains_key("params") || map.contains_key("env") {
        let mut synthetic = Map::new();
        if let Some(v) = map.get("params") { synthetic.insert("params".into(), v.clone()); }
        if let Some(v) = map.get("env") { synthetic.insert("env".into(), v.clone()); }
        check_factory_x_chat(&Value::Object(synthetic), path, &mut out);
    }
    if let Some(bp) = map.get("blueprint").filter(|b| !b.is_null()) {
        let Some(b) = bp.as_object() else {
            out.push(Problem::new(path, "blueprint must be a mapping"));
            return out;
        };
        if !b.contains_key("extends") {
            for required in ["worker", "start", "stages"] {
                if !b.contains_key(required) {
                    out.push(Problem::new(path, format!("blueprint is missing required '{required}' (or declare 'extends')")));
                }
            }
            match b.get("stages") {
                Some(Value::Object(stages)) => {
                    let mut names = BTreeMap::new();
                    check_scope("", b.get("start"), stages, path, &mut names, &mut out);
                    for (name, count) in names {
                        if count > 1 {
                            out.push(Problem::new(path, format!("stage name '{name}' is used {count} times; stage names must be unique across the whole blueprint")));
                        }
                    }
                }
                Some(_) => out.push(Problem::new(path, "blueprint.stages must be a mapping of stage name to stage")),
                None => {}
            }
        }
    }
    out
}

fn check_trigger(trigger: &Value, index: usize, path: &str, unnamed: &mut usize, out: &mut Vec<Problem>) {
    let at = format!("triggers[{index}]");
    let Some(t) = trigger.as_object() else {
        out.push(Problem::new(path, format!("{at} must be a mapping with 'provider' and 'event'")));
        return;
    };
    let provider = t.get("provider").and_then(Value::as_str).unwrap_or_default();
    let event = t.get("event").and_then(Value::as_str).unwrap_or_default();
    if provider.is_empty() || event.is_empty() {
        out.push(Problem::new(path, format!("{at} needs both 'provider' and 'event'")));
    } else {
        match super::invariants::event_catalog().iter().find(|(p, _)| *p == provider) {
            None => out.push(Problem::new(path, format!("{at}: unknown trigger provider '{provider}'"))),
            Some((_, events)) if !events.contains(&event) => out.push(Problem::new(
                path,
                format!("{at}: unknown event '{event}' for provider '{provider}' (known: {})", events.join(", ")),
            )),
            _ => {}
        }
    }
    let schedule = t.get("schedule").filter(|s| !s.is_null());
    if provider == "schedule" {
        if !event.is_empty() && event != "cron_fired" {
            out.push(Problem::new(path, format!("{at}: schedule triggers use event 'cron_fired'")));
        }
        match schedule.and_then(Value::as_object) {
            Some(s) => {
                match s.get("cron").and_then(Value::as_str).map(str::trim) {
                    Some(cron) if !cron.is_empty() => {
                        if let Some(rest) = cron.strip_prefix("@every ") {
                            if rest.trim().is_empty() {
                                out.push(Problem::new(path, format!("{at}: '@every' needs a duration")));
                            }
                        } else if cron.starts_with('@') {
                            if !CRON_DESCRIPTORS.contains(&cron) {
                                out.push(Problem::new(path, format!("{at}: unknown cron descriptor '{cron}'")));
                            }
                        } else if let Err(e) = crate::jobs::jobfile::validate_cron_shape(cron) {
                            out.push(Problem::new(path, format!("{at}: schedule.cron: {e}")));
                        }
                    }
                    _ => out.push(Problem::new(path, format!("{at}: schedule triggers must declare schedule.cron"))),
                }
                if !s.get("name").and_then(Value::as_str).is_some_and(|n| !n.trim().is_empty()) {
                    *unnamed += 1;
                }
            }
            None => out.push(Problem::new(path, format!("{at}: schedule triggers must declare schedule.cron"))),
        }
    } else if schedule.is_some() {
        out.push(Problem::new(path, format!("{at}: only 'provider: schedule' triggers may declare 'schedule'")));
    }
    if let Some(filter) = t.get("filter").filter(|f| !f.is_null()) {
        if !filter.is_object() {
            out.push(Problem::new(path, format!("{at}: filter must be a mapping")));
        }
    }
    if provider == "webhook" && str_list(t.get("filter").and_then(|f| f.get("webhook_ids"))).len() != 1 {
        out.push(Problem::new(path, format!("{at}: webhook triggers must name exactly one webhook in filter.webhook_ids")));
    }
}

fn check_automation(doc: &Value, path: &str, out: &mut Vec<Problem>) {
    let Some(map) = doc.as_object() else { return };
    let inherits = map.contains_key("extends");
    match map.get("triggers") {
        Some(Value::Array(list)) if !list.is_empty() => {
            let mut unnamed = 0;
            for (i, t) in list.iter().enumerate() {
                check_trigger(t, i, path, &mut unnamed, out);
            }
            if unnamed > 1 {
                out.push(Problem::new(path, "at most one inline schedule per automation may omit schedule.name"));
            }
        }
        Some(Value::Array(_)) | None if !inherits => out.push(Problem::new(path, "an automation must declare at least one trigger")),
        Some(Value::Array(_)) | None => {}
        Some(_) => out.push(Problem::new(path, "triggers must be a list")),
    }
    if !present(map, "stage") {
        out.push(Problem::new(path, "a factory automation must target a blueprint stage"));
    }
    if let Some(params) = map.get("params") {
        match params.as_object() {
            Some(pm) => {
                for (name, value) in pm {
                    match value.as_str() {
                        Some(s) if !template_ok(s) => out.push(Problem::new(
                            path,
                            format!("params.{name}: templates must be ${{payload.<field>[.<field>…]}}"),
                        )),
                        Some(_) => {}
                        None => out.push(Problem::new(path, format!("params.{name} must be a string"))),
                    }
                }
            }
            None => out.push(Problem::new(path, "params must be a mapping of NAME to value")),
        }
    }
    if let Some(x) = map.get("x-chat") {
        match x.as_object() {
            Some(xm) => {
                if let Some(params) = xm.get("params") {
                    match params.as_object() {
                        Some(pm) => {
                            for (name, value) in pm {
                                match value.as_str() {
                                    Some(s) if !template_ok(s) => out.push(Problem::new(
                                        path,
                                        format!("x-chat.params.{name}: templates must be ${{payload.<field>[.<field>…]}}"),
                                    )),
                                    Some(_) => {}
                                    None => out.push(Problem::new(path, format!("x-chat.params.{name} must be a string"))),
                                }
                            }
                        }
                        None => out.push(Problem::new(path, "x-chat.params must be a mapping of NAME to value")),
                    }
                }
            }
            None => out.push(Problem::new(path, "x-chat must be a mapping")),
        }
    }
}

fn check_worker(doc: &Value, path: &str, out: &mut Vec<Problem>) {
    let Some(map) = doc.as_object() else { return };
    if let Some(iso) = map.get("isolation") {
        if !matches!(iso.as_str(), Some("host" | "sandbox")) {
            out.push(Problem::new(path, "isolation must be 'host' or 'sandbox'"));
        }
    }
    for key in ["mcp", "tools", "allowlist"] {
        if let Some(v) = map.get(key).filter(|v| !v.is_null()) {
            if !v.as_array().is_some_and(|l| l.iter().all(Value::is_string)) {
                out.push(Problem::new(path, format!("{key} must be a list of strings")));
            }
        }
    }
    if let Some(v) = map.get("toolAcl").filter(|v| !v.is_null()) {
        if !v.is_object() {
            out.push(Problem::new(path, "toolAcl must be a mapping of tool name to none|always|ask"));
        }
    }
    if present(map, "model") && present(map, "harness") {
        out.push(Problem::new(path, "'model' and 'harness' are mutually exclusive"));
    }
    if let Some(s) = map.get("spawnableBy").filter(|v| !v.is_null()) {
        if !s.as_array().is_some_and(|l| l.iter().all(Value::is_string)) {
            out.push(Problem::new(path, "spawnableBy must be a list of worker names"));
        }
    }
}

fn check_judge(doc: &Value, body: &str, path: &str, out: &mut Vec<Problem>) {
    let Some(map) = doc.as_object() else { return };
    let inherits = map.contains_key("extends");
    if body.trim().is_empty() && !inherits {
        out.push(Problem::new(path, "the judge's rubric (the Markdown body) must not be empty"));
    }
    let passing = map.get("passingScore").and_then(Value::as_f64);
    if map.get("passingScore").is_some_and(|v| !v.is_null()) && passing.is_none() {
        out.push(Problem::new(path, "passingScore must be a number"));
    }
    if !inherits && !map.contains_key("passingScore") {
        out.push(Problem::new(path, "missing required 'passingScore'"));
    }
    match map.get("labels") {
        Some(Value::Array(labels)) => {
            if labels.len() < 2 {
                out.push(Problem::new(path, "labels must contain at least 2 entries"));
            }
            let mut values = BTreeSet::new();
            let mut scores = Vec::new();
            for (i, label) in labels.iter().enumerate() {
                match label {
                    Value::Object(l) => {
                        match l.get("value").and_then(Value::as_str) {
                            Some(v) if !v.trim().is_empty() => {
                                if !values.insert(v.to_string()) {
                                    out.push(Problem::new(path, format!("label value '{v}' is used more than once")));
                                }
                            }
                            _ => out.push(Problem::new(path, format!("labels[{i}] needs a non-empty 'value'"))),
                        }
                        match l.get("score").and_then(Value::as_f64) {
                            Some(s) => scores.push(s),
                            None => out.push(Problem::new(path, format!("labels[{i}] needs a numeric 'score'"))),
                        }
                    }
                    Value::String(s) => out.push(Problem::new(
                        path,
                        format!("label '{s}' is a plain string; labels must be {{value, description?, score}}"),
                    )),
                    _ => out.push(Problem::new(path, format!("labels[{i}] must be {{value, description?, score}}"))),
                }
            }
            if let Some(p) = passing {
                if !scores.is_empty() {
                    if !scores.iter().any(|s| *s >= p) {
                        out.push(Problem::new(path, format!("no label scores at or above passingScore {p}")));
                    }
                    if !scores.iter().any(|s| *s < p) {
                        out.push(Problem::new(path, format!("no label scores below passingScore {p}")));
                    }
                }
            }
        }
        Some(_) => out.push(Problem::new(path, "labels must be a list of {value, description?, score}")),
        None if !inherits => out.push(Problem::new(path, "missing required 'labels'")),
        None => {}
    }
    if let Some(rate) = map.get("samplingRate").filter(|v| !v.is_null()) {
        if !rate.as_f64().is_some_and(|r| (0.0..=100.0).contains(&r)) {
            out.push(Problem::new(path, "samplingRate must be a percentage from 0 to 100"));
        }
    }
    let scope_task = scope_mode(map) == Some("task");
    let targets = (present(map, "workers") || present(map, "agents")) as u8 + present(map, "stages") as u8 + scope_task as u8;
    if !inherits && targets != 1 {
        out.push(Problem::new(path, "a judge must target exactly one of 'workers', 'stages' or 'scopeMode: task'"));
    }
}

pub fn scope_mode(map: &Map<String, Value>) -> Option<&str> {
    map.get("scopeMode").or_else(|| map.get("scope_mode")).and_then(Value::as_str)
}

fn metadata_of<'a>(doc: &'a Value, path: &str, out: &mut Vec<Problem>) -> Option<&'a Map<String, Value>> {
    match doc.get("metadata") {
        Some(Value::Object(m)) => Some(m),
        _ => {
            out.push(Problem::new(path, "a resource needs a 'metadata' mapping with a 'name'"));
            None
        }
    }
}

fn spec_of<'a>(doc: &'a Value, path: &str, out: &mut Vec<Problem>) -> Option<&'a Map<String, Value>> {
    match doc.get("spec") {
        Some(Value::Object(m)) => Some(m),
        _ => {
            out.push(Problem::new(path, "a resource needs a 'spec' mapping"));
            None
        }
    }
}

fn check_benchmark(doc: &Value, path: &str, out: &mut Vec<Problem>) {
    if let Some(meta) = metadata_of(doc, path, out) {
        if !meta.get("name").and_then(Value::as_str).is_some_and(|n| !n.trim().is_empty()) {
            out.push(Problem::new(path, "a benchmark must declare a non-empty 'metadata.name'"));
        }
    }
    let Some(spec) = spec_of(doc, path, out) else { return };
    let Some(bp) = spec.get("blueprint").and_then(Value::as_object) else {
        out.push(Problem::new(path, "a benchmark needs 'spec.blueprint'"));
        return;
    };
    let scope = scope_mode(bp).is_some();
    let targets = present(bp, "worker") as u8 + present(bp, "stage") as u8 + scope as u8;
    if targets != 1 {
        out.push(Problem::new(
            path,
            "spec.blueprint must target exactly one of 'worker', 'stage' or 'scope_mode'",
        ));
    }
    if let Some(benchmarks) = spec.get("benchmarks").filter(|b| !b.is_null()) {
        let Some(list) = benchmarks.as_array() else {
            out.push(Problem::new(path, "spec.benchmarks must be a list"));
            return;
        };
        let mut names = BTreeSet::new();
        for (i, c) in list.iter().enumerate() {
            match c.get("name").and_then(Value::as_str) {
                Some(n) if !n.trim().is_empty() => {
                    if !names.insert(n.to_string()) {
                        out.push(Problem::new(path, format!("benchmark configuration name '{n}' is used more than once")));
                    }
                }
                _ => out.push(Problem::new(path, format!("spec.benchmarks[{i}] needs a non-empty 'name'"))),
            }
            if let Some(workers) = c.get("workers").filter(|w| !w.is_null()) {
                let Some(ws) = workers.as_array() else {
                    out.push(Problem::new(path, format!("spec.benchmarks[{i}].workers must be a list")));
                    continue;
                };
                for (j, w) in ws.iter().enumerate() {
                    if !w.get("worker").and_then(Value::as_str).is_some_and(|s| !s.trim().is_empty()) {
                        out.push(Problem::new(path, format!("spec.benchmarks[{i}].workers[{j}] needs a 'worker'")));
                    }
                    if let Some(m) = w.get("model").filter(|m| !m.is_null()) {
                        if !m.is_string() {
                            out.push(Problem::new(path, format!("spec.benchmarks[{i}].workers[{j}].model must be a string")));
                        }
                    }
                }
            }
        }
    }
    for key in ["exercises", "judges"] {
        if let Some(v) = spec.get(key).filter(|v| !v.is_null()) {
            if !v.as_array().is_some_and(|l| l.iter().all(Value::is_string)) {
                out.push(Problem::new(path, format!("spec.{key} must be a list of names")));
            }
        }
    }
    if let Some(v) = spec.get("trials").filter(|v| !v.is_null()) {
        let n = v.as_i64().or_else(|| v.as_f64().map(|f| f as i64));
        if !matches!(n, Some(n) if n >= 1) {
            out.push(Problem::new(path, "spec.trials must be an integer >= 1"));
        }
    }
}

fn check_exercise(doc: &Value, path: &str, out: &mut Vec<Problem>) {
    if let Some(meta) = metadata_of(doc, path, out) {
        if !meta.get("name").and_then(Value::as_str).is_some_and(|n| !n.trim().is_empty()) {
            out.push(Problem::new(path, "an exercise must declare a non-empty 'metadata.name'"));
        }
    }
    let Some(spec) = spec_of(doc, path, out) else { return };
    if !spec.get("prompt").and_then(Value::as_str).is_some_and(|p| !p.trim().is_empty()) {
        out.push(Problem::new(path, "an exercise must declare a non-empty 'spec.prompt'"));
    }
}

fn check_webhook(doc: &Value, path: &str, out: &mut Vec<Problem>) {
    let Some(map) = doc.as_object() else { return };
    if let Some(secret) = map.get("secretName").filter(|v| !v.is_null()) {
        if !secret.as_str().is_some_and(|s| !s.trim().is_empty()) {
            out.push(Problem::new(path, "secretName must be a non-empty string when present"));
        }
    }
    if let Some(enabled) = map.get("enabled").filter(|v| !v.is_null()) {
        if !enabled.is_boolean() {
            out.push(Problem::new(path, "enabled must be true or false"));
        }
    }
}

fn header_token_ok(name: &str) -> bool {
    !name.is_empty()
        && name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || "!#$%&'*+-.^_`|~".contains(c))
}

fn check_runner(doc: &Value, path: &str, out: &mut Vec<Problem>) {
    let Some(map) = doc.as_object() else { return };
    if map.contains_key("extends") {
        return;
    }
    let platform = map.get("platform").and_then(Value::as_object);
    let os = platform.and_then(|p| p.get("os")).and_then(Value::as_str).unwrap_or("linux");
    let has = |k: &str| platform.is_some_and(|p| present(p, k));
    match os {
        "linux" => {
            let image = platform
                .and_then(|p| p.get("linux"))
                .and_then(|l| l.get("dockerImage"))
                .and_then(Value::as_str)
                .is_some_and(|s| !s.trim().is_empty());
            if !image {
                out.push(Problem::new(path, "a linux runner must declare platform.linux.dockerImage"));
            }
            if has("mac") {
                out.push(Problem::new(path, "a linux runner must not declare platform.mac"));
            }
        }
        "macos" => {
            if has("linux") {
                out.push(Problem::new(path, "a macOS runner must not declare platform.linux"));
            }
        }
        "windows" => {
            if has("linux") || has("mac") {
                out.push(Problem::new(path, "a windows runner must not declare platform.linux or platform.mac"));
            }
        }
        other => out.push(Problem::new(path, format!("unknown platform.os '{other}' (linux, macos or windows)"))),
    }
}

pub fn validate_file(path: &str, text: &str) -> Vec<Problem> {
    let (kind, _name) = classify(path);
    let mut out = Vec::new();
    match kind {
        "factory" => return validate_factory_text(path, text),
        "agent" | "worker" | "automation" | "judge" => {
            let Some((doc, body)) = parse_markdown(path, text, &mut out) else {
                return out;
            };
            match kind {
                "automation" => {
                    unknown_keys(&doc, AUTOMATION_KEYS, path, &mut out);
                    check_automation(&doc, path, &mut out);
                }
                "judge" => {
                    unknown_keys(&doc, JUDGE_KEYS, path, &mut out);
                    check_judge(&doc, &body, path, &mut out);
                }
                _ => {
                    unknown_keys(&doc, AGENT_KEYS, path, &mut out);
                    check_worker(&doc, path, &mut out);
                }
            }
        }
        "self_improvement_agent" => {
            let doc = if text.trim_start().starts_with("---") {
                match parse_markdown(path, text, &mut out) {
                    Some((doc, _)) => doc,
                    None => return out,
                }
            } else {
                match crate::jobs::yaml::parse(text) {
                    Ok(v) => v,
                    Err(e) => {
                        out.push(Problem::new(path, e));
                        return out;
                    }
                }
            };
            unknown_keys(&doc, SI_AGENT_KEYS, path, &mut out);
        }
        "benchmark" | "exercise" | "runner" | "router" | "skill_reference" | "webhook" => {
            let allowed = match kind {
                "benchmark" => BENCHMARK_KEYS,
                "exercise" => EXERCISE_KEYS,
                "runner" => RUNNER_KEYS,
                "router" => ROUTER_KEYS,
                "skill_reference" => SKILL_REF_KEYS,
                _ => WEBHOOK_KEYS,
            };
            let doc = match crate::jobs::yaml::parse(text) {
                Ok(v) => v,
                Err(e) => {
                    out.push(Problem::new(path, e));
                    return out;
                }
            };
            unknown_keys(&doc, allowed, path, &mut out);
            match kind {
                "benchmark" => check_benchmark(&doc, path, &mut out),
                "exercise" => check_exercise(&doc, path, &mut out),
                "webhook" => check_webhook(&doc, path, &mut out),
                "runner" => check_runner(&doc, path, &mut out),
                _ => {}
            }
        }
        _ => {}
    }
    out
}
