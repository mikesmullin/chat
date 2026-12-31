#!/usr/bin/env python3
"""Migrate a Harness V3 factory folder (.factory) to V4: YAML definitions + sqlite.

V3 layout (what this reads)
  .factory/teams.yaml                          kind Team: team -> activities -> members
  .factory/teams/<team>/<activity>/workers/    kind Worker YAML          -> spaces/<team>/<activity>/agents/<name>.yaml   (kind Agent)
  .factory/teams/<team>/<activity>/projects.yaml kind Project           -> spaces/<team>/<activity>/lists/<name>.yaml     (kind List)
  .factory/teams/<team>/<activity>/factory.yaml  kind Blueprint         -> spaces/<team>/<activity>/workflows/<name>.yaml (kind Workflow)
  .factory/teams/<team>/<activity>/judges/*/judge.md (frontmatter + rubric) -> spaces/.../judges/<name>.yaml (kind Judge)
  .factory/teams/<team>/<activity>/benchmarks/*.yaml                     -> spaces/.../benchmarks/<name>.yaml           (kind Benchmark)
  .factory/teams/<team>/<activity>/exercises/*.yaml                      -> spaces/.../exercises/<name>.yaml            (kind Exercise)
  .factory/conversations.db                    V3 sqlite (conversations, nodes, runs, ...)

What it writes
  YAML: the V4 files above (Space per team/activity too).
  SQLite: <factory>/app.db, schema created by the V4 binary itself (started once on an
          ephemeral port; it migrates an empty database), then filled with converted rows:
          chats, chat_participants, chat_events, workflow_runs/stages/tasks/steps/journal,
          pull_requests, artifacts, judgements, suggestions, benchmark_runs/trials, notices,
          devices, pats, audit_logs, queue_controls.
  Legacy: the V3 definitions and conversations.db* are moved to <factory>/legacy-v3/ (kept,
  not deleted). The factory's bin/chat is replaced by the V4 binary (unless --no-binary).
  Existing app.db is refused unless --force.

Usage
  scripts/migrate-v3.py <factory-dir> [--binary PATH] [--no-binary] [--force] [--port N]

Notes on the conversion (decisions baked in)
  * Chats: V3 conversation ids are 32-hex text; V4 chats.id is INTEGER. New ids 1..N in
    creation order; every reference (events, participants, runs/stages/steps, artifacts,
    judgements, trials, notices, suggestions) is remapped through session_id_alias too.
  * chat_events: V3 nodes map to V4 kinds: context_window(user)->user,
    context_window(assistant)->assistant, reasoning->thought, system->system, tool_call and
    tool_result kept, everything else (session, gen_info, agent_prompt, approval, error,
    stopped) -> internal with a readable summary (error rows get error=1). A gen_info node is
    folded into the next assistant/tool_call event (input/output tokens + duration_ms).
    parent_id chains and the branch tip (cursor.event_id, else the newest node) are kept.
  * workflow_runs: V3 runs (kind cycle) whose factory belongs to a space in this folder.
    run.env -> params, trigger_source maps cron->automation / webhook->hook; run_stages ->
    workflow_stages; run_tasks -> workflow_tasks + a synthesized agent workflow_step per
    visit; journal_entries -> workflow_journal_entries (qa->note); current_stage_path is the
    failed/aborted stage else the last finished one.
  * judgements keep ids/scores; benchmark_runs (text ids) get new integer ids, trials keep
    ids and map session_id -> chat_id; improvement_suggestions -> suggestions; asks with a
    live chat session -> notices (kind question, space-wide); pr_events/reviews fold into
    pull_requests.document; prs attachments and artifacts get storage_path relative to the
    factory when the file sits below it.
  * V3 tables V4 intentionally dropped (memory_*, cursor, chat_state, session_factory,
    session_outcome, session_sandbox, automation_state, run_queue_items, etc.) are not
    converted; user allowlist/capabilities are gone with the V4 ACL model.
  * V3 webhook_log_entries for a factory that is not in this folder are skipped.
"""
import argparse
import json
import os
import re
import shutil
import socket
import sqlite3
import subprocess
import sys
import time
from datetime import datetime, timezone
from pathlib import Path

import yaml


# ── small helpers ────────────────────────────────────────────────────────────────────────────────

def iso_ms(s, default=None):
    """V3 ISO timestamp (or epoch ms int) -> V4 INTEGER epoch ms."""
    if s is None:
        return default
    if isinstance(s, (int, float)):
        return int(s)
    s = str(s).strip()
    if not s:
        return default
    try:
        if s.endswith("Z"):
            s = s[:-1] + "+00:00"
        dt = datetime.fromisoformat(s)
        if dt.tzinfo is None:
            dt = dt.replace(tzinfo=timezone.utc)
        return int(dt.timestamp() * 1000)
    except Exception:
        return default


def json_load(s, default):
    if s is None:
        return default
    if isinstance(s, (dict, list)):
        return s
    try:
        v = json.loads(s)
        return v if isinstance(v, type(default)) else default
    except Exception:
        return default


def json_text(s, default="{}"):
    """Normalise a V3 JSON text column to valid JSON text (object/array as asked)."""
    v = json_load(s, {} if default.startswith("{") else [])
    return json.dumps(v, ensure_ascii=False)


def truthy(v):
    if v is None:
        return False
    return bool(v)


class Dumper(yaml.SafeDumper):
    def ignore_aliases(self, data):
        return True


def _str_representer(dumper, data):
    if "\n" in data:
        return dumper.represent_scalar("tag:yaml.org,2002:str", data, style="|")
    return dumper.represent_scalar("tag:yaml.org,2002:str", data)


Dumper.add_representer(str, _str_representer)


def write_yaml(path: Path, doc):
    path.parent.mkdir(parents=True, exist_ok=True)
    text = yaml.dump(doc, Dumper=Dumper, sort_keys=False, allow_unicode=True, width=120)
    path.write_text(text)


def read_yaml(path: Path):
    if not path.exists():
        return None
    try:
        return yaml.safe_load(path.read_text())
    except Exception as e:
        print(f"  warn: cannot parse {path}: {e}")
        return None


def split_frontmatter(text: str):
    """Markdown frontmatter (--- yaml --- body) -> (dict, body)."""
    lines = text.splitlines()
    if not lines or lines[0].strip() != "---":
        return {}, text
    for i in range(1, len(lines)):
        if lines[i].strip() == "---":
            try:
                front = yaml.safe_load("\n".join(lines[1:i])) or {}
            except Exception:
                front = {}
            return front, "\n".join(lines[i + 1:]).strip()
    return {}, text


# ── YAML: V3 definitions -> V4 files ─────────────────────────────────────────────────────────────

def v3_space_setup(factory: Path):
    """Collect spaces from teams.yaml and the teams/<team>/<activity>/ folders."""
    spaces = {}  # (team, activity) -> {members: [...]}
    doc = read_yaml(factory / "teams.yaml") or {}
    teams = (doc.get("spec") or {}).get("teams") or []
    for t in teams:
        team = t.get("team") or ""
        members = []
        for m in t.get("members") or []:
            u = m.get("user")
            if u:
                members.append({"user": u, "role": m.get("role") or "member"})
        acts = t.get("activities") or []
        for a in acts:
            if isinstance(a, dict):
                a = a.get("name") or a.get("slug") or ""
            if team and a:
                spaces.setdefault((str(team), str(a)), {"members": list(members)})
    teams_dir = factory / "teams"
    if teams_dir.is_dir():
        for tdir in sorted(teams_dir.iterdir()):
            if not tdir.is_dir() or tdir.name.startswith("."):
                continue
            for adir in sorted(tdir.iterdir()):
                if not adir.is_dir() or adir.name.startswith("."):
                    continue
                key = (tdir.name, adir.name)
                if key not in spaces:
                    spaces[key] = {"members": []}
    return spaces


