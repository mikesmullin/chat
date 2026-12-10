use serde_json::Value;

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

const FACTORY_KEYS: &[&str] = &[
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
    "scorerDefaults",
    "selfImprovement",
    "blueprint",
    "coordinatorAgent",
];

const AGENT_KEYS: &[&str] = &[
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
    "hooks",
];

const AUTOMATION_KEYS: &[&str] = &[
    "displayName",
    "enabled",
    "continueExistingConversation",
    "worker",
    "agent",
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
    "triggers",
    "stage",
    "extends",
];

const SCORER_KEYS: &[&str] = &[
    "scope_mode",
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

const SUITE_KEYS: &[&str] = &[
    "scope_mode",
    "name",
    "description",
    "correctnessScorer",
    "worker",
    "agent",
    "configs",
    "configurations",
    "tasks",
    "stage",
];

const TASK_KEYS: &[&str] = &[
    "title",
    "prompt",
    "successCriteria",
    "referencePr",
    "tags",
    "sourceRunId",
    "linearSeed",
    "startingRepoRefs",
];

const RUNNER_KEYS: &[&str] = &[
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

const WEBHOOK_KEYS: &[&str] = &[
    "authMode",
    "signatureScheme",
    "secretName",
    "deliveryIdHeader",
    "enabled",
];

pub fn classify(path: &str) -> (&'static str, String) {
    let segments: Vec<&str> = path.split('/').collect();
    if path == "factory.yaml" {
        return ("factory", String::new());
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
    if segments.len() == 3 && segments[0] == "scorers" && segments[2] == "scorer.md" {
        return ("scorer", segments[1].to_string());
    }
    if segments.len() == 3 && segments[0] == "benchmarks" && segments[2] == "suite.yaml" {
        return ("benchmark_suite", segments[1].to_string());
    }
    if segments.len() == 4 && segments[0] == "benchmarks" && segments[2] == "tasks" && segments[3].ends_with(".yaml") {
        let task = segments[3].trim_end_matches(".yaml");
        return ("benchmark_task", format!("{}/{}", segments[1], task));
    }
    if segments.len() == 2 && segments[0] == "webhooks" && segments[1].ends_with(".yaml") {
        let name = segments[1].trim_end_matches(".yaml");
        return ("webhook", name.to_string());
    }
    if segments[0] == "self-improvement" && segments.len() == 2 && segments[1] == "agent.md" {
        return ("self_improvement_agent", String::new());
    }
    ("unrelated", String::new())
}

pub fn parse_frontmatter(text: &str) -> Option<Value> {
    let body = frontmatter(text)?;
    crate::jobs::yaml::parse(&body).ok()
}

fn frontmatter(text: &str) -> Option<String> {
    let mut lines = text.lines();
    if lines.next()?.trim() != "---" {
        return None;
    }
    let mut body = String::new();
    for line in lines {
        if line.trim() == "---" {
            return Some(body);
        }
        body.push_str(line);
        body.push('\n');
    }
    None
}

fn unknown_keys(doc: &Value, allowed: &[&str], path: &str, out: &mut Vec<Problem>) {
    let Some(map) = doc.as_object() else {
        out.push(Problem::new(path, "expected a mapping"));
        return;
    };
    for key in map.keys() {
        if !allowed.contains(&key.as_str()) {
            out.push(Problem::new(
                path,
                format!("unknown key '{key}' (not part of the v1alpha2 grammar; chat-specific fields belong under experimental)"),
            ));
        }
    }
}

fn check_stage(name: &str, stage: &Value, path: &str, out: &mut Vec<Problem>) {
    let Some(map) = stage.as_object() else {
        out.push(Problem::new(path, "stage must be a mapping"));
        return;
    };
    if !map.contains_key("to") {
        out.push(Problem::new(path, "stage is missing required 'to'"));
    }
    let has_prompt = map.contains_key("prompt");
    let has_stages = map.contains_key("stages");
    let has_extends = map.contains_key("extends");
    let variants = has_prompt as u8 + has_stages as u8 + has_extends as u8;
    if variants == 0 {
        out.push(Problem::new(path, "stage must declare one of 'prompt', 'stages' or 'extends'"));
    } else if variants > 1 {
        out.push(Problem::new(path, "stage declares more than one of 'prompt', 'stages', 'extends'"));
    }
    if has_stages && !map.contains_key("start") {
        out.push(Problem::new(path, "inline scope stage 'stages' requires 'start'"));
    }
    if let Some(gates) = map.get("gates").and_then(Value::as_object) {
        for (gname, gate) in gates {
            let Some(g) = gate.as_object() else { continue };
            for required in ["prompt", "outputs"] {
                if !g.contains_key(required) {
                    out.push(Problem::new(path, format!("gate '{gname}' is missing required '{required}'")));
                }
            }
        }
    }
    if let Some(stages) = map.get("stages").and_then(Value::as_object) {
        for (sname, child) in stages {
            check_stage(sname, child, &format!("{path}/{sname}"), out);
        }
    }
    let _ = name;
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
    if let Some(v) = map.get("schemaVersion").and_then(Value::as_str) {
        if v != "v1alpha1" && v != "v1alpha2" {
            out.push(Problem::new(path, format!("unsupported schemaVersion '{v}'")));
        }
    }
    unknown_keys(&doc, FACTORY_KEYS, path, &mut out);
    if let Some(bp) = map.get("blueprint") {
        let bp_path = format!("{path} blueprint");
        if let Some(b) = bp.as_object() {
            if !b.contains_key("extends") {
                for required in ["worker", "start", "stages"] {
                    if !b.contains_key(required) {
                        out.push(Problem::new(&bp_path, format!("blueprint is missing required '{required}' (or declare 'extends')")));
                    }
                }
                if let Some(stages) = b.get("stages").and_then(Value::as_object) {
                    for (sname, stage) in stages {
                        if matches!(sname.as_str(), "start" | "end" | "foreman") {
                            out.push(Problem::new(&bp_path, format!("stage name '{sname}' is reserved")));
                        }
                        check_stage(sname, stage, &format!("{bp_path}/{sname}"), &mut out);
                    }
                }
            }
        }
    }
    out
}

pub fn validate_file(path: &str, text: &str) -> Vec<Problem> {
    let (kind, _name) = classify(path);
    let mut out = Vec::new();
    match kind {
        "factory" => return validate_factory_text(path, text),
        "agent" | "worker" => {
            if let Some(fm) = frontmatter(text) {
                let doc = match crate::jobs::yaml::parse(&fm) {
                    Ok(v) => v,
                    Err(e) => {
                        out.push(Problem::new(path, e));
                        return out;
                    }
                };
                unknown_keys(&doc, AGENT_KEYS, path, &mut out);
            }
        }
        "automation" => {
            if let Some(fm) = frontmatter(text) {
                let doc = match crate::jobs::yaml::parse(&fm) {
                    Ok(v) => v,
                    Err(e) => {
                        out.push(Problem::new(path, e));
                        return out;
                    }
                };
                unknown_keys(&doc, AUTOMATION_KEYS, path, &mut out);
            }
        }
        "scorer" => {
            if let Some(fm) = frontmatter(text) {
                let doc = match crate::jobs::yaml::parse(&fm) {
                    Ok(v) => v,
                    Err(e) => {
                        out.push(Problem::new(path, e));
                        return out;
                    }
                };
                unknown_keys(&doc, SCORER_KEYS, path, &mut out);
            }
        }
        "benchmark_suite" | "benchmark_task" | "runner" | "router" | "skill_reference"
        | "self_improvement_agent" | "webhook" => {
            let allowed = match kind {
                "benchmark_suite" => SUITE_KEYS,
                "benchmark_task" => TASK_KEYS,
                "runner" => RUNNER_KEYS,
                "router" => ROUTER_KEYS,
                "skill_reference" => SKILL_REF_KEYS,
                "self_improvement_agent" => SI_AGENT_KEYS,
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
        }
        _ => {}
    }
    out
}