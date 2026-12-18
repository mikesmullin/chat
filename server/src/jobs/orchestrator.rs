use std::collections::{BTreeMap, HashMap};
use std::path::Path;
use std::sync::{Arc, Condvar, Mutex};

use serde_json::{json, Value};

use super::drivers;
use super::store;
use crate::err::ApiError;

struct Park {
    answered: Option<String>,
    stopped: bool,
}

fn parks() -> &'static Mutex<HashMap<i64, Arc<(Mutex<Park>, Condvar)>>> {
    static PARKS: std::sync::OnceLock<Mutex<HashMap<i64, Arc<(Mutex<Park>, Condvar)>>>> =
        std::sync::OnceLock::new();
    PARKS.get_or_init(|| Mutex::new(HashMap::new()))
}

fn aborts() -> &'static Mutex<HashMap<i64, Arc<Mutex<bool>>>> {
    static ABORTS: std::sync::OnceLock<Mutex<HashMap<i64, Arc<Mutex<bool>>>>> =
        std::sync::OnceLock::new();
    ABORTS.get_or_init(|| Mutex::new(HashMap::new()))
}

fn park_for(run_id: i64) -> Arc<(Mutex<Park>, Condvar)> {
    let mut map = parks().lock().unwrap();
    map.entry(run_id)
        .or_insert_with(|| Arc::new((Mutex::new(Park { answered: None, stopped: false }), Condvar::new())))
        .clone()
}

pub(crate) fn abort_flag(run_id: i64) -> Arc<Mutex<bool>> {
    let mut map = aborts().lock().unwrap();
    map.entry(run_id)
        .or_insert_with(|| Arc::new(Mutex::new(false)))
        .clone()
}

pub(crate) fn await_answer(run_id: i64, aborted: &Arc<Mutex<bool>>) -> Option<String> {
    let park = park_for(run_id);
    let mut guard = park.0.lock().unwrap();
    guard.answered = None;
    guard.stopped = false;
    loop {
        if guard.stopped || *aborted.lock().unwrap() {
            return None;
        }
        if let Some(a) = guard.answered.take() {
            return Some(a);
        }
        guard = park.1.wait_timeout(guard, std::time::Duration::from_millis(500)).unwrap().0;
    }
}

pub(crate) fn forget_run(run_id: i64) {
    parks().lock().unwrap().remove(&run_id);
    aborts().lock().unwrap().remove(&run_id);
}

pub(crate) fn journal(
    root: &Path,
    run_id: i64,
    stage: Option<&str>,
    kind: &str,
    level: &str,
    message: &str,
    data: &Value,
) {
    let _ = crate::db::with(root, |c| {
        store::journal(c, run_id, stage, kind, level, message, data);
        Ok::<(), String>(())
    });
}

pub(crate) fn set_stage(
    root: &Path,
    run_id: i64,
    name: &str,
    state: &str,
    sandbox_id: Option<&str>,
    session_id: Option<&str>,
    error: Option<&str>,
    started: bool,
    ended: bool,
) {
    let _ = crate::db::with(root, |c| {
        store::update_stage(c, run_id, name, state, sandbox_id, session_id, error, started, ended)
    });
}

pub(crate) fn set_run(
    root: &Path,
    run_id: i64,
    state: &str,
    error: Option<&str>,
    started: bool,
    ended: bool,
) {
    let _ = crate::db::with(root, |c| {
        store::set_run_state(c, run_id, state, error, started, ended)
    });
    crate::events::bump_jobs();
}

pub fn start(root: &Path) {
    finalize_boot(root);
    let root = root.to_path_buf();
    std::thread::spawn(move || loop {
        pump(&root);
        std::thread::sleep(std::time::Duration::from_secs(2));
    });
}

fn finalize_boot(root: &Path) {
    let active: Vec<Value> = crate::db::with(root, |c| {
        let runs = store::list_runs(c, None, "all", 200);
        runs.into_iter()
            .filter(|r| {
                store::active_run_states().contains(
                    &r.get("state").and_then(Value::as_str).unwrap_or_default(),
                )
            })
            .collect::<Vec<_>>()
    })
    .unwrap_or_default();
    for run in active {
        let id = run.get("id").and_then(Value::as_i64).unwrap_or(0);
        journal(
            root,
            id,
            None,
            "note",
            "warn",
            "run interrupted by restart; finalized as aborted",
            &json!({}),
        );
        finalize_run(root, id, "aborted", Some("interrupted by restart"));
    }
    // At boot no runs are executing, so every sandbox still recorded on a
    // terminal run's stage is a leftover; destroy it.
    let leaked: Vec<String> = crate::db::with(root, |c| {
        let mut out: Vec<String> = Vec::new();
        if let Ok(mut st) = c.prepare(
            "SELECT DISTINCT rs.sandbox_id FROM run_stages rs JOIN runs r ON r.id = rs.run_id \
             WHERE rs.sandbox_id IS NOT NULL AND rs.sandbox_id != '' \
             AND r.state NOT IN ('queued','running','blocked','posting','stopping')",
        ) {
            if let Ok(it) = st.query_map([], |r| r.get::<_, String>(0)) {
                for id in it.flatten() {
                    if !out.contains(&id) {
                        out.push(id);
                    }
                }
            }
        }
        out
    })
    .unwrap_or_default();
    for id in leaked {
        drivers::sandbox_destroy(root, &id);
    }
}

fn pump(root: &Path) {
    let queued: Vec<Value> =
        crate::db::with(root, |c| store::list_runs(c, None, "queued", 4)).unwrap_or_default();
    for run in queued {
        let id = run.get("id").and_then(Value::as_i64).unwrap_or(0);
        let job_id = run.get("jobId").and_then(Value::as_i64).unwrap_or(0);
        let _ = crate::db::with(root, |c| super::queue::claim_next(c));
        let _ = job_id;
        set_run(root, id, "running", None, true, false);
        let root_owned = root.to_path_buf();
        std::thread::spawn(move || execute_run(&root_owned, id));
    }
}

fn env_of(run: &Value) -> BTreeMap<String, String> {
    let mut out = BTreeMap::new();
    if let Some(map) = run.get("env").and_then(Value::as_object) {
        for (k, v) in map {
            if let Some(s) = v.as_str() {
                out.insert(k.clone(), s.to_string());
            }
        }
    }
    out
}

fn step_env(run_env: &BTreeMap<String, String>, stage: &Value) -> BTreeMap<String, String> {
    let mut out = run_env.clone();
    if let Some(map) = stage.get("env").and_then(Value::as_object) {
        for (k, v) in map {
            if let Some(s) = v.as_str() {
                out.insert(k.clone(), s.to_string());
            }
        }
    }
    out
}