def parse_worker(doc, space, name, soul_fallback=""):
    """V3 kind Worker -> V4 kind Agent document."""
    spec = doc.get("spec") or {}
    meta = doc.get("metadata") or {}
    wname = meta.get("name") or name
    nm = (doc.get("name") if isinstance(doc.get("name"), str) else None) or wname
    out_meta = {"name": nm, "space": space}
    desc = meta.get("description") or spec.get("description") or ""
    if desc:
        out_meta["description"] = desc
    model = spec.get("model") or ""
    models = spec.get("models")
    if model:
        models = [model]
    elif not isinstance(models, list):
        models = []
    tools = spec.get("tools")
    tools_enabled = None
    if isinstance(tools, dict) and tools:
        tools_enabled = sorted(tools.keys())
    reasoning = spec.get("reasoning") or spec.get("reasoning_effort") or ""
    if reasoning not in ("none", "minimal", "low", "medium", "high", "xhigh", "max"):
        reasoning = ""
    engagement = spec.get("engagement") or "invoked"
    if engagement not in ("invoked", "relevant", "engaged"):
        engagement = "invoked"
    isolation = spec.get("isolation") or "host"
    if isolation not in ("host", "sandbox"):
        isolation = "host"
    max_turns = spec.get("maxTurns") if spec.get("maxTurns") is not None else spec.get("max_turns")
    if isinstance(max_turns, int) and max_turns <= 0:
        max_turns = None
    v4 = {
        "models": models,
        "reasoning_effort": reasoning or "medium",
        "max_turns": max_turns if isinstance(max_turns, int) else None,
        "cwd": spec.get("cwd") or None,
        "env": spec.get("env") if isinstance(spec.get("env"), dict) else {},
        "secrets": spec.get("secrets") if isinstance(spec.get("secrets"), list) else [],
        "mcp": spec.get("mcp") if isinstance(spec.get("mcp"), list) else [],
        "tools_enabled": tools_enabled,
        "allowlist": spec.get("allowlist") or "",
        "soul": spec.get("soul") or spec.get("system") or soul_fallback,
        "engagement": engagement,
        "accent_color": spec.get("accentColor") or spec.get("accent_color") or None,
        "icon": spec.get("icon") or None,
        "isolation": isolation,
        "sandbox_id": spec.get("sandbox_id") or None,
        "aliases": spec.get("aliases") or "",
    }
    return {"apiVersion": "chat/v1", "kind": "Agent", "metadata": out_meta, "spec": v4}


def parse_project(project, space, repo_paths, workflow_name=None):
    """V3 Project entry (projects.yaml spec.projects[]) -> V4 List document."""
    name = project.get("name") or ""
    wt = project.get("worktree") or None
    wt_out = None
    if isinstance(wt, dict):
        wt_out = {
            "repo_path": repo_paths.get(wt.get("repoId") or wt.get("repo_id") or "", wt.get("repo_path") or ""),
            "branchPattern": wt.get("branchPattern") or "",
            "pathPattern": wt.get("pathPattern") or "",
        }
        if not wt_out["repo_path"]:
            wt_out["repo_path"] = ""
    agents = []
    for p in project.get("participants") or []:
        if isinstance(p, dict) and p.get("kind") == "agent" and p.get("handle"):
            agents.append(p["handle"])
    spec = {
        "agents": agents,
        "routing": project.get("routing") or "everyone",
        "soul_preamble": project.get("soul") or project.get("soulAppendage") or "",
        "workspace_root": project.get("workspaceRoot") or None,
        "worktree": wt_out,
        "workflow": workflow_name,
    }
    if spec["routing"] not in ("everyone", "lead"):
        spec["routing"] = "everyone"
    return {"apiVersion": "chat/v1", "kind": "List", "metadata": {"name": name, "space": space}, "spec": spec}


def parse_stage_edges(to):
    """V3 stage `to:` (string | list of strings/objects) -> V4 edges list."""
    if to is None:
        return []
    items = to if isinstance(to, list) else [to]
    edges = []
    for it in items:
        if isinstance(it, str):
            edges.append({"stage": it})
        elif isinstance(it, dict):
            e = {"stage": it.get("stage") or it.get("name") or ""}
            for k in ("when", "if", "parallel"):
                if it.get(k) not in (None, "", False):
                    e[k] = it[k]
            edges.append(e)
    return [e for e in edges if e.get("stage")]


def parse_stage(name, st, parent_worker=""):
    """One V3 blueprint stage -> V4 stage object."""
    st = st or {}
    out = {"name": name}
    if st.get("description"):
        out["description"] = st["description"]
    agent = st.get("agent") or st.get("worker") or ""
    if agent:
        out["agent"] = agent
    # content: prompt, steps, or nested stages
    if "stages" in st and st.get("stages"):
        nested = st["stages"]
        if isinstance(nested, dict):
            out["stages"] = [parse_stage(str(k), v, agent or parent_worker) for k, v in nested.items()]
        elif isinstance(nested, list):
            out["stages"] = [parse_stage(str(v.get("name") or i), v, agent or parent_worker) for i, v in enumerate(nested) if isinstance(v, dict)]
        if "start" in st:
            out["start"] = st["start"]
    if st.get("prompt") is not None:
        out["prompt"] = st["prompt"]
    elif st.get("steps") is not None:
        out["steps"] = st["steps"]
    edges = parse_stage_edges(st.get("to"))
    if edges:
        out["to"] = edges
    for k in ("eval", "isolate", "params", "env", "budget", "retries", "gates", "start", "secrets"):
        if st.get(k) is not None:
            out[k] = st[k]
    return out


def parse_blueprint(doc, space, fallback_name, repo_paths, repos_yaml):
    """V3 kind Blueprint (factory.yaml) -> V4 kind Workflow document."""
    spec = doc.get("spec") or {}
    bp = doc.get("blueprint") if isinstance(doc.get("blueprint"), dict) else (spec.get("blueprint") if isinstance(spec.get("blueprint"), dict) else None)
    name = doc.get("name") or (doc.get("metadata") or {}).get("name") or fallback_name
    if doc.get("metadata", {}).get("name"):
        name = doc.get("metadata", {}).get("name")
    if not name:
        name = fallback_name
    desc = doc.get("description") or (doc.get("metadata") or {}).get("description") or spec.get("description") or ""
    out_meta = {"name": name, "space": space}
    if desc:
        out_meta["description"] = desc
    out_spec = {}
    if desc:
        out_spec["description"] = desc
    if bp is None:
        # maybe already V4-ish spec with stages
        bp = spec
    # repositories
    repos = doc.get("repositories") or spec.get("repositories") or []
    repo_list = []
    for r in repos if isinstance(repos, list) else []:
        if isinstance(r, str):
            repo_list.append(r)
        elif isinstance(r, dict):
            nm = r.get("path") or r.get("name") or ""
            if nm in repo_paths:
                nm = repo_paths[nm]
            elif r.get("name") and r.get("name") in repos_yaml:
                nm = repos_yaml[r.get("name")]
            repo_list.append(nm)
    if repo_list:
        out_spec["repositories"] = repo_list
    worker = bp.get("worker") or doc.get("workerDefaults", {}).get("worker") or ""
    if worker:
        out_spec["worker"] = worker
    stages = bp.get("stages") or {}
    out_stages = []
    if isinstance(stages, dict):
        out_stages = [parse_stage(str(k), v, worker) for k, v in stages.items()]
    elif isinstance(stages, list):
        out_stages = [parse_stage(str(v.get("name") or i), v, worker) for i, v in enumerate(stages) if isinstance(v, dict)]
    out_spec["stages"] = out_stages
    start = bp.get("start")
    if start is None and out_stages:
        start = {"to": [out_stages[0]["name"]]}
    elif isinstance(start, dict) and "to" in start:
        to = start["to"]
        start = {"to": to if isinstance(to, list) else [to]}
    elif isinstance(start, str):
        start = {"to": [start]}
    if start is not None:
        out_spec["start"] = start
    for k in ("secrets", "env", "params", "repositories"):
        if k in bp and k not in out_spec and bp[k] not in (None, "", [], {}):
            out_spec[k] = bp[k]
    return {"apiVersion": "chat/v1", "kind": "Workflow", "metadata": out_meta, "spec": out_spec}


def parse_judge(path: Path, space: str, slug: str):
    """V3 judges/<slug>/judge.md (frontmatter + rubric body) -> V4 Judge document."""
    text = path.read_text()
    front, body = split_frontmatter(text)
    out_meta = {"name": slug, "space": space}
    fname = front.get("name")
    if isinstance(fname, str) and fname and fname != slug:
        out_meta["displayName"] = fname
    if front.get("description"):
        out_meta["description"] = front["description"]
    spec = {"rubric": body.strip()}
    labels = []
    for l in front.get("labels") or []:
        if isinstance(l, dict):
            item = {"value": l.get("value"), "score": l.get("score", 0)}
            if l.get("description"):
                item["description"] = l["description"]
            labels.append(item)
        else:
            labels.append({"value": l, "score": 0})
    if labels:
        spec["labels"] = labels
    def put(key, val):
        if val is not None:
            spec[key] = val
    put("passingScore", front.get("passingScore"))
    put("samplingRate", front.get("samplingRate"))
    put("scopeMode", front.get("scopeMode"))
    put("workers", front.get("workers"))
    put("agents", front.get("agents"))
    put("stages", front.get("stages"))
    put("model", front.get("model"))
    put("runner", front.get("runner"))
    put("secrets", front.get("secrets"))
    put("mcpServers", front.get("mcpServers"))
    put("selfImprovement", front.get("selfImprovement"))
    put("output", front.get("output"))
    return {"apiVersion": "chat/v1", "kind": "Judge", "metadata": out_meta, "spec": spec}


