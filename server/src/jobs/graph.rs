use serde_json::Value;

pub struct Edge {
    pub from: String,
    pub to: String,
    pub when: String,
}

#[derive(Clone)]
pub struct Node {
    pub id: String,
    pub stage: Value,
    pub group: Option<String>,
}

pub struct Graph {
    pub nodes: Vec<Node>,
    pub edges: Vec<Edge>,
    pub start: String,
}

impl Graph {
    pub fn node(&self, id: &str) -> Option<&Node> {
        self.nodes.iter().find(|n| n.id == id)
    }
    pub fn outgoing(&self, id: &str) -> Vec<&Edge> {
        self.edges.iter().filter(|e| e.from == id).collect()
    }
}

fn stage_name(stage: &Value) -> String {
    stage.get("name").and_then(Value::as_str).unwrap_or_default().to_string()
}

fn inject_gates(stage: &mut Value) {
    let Some(gates) = stage.get("gates").and_then(Value::as_object).cloned() else {
        return;
    };
    if gates.is_empty() {
        return;
    }
    let steps = stage
        .get("steps")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let mut out = Vec::new();
    for (name, gate) in gates {
        let prompt = gate.get("prompt").and_then(Value::as_str).unwrap_or_default();
        let outputs = gate.get("outputs").and_then(Value::as_str).unwrap_or_default();
        let mut question = format!("Gate '{name}': {prompt}");
        if !outputs.is_empty() {
            question.push_str(&format!(" Expect: {outputs}"));
        }
        out.push(serde_json::json!({ "input": { "question": question } }));
    }
    let mut all = steps;
    all.extend(out);
    if let Some(obj) = stage.as_object_mut() {
        obj.insert("steps".into(), Value::Array(all));
        obj.remove("gates");
    }
}

fn edge_from(value: &Value, from: &str) -> Vec<Edge> {
    let mut out = Vec::new();
    match value {
        Value::String(target) => out.push(Edge {
            from: from.to_string(),
            to: target.clone(),
            when: String::new(),
        }),
        Value::Array(list) => {
            for entry in list {
                if let Some(target) = entry.get("stage").and_then(Value::as_str) {
                    out.push(Edge {
                        from: from.to_string(),
                        to: target.to_string(),
                        when: entry.get("when").and_then(Value::as_str).unwrap_or_default().to_string(),
                    });
                }
            }
        }
        _ => {}
    }
    out
}

/// Normalise a job/blueprint definition into nodes + edges.
///
/// Legacy jobfiles (`stages: [...]`, optionally with `parallel`) become a
/// linear chain; blueprint scopes (`stages: {name: {to: ...}}`) become edges
/// from each stage's `to`. Nested scopes are flattened to their leaf stages
/// for execution in this phase; the graph UI still renders them.
pub fn normalise(definition: &Value) -> Graph {
    let mut nodes: Vec<Node> = Vec::new();
    let mut edges: Vec<Edge> = Vec::new();
    let mut start = String::new();

    if let Some(stages) = definition.get("stages").and_then(Value::as_array) {
        let mut prev: Option<String> = None;
        for stage in stages {
            let mut stage = stage.clone();
            inject_gates(&mut stage);
            let name = stage_name(&stage);
            if name.is_empty() {
                continue;
            }
            nodes.push(Node {
                id: name.clone(),
                stage,
                group: None,
            });
            if let Some(p) = &prev {
                edges.push(Edge {
                    from: p.clone(),
                    to: name.clone(),
                    when: String::new(),
                });
            } else {
                start = name.clone();
            }
            prev = Some(name);
        }
        return Graph {
            nodes,
            edges,
            start,
        };
    }

    if let Some(stages) = definition.get("stages").and_then(Value::as_object) {
        let mut queue: Vec<(String, Value)> =
            stages.iter().map(|(k, v)| (k.clone(), v.clone())).collect();
        while let Some((name, stage)) = queue.pop() {
            let mut stage = stage;
            inject_gates(&mut stage);
            stage["name"] = Value::String(name.clone());
            nodes.push(Node {
                id: name.clone(),
                stage: stage.clone(),
                group: None,
            });
            if let Some(to) = stage.get("to") {
                edges.extend(edge_from(to, &name));
            }
            if let Some(nested) = stage.get("stages").and_then(Value::as_object) {
                for (k, v) in nested {
                    queue.push((k.clone(), v.clone()));
                }
            }
        }
        if start.is_empty() {
            if let Some(to) = definition
                .get("blueprint")
                .and_then(|b| b.get("start"))
                .and_then(|s| s.get("to"))
                .and_then(Value::as_str)
            {
                start = to.to_string();
            } else {
                let incoming: std::collections::HashSet<String> =
                    edges.iter().map(|e| e.to.clone()).collect();
                let roots: Vec<String> = nodes
                    .iter()
                    .map(|n| n.id.clone())
                    .filter(|id| !incoming.contains(id))
                    .collect();
                start = roots
                    .first()
                    .cloned()
                    .or_else(|| nodes.first().map(|n| n.id.clone()))
                    .unwrap_or_default();
            }
        }
    }

    Graph {
        nodes,
        edges,
        start,
    }
}

