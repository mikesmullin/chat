use std::collections::BTreeMap;

use serde_json::Value;

use super::defs::Tree;

#[derive(Clone, Debug)]
pub struct Edge {
    pub to: String,
    pub when: String,
}

#[derive(Clone, Debug)]
pub struct Stage {
    pub name: String,
    pub path: String,
    pub worker: String,
    pub raw: Value,
    pub to: Vec<Edge>,
    pub scope: Option<Scope>,
}

#[derive(Clone, Debug)]
pub struct Scope {
    pub path: String,
    pub worker: String,
    pub start: Vec<Edge>,
    pub stages: BTreeMap<String, Stage>,
}

pub fn edges(to: Option<&Value>) -> Vec<Edge> {
    match to {
        Some(Value::String(s)) => vec![Edge { to: s.clone(), when: String::new() }],
        Some(Value::Array(list)) => list
            .iter()
            .filter_map(|e| match e {
                Value::String(s) => Some(Edge { to: s.clone(), when: String::new() }),
                _ => Some(Edge {
                    to: e.get("stage").and_then(Value::as_str)?.to_string(),
                    when: e.get("when").and_then(Value::as_str).unwrap_or_default().to_string(),
                }),
            })
            .collect(),
        Some(Value::Object(m)) => edges(m.get("to")),
        _ => Vec::new(),
    }
}

fn scope_of(path: &str, worker: &str, start: Option<&Value>, stages: Option<&Value>, staffing: &Value) -> Scope {
    let mut out = BTreeMap::new();
    if let Some(map) = stages.and_then(Value::as_object) {
        for (name, raw) in map {
            let child_path = if path.is_empty() { name.clone() } else { format!("{path}/{name}") };
            let own = raw
                .get("worker")
                .and_then(Value::as_str)
                .or_else(|| staffing.get(name).and_then(Value::as_str))
                .unwrap_or(worker)
                .to_string();
            let scope = raw.get("stages").map(|nested| {
                scope_of(&child_path, &own, raw.get("start"), Some(nested), staffing)
            });
            out.insert(
                name.clone(),
                Stage {
                    name: name.clone(),
                    path: child_path,
                    worker: own,
                    raw: raw.clone(),
                    to: edges(raw.get("to")),
                    scope,
                },
            );
        }
    }
    Scope { path: path.to_string(), worker: worker.to_string(), start: edges(start), stages: out }
}

pub fn blueprint(doc: &Value) -> Option<Scope> {
    let bp = doc.get("blueprint")?;
    let worker = bp.get("worker").and_then(Value::as_str).unwrap_or("foreman");
    let staffing = bp.get("staffing").cloned().unwrap_or(Value::Null);
    Some(scope_of("", worker, bp.get("start"), bp.get("stages"), &staffing))
}

impl Scope {
    pub fn leaves(&self) -> Vec<&Stage> {
        let mut out = Vec::new();
        for s in self.stages.values() {
            out.push(s);
            if let Some(child) = &s.scope {
                out.extend(child.leaves());
            }
        }
        out
    }

    pub fn path_to(&self, name: &str) -> Option<Vec<String>> {
        let wanted = name.trim_matches('/');
        for s in self.stages.values() {
            if s.name == wanted || s.path == wanted {
                return Some(vec![s.name.clone()]);
            }
            if let Some(child) = &s.scope {
                if let Some(mut rest) = child.path_to(wanted) {
                    rest.insert(0, s.name.clone());
                    return Some(rest);
                }
            }
        }
        None
    }
}

pub fn prompt_file(raw: &Value) -> Option<String> {
    prompt_file_of(raw.get("prompt"))
}

pub fn prompt_file_of(prompt: Option<&Value>) -> Option<String> {
    match prompt {
        Some(Value::String(p)) if !p.chars().any(char::is_whitespace) && (p.ends_with(".md") || p.ends_with(".txt")) => {
            Some(p.trim_start_matches("./").to_string())
        }
        Some(Value::Object(m)) => m.get("file").and_then(Value::as_str).map(|f| f.trim_start_matches("./").to_string()),
        _ => None,
    }
}

pub fn prompt_text(tree: &Tree, raw: &Value) -> String {
    match (prompt_file(raw), raw.get("prompt")) {
        (Some(file), _) => tree.get(&file).map(str::to_string).unwrap_or_default(),
        (None, Some(Value::String(p))) => p.clone(),
        _ => String::new(),
    }
}

pub fn chat_ext<'a>(raw: &'a Value, key: &str) -> Option<&'a Value> {
    raw.get(key).or_else(|| raw.get("x-chat").and_then(|x| x.get(key)))
}

pub fn worker_file<'a>(tree: &'a Tree, name: &str) -> Option<(String, &'a str)> {
    for p in [
        format!("workers/{name}.md"),
        format!("agents/{name}.md"),
        format!("agents/{name}/agent.md"),
        format!("workers/{name}/worker.md"),
        format!("workers/{name}/agent.md"),
    ] {
        if let Some(t) = tree.get(&p) {
            return Some((p, t));
        }
    }
    None
}

pub fn workers(tree: &Tree) -> Vec<(String, String, Value, String)> {
    let mut out: Vec<(String, String, Value, String)> = Vec::new();
    for (path, text) in tree.files.iter() {
        let (kind, name) = super::grammar::classify(path);
        if kind == "agent" || kind == "worker" {
            if out.iter().any(|(n, ..)| n == &name) {
                continue;
            }
            let (front, body) = super::defs::split_frontmatter(text);
            out.push((name, path.clone(), front, body));
        }
    }
    out
}
