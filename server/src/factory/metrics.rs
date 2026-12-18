use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::Path;

use chrono::{DateTime, Datelike, Duration, Local, NaiveDate, TimeZone, Utc};
use rusqlite::Connection;
use serde_json::{json, Value};

use crate::err::ApiError;

const CHAT: &str = "direct chat";

#[derive(Default)]
struct Turn {
    at: i64,
    model: String,
    input: u64,
    output: u64,
    cost: f64,
}

#[derive(Default)]
struct Session {
    turns: Vec<Turn>,
    tool_ms: Vec<(i64, f64)>,
    gen_ms: Vec<(i64, f64)>,
    run: Option<i64>,
    stage: bool,
    worker: String,
    title: String,
    started: i64,
    lines: HashSet<(String, String)>,
    asks: u32,
}

struct Run {
    created_by: String,
    trigger: String,
    created: i64,
}

struct Pr {
    id: i64,
    number: i64,
    title: String,
    repo: String,
    state: String,
    created: i64,
    updated: i64,
    owner: String,
    trigger: String,
    factory: String,
    kickoff: i64,
    sessions: Vec<String>,
    reviews: Vec<i64>,
}

struct Judgement {
    judge: String,
    session: String,
    passed: bool,
    cost: f64,
    at: i64,
}

struct Data {
    slug: String,
    mine: HashSet<String>,
    sessions: HashMap<String, Session>,
    runs: HashMap<i64, Run>,
    humans: HashSet<String>,
    prs: Vec<Pr>,
    judgements: Vec<Judgement>,
    bench: Vec<(i64, f64)>,
}

#[derive(Clone, Copy)]
struct Window {
    from: i64,
    to: i64,
}

impl Window {
    fn has(&self, at: i64) -> bool {
        at >= self.from && at < self.to
    }
}

struct Buckets {
    starts: Vec<i64>,
    labels: Vec<String>,
}

impl Buckets {
    fn new(now: DateTime<Local>, days: i64, weekly: bool) -> Buckets {
        let today = now.date_naive();
        let mut first = today - Duration::days(days - 1);
        if weekly {
            first -= Duration::days(first.weekday().num_days_from_monday() as i64);
        }
        let step = if weekly { 7 } else { 1 };
        let mut starts = Vec::new();
        let mut labels = Vec::new();
        let mut day: NaiveDate = first;
        while day <= today {
            starts.push(
                day.and_hms_opt(0, 0, 0)
                    .and_then(|t| Local.from_local_datetime(&t).earliest())
                    .map(|t| t.timestamp_millis())
                    .unwrap_or(0),
            );
            labels.push(day.format("%b %-d").to_string());
            day += Duration::days(step);
        }
        Buckets { starts, labels }
    }

    fn at(&self, at: i64) -> Option<usize> {
        self.starts.iter().rposition(|s| at >= *s)
    }

    fn sum(&self, items: impl Iterator<Item = (i64, f64)>) -> Vec<f64> {
        let mut out = vec![0.0; self.starts.len()];
        for (at, v) in items {
            if let Some(i) = self.at(at) {
                out[i] += v;
            }
        }
        out
    }

    fn group(&self, items: impl Iterator<Item = (i64, f64)>) -> Vec<Vec<f64>> {
        let mut out = vec![Vec::new(); self.starts.len()];
        for (at, v) in items {
            if let Some(i) = self.at(at) {
                out[i].push(v);
            }
        }
        out
    }
}

fn days(range: &str) -> i64 {
    match range.trim() {
        "7d" => 7,
        "30d" => 30,
        _ => 90,
    }
}

fn millis(at: &str) -> i64 {
    DateTime::parse_from_rfc3339(at).map(|t| t.timestamp_millis()).unwrap_or(0)
}

fn mean(v: &[f64]) -> Option<f64> {
    (!v.is_empty()).then(|| v.iter().sum::<f64>() / v.len() as f64)
}

fn median(v: &[f64]) -> Option<f64> {
    if v.is_empty() {
        return None;
    }
    let mut s = v.to_vec();
    s.sort_by(|a, b| a.total_cmp(b));
    let n = s.len();
    Some(if n % 2 == 1 { s[n / 2] } else { (s[n / 2 - 1] + s[n / 2]) / 2.0 })
}

fn commas(n: u64) -> String {
    let s = n.to_string();
    let mut out = String::new();
    for (i, ch) in s.chars().enumerate() {
        if i > 0 && (s.len() - i) % 3 == 0 {
            out.push(',');
        }
        out.push(ch);
    }
    out
}

fn money(v: f64) -> String {
    if v >= 100.0 {
        format!("${}", commas(v.round() as u64))
    } else if v >= 0.995 {
        format!("${v:.2}")
    } else if v >= 0.00005 {
        format!("${v:.4}")
    } else {
        "$0".to_string()
    }
}

fn tokens(v: u64) -> String {
    if v >= 1_000_000 {
        format!("{:.1}M", v as f64 / 1e6)
    } else if v >= 1_000 {
        format!("{}k", (v as f64 / 1e3).round())
    } else {
        v.to_string()
    }
}

fn minutes(v: f64) -> String {
    if v >= 2880.0 {
        format!("{:.1}d", v / 1440.0)
    } else if v >= 60.0 {
        format!("{:.1}h", v / 60.0)
    } else if v >= 1.0 {
        format!("{}m", v.round())
    } else {
        format!("{}s", (v * 60.0).round())
    }
}

fn hours(v: f64) -> String {
    if v >= 1.0 {
        format!("{v:.1}h")
    } else {
        minutes(v * 60.0)
    }
}

fn model_name(model: &str) -> String {
    model.split_once(':').map(|(_, m)| m).unwrap_or(model).to_string()
}

fn rows<T>(
    c: &Connection,
    sql: &str,
    params: impl rusqlite::Params,
    map: impl FnMut(&rusqlite::Row<'_>) -> rusqlite::Result<T>,
) -> Vec<T> {
    let Ok(mut stmt) = c.prepare(sql) else { return Vec::new() };
    let Ok(iter) = stmt.query_map(params, map) else { return Vec::new() };
    iter.flatten().collect()
}

fn human_lines(content: &str, humans: &HashSet<String>) -> Vec<(String, String)> {
    let mut day = String::new();
    let mut out = Vec::new();
    for line in content.lines() {
        if line.starts_with("--- ") {
            day = line.to_string();
            continue;
        }
        let Some((clock, rest)) = line.split_once(" [") else { continue };
        if clock.len() != 5 || clock.as_bytes()[2] != b':' {
            continue;
        }
        let Some((who, said)) = rest.split_once(']') else { continue };
        let said = said.trim_start();
        let relayed = said.starts_with("Messages from the ") || said.starts_with("These are the operator's answers");
        if humans.contains(who) && !relayed {
            out.push((who.to_string(), format!("{day} {line}")));
        }
    }
    out
}

fn load(c: &Connection, factory_id: &str, team: &str, slug: &str) -> Data {
    let mine: HashSet<String> = rows(
        c,
        "SELECT session_id FROM session_factory WHERE factory_id = ?1",
        [factory_id],
        |r| r.get::<_, String>(0),
    )
    .into_iter()
    .collect();

    let mut runs = HashMap::new();
    let mut session_run: HashMap<String, (i64, bool)> = HashMap::new();
    for (id, session, created_by, trigger, created) in rows(
        c,
        "SELECT id, session_id, created_by, trigger_source, created_at FROM runs WHERE kind = 'cycle'",
        [],
        |r| {
            Ok((
                r.get::<_, i64>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, String>(2)?,
                r.get::<_, String>(3)?,
                r.get::<_, String>(4)?,
            ))
        },
    ) {
        if !session.is_empty() {
            session_run.insert(session, (id, false));
        }
        runs.insert(id, Run { created_by, trigger, created: millis(&created) });
    }
    for sql in [
        "SELECT run_id, session_id FROM run_tasks WHERE COALESCE(session_id, '') != ''",
        "SELECT run_id, session_id FROM run_stages WHERE COALESCE(session_id, '') != ''",
    ] {
        for (run, session) in rows(c, sql, [], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?))) {
            if runs.contains_key(&run) {
                session_run.entry(session).or_insert((run, true));
            }
        }
    }

    let raw_prs = rows(
        c,
        "SELECT p.id, p.number, p.title, r.name, p.state, p.created_at, p.updated_at, COALESCE(p.author, '')
         FROM prs p JOIN repos r ON r.id = p.repo_id WHERE r.team = ?1 AND r.activity = ?2",
        [team, slug],
        |r| {
            Ok((
                r.get::<_, i64>(0)?,
                r.get::<_, i64>(1)?,
                r.get::<_, String>(2)?,
                r.get::<_, String>(3)?,
                r.get::<_, String>(4)?,
                r.get::<_, String>(5)?,
                r.get::<_, String>(6)?,
                r.get::<_, String>(7)?,
            ))
        },
    );

    let mut wanted: HashSet<String> = mine.clone();
    for pr in &raw_prs {
        if let Some(sid) = pr.7.strip_prefix("agent:") {
            wanted.insert(sid.to_string());
            if let Some((run, _)) = session_run.get(sid) {
                wanted.extend(session_run.iter().filter(|(_, v)| v.0 == *run).map(|(k, _)| k.clone()));
            }
        }
    }
    let ids = json!(wanted.iter().collect::<Vec<_>>()).to_string();

    let mut sessions: HashMap<String, Session> = wanted
        .iter()
        .map(|id| {
            let mut s = Session::default();
            if let Some((run, stage)) = session_run.get(id) {
                s.run = Some(*run);
                s.stage = *stage;
            }
            (id.clone(), s)
        })
        .collect();

    for (id, title, created) in rows(
        c,
        "SELECT id, COALESCE(title, ''), created_at FROM conversation WHERE id IN (SELECT value FROM json_each(?1))",
        [&ids],
        |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?, r.get::<_, String>(2)?)),
    ) {
        if let Some(s) = sessions.get_mut(&id) {
            s.title = title;
            s.started = millis(&created);
        }
    }
    for (id, handle) in rows(
        c,
        "SELECT conversation_id, handle FROM participants
         WHERE kind = 'agent' AND conversation_id IN (SELECT value FROM json_each(?1)) ORDER BY id DESC",
        [&ids],
        |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)),
    ) {
        if let Some(s) = sessions.get_mut(&id) {
            s.worker = handle;
        }
    }
    for (id, at, model, input, output) in rows(
        c,
        "SELECT conversation_id, created_at, COALESCE(json_extract(payload, '$.model'), ''),
                COALESCE(gen_prompt_tokens, 0), COALESCE(gen_completion_tokens, 0)
         FROM nodes WHERE conversation_id IN (SELECT value FROM json_each(?1))
           AND (gen_prompt_tokens IS NOT NULL OR gen_completion_tokens IS NOT NULL)",
        [&ids],
        |r| {
            Ok((
                r.get::<_, String>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, String>(2)?,
                r.get::<_, i64>(3)?,
                r.get::<_, i64>(4)?,
            ))
        },
    ) {
        if let Some(s) = sessions.get_mut(&id) {
            let (input, output) = (input.max(0) as u64, output.max(0) as u64);
            let cost = crate::aigw::price_of(&model).cost(input, output, 0);
            s.turns.push(Turn { at: millis(&at), model, input, output, cost });
        }
    }
    for (id, at, kind, ms) in rows(
        c,
        "SELECT conversation_id, created_at, kind,
                CASE WHEN kind = 'gen_info' THEN COALESCE(gen_duration_ms, 0) ELSE COALESCE(duration_ms, 0) END
         FROM nodes WHERE kind IN ('gen_info', 'tool_result') AND conversation_id IN (SELECT value FROM json_each(?1))",
        [&ids],
        |r| {
            Ok((
                r.get::<_, String>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, String>(2)?,
                r.get::<_, f64>(3)?,
            ))
        },
    ) {
        if let Some(s) = sessions.get_mut(&id) {
            if kind == "gen_info" {
                s.gen_ms.push((millis(&at), ms));
            } else {
                s.tool_ms.push((millis(&at), ms));
            }
        }
    }

    let mut humans: HashSet<String> = runs.values().map(|r| r.created_by.clone()).collect();
    for sql in [
        "SELECT DISTINCT reviewer FROM reviews",
        "SELECT DISTINCT merged_by FROM prs WHERE merged_by IS NOT NULL",
        "SELECT name FROM principal WHERE kind = 'user'",
    ] {
        humans.extend(rows(c, sql, [], |r| r.get::<_, String>(0)));
    }
    humans.retain(|h| !h.is_empty() && !h.starts_with("agent:"));

    for (id, content) in rows(
        c,
        "SELECT conversation_id, COALESCE(json_extract(payload, '$.content'), content, '')
         FROM nodes WHERE kind = 'agent_prompt' AND conversation_id IN (SELECT value FROM json_each(?1)) ORDER BY seq",
        [&ids],
        |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)),
    ) {
        if let Some(s) = sessions.get_mut(&id) {
            s.lines.extend(human_lines(&content, &humans));
        }
    }
    for id in rows(
        c,
        "SELECT session_id FROM asks WHERE status = 'answered' AND session_id IN (SELECT value FROM json_each(?1))",
        [&ids],
        |r| r.get::<_, String>(0),
    ) {
        if let Some(s) = sessions.get_mut(&id) {
            s.asks += 1;
        }
    }

    let factory_of: HashMap<String, String> = rows(
        c,
        "SELECT sf.session_id, f.slug FROM session_factory sf JOIN factories f ON f.id = sf.factory_id",
        [],
        |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)),
    )
    .into_iter()
    .collect();

    let mut reviews: HashMap<i64, Vec<i64>> = HashMap::new();
    for (pr, reviewer, at) in rows(c, "SELECT pr_id, reviewer, created_at FROM reviews ORDER BY created_at", [], |r| {
        Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?, r.get::<_, String>(2)?))
    }) {
        if !reviewer.starts_with("agent:") {
            reviews.entry(pr).or_default().push(millis(&at));
        }
    }

    let prs = raw_prs
        .into_iter()
        .map(|(id, number, title, repo, state, created, updated, author)| {
            let created = millis(&created);
            let mut pr = Pr {
                id,
                number,
                title,
                repo,
                state,
                created,
                updated: millis(&updated),
                owner: author.clone(),
                trigger: CHAT.to_string(),
                factory: "no factory".to_string(),
                kickoff: created,
                sessions: Vec::new(),
                reviews: reviews.remove(&id).unwrap_or_default(),
            };
            if let Some(sid) = author.strip_prefix("agent:") {
                pr.owner = "unattributed".to_string();
                pr.factory = factory_of.get(sid).cloned().unwrap_or(pr.factory);
                if let Some(s) = sessions.get(sid) {
                    pr.sessions.push(sid.to_string());
                    pr.kickoff = if s.started > 0 { s.started } else { created };
                    if let Some((who, _)) = s.lines.iter().min_by_key(|(_, line)| line.clone()) {
                        pr.owner = who.clone();
                    }
                    if let Some(run) = s.run.and_then(|id| runs.get(&id).map(|r| (id, r))) {
                        pr.sessions = sessions.iter().filter(|(_, s)| s.run == Some(run.0)).map(|(k, _)| k.clone()).collect();
                        pr.kickoff = run.1.created;
                        pr.owner = run.1.created_by.clone();
                        pr.trigger = run.1.trigger.clone();
                    }
                }
            }
            pr
        })
        .collect();

    let judgements = rows(
        c,
        "SELECT judge_slug, source_session, passed, cost_usd, created_at FROM judgements WHERE factory_id = ?1",
        [factory_id],
        |r| {
            Ok(Judgement {
                judge: r.get(0)?,
                session: r.get(1)?,
                passed: r.get::<_, i64>(2)? != 0,
                cost: r.get(3)?,
                at: millis(&r.get::<_, String>(4)?),
            })
        },
    );
    let bench = rows(
        c,
        "SELECT r.started_at, res.cost_usd FROM benchmark_results res JOIN benchmark_runs r ON r.id = res.run_id
         WHERE r.factory_id = ?1",
        [factory_id],
        |r| Ok((millis(&r.get::<_, String>(0)?), r.get::<_, f64>(1)?)),
    );

    Data { slug: slug.to_string(), mine, sessions, runs, humans, prs, judgements, bench }
}

impl Data {
    fn who(&self, s: &Session) -> (String, String) {
        if let Some(run) = s.run.and_then(|id| self.runs.get(&id)) {
            return (run.created_by.clone(), run.trigger.clone());
        }
        let user = s
            .lines
            .iter()
            .min_by_key(|(_, line)| line.clone())
            .map(|(who, _)| who.clone())
            .unwrap_or_else(|| "unattributed".to_string());
        (user, CHAT.to_string())
    }

    fn filter(&mut self, user: &str, trigger: &str) -> Value {
        let mut users: Vec<String> = Vec::new();
        let mut triggers: Vec<String> = Vec::new();
        for id in &self.mine {
            if let Some(s) = self.sessions.get(id) {
                let (u, t) = self.who(s);
                users.push(u);
                triggers.push(t);
            }
        }
        users.extend(self.prs.iter().map(|p| p.owner.clone()));
        triggers.extend(self.prs.iter().map(|p| p.trigger.clone()));
        users.sort();
        users.dedup();
        triggers.sort();
        triggers.dedup();

        if !user.is_empty() || !trigger.is_empty() {
            let keep = |u: &str, t: &str| (user.is_empty() || u == user) && (trigger.is_empty() || t == trigger);
            let mine: HashSet<String> = self
                .mine
                .iter()
                .filter(|id| {
                    self.sessions.get(*id).is_some_and(|s| {
                        let (u, t) = self.who(s);
                        keep(&u, &t)
                    })
                })
                .cloned()
                .collect();
            self.mine = mine;
            self.prs.retain(|p| keep(&p.owner, &p.trigger));
            self.judgements.retain(|v| self.mine.contains(&v.session));
            self.bench.clear();
        }
        json!({ "users": users, "triggers": triggers, "user": user, "trigger": trigger })
    }

