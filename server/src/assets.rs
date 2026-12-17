use include_dir::{include_dir, Dir};

static WEB: Dir<'static> = include_dir!("$CARGO_MANIFEST_DIR/../web");
static KIT_WEB: Dir<'static> = include_dir!("$CARGO_MANIFEST_DIR/../vendor/rustex1/kit/web");
static RUSTEX1_JSON: &str = include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/../rustex1.json"));

/// Embedded static roots, served straight from the binary by the devserver in
/// production (single-binary) mode — nothing is extracted to disk. Order
/// matches `statics` in rustex1.json: the app's `web/` tree first, then the
/// kit web dir.
pub fn embedded_roots() -> Vec<Dir<'static>> {
    vec![WEB.clone(), KIT_WEB.clone()]
}

/// The embedded rustex1.json. A production build has no source tree on disk
/// to discover the config from, so the server config is built from this.
pub fn rustex1_json() -> &'static str {
    RUSTEX1_JSON
}