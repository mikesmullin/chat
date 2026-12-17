use std::collections::{BTreeMap, BTreeSet};

use serde_json::Value;

use super::grammar::{self, present, str_list, Problem};

const CATALOG: &[(&str, &[&str])] = &[
    (
        "linear",
        &[
            "issue_labeled",
            "comment_created",
            "agent_session_created",
            "issue_created",
            "issue_assigned",
            "issue_state_changed",
        ],
    ),
    (
        "slack",
        &[
            "app_mention",
            "message_dm",
            "message_im",
            "message_mpim",
            "message_posted",
            "reaction_added",
            "member_joined_channel",
        ],
    ),
    (
        "github",
        &[
            "issue_created",
            "issue_labeled",
            "issue_assigned",
            "pull_request_assigned",
            "issue_commented",
            "pull_request_commented",
            "issue_mentioned",
            "pull_request_mentioned",
            "pull_request_opened",
            "pull_request_ready",
            "pull_request_reopened",
            "pull_request_closed",
            "pull_request_dequeued",
            "pull_request_enqueued",
            "pull_request_labeled",
            "pull_request_merged",
            "pull_request_synchronized",
            "pull_request_review_requested",
            "pull_request_review_submitted",
            "push",
            "check_suite_completed",
            "workflow_run_completed",
            "commit_status",
            "check_run_rerequested",
            "check_suite_rerequested",
        ],
    ),
    ("gitlab", &["bot_mentioned", "merge_request", "push"]),
    (
        "azure_devops",
        &[
            "pull_request_created",
            "pull_request_updated",
            "pull_request_commented",
            "pull_request_closed",
            "pull_request_merged",
            "pull_request_mentioned",
            "work_item_created",
            "work_item_assigned",
            "work_item_labeled",
            "work_item_mentioned",
        ],
    ),
    (
        "jira",
        &["issue_created", "issue_labeled", "status_changed", "agent_session_created", "app_mentioned"],
    ),
    ("teams", &["app_mention", "message_posted"]),
    ("factory", &["work_item_stage_changed"]),
    ("schedule", &["cron_fired"]),
    ("webhook", &["received", "delivery_received"]),
];

pub fn event_catalog() -> &'static [(&'static str, &'static [&'static str])] {
    CATALOG
}

struct Doc {
    path: String,
    name: String,
    doc: Value,
}

fn load(path: &str, text: &str, markdown: bool) -> Value {
    let mut sink = Vec::new();
    if markdown {
        grammar::parse_markdown(path, text, &mut sink).map(|(d, _)| d).unwrap_or(Value::Null)
    } else {
        crate::jobs::yaml::parse(text).unwrap_or(Value::Null)
    }
}

fn staffing_names(v: &Value, out: &mut Vec<String>) {
    match v {
        Value::String(s) => out.push(s.clone()),
        Value::Array(items) => items.iter().for_each(|i| staffing_names(i, out)),
        Value::Object(m) => m.values().for_each(|i| staffing_names(i, out)),
        _ => {}
    }
}

fn walk_stages(
    stages: Option<&Value>,
    path: &str,
    workers: &BTreeSet<String>,
    paths: &BTreeSet<&str>,
    out: &mut Vec<Problem>,
) {
    let Some(map) = stages.and_then(Value::as_object) else { return };
    for (name, stage) in map {
        let Some(s) = stage.as_object() else { continue };
        if let Some(w) = s.get("worker").and_then(Value::as_str) {
            if !workers.contains(w) {
                out.push(Problem::new(path, format!("stage '{name}' is worked by '{w}', which is not a worker of this factory")));
            }
        }
        if let Some(staffing) = s.get("staffing") {
            let mut names = Vec::new();
            staffing_names(staffing, &mut names);
            for w in names.into_iter().filter(|w| !workers.contains(w)) {
                out.push(Problem::new(path, format!("stage '{name}' staffs '{w}', which is not a worker of this factory")));
            }
        }
        if let Some(file) = super::plan::prompt_file_of(s.get("prompt")) {
            if !paths.contains(file.as_str()) {
                out.push(Problem::new(path, format!("stage '{name}': prompt file '{file}' does not exist in the factory")));
            }
        }
        walk_stages(s.get("stages"), path, workers, paths, out);
    }
}