    fn mine_sessions(&self) -> impl Iterator<Item = &Session> {
        self.mine.iter().filter_map(|id| self.sessions.get(id))
    }

    fn turns(&self) -> impl Iterator<Item = &Turn> {
        self.mine_sessions().flat_map(|s| s.turns.iter())
    }

    fn work_ms(&self) -> impl Iterator<Item = (i64, f64)> + '_ {
        self.mine_sessions().flat_map(|s| s.gen_ms.iter().chain(s.tool_ms.iter()).copied())
    }

    fn improving(&self) -> impl Iterator<Item = &Turn> {
        self.mine_sessions()
            .filter(|s| s.title.starts_with("Self-improvement:"))
            .flat_map(|s| s.turns.iter())
    }

    fn pr_cost(&self, pr: &Pr) -> (f64, u64, f64, BTreeMap<String, (f64, u64)>) {
        let mut models: BTreeMap<String, (f64, u64)> = BTreeMap::new();
        let mut ms = 0.0;
        for id in &pr.sessions {
            let shared = self.prs.iter().filter(|p| p.sessions.contains(id)).count().max(1) as f64;
            let Some(s) = self.sessions.get(id) else { continue };
            for t in &s.turns {
                let e = models.entry(model_name(&t.model)).or_default();
                e.0 += t.cost / shared;
                e.1 += ((t.input + t.output) as f64 / shared) as u64;
            }
            ms += s.gen_ms.iter().chain(s.tool_ms.iter()).map(|x| x.1).sum::<f64>() / shared;
        }
        let cost = models.values().map(|v| v.0).sum();
        let toks = models.values().map(|v| v.1).sum();
        (cost, toks, ms / 3_600_000.0, models)
    }

    fn touches(&self, pr: &Pr) -> f64 {
        let mut n = pr.reviews.len() as u32;
        for id in &pr.sessions {
            let Some(s) = self.sessions.get(id) else { continue };
            n += s.asks;
            if !s.stage {
                n += s.lines.iter().filter(|(who, _)| self.humans.contains(who)).count().saturating_sub(1) as u32;
            }
        }
        n as f64
    }
}

fn delta(now: f64, before: f64, up_is_good: bool, days: i64) -> Value {
    if before <= 0.0 {
        return Value::Null;
    }
    let pct = (now - before) / before * 100.0;
    let up = pct >= 0.0;
    json!({
        "up": up,
        "text": format!("{}%", pct.abs().round()),
        "good": up == up_is_good,
        "vs": format!("vs previous {days} days"),
    })
}

fn card(label: &str, help: &str, value: String, sub: String, delta: Value) -> Value {
    json!({ "label": label, "help": help, "value": value, "sub": sub, "delta": delta })
}

fn stats(key: &str, cards: Vec<Value>) -> Value {
    json!({ "type": "stats", "key": key, "span": 2, "cards": cards })
}

#[allow(clippy::too_many_arguments)]
fn chart(key: &str, span: u8, title: &str, help: &str, sub: String, kind: &str, unit: &str, labels: &[String], series: Vec<Value>) -> Value {
    json!({
        "type": "chart", "key": key, "span": span, "title": title, "help": help, "sub": sub,
        "kind": kind, "unit": unit, "labels": labels, "series": series,
    })
}

fn series<T: serde::Serialize>(key: &str, name: &str, slot: &str, values: Vec<T>) -> Value {
    json!({ "key": key, "name": name, "slot": slot, "values": values })
}

fn bars(key: &str, span: u8, title: &str, help: &str, sub: &str, items: Vec<(String, f64, u64)>, keep_order: bool) -> Value {
    let by_tokens = items.iter().all(|i| i.1 < 0.00005);
    let mut items = items;
    items.retain(|i| i.1 > 0.0 || i.2 > 0);
    if !keep_order {
        items.sort_by(|a, b| if by_tokens { b.2.cmp(&a.2) } else { b.1.total_cmp(&a.1) });
    }
    if items.len() > 5 {
        let rest = items.split_off(4);
        items.push(("Other".to_string(), rest.iter().map(|i| i.1).sum(), rest.iter().map(|i| i.2).sum()));
    }
    let measure = |i: &(String, f64, u64)| if by_tokens { i.2 as f64 } else { i.1 };
    let peak = items.iter().map(measure).fold(0.0, f64::max);
    let rows: Vec<Value> = items
        .iter()
        .enumerate()
        .map(|(n, i)| {
            json!({
                "label": i.0,
                "value": if by_tokens { format!("{} tok", tokens(i.2)) } else { money(i.1) },
                "frac": if peak > 0.0 { measure(i) / peak } else { 0.0 },
                "slot": n.to_string(),
            })
        })
        .collect();
    let sub = if by_tokens && !rows.is_empty() {
        "No priced spend in this range, so bars show tokens".to_string()
    } else {
        sub.to_string()
    };
    json!({
        "type": "bars", "key": key, "span": span, "title": title, "help": help, "sub": sub,
        "rows": rows, "empty": "Nothing in this range.",
    })
}

