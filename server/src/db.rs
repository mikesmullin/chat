use std::path::Path;
use std::sync::Mutex;

use rusqlite::Connection;
use serde_json::Value;
use sha2::{Digest, Sha256};

static LOCK: Mutex<()> = Mutex::new(());

thread_local! {
    static IN_DB: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

const MIGRATIONS: &[(&str, &str)] = &[
    (
        "0001_vcs",
        r#"
CREATE TABLE repos (
  id             TEXT    PRIMARY KEY,
  name           TEXT    NOT NULL UNIQUE,
  path           TEXT    NOT NULL,
  description    TEXT    NOT NULL DEFAULT '',
  default_branch TEXT    NOT NULL DEFAULT 'main',
  settings       TEXT    NOT NULL DEFAULT '{}',
  created_at     TEXT    NOT NULL,
  updated_at     TEXT    NOT NULL
);

CREATE TABLE worktrees (
  id            TEXT PRIMARY KEY,
  repo_id       TEXT NOT NULL,
  branch        TEXT NOT NULL,
  path          TEXT NOT NULL,
  session_id    TEXT NOT NULL DEFAULT '',
  branch_pattern TEXT NOT NULL DEFAULT '',
  path_pattern  TEXT NOT NULL DEFAULT '',
  sandbox_id    TEXT NOT NULL DEFAULT '',
  created_at    TEXT NOT NULL
);

CREATE INDEX idx_worktrees_repo ON worktrees (repo_id, branch);
CREATE INDEX idx_worktrees_session ON worktrees (session_id);

CREATE TABLE prs (
  id            INTEGER PRIMARY KEY AUTOINCREMENT,
  repo_id       TEXT    NOT NULL REFERENCES repos(id) ON DELETE CASCADE,
  number        INTEGER NOT NULL,
  source_branch TEXT    NOT NULL,
  target_branch TEXT    NOT NULL,
  title         TEXT    NOT NULL,
  description   TEXT    NOT NULL DEFAULT '',
  author        TEXT,
  merged_by     TEXT,
  state         TEXT    NOT NULL CHECK (state IN ('open', 'review', 'approved', 'merged', 'rejected')),
  merge_commit  TEXT,
  created_at    TEXT    NOT NULL,
  updated_at    TEXT    NOT NULL,
  UNIQUE (repo_id, number)
);

CREATE INDEX idx_prs_repo_state ON prs (repo_id, state, number DESC);

CREATE TABLE reviews (
  id         INTEGER PRIMARY KEY AUTOINCREMENT,
  pr_id      INTEGER NOT NULL REFERENCES prs(id) ON DELETE CASCADE,
  reviewer   TEXT    NOT NULL,
  decision   TEXT    NOT NULL CHECK (decision IN ('comment', 'approve', 'request_changes', 'reject')),
  comment    TEXT    NOT NULL DEFAULT '',
  created_at TEXT    NOT NULL
);

CREATE INDEX idx_reviews_pr ON reviews (pr_id, created_at, id);
CREATE INDEX idx_reviews_pr_decision ON reviews (pr_id, decision);

CREATE TABLE pr_attachments (
  id         INTEGER PRIMARY KEY AUTOINCREMENT,
  pr_id      INTEGER NOT NULL REFERENCES prs(id) ON DELETE CASCADE,
  name       TEXT    NOT NULL,
  path       TEXT    NOT NULL,
  size       INTEGER NOT NULL DEFAULT 0,
  mime       TEXT    NOT NULL DEFAULT '',
  created_at TEXT    NOT NULL
);

CREATE INDEX idx_pr_attachments_pr ON pr_attachments (pr_id);
"#,
    ),
    (
        "0002_jobs",
        r#"
CREATE TABLE jobs (
  id          INTEGER PRIMARY KEY AUTOINCREMENT,
  name        TEXT    NOT NULL UNIQUE,
  description TEXT    NOT NULL DEFAULT '',
  basedir     TEXT    NOT NULL DEFAULT '',
  cron        TEXT,
  env         TEXT    NOT NULL DEFAULT '{}',
  definition  TEXT    NOT NULL,
  source_kind TEXT    NOT NULL CHECK (source_kind IN ('path', 'inline')),
  source_path TEXT,
  source_sha  TEXT    NOT NULL,
  enabled     INTEGER NOT NULL DEFAULT 1,
  next_run_at INTEGER NOT NULL DEFAULT 0,
  last_run_at INTEGER NOT NULL DEFAULT 0,
  created_at  TEXT    NOT NULL,
  updated_at  TEXT    NOT NULL
);

CREATE TABLE job_queue_items (
  id          INTEGER PRIMARY KEY AUTOINCREMENT,
  job_id      INTEGER NOT NULL REFERENCES jobs(id) ON DELETE CASCADE,
  source      TEXT    NOT NULL CHECK (source IN ('manual', 'webhook', 'cron', 'agent', 'trigger')),
  payload     TEXT    NOT NULL DEFAULT '{}',
  state       TEXT    NOT NULL CHECK (state IN ('queued', 'claimed', 'cancelled')),
  created_at  TEXT    NOT NULL,
  claimed_at  TEXT,
  updated_at  TEXT    NOT NULL
);

CREATE INDEX idx_job_queue_state ON job_queue_items (state, id);

CREATE TABLE runs (
  id             INTEGER PRIMARY KEY AUTOINCREMENT,
  job_id         INTEGER NOT NULL REFERENCES jobs(id) ON DELETE CASCADE,
  job_name       TEXT    NOT NULL,
  number         INTEGER NOT NULL,
  queue_item_id  INTEGER REFERENCES job_queue_items(id) ON DELETE CASCADE,
  trigger_source TEXT    NOT NULL CHECK (trigger_source IN ('manual', 'webhook', 'cron', 'agent', 'trigger')),
  state          TEXT    NOT NULL CHECK (state IN ('queued', 'running', 'blocked', 'posting', 'stopping', 'success', 'failure', 'aborted')),
  env            TEXT    NOT NULL DEFAULT '{}',
  error          TEXT,
  repo_id        TEXT,
  pr_id          INTEGER,
  created_at     TEXT    NOT NULL,
  started_at     TEXT,
  ended_at       TEXT,
  updated_at     TEXT    NOT NULL,
  UNIQUE (job_id, number)
);

CREATE INDEX idx_runs_job ON runs (job_id, number DESC);
CREATE INDEX idx_runs_state ON runs (state, id DESC);
CREATE INDEX idx_runs_pr ON runs (pr_id);

CREATE TABLE run_stages (
  id          INTEGER PRIMARY KEY AUTOINCREMENT,
  run_id      INTEGER NOT NULL REFERENCES runs(id) ON DELETE CASCADE,
  name        TEXT    NOT NULL,
  position    INTEGER NOT NULL,
  group_name  TEXT,
  state       TEXT    NOT NULL CHECK (state IN ('pending', 'provisioning', 'running', 'blocked', 'success', 'failure', 'aborted', 'skipped')),
  sandbox_id  TEXT,
  session_id  TEXT,
  artifacts   TEXT    NOT NULL DEFAULT '[]',
  error       TEXT,
  created_at  TEXT    NOT NULL,
  started_at  TEXT,
  ended_at    TEXT,
  updated_at  TEXT    NOT NULL,
  UNIQUE (run_id, name)
);

CREATE INDEX idx_run_stages_run ON run_stages (run_id, position);

CREATE TABLE journal_entries (
  id         INTEGER PRIMARY KEY AUTOINCREMENT,
  run_id     INTEGER NOT NULL REFERENCES runs(id) ON DELETE CASCADE,
  stage_name TEXT,
  kind       TEXT    NOT NULL CHECK (kind IN ('stage_start', 'stage_end', 'step_start', 'step_end', 'qa', 'artifact', 'note', 'error', 'tool', 'llm')),
  level      TEXT    NOT NULL DEFAULT 'info' CHECK (level IN ('debug', 'info', 'warn', 'error')),
  message    TEXT    NOT NULL DEFAULT '',
  data       TEXT    NOT NULL DEFAULT '{}',
  created_at TEXT    NOT NULL
);

CREATE INDEX idx_journal_run ON journal_entries (run_id, id);

CREATE TABLE triggers (
  id            INTEGER PRIMARY KEY AUTOINCREMENT,
  job_id        INTEGER NOT NULL REFERENCES jobs(id) ON DELETE CASCADE,
  job_name      TEXT    NOT NULL,
  source        TEXT    NOT NULL CHECK (source IN ('manual', 'webhook', 'cron', 'agent', 'trigger')),
  dedupe_key    TEXT,
  payload       TEXT    NOT NULL DEFAULT '{}',
  queue_item_id INTEGER REFERENCES job_queue_items(id) ON DELETE CASCADE,
  created_at    TEXT    NOT NULL,
  UNIQUE (job_id, dedupe_key)
);

CREATE INDEX idx_triggers_job ON triggers (job_id, created_at DESC, id DESC);
"#,
    ),
    (
        "0003_pr_events",
        r#"
CREATE TABLE pr_events (
  id         INTEGER PRIMARY KEY AUTOINCREMENT,
  pr_id      INTEGER NOT NULL REFERENCES prs(id) ON DELETE CASCADE,
  kind       TEXT    NOT NULL,
  actor      TEXT    NOT NULL DEFAULT '',
  detail     TEXT    NOT NULL DEFAULT '',
  created_at TEXT    NOT NULL
);

CREATE INDEX idx_pr_events_pr ON pr_events (pr_id, created_at, id);
"#,
    ),
    (
        "0004_inbox",
        r#"
CREATE TABLE inbox_folders (
  name         TEXT    PRIMARY KEY,
  project      TEXT    NOT NULL DEFAULT '',
  concurrency  INTEGER NOT NULL DEFAULT 1,
  interaction  TEXT    NOT NULL DEFAULT 'manual'
               CHECK (interaction IN ('manual','automatic')),
  ingest_token TEXT    NOT NULL,
  created_at   TEXT    NOT NULL,
  updated_at   TEXT    NOT NULL
);

CREATE TABLE inbox_items (
  id           INTEGER PRIMARY KEY AUTOINCREMENT,
  inbox_folder TEXT    NOT NULL REFERENCES inbox_folders(name) ON DELETE CASCADE,
  body         TEXT    NOT NULL,
  state        INTEGER NOT NULL DEFAULT 0
               CHECK (state IN (0,1,2,3)),
  queued_at    TEXT,
  session_id   TEXT    NOT NULL DEFAULT '',
  error        TEXT    NOT NULL DEFAULT '',
  created_at   TEXT    NOT NULL,
  updated_at   TEXT    NOT NULL
);

CREATE INDEX idx_inbox_items_folder_state ON inbox_items (inbox_folder, state, id);
CREATE INDEX idx_inbox_items_session ON inbox_items (session_id);
"#,
    ),
    (
        "0005_webhooks",
        r#"
CREATE TABLE webhooks (
  id                 TEXT PRIMARY KEY,
  factory_id         TEXT NOT NULL,
  name               TEXT NOT NULL,
  auth_mode          TEXT NOT NULL DEFAULT 'token'
                     CHECK (auth_mode IN ('token','url_token','signature')),
  signature_scheme   TEXT NOT NULL DEFAULT '',
  secret_name        TEXT NOT NULL DEFAULT '',
  delivery_id_header TEXT NOT NULL DEFAULT '',
  secret_value       TEXT NOT NULL DEFAULT '',
  enabled            INTEGER NOT NULL DEFAULT 1,
  last_delivery_at   TEXT,
  created_at         TEXT NOT NULL,
  updated_at         TEXT NOT NULL,
  UNIQUE (factory_id, name)
);
"#,
    ),
    (
        "0006_asks",
        r#"
CREATE TABLE asks (
  id TEXT PRIMARY KEY,
  session_id TEXT NOT NULL,
  run_id INTEGER,
  questions TEXT NOT NULL,
  answers TEXT,
  status TEXT NOT NULL DEFAULT 'pending',
  answered_by TEXT,
  created_at TEXT NOT NULL,
  answered_at TEXT
);
CREATE INDEX idx_asks_session ON asks (session_id, status);
CREATE TABLE ask_mirrors (
  ask_id TEXT NOT NULL,
  session_id TEXT NOT NULL,
  PRIMARY KEY (ask_id, session_id)
);
"#,
    ),
    (
        "0007_session_outcomes",
        r#"
CREATE TABLE session_outcomes (
  session_id TEXT PRIMARY KEY,
  state TEXT NOT NULL,
  error TEXT,
  at TEXT NOT NULL
);
"#,
    ),
    (
        "0008_webhook_state",
        r#"
CREATE TABLE webhook_deliveries (
  id          INTEGER PRIMARY KEY AUTOINCREMENT,
  factory_id  TEXT NOT NULL,
  webhook     TEXT NOT NULL,
  delivery_id TEXT NOT NULL,
  status      INTEGER NOT NULL,
  outcome     TEXT NOT NULL DEFAULT '',
  run_id      INTEGER,
  bytes       INTEGER NOT NULL DEFAULT 0,
  created_at  TEXT NOT NULL,
  UNIQUE (factory_id, webhook, delivery_id)
);

CREATE INDEX idx_deliveries_hook ON webhook_deliveries (factory_id, webhook, created_at);

CREATE TABLE automation_state (
  factory_id  TEXT NOT NULL,
  name        TEXT NOT NULL,
  last_run_at TEXT,
  next_run_at INTEGER NOT NULL DEFAULT 0,
  last_run_id INTEGER,
  PRIMARY KEY (factory_id, name)
);
"#,
    ),
    (
        "0009_runs_columns",
        r#"
ALTER TABLE runs ADD COLUMN factory_id TEXT;
ALTER TABLE runs ADD COLUMN definition_sha TEXT;
ALTER TABLE runs ADD COLUMN created_by TEXT;
ALTER TABLE runs ADD COLUMN title TEXT;
ALTER TABLE runs ADD COLUMN session_id TEXT;
CREATE INDEX idx_runs_factory ON runs (factory_id, id DESC);
CREATE INDEX idx_runs_session ON runs (session_id);
"#,
    ),
    (
        "0010_pats_teams",
        r#"
CREATE TABLE pats (
  id         INTEGER PRIMARY KEY AUTOINCREMENT,
  user_id    INTEGER NOT NULL,
  alias      TEXT    NOT NULL,
  token_hash TEXT    NOT NULL UNIQUE,
  expires_at TEXT,
  revoked    INTEGER NOT NULL DEFAULT 0,
  created_at TEXT    NOT NULL
);

CREATE INDEX idx_pats_user ON pats (user_id, id DESC);
CREATE INDEX idx_pats_hash ON pats (token_hash);

CREATE TABLE teams (
  id         INTEGER PRIMARY KEY AUTOINCREMENT,
  name       TEXT    NOT NULL UNIQUE,
  created_at TEXT    NOT NULL
);
"#,
    ),
    (
        "0011_activities",
        r#"
CREATE TABLE IF NOT EXISTS teams (
  id         INTEGER PRIMARY KEY AUTOINCREMENT,
  name       TEXT    NOT NULL UNIQUE,
  created_at TEXT    NOT NULL
);

CREATE TABLE activities (
  id         INTEGER PRIMARY KEY AUTOINCREMENT,
  team_id    INTEGER NOT NULL REFERENCES teams(id),
  name       TEXT    NOT NULL,
  slug       TEXT    NOT NULL,
  created_at TEXT,
  UNIQUE (team_id, slug)
);

CREATE INDEX idx_activities_team ON activities (team_id, name);
"#,
    ),
    (
        "0012_scope",
        r#"
ALTER TABLE conversation ADD COLUMN team TEXT;
ALTER TABLE conversation ADD COLUMN activity TEXT;
CREATE INDEX IF NOT EXISTS idx_conversation_scope ON conversation (team, activity);
ALTER TABLE agents ADD COLUMN team TEXT;
ALTER TABLE agents ADD COLUMN activity TEXT;
CREATE INDEX IF NOT EXISTS idx_agents_scope ON agents (team, activity);
"#,
    ),
    (
        "0013_scope_resources",
        r#"
CREATE TABLE repos_new (
  id             TEXT    PRIMARY KEY,
  team           TEXT    NOT NULL DEFAULT '',
  activity       TEXT    NOT NULL DEFAULT '',
  name           TEXT    NOT NULL,
  path           TEXT    NOT NULL,
  description    TEXT    NOT NULL DEFAULT '',
  default_branch TEXT    NOT NULL DEFAULT 'main',
  settings       TEXT    NOT NULL DEFAULT '{}',
  created_at     TEXT    NOT NULL,
  updated_at     TEXT    NOT NULL,
  UNIQUE (team, activity, name)
);
INSERT INTO repos_new (id, team, activity, name, path, description, default_branch, settings, created_at, updated_at)
  SELECT id, 'home', 'random', name, path, description, default_branch, settings, created_at, updated_at FROM repos;
DROP TABLE repos;
ALTER TABLE repos_new RENAME TO repos;

ALTER TABLE inbox_folders ADD COLUMN team TEXT;
ALTER TABLE inbox_folders ADD COLUMN activity TEXT;
UPDATE inbox_folders SET team = 'home', activity = 'random';

ALTER TABLE jobs ADD COLUMN team TEXT;
ALTER TABLE jobs ADD COLUMN activity TEXT;
UPDATE jobs SET team = 'home', activity = 'random';
"#,
    ),

    (
        "0014_reconcile",
        r#"
PRAGMA foreign_keys = OFF;

CREATE TABLE IF NOT EXISTS factories (
  id TEXT PRIMARY KEY,
  team_id TEXT NOT NULL,
  name TEXT NOT NULL,
  slug TEXT NOT NULL,
  description TEXT NOT NULL DEFAULT '',
  source_kind TEXT NOT NULL CHECK (source_kind IN ('path','inline')),
  source_path TEXT,
  source_sha TEXT NOT NULL DEFAULT '',
  schema_version TEXT NOT NULL DEFAULT 'v1alpha2',
  enabled INTEGER NOT NULL DEFAULT 1,
  created_at TEXT NOT NULL,
  updated_at TEXT NOT NULL,
  UNIQUE (team_id, slug)
);
CREATE TABLE factories_new (
  id TEXT PRIMARY KEY,
  team_id TEXT NOT NULL,
  name TEXT NOT NULL,
  slug TEXT NOT NULL,
  description TEXT NOT NULL DEFAULT '',
  source_kind TEXT NOT NULL CHECK (source_kind IN ('path','inline')),
  source_path TEXT,
  source_sha TEXT NOT NULL DEFAULT '',
  schema_version TEXT NOT NULL DEFAULT 'v1alpha2',
  enabled INTEGER NOT NULL DEFAULT 1,
  created_at TEXT NOT NULL,
  updated_at TEXT NOT NULL,
  UNIQUE (team_id, slug)
);
INSERT OR IGNORE INTO factories_new SELECT id, team_id, name, slug, description, source_kind, source_path, source_sha, schema_version, enabled, created_at, updated_at FROM factories;
DROP TABLE factories;
ALTER TABLE factories_new RENAME TO factories;
CREATE INDEX IF NOT EXISTS idx_factories_team ON factories (team_id);

CREATE TABLE IF NOT EXISTS session_factory (session_id TEXT PRIMARY KEY, factory_id TEXT NOT NULL, team_id TEXT NOT NULL, created_at TEXT NOT NULL);
CREATE TABLE session_factory_new (session_id TEXT PRIMARY KEY, factory_id TEXT NOT NULL, team_id TEXT NOT NULL, created_at TEXT NOT NULL);
INSERT OR IGNORE INTO session_factory_new SELECT session_id, factory_id, team_id, created_at FROM session_factory;
DROP TABLE session_factory;
ALTER TABLE session_factory_new RENAME TO session_factory;
CREATE INDEX IF NOT EXISTS idx_session_factory_factory ON session_factory (factory_id);

CREATE TABLE IF NOT EXISTS team_members (
  team_id TEXT NOT NULL, user_id TEXT NOT NULL,
  role TEXT NOT NULL DEFAULT 'member' CHECK (role IN ('admin','member','viewer')),
  created_at TEXT NOT NULL, PRIMARY KEY (team_id, user_id)
);
CREATE TABLE team_members_new (
  team_id TEXT NOT NULL, user_id TEXT NOT NULL,
  role TEXT NOT NULL DEFAULT 'member' CHECK (role IN ('admin','member','viewer')),
  created_at TEXT NOT NULL, PRIMARY KEY (team_id, user_id)
);
INSERT OR IGNORE INTO team_members_new SELECT team_id, user_id, role, created_at FROM team_members;
DROP TABLE team_members;
ALTER TABLE team_members_new RENAME TO team_members;

CREATE TABLE IF NOT EXISTS scorer_verdicts (
  id INTEGER PRIMARY KEY AUTOINCREMENT, factory_id TEXT NOT NULL, scorer_slug TEXT NOT NULL,
  source_session TEXT NOT NULL, scoring_session TEXT NOT NULL DEFAULT '', result TEXT NOT NULL DEFAULT '',
  score REAL NOT NULL DEFAULT 0, classification TEXT NOT NULL DEFAULT '', passed INTEGER NOT NULL DEFAULT 0,
  cost_usd REAL NOT NULL DEFAULT 0, duration_ms INTEGER NOT NULL DEFAULT 0, created_at TEXT NOT NULL,
  UNIQUE (source_session, scorer_slug)
);
CREATE TABLE IF NOT EXISTS improvement_suggestions (
  id TEXT PRIMARY KEY, factory_id TEXT NOT NULL, scorer_slug TEXT NOT NULL DEFAULT '',
  title TEXT NOT NULL, body TEXT NOT NULL DEFAULT '', target TEXT NOT NULL DEFAULT 'code' CHECK (target IN ('code','definition')),
  fails INTEGER NOT NULL DEFAULT 0, run_session TEXT NOT NULL DEFAULT '', status TEXT NOT NULL DEFAULT 'review'
  CHECK (status IN ('review','approved','rejected')), created_at TEXT NOT NULL
);
CREATE TABLE IF NOT EXISTS benchmark_runs (
  id TEXT PRIMARY KEY, factory_id TEXT NOT NULL, suite_slug TEXT NOT NULL,
  state TEXT NOT NULL DEFAULT 'running' CHECK (state IN ('running','success','failure','cancelled')),
  configs TEXT NOT NULL DEFAULT '[]', tasks_count INTEGER NOT NULL DEFAULT 0, summary TEXT NOT NULL DEFAULT '',
  definition_sha TEXT NOT NULL DEFAULT '', started_at TEXT NOT NULL, finished_at TEXT
);
CREATE TABLE IF NOT EXISTS benchmark_results (
  id INTEGER PRIMARY KEY AUTOINCREMENT, run_id TEXT NOT NULL, config TEXT NOT NULL,
  correctness REAL NOT NULL DEFAULT 0, cost_usd REAL NOT NULL DEFAULT 0, duration_ms INTEGER NOT NULL DEFAULT 0,
  trials INTEGER NOT NULL DEFAULT 0, passed INTEGER NOT NULL DEFAULT 0
);
CREATE TABLE IF NOT EXISTS run_tasks (
  id INTEGER PRIMARY KEY AUTOINCREMENT, run_id INTEGER NOT NULL, stage_path TEXT NOT NULL,
  stage_title TEXT NOT NULL DEFAULT '', worker TEXT NOT NULL DEFAULT '', prompt TEXT NOT NULL DEFAULT '',
  session_id TEXT, state TEXT NOT NULL DEFAULT 'idle', error TEXT, created_at TEXT NOT NULL, started_at TEXT, ended_at TEXT
);
CREATE INDEX IF NOT EXISTS idx_run_tasks_run ON run_tasks (run_id);
CREATE INDEX IF NOT EXISTS idx_run_tasks_session ON run_tasks (session_id);
CREATE TABLE IF NOT EXISTS task_messages (
  id INTEGER PRIMARY KEY AUTOINCREMENT, session_id TEXT NOT NULL, summary TEXT NOT NULL,
  detail TEXT NOT NULL DEFAULT '', delivered INTEGER NOT NULL DEFAULT 0, created_at TEXT NOT NULL
);
CREATE TABLE IF NOT EXISTS session_outcomes (session_id TEXT PRIMARY KEY, state TEXT NOT NULL, error TEXT, at TEXT NOT NULL);

CREATE TABLE run_queue_items (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  kind TEXT NOT NULL CHECK (kind IN ('job','cycle')),
  job_id INTEGER REFERENCES jobs(id) ON DELETE CASCADE,
  factory_id TEXT,
  source TEXT NOT NULL CHECK (source IN ('manual','webhook','cron','agent','event')),
  dedupe_key TEXT,
  payload TEXT NOT NULL DEFAULT '{}',
  state TEXT NOT NULL CHECK (state IN ('queued','claimed','cancelled')),
  created_at TEXT NOT NULL,
  claimed_at TEXT,
  updated_at TEXT NOT NULL,
  CHECK ((kind = 'job' AND job_id IS NOT NULL AND factory_id IS NULL) OR
         (kind = 'cycle' AND factory_id IS NOT NULL AND job_id IS NULL))
);
INSERT INTO run_queue_items (id, kind, job_id, factory_id, source, dedupe_key, payload, state, created_at, claimed_at, updated_at)
SELECT q.id,
  CASE WHEN j.name LIKE 'factory:%' THEN 'cycle' ELSE 'job' END,
  CASE WHEN j.name LIKE 'factory:%' THEN NULL ELSE q.job_id END,
  CASE WHEN j.name LIKE 'factory:%' THEN COALESCE((SELECT r.factory_id FROM runs r WHERE r.queue_item_id = q.id LIMIT 1), 'unknown') ELSE NULL END,
  CASE q.source WHEN 'trigger' THEN 'event' ELSE q.source END,
  (SELECT t.dedupe_key FROM triggers t WHERE t.queue_item_id = q.id LIMIT 1),
  q.payload, q.state, q.created_at, q.claimed_at, q.updated_at
FROM job_queue_items q JOIN jobs j ON j.id = q.job_id;
CREATE INDEX idx_run_queue_state ON run_queue_items (state, id);
CREATE UNIQUE INDEX idx_run_queue_dedupe_job ON run_queue_items (job_id, dedupe_key) WHERE dedupe_key IS NOT NULL;
CREATE UNIQUE INDEX idx_run_queue_dedupe_factory ON run_queue_items (factory_id, dedupe_key) WHERE dedupe_key IS NOT NULL;
DROP TABLE job_queue_items;
DROP TABLE triggers;

CREATE TABLE runs_new (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  kind TEXT NOT NULL CHECK (kind IN ('job','cycle')),
  job_id INTEGER REFERENCES jobs(id) ON DELETE CASCADE,
  factory_id TEXT,
  name TEXT NOT NULL,
  number INTEGER NOT NULL,
  queue_item_id INTEGER REFERENCES run_queue_items(id) ON DELETE CASCADE,
  trigger_source TEXT NOT NULL CHECK (trigger_source IN ('manual','cron','webhook','agent','event')),
  state TEXT NOT NULL CHECK (state IN ('queued','running','blocked','posting','stopping','success','failure','aborted')),
  env TEXT NOT NULL DEFAULT '{}',
  error TEXT,
  repo_id TEXT,
  pr_id INTEGER,
  definition_sha TEXT NOT NULL DEFAULT '',
  created_by TEXT NOT NULL DEFAULT '',
  title TEXT NOT NULL DEFAULT '',
  session_id TEXT NOT NULL DEFAULT '',
  created_at TEXT NOT NULL,
  started_at TEXT,
  ended_at TEXT,
  updated_at TEXT NOT NULL,
  CHECK ((kind = 'job' AND job_id IS NOT NULL AND factory_id IS NULL) OR
         (kind = 'cycle' AND factory_id IS NOT NULL AND job_id IS NULL)),
  UNIQUE (job_id, number),
  UNIQUE (factory_id, number)
);
INSERT INTO runs_new (id, kind, job_id, factory_id, name, number, queue_item_id, trigger_source, state, env, error, repo_id, pr_id, definition_sha, created_by, title, session_id, created_at, started_at, ended_at, updated_at)
SELECT id,
  CASE WHEN factory_id IS NOT NULL OR job_name LIKE 'factory:%' THEN 'cycle' ELSE 'job' END,
  CASE WHEN factory_id IS NOT NULL OR job_name LIKE 'factory:%' THEN NULL ELSE job_id END,
  CASE WHEN factory_id IS NOT NULL THEN factory_id WHEN job_name LIKE 'factory:%' THEN 'unknown' ELSE NULL END,
  job_name, number, queue_item_id,
  CASE trigger_source WHEN 'trigger' THEN 'event' ELSE trigger_source END,
  state, env, error, repo_id, pr_id, COALESCE(definition_sha,''), COALESCE(created_by,''), COALESCE(title,''), COALESCE(session_id,''),
  created_at, started_at, ended_at, updated_at
FROM runs;
DROP TABLE runs;
ALTER TABLE runs_new RENAME TO runs;
CREATE INDEX idx_runs_job ON runs (job_id, number DESC);
CREATE INDEX idx_runs_factory ON runs (factory_id, id DESC);
CREATE INDEX idx_runs_state ON runs (state, id DESC);
CREATE INDEX idx_runs_pr ON runs (pr_id);
CREATE INDEX idx_runs_session ON runs (session_id);

CREATE TABLE jobs_new (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  team TEXT NOT NULL DEFAULT '',
  activity TEXT NOT NULL DEFAULT '',
  name TEXT NOT NULL,
  description TEXT NOT NULL DEFAULT '',
  basedir TEXT NOT NULL DEFAULT '',
  env TEXT NOT NULL DEFAULT '{}',
  definition TEXT NOT NULL,
  source_path TEXT NOT NULL DEFAULT '',
  source_sha TEXT NOT NULL DEFAULT '',
  enabled INTEGER NOT NULL DEFAULT 1,
  created_at TEXT NOT NULL,
  updated_at TEXT NOT NULL,
  UNIQUE (team, activity, name)
);
INSERT INTO jobs_new (id, team, activity, name, description, basedir, env, definition, source_path, source_sha, enabled, created_at, updated_at)
SELECT id, COALESCE(team,'home'), COALESCE(activity,'random'), name, description, basedir, env, definition, COALESCE(source_path,''), source_sha, enabled, created_at, updated_at FROM jobs;
DROP TABLE jobs;
ALTER TABLE jobs_new RENAME TO jobs;
DELETE FROM jobs WHERE name LIKE 'factory:%';

CREATE TABLE automation_state_new (
  automation_id TEXT PRIMARY KEY,
  last_run_at TEXT,
  next_run_at INTEGER NOT NULL DEFAULT 0,
  last_run_id INTEGER,
  updated_at TEXT NOT NULL
);
INSERT INTO automation_state_new (automation_id, last_run_at, next_run_at, last_run_id, updated_at)
SELECT factory_id || '/' || name, last_run_at, next_run_at, last_run_id, COALESCE(last_run_at, datetime('now')) FROM automation_state;
DROP TABLE automation_state;
ALTER TABLE automation_state_new RENAME TO automation_state;

CREATE TABLE automation_runs (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  team TEXT NOT NULL,
  activity TEXT NOT NULL,
  automation TEXT NOT NULL,
  triggered_by TEXT NOT NULL CHECK (triggered_by IN ('cron','webhook','manual')),
  fired_at TEXT NOT NULL,
  session_id TEXT,
  run_id INTEGER REFERENCES runs(id),
  outcome TEXT NOT NULL DEFAULT ''
);
CREATE INDEX idx_automation_runs_id ON automation_runs (team, activity, automation, id DESC);

CREATE TABLE webhook_log_entries (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  team TEXT NOT NULL DEFAULT '',
  activity TEXT NOT NULL DEFAULT '',
  webhook TEXT NOT NULL,
  delivery_id TEXT NOT NULL,
  status INTEGER NOT NULL,
  outcome TEXT NOT NULL DEFAULT '',
  run_id INTEGER,
  session_id TEXT,
  bytes INTEGER NOT NULL DEFAULT 0,
  created_at TEXT NOT NULL,
  UNIQUE (team, activity, webhook, delivery_id)
);
INSERT OR IGNORE INTO webhook_log_entries (team, activity, webhook, delivery_id, status, outcome, run_id, session_id, bytes, created_at)
SELECT COALESCE((SELECT team_id FROM factories WHERE id = w.factory_id), w.factory_id), '', w.webhook, w.delivery_id, w.status, w.outcome, w.run_id, NULL, w.bytes, w.created_at FROM webhook_deliveries w;
DROP TABLE webhook_deliveries;
DROP TABLE IF EXISTS webhooks;
PRAGMA foreign_keys = ON;
"#,
    ),

    (
        "0015_projects_scope",
        r#"
CREATE TABLE IF NOT EXISTS projects (
  name       TEXT PRIMARY KEY,
  created_at TEXT NOT NULL,
  settings   TEXT NOT NULL DEFAULT '{}'
);
ALTER TABLE projects ADD COLUMN team TEXT;
ALTER TABLE projects ADD COLUMN activity TEXT;
UPDATE projects SET team = 'home', activity = 'random'
 WHERE team IS NULL OR team = '' OR activity IS NULL OR activity = '';
"#,
    ),

    (
        "0016_agent_worker_kind",
        r#"
ALTER TABLE agents ADD COLUMN kind TEXT NOT NULL DEFAULT 'Agent';
CREATE INDEX IF NOT EXISTS idx_agents_kind_scope ON agents (kind, team, activity);
CREATE TABLE IF NOT EXISTS chat_state (
  key   TEXT PRIMARY KEY,
  value TEXT NOT NULL
);
"#,
    ),

    (
        "0017_queues_placeholder",
        r#"
DROP TABLE IF EXISTS inbox_items;
DROP TABLE IF EXISTS inbox_folders;
"#,
    ),

    (
        "0018_judges",
        r#"
ALTER TABLE scorer_verdicts RENAME TO judgements;
ALTER TABLE judgements RENAME COLUMN scorer_slug TO judge_slug;
ALTER TABLE judgements RENAME COLUMN scoring_session TO judging_session;
ALTER TABLE improvement_suggestions RENAME COLUMN scorer_slug TO judge_slug;
DROP INDEX IF EXISTS idx_verdicts_factory;
DROP INDEX IF EXISTS idx_verdicts_scorer;
CREATE INDEX IF NOT EXISTS idx_judgements_factory ON judgements (factory_id, created_at);
CREATE INDEX IF NOT EXISTS idx_judgements_judge ON judgements (factory_id, judge_slug, created_at);
UPDATE conversation SET title = 'Judge:' || substr(title, 8) WHERE title LIKE 'Scorer:%';
UPDATE conversation SET title = 'Judging:' || substr(title, 9) WHERE title LIKE 'Scoring:%';
UPDATE participants SET handle = 'judge', display_name = 'Judge' WHERE handle = 'scorer' AND kind = 'agent';
"#,
    ),
    (
        "0019_artifacts",
        r#"
CREATE TABLE IF NOT EXISTS artifacts (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  owner_kind TEXT NOT NULL CHECK (owner_kind IN ('session','cycle')),
  owner_id TEXT NOT NULL,
  session_id TEXT NOT NULL DEFAULT '',
  kind TEXT NOT NULL DEFAULT 'file',
  name TEXT NOT NULL DEFAULT '',
  mime TEXT NOT NULL DEFAULT '',
  size INTEGER NOT NULL DEFAULT 0,
  path TEXT NOT NULL UNIQUE,
  source TEXT NOT NULL DEFAULT '',
  created_at TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS idx_artifacts_owner ON artifacts (owner_kind, owner_id, created_at DESC);
CREATE INDEX IF NOT EXISTS idx_artifacts_session ON artifacts (session_id);
"#,
    ),
    (
        "0020_benchmark_trials",
        r#"
CREATE TABLE IF NOT EXISTS benchmark_trials (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  run_id TEXT NOT NULL,
  config_name TEXT NOT NULL DEFAULT '',
  worker TEXT NOT NULL DEFAULT '',
  model TEXT NOT NULL DEFAULT '',
  exercise TEXT NOT NULL DEFAULT '',
  session_id TEXT NOT NULL DEFAULT '',
  state TEXT NOT NULL DEFAULT 'queued' CHECK (state IN ('queued','running','success','failure','cancelled')),
  scores TEXT NOT NULL DEFAULT '{}',
  cost_usd REAL NOT NULL DEFAULT 0,
  duration_ms INTEGER NOT NULL DEFAULT 0,
  input_tokens INTEGER NOT NULL DEFAULT 0,
  cached_tokens INTEGER NOT NULL DEFAULT 0,
  output_tokens INTEGER NOT NULL DEFAULT 0,
  tool_calls INTEGER NOT NULL DEFAULT 0,
  error TEXT NOT NULL DEFAULT '',
  created_at TEXT NOT NULL,
  updated_at TEXT
);
CREATE INDEX IF NOT EXISTS idx_benchmark_trials_run ON benchmark_trials (run_id);
DROP TABLE IF EXISTS benchmark_results;
"#,
    ),
    (
        "0021_si_simplify",
        r#"
CREATE TABLE improvement_suggestions_new (
  id TEXT PRIMARY KEY, factory_id TEXT NOT NULL,
  problem TEXT NOT NULL DEFAULT '', solution TEXT NOT NULL DEFAULT '',
  run_session TEXT NOT NULL DEFAULT '',
  status TEXT NOT NULL DEFAULT 'review' CHECK (status IN ('review','approved','rejected')),
  created_at TEXT NOT NULL
);
INSERT INTO improvement_suggestions_new (id, factory_id, problem, solution, run_session, status, created_at)
SELECT id, factory_id, title, body, run_session, status, created_at FROM improvement_suggestions;
DROP TABLE improvement_suggestions;
ALTER TABLE improvement_suggestions_new RENAME TO improvement_suggestions;
CREATE TABLE si_settings (
  factory_id TEXT PRIMARY KEY, agent TEXT NOT NULL DEFAULT '', updated_at TEXT NOT NULL
);
"#,
    ),
    (
        "0022_webhook_ref",
        r#"
ALTER TABLE conversation ADD COLUMN webhook_ref TEXT;
CREATE INDEX IF NOT EXISTS idx_conversation_webhook_ref ON conversation (webhook_ref) WHERE webhook_ref IS NOT NULL;
"#,
    ),
    (
        "0023_webhook_pending",
        r#"
ALTER TABLE conversation ADD COLUMN webhook_channel TEXT;
ALTER TABLE conversation ADD COLUMN webhook_thread TEXT;
ALTER TABLE conversation ADD COLUMN webhook_pending INTEGER NOT NULL DEFAULT 0;
"#,
    ),
    (
        "0024_webhook_total",
        r#"
ALTER TABLE conversation ADD COLUMN webhook_total INTEGER NOT NULL DEFAULT 0;
"#,
    ),
];

pub fn open(root: &Path) -> Result<Connection, String> {
    let path = angela::db::data_dir(root).join("conversations.db");
    let conn = Connection::open(&path).map_err(|e| e.to_string())?;
    conn.busy_timeout(std::time::Duration::from_secs(5)).map_err(|e| e.to_string())?;
    conn.execute_batch("PRAGMA journal_mode = WAL; PRAGMA foreign_keys = ON;").map_err(|e| e.to_string())?;
    Ok(conn)
}

pub fn with<T>(root: &Path, f: impl FnOnce(&Connection) -> T) -> Result<T, String> {
    let nested = IN_DB.with(|v| v.get());
    let guard = if nested {
        None
    } else {
        let g = LOCK.lock().map_err(|e| e.to_string())?;
        IN_DB.with(|v| v.set(true));
        Some(g)
    };
    let conn = open(root);
    let out = conn.map(|c| f(&c));
    if guard.is_some() {
        IN_DB.with(|v| v.set(false));
    }
    out
}

pub fn migrate(root: &Path) -> Result<(), String> {
    // angela owns the base schema (agents, conversation, ...); make sure those
    // tables exist before migrations that ALTER them.
    let _ = angela::db::open(root);
    with(root, |conn| {
        // Schema migrations rebuild tables (e.g. repos for per-scope uniqueness);
        // foreign keys are toggled off for the duration so DROP TABLE does not
        // cascade into referencing rows. PRAGMA foreign_keys is a no-op inside
        // a transaction, hence set here before the per-migration BEGIN.
        let _ = conn.execute_batch("PRAGMA foreign_keys = OFF;");
        conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS chat_migrations (
                id         TEXT PRIMARY KEY,
                checksum   TEXT NOT NULL,
                applied_at TEXT NOT NULL
            );",
        )
        .map_err(|e| e.to_string())?;
        let mut known = std::collections::HashMap::new();
        {
            let mut st = conn
                .prepare("SELECT id, checksum FROM chat_migrations")
                .map_err(|e| e.to_string())?;
            let rows = st
                .query_map([], |r| {
                    Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?))
                })
                .map_err(|e| e.to_string())?;
            for row in rows.flatten() {
                known.insert(row.0, row.1);
            }
        }
        for (id, sql) in MIGRATIONS {
            let mut hasher = Sha256::new();
            hasher.update(sql.as_bytes());
            let checksum = format!("{:x}", hasher.finalize());
            match known.get(*id) {
                Some(prev) if *prev == checksum => continue,
                Some(_) => return Err(format!("chat migration checksum drift for {id}")),
                None => {}
            }
            conn.execute_batch("BEGIN IMMEDIATE;").map_err(|e| e.to_string())?;
            let done = conn.execute_batch(sql).and_then(|()| {
                conn.execute(
                    "INSERT INTO chat_migrations (id, checksum, applied_at) VALUES (?1, ?2, ?3)",
                    rusqlite::params![id, checksum, now_iso()],
                )
                .map(|_| ())
            });
            match done {
                Ok(()) => {
                    conn.execute_batch("COMMIT;").map_err(|e| e.to_string())?;
                }
                Err(e) => {
                    let _ = conn.execute_batch("ROLLBACK;");
                    let _ = conn.execute_batch("PRAGMA foreign_keys = ON;");
                    return Err(format!("chat migration {id} failed: {e}"));
                }
            }
        }
        let _ = conn.execute_batch("PRAGMA foreign_keys = ON;");
        Ok(())
    })?
}

pub fn now_iso() -> String {
    chrono::Utc::now().to_rfc3339_opts(chrono::SecondsFormat::Millis, true)
}

pub fn parse_json(text: &str) -> Value {
    serde_json::from_str(text).unwrap_or(Value::Null)
}


/// Mirror teams.yaml members into the team_members cache table (best effort),
/// and ensure every listed member has a principal account so admins see the
/// full roster before a member's first sign-in.
pub fn sync_team_members(root: &Path) {
    crate::teams::sync_cache(root);
    let ident = crate::api::angela(0).state.store.identity();
    for (team, activity) in crate::teams::scope_pairs(root) {
        for (user, _role) in crate::teams::members_of(root, &team) {
            let _ = activity;
            if user.is_empty() || ident.user_by_name(&user).is_some() {
                continue;
            }
            let _ = ident.create_user(&user, &user);
        }
    }
}