fn render_tokens(text: &str, run: &Value) -> String {
    text.replace("<run_id>", &run.get("id").and_then(Value::as_i64).unwrap_or(0).to_string())
        .replace("<run_number>", &run.get("number").and_then(Value::as_i64).unwrap_or(0).to_string())
        .replace("<job>", run.get("jobName").and_then(Value::as_str).unwrap_or_default())
        .replace("<repo>", run.get("env").and_then(|e| e.get("REPO_NAME")).and_then(Value::as_str).unwrap_or_default())
        .replace("<branch>", run.get("env").and_then(|e| e.get("REPO_BRANCH")).and_then(Value::as_str).unwrap_or_default())
}

struct RunContext {
    root: std::path::PathBuf,
    run: Value,
    run_env: BTreeMap<String, String>,
    aborted: Arc<Mutex<bool>>,
    deadline: Option<std::time::Instant>,
    sandbox: Option<String>,
    worktree: Option<String>,
    session_ids: HashMap<String, String>,
    failed: bool,
}

fn execute_run(root: &Path, run_id: i64) {
    let Some(run) = crate::db::with(root, |c| store::run_by_id(c, run_id)).ok().flatten() else {
        return;
    };
    let job_name = run.get("jobName").and_then(Value::as_str).unwrap_or_default().to_string();
    let job = crate::db::with(root, |c| store::job_by_name(c, &job_name))
        .ok()
        .flatten()
        .unwrap_or(Value::Null);
    let from_disk = (job.get("sourceKind").and_then(Value::as_str) == Some("path"))
        .then(|| job.get("sourcePath").and_then(Value::as_str))
        .flatten()
        .filter(|p| Path::new(p).is_file())
        .and_then(|p| match super::jobfile::load_jobfile_path(p) {
            Ok(loaded) => Some(loaded.definition),
            Err(e) => {
                journal(root, run_id, None, "note", "warn", &format!("{p} no longer validates; running the registered copy: {}", e.message), &json!({}));
                None
            }
        });
    let definition = from_disk.unwrap_or_else(|| job.get("definition").cloned().unwrap_or(Value::Null));
    let run_env = env_of(&run);
    if let Some(fid) = run.get("factoryId").and_then(Value::as_str).filter(|s| !s.is_empty()) {
        execute_factory(root, run_id, run.clone(), fid.to_string());
        forget_run(run_id);
        return;
    }

    let repo_path = run_env.get("REPO_PATH").cloned();
    let branch = run_env.get("REPO_BRANCH").cloned().unwrap_or_default();
    let mut worktree = None;
    if let Some(repo_path) = &repo_path {
        if !repo_path.is_empty() && Path::new(repo_path).is_dir() {
            let dir = super::worktree::run_worktree_dir(root, run_id);
            match super::worktree::create_run_worktree(Path::new(repo_path), &branch, &dir) {
                Ok((head, _gitdir)) => {
                    journal(
                        root,
                        run_id,
                        None,
                        "note",
                        "info",
                        &format!("run worktree at {} ({}…)", dir.display(), &head[..7.min(head.len())]),
                        &json!({ "path": dir.to_string_lossy(), "commit": head }),
                    );
                    worktree = Some(dir.to_string_lossy().to_string());
                }
                Err(e) => {
                    journal(root, run_id, None, "error", "error", &e, &json!({}));
                }
            }
        }
    }

    let mut ctx = RunContext {
        root: root.to_path_buf(),
        run: run.clone(),
        run_env: run_env.clone(),
        aborted: abort_flag(run_id),
        deadline: None,
        sandbox: None,
        worktree: worktree.clone(),
        session_ids: HashMap::new(),
        failed: false,
    };

    let mut graph = super::graph::normalise(&definition);
    if let Some(stage) = run_env.get("START_STAGE") {
        if graph.node(stage).is_some() {
            graph.start = stage.clone();
        }
    }
    crate::db::with(root, |c| {
        for (i, node) in graph.nodes.iter().enumerate() {
            let _ = store::insert_stage(c, run_id, &node.id, i as i64, node.group.as_deref());
        }
        Ok::<(), String>(())
    })
    .ok();

    let mut node = graph.start.clone();
    while !node.is_empty() {
        if ctx.failed || *ctx.aborted.lock().unwrap() {
            break;
        }
        let Some(current) = graph.node(&node).cloned() else {
            break;
        };
        let mark = crate::db::with(root, |c| store::last_journal_id(c, run_id)).unwrap_or(0);
        if current.stage.get("parallel").and_then(Value::as_array).is_some() {
            walk_fork(&mut ctx, &current.stage);
        } else {
            walk_stage(&mut ctx, &current.stage, current.group.as_deref());
        }
        if ctx.failed {
            break;
        }
        let visit = visit_text(root, run_id, mark, &node);
        node = decide_next(root, &graph, &node, &mut ctx, &visit);
    }

    if *ctx.aborted.lock().unwrap() {
        finalize_run(root, run_id, "aborted", Some("stopped"));
    } else if ctx.failed {
        finalize_run(root, run_id, "failure", Some("a stage failed"));
    } else {
        set_run(root, run_id, "posting", None, false, false);
        let outcome = walk_posts(&mut ctx, &definition);
        if outcome {
            finalize_run(root, run_id, "success", None);
        } else {
            finalize_run(root, run_id, "failure", Some("post-condition failed"));
        }
    }

    if let Some(sandbox) = ctx.sandbox.take() {
        drivers::sandbox_destroy(root, &sandbox);
    }
    if let (Some(repo_path), Some(wt)) = (repo_path, worktree) {
        super::worktree::remove_run_worktree(Path::new(&repo_path), Path::new(&wt));
    }
    forget_run(run_id);
}

fn decide_next(root: &Path, graph: &super::graph::Graph, node: &str, ctx: &mut RunContext, visit: &str) -> String {
    let edges = graph.outgoing(node);
    if edges.is_empty() {
        return String::new();
    }
    let mut unresolved: Vec<&super::graph::Edge> = Vec::new();
    for edge in &edges {
        if edge.when.is_empty() {
            return edge.to.clone();
        }
        unresolved.push(edge);
    }
    if unresolved.is_empty() {
        return String::new();
    }
    // Ask the System One model first: the `when:` conditions are prose, so the
    // judgement is a choice over the outgoing edges, scored against what this
    // stage just produced.
    let candidates: Vec<(String, String)> = unresolved
        .iter()
        .map(|e| (e.to.clone(), e.when.clone()))
        .collect();
    if let Some(target) = super::graph::judge_route(visit, node, &candidates) {
        return target;
    }
    let mut question = format!("Transition from '{node}': which path?");
    for edge in &unresolved {
        question.push_str(&format!(" [{}] {}", edge.to, edge.when));
    }
    let stage = graph.node(node).map(|n| n.stage.clone()).unwrap_or(Value::Null);
    let step = serde_json::json!({ "input": { "question": question } });
    let ok = run_step(ctx, &stage, node, &step, "sandbox", None, 99);
    if !ok {
        return String::new();
    }
    set_stage(root, run_id_of(&ctx.run), node, "success", None, None, None, false, true);
    let answer = crate::db::with(root, |c| {
        store::journal_tail(c, run_id_of(&ctx.run), 40)
            .into_iter()
            .rev()
            .find_map(|entry| {
                let data = entry.get("data").cloned().unwrap_or(Value::Null);
                data.get("answer").and_then(Value::as_str).map(str::to_string)
            })
    })
    .ok()
    .flatten()
    .unwrap_or_default();
    for edge in &unresolved {
        if answer.contains(&edge.to) {
            return edge.to.clone();
        }
    }
    unresolved.first().map(|e| e.to.clone()).unwrap_or_default()
}