fn spend_tab(d: &Data, now: Window, prev: Window, b: &Buckets, days: i64) -> Value {
    let turn_cost = |w: Window| d.turns().filter(|t| w.has(t.at)).map(|t| t.cost).sum::<f64>();
    let judge_cost = |w: Window| d.judgements.iter().filter(|v| w.has(v.at)).map(|v| v.cost).sum::<f64>();
    let bench_cost = |w: Window| d.bench.iter().filter(|x| w.has(x.0)).map(|x| x.1).sum::<f64>();
    let improve_cost = |w: Window| d.improving().filter(|t| w.has(t.at)).map(|t| t.cost).sum::<f64>();
    let total = |w: Window| turn_cost(w) + judge_cost(w) + bench_cost(w);

    let inference = turn_cost(now) - improve_cost(now);
    let background = judge_cost(now) + bench_cost(now) + improve_cost(now);
    let (input, output) = d
        .turns()
        .filter(|t| now.has(t.at))
        .fold((0u64, 0u64), |a, t| (a.0 + t.input, a.1 + t.output));
    let prev_tokens: u64 = d.turns().filter(|t| prev.has(t.at)).map(|t| t.input + t.output).sum();

    let in_turns = || d.turns().filter(|t| now.has(t.at));
    let improving = b.sum(d.improving().filter(|t| now.has(t.at)).map(|t| (t.at, t.cost)));
    let infer_series: Vec<f64> = b
        .sum(in_turns().map(|t| (t.at, t.cost)))
        .iter()
        .zip(&improving)
        .map(|(a, i)| a - i)
        .collect();
    let other: Vec<(i64, f64)> = d
        .judgements
        .iter()
        .map(|v| (v.at, v.cost))
        .chain(d.bench.iter().copied())
        .filter(|x| now.has(x.0))
        .collect();
    let back_series: Vec<f64> = b.sum(other.into_iter()).iter().zip(&improving).map(|(a, i)| a + i).collect();
    let all: Vec<f64> = infer_series.iter().zip(&back_series).map(|(a, b)| a + b).collect();

    let work: Vec<f64> = b
        .sum(d.work_ms().filter(|x| now.has(x.0)))
        .iter()
        .map(|ms| ms / 3_600_000.0)
        .collect();
    let work_total: f64 = work.iter().sum();
    let active_runs: HashSet<i64> = d
        .mine_sessions()
        .filter(|s| s.turns.iter().any(|t| now.has(t.at)))
        .filter_map(|s| s.run)
        .collect();
    let run_ms: f64 = d
        .mine_sessions()
        .filter(|s| s.run.is_some_and(|r| active_runs.contains(&r)))
        .flat_map(|s| s.gen_ms.iter().chain(s.tool_ms.iter()))
        .filter(|x| now.has(x.0))
        .map(|x| x.1)
        .sum();
    let per_run = if active_runs.is_empty() {
        String::new()
    } else {
        format!(" · {} avg per run", minutes(run_ms / active_runs.len() as f64 / 60_000.0))
    };

    let mut models: BTreeMap<String, (f64, u64)> = BTreeMap::new();
    let mut workers: BTreeMap<String, (f64, u64)> = BTreeMap::new();
    for s in d.mine_sessions() {
        let worker = if s.worker.is_empty() { "unassigned" } else { s.worker.as_str() };
        for t in s.turns.iter().filter(|t| now.has(t.at)) {
            for (map, key) in [(&mut models, model_name(&t.model)), (&mut workers, worker.to_string())] {
                let e = map.entry(key).or_default();
                e.0 += t.cost;
                e.1 += t.input + t.output;
            }
        }
    }
    let pairs = |m: BTreeMap<String, (f64, u64)>| m.into_iter().map(|(k, v)| (k, v.0, v.1)).collect::<Vec<_>>();
    let every = if days > 30 { "Weekly" } else { "Daily" };

    json!([
        stats("spend-stats", vec![
            card("Total spend", "Agent turns, judging and benchmarking, priced by the model catalog",
                money(total(now)), String::new(), delta(total(now), total(prev), false, days)),
            card("Inference spend", "Tokens of agent turns times the model price", money(inference), String::new(), Value::Null),
            card("Background spend", "Judging, benchmarking and self-improvement", money(background), String::new(), Value::Null),
            card("Tokens", "Prompt and completion tokens of agent turns", tokens(input + output),
                format!("{} in · {} out", tokens(input), tokens(output)),
                delta((input + output) as f64, prev_tokens as f64, false, days)),
        ]),
        chart("spend-time", 2, "Spend over time", "All priced spend", format!("{every} spend for this factory"), "area", "usd",
            &b.labels, vec![series("total", &d.slug, "0", all)]),
        chart("spend-parts", 1, "Cost components", "Agent turns against background work", "Inference vs background".into(), "stack", "usd",
            &b.labels, vec![series("inference", "Inference", "0", infer_series), series("background", "Background", "1", back_series)]),
        chart("spend-hours", 1, "Agent hours", "Model generation plus tool execution time",
            format!("{} total{per_run}", hours(work_total)), "area", "hours", &b.labels, vec![series("hours", "Agent hours", "0", work)]),
        bars("spend-model", 1, "Spend by model", "Agent turns grouped by model", "Top spend by LLM models", pairs(models), false),
        bars("spend-worker", 1, "Spend by worker", "Agent turns grouped by the agent that ran them", "Workers, coordinator and chats", pairs(workers), false),
        bars("spend-background", 1, "Background spend", "Work that is not a run", "Judging, self improvement and benchmarking runs", vec![
            ("Judging".into(), judge_cost(now), 0),
            ("Benchmarking".into(), bench_cost(now), 0),
            ("Self improvement".into(), improve_cost(now),
                d.improving().filter(|t| now.has(t.at)).map(|t| t.input + t.output).sum()),
        ], true),
        chart("spend-tokens", 1, "Tokens over time", "Prompt and completion tokens", format!("{every} token volume"), "stack", "tokens",
            &b.labels, vec![
                series("in", "Input", "0", b.sum(in_turns().map(|t| (t.at, t.input as f64)))),
                series("out", "Output", "1", b.sum(in_turns().map(|t| (t.at, t.output as f64)))),
            ]),
    ])
}

