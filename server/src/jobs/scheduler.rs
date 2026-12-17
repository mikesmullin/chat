use std::path::Path;

pub fn start(_root: &Path) {}

pub fn ensure_scheduled(root: &Path) {
    if let Err(e) = super::registry::sync_from_disk(root) {
        eprintln!("jobs: sync from disk failed: {}", e.message);
    }
}