def convert_yaml(factory: Path, spaces):
    """Write all V4 YAML files under <factory>/spaces/ from the V3 teams folder."""
    # repos: id -> path (from V3 DB, root or legacy-v3) and name -> path (repos.yaml)
    repo_paths = {}
    repos_yaml = {}
    agent_souls = {}
    for db_cand in (factory / "conversations.db", factory / "legacy-v3" / "conversations.db",
                    factory.parent / (factory.name + ".v3-legacy") / "conversations.db"):
        if db_cand.exists():
            try:
                cn = sqlite3.connect(f"file:{db_cand}?mode=ro", uri=True)
                for rid, rpath in cn.execute("select id, path from repos"):
                    repo_paths[str(rid)] = rpath or ""
                # latest non-empty per-agent system prompt seen in V3 participants -> V4 agent soul
                for handle, sp, _ts in cn.execute(
                    "select p.handle, p.system_prompt, c.created_at from participants p join conversation c on c.id = p.conversation_id "
                    "where p.kind = 'agent' and length(coalesce(p.system_prompt, '')) > 0 order by c.created_at desc"):
                    if handle not in agent_souls:
                        agent_souls[handle] = sp
                cn.close()
            except Exception:
                pass
            break
    spaces_root = factory / "spaces"
    for (team, activity), info in spaces.items():
        space = f"{team}/{activity}"
        src = factory / "teams" / team / activity
        out_space = {"apiVersion": "chat/v1", "kind": "Space",
                     "metadata": {"name": activity, "team": team},
                     "spec": {"members": info.get("members") or []}}
        write_yaml(spaces_root / team / f"{activity}.yaml", out_space)

        # repos.yaml
        repos_doc = read_yaml(src / "repos.yaml") or {}
        for r in ((repos_doc.get("spec") or {}).get("repositories") or []):
            if isinstance(r, dict) and r.get("name") and r.get("path"):
                repos_yaml[r["name"]] = r["path"]

        # agents
        workers_dir = src / "workers"
        agent_count = 0
        if workers_dir.is_dir():
            for f in sorted(workers_dir.glob("*.yaml")):
                doc = read_yaml(f)
                if not isinstance(doc, dict):
                    continue
                agent = parse_worker(doc, space, f.stem, agent_souls.get(f.stem, ""))
                write_yaml(spaces_root / team / activity / "agents" / f"{agent['metadata']['name']}.yaml", agent)
                agent_count += 1

        # workflows from factory.yaml (kind Blueprint)
        workflow_names = []
        for f in sorted(src.glob("factory.yaml")):
            doc = read_yaml(f)
            if isinstance(doc, dict):
                wf = parse_blueprint(doc, space, f.stem, repo_paths, repos_yaml)
                write_yaml(spaces_root / team / activity / "workflows" / f"{wf['metadata']['name']}.yaml", wf)
                workflow_names.append(wf["metadata"]["name"])
        # other workflow yaml files in the space folder (kind Blueprint/Workflow)
        for f in sorted(src.glob("*.yaml")):
            if f.name in ("factory.yaml", "projects.yaml", "repos.yaml", "mcp.yaml", "automations.yaml"):
                continue
            doc = read_yaml(f)
            if isinstance(doc, dict) and doc.get("kind") in ("Blueprint", "Workflow"):
                wf = parse_blueprint(doc, space, f.stem, repo_paths, repos_yaml)
                write_yaml(spaces_root / team / activity / "workflows" / f"{wf['metadata']['name']}.yaml", wf)
                workflow_names.append(wf["metadata"]["name"])

        # lists from projects.yaml
        proj_doc = read_yaml(src / "projects.yaml") or {}
        projects = ((proj_doc.get("spec") or {}).get("projects") or [])
        default_wf = workflow_names[0] if len(workflow_names) == 1 else None
        for p in projects:
            if not isinstance(p, dict):
                continue
            lst = parse_project(p, space, repo_paths, default_wf)
            write_yaml(spaces_root / team / activity / "lists" / f"{lst['metadata']['name']}.yaml", lst)

        # judges
        judges_dir = src / "judges"
        judge_count = 0
        if judges_dir.is_dir():
            for f in sorted(judges_dir.glob("*/judge.md")):
                slug = f.parent.name
                jdoc = parse_judge(f, space, slug)
                write_yaml(spaces_root / team / activity / "judges" / f"{slug}.yaml", jdoc)
                judge_count += 1
            for f in sorted(judges_dir.glob("*.md")):
                if f.name == "judge.md":
                    continue
                slug = f.stem
                jdoc = parse_judge(f, space, slug)
                write_yaml(spaces_root / team / activity / "judges" / f"{slug}.yaml", jdoc)
                judge_count += 1

        # benchmarks
        bench_dir = src / "benchmarks"
        bench_count = 0
        if bench_dir.is_dir():
            for f in sorted(bench_dir.glob("*.yaml")):
                doc = read_yaml(f)
                if not isinstance(doc, dict):
                    continue
                meta = doc.get("metadata") or {}
                slug = f.stem
                out_meta = {"name": slug, "space": space}
                if meta.get("name") and meta.get("name") != slug:
                    out_meta["displayName"] = meta.get("name")
                if meta.get("description"):
                    out_meta["description"] = meta["description"]
                mspec = doc.get("spec") or {}
                spec = {}
                if mspec.get("blueprint") is not None:
                    spec["blueprint"] = mspec["blueprint"]
                if mspec.get("benchmarks") is not None:
                    spec["benchmarks"] = mspec["benchmarks"]
                if mspec.get("exercises") is not None:
                    spec["exercises"] = mspec["exercises"]
                if mspec.get("judges") is not None:
                    spec["judges"] = mspec["judges"]
                if mspec.get("trials") is not None:
                    spec["trials"] = mspec["trials"]
                write_yaml(spaces_root / team / activity / "benchmarks" / f"{slug}.yaml",
                           {"apiVersion": "chat/v1", "kind": "Benchmark", "metadata": out_meta, "spec": spec})
                bench_count += 1

        # exercises
        ex_dir = src / "exercises"
        ex_count = 0
        if ex_dir.is_dir():
            for f in sorted(ex_dir.glob("*.yaml")):
                doc = read_yaml(f)
                if not isinstance(doc, dict):
                    continue
                meta = doc.get("metadata") or {}
                slug = f.stem
                out_meta = {"name": slug, "space": space}
                if meta.get("name") and meta.get("name") != slug:
                    out_meta["displayName"] = meta.get("name")
                if meta.get("description"):
                    out_meta["description"] = meta["description"]
                mspec = doc.get("spec") or {}
                spec = {"prompt": mspec.get("prompt") or ""}
                write_yaml(spaces_root / team / activity / "exercises" / f"{slug}.yaml",
                           {"apiVersion": "chat/v1", "kind": "Exercise", "metadata": out_meta, "spec": spec})
                ex_count += 1

        print(f"  yaml {space}: {agent_count} agents, {len(projects)} lists, {len(workflow_names)} workflows, "
              f"{judge_count} judges, {bench_count} benchmarks, {ex_count} exercises")
    return repos_yaml


# ── SQLite: V3 conversations.db -> V4 app.db ─────────────────────────────────────────────────────

def cols(con, table):
    return [r[1] for r in con.execute(f'PRAGMA table_info("{table}")')]


def pick(row, name, default=None):
    return row[name] if name in row.keys() else default