fn merged(d: &Data, w: Window) -> Vec<&Pr> {
    d.prs.iter().filter(|p| p.state == "merged" && w.has(p.updated)).collect()
}

fn efficiency_tab(d: &Data, now: Window, prev: Window, b: &Buckets, days: i64) -> Value {
    let done = merged(d, now);
    let costed: Vec<(&Pr, (f64, u64, f64, BTreeMap<String, (f64, u64)>))> =
        done.iter().map(|p| (*p, d.pr_cost(p))).collect();
    let n = costed.len() as f64;
    let cost: f64 = costed.iter().map(|x| x.1 .0).sum();
    let hrs: f64 = costed.iter().map(|x| x.1 .2).sum();
    let before = merged(d, prev);
    let prev_cost: f64 = before.iter().map(|p| d.pr_cost(p).0).sum();
    let prev_per = if before.is_empty() { 0.0 } else { prev_cost / before.len() as f64 };
    let per = if n > 0.0 { cost / n } else { 0.0 };

    let weekly: Vec<Option<f64>> = b
        .group(costed.iter().map(|x| (x.0.updated, x.1 .0)))
        .iter()
        .map(|v| mean(v))
        .collect();

    let group = |key: fn(&Pr) -> String| {
        let mut m: BTreeMap<String, (f64, u64, u32)> = BTreeMap::new();
        for (p, c) in &costed {
            let e = m.entry(key(p)).or_default();
            e.0 += c.0;
            e.1 += c.1;
            e.2 += 1;
        }
        m.into_iter()
            .map(|(k, v)| (k, v.0 / v.2 as f64, v.1 / v.2 as u64))
            .collect::<Vec<_>>()
    };

    let mut priciest: Vec<_> = d
        .prs
        .iter()
        .filter(|p| now.has(p.created) || now.has(p.updated))
        .map(|p| (p, d.pr_cost(p)))
        .filter(|x| x.1 .1 > 0)
        .collect();
    priciest.sort_by(|a, b| b.1 .0.total_cmp(&a.1 .0).then(b.1 .1.cmp(&a.1 .1)));
    let table: Vec<Value> = priciest
        .iter()
        .take(8)
        .map(|(p, c)| {
            let top = c.3.iter().max_by(|a, b| a.1 .0.total_cmp(&b.1 .0).then(a.1 .1.cmp(&b.1 .1)));
            let driver = top
                .map(|(model, v)| {
                    let share = if c.0 > 0.0 { v.0 / c.0 } else { v.1 as f64 / c.1.max(1) as f64 };
                    format!("{}% on {model}", (share * 100.0).round())
                })
                .unwrap_or_default();
            let tone = match p.state.as_str() {
                "merged" => "ok",
                "rejected" => "err",
                _ => "cap",
            };
            json!({ "key": p.id, "cells": [
                { "text": format!("#{} {}", p.number, p.title), "tone": "" },
                { "text": p.owner, "tone": "dim" },
                { "text": tokens(c.1), "tone": "num" },
                { "text": money(c.0), "tone": "num" },
                { "text": driver, "tone": "dim" },
                { "text": p.state, "tone": tone },
            ]})
        })
        .collect();

    json!([
        stats("eff-stats", vec![
            card("Cost per merged PR", "Spend of the sessions behind each merged PR", if n > 0.0 { money(per) } else { "—".into() },
                format!("{} merged PRs", costed.len()), delta(per, prev_per, false, days)),
            card("PRs merged per $1K", "Merged PRs per $1,000 of attributed cost",
                if cost > 0.0 { format!("{:.1}", n / cost * 1000.0) } else { "—".into() },
                if cost > 0.0 { "Merged PRs per $1,000 of attributed cost".into() } else { "No priced spend on merged PRs".into() }, Value::Null),
            card("Agent hours / merged PR", "Model and tool time behind each merge",
                if n > 0.0 { hours(hrs / n) } else { "—".into() }, "Task execution time behind each merge".into(), Value::Null),
        ]),
        chart("eff-time", 2, "Cost per merged PR", "Attributed cost, averaged over the PRs merged in each bucket",
            "Attributed cost per merged PR".into(), "line", "usd", &b.labels, vec![series("cost", "Cost per merged PR", "0", weekly)]),
        bars("eff-trigger", 1, "Cost per merged PR by trigger", "How the work behind the PR was started",
            "Average per merged PR", group(|p| p.trigger.clone()), false),
        bars("eff-user", 1, "Cost per merged PR by user", "Who started the work", "Average per merged PR",
            group(|p| p.owner.clone()), false),
        json!({
            "type": "table", "key": "eff-prs", "span": 2, "title": "Most expensive PRs",
            "help": "A session shared by several PRs is split evenly between them",
            "sub": "Cost drivers by model",
            "cols": "minmax(160px, 2.4fr) minmax(56px, .8fr) 64px 72px minmax(110px, 1.6fr) 64px",
            "heads": ["PR", "Owner", "Tokens", "Cost", "Cost driver", "Status"],
            "rows": table, "empty": "No PRs with agent turns in this range.",
        }),
        bars("eff-factory", 2, "Cost per merged PR by factory", "The factory whose session authored the PR",
            "Average per merged PR", group(|p| p.factory.clone()), false),
    ])
}