fn visit_text(root: &Path, run_id: i64, mark: i64, stage: &str) -> String {
    crate::db::with(root, |c| store::journal_since(c, run_id, mark, stage))
        .unwrap_or_default()
        .iter()
        .filter(|e| matches!(e["kind"].as_str(), Some("note" | "qa" | "llm" | "error")))
        .map(|e| e["message"].as_str().unwrap_or_default().to_string())
        .collect::<Vec<_>>()
        .join("\n")
}

struct FactoryRun {
    coordinator: String,
    factory: crate::factory::defs::Factory,
    tree: crate::factory::defs::Tree,
    params: Vec<String>,
    outputs: Vec<(String, String)>,
    visits: HashMap<String, i64>,
}

fn execute_factory(root: &Path, run_id: i64, run: Value, factory_id: String) {
    let Some(factory) = crate::factory::defs::by_id(root, &factory_id) else {
        journal(root, run_id, None, "error", "error", "the run's factory no longer exists", &json!({}));
        finalize_run(root, run_id, "failure", Some("factory not found"));
        return;
    };
    if run["env"].get("RUN_ROUTING").and_then(Value::as_str) == Some("coordinator") {
        crate::factory::coordinate::execute(root, run_id, run, factory);
        return;
    }
    let sha = run.get("definitionSha").and_then(Value::as_str).unwrap_or_default().to_string();
    let tree = crate::factory::defs::at(&factory.dir, &sha);
    let doc = tree.factory();
    let Some(bp) = crate::factory::plan::blueprint(&doc) else {
        journal(root, run_id, None, "error", "error", "the factory has no blueprint", &json!({}));
        finalize_run(root, run_id, "failure", Some("no blueprint"));
        return;
    };
    let run_env = env_of(&run);
    let params: Vec<String> = doc
        .get("params")
        .or_else(|| doc.pointer("/x-chat/params"))
        .and_then(Value::as_object)
        .map(|m| m.keys().cloned().collect())
        .unwrap_or_default();
    crate::db::with(root, |c| {
        for (i, stage) in bp.leaves().iter().enumerate() {
            let group = stage.path.rsplit_once('/').map(|(g, _)| g.to_string());
            let _ = store::insert_stage(c, run_id, &stage.name, i as i64, group.as_deref());
        }
        Ok::<(), String>(())
    })
    .ok();
    journal(
        root,
        run_id,
        None,
        "note",
        "info",
        &format!("blueprint of {} at {}", factory.slug, if tree.sha.is_empty() { "working tree".to_string() } else { tree.sha[..7.min(tree.sha.len())].to_string() }),
        &json!({ "factory": factory.slug, "sha": tree.sha, "params": params }),
    );
    let entry = run_env
        .get("START_STAGE")
        .and_then(|s| bp.path_to(s))
        .unwrap_or_default();
    let mut run_env = run_env;
    run_env.insert("RUN_COORDINATOR".into(), bp.worker.clone());
    let decision = super::graph::Decision::of(&doc);
    run_env.insert("RUN_DECISION_MODEL".into(), decision.model.clone());
    run_env.insert("RUN_DECISION_VIA".into(), decision.via_name().into());
    let mut ctx = RunContext {
        root: root.to_path_buf(),
        run: run.clone(),
        run_env,
        aborted: abort_flag(run_id),
        deadline: None,
        sandbox: None,
        worktree: None,
        session_ids: HashMap::new(),
        failed: false,
    };
    let mut f = FactoryRun { coordinator: bp.worker.clone(), factory, tree, params, outputs: Vec::new(), visits: HashMap::new() };
    let ok = walk_scope(&mut ctx, &mut f, &bp, &entry);
    let last = f.outputs.last().map(|(_, t)| clip(t, 600)).unwrap_or_default();
    let verdict = if *ctx.aborted.lock().unwrap() {
        "Run stopped.".to_string()
    } else if !ok || ctx.failed {
        format!("Run **failed**.{}", if last.is_empty() { String::new() } else { format!("\n\n{last}") })
    } else {
        format!("Run **complete**.{}", if last.is_empty() { String::new() } else { format!("\n\n{last}") })
    };
    crate::factory::run::narrate(root, run_id, &f.coordinator, &verdict);
    if let Some(sandbox) = ctx.sandbox.take() {
        drivers::sandbox_destroy(root, &sandbox);
    }
    if *ctx.aborted.lock().unwrap() {
        finalize_run(root, run_id, "aborted", Some("stopped"));
    } else if !ok || ctx.failed {
        finalize_run(root, run_id, "failure", Some("a stage failed"));
    } else {
        finalize_run(root, run_id, "success", None);
    }
}

fn clip(text: &str, max: usize) -> String {
    let t = text.trim();
    if t.chars().count() <= max {
        t.to_string()
    } else {
        format!("{}…", t.chars().take(max).collect::<String>())
    }
}

fn secs(d: std::time::Duration) -> String {
    let s = d.as_secs_f64();
    if s < 60.0 { format!("{s:.1}s") } else { format!("{}m {}s", (s / 60.0) as u64, (s % 60.0) as u64) }
}

fn halted(ctx: &RunContext) -> bool {
    ctx.failed || *ctx.aborted.lock().unwrap()
}

