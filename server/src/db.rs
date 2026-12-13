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
        "0005_factory",
        r#"
CREATE TABLE teams (
  id         TEXT PRIMARY KEY,
  name       TEXT NOT NULL UNIQUE,
  slug       TEXT NOT NULL UNIQUE,
  created_at TEXT NOT NULL,
  updated_at TEXT NOT NULL
);

CREATE TABLE team_members (
  team_id    TEXT NOT NULL REFERENCES teams(id) ON DELETE CASCADE,
  user_id    TEXT NOT NULL,
  role       TEXT NOT NULL DEFAULT 'member'
             CHECK (role IN ('admin','member','viewer')),
  created_at TEXT NOT NULL,
  PRIMARY KEY (team_id, user_id)
);

CREATE TABLE factories (
  id             TEXT PRIMARY KEY,
  team_id        TEXT NOT NULL REFERENCES teams(id) ON DELETE CASCADE,
  name           TEXT NOT NULL,
  slug           TEXT NOT NULL,
  description    TEXT NOT NULL DEFAULT '',
  source_kind    TEXT NOT NULL CHECK (source_kind IN ('path','inline')),
  source_path    TEXT,
  source_sha     TEXT NOT NULL DEFAULT '',
  schema_version TEXT NOT NULL DEFAULT 'v1alpha2',
  enabled        INTEGER NOT NULL DEFAULT 1,
  created_at     TEXT NOT NULL,
  updated_at     TEXT NOT NULL,
  UNIQUE (team_id, slug)
);

CREATE INDEX idx_factories_team ON factories (team_id);

CREATE TABLE factory_files (
  factory_id TEXT NOT NULL REFERENCES factories(id) ON DELETE CASCADE,
  path       TEXT NOT NULL,
  sha        TEXT NOT NULL DEFAULT '',
  PRIMARY KEY (factory_id, path)
);

CREATE TABLE session_factory (
  session_id TEXT PRIMARY KEY,
  factory_id TEXT NOT NULL REFERENCES factories(id) ON DELETE CASCADE,
  team_id    TEXT NOT NULL REFERENCES teams(id) ON DELETE CASCADE,
  created_at TEXT NOT NULL
);

CREATE INDEX idx_session_factory_factory ON session_factory (factory_id);