def convert_db(factory: Path, spaces: dict, old_path: Path, new_path: Path):
    old = sqlite3.connect(f"file:{old_path}?mode=ro", uri=True)
    old.row_factory = sqlite3.Row

    def q(sql, args=()):
        return old.execute(sql, args).fetchall()

    def q1(sql, args=()):
        return old.execute(sql, args).fetchone()

    new = sqlite3.connect(str(new_path))
    new.execute("PRAGMA foreign_keys=ON")

    def ins(table, row):
        keys = list(row.keys())
        sql = 'INSERT INTO "%s" (%s) VALUES (%s)' % (table, ",".join('"%s"' % k for k in keys), ",".join("?" for _ in keys))
        cur = new.execute(sql, [row[k] for k in keys])
        return cur.lastrowid

    now_ms = int(time.time() * 1000)
    stats = {}

    # ----- scope: factories -> space + workflow name; repos; aliases
    known_spaces = {f"{t}/{a}": (t, a) for (t, a) in spaces.keys()}
    repo_by_id = {r["id"]: r["path"] for r in q("select * from repos")}
    repo_by_name = {r["name"]: r["path"] for r in q("select * from repos")}
    factory_info = {}
    for f in q("select * from factories"):
        space = None
        m = re.search(r"/teams/([^/]+)/([^/]+)(?:/|$)", f["source_path"] or "")
        if m and (m.group(1), m.group(2)) in spaces:
            space = f"{m.group(1)}/{m.group(2)}"
        else:
            for key in ((f["team_id"], f["name"]), (f["team_id"], f["slug"])):
                if key in spaces:
                    space = f"{key[0]}/{key[1]}"
                    break
        if space:
            factory_info[f["id"]] = (space, f["slug"] or f["name"])
    alias = {r["old_id"]: r["new_id"] for r in q("select * from session_id_alias")}

    # default repo per space (repos table rows match team/activity)
    space_repo = {}
    for r in q("select * from repos"):
        key = f"{r['team']}/{r['activity']}"
        if key in known_spaces and key not in space_repo:
            space_repo[key] = r["path"] or r["name"]

    def space_members(space):
        t, a = known_spaces[space]
        return spaces[(t, a)].get("members") or []

    def default_user(space):
        names = [m["user"] for m in space_members(space) if m.get("user")]
        for m in space_members(space):
            if (m.get("role") or "").lower() == "admin" and m.get("user"):
                return m["user"]
        for n in names:
            if n.lower() == "mike":
                return n
        return names[0] if names else "Mike"

    # ----- chats from conversation
    runs_all = q("select * from runs order by id")
    runs_in = [r for r in runs_all if r["factory_id"] in factory_info]
    run_by_id = {r["id"]: r for r in runs_in}
    run_map = {r["id"]: r["id"] for r in runs_in}
    run_user = {r["id"]: (r["created_by"] or None) for r in runs_in}

    convs = q("select * from conversation order by created_at, ordinal, id")
    included = []
    for c in convs:
        team, act = c["team"], c["activity"]
        space = f"{team}/{act}" if team and act else None
        if space not in known_spaces:
            sf = q1("select factory_id from session_factory where session_id = ?", (c["id"],))
            if sf and sf["factory_id"] in factory_info:
                space = factory_info[sf["factory_id"]][0]
        if space in known_spaces:
            included.append((c, space))
    chat_map = {c["id"]: i + 1 for i, (c, _) in enumerate(included)}
    chat_space = {chat_map[c["id"]]: space for c, space in included}
    chat_old = {i + 1: c for i, (c, _) in enumerate(included)}

    def resolve_chat(old_id):
        if old_id is None:
            return None
        x = str(old_id)
        if not x:
            return None
        for _ in range(8):
            if x in chat_map:
                return chat_map[x]
            if x not in alias:
                break
            x = alias[x]
        return chat_map.get(x)

    # which user owns a session (for the generic V3 'user' participant)
    session_owner = {}
    for r in runs_in:
        if r["session_id"]:
            session_owner[r["session_id"]] = r["created_by"] or None
        for rs in q("select session_id from run_stages where run_id = ?", (r["id"],)):
            if rs["session_id"] and rs["session_id"] not in session_owner:
                session_owner[rs["session_id"]] = r["created_by"] or None
        for rt in q("select session_id from run_tasks where run_id = ?", (r["id"],)):
            if rt["session_id"] and rt["session_id"] not in session_owner:
                session_owner[rt["session_id"]] = r["created_by"] or None

    def user_for(conv_id, space):
        cand = session_owner.get(conv_id)
        names = [m["user"] for m in space_members(space) if m.get("user")]
        # V3 wrote generic placeholders for the local user; map them to the space's real admin.
        generic = ("owner", "user", "you", "me", "")
        if cand and cand.lower() not in generic and (not names or any(n.lower() == cand.lower() for n in names)):
            return cand
        return default_user(space)

    # chat rows (current_event_id filled after events)
    for new_id in range(1, len(included) + 1):
        c = chat_old[new_id]
        space = chat_space[new_id]
        wt = json_load(c["worktree"], {})
        repo_path = (wt.get("repoPath") or wt.get("repo_path") or space_repo.get(space) or None) if isinstance(wt, dict) else space_repo.get(space)
        worktree_path = (wt.get("path") or None) if isinstance(wt, dict) else None
        has_assistant = q1("select 1 from nodes where conversation_id = ? and kind = 'context_window' and role = 'assistant' limit 1", (c["id"],))
        status = c["status"] or "ready"
        if status == "error":
            state = "failure"
        elif has_assistant:
            state = "success"
        else:
            state = "idle"
        owner = user_for(c["id"], space) or None
        ph = json_load(c["phrases"] if "phrases" in c.keys() else None, [])
        phrases = [str(x).strip() for x in ph if isinstance(x, str) and str(x).strip()] if isinstance(ph, list) else []
        ins("chats", {
            "id": new_id, "space": space, "task_id": None, "repo_path": repo_path,
            "worktree_path": worktree_path, "title": c["title"] or "", "state": state,
            "created_by": owner, "summary": "", "phrases": json.dumps(phrases, ensure_ascii=False),
            "created_at": iso_ms(c["created_at"], now_ms),
            "updated_at": iso_ms(c["updated_at"], iso_ms(c["created_at"], now_ms)),
            "archived_at": None, "current_event_id": None,
        })
    stats["chats"] = len(included)

    # ----- chat_participants (map old participant ids -> new ids)
    part_map = {}
    seat_used = {}
    user_used = {}
    agent_used = {}
    part_rows = q("select * from participants order by conversation_id, seat, id")
    for p in part_rows:
        new_chat = chat_map.get(p["conversation_id"])
        if new_chat is None:
            continue
        space = chat_space[new_chat]
        if p["kind"] == "user":
            username = user_for(p["conversation_id"], space)
            agent = None
            key = (new_chat, username.lower())
            if key in user_used:
                continue
            user_used[key] = True
        else:
            username = None
            agent = p["agent_name"] or p["handle"] or "agent"
            key = (new_chat, agent.lower())
            if key in agent_used:
                continue
            agent_used[key] = True
        seat = int(p["seat"] or 0)
        used = seat_used.setdefault(new_chat, set())
        while seat in used:
            seat += 1
        used.add(seat)
        nid = ins("chat_participants", {"chat_id": new_chat, "username": username, "agent": agent, "seat": seat})
        part_map[p["id"]] = nid
    stats["chat_participants"] = len(part_map)

    # ----- chat_events from nodes
    node_cols = cols(old, "nodes")
    nodes = q("select * from nodes")
    nodes_in = [n for n in nodes if n["conversation_id"] in chat_map]
    nodes_in.sort(key=lambda n: (chat_map[n["conversation_id"]], n["seq"], n["id"]))
    cursor_tips = {}
    for cur in q("select conversation_id, event_id, participant_id, updated_at from cursor order by updated_at"):
        if cur["event_id"] and cur["conversation_id"] in chat_map:
            if cur["conversation_id"] not in cursor_tips or cur["participant_id"] == 0:
                cursor_tips[cur["conversation_id"]] = cur["event_id"]

    old_to_new = {}     # kept node id -> new event id
    resolved = {}       # any node id -> new event id of nearest kept ancestor
    last_event = {}     # chat_id -> last new event id
    next_event_id = 1
    pending = {}        # chat_id -> (input, output, duration_ms) from gen_info
    insert_pending = []

    def ev_text(node):
        return node["content"] or ""

    for n in nodes_in:
        chat_id = chat_map[n["conversation_id"]]
        kind = n["kind"]
        parent_old = n["parent_id"]
        parent_new = resolved.get(parent_old) if parent_old else None
        if kind == "gen_info":
            p = json_load(n["payload"], {})
            pt = pick(n, "gen_prompt_tokens") or p.get("prompt_tokens") or 0
            ct = pick(n, "gen_completion_tokens") or p.get("completion_tokens") or 0
            dur = pick(n, "gen_duration_ms") or p.get("duration_ms") or None
            pending[chat_id] = (int(pt or 0), int(ct or 0), int(round(dur)) if dur else None)
            resolved[n["id"]] = parent_new
            continue
        content = ev_text(n)
        payload = json_load(n["payload"], {})
        if not isinstance(payload, dict):
            payload = {"value": payload}
        payload = dict(payload)
        role = n["role"] or ""
        summary = ""
        error = False
        tool_name = pick(n, "tool_name")
        tool_call_id = pick(n, "tool_call_id")
        tool_ok = None
        denied = bool(pick(n, "denied") or 0)
        in_tok = 0
        out_tok = 0
        dur = None
        extra_visible = True
        meta = json_load(pick(n, "meta"), {})
        if kind == "context_window":
            if role == "assistant":
                k4 = "assistant"
            elif role == "user":
                k4 = "user"
            else:
                k4 = "internal"
            if content and not payload.get("content"):
                payload["content"] = content
            if role and not payload.get("role"):
                payload["role"] = role
            if k4 == "assistant" and chat_id in pending:
                in_tok, out_tok, dur = pending.pop(chat_id)
        elif kind == "reasoning":
            k4 = "thought"
            text = content or payload.get("text") or payload.get("content") or ""
            if text:
                payload["content"] = text
        elif kind == "system":
            k4 = "system"
            if content and not payload.get("content"):
                payload["content"] = content
        elif kind == "tool_call":
            k4 = "tool_call"
            tool_name = tool_name or payload.get("name")
            tool_call_id = tool_call_id or payload.get("id")
            if chat_id in pending:
                in_tok, out_tok, dur = pending.pop(chat_id)
        elif kind == "tool_result":
            k4 = "tool_result"
            text = content or payload.get("text") or payload.get("content") or ""
            if text:
                payload["content"] = text
            tool_name = tool_name or payload.get("name")
            tool_call_id = tool_call_id or payload.get("tool_call_id")
            if pick(n, "ok") is not None:
                tool_ok = 1 if pick(n, "ok") else 0
        elif kind == "error":
            k4 = "internal"
            error = True
            msg = content or payload.get("message") or "error"
            payload["content"] = msg
            summary = msg
        elif kind == "session":
            k4 = "internal"
            sk = payload.get("kind") or "event"
            if sk == "created":
                s = "session created" + (f" ({payload.get('agent')})" if payload.get("agent") else "")
            elif sk == "turn_complete":
                s = "turn complete" + (f" #{payload.get('turn')}" if payload.get("turn") is not None else "")
            else:
                s = f"session {sk}"
            summary = s
            payload.setdefault("content", s)
        elif kind == "agent_prompt":
            k4 = "internal"
            handle = meta.get("handle") if isinstance(meta, dict) else ""
            s = f"prompt sent to {handle}" if handle else "agent prompt"
            summary = s
            if content and not payload.get("content"):
                payload["content"] = content
        elif kind == "approval":
            k4 = "internal"
            s = f"approval {payload.get('status') or ''}: {payload.get('name') or ''}".strip()
            summary = s
            payload.setdefault("content", s)
        elif kind == "stopped":
            k4 = "internal"
            s = f"stopped ({payload.get('reason') or 'user'})"
            summary = s
            payload.setdefault("content", s)
        else:
            k4 = "internal"
            s = content or kind
            summary = s
            payload.setdefault("content", s)
        new_id = next_event_id
        next_event_id += 1
        old_to_new[n["id"]] = new_id
        resolved[n["id"]] = new_id
        last_event[chat_id] = new_id
        occurred = iso_ms(pick(n, "ts"), iso_ms(pick(n, "created_at"), now_ms))
        row = {
            "id": new_id, "chat_id": chat_id, "parent_id": parent_new,
            "participant_id": part_map.get(pick(n, "participant_id")),
            "kind": k4, "payload": json.dumps(payload, ensure_ascii=False),
            "summary": summary, "tool_name": tool_name, "tool_call_id": tool_call_id,
            "tool_ok": tool_ok, "denied": 1 if denied else 0, "error": 1 if error else 0,
            "input_tokens": in_tok, "cached_tokens": 0, "output_tokens": out_tok,
            "duration_ms": dur, "visible": 1 if (pick(n, "visible") if pick(n, "visible") is not None else 1) else 0,
            "occurred_at": occurred,
        }
        insert_pending.append(row)
        if len(insert_pending) >= 1000:
            new.executemany('INSERT INTO chat_events (id, chat_id, parent_id, participant_id, kind, payload, summary, tool_name, tool_call_id, tool_ok, denied, error, input_tokens, cached_tokens, output_tokens, duration_ms, visible, occurred_at) VALUES (?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?)',
                            [[r[k] for k in ("id","chat_id","parent_id","participant_id","kind","payload","summary","tool_name","tool_call_id","tool_ok","denied","error","input_tokens","cached_tokens","output_tokens","duration_ms","visible","occurred_at")] for r in insert_pending])
            insert_pending = []
    if insert_pending:
        new.executemany('INSERT INTO chat_events (id, chat_id, parent_id, participant_id, kind, payload, summary, tool_name, tool_call_id, tool_ok, denied, error, input_tokens, cached_tokens, output_tokens, duration_ms, visible, occurred_at) VALUES (?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?)',
                        [[r[k] for k in ("id","chat_id","parent_id","participant_id","kind","payload","summary","tool_name","tool_call_id","tool_ok","denied","error","input_tokens","cached_tokens","output_tokens","duration_ms","visible","occurred_at")] for r in insert_pending])
    stats["chat_events"] = next_event_id - 1

    # branch tips: cursor event if it is a kept node of the chat, else the newest kept event
    node_chat = {v: chat_map[n["conversation_id"]] for n in nodes_in if n["id"] in old_to_new for v in [old_to_new[n["id"]]]}
    final_tips = {}
    for conv_id, tip in cursor_tips.items():
        nid = old_to_new.get(tip)
        if nid and node_chat.get(nid) == chat_map[conv_id]:
            final_tips[chat_map[conv_id]] = nid
    for chat_id, nid in last_event.items():
        if chat_id not in final_tips:
            final_tips[chat_id] = nid
    for chat_id, nid in final_tips.items():
        new.execute("UPDATE chats SET current_event_id = ? WHERE id = ?", (nid, chat_id))

    # ----- workflow_runs / stages / tasks / steps / journal
    for r in runs_in:
        space, wf_name = factory_info[r["factory_id"]]
        coord = resolve_chat(r["session_id"]) if r["session_id"] else None
        stages = q("select * from run_stages where run_id = ? order by position, id", (r["id"],))
        # current stage: failed/aborted first, else the last finished stage by ended_at
        cur_path = ""
        bad = [s for s in stages if s["state"] in ("failure", "aborted") and s["state"] != "skipped"]
        if bad:
            cur_path = bad[0]["name"]
        else:
            done = [s for s in stages if s["ended_at"]]
            if done:
                cur_path = max(done, key=lambda s: iso_ms(s["ended_at"], 0) or 0)["name"]
        pr_id = r["pr_id"] if (r["pr_id"] in {p["id"] for p in q("select id from prs")}) else None
        repo_path = repo_by_id.get(r["repo_id"]) if r["repo_id"] else space_repo.get(space)
        wt_path = None
        if coord:
            oc = chat_old[coord]
            wtj = json_load(oc["worktree"], {})
            if isinstance(wtj, dict):
                wt_path = wtj.get("path") or None
        trig = r["trigger_source"] or "manual"
        trig = {"cron": "automation", "webhook": "hook"}.get(trig, trig if trig in ("manual", "automation", "hook", "agent", "event") else "manual")
        ins("workflow_runs", {
            "id": r["id"], "space": space, "workflow": wf_name, "source_sha": r["definition_sha"] or "",
            "task_id": None, "list": None, "parent_workflow_run_id": None, "coordinator_chat_id": coord,
            "title": r["title"] or "", "state": r["state"] or "queued", "current_stage_path": cur_path,
            "pull_request_id": pr_id, "dedupe_key": None, "available_at": None, "error": r["error"],
            "started_at": iso_ms(r["started_at"]), "ended_at": iso_ms(r["ended_at"]),
            "created_at": iso_ms(r["created_at"], now_ms), "updated_at": iso_ms(r["updated_at"], now_ms),
            "params": json_text(r["env"], "{}"), "trigger_source": trig,
            "automation_run_id": None, "hooks_received_id": None,
            "repo_path": repo_path, "worktree_path": wt_path,
            "created_by": (user_for(r["session_id"], space) if r["session_id"] else default_user(space)), "created_by_agent": None,
        })
        stage_map = {}
        for s in stages:
            started = iso_ms(s["started_at"])
            ended = iso_ms(s["ended_at"])
            elapsed = max(0, ended - started) if (ended and started) else 0
            ins("workflow_stages", {
                "id": s["id"], "workflow_run_id": r["id"], "parent_stage_id": None,
                "name": s["name"], "display_name": s["name"], "stage_path": s["name"],
                "position": int(s["position"] or 0), "state": s["state"] or "pending",
                "eval": "agentic", "isolate": "sandbox",
                "chat_id": resolve_chat(s["session_id"]) if s["session_id"] else None,
                "error": s["error"], "started_at": started, "ended_at": ended,
                "last_elapsed_ms": elapsed,
                "created_at": iso_ms(s["created_at"], now_ms), "updated_at": iso_ms(s["updated_at"], now_ms),
            })
            stage_map[s["name"]] = s["id"]
        # visits
        tasks = q("select * from run_tasks where run_id = ? order by id", (r["id"],))
        step_id = None
        step_pos = {}
        for t in tasks:
            sid_map = resolve_chat(t["session_id"]) if t["session_id"] else None
            st_id = stage_map.get(t["stage_path"])
            ins("workflow_tasks", {
                "id": t["id"], "workflow_run_id": r["id"], "stage_id": st_id,
                "stage_path": t["stage_path"], "from_stage_path": "",
                "stage_title": t["stage_title"] or t["stage_path"] or "",
                "agent": t["worker"] or None, "prompt": t["prompt"] or "",
                "chat_id": sid_map,
                "state": {"idle": "idle", "running": "running", "success": "success", "failure": "failure", "fail": "failure", "cancelled": "cancelled"}.get(t["state"] or "idle", "idle"),
                "error": t["error"],
                "started_at": iso_ms(t["started_at"]), "ended_at": iso_ms(t["ended_at"]),
                "created_at": iso_ms(t["created_at"], now_ms),
                "updated_at": iso_ms(t["ended_at"], iso_ms(t["created_at"], now_ms)),
            })
            if st_id is not None:
                pos = step_pos.get(st_id, 0)
                step_pos[st_id] = pos + 1
                state4 = {"idle": "waiting", "running": "running", "success": "success", "failure": "failure", "fail": "failure", "cancelled": "aborted"}.get(t["state"] or "idle", "waiting")
                step_id = ins("workflow_steps", {
                    "workflow_run_id": r["id"], "stage_id": st_id, "position": pos,
                    "kind": "agent", "text": t["prompt"] or "", "agent": t["worker"] or None,
                    "model": "", "budget_ms": 0, "state": state4, "due_at": None,
                    "chat_id": sid_map, "output": "", "error": t["error"],
                    "started_at": iso_ms(t["started_at"]), "ended_at": iso_ms(t["ended_at"]),
                    "created_at": iso_ms(t["created_at"], now_ms),
                    "updated_at": iso_ms(t["ended_at"], iso_ms(t["created_at"], now_ms)),
                })
        # a stage with a chat but without a visit still gets one agent step
        for s in stages:
            if s["session_id"] and not any(t["stage_path"] == s["name"] for t in tasks):
                state4 = {"pending": "waiting", "running": "running", "success": "success", "failure": "failure", "aborted": "aborted", "skipped": "skipped"}.get(s["state"] or "pending", "waiting")
                pos = step_pos.get(s["id"], 0)
                step_pos[s["id"]] = pos + 1
                ins("workflow_steps", {
                    "workflow_run_id": r["id"], "stage_id": s["id"], "position": pos,
                    "kind": "agent", "text": "", "agent": None, "model": "", "budget_ms": 0,
                    "state": state4, "due_at": None, "chat_id": resolve_chat(s["session_id"]),
                    "output": "", "error": s["error"], "started_at": iso_ms(s["started_at"]),
                    "ended_at": iso_ms(s["ended_at"]), "created_at": iso_ms(s["created_at"], now_ms),
                    "updated_at": iso_ms(s["updated_at"], now_ms),
                })
        for j in q("select * from journal_entries where run_id = ? order by id", (r["id"],)):
            k3 = j["kind"] or "note"
            k4 = {"qa": "note"}.get(k3, k3)
            if k4 not in ("stage_start", "stage_end", "step_start", "step_end", "task_start", "task_end", "artifact", "note", "error", "tool", "llm"):
                k4 = "note"
            lvl = j["level"] or "info"
            if lvl not in ("debug", "info", "warn", "error"):
                lvl = "info"
            ins("workflow_journal_entries", {
                "id": j["id"], "workflow_run_id": r["id"],
                "stage_id": stage_map.get(j["stage_name"]) if j["stage_name"] else None,
                "step_id": None, "task_id": None, "chat_id": None,
                "kind": k4, "level": lvl, "message": j["message"] or "",
                "payload": json_text(j["data"], "{}"),
                "created_at": iso_ms(j["created_at"], now_ms),
            })
    stats["workflow_runs"] = len(runs_in)

    # ----- pull_requests + reviews/events in the JSON document
    pr_ids = set()
    for p in q("select * from prs"):
        repo_path = repo_by_id.get(p["repo_id"])
        space = None
        for sp, rp in space_repo.items():
            if rp == repo_path:
                space = sp
                break
        if space is None:
            continue
        pr_ids.add(p["id"])
        evs = []
        for e in q("select * from pr_events where pr_id = ? order by id", (p["id"],)):
            evs.append({"kind": e["kind"], "actor": {"kind": "user", "username": e["actor"] or ""},
                        "detail": e["detail"] or "", "created_at": iso_ms(e["created_at"], now_ms)})
        revs = []
        for rv in q("select * from reviews where pr_id = ? order by id", (p["id"],)):
            revs.append({"reviewer": {"kind": "user", "username": rv["reviewer"] or ""},
                         "decision": rv["decision"], "comment": rv["comment"] or "",
                         "created_at": iso_ms(rv["created_at"], now_ms)})
        doc = {
            "source_branch": p["source_branch"], "target_branch": p["target_branch"],
            "title": p["title"] or "", "state": p["state"] or "open",
            "description": p["description"] or "", "merged_by": p["merged_by"] or None,
            "merge_commit": p["merge_commit"] or None,
            "merged_at": iso_ms(p["updated_at"], now_ms) if p["state"] == "merged" else None,
            "events": evs, "reviews": revs,
        }
        ins("pull_requests", {
            "id": p["id"], "space": space, "repo_path": repo_path, "number": int(p["number"]),
            "source_branch": p["source_branch"], "target_branch": p["target_branch"],
            "title": p["title"] or "", "state": p["state"] or "open",
            "created_at": iso_ms(p["created_at"], now_ms), "updated_at": iso_ms(p["updated_at"], now_ms),
            "document": json.dumps(doc, ensure_ascii=False),
        })
    stats["pull_requests"] = len(pr_ids)

    # ----- artifacts (V3 artifacts + PR attachments)
    art_count = 0
    art_ids_by_pr = {}
    for a in q("select * from artifacts order by id"):
        if a["owner_kind"] == "session":
            chat_id = resolve_chat(a["owner_id"])
            if chat_id is None:
                continue
            space = chat_space[chat_id]
            run_id = None
        else:
            try:
                run_id = int(a["owner_id"])
            except Exception:
                run_id = None
            if run_id not in run_map:
                continue
            space = factory_info[run_by_id[run_id]["factory_id"]][0]
            chat_id = None
        storage = a["path"] or ""
        if (factory / "artifacts" / storage).exists():
            storage = f"artifacts/{storage}"
        kind = a["kind"] or "file"
        if kind not in ("file", "image", "video", "audio", "link"):
            kind = "file"
        ins("artifacts", {
            "id": a["id"], "space": space, "task_id": None, "chat_id": chat_id,
            "workflow_run_id": run_id, "workflow_stage_id": None,
            "pull_request_id": None, "kind": kind, "name": a["name"] or "",
            "mime_type": a["mime"] or "", "size_bytes": int(a["size"] or 0),
            "storage_path": storage or None, "sha256": None, "source": a["source"] or "",
            "external_url": None, "created_at": iso_ms(a["created_at"], now_ms),
            "updated_at": iso_ms(a["created_at"], now_ms),
        })
        art_count += 1
    art_id = 20000
    for pa in q("select * from pr_attachments order by id"):
        if pa["pr_id"] not in pr_ids:
            continue
        space = "home/games"
        for p in q("select repo_id from prs where id = ?", (pa["pr_id"],)):
            rp = repo_by_id.get(p["repo_id"])
            for sp, path in space_repo.items():
                if path == rp:
                    space = sp
        p = pa["path"] or ""
        fpath = Path(p)
        if fpath.exists():
            try:
                rel = fpath.resolve().relative_to(factory.resolve())
                storage = str(rel)
            except Exception:
                storage = p
        else:
            # try the factory's own vcs/attachments/<pr_id>/<name>
            cand = factory / "vcs" / "attachments" / str(pa["pr_id"]) / (pa["name"] or "")
            storage = str(cand.relative_to(factory)) if cand.exists() else p
        mime = pa["mime"] or ""
        kind = "file"
        if mime.startswith("video/"):
            kind = "video"
        elif mime.startswith("image/"):
            kind = "image"
        elif mime.startswith("audio/"):
            kind = "audio"
        ins("artifacts", {
            "id": art_id, "space": space, "task_id": None, "chat_id": None,
            "workflow_run_id": None, "workflow_stage_id": None,
            "pull_request_id": pa["pr_id"], "kind": kind, "name": pa["name"] or "",
            "mime_type": mime, "size_bytes": int(pa["size"] or 0), "storage_path": storage,
            "sha256": None, "source": "pr_attachment", "external_url": None,
            "created_at": iso_ms(pa["created_at"], now_ms), "updated_at": iso_ms(pa["created_at"], now_ms),
        })
        art_id += 1
        art_count += 1
    stats["artifacts"] = art_count

    # ----- judgements
    judge_pass = {}
    judge_labels = {}
    for (team, activity) in spaces.keys():
        jdir = factory / "teams" / team / activity / "judges"
        if jdir.is_dir():
            for f in jdir.glob("*/judge.md"):
                fr, _ = split_frontmatter(f.read_text())
                judge_pass[f.parent.name] = fr.get("passingScore", 0)
                judge_labels[f.parent.name] = fr.get("labels") or []
    j_count = 0
    for j in q("select * from judgements order by id"):
        if j["factory_id"] not in factory_info:
            continue
        space, wf_name = factory_info[j["factory_id"]]
        src = resolve_chat(j["source_session"])
        if src is None:
            continue
        jud = resolve_chat(j["judging_session"]) if j["judging_session"] else None
        ins("judgements", {
            "id": j["id"], "space": space, "kind": "judge", "workflow": wf_name,
            "workflow_run_id": None, "source_chat_id": src, "judging_chat_id": jud,
            "benchmark_trial_id": None, "judge": j["judge_slug"] or "",
            "passing_score": float(judge_pass.get(j["judge_slug"], 0) or 0),
            "labels": json.dumps(judge_labels.get(j["judge_slug"], []), ensure_ascii=False),
            "failing": "[]", "state": "success", "error": None,
            "result": j["result"] or "", "score": float(j["score"] or 0),
            "classification": j["classification"] or "", "passed": 1 if j["passed"] else 0,
            "cost_usd": float(j["cost_usd"] or 0), "duration_ms": int(j["duration_ms"] or 0),
            "created_at": iso_ms(j["created_at"], now_ms), "updated_at": iso_ms(j["created_at"], now_ms),
            "ended_at": iso_ms(j["created_at"], now_ms),
        })
        j_count += 1
    stats["judgements"] = j_count

    # ----- benchmark_runs + trials
    br_map = {}
    br_count = 0
    for br in q("select * from benchmark_runs order by started_at, id"):
        if br["factory_id"] not in factory_info:
            continue
        space, wf_name = factory_info[br["factory_id"]]
        br_count += 1
        new_id = br_count
        br_map[br["id"]] = new_id
        trials = q("select * from benchmark_trials where run_id = ? order by id", (br["id"],))
        # configs: V3 list of model/name strings (or dicts); enrich with trial worker/model
        old_cfg = json_load(br["configs"], [])
        cfgs = []
        if isinstance(old_cfg, list):
            for c in old_cfg:
                if isinstance(c, dict):
                    cfgs.append({"name": c.get("name") or c.get("config") or "", "agent": c.get("worker") or "", "model": c.get("model") or ""})
                elif isinstance(c, str):
                    model = c
                    agent = ""
                    for t in trials:
                        if t["config_name"] == c or t["model"] == c:
                            model = t["model"] or c
                            agent = t["worker"] or ""
                            break
                    cfgs.append({"name": c, "agent": agent, "model": model})
        started = iso_ms(br["started_at"], now_ms)
        finished = iso_ms(br["finished_at"], started)
        ins("benchmark_runs", {
            "id": new_id, "space": space, "workflow": wf_name, "name": "",
            "suite": br["suite_slug"] or "", "state": br["state"] or "running",
            "configs": json.dumps(cfgs, ensure_ascii=False), "judges": "[]",
            "tasks_count": int(br["tasks_count"] or 0), "summary": br["summary"] or "",
            "definition_sha": br["definition_sha"] or "", "created_by": None,
            "started_at": started, "finished_at": finished,
            "created_at": started, "updated_at": finished or started,
        })
        attempt = {}
        for t in trials:
            key = (br["id"], t["config_name"], t["exercise"])
            attempt[key] = attempt.get(key, 0) + 1
            chat_id = resolve_chat(t["session_id"]) if t["session_id"] else None
            c_at = iso_ms(t["created_at"], now_ms)
            u_at = iso_ms(t["updated_at"], c_at)
            ins("benchmark_trials", {
                "id": t["id"], "benchmark_run_id": new_id,
                "config_name": t["config_name"] or "", "agent": t["worker"] or None,
                "model": t["model"] or "", "exercise": t["exercise"] or "",
                "attempt": attempt[key], "chat_id": chat_id, "state": t["state"] or "queued",
                "scores": json_text(t["scores"], "{}"),
                "cost_usd": float(t["cost_usd"] or 0), "duration_ms": int(t["duration_ms"] or 0),
                "input_tokens": int(t["input_tokens"] or 0), "cached_tokens": int(t["cached_tokens"] or 0),
                "output_tokens": int(t["output_tokens"] or 0), "tool_calls": int(t["tool_calls"] or 0),
                "error": t["error"] if t["error"] else None,
                "created_at": c_at, "started_at": c_at, "ended_at": u_at, "updated_at": u_at,
            })
    stats["benchmark_runs"] = br_count

    # ----- suggestions
    s_count = 0
    for s in q("select * from improvement_suggestions order by created_at"):
        if s["factory_id"] not in factory_info:
            continue
        space, wf_name = factory_info[s["factory_id"]]
        src = resolve_chat(s["run_session"]) if s["run_session"] else None
        status = s["status"] or "review"
        if status not in ("review", "approved", "rejected"):
            status = "review"
        ins("suggestions", {
            "space": space, "workflow": wf_name, "judgement_id": None,
            "problem": s["problem"] or "", "solution": s["solution"] or "",
            "source_chat_id": src, "created_by_agent": None, "status": status,
            "created_at": iso_ms(s["created_at"], now_ms), "updated_at": iso_ms(s["created_at"], now_ms),
        })
        s_count += 1
    stats["suggestions"] = s_count

    # ----- notices from asks (only those whose chat session exists)
    n_count = 0
    for a in q("select * from asks order by created_at"):
        chat_id = resolve_chat(a["session_id"])
        if chat_id is None:
            continue
        qs = json_load(a["questions"], [])
        if not isinstance(qs, list):
            qs = []
        first = qs[0].get("question") if qs and isinstance(qs[0], dict) else (qs[0] if qs else "")
        body_parts = []
        for x in qs:
            if isinstance(x, dict):
                body_parts.append(x.get("question") or "")
        title = (first or "Question")[:120]
        ans = None
        if a["answers"]:
            ans_v = json_load(a["answers"], None)
            if ans_v is not None:
                ans = json.dumps(ans_v, ensure_ascii=False)
        status3 = a["status"] or "pending"
        status = {"pending": "pending", "answered": "answered", "dismissed": "dismissed", "expired": "expired"}.get(status3, "pending")
        run_id = a["run_id"] if (a["run_id"] is not None and a["run_id"] in run_map) else None
        created = iso_ms(a["created_at"], now_ms)
        answered = iso_ms(a["answered_at"])
        ins("notices", {
            "space": chat_space[chat_id], "username": None, "chat_id": chat_id,
            "task_id": None, "workflow_run_id": run_id, "kind": "question",
            "title": title, "body": "\n\n".join([p for p in body_parts if p]),
            "payload": json.dumps({"questions": qs}, ensure_ascii=False),
            "response": ans, "status": status, "answered_by": a["answered_by"] or None,
            "dedupe_key": None, "created_at": created, "answered_at": answered,
            "updated_at": answered or created,
        })
        n_count += 1
    stats["notices"] = n_count

    # ----- auth: devices, pats, audit_logs
    principals = {r["id"]: r["name"] for r in q("select * from principal")}
    d_count = 0
    for d in q("select * from device order by id"):
        owner = principals.get(d["user_id"]) or "Mike"
        ins("devices", {
            "id": d["id"], "token_hash": d["token_hash"], "token_hint": d["token_hint"] or "",
            "fingerprint": d["fingerprint"] or "", "user_agent": d["user_agent"] or "",
            "ip": d["ip"] or "", "first_seen_at": int(d["created_at"] or now_ms),
            "owned_by": owner, "last_seen_at": int(d["last_seen_at"] or d["created_at"] or now_ms),
            "revoked_at": int(d["revoked_at"]) if d["revoked_at"] else None,
        })
        d_count += 1
    p_count = 0
    for p in q("select * from pats order by id"):
        owner = principals.get(p["user_id"]) or "Mike"
        exp = None
        if p["revoked"]:
            exp = 0
        elif p["expires_at"]:
            exp = iso_ms(p["expires_at"], 4102444800000)
        else:
            exp = 4102444800000
        ins("pats", {
            "id": p["id"], "owned_by": owner, "token_hash": p["token_hash"],
            "created_at": iso_ms(p["created_at"], now_ms), "expires_at": exp,
        })
        p_count += 1
    a_count = 0
    for a in q("select * from audit_log order by id"):
        ins("audit_logs", {
            "id": a["id"], "acted_at": int(a["at"]), "acted_by": a["actor"] or "",
            "acted_as": a["acting_as"] if (a["acting_as"] or "") else None,
            "action": a["action"] or "", "detail": a["detail"] or "",
        })
        a_count += 1
    stats["devices"] = d_count
    stats["pats"] = p_count
    stats["audit_logs"] = a_count

    # ----- queue_controls singleton (the V4 server may already have seeded the row)
    new.execute("DELETE FROM queue_controls")
    ins("queue_controls", {"id": 1, "paused": 0, "max_concurrent": 4, "mock_per_minute": 12,
                           "time_scale": 1.0, "updated_at": now_ms})

    new.commit()
    new.close()
    old.close()
    return stats


