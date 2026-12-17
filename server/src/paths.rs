use std::path::{Path, PathBuf};

pub const DEFAULT_DATA_DIRNAME: &str = ".factory";

pub fn data_dirname() -> String {
    match std::env::var("ANGELA_DATA_DIRNAME") {
        Ok(v) if !v.trim().is_empty() => v.trim().to_string(),
        _ => DEFAULT_DATA_DIRNAME.to_string(),
    }
}

pub fn data_dir(root: impl AsRef<Path>) -> PathBuf {
    angela::db::data_dir(root.as_ref())
}
