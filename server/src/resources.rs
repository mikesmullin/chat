use std::path::{Path, PathBuf};

use serde_json::Value;

pub const API_VERSION: &str = "chat/v1";

#[derive(Clone)]
pub struct Resource {
    pub path: PathBuf,
    pub kind: String,
    pub doc: Value,
    pub team: Option<String>,
    pub slot: Option<String>,
}

impl Resource {
    pub fn stem(&self) -> String {
        self.path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or_default()
            .to_string()
    }

    pub fn name(&self) -> String {
        self.doc
            .get("name")
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_string)
            .unwrap_or_else(|| self.stem())
    }

    pub fn scope(&self) -> Option<(String, String)> {
        Some((self.team.clone()?, self.slot.clone()?))
    }
}

fn walk_yaml(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(dir) else { return };
    let mut paths: Vec<PathBuf> = entries.flatten().map(|e| e.path()).collect();
    paths.sort();
    for path in paths {
        let name = path.file_name().and_then(|n| n.to_str()).unwrap_or_default();
        if name.starts_with('.') || path.is_symlink() {
            continue;
        }
        if path.is_dir() {
            if matches!(name, "artifacts" | "worktrees" | "bin" | "vcs") {
                continue;
            }
            walk_yaml(&path, out);
        } else {
            let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("");
            if ext == "yaml" || ext == "yml" {
                out.push(path);
            }
        }
    }
}

fn scope_from_path(root: &Path, path: &Path) -> (Option<String>, Option<String>) {
    let base = crate::paths::data_dir(root);
    let Ok(rel) = path.strip_prefix(&base) else { return (None, None) };
    let parts: Vec<String> = rel
        .components()
        .map(|c| c.as_os_str().to_string_lossy().to_string())
        .collect();
    if parts.first().map(String::as_str) == Some("teams") && parts.len() >= 4 {
        let team = parts.get(1).cloned();
        let slot = parts.get(2).cloned();
        (team, slot)
    } else if parts.first().map(String::as_str) == Some("teams") {
        (parts.get(1).cloned(), None)
    } else {
        (None, None)
    }
}

pub fn scan(root: &Path) -> Vec<Resource> {
    let mut files = Vec::new();
    walk_yaml(&crate::paths::data_dir(root), &mut files);
    let mut out = Vec::new();
    for path in files {
        let text = match std::fs::read_to_string(&path) {
            Ok(t) => t,
            Err(_) => continue,
        };
        let docs = match crate::jobs::yaml::parse_documents(&text) {
            Ok(d) => d,
            Err(e) => {
                eprintln!("resources: {}: {e}", path.display());
                continue;
            }
        };
        if docs.is_empty() {
            eprintln!("resources: {}: no documents (must define apiVersion: chat/v1 and kind:)", path.display());
            continue;
        }
        let (team, slot) = scope_from_path(root, &path);
        for doc in docs {
            let Some(obj) = doc.as_object() else {
                eprintln!("resources: {}: document must be a mapping with apiVersion and kind", path.display());
                continue;
            };
            let api = obj.get("apiVersion").and_then(Value::as_str).unwrap_or_default();
            if api != API_VERSION {
                eprintln!("resources: {}: apiVersion must be '{API_VERSION}' (got '{api}')", path.display());
                continue;
            }
            let kind = obj.get("kind").and_then(Value::as_str).unwrap_or_default().trim().to_string();
            if kind.is_empty() {
                eprintln!("resources: {}: missing kind", path.display());
                continue;
            }
            out.push(Resource {
                path: path.clone(),
                kind,
                doc,
                team: team.clone(),
                slot: slot.clone(),
            });
        }
    }
    out
}

pub fn kind(root: &Path, want: &str) -> Vec<Resource> {
    scan(root)
        .into_iter()
        .filter(|r| r.kind == want)
        .collect()
}

pub fn dir_has_kind(dir: &Path, want: &str) -> bool {
    let mut files = Vec::new();
    walk_yaml(dir, &mut files);
    for path in files {
        let Ok(text) = std::fs::read_to_string(&path) else { continue };
        let Ok(docs) = crate::jobs::yaml::parse_documents(&text) else { continue };
        for doc in docs {
            if doc.get("apiVersion").and_then(Value::as_str) == Some(API_VERSION)
                && doc.get("kind").and_then(Value::as_str) == Some(want)
            {
                return true;
            }
        }
    }
    false
}

pub fn doc_yaml(doc: &Value) -> String {
    crate::factory::defs::yaml_text(doc)
}

pub fn meta<'a>(doc: &'a Value, key: &str) -> Option<&'a str> {
    doc.get("metadata")
        .and_then(|m| m.get(key))
        .or_else(|| doc.get(key))
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
}

pub fn field<'a>(doc: &'a Value, key: &str) -> Option<&'a Value> {
    doc.get("spec")
        .and_then(|s| s.get(key))
        .or_else(|| doc.get(key))
}

pub fn name_of(doc: &Value, fallback: &str) -> String {
    meta(doc, "name")
        .map(str::to_string)
        .unwrap_or_else(|| fallback.to_string())
}