fn walk_scope(ctx: &mut RunContext, f: &mut FactoryRun, scope: &crate::factory::plan::Scope, entry: &[String]) -> bool {
    let root = ctx.root.clone();
    let run = run_id(ctx);
    let mut inner: Vec<String> = entry.get(1..).map(<[String]>::to_vec).unwrap_or_default();
    let mut node = match entry.first() {
        Some(first) => first.clone(),
        None => {
            let label = if scope.path.is_empty() { "start".to_string() } else { format!("{}/start", scope.path) };
            let request = ctx.run_env.get("RUN_REQUEST").cloned().unwrap_or_default();
            route(ctx, &label, &scope.start, &request)
        }
    };
    loop {
        if halted(ctx) {
            return false;
        }
        if node.is_empty() || node == "end" {
            return true;
        }
        let Some(stage) = scope.stages.get(&node) else {
            journal(&root, run, None, "error", "error", &format!("transition to unknown stage '{node}'"), &json!({ "scope": scope.path }));
            ctx.failed = true;
            return false;
        };
        let output = if let Some(child) = &stage.scope {
            journal(&root, run, Some(&stage.name), "stage_start", "info", &format!("scope '{}' entered", stage.path), &json!({ "scope": true }));
            set_stage(&root, run, &stage.name, "running", None, None, None, true, false);
            let ok = walk_scope(ctx, f, child, &std::mem::take(&mut inner));
            let state = if *ctx.aborted.lock().unwrap() { "aborted" } else if ok { "success" } else { "failure" };
            set_stage(&root, run, &stage.name, state, None, None, None, false, true);
            journal(&root, run, Some(&stage.name), "stage_end", "info", &format!("scope '{}' {state}", stage.path), &json!({ "state": state }));
            if !ok {
                return false;
            }
            let last = f.outputs.last().map(|(_, t)| t.clone()).unwrap_or_default();
            f.outputs.push((stage.name.clone(), last.clone()));
            last
        } else {
            match run_leaf(ctx, f, stage, &scope.worker) {
                Some(out) => out,
                None => return false,
            }
        };
        node = if stage.to.is_empty() { "end".to_string() } else { route(ctx, &stage.name, &stage.to, &output) };
    }
}

fn route(ctx: &mut RunContext, from: &str, edges: &[crate::factory::plan::Edge], output: &str) -> String {
    let root = ctx.root.clone();
    let run = run_id(ctx);
    if edges.is_empty() {
        return "end".to_string();
    }
    let mut conditional: Vec<&crate::factory::plan::Edge> = Vec::new();
    let mut fallback: Option<&crate::factory::plan::Edge> = None;
    for edge in edges {
        if edge.when.trim().is_empty() {
            fallback = Some(edge);
            break;
        }
        conditional.push(edge);
    }
    if conditional.is_empty() {
        return fallback.map(|e| e.to.clone()).unwrap_or_else(|| "end".to_string());
    }
    let candidates: Vec<(String, String)> = conditional.iter().map(|e| (e.to.clone(), e.when.clone())).collect();
    let decision = super::graph::Decision::from_env(&ctx.run_env);
    if let Some(target) = super::graph::judge_route_with(&decision, output, from, &candidates) {
        journal(&root, run, None, "note", "info", &format!("transition {from} → {target} (decided by the coordinating model)"), &json!({ "from": from, "to": target, "by": "model" }));
        let why = conditional.iter().find(|e| e.to == target).map(|e| e.when.clone()).unwrap_or_default();
        crate::factory::run::narrate(&root, run, &ctx.run_env.get("RUN_COORDINATOR").cloned().unwrap_or_default(), &format!("{} {} **{from}** → {} **{target}** — {why}", crate::factory::run::SEND_MARK, crate::factory::run::stage_mark(from), crate::factory::run::stage_mark(&target)));
        return target;
    }
    if let Some(edge) = fallback {
        journal(&root, run, None, "note", "info", &format!("transition {from} → {} (no condition held; unconditional edge)", edge.to), &json!({ "from": from, "to": edge.to, "by": "fallback" }));
        return edge.to.clone();
    }
    let mut question = format!("Transition from '{from}': which path?");
    for edge in &conditional {
        question.push_str(&format!(" [{}] {}", edge.to, edge.when));
    }
    let stage_name = from.rsplit('/').next().unwrap_or(from).to_string();
    let holder = if stage_name == "start" { None } else { Some(stage_name.as_str()) };
    let Some(answer) = ask(ctx, holder, &question) else {
        return String::new();
    };
    if let Some(name) = holder {
        set_stage(&root, run, name, "success", None, None, None, false, true);
    }
    let lower = answer.to_ascii_lowercase();
    conditional
        .iter()
        .find(|e| lower.contains(&e.to.to_ascii_lowercase()))
        .or(conditional.first())
        .map(|e| e.to.clone())
        .unwrap_or_default()
}

fn ask(ctx: &mut RunContext, stage: Option<&str>, question: &str) -> Option<String> {
    let name = stage.unwrap_or("");
    let coordinator = ctx.run_env.get("RUN_COORDINATOR").cloned().unwrap_or_default();
    crate::factory::run::narrate(&ctx.root, run_id(ctx), &coordinator, &format!("⏸ **Waiting on you** — {question}\n\nReply here to answer."));
    let fake = json!({ "env": {}, "steps": [] });
    let step = json!({ "input": { "question": question } });
    if !run_step(ctx, &fake, name, &step, "host", None, 99) {
        return None;
    }
    let answer = crate::db::with(&ctx.root, |c| {
        store::journal_tail(c, run_id_of(&ctx.run), 10)
            .into_iter()
            .rev()
            .find_map(|entry| entry.get("data").and_then(|d| d.get("answer")).and_then(Value::as_str).map(str::to_string))
    })
    .ok()
    .flatten();
    if let Some(a) = &answer {
        let session = crate::db::with(&ctx.root, |c| store::run_by_id(c, run_id(ctx)).and_then(|r| r["sessionId"].as_str().map(str::to_string)))
            .ok()
            .flatten();
        if let Some(session) = session {
            crate::factory::run::post(&session, "user", "operator", a);
        }
    }
    answer
}

fn run_leaf(ctx: &mut RunContext, f: &mut FactoryRun, stage: &crate::factory::plan::Stage, scope_worker: &str) -> Option<String> {
    let retries = crate::factory::plan::chat_ext(&stage.raw, "retries").and_then(Value::as_u64).unwrap_or(0).min(10);
    for attempt in 0..=retries {
        if attempt > 0 {
            let wait = 1u64 << (attempt - 1).min(6);
            journal(&ctx.root, run_id(ctx), Some(&stage.name), "note", "warn", &format!("retry {attempt}/{retries} of '{}' in {wait}s", stage.name), &json!({ "attempt": attempt, "retries": retries }));
            let until = std::time::Instant::now() + std::time::Duration::from_secs(wait);
            while std::time::Instant::now() < until {
                if *ctx.aborted.lock().unwrap() {
                    return None;
                }
                std::thread::sleep(std::time::Duration::from_millis(200));
            }
            ctx.failed = false;
        }
        if let Some(out) = visit_leaf(ctx, f, stage, scope_worker, attempt) {
            return Some(out);
        }
        if *ctx.aborted.lock().unwrap() {
            return None;
        }
    }
    ctx.failed = true;
    None
}