/// Ask the System One model which transition a stage should take.
///
/// `when:` conditions are prose written for a person, so the judgement is a
/// `choice` question over the stage's outgoing edges — the model reads the
/// stage's recent output and returns a probability per option. Returns `None`
/// when the model is unsure, when it is not reachable, or when no candidate has
/// a `when`, so the scheduler falls back to asking a human.
pub fn judge_route(state: &str, stage: &str, candidates: &[(String, String)]) -> Option<String> {
    let usable: Vec<&(String, String)> = candidates.iter().filter(|(_, w)| !w.trim().is_empty()).collect();
    if usable.is_empty() || state.trim().is_empty() {
        return None;
    }
    if usable.len() == 1 {
        // One way forward: ask whether the output satisfies it (a Choice of one
        // has no confidence to threshold on).
        let (to, when) = usable[0];
        let body = serde_json::json!({
            "state": format!("Stage '{stage}' just finished. Its output:\n{state}"),
            "questions": {
                "fits": {
                    "type": "noul",
                    "instructions": format!("Does this output satisfy: {when}?"),
                }
            }
        });
        let model = crate::aigw::scorer_model();
        let flight = format!("route-{stage}");
        let answer =
            crate::aigw::systemone(&model, &flight, &format!("{flight}-t"), &body).ok()?;
        let p = answer
            .pointer("/answers/fits/noul")
            .and_then(serde_json::Value::as_f64)
            .unwrap_or(0.0);
        return if p >= 0.6 { Some(to.clone()) } else { None };
    }
    let mut criteria = serde_json::Map::new();
    let mut descriptions: Vec<String> = Vec::new();
    for (i, (to, when)) in usable.iter().enumerate() {
        let desc = format!("go to '{to}' because: {when}");
        criteria.insert(format!("o{i}"), serde_json::Value::String(desc.clone()));
        descriptions.push(format!("{i}: {desc}"));
    }
    let body = serde_json::json!({
        "state": format!("Stage '{stage}' just finished. Its output:\n{state}"),
        "questions": {
            "route": {
                "type": "choice",
                "instructions": format!(
                    "Which transition should '{stage}' take? Pick the option whose condition the output actually supports.",
                ),
                "criteria": serde_json::Value::Object(criteria),
            }
        }
    });
    let model = crate::aigw::scorer_model();
    let flight = format!("route-{stage}");
    let answer = crate::aigw::systemone(&model, &flight, &format!("{flight}-t"), &body).ok()?;
    let choice = answer
        .pointer("/answers/route/choice")
        .and_then(serde_json::Value::as_str)?;
    let confidence = answer
        .pointer("/answers/route/confidence")
        .and_then(serde_json::Value::as_f64)
        .unwrap_or(0.0);
    let probability = answer
        .pointer(&format!("/answers/route/probabilities/{choice}"))
        .and_then(serde_json::Value::as_f64)
        .unwrap_or(0.0);
    // An unsure model must not reroute the factory; leave it to a person.
    if confidence < 0.5 || probability < 0.55 {
        return None;
    }
    let index: usize = choice.trim_start_matches('o').parse().ok()?;
    usable.get(index).map(|(to, _)| to.clone())
}
