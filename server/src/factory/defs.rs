use std::collections::{BTreeMap, HashMap};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::{Arc, Mutex, OnceLock};

use serde_json::{json, Value};

use super::grammar;
use super::store;
use crate::err::ApiError;

#[derive(Clone, Debug)]
pub struct Tree {
    pub sha: String,
    pub files: BTreeMap<String, String>,
}

impl Tree {
    pub fn get(&self, path: &str) -> Option<&str> {
        self.files.get(path).map(String::as_str)
    }

    pub fn factory(&self) -> Value {
        self.get("factory.yaml")
            .and_then(|t| crate::jobs::yaml::parse(t).ok())
            .unwrap_or(Value::Null)
    }

    pub fn list(&self) -> Vec<(String, String)> {
        self.files.iter().map(|(p, t)| (p.clone(), t.clone())).collect()
    }
}

fn cache() -> &'static Mutex<HashMap<(PathBuf, String), Arc<Tree>>> {
    static C: OnceLock<Mutex<HashMap<(PathBuf, String), Arc<Tree>>>> = OnceLock::new();
    C.get_or_init(|| Mutex::new(HashMap::new()))
}

fn git(dir: &Path, args: &[&str]) -> Result<String, String> {
    let out = Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(args)
        .output()
        .map_err(|e| e.to_string())?;
    if out.status.success() {
        Ok(String::from_utf8_lossy(&out.stdout).to_string())
    } else {
        Err(String::from_utf8_lossy(&out.stderr).trim().to_string())
    }
}

fn git_input(dir: &Path, args: &[&str], input: &str) -> Result<Vec<u8>, String> {
    use std::io::Write;
    let mut child = Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(args)
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .map_err(|e| e.to_string())?;
    child
        .stdin
        .take()
        .ok_or("no stdin")?
        .write_all(input.as_bytes())
        .map_err(|e| e.to_string())?;
    let out = child.wait_with_output().map_err(|e| e.to_string())?;
    if out.status.success() {
        Ok(out.stdout)
    } else {
        Err(String::from_utf8_lossy(&out.stderr).trim().to_string())
    }
}

pub fn is_repo(dir: &Path) -> bool {
    git(dir, &["rev-parse", "--is-inside-work-tree"]).map(|s| s.trim() == "true").unwrap_or(false)
}

pub fn head(dir: &Path) -> Option<String> {
    git(dir, &["rev-parse", "HEAD"]).ok().map(|s| s.trim().to_string()).filter(|s| !s.is_empty())
}