fn visit_leaf(ctx: &mut RunContext, f: &mut FactoryRun, stage: &crate::factory::plan::Stage, scope_worker: &str, attempt: u64) -> Option<String> {
    use crate::factory::plan::chat_ext;
    let root = ctx.root.clone();
    let run = run_id(ctx);
    let name = stage.name.clone();
    let visit = {
        let n = f.visits.entry(name.clone()).or_insert(0);
        *n += 1;
        *n
    };
    let worker = if stage.worker.is_empty() { scope_worker.to_string() } else { stage.worker.clone() };
    let mark = crate::db::with(&root, |c| store::last_journal_id(c, run)).unwrap_or(0);
    journal(&root, run, Some(&name), "stage_start", "info", &format!("stage '{}' started (visit {visit})", stage.path), &json!({ "visit": visit, "attempt": attempt, "worker": worker, "path": stage.path }));
    let began = std::time::Instant::now();
    let mut worker_session: Option<String> = None;
    let mut worker_reply: Option<String> = None;
    set_stage(&root, run, &name, "running", None, None, None, true, false);
    let mut env = serde_json::Map::new();
    if let Some(m) = chat_ext(&stage.raw, "env").and_then(Value::as_object) {
        env = m.clone();
    }
    let isolation = chat_ext(&stage.raw, "isolation").and_then(Value::as_str).unwrap_or("host").to_string();
    let synthetic = json!({ "name": name, "env": env });
    ctx.deadline = chat_ext(&stage.raw, "budget")
        .and_then(|b| b.get("wallClockMs"))
        .and_then(Value::as_i64)
        .map(|ms| std::time::Instant::now() + std::time::Duration::from_millis(ms as u64));
    let steps = chat_ext(&stage.raw, "steps").and_then(Value::as_array).cloned().unwrap_or_default();
    let mut ok = true;
    for (i, step) in steps.iter().enumerate() {
        if halted(ctx) {
            ok = false;
            break;
        }
        let kind = step.as_object().and_then(|m| m.keys().next()).cloned().unwrap_or_default();
        journal(&root, run, Some(&name), "step_start", "info", &format!("{kind} step {}", i + 1), &json!({ "index": i, "kind": kind }));
        let done = run_step(ctx, &synthetic, &name, step, &isolation, None, i);
        journal(&root, run, Some(&name), "step_end", if done { "info" } else { "error" }, &format!("{kind} step {} {}", i + 1, if done { "succeeded" } else { "failed" }), &json!({ "index": i, "ok": done }));
        if !done {
            ok = false;
            break;
        }
    }
    let prompt = crate::factory::plan::prompt_text(&f.tree, &stage.raw);
    if ok && steps.is_empty() && !prompt.trim().is_empty() && !halted(ctx) {
        let agent = crate::factory::run::qualified(&f.factory, &worker);
        let title = format!("{} · {} #{visit}", ctx.run_env.get("RUN_TITLE").cloned().unwrap_or_default(), stage.path);
        match drivers::seated_session(&agent, &worker, &title) {
            Ok(session) => {
                let _ = crate::db::with(&root, |c| crate::factory::store::attach_session(c, &f.factory.id, &f.factory.team_id, &session));
                set_stage(&root, run, &name, "running", None, Some(&session), None, false, false);
                worker_session = Some(session.clone());
                let text = crate::factory::run::instruction(&prompt, stage, &env_of_ctx(ctx), &f.params, &f.outputs);
                let mut result = drivers::agent_step(&root, run, &name, &session, Some(&agent), "", &text, None, ctx.deadline, Arc::clone(&ctx.aborted));
                while result.ok && !halted(ctx) {
                    let Some(pending) = crate::ask::pending_for(&root, &session) else { break };
                    let ask_id = pending["id"].as_str().unwrap_or_default().to_string();
                    let run_session = crate::db::with(&root, |c| store::run_by_id(c, run).and_then(|r| r["sessionId"].as_str().map(str::to_string))).ok().flatten();
                    if let Some(rs) = run_session.as_deref() {
                        crate::ask::mirror(&root, &pending, rs);
                        crate::factory::run::post_tool(rs, &worker, crate::ask::TOOL_ASK, &crate::ask::card_text(&pending, &worker));
                    }
                    journal(&root, run, Some(&name), "note", "info", &format!("worker '{worker}' asked: {}", crate::ask::summary(&pending)), &json!({ "ask": ask_id, "session": session }));
                    let answered = crate::ask::get(&root, &ask_id).filter(|a| a["status"] == "answered");
                    let reply_text = match answered {
                        Some(a) => crate::ask::answer_text(&a),
                        None => match ask(ctx, Some(&name), &format!("`{worker}` asks: {}", crate::ask::summary(&pending))) {
                            Some(given) => {
                                if crate::ask::get(&root, &ask_id).is_some_and(|a| a["status"] == "pending") {
                                    crate::ask::answer_freely(&root, &ask_id, &given, "operator");
                                }
                                crate::ask::get(&root, &ask_id).filter(|a| a["status"] == "answered").map(|a| crate::ask::answer_text(&a)).unwrap_or(given)
                            }
                            None => {
                                result.ok = false;
                                break;
                            }
                        },
                    };
                    set_stage(&root, run, &name, "running", None, Some(&session), None, false, false);
                    result = drivers::agent_step(&root, run, &name, &session, Some(&agent), "", &reply_text, None, ctx.deadline, Arc::clone(&ctx.aborted));
                }
                let reply = crate::factory::run::last_reply(&root, &session);
                worker_reply = Some(reply.clone());
                journal(&root, run, Some(&name), "llm", if reply.is_empty() { "warn" } else { "info" }, if reply.is_empty() { "the worker produced no reply" } else { &reply }, &json!({ "session": session, "worker": worker, "visit": visit, "turns": result.turns }));
                if !result.ok || reply.is_empty() {
                    ok = false;
                }
            }
            Err(e) => {
                journal(&root, run, Some(&name), "error", "error", &e, &json!({ "worker": worker }));
                ok = false;
            }
        }
    }
    if ok {
        if let Some(gates) = stage.raw.get("gates").and_then(Value::as_object) {
            for (gate, spec) in gates {
                if halted(ctx) {
                    ok = false;
                    break;
                }
                let when = spec.get("when").and_then(Value::as_str).unwrap_or_default();
                if !when.is_empty() {
                    let so_far = visit_text(&root, run, mark, &name);
                    let decision = super::graph::Decision::from_env(&ctx.run_env);
                    if super::graph::judge_route_with(&decision, &so_far, &name, &[("open".to_string(), when.to_string())]).is_none() {
                        journal(&root, run, Some(&name), "note", "info", &format!("gate '{gate}' not opened: {when}"), &json!({ "gate": gate }));
                        continue;
                    }
                }
                let question = format!(
                    "Gate '{gate}': {} Expect: {}",
                    spec.get("prompt").and_then(Value::as_str).unwrap_or_default(),
                    spec.get("outputs").map(|o| match o { Value::String(s) => s.clone(), other => other.to_string() }).unwrap_or_default(),
                );
                if ask(ctx, Some(&name), &question).is_none() {
                    ok = false;
                    break;
                }
            }
        }
    }
    let state = if *ctx.aborted.lock().unwrap() { "aborted" } else if ok { "success" } else { "failure" };
    set_stage(&root, run, &name, state, None, None, None, false, true);
    journal(&root, run, Some(&name), "stage_end", if ok { "info" } else { "error" }, &format!("stage '{}' {state}", stage.path), &json!({ "state": state, "visit": visit }));
    let output = worker_reply.clone().filter(|r| !r.trim().is_empty()).unwrap_or_else(|| visit_text(&root, run, mark, &name));
    let title = stage.raw.get("displayName").and_then(Value::as_str).unwrap_or(&name).to_string();
    let mark_glyph = match state { "success" => "✓", "aborted" => "■", _ => "✗" };
    let mut note = match &worker_session {
        Some(sid) => format!("Launched worker `{worker}` for {} **{title}** — [open its session](/runs/{sid})", crate::factory::run::stage_mark(&stage.path)),
        None => format!("{} **{title}**", crate::factory::run::stage_mark(&stage.path)),
    };
    note.push_str(&format!("\n\n{mark_glyph} {state} in {} · visit {visit}{}", secs(began.elapsed()), if attempt > 0 { format!(" · attempt {}", attempt + 1) } else { String::new() }));
    let excerpt = clip(&output, 400);
    if !excerpt.is_empty() {
        note.push_str(&format!("\n\n```\n{excerpt}\n```"));
    }
    crate::factory::run::narrate(&root, run, &f.coordinator, &note);
    if !ok {
        return None;
    }
    f.outputs.push((name, output.clone()));
    Some(output)
}

