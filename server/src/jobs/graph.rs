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
        // Walk the map in declaration order (JSON/YAML object order is preserved
        // by the parser). A queue.pop() here used to reverse the stages, so a
        // map-form Jobfile started at its LAST declared stage.
        let mut queue: std::collections::VecDeque<(String, Value)> =
            stages.iter().map(|(k, v)| (k.clone(), v.clone())).collect();
        let mut explicit_edges = false;
        while let Some((name, stage)) = queue.pop_front() {
            let mut stage = stage;
            inject_gates(&mut stage);
            stage["name"] = Value::String(name.clone());
            nodes.push(Node {
                id: name.clone(),
                stage: stage.clone(),
                group: None,
            });
            if let Some(to) = stage.get("to") {
                explicit_edges = true;
                edges.extend(edge_from(to, &name));
            }
            if let Some(nested) = stage.get("stages").and_then(Value::as_object) {
                for (k, v) in nested {
                    queue.push_back((k.clone(), v.clone()));
                }
            }
        }
        // Map-form stages without any explicit `to` transitions are an ordered
        // pipeline (like the list form): chain them in declaration order.
        if !explicit_edges && !nodes.is_empty() {
            for pair in nodes.windows(2) {
                edges.push(Edge {
                    from: pair[0].id.clone(),
                    to: pair[1].id.clone(),
                    when: String::new(),
                });
            }
            if start.is_empty() {
                start = nodes[0].id.clone();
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
#[derive(Clone, Debug)]
pub struct Decision {
    pub model: String,
    pub via: agl::agent::DecisionVia,
}

impl Decision {
    pub fn fallback() -> Self {
        Decision { model: crate::aigw::judge_model(), via: agl::agent::DecisionVia::SystemOne }
    }


    pub fn of(doc: &serde_json::Value) -> Self {
        let cfg = doc.get("decision").or_else(|| doc.pointer("/x-chat/decision"));
        let model = cfg.and_then(|c| c.get("model")).and_then(serde_json::Value::as_str).map(str::trim).filter(|m| !m.is_empty());
        let via = cfg.and_then(|c| c.get("via")).and_then(serde_json::Value::as_str).and_then(agl::agent::DecisionVia::parse);
        match model {
            Some(m) => Decision { model: m.to_string(), via: via.unwrap_or_default() },
            None => Decision::fallback(),
        }
    }

    pub fn from_env(env: &std::collections::BTreeMap<String, String>) -> Self {
        match env.get("RUN_DECISION_MODEL").filter(|m| !m.is_empty()) {
            Some(m) => Decision {
                model: m.clone(),
                via: env.get("RUN_DECISION_VIA").and_then(|v| agl::agent::DecisionVia::parse(v)).unwrap_or_default(),
            },
            None => Decision::fallback(),
        }
    }

    pub fn via_name(&self) -> &'static str {
        match self.via {
            agl::agent::DecisionVia::SystemOne => "systemone",
            agl::agent::DecisionVia::Llm => "llm",
        }
    }

    pub fn ask(&self, state: &str, questions: &serde_json::Value) -> Option<serde_json::Value> {
        self.ask_flight(state, questions, "decision", "decision-t")
    }

    /// Same adapter as `ask`, but attribute the flight to the caller's
    /// session/turn so judges and other jobs get their own aigw gate usage.
    pub fn ask_flight(
        &self,
        state: &str,
        questions: &serde_json::Value,
        session: &str,
        turn: &str,
    ) -> Option<serde_json::Value> {
        let server = crate::api::angela(0);
        let gateway = server.state.aigw.as_ref();
        if self.via == agl::agent::DecisionVia::SystemOne {
            if gateway.is_some() {
                let body = serde_json::json!({ "state": state, "questions": questions });
                return crate::aigw::systemone(&self.model, session, turn, &body)
                    .map_err(|e| eprintln!("decision model {} (systemone) failed: {e}", self.model))
                    .ok()
                    .and_then(|v| v.get("answers").cloned());
            }
        }
        if crate::aigw::url().is_some() {
            if let Err(e) = crate::aigw::ensure_running(&self.model) {
                eprintln!("decision model {} ({}) could not start: {e}", self.model, self.via_name());
                return None;
            }
        }
        let mut factory = agl::agent::Factory {
            model: Some(self.model.clone()),
            decision_model: Some(self.model.clone()),
            decision_via: Some(self.via),
            ..Default::default()
        };
        if let Some(g) = gateway {
            factory.proxy = Some(g.url().to_string());
            factory.ca_file = g.ca_file().map(String::from);
            factory.api_key = g.url().starts_with("https").then(|| g.api_key().to_string());
            factory.headers = Some(vec![
                ("x-aigw-session".to_string(), session.to_string()),
                ("x-aigw-turn".to_string(), turn.to_string()),
                ("x-aigw-agent".to_string(), "decision".to_string()),
                ("x-aigw-model".to_string(), self.model.clone()),
            ]);
        }
        let agent = agl::agent::Agent::factory(factory)
            .map_err(|e| eprintln!("decision model {} ({}) could not be built: {e}", self.model, self.via_name()))
            .ok()?;
        agent
            .decide(&serde_json::Value::String(state.to_string()), questions, server.state.rt.handle().clone())
            .map_err(|e| eprintln!("decision model {} ({}) failed: {e}", self.model, self.via_name()))
            .ok()
    }
}

pub fn judge_route(state: &str, stage: &str, candidates: &[(String, String)]) -> Option<String> {
    judge_route_with(&Decision::fallback(), state, stage, candidates)
}

pub fn judge_route_with(decision: &Decision, state: &str, stage: &str, candidates: &[(String, String)]) -> Option<String> {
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
        let answer = decision.ask(body["state"].as_str().unwrap_or_default(), &body["questions"])?;
        let p = answer
            .pointer("/fits/noul")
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
    let answer = decision.ask(body["state"].as_str().unwrap_or_default(), &body["questions"])?;
    let choice = answer
        .pointer("/route/choice")
        .and_then(serde_json::Value::as_str)?;
    let confidence = answer
        .pointer("/route/confidence")
        .and_then(serde_json::Value::as_f64)
        .unwrap_or(0.0);
    let probability = answer
        .pointer(&format!("/route/probabilities/{choice}"))
        .and_then(serde_json::Value::as_f64)
        .unwrap_or(0.0);
    // An unsure model must not reroute the factory; leave it to a person.
    if confidence < 0.5 || probability < 0.55 {
        return None;
    }
    let index: usize = choice.trim_start_matches('o').parse().ok()?;
    usable.get(index).map(|(to, _)| to.clone())
}