fn yaml_bundle(rel: &str, text: &str, out: &mut BTreeMap<String, String>) {
    let docs = match crate::jobs::yaml::parse_documents(text) {
        Ok(d) => d,
        Err(e) => {
            eprintln!("factory: {}: {e}", rel);
            return;
        }
    };
    let stem = Path::new(rel)
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("resource")
        .to_string();
    for doc in docs {
        let Some(obj) = doc.as_object() else {
            eprintln!("factory: {}: document must be a mapping", rel);
            continue;
        };
        let api = obj.get("apiVersion").and_then(Value::as_str).unwrap_or_default();
        if api != crate::resources::API_VERSION {
            eprintln!("factory: {}: apiVersion must be '{}' (got '{api}')", rel, crate::resources::API_VERSION);
            continue;
        }
        let kind = obj.get("kind").and_then(Value::as_str).unwrap_or_default().trim().to_string();
        if kind.is_empty() {
            eprintln!("factory: {}: document is missing kind", rel);
            continue;
        }
        let name = obj
            .get("name")
            .or_else(|| obj.get("displayName"))
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_string)
            .unwrap_or_else(|| stem.clone());
        let full = obj.clone();
        let mut stripped = obj.clone();
        stripped.remove("apiVersion");
        stripped.remove("kind");
        let target = match kind.as_str() {
            "Factory" | "Blueprint" => Some(("factory.yaml".to_string(), yaml_text(&Value::Object(full.clone())))),
            "Worker" | "Agent" => {
                let mut front = stripped.clone();
                let body = ["prompt", "body", "soul", "system"]
                    .iter()
                    .find_map(|k| front.remove(*k))
                    .and_then(|v| v.as_str().map(str::to_string))
                    .unwrap_or_default();
                front.remove("name");
                Some((format!("workers/{name}.md"), markdown(&Value::Object(front), &body)))
            }
            "Scorer" => {
                let mut front = stripped.clone();
                let body = ["rubric", "body", "prompt"]
                    .iter()
                    .find_map(|k| front.remove(*k))
                    .and_then(|v| v.as_str().map(str::to_string))
                    .unwrap_or_default();
                front.remove("name");
                Some((format!("scorers/{name}.md"), markdown(&Value::Object(front), &body)))
            }
            "Automation" => {
                let mut front = stripped.clone();
                let body = ["prompt", "body"]
                    .iter()
                    .find_map(|k| front.remove(*k))
                    .and_then(|v| v.as_str().map(str::to_string))
                    .unwrap_or_default();
                front.remove("name");
                Some((format!("automations/{name}.md"), markdown(&Value::Object(front), &body)))
            }
            "StagePrompt" => {
                let body = ["prompt", "body"]
                    .iter()
                    .find_map(|k| stripped.get(*k))
                    .and_then(|v| v.as_str().map(str::to_string))
                    .unwrap_or_default();
                Some((format!("stages/{name}.md"), body))
            }
            "Runner" => Some((format!("runners/{name}.yaml"), yaml_text(&Value::Object(full.clone())))),
            "BenchmarkSuite" => Some((format!("benchmarks/{name}.yaml"), yaml_text(&Value::Object(full.clone())))),
            "BenchmarkTask" => {
                let mut task = full.clone();
                let suite = task.get("suite").and_then(Value::as_str).unwrap_or_default().trim().to_string();
                task.remove("suite");
                if suite.is_empty() {
                    eprintln!("factory: {}: BenchmarkTask needs 'suite'", rel);
                    None
                } else {
                    Some((format!("benchmarks/{suite}/tasks/{name}.yaml"), yaml_text(&Value::Object(task))))
                }
            }
            "Webhook" => Some((format!("webhooks/{name}.yaml"), yaml_text(&Value::Object(full.clone())))),
            "Project" | "Repo" => None,
            other => {
                eprintln!("factory: {}: unknown kind '{other}'", rel);
                None
            }
        };
        if let Some((path, content)) = target {
            out.insert(path, content);
        }
    }
}

fn walk(dir: &Path, prefix: &str, out: &mut BTreeMap<String, String>) {
    let Ok(entries) = std::fs::read_dir(dir) else { return };
    let mut names: Vec<_> = entries.flatten().map(|e| e.path()).collect();
    names.sort();
    for path in names {
        let name = path.file_name().unwrap_or_default().to_string_lossy().to_string();
        if name.starts_with('.') || name == "target" || name == "node_modules" {
            continue;
        }
        let rel = if prefix.is_empty() { name.clone() } else { format!("{prefix}/{name}") };
        if path.is_symlink() {
            continue;
        }
        if path.is_dir() {
            walk(&path, &rel, out);
        } else {
            let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("");
            if ext == "yaml" || ext == "yml" {
                if let Ok(text) = std::fs::read_to_string(&path) {
                    yaml_bundle(&rel, &text.replace("\r\n", "\n"), out);
                }
            } else if grammar::classify(&rel).0 != "unrelated" {
                if let Ok(text) = std::fs::read_to_string(&path) {
                    out.insert(rel, text.replace("\r\n", "\n"));
                }
            }
        }
    }
}

pub fn working(dir: &Path) -> Tree {
    let mut files = BTreeMap::new();
    walk(dir, "", &mut files);
    Tree { sha: String::new(), files }
}

pub fn committed(dir: &Path) -> Tree {
    at(dir, "")
}