fn is_foreman(doc: &Value) -> bool {
    doc.get("workerRole").and_then(Value::as_str).is_some_and(|r| r.eq_ignore_ascii_case("foreman"))
}

pub fn check(files: &[(String, String)]) -> Vec<Problem> {
    check_with_workers(files, &[])
}

pub fn check_with_workers(files: &[(String, String)], extra_workers: &[(String, Value)]) -> Vec<Problem> {
    let mut out = Vec::new();
    for (path, text) in files {
        out.extend(grammar::validate_file(path, text));
    }
    let paths: BTreeSet<&str> = files.iter().map(|(p, _)| p.as_str()).collect();
    let mut factory: Option<(String, Value)> = None;
    let mut workers: BTreeMap<String, Doc> = BTreeMap::new();
    let mut runners = BTreeSet::new();
    let mut webhooks = BTreeSet::new();
    let mut automations = Vec::new();
    let mut scorers = Vec::new();
    let mut suites: BTreeMap<String, Doc> = BTreeMap::new();
    let mut tasks: Vec<(String, String, String)> = Vec::new();
    for (path, text) in files {
        let (kind, name) = grammar::classify(path);
        match kind {
            "factory" => factory = Some((path.clone(), load(path, text, false))),
            "agent" | "worker" => {
                let doc = load(path, text, true);
                if let Some(prev) = workers.get(&name) {
                    out.push(Problem::new(path, format!("worker '{name}' is already defined by {}", prev.path)));
                    continue;
                }
                workers.insert(name.clone(), Doc { path: path.clone(), name, doc });
            }
            "runner" => {
                runners.insert(name);
            }
            "webhook" => {
                webhooks.insert(name);
            }
            "automation" => automations.push(Doc { path: path.clone(), name, doc: load(path, text, true) }),
            "scorer" => scorers.push(Doc { path: path.clone(), name, doc: load(path, text, true) }),
            "benchmark_suite" => {
                suites.insert(name.clone(), Doc { path: path.clone(), name, doc: load(path, text, false) });
            }
            "benchmark_task" => {
                if let Some((suite, task)) = name.split_once('/') {
                    tasks.push((suite.to_string(), task.to_string(), path.clone()));
                }
            }
            _ => {}
        }
    }
    for (name, doc) in extra_workers {
        if workers.contains_key(name) {
            continue;
        }
        workers.insert(
            name.clone(),
            Doc { path: format!("workers/{name}.yaml"), name: name.clone(), doc: doc.clone() },
        );
    }
    let (factory_path, factory_doc) = factory.unwrap_or_else(|| ("factory.yaml".to_string(), Value::Null));
    if !paths.contains("factory.yaml") {
        out.push(Problem::new("factory.yaml", "a factory tree must contain factory.yaml"));
    }
    let worker_names: BTreeSet<String> = workers.keys().cloned().collect();
    let blueprint = factory_doc.get("blueprint").filter(|b| !b.is_null());
    let stage_names: BTreeSet<String> = grammar::blueprint_stage_names(&factory_doc).into_iter().collect();
    let declared_params: BTreeSet<String> = factory_doc
        .get("params")
        .or_else(|| factory_doc.get("x-chat").and_then(|x| x.get("params")))
        .and_then(Value::as_object)
        .map(|m| m.keys().cloned().collect())
        .unwrap_or_default();
    let runner_ok = |r: &str| runners.contains(r);

    for key in ["workerDefaults", "agentDefaults"] {
        if let Some(r) = factory_doc.get(key).and_then(|d| d.get("runner")).and_then(Value::as_str) {
            if !runner_ok(r) {
                out.push(Problem::new(&factory_path, format!("{key}.runner '{r}' has no runners/{r}.yaml")));
            }
        }
    }

    let foremen: Vec<&Doc> = workers.values().filter(|w| is_foreman(&w.doc)).collect();
    if !workers.is_empty() {
        match foremen.len() {
            0 => out.push(Problem::new(&factory_path, "exactly one worker must declare 'workerRole: foreman'; none does")),
            1 => {}
            _ => {
                for w in &foremen[1..] {
                    out.push(Problem::new(
                        &w.path,
                        format!("worker '{}' is a second foreman ('{}' already is); exactly one worker may declare 'workerRole: foreman'", w.name, foremen[0].name),
                    ));
                }
            }
        }
    }
    for w in workers.values() {
        let Some(map) = w.doc.as_object() else { continue };
        if let Some(r) = map.get("runner").and_then(Value::as_str) {
            if !runner_ok(r) {
                out.push(Problem::new(&w.path, format!("runner '{r}' has no runners/{r}.yaml")));
            }
        }
        if present(map, "spawnableBy") {
            if blueprint.is_some() {
                out.push(Problem::new(&w.path, "spawnableBy must not be declared when factory.yaml has a blueprint; the blueprint decides who spawns whom"));
            }
            for name in str_list(map.get("spawnableBy")) {
                if !worker_names.contains(&name) {
                    out.push(Problem::new(&w.path, format!("spawnableBy names '{name}', which is not a worker of this factory")));
                }
            }
        }
    }

    if let Some(bp) = blueprint {
        if let Some(w) = bp.get("worker").and_then(Value::as_str) {
            if !worker_names.contains(w) {
                out.push(Problem::new(&factory_path, format!("blueprint.worker '{w}' is not a worker of this factory")));
            } else if foremen.len() == 1 && foremen[0].name != w {
                out.push(Problem::new(&factory_path, format!("blueprint.worker '{w}' must be the foreman worker '{}'", foremen[0].name)));
            }
        }
        if let Some(staffing) = bp.get("staffing") {
            let mut names = Vec::new();
            staffing_names(staffing, &mut names);
            for w in names.into_iter().filter(|w| !worker_names.contains(w)) {
                out.push(Problem::new(&factory_path, format!("blueprint staffing names '{w}', which is not a worker of this factory")));
            }
        }
        walk_stages(bp.get("stages"), &factory_path, &worker_names, &paths, &mut out);
    }

    for a in &automations {
        let Some(map) = a.doc.as_object() else { continue };
        for key in ["worker", "agent"] {
            if let Some(w) = map.get(key).and_then(Value::as_str) {
                if !worker_names.contains(w) {
                    out.push(Problem::new(&a.path, format!("{key} '{w}' is not a worker of this factory")));
                }
            }
        }
        if let Some(stage) = map.get("stage").and_then(Value::as_str) {
            if blueprint.is_none() {
                out.push(Problem::new(&a.path, format!("stage '{stage}' is targeted but factory.yaml declares no blueprint")));
            } else if !stage_names.contains(stage) {
                out.push(Problem::new(&a.path, format!("stage '{stage}' is not a stage of the blueprint")));
            }
        }
        if let Some(r) = map.get("runner").and_then(Value::as_str) {
            if !runner_ok(r) {
                out.push(Problem::new(&a.path, format!("runner '{r}' has no runners/{r}.yaml")));
            }
        }
        for t in map.get("triggers").and_then(Value::as_array).into_iter().flatten() {
            if t.get("provider").and_then(Value::as_str) != Some("webhook") {
                continue;
            }
            for id in str_list(t.get("filter").and_then(|f| f.get("webhook_ids"))) {
                if !webhooks.contains(&id) {
                    out.push(Problem::new(&a.path, format!("webhook_ids names '{id}', which has no webhooks/{id}.yaml")));
                }
            }
        }
        if let Some(params) = map
            .get("params")
            .or_else(|| map.get("x-chat").and_then(|x| x.get("params")))
            .and_then(Value::as_object)
        {
            for name in params.keys().filter(|n| !declared_params.contains(*n)) {
                out.push(Problem::new(&a.path, format!("params.{name} is not declared in factory.yaml params")));
            }
        }
    }

    let mut scorer_names: BTreeMap<String, String> = BTreeMap::new();
    for s in &scorers {
        let Some(map) = s.doc.as_object() else { continue };
        let display = map.get("name").and_then(Value::as_str).unwrap_or(&s.name).to_string();
        if let Some(prev) = scorer_names.insert(display.clone(), s.path.clone()) {
            out.push(Problem::new(&s.path, format!("scorer name '{display}' is already used by {prev}")));
        }
        for key in ["workers", "agents"] {
            for w in str_list(map.get(key)) {
                if !worker_names.contains(&w) {
                    out.push(Problem::new(&s.path, format!("{key} names '{w}', which is not a worker of this factory")));
                }
            }
        }
        if present(map, "stages") {
            if blueprint.is_none() {
                out.push(Problem::new(&s.path, "a stage-targeted scorer requires a blueprint in factory.yaml"));
            }
            for st in str_list(map.get("stages")) {
                if blueprint.is_some() && !stage_names.contains(&st) {
                    out.push(Problem::new(&s.path, format!("stage '{st}' is not a stage of the blueprint")));
                }
            }
        }
    }

    let mut suite_names: BTreeMap<String, String> = BTreeMap::new();
    for (slug, s) in &suites {
        let Some(map) = s.doc.as_object() else { continue };
        if let Some(name) = map.get("name").and_then(Value::as_str) {
            if let Some(prev) = suite_names.insert(name.to_string(), s.path.clone()) {
                out.push(Problem::new(&s.path, format!("suite name '{name}' is already used by {prev}")));
            }
        }
        for key in ["worker", "agent"] {
            if let Some(w) = map.get(key).and_then(Value::as_str) {
                if !worker_names.contains(w) {
                    out.push(Problem::new(&s.path, format!("{key} '{w}' is not a worker of this factory")));
                }
            }
        }
        if let Some(stage) = map.get("stage").and_then(Value::as_str) {
            if blueprint.is_none() {
                out.push(Problem::new(&s.path, format!("stage '{stage}' is targeted but factory.yaml declares no blueprint")));
            } else if !stage_names.contains(stage) {
                out.push(Problem::new(&s.path, format!("stage '{stage}' is not a stage of the blueprint")));
            }
        }
        for c in map.get("configurations").and_then(Value::as_array).into_iter().flatten() {
            for o in c.get("workers").and_then(Value::as_array).into_iter().flatten() {
                if let Some(w) = o.get("worker").and_then(Value::as_str) {
                    if !worker_names.contains(w) {
                        out.push(Problem::new(&s.path, format!("configuration overrides '{w}', which is not a worker of this factory")));
                    }
                }
            }
        }
        if let Some(listed) = map.get("tasks").and_then(Value::as_array) {
            let mut counts: BTreeMap<String, usize> = BTreeMap::new();
            for t in listed.iter().filter_map(Value::as_str) {
                *counts.entry(t.to_string()).or_default() += 1;
            }
            let on_disk: BTreeSet<&str> = tasks.iter().filter(|(su, _, _)| su == slug).map(|(_, t, _)| t.as_str()).collect();
            for (t, n) in &counts {
                if *n > 1 {
                    out.push(Problem::new(&s.path, format!("task '{t}' is listed {n} times")));
                }
                if !on_disk.contains(t.as_str()) {
                    out.push(Problem::new(&s.path, format!("task '{t}' has no benchmarks/{slug}/tasks/{t}.yaml")));
                }
            }
            for (_, t, path) in tasks.iter().filter(|(su, _, _)| su == slug) {
                if !counts.contains_key(t) {
                    out.push(Problem::new(path, format!("task file is not listed in benchmarks/{slug}/suite.yaml tasks")));
                }
            }
        }
    }
    for (suite, _, path) in &tasks {
        if !suites.contains_key(suite) {
            out.push(Problem::new(path, format!("task belongs to no suite: benchmarks/{suite}/suite.yaml is missing")));
        }
    }
    out
}