CREATE TABLE webhooks (
  id                 TEXT PRIMARY KEY,
  factory_id         TEXT NOT NULL REFERENCES factories(id) ON DELETE CASCADE,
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

CREATE TABLE scorer_verdicts (
  id             INTEGER PRIMARY KEY AUTOINCREMENT,
  run_id         TEXT NOT NULL,
  scorer_id      TEXT NOT NULL,
  factory_id     TEXT NOT NULL REFERENCES factories(id) ON DELETE CASCADE,
  score          REAL NOT NULL DEFAULT 0,
  classification TEXT NOT NULL DEFAULT '',
  pass           INTEGER NOT NULL DEFAULT 0,
  cost_usd       REAL NOT NULL DEFAULT 0,
  duration_ms    INTEGER NOT NULL DEFAULT 0,
  created_at     TEXT NOT NULL,
  UNIQUE (run_id, scorer_id)
);

CREATE INDEX idx_scorer_verdicts_factory ON scorer_verdicts (factory_id, created_at);
CREATE INDEX idx_scorer_verdicts_run ON scorer_verdicts (run_id);
"#,
    ),
    (
        "0006_factory_files_content",
        r#"
ALTER TABLE factory_files ADD COLUMN content TEXT NOT NULL DEFAULT '';

DROP TABLE IF EXISTS scorer_verdicts;
"#,
    ),
    (
        "0007_scorers",
        r#"
CREATE TABLE scorers (
  id             TEXT PRIMARY KEY,
  factory_id     TEXT NOT NULL REFERENCES factories(id) ON DELETE CASCADE,
  slug           TEXT NOT NULL,
  name           TEXT NOT NULL,
  description    TEXT NOT NULL DEFAULT '',
  scope_mode     TEXT NOT NULL DEFAULT 'worker'
                 CHECK (scope_mode IN ('worker','stage','task')),
  scope_ref      TEXT NOT NULL DEFAULT '',
  passing_score  REAL NOT NULL DEFAULT 0.8,
  sampling_rate  REAL NOT NULL DEFAULT 1.0,
  model          TEXT NOT NULL DEFAULT '',
  self_improvement INTEGER NOT NULL DEFAULT 0,
  labels         TEXT NOT NULL DEFAULT '[]',
  enabled        INTEGER NOT NULL DEFAULT 1,
  created_at     TEXT NOT NULL,
  updated_at     TEXT NOT NULL,
  UNIQUE (factory_id, slug)
);

CREATE INDEX idx_scorers_factory ON scorers (factory_id);

CREATE TABLE scorer_verdicts (
  id              INTEGER PRIMARY KEY AUTOINCREMENT,
  factory_id      TEXT NOT NULL REFERENCES factories(id) ON DELETE CASCADE,
  scorer_slug     TEXT NOT NULL,
  source_session  TEXT NOT NULL,
  scoring_session TEXT NOT NULL DEFAULT '',
  result          TEXT NOT NULL DEFAULT '',
  score           REAL NOT NULL DEFAULT 0,
  classification  TEXT NOT NULL DEFAULT '',
  passed          INTEGER NOT NULL DEFAULT 0,
  cost_usd        REAL NOT NULL DEFAULT 0,
  duration_ms     INTEGER NOT NULL DEFAULT 0,
  created_at      TEXT NOT NULL,
  UNIQUE (source_session, scorer_slug)
);

CREATE INDEX idx_verdicts_factory ON scorer_verdicts (factory_id, created_at);
CREATE INDEX idx_verdicts_scorer ON scorer_verdicts (factory_id, scorer_slug, created_at);

CREATE TABLE improvement_suggestions (
  id         TEXT PRIMARY KEY,
  factory_id TEXT NOT NULL REFERENCES factories(id) ON DELETE CASCADE,
  scorer_slug TEXT NOT NULL DEFAULT '',
  title      TEXT NOT NULL,
  body       TEXT NOT NULL DEFAULT '',
  target     TEXT NOT NULL DEFAULT 'code' CHECK (target IN ('code','definition')),
  fails      INTEGER NOT NULL DEFAULT 0,
  run_session TEXT NOT NULL DEFAULT '',
  status     TEXT NOT NULL DEFAULT 'review'
             CHECK (status IN ('review','approved','rejected')),
  created_at TEXT NOT NULL
);

CREATE INDEX idx_suggestions_factory ON improvement_suggestions (factory_id, created_at);

CREATE TABLE benchmark_suites (
  id            TEXT PRIMARY KEY,
  factory_id    TEXT NOT NULL REFERENCES factories(id) ON DELETE CASCADE,
  slug          TEXT NOT NULL,
  name          TEXT NOT NULL,
  description   TEXT NOT NULL DEFAULT '',
  scope_mode    TEXT NOT NULL DEFAULT 'task'
                CHECK (scope_mode IN ('worker','stage','task')),
  scope_ref     TEXT NOT NULL DEFAULT '',
  correctness_scorer TEXT NOT NULL DEFAULT '',
  enabled       INTEGER NOT NULL DEFAULT 1,
  created_at    TEXT NOT NULL,
  updated_at    TEXT NOT NULL,
  UNIQUE (factory_id, slug)
);

CREATE TABLE benchmark_tasks (
  id               TEXT PRIMARY KEY,
  suite_id         TEXT NOT NULL REFERENCES benchmark_suites(id) ON DELETE CASCADE,
  slug             TEXT NOT NULL,
  title            TEXT NOT NULL,
  prompt           TEXT NOT NULL DEFAULT '',
  success_criteria TEXT NOT NULL DEFAULT '',
  tags             TEXT NOT NULL DEFAULT '[]',
  created_at       TEXT NOT NULL,
  UNIQUE (suite_id, slug)
);

CREATE TABLE benchmark_runs (
  id         TEXT PRIMARY KEY,
  suite_id   TEXT NOT NULL REFERENCES benchmark_suites(id) ON DELETE CASCADE,
  factory_id TEXT NOT NULL REFERENCES factories(id) ON DELETE CASCADE,
  state      TEXT NOT NULL DEFAULT 'running'
             CHECK (state IN ('running','success','failure','cancelled')),
  configs    TEXT NOT NULL DEFAULT '[]',
  tasks_count INTEGER NOT NULL DEFAULT 0,
  summary    TEXT NOT NULL DEFAULT '',
  started_at TEXT NOT NULL,
  finished_at TEXT
);

CREATE TABLE benchmark_results (
  id          INTEGER PRIMARY KEY AUTOINCREMENT,
  run_id      TEXT NOT NULL REFERENCES benchmark_runs(id) ON DELETE CASCADE,
  config      TEXT NOT NULL,
  correctness REAL NOT NULL DEFAULT 0,
  cost_usd    REAL NOT NULL DEFAULT 0,
  duration_ms INTEGER NOT NULL DEFAULT 0,
  trials      INTEGER NOT NULL DEFAULT 0,
  passed      INTEGER NOT NULL DEFAULT 0
);

CREATE INDEX idx_bench_results_run ON benchmark_results (run_id);
"#,
    ),
    (
        "0008_definitions_on_disk",
        r#"
CREATE TABLE bench_runs_new (
  id             TEXT PRIMARY KEY,
  factory_id     TEXT NOT NULL REFERENCES factories(id) ON DELETE CASCADE,
  suite_slug     TEXT NOT NULL,
  state          TEXT NOT NULL DEFAULT 'running'
                 CHECK (state IN ('running','success','failure','cancelled')),
  configs        TEXT NOT NULL DEFAULT '[]',
  tasks_count    INTEGER NOT NULL DEFAULT 0,
  summary        TEXT NOT NULL DEFAULT '',
  definition_sha TEXT NOT NULL DEFAULT '',
  started_at     TEXT NOT NULL,
  finished_at    TEXT
);

INSERT INTO bench_runs_new (id, factory_id, suite_slug, state, configs, tasks_count, summary, started_at, finished_at)
  SELECT r.id, r.factory_id, COALESCE(s.slug, ''), r.state, r.configs, r.tasks_count, r.summary, r.started_at, r.finished_at
  FROM benchmark_runs r LEFT JOIN benchmark_suites s ON s.id = r.suite_id;

CREATE TABLE bench_results_new (
  id          INTEGER PRIMARY KEY AUTOINCREMENT,
  run_id      TEXT NOT NULL REFERENCES bench_runs_new(id) ON DELETE CASCADE,
  config      TEXT NOT NULL,
  correctness REAL NOT NULL DEFAULT 0,
  cost_usd    REAL NOT NULL DEFAULT 0,
  duration_ms INTEGER NOT NULL DEFAULT 0,
  trials      INTEGER NOT NULL DEFAULT 0,
  passed      INTEGER NOT NULL DEFAULT 0
);

INSERT INTO bench_results_new (id, run_id, config, correctness, cost_usd, duration_ms, trials, passed)
  SELECT id, run_id, config, correctness, cost_usd, duration_ms, trials, passed FROM benchmark_results;

DROP TABLE benchmark_results;
DROP TABLE benchmark_runs;
DROP TABLE benchmark_tasks;
DROP TABLE benchmark_suites;
ALTER TABLE bench_runs_new RENAME TO benchmark_runs;
ALTER TABLE bench_results_new RENAME TO benchmark_results;
CREATE INDEX idx_bench_results_run ON benchmark_results (run_id);
CREATE INDEX idx_bench_runs_suite ON benchmark_runs (factory_id, suite_slug, started_at);

DROP TABLE scorers;
DROP TABLE factory_files;
DROP TABLE webhooks;

CREATE TABLE webhook_deliveries (
  id          INTEGER PRIMARY KEY AUTOINCREMENT,
  factory_id  TEXT NOT NULL REFERENCES factories(id) ON DELETE CASCADE,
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
  factory_id  TEXT NOT NULL REFERENCES factories(id) ON DELETE CASCADE,
  name        TEXT NOT NULL,
  last_run_at TEXT,
  next_run_at INTEGER NOT NULL DEFAULT 0,
  last_run_id INTEGER,
  PRIMARY KEY (factory_id, name)
);

ALTER TABLE runs ADD COLUMN factory_id TEXT;
ALTER TABLE runs ADD COLUMN definition_sha TEXT;
ALTER TABLE runs ADD COLUMN created_by TEXT;
ALTER TABLE runs ADD COLUMN title TEXT;
CREATE INDEX idx_runs_factory ON runs (factory_id, id DESC);
"#,
    ),
    (
        "0009_run_sessions",
        r#"
ALTER TABLE runs ADD COLUMN session_id TEXT;
CREATE INDEX idx_runs_session ON runs (session_id);
"#,
    ),
    (
        "0010_asks",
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
        "0011_tasks",
        r#"
CREATE TABLE run_tasks (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  run_id INTEGER NOT NULL,
  stage_path TEXT NOT NULL,
  stage_title TEXT NOT NULL DEFAULT '',
  worker TEXT NOT NULL DEFAULT '',
  prompt TEXT NOT NULL DEFAULT '',
  session_id TEXT,
  state TEXT NOT NULL DEFAULT 'idle',
  error TEXT,
  created_at TEXT NOT NULL,
  started_at TEXT,
  ended_at TEXT
);
CREATE INDEX idx_run_tasks_run ON run_tasks (run_id);
CREATE INDEX idx_run_tasks_session ON run_tasks (session_id);
CREATE TABLE task_messages (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  session_id TEXT NOT NULL,
  summary TEXT NOT NULL,
  detail TEXT NOT NULL DEFAULT '',
  delivered INTEGER NOT NULL DEFAULT 0,
  created_at TEXT NOT NULL
);
CREATE INDEX idx_task_messages_session ON task_messages (session_id, delivered);
CREATE TABLE session_outcomes (
  session_id TEXT PRIMARY KEY,
  state TEXT NOT NULL,
  error TEXT,
  at TEXT NOT NULL
);
"#,
    ),
];

pub fn open(root: &Path) -> Result<Connection, String> {
    let path = root.join(".angela").join("conversations.db");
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
    with(root, |conn| {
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
                    return Err(format!("chat migration {id} failed: {e}"));
                }
            }
        }
        Ok(())
    })?
}

pub fn now_iso() -> String {
    chrono::Utc::now().to_rfc3339_opts(chrono::SecondsFormat::Millis, true)
}

pub fn parse_json(text: &str) -> Value {
    serde_json::from_str(text).unwrap_or(Value::Null)
}