pub fn at(dir: &Path, rev: &str) -> Tree {
    let rev = if rev.trim().is_empty() { "HEAD" } else { rev.trim() };
    let Some(sha) = git(dir, &["rev-parse", "--verify", "--quiet", &format!("{rev}^{{commit}}")])
        .ok()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
    else {
        return working(dir);
    };
    let key = (dir.to_path_buf(), sha.clone());
    if let Some(t) = cache().lock().unwrap().get(&key) {
        return (**t).clone();
    }
    let listing = git(dir, &["ls-tree", "-r", "--name-only", &sha, "--", "."]).unwrap_or_default();
    let paths: Vec<String> = listing
        .lines()
        .map(str::to_string)
        .filter(|p| {
            if p.split('/').any(|seg| seg.starts_with('.')) {
                return false;
            }
            p.ends_with(".yaml") || p.ends_with(".yml") || grammar::classify(p).0 != "unrelated"
        })
        .collect();
    let mut files = BTreeMap::new();
    if !paths.is_empty() {
        let input: String = paths.iter().map(|p| format!("{sha}:./{p}\n")).collect();
        if let Ok(raw) = git_input(dir, &["cat-file", "--batch"], &input) {
            let mut i = 0usize;
            for p in &paths {
                let Some(nl) = raw[i..].iter().position(|b| *b == b'\n') else { break };
                let header = String::from_utf8_lossy(&raw[i..i + nl]).to_string();
                i += nl + 1;
                let size: usize = header.split_whitespace().nth(2).and_then(|s| s.parse().ok()).unwrap_or(0);
                if header.ends_with("missing") {
                    continue;
                }
                let body = String::from_utf8_lossy(&raw[i..(i + size).min(raw.len())]).replace("\r\n", "\n");
                i += size + 1;
                if p.ends_with(".yaml") || p.ends_with(".yml") {
                    yaml_bundle(p, &body, &mut files);
                } else {
                    files.insert(p.clone(), body);
                }
            }
        }
    }
    let tree = Tree { sha, files };
    cache().lock().unwrap().insert(key, Arc::new(tree.clone()));
    tree
}

pub fn dirty(dir: &Path) -> Vec<String> {
    git(dir, &["status", "--porcelain", "--untracked-files=all", "--", "."])
        .unwrap_or_default()
        .lines()
        .filter_map(|l| l.get(3..))
        .map(|p| p.trim_matches('"').to_string())
        .collect()
}

fn prefix(dir: &Path) -> String {
    git(dir, &["rev-parse", "--show-prefix"]).map(|s| s.trim().to_string()).unwrap_or_default()
}

pub fn ensure_repo(dir: &Path) -> Result<(), String> {
    if !is_repo(dir) {
        git(dir, &["init", "-q"])?;
    }
    let ignore = dir.join(".gitignore");
    let current = std::fs::read_to_string(&ignore).unwrap_or_default();
    if !current.lines().any(|l| l.trim() == ".secrets.yaml") {
        let mut next = current.clone();
        if !next.is_empty() && !next.ends_with('\n') {
            next.push('\n');
        }
        next.push_str(".secrets.yaml\n");
        std::fs::write(&ignore, next).map_err(|e| e.to_string())?;
    }
    if head(dir).is_none() {
        commit(dir, "factory: initial definition", "chat", false)?;
    }
    Ok(())
}

pub fn commit(dir: &Path, message: &str, author: &str, push: bool) -> Result<Value, String> {
    let message = message.trim();
    if message.is_empty() {
        return Err("a commit message is required".into());
    }
    git(dir, &["add", "-A", "--", "."])?;
    let staged = git(dir, &["diff", "--cached", "--name-only", "--", "."]).unwrap_or_default();
    if staged.trim().is_empty() && head(dir).is_some() {
        return Ok(json!({ "committed": false, "sha": head(dir), "reason": "nothing to commit" }));
    }
    let who = if author.trim().is_empty() { "chat" } else { author.trim() };
    let ident = format!("{who} <{}@chat.invalid>", who.to_ascii_lowercase().replace(' ', "."));
    git(
        dir,
        &[
            "-c", &format!("user.name={who}"),
            "-c", &format!("user.email={}@chat.invalid", who.to_ascii_lowercase().replace(' ', ".")),
            "commit", "-q", "--author", &ident, "-m", message, "--", ".",
        ],
    )?;
    let sha = head(dir).unwrap_or_default();
    let mut pushed = Value::Null;
    if push {
        pushed = match git(dir, &["push", "-q"]) {
            Ok(_) => json!(true),
            Err(e) => json!({ "error": e }),
        };
    }
    Ok(json!({ "committed": true, "sha": sha, "files": staged.lines().collect::<Vec<_>>(), "pushed": pushed, "prefix": prefix(dir) }))
}

