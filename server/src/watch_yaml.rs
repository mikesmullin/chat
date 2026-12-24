//! Watches `.factory/**/*.yaml` for changes and reloads the sqlite caches.
//!
//! Polling keeps this dependency-free and reliable across editors that write
//! via rename/replace: we compare (path, mtime, size) snapshots every tick.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

const POLL: Duration = Duration::from_millis(400);
const SETTLE: Duration = Duration::from_millis(120);

fn is_skipped_dir(name: &str) -> bool {
    matches!(name, "artifacts" | "worktrees" | "bin" | "vcs") || name.starts_with('.')
}

fn walk(dir: &Path, out: &mut BTreeMap<PathBuf, (u64, u64)>) {
    let Ok(entries) = std::fs::read_dir(dir) else { return };
    for entry in entries.flatten() {
        let path = entry.path();
        let name = entry.file_name().to_string_lossy().to_string();
        if path.is_symlink() {
            continue;
        }
        if path.is_dir() {
            if !is_skipped_dir(&name) {
                walk(&path, out);
            }
            continue;
        }
        let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("");
        if ext != "yaml" && ext != "yml" {
            continue;
        }
        let Ok(meta) = entry.metadata() else { continue };
        let mtime = meta
            .modified()
            .ok()
            .and_then(|t| t.duration_since(SystemTime::UNIX_EPOCH).ok())
            .map(|d| d.as_nanos() as u64)
            .unwrap_or(0);
        out.insert(path, (mtime, meta.len()));
    }
}

fn snapshot(data_dir: &Path) -> BTreeMap<PathBuf, (u64, u64)> {
    let mut out = BTreeMap::new();
    walk(data_dir, &mut out);
    out
}

fn reload(root: &Path, changed: &[PathBuf]) {
    eprintln!(
        "watch: {} yaml file(s) changed — reloading caches",
        changed.len()
    );
    crate::db::sync_team_members(root);
    crate::projects_disk::sync(root).ok();
    crate::agents_files::sync_from_disk(root);
    if let Err(e) = crate::jobs::registry::sync_from_disk(root) {
        eprintln!("watch: jobs reload failed: {}", e.message);
    }
    crate::factory::registry::sync_from_disk(root);
    let _ = crate::db::with(root, |c| {
        crate::vcs::repos_yaml::sync(c, root);
    });
    crate::automations::ensure_schedules(root);
    crate::events::bump_sessions();
    crate::events::bump_jobs();
    crate::events::bump_prs();
    crate::events::bump_queues();
    crate::events::bump_targets();
}

pub fn start(root: PathBuf) {
    let data_dir = crate::paths::data_dir(&root);
    let initial = snapshot(&data_dir);
    std::thread::spawn(move || {
        let mut last = initial;
        loop {
            std::thread::sleep(POLL);
            let current = snapshot(&data_dir);
            if current == last {
                continue;
            }
            // Let editors settle (write + rename or multi-file saves).
            std::thread::sleep(SETTLE);
            let settled = snapshot(&data_dir);
            let changed: Vec<PathBuf> = settled
                .iter()
                .filter(|(p, v)| last.get(*p) != Some(*v))
                .map(|(p, _)| p.clone())
                .chain(
                    last.keys()
                        .filter(|p| !settled.contains_key(*p))
                        .cloned(),
                )
                .collect();
            last = settled;
            if changed.is_empty() {
                continue;
            }
            reload(&root, &changed);
        }
    });
}