# ── V4 binary: create the schema in app.db, install bin/chat ─────────────────────────────────────

def free_port():
    s = socket.socket()
    s.bind(("127.0.0.1", 0))
    p = s.getsockname()[1]
    s.close()
    return p


def have_v4_schema(db_path: Path):
    if not db_path.exists() or db_path.stat().st_size == 0:
        return False
    try:
        con = sqlite3.connect(f"file:{db_path}?mode=ro", uri=True)
        names = {r[0] for r in con.execute("select name from sqlite_master where type='table'")}
        con.close()
        return {"chats", "chat_events", "workflow_runs", "queue_controls"}.issubset(names)
    except Exception:
        return False


def find_repo_root():
    """The directory that holds `units/` and `web/public/` (the V4 binary reads both from cwd)."""
    here = Path(__file__).resolve().parent.parent
    if (here / "units").is_dir() and (here / "web").is_dir():
        return here
    cwd = Path.cwd().resolve()
    if (cwd / "units").is_dir() and (cwd / "web").is_dir():
        return cwd
    return None


def create_schema(factory: Path, binary: Path, repo_root: Path, legacy_dir: Path):
    """Start the V4 binary once on an ephemeral port so it migrates an empty app.db, then stop it."""
    db = factory / "app.db"
    port = free_port()
    cmd = [str(binary), "server", "start", "-fg", "--root", str(factory), "--port", str(port)]
    log_path = legacy_dir / "migrate-server.log"
    log_path.parent.mkdir(parents=True, exist_ok=True)
    logf = open(log_path, "w")
    proc = subprocess.Popen(cmd, cwd=str(repo_root), stdout=logf, stderr=subprocess.STDOUT, text=True)
    ok = False
    for _ in range(400):
        if have_v4_schema(db):
            ok = True
            break
        if proc.poll() is not None:
            break
        time.sleep(0.1)
    if not ok:
        proc.terminate()
        try:
            proc.wait(timeout=5)
        except Exception:
            proc.kill()
        logf.close()
        out = log_path.read_text()[-2000:]
        raise SystemExit(f"error: V4 server did not create the schema on port {port}\n--- server log ---\n{out}")
    proc.terminate()
    try:
        proc.wait(timeout=8)
    except Exception:
        proc.kill()
        proc.wait(timeout=3)
    logf.close()
    lock = factory / ".lock"
    if lock.exists():
        lock.unlink()
    return port