pub fn safe_rel(path: &str) -> Result<String, ApiError> {
    let p = path.trim().trim_start_matches("./").to_string();
    if p.is_empty() || p.starts_with('/') || p.split('/').any(|s| s == ".." || s.is_empty() || s.starts_with('.')) {
        return Err(ApiError::validation(format!("'{path}' is not a definition path")));
    }
    Ok(p)
}

pub fn write(dir: &Path, path: &str, content: &str) -> Result<(), ApiError> {
    let rel = safe_rel(path)?;
    let full = dir.join(&rel);
    if let Some(parent) = full.parent() {
        std::fs::create_dir_all(parent).map_err(|e| ApiError::internal(e.to_string()))?;
    }
    std::fs::write(&full, content).map_err(|e| ApiError::internal(e.to_string()))
}

pub fn remove(dir: &Path, path: &str) -> Result<(), ApiError> {
    let rel = safe_rel(path)?;
    let full = dir.join(&rel);
    if full.is_file() {
        std::fs::remove_file(&full).map_err(|e| ApiError::internal(e.to_string()))?;
    }
    let mut parent = full.parent().map(Path::to_path_buf);
    while let Some(p) = parent {
        if p == dir || std::fs::read_dir(&p).map(|mut d| d.next().is_some()).unwrap_or(true) {
            break;
        }
        let _ = std::fs::remove_dir(&p);
        parent = p.parent().map(Path::to_path_buf);
    }
    Ok(())
}

pub fn validate(tree: &Tree) -> Vec<grammar::Problem> {
    super::invariants::check(&tree.list())
}

/// Validate a factory tree against the team's `kind: Worker` resources, which
/// are the only workers a blueprint may reference.
pub fn validate_for(root: &Path, team: &str, tree: &Tree) -> Vec<grammar::Problem> {
    let mut extra: Vec<(String, Value)> = Vec::new();
    let mut resources = crate::resources::kind(root, crate::agents_files::KIND_WORKER);
    resources.retain(|r| crate::agents_files::resource_scope(r).0 == team);
    for r in resources {
        let name = crate::agents_files::resource_name(&r);
        let mut doc = r
            .doc
            .get("spec")
            .and_then(Value::as_object)
            .cloned()
            .unwrap_or_default();
        if let Some(desc) = crate::resources::meta(&r.doc, "description") {
            doc.entry("description".to_string()).or_insert_with(|| json!(desc));
        }
        let mut value = Value::Object(doc);
        if let Some(obj) = value.as_object_mut() {
            // invariants look at frontmatter-style fields (workerRole, runner).
            if let Some(system) = obj.get("system").and_then(Value::as_str).map(str::to_string) {
                obj.insert("prompt".into(), json!(system));
            }
        }
        extra.push((name, value));
    }
    super::invariants::check_with_workers(&tree.list(), &extra)
}