struct Stages {
    open: Vec<(i64, f64)>,
    review: Vec<(i64, f64)>,
    merge: Vec<(i64, f64)>,
    total: Vec<(i64, f64)>,
}

fn stages(prs: &[&Pr]) -> Stages {
    let mins = |a: i64, b: i64| (b - a).max(0) as f64 / 60_000.0;
    let mut s = Stages { open: Vec::new(), review: Vec::new(), merge: Vec::new(), total: Vec::new() };
    for p in prs {
        let at = p.updated;
        s.open.push((at, mins(p.kickoff, p.created)));
        if let Some(first) = p.reviews.first() {
            s.review.push((at, mins(p.created, *first)));
            s.merge.push((at, mins(*first, p.updated)));
        }
        s.total.push((at, mins(p.kickoff, p.updated)));
    }
    s
}

fn productivity_tab(d: &Data, now: Window, prev: Window, b: &Buckets, daily: &Buckets, days: i64) -> Value {
    let opened = |w: Window| d.prs.iter().filter(|p| w.has(p.created)).count();
    let abandoned = |w: Window| d.prs.iter().filter(|p| p.state == "rejected" && w.has(p.updated)).count();
    let done = merged(d, now);
    let before = merged(d, prev);
    let s = stages(&done);
    let values = |v: &[(i64, f64)]| v.iter().map(|x| x.1).collect::<Vec<_>>();
    let weekly = |v: &[(i64, f64)]| {
        b.group(v.iter().copied()).iter().map(|x| median(x)).collect::<Vec<Option<f64>>>()
    };
    let total = median(&values(&s.total));
    let prev_total = median(&values(&stages(&before).total));

    let count = |it: Vec<i64>| daily.sum(it.into_iter().map(|at| (at, 1.0)));
    let throughput = chart("prod-throughput", 2, "PR throughput", "PRs per day by outcome",
        format!("{} shipped", done.len()), "area", "count", &daily.labels, vec![
            series("opened", "Opened", "0", count(d.prs.iter().filter(|p| now.has(p.created)).map(|p| p.created).collect())),
            series("shipped", "Shipped", "1", count(done.iter().map(|p| p.updated).collect())),
            series("abandoned", "Abandoned", "err", count(d.prs.iter().filter(|p| p.state == "rejected" && now.has(p.updated)).map(|p| p.updated).collect())),
        ]);

    let rows: Vec<Value> = [
        ("Kickoff → PR open", &s.open, "5"),
        ("PR open → first human review", &s.review, "4"),
        ("First review → merge", &s.merge, "0"),
    ]
    .iter()
    .map(|(label, v, slot)| {
        json!({
            "label": label, "slot": slot,
            "value": median(&values(v)).map(minutes).unwrap_or_else(|| "—".into()),
            "spark": weekly(v),
        })
    })
    .collect();
    let mut cycle = chart("prod-cycle", 1, "Cycle time (DORA)", "Median time per stage for merged PRs",
        "Median time per stage, merged PRs".into(), "line", "minutes", &b.labels,
        vec![series("total", "Kickoff → merge", "0", weekly(&s.total))]);
    cycle["stages"] = json!(rows);
    cycle["plotTitle"] = json!("End-to-end cycle");
    cycle["plotSub"] = json!("Median · kickoff → merge");

    let revert = |p: &&Pr| p.title.starts_with("Revert");
    let reverts = done.iter().filter(|p| revert(p)).count();
    let rate: Vec<Option<f64>> = b
        .group(done.iter().map(|p| (p.updated, if revert(p) { 100.0 } else { 0.0 })))
        .iter()
        .map(|v| mean(v))
        .collect();
    let mut reverted = chart("prod-revert", 1, "Revert rate", "Share of merged PRs that revert another",
        format!("{reverts} reverts"), "line", "pct", &b.labels, vec![series("revert", "Revert rate", "err", rate)]);
    reverted["footer"] = json!("Merged PRs titled “Revert …” / merged PRs.");

    json!([
        stats("prod-stats", vec![
            card("PRs opened", "Pull requests created in the range", opened(now).to_string(), String::new(),
                delta(opened(now) as f64, opened(prev) as f64, true, days)),
            card("PRs shipped", "Pull requests merged in the range", done.len().to_string(), String::new(),
                delta(done.len() as f64, before.len() as f64, true, days)),
            card("PRs abandoned", "Pull requests rejected in the range", abandoned(now).to_string(), String::new(),
                delta(abandoned(now) as f64, abandoned(prev) as f64, false, days)),
            card("Median kickoff to merge", "From the run or session start to the merge",
                total.map(minutes).unwrap_or_else(|| "—".into()), String::new(),
                delta(total.unwrap_or(0.0), prev_total.unwrap_or(0.0), false, days)),
        ]),
        throughput,
        cycle,
        reverted,
    ])
}