def move_legacy(factory: Path, legacy: Path):
    legacy.mkdir(parents=True, exist_ok=True)
    moved = []
    for name in ("teams", "teams.yaml", "conversations.db", "conversations.db-wal",
                 "conversations.db-shm", "perimeter.json"):
        src = factory / name
        if src.exists():
            dst = legacy / name
            if dst.exists():
                if dst.is_dir():
                    shutil.rmtree(dst)
                else:
                    dst.unlink()
            shutil.move(str(src), str(dst))
            moved.append(name)
    lock = factory / ".lock"
    if lock.exists():
        lock.unlink()
    return moved


def main():
    ap = argparse.ArgumentParser(description="Migrate a Harness V3 .factory folder to V4 (YAML + sqlite).")
    ap.add_argument("factory", help="path to the V3 .factory folder")
    ap.add_argument("--binary", help="V4 chat binary (default: <this repo>/.build/server, else <factory>/bin/chat)")
    ap.add_argument("--no-binary", action="store_true", help="do not replace <factory>/bin/chat")
    ap.add_argument("--force", action="store_true", help="overwrite an existing V4 app.db/spaces")
    ap.add_argument("--legacy-dir", help="where the V3 files are moved (default: <factory>.v3-legacy beside the factory)")
    args = ap.parse_args()

    factory = Path(args.factory).resolve()
    legacy_dir = Path(args.legacy_dir).resolve() if args.legacy_dir else (factory.parent / (factory.name + ".v3-legacy"))
    if not (factory / "conversations.db").exists():
        raise SystemExit(f"error: {factory} has no conversations.db (not a V3 factory folder?)")
    if not args.force and (factory / "app.db").exists():
        raise SystemExit(f"error: {factory}/app.db already exists (pass --force to overwrite)")

    repo_root = find_repo_root()
    script_dir = Path(__file__).resolve().parent.parent
    bin_candidates = []
    if args.binary:
        bin_candidates.append(Path(args.binary))
    else:
        bin_candidates.append(script_dir / ".build/server")
        bin_candidates.append(factory / "bin" / "chat")
    binary = next((p.resolve() for p in bin_candidates if p.exists()), None)
    if binary is None:
        raise SystemExit("error: no V4 chat binary found (use --binary PATH)")
    if not args.no_binary and repo_root is None:
        raise SystemExit("error: run this from the harness-blood repo root (it needs units/ and web/) or pass --binary with cwd there")
    if repo_root is None:
        repo_root = script_dir if (script_dir / "units").is_dir() else Path.cwd()

    print(f"migrating {factory} (V3) -> V4")
    print(f"  binary: {binary}")

    if args.force:
        if (factory / "app.db").exists():
            (factory / "app.db").unlink()
        sp = factory / "spaces"
        if sp.exists():
            shutil.rmtree(sp)

    spaces = v3_space_setup(factory)
    if not spaces:
        raise SystemExit("error: no teams/<team>/<activity> folders found")
    print(f"  spaces: {', '.join(f'{t}/{a}' for t, a in spaces)}")
    print("  writing V4 YAML ...")
    convert_yaml(factory, spaces)

    print("  creating V4 sqlite schema (starting the V4 binary once) ...")
    create_schema(factory, binary, repo_root, legacy_dir)

    print("  converting rows ...")
    stats = convert_db(factory, spaces, factory / "conversations.db", factory / "app.db")

    moved = move_legacy(factory, legacy_dir)
    print(f"  moved V3 files to {legacy_dir}: {', '.join(moved)}")

    if not args.no_binary:
        dest = factory / "bin" / "chat"
        dest.parent.mkdir(parents=True, exist_ok=True)
        if not (dest.exists() and dest.resolve() == binary):
            shutil.copy2(binary, dest)
            os.chmod(dest, 0o755)
            print(f"  installed V4 binary -> {dest}")
        else:
            print(f"  binary already at {dest}")

    print("done:")
    for k, v in stats.items():
        print(f"  {k}: {v}")
    print("start it with:  (cd %s && %s/.build/server server start --root %s)" % (repo_root, repo_root, factory))


if __name__ == "__main__":
    main()