fn env_of_ctx(ctx: &RunContext) -> BTreeMap<String, String> {
    ctx.run_env.clone()
}

pub(crate) fn finalize_run(root: &Path, run_id: i64, state: &str, error: Option<&str>) {
    // Safety net: destroy any sandbox still recorded for this run's stages
    // (covers failed/aborted stages and runs finalized after an interruption).
    let sandboxes: Vec<String> = crate::db::with(root, |c| {
        let mut out: Vec<String> = Vec::new();
        for stage in store::stage_rows(c, run_id) {
            if let Some(id) = stage.get("sandboxId").and_then(Value::as_str) {
                if !id.is_empty() && !out.iter().any(|x| x == id) {
                    out.push(id.to_string());
                }
            }
        }
        out
    })
    .unwrap_or_default();
    for id in sandboxes {
        drivers::sandbox_destroy(root, &id);
    }
    crate::db::with(root, |c| {
        for stage in store::stage_rows(c, run_id) {
            let sstate = stage.get("state").and_then(Value::as_str).unwrap_or_default();
            let name = stage.get("name").and_then(Value::as_str).unwrap_or_default();
            match sstate {
                "pending" => {
                    let _ = store::update_stage(c, run_id, name, "skipped", None, None, None, false, true);
                }
                "provisioning" | "running" | "blocked" => {
                    let _ = store::update_stage(c, run_id, name, "aborted", None, None, None, false, true);
                }
                _ => {}
            }
        }
        Ok::<(), String>(())
    })
    .ok();
    set_run(root, run_id, state, error, false, true);
}

fn walk_fork(ctx: &mut RunContext, fork: &Value) {
    let group = fork.get("name").and_then(Value::as_str).unwrap_or_default().to_string();
    let branches = fork.get("parallel").and_then(Value::as_array).cloned().unwrap_or_default();
    let root = ctx.root.clone();
    let run = ctx.run.clone();
    let run_env = ctx.run_env.clone();
    let aborted = Arc::clone(&ctx.aborted);
    let handles: Vec<_> = branches
        .into_iter()
        .map(|branch_stage| {
            let root = root.clone();
            let run = run.clone();
            let run_env = run_env.clone();
            let aborted = Arc::clone(&aborted);
            let group = group.clone();
            std::thread::spawn(move || {
                let mut branch_ctx = RunContext {
                    root,
                    run,
                    run_env,
                    aborted,
                    deadline: None,
                    sandbox: None,
                    worktree: None,
                    session_ids: HashMap::new(),
                    failed: false,
                };
                walk_stage(&mut branch_ctx, &branch_stage, Some(&group));
                (branch_ctx.failed, branch_ctx.sandbox, branch_ctx.session_ids)
            })
        })
        .collect();
    for handle in handles {
        if let Ok((failed, sandbox, sessions)) = handle.join() {
            if failed {
                ctx.failed = true;
            }
            if ctx.sandbox.is_none() {
                ctx.sandbox = sandbox;
            }
            for (k, v) in sessions {
                ctx.session_ids.insert(k, v);
            }
        }
    }
    let _ = group;
}

fn walk_stage(ctx: &mut RunContext, stage: &Value, group: Option<&str>) {
    let root = ctx.root.clone();
    let name = stage.get("name").and_then(Value::as_str).unwrap_or_default().to_string();
    journal(root.as_path(), run_id(ctx), Some(&name), "stage_start", "info", &format!("stage '{name}' started"), &json!({ "group": group }));
    set_stage(&root, run_id(ctx), &name, "running", None, None, None, true, false);

    let isolation = stage.get("isolation").and_then(Value::as_str).unwrap_or("sandbox");
    let budget = stage.get("budget").cloned().unwrap_or(Value::Null);
    let max_turns = budget.get("maxTurns").and_then(Value::as_i64);
    let wall = budget
        .get("wallClockMs")
        .and_then(Value::as_i64)
        .map(|ms| std::time::Instant::now() + std::time::Duration::from_millis(ms as u64));
    ctx.deadline = wall;

    let steps = stage.get("steps").and_then(Value::as_array).cloned().unwrap_or_default();
    for (i, step) in steps.iter().enumerate() {
        if ctx.failed || *ctx.aborted.lock().unwrap() {
            break;
        }
        if let Some(deadline) = ctx.deadline {
            if std::time::Instant::now() > deadline {
                ctx.failed = true;
                journal(root.as_path(), run_id(ctx), Some(&name), "error", "error", "stage budget exceeded", &json!({ "budget": budget }));
                break;
            }
        }
        let kind = step.as_object().and_then(|m| m.keys().next()).cloned().unwrap_or_default();
        journal(root.as_path(), run_id(ctx), Some(&name), "step_start", "info", &format!("{kind} step {}", i + 1), &json!({ "index": i, "kind": kind }));
        let ok = run_step(ctx, stage, &name, step, isolation, max_turns, i);
        journal(
            root.as_path(),
            run_id(ctx),
            Some(&name),
            "step_end",
            if ok { "info" } else { "error" },
            &format!("{kind} step {} {}", i + 1, if ok { "succeeded" } else { "failed" }),
            &json!({ "index": i, "kind": kind, "ok": ok }),
        );
        if !ok {
            ctx.failed = true;
        }
    }

    let aborted = *ctx.aborted.lock().unwrap();
    let state = if aborted {
        "aborted"
    } else if ctx.failed {
        "failure"
    } else {
        "success"
    };
    set_stage(&root, run_id(ctx), &name, state, None, None, None, false, true);
    let reason = if aborted { "stopped by operator" } else { "" };
    let message = if reason.is_empty() {
        format!("stage '{name}' {state}")
    } else {
        format!("stage '{name}' {state} — {reason}")
    };
    journal(
        root.as_path(),
        run_id(ctx),
        Some(&name),
        "stage_end",
        if aborted || ctx.failed { "warn" } else { "info" },
        &message,
        &json!({ "state": state, "reason": reason }),
    );
    // A stage's sandbox is scoped to that stage: destroy it as soon as the
    // stage finishes so the next stage provisions a fresh one (and nothing is
    // left behind when the run ends/stops).
    if let Some(sandbox) = ctx.sandbox.take() {
        drivers::sandbox_destroy(&root, &sandbox);
    }
}