pub fn write_and_commit(dir: &Path, edits: &[(String, Option<String>)], message: &str, author: &str) -> Result<Value, ApiError> {
    let before: Vec<(String, Option<String>)> = edits
        .iter()
        .map(|(p, _)| (p.clone(), std::fs::read_to_string(dir.join(p)).ok()))
        .collect();
    for (p, text) in edits {
        match text {
            Some(t) => write(dir, p, t)?,
            None => remove(dir, p)?,
        }
    }
    let mut tree = working(dir);
    let ours: Vec<&String> = edits.iter().map(|(p, _)| p).collect();
    let committed_tree = committed(dir);
    for (p, t) in committed_tree.files.iter() {
        if !ours.contains(&p) {
            tree.files.insert(p.clone(), t.clone());
        }
    }
    for p in tree.files.keys().cloned().collect::<Vec<_>>() {
        if !ours.contains(&&p) && !committed_tree.files.contains_key(&p) {
            tree.files.remove(&p);
        }
    }
    let problems = validate(&tree);
    if !problems.is_empty() {
        for (p, old) in before {
            let _ = match old {
                Some(t) => write(dir, &p, &t),
                None => remove(dir, &p),
            };
        }
        return Err(ApiError::validation("the definition would not validate").detail(json!({
            "problems": store::problems_json(&problems),
        })));
    }
    for (p, _) in edits {
        let _ = git(dir, &["add", "-A", "--", p]);
    }
    let who = if author.trim().is_empty() { "chat" } else { author.trim() };
    let email = format!("{}@chat.invalid", who.to_ascii_lowercase().replace(' ', "."));
    let mut args: Vec<String> = vec![
        "-c".into(), format!("user.name={who}"),
        "-c".into(), format!("user.email={email}"),
        "commit".into(), "-q".into(), "--author".into(), format!("{who} <{email}>"), "-m".into(), message.to_string(), "--".into(),
    ];
    args.extend(edits.iter().map(|(p, _)| p.clone()));
    let refs: Vec<&str> = args.iter().map(String::as_str).collect();
    git(dir, &refs).map_err(ApiError::internal)?;
    Ok(json!({ "committed": true, "sha": head(dir) }))
}

pub fn secrets(dir: &Path) -> BTreeMap<String, String> {
    std::fs::read_to_string(dir.join(".secrets.yaml"))
        .ok()
        .and_then(|t| crate::jobs::yaml::parse(&t).ok())
        .and_then(|v| v.as_object().cloned())
        .map(|m| {
            m.into_iter()
                .filter_map(|(k, v)| v.as_str().map(|s| (k, s.to_string())))
                .collect()
        })
        .unwrap_or_default()
}

pub fn set_secret(dir: &Path, name: &str, value: &str) -> Result<(), ApiError> {
    ensure_repo(dir).map_err(ApiError::internal)?;
    let mut all = secrets(dir);
    all.insert(name.to_string(), value.to_string());
    write_secrets(dir, &all)
}

pub fn remove_secret(dir: &Path, name: &str) -> Result<(), ApiError> {
    let mut all = secrets(dir);
    if all.remove(name).is_none() {
        return Ok(());
    }
    write_secrets(dir, &all)
}

fn write_secrets(dir: &Path, all: &BTreeMap<String, String>) -> Result<(), ApiError> {
    let text: String = all
        .iter()
        .map(|(k, v)| format!("{k}: {}\n", serde_json::to_string(v).unwrap_or_default()))
        .collect();
    std::fs::write(dir.join(".secrets.yaml"), text).map_err(|e| ApiError::internal(e.to_string()))
}

pub fn split_frontmatter(text: &str) -> (Value, String) {
    let mut lines = text.lines();
    if lines.next().map(str::trim) != Some("---") {
        return (json!({}), text.to_string());
    }
    let mut fm = String::new();
    let mut body = String::new();
    let mut in_fm = true;
    for line in lines {
        if in_fm && line.trim() == "---" {
            in_fm = false;
            continue;
        }
        if in_fm {
            fm.push_str(line);
            fm.push('\n');
        } else {
            body.push_str(line);
            body.push('\n');
        }
    }
    let doc = crate::jobs::yaml::parse(&fm).ok().filter(Value::is_object).unwrap_or_else(|| json!({}));
    (doc, body.trim().to_string())
}

pub fn yaml_text(v: &Value) -> String {
    let mut out = String::new();
    emit(v, 0, &mut out);
    out
}

pub fn markdown(front: &Value, body: &str) -> String {
    format!("---\n{}---\n{}\n", yaml_text(front), body.trim())
}

fn scalar(v: &Value) -> String {
    match v {
        Value::String(s) => {
            let plain = !s.is_empty()
                && !s.contains(['\n', ':', '#', '"', '\'', '{', '}', '[', ']', ',', '&', '*', '!', '|', '>', '%', '@', '`'])
                && !s.starts_with([' ', '-', '?'])
                && !s.ends_with(' ')
                && !matches!(s.as_str(), "true" | "false" | "null" | "yes" | "no" | "on" | "off" | "~")
                && s.parse::<f64>().is_err();
            if plain { s.clone() } else { serde_json::to_string(s).unwrap_or_default() }
        }
        Value::Null => "null".into(),
        other => other.to_string(),
    }
}