fn judges_tab(d: &Data, now: Window, b: &Buckets) -> Value {
    let list: Vec<&Judgement> = d.judgements.iter().filter(|v| now.has(v.at)).collect();
    let rate = |v: &[&Judgement]| {
        if v.is_empty() {
            0.0
        } else {
            v.iter().filter(|x| x.passed).count() as f64 / v.len() as f64 * 100.0
        }
    };
    let mut by: BTreeMap<&str, Vec<&Judgement>> = BTreeMap::new();
    for v in &list {
        by.entry(v.judge.as_str()).or_default().push(v);
    }
    for v in by.values_mut() {
        v.sort_by_key(|x| x.at);
    }
    let trend = |v: &[&Judgement]| {
        let (a, b) = v.split_at(v.len() / 2);
        if a.is_empty() || b.is_empty() {
            0.0
        } else {
            rate(b) - rate(a)
        }
    };
    let lowest = by.iter().min_by(|a, b| rate(a.1).total_cmp(&rate(b.1)));
    let improving = by.values().filter(|v| trend(v) > 0.0).count();
    let weekly = |v: &[&Judgement]| {
        b.group(v.iter().map(|x| (x.at, if x.passed { 100.0 } else { 0.0 })))
            .iter()
            .map(|x| mean(x))
            .collect::<Vec<Option<f64>>>()
    };
    let lines: Vec<Value> = by
        .iter()
        .enumerate()
        .map(|(i, (name, v))| series(name, name, &(i % 6).to_string(), weekly(v)))
        .collect();
    let judged: HashSet<&str> = list.iter().map(|v| v.session.as_str()).collect();

    let mut trend_chart = chart("judge-time", 2, "Pass rate by judge", "Share of passing judgements",
        "Pass rate across every judge with results".into(), "line", "pct", &b.labels, lines);
    trend_chart["empty"] = json!("No judge judgements in this range. Judges are defined in the factory's judges/ folder.");
    let mut blocks = vec![
        stats("judge-stats", vec![
            card("Overall pass rate", "Weighted across all judges",
                if list.is_empty() { "—".into() } else { format!("{}%", rate(&list).round()) },
                "Weighted across all judges".into(), Value::Null),
            card("Runs evaluated", "Sessions with at least one judgement", judged.len().to_string(),
                format!("{} judgements reported in window", list.len()), Value::Null),
            card("Lowest judge", "Lowest pass rate in the range",
                lowest.map(|(n, _)| n.to_string()).unwrap_or_else(|| "—".into()),
                lowest.map(|(_, v)| format!("{}% pass rate", rate(v).round())).unwrap_or_default(), Value::Null),
            card("Improving judges", "Newer half of judgements passes more often than the older half",
                if by.is_empty() { "—".into() } else { format!("{improving} of {}", by.len()) },
                "Positive trend this window".into(), Value::Null),
        ]),
        trend_chart,
    ];
    for (i, (name, v)) in by.iter().enumerate() {
        blocks.push(json!({
            "type": "spark", "key": format!("judge-{name}"), "span": 1, "title": name, "help": "", "sub": "",
            "slot": (i % 6).to_string(), "spark": weekly(v),
            "footer": format!("{} runs judged · {:+.1} pts this window", v.len(), trend(v)),
        }));
    }
    json!(blocks)
}

fn autonomy_tab(d: &Data, now: Window, b: &Buckets) -> Value {
    let done = merged(d, now);
    let all: Vec<f64> = done.iter().map(|p| d.touches(p)).collect();
    let weekly: Vec<Option<f64>> = b
        .group(done.iter().map(|p| (p.updated, d.touches(p))))
        .iter()
        .map(|v| mean(v))
        .collect();
    let mut block = chart("auto-touch", 2, "Human touchpoints per merged PR",
        "Reviews, answered questions and follow-up messages", String::new(), "line", "count", &b.labels,
        vec![series("touch", "Touchpoints", "0", weekly)]);
    block["headline"] = json!(mean(&all).map(|v| format!("{v:.1}")).unwrap_or_else(|| "—".into()));
    block["footer"] = json!("Human PR reviews + answered questions + follow-up chat messages, averaged over merged PRs.");
    json!([block])
}

pub fn summary(
    root: &Path,
    team: &str,
    slug: &str,
    range: &str,
    user: &str,
    trigger: &str,
) -> Result<Value, ApiError> {
    crate::db::with(root, |c| {
        let factory_id = super::store::factory_id(c, team, slug).ok_or_else(|| {
            ApiError::not_found("factory_not_found", format!("factory '{slug}' not found"))
        })?;
        let span = days(range);
        let now = Utc::now();
        let today = Local::now();
        let end = now.timestamp_millis() + 1;
        let width = span * 86_400_000;
        let current = Window { from: end - width, to: end };
        let previous = Window { from: end - 2 * width, to: end - width };
        let buckets = Buckets::new(today, span, span > 30);
        let daily = Buckets::new(today, span, false);

        let mut d = load(c, &factory_id, team, slug);
        let filters = d.filter(user, trigger);
        let note = if crate::aigw::url().is_none() {
            "AIGW_URL is not set for this server, so no model has a price and spend reads $0."
        } else {
            ""
        };
        Ok(json!({
            "range": range,
            "filters": filters,
            "note": note,
            "tabs": {
                "spend": spend_tab(&d, current, previous, &buckets, span),
                "efficiency": efficiency_tab(&d, current, previous, &buckets, span),
                "productivity": productivity_tab(&d, current, previous, &buckets, &daily, span),
                "judges": judges_tab(&d, current, &buckets),
                "autonomy": autonomy_tab(&d, current, &buckets),
            },
        }))
    })?
}