fn run_id(ctx: &RunContext) -> i64 {
    run_id_of(&ctx.run)
}

fn run_id_of(run: &Value) -> i64 {
    run.get("id").and_then(Value::as_i64).unwrap_or(0)
}

fn ensure_sandbox(ctx: &mut RunContext, _stage: &Value, name: &str) -> bool {
    if ctx.sandbox.is_some() {
        return true;
    }
    set_stage(&ctx.root, run_id(ctx), name, "provisioning", None, None, None, false, false);
    let wt = ctx
        .worktree
        .clone()
        .or_else(|| ctx.run_env.get("REPO_PATH").cloned())
        .unwrap_or_default();
    let git_dir = crate::vcs::git::git_common_dir(Path::new(&wt)).unwrap_or_default();
    let ns = run_id(ctx).to_string();
    match drivers::sandbox_provision(&ctx.root, &wt, &git_dir, Some(&ns)) {
        Ok(sandbox) => {
            ctx.sandbox = Some(sandbox.container_id.clone());
            set_stage(
                &ctx.root,
                run_id(ctx),
                name,
                "running",
                Some(&sandbox.container_id),
                None,
                None,
                false,
                false,
            );
            true
        }
        Err(e) => {
            journal(ctx.root.as_path(), run_id(ctx), Some(name), "error", "error", &e, &json!({}));
            false
        }
    }
}

fn run_step(
    ctx: &mut RunContext,
    stage: &Value,
    name: &str,
    step: &Value,
    isolation: &str,
    max_turns: Option<i64>,
    index: usize,
) -> bool {
    let root = ctx.root.clone();
    let run = ctx.run.clone();
    let env = step_env(&ctx.run_env, stage);
    let obj = match step.as_object() {
        Some(o) => o,
        None => return false,
    };
    let (kind, value) = match obj.iter().next() {
        Some(kv) => kv,
        None => return false,
    };

    match kind.as_str() {
        "shell" => {
            let cmd = value.as_str().unwrap_or_default().to_string();
            let cwd = ctx
                .worktree
                .clone()
                .unwrap_or_else(|| crate::api::project_root().to_string_lossy().to_string());
            let outcome = if isolation == "host" {
                drivers::shell_host(Path::new(&cwd), &cmd, &env, drivers::STEP_TIMEOUT_SECS)
            } else {
                if !ensure_sandbox(ctx, stage, name) {
                    return false;
                }
                let sandbox = ctx.sandbox.clone().unwrap_or_default();
                drivers::sandbox_exec(&root, &sandbox, &cmd, &env)
            };
            match outcome {
                Ok(out) => {
                    journal(
                        root.as_path(),
                        run_id_of(&run),
                        Some(name),
                        "note",
                        if out.ok { "info" } else { "error" },
                        &format!("$ {}\n{}", clip_cmd(&cmd), out.output),
                        &json!({ "code": out.code, "cmdLines": clip_cmd(&cmd).split('\n').count() }),
                    );
                    out.ok
                }
                Err(e) => {
                    journal(root.as_path(), run_id_of(&run), Some(name), "error", "error", &e, &json!({}));
                    false
                }
            }
        }
        "agent" => {
            let instruction = value.as_str().unwrap_or_default().to_string();
            let agentfile = stage.get("agentfile").cloned().unwrap_or(Value::Null);
            let session_key = format!("{name}#{index}");
            let session_id = match ctx.session_ids.get(&session_key) {
                Some(id) => id.clone(),
                None => {
                    let label = super::mod_label(&run);
                    let project = super::project_for(&root, &run);
                    let workspace = ctx.worktree.clone().unwrap_or_default();
                    match drivers::agent_session_for(
                        &root,
                        run_id_of(&run),
                        name,
                        &agentfile,
                        &project,
                        &workspace,
                        &format!("{label} · {name}"),
                    ) {
                        Ok(id) => {
                            set_stage(&root, run_id_of(&run), name, "running", None, Some(&id), None, false, false);
                            ctx.session_ids.insert(session_key.clone(), id.clone());
                            id
                        }
                        Err(e) => {
                            journal(root.as_path(), run_id_of(&run), Some(name), "error", "error", &e, &json!({}));
                            return false;
                        }
                    }
                }
            };
            let model = agentfile
                .get("model")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_string();
            let agent_name = agentfile.get("name").and_then(Value::as_str).map(str::to_string);
            let result = drivers::agent_step(
                &root,
                run_id_of(&run),
                name,
                &session_id,
                agent_name.as_deref(),
                &model,
                &instruction,
                max_turns,
                ctx.deadline,
                Arc::clone(&ctx.aborted),
            );
            if !result.ok && !*ctx.aborted.lock().unwrap() {
                journal(
                    root.as_path(),
                    run_id_of(&run),
                    Some(name),
                    "error",
                    "error",
                    "agent step stopped before completing",
                    &json!({ "turns": result.turns }),
                );
            }
            result.ok
        }
        "input" => {
            let question = value
                .get("question")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_string();
            journal(
                root.as_path(),
                run_id_of(&run),
                Some(name),
                "qa",
                "info",
                &question,
                &json!({ "question": question }),
            );
            set_stage(&root, run_id_of(&run), name, "blocked", None, None, None, false, false);
            set_run(&root, run_id_of(&run), "blocked", None, false, false);
            let park = park_for(run_id_of(&run));
            let mut state = park.0.lock().unwrap();
            loop {
                if state.stopped {
                    return false;
                }
                if let Some(answer) = state.answered.take() {
                    journal(
                        root.as_path(),
                        run_id_of(&run),
                        Some(name),
                        "qa",
                        "info",
                        &answer,
                        &json!({ "question": question, "answer": answer, "responder": "operator" }),
                    );
                    drop(state);
                    set_stage(&root, run_id_of(&run), name, "running", None, None, None, false, false);
                    set_run(&root, run_id_of(&run), "running", None, false, false);
                    return true;
                }
                let (next, _timeout) = park
                    .1
                    .wait_timeout(state, std::time::Duration::from_secs(2))
                    .unwrap();
                state = next;
                if *ctx.aborted.lock().unwrap() {
                    state.stopped = true;
                }
            }
        }
        "pr" => {
            let repo = render_tokens(value.get("repo").and_then(Value::as_str).unwrap_or_default(), &run);
            let branch = render_tokens(value.get("branch").and_then(Value::as_str).unwrap_or_default(), &run);
            let title = render_tokens(value.get("title").and_then(Value::as_str).unwrap_or_default(), &run);
            let path = value
                .get("path")
                .and_then(Value::as_str)
                .map(|p| render_tokens(p, &run));
            let number = run.get("number").and_then(Value::as_i64).unwrap_or(0);
            let job_name = run.get("jobName").and_then(Value::as_str).unwrap_or_default();
            let mut description = String::from("Job-run artifact");
            if let Some(p) = &path {
                description = format!("Job-run artifact: {p}");
            }
            description.push_str(&format!("\n\npsicom-run: {job_name}#{number}"));
            let input = json!({
                "repo": repo,
                "sourceBranch": branch,
                "title": title,
                "description": description,
                "author": format!("job {job_name}#{number}"),
            });
            let created = crate::db::with(&root, |c| crate::vcs::engine::create_pr(c, &repo, &input))
                .map_err(crate::err::ApiError::from)
                .and_then(|r| r);
            match created {
                Ok(created) => {
                    let pr = created.get("pr").cloned().unwrap_or(Value::Null);
                    let artifact = json!({
                        "repo": repo,
                        "number": pr.get("number").cloned().unwrap_or(Value::Null),
                        "title": title,
                        "state": "open",
                    });
                    crate::db::with(&root, |c| {
                        let mut artifacts: Vec<Value> = crate::db::with(&root, |c2| {
                            store::stage_rows(c2, run_id_of(&run))
                                .into_iter()
                                .find(|s| s.get("name").and_then(Value::as_str) == Some(name))
                                .and_then(|s| s.get("artifacts").and_then(Value::as_array).cloned())
                                .unwrap_or_default()
                        })
                        .unwrap_or_default();
                        artifacts.push(artifact.clone());
                        store::set_stage_artifacts(c, run_id_of(&run), name, &json!(artifacts));
                        Ok::<(), String>(())
                    })
                    .ok();
                    journal(
                        root.as_path(),
                        run_id_of(&run),
                        Some(name),
                        "artifact",
                        "info",
                        &format!("PR opened: {}#{}", repo, pr.get("number").and_then(Value::as_i64).unwrap_or(0)),
                        &artifact,
                    );
                    super::triggers::on_pr_opened(&root, &repo, &created);
                    true
                }
                Err(e) => {
                    journal(root.as_path(), run_id_of(&run), Some(name), "error", "error", &e.message, &json!({}));
                    false
                }
            }
        }
        "parallel" => false,
        _ => false,
    }
}