fn emit(v: &Value, indent: usize, out: &mut String) {
    let pad = " ".repeat(indent);
    match v {
        Value::Object(m) => {
            for (k, val) in m {
                match val {
                    Value::Object(inner) if !inner.is_empty() => {
                        out.push_str(&format!("{pad}{k}:\n"));
                        emit(val, indent + 2, out);
                    }
                    Value::Array(items) if !items.is_empty() => {
                        out.push_str(&format!("{pad}{k}:\n"));
                        emit(val, indent + 2, out);
                    }
                    Value::Object(_) => out.push_str(&format!("{pad}{k}: {{}}\n")),
                    Value::Array(_) => out.push_str(&format!("{pad}{k}: []\n")),
                    _ => out.push_str(&format!("{pad}{k}: {}\n", scalar(val))),
                }
            }
        }
        Value::Array(items) => {
            for item in items {
                match item {
                    Value::Object(m) if !m.is_empty() => {
                        let mut inner = String::new();
                        emit(item, indent + 2, &mut inner);
                        let trimmed = inner.trim_start_matches(' ').to_string();
                        out.push_str(&format!("{pad}- {trimmed}"));
                    }
                    _ => out.push_str(&format!("{pad}- {}\n", scalar(item))),
                }
            }
        }
        other => out.push_str(&format!("{pad}{}\n", scalar(other))),
    }
}

pub struct Factory {
    pub id: String,
    pub team_id: String,
    pub team: String,
    pub slug: String,
    pub dir: PathBuf,
}

pub fn factories_root(root: &Path) -> PathBuf {
    std::env::var("CHAT_FACTORIES_ROOT")
        .map(PathBuf::from)
        .unwrap_or_else(|_| crate::paths::data_dir(root).join("teams"))
}

pub fn resolve(root: &Path, team: &str, slug: &str) -> Result<Factory, ApiError> {
    crate::db::with(root, |c| {
        let f = store::factory_by_slug(c, team, slug)
            .ok_or_else(|| ApiError::not_found("factory_not_found", format!("factory '{slug}' not found")))?;
        Ok(Factory {
            id: f["id"].as_str().unwrap_or_default().to_string(),
            team_id: f["teamId"].as_str().unwrap_or_default().to_string(),
            team: team.to_string(),
            slug: slug.to_string(),
            dir: PathBuf::from(f["sourcePath"].as_str().unwrap_or_default()),
        })
    })?
}

pub fn by_id(root: &Path, id: &str) -> Option<Factory> {
    crate::db::with(root, |c| {
        let f = store::factory_by_id(c, id)?;
        Some(Factory {
            id: id.to_string(),
            team_id: f["teamId"].as_str().unwrap_or_default().to_string(),
            team: f["teamSlug"].as_str().unwrap_or_default().to_string(),
            slug: f["slug"].as_str().unwrap_or_default().to_string(),
            dir: PathBuf::from(f["sourcePath"].as_str().unwrap_or_default()),
        })
    })
    .ok()
    .flatten()
}

pub fn all(root: &Path) -> Vec<Factory> {
    crate::db::with(root, |c| {
        super::teams_yaml::sync(c, root);
        store::list_factories(c, None)
            .into_iter()
            .map(|f| Factory {
                id: f["id"].as_str().unwrap_or_default().to_string(),
                team_id: f["teamId"].as_str().unwrap_or_default().to_string(),
                team: f["teamSlug"].as_str().unwrap_or_default().to_string(),
                slug: f["slug"].as_str().unwrap_or_default().to_string(),
                dir: PathBuf::from(f["sourcePath"].as_str().unwrap_or_default()),
            })
            .filter(|f| crate::resources::dir_has_kind(&f.dir, "Blueprint") || crate::resources::dir_has_kind(&f.dir, "Factory"))
            .collect()
    })
    .unwrap_or_default()
}