fn clip_cmd(cmd: &str) -> String {
    if cmd.len() > 200 {
        format!("{}…", &cmd[..200])
    } else {
        cmd.to_string()
    }
}

fn walk_posts(ctx: &mut RunContext, definition: &Value) -> bool {
    let post = definition.get("post").cloned().unwrap_or(Value::Null);
    let outcome = !ctx.failed;
    let key = if outcome { "success" } else { "failure" };
    let mut ok = true;
    for list_key in ["always", key] {
        let steps = post
            .get(list_key)
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        for step in steps {
            let fake_stage = json!({ "env": {}, "steps": [] });
            if !run_step(ctx, &fake_stage, &format!("post:{list_key}"), &step, "host", None, 0) {
                ok = false;
            }
        }
    }
    ok && outcome
}

pub fn answer(root: &Path, run_id: i64, answer: &str) -> Result<Value, ApiError> {
    let run = crate::db::with(root, |c| store::run_by_id(c, run_id))
        .map_err(ApiError::internal)?
        .ok_or_else(|| ApiError::not_found("run_not_found", format!("run {run_id} not found")))?;
    let state = run.get("state").and_then(Value::as_str).unwrap_or_default();
    if state != "blocked" {
        return Err(ApiError::conflict(
            "invalid_state",
            format!("run {run_id} is '{state}'; only blocked runs take answers"),
        ));
    }
    let park = park_for(run_id);
    let mut guard = park.0.lock().unwrap();
    guard.answered = Some(answer.to_string());
    drop(guard);
    park.1.notify_all();
    Ok(json!({ "run": run }))
}

pub fn stop(root: &Path, run_id: i64, force: bool) -> Result<Value, ApiError> {
    let run = crate::db::with(root, |c| store::run_by_id(c, run_id))
        .map_err(ApiError::internal)?
        .ok_or_else(|| ApiError::not_found("run_not_found", format!("run {run_id} not found")))?;
    let state = run.get("state").and_then(Value::as_str).unwrap_or_default();
    if store::active_run_states().contains(&state) {
        *abort_flag(run_id).lock().unwrap() = true;
        let park = park_for(run_id);
        park.0.lock().unwrap().stopped = true;
        park.1.notify_all();
        let mut sessions: Vec<String> = Vec::new();
        if let Some(session) = run["sessionId"].as_str().filter(|s| !s.is_empty()) {
            sessions.push(session.to_string());
        }
        for stage in crate::db::with(root, |c| store::stage_rows(c, run_id)).unwrap_or_default() {
            if let Some(session) = stage.get("sessionId").and_then(Value::as_str).filter(|s| !s.is_empty()) {
                if !sessions.iter().any(|s| s == session) {
                    sessions.push(session.to_string());
                }
            }
        }
        let task_sessions: Vec<String> = crate::db::with(root, |c| {
            c.prepare("SELECT session_id FROM run_tasks WHERE run_id = ?1 AND session_id IS NOT NULL")
                .and_then(|mut st| {
                    st.query_map([run_id], |r| r.get::<_, String>(0))
                        .map(|it| it.flatten().collect())
                })
                .unwrap_or_default()
        })
        .unwrap_or_default();
        for session in task_sessions {
            if !session.is_empty() && !sessions.iter().any(|s| s == &session) {
                sessions.push(session);
            }
        }
        for session in sessions {
            drivers::abort_session(root, &session);
        }
        set_run(root, run_id, "stopping", None, false, false);
        if force {
            finalize_run(root, run_id, "aborted", Some("stopped"));
        }
    }
    let fresh = crate::db::with(root, |c| store::run_by_id(c, run_id))
        .ok()
        .flatten()
        .unwrap_or(Value::Null);
    Ok(json!({ "run": fresh }))
}
