use include_dir::{include_dir, Dir};
use std::path::{Path, PathBuf};

static WEB: Dir<'static> = include_dir!("$CARGO_MANIFEST_DIR/../web");
static KIT_WEB: Dir<'static> = include_dir!("$CARGO_MANIFEST_DIR/../vendor/rustex1/kit/web");
static RUSTEX1_JSON: &str = include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/../rustex1.json"));

const STAMP_FALLBACK: &str = env!("CARGO_PKG_VERSION");

pub fn stamp() -> String {
    match std::env::var("CHAT_BUILD_STAMP") {
        Ok(v) if !v.trim().is_empty() => v.trim().to_string(),
        _ => {
            // Content-based stamp: a rebuilt wasm must re-extract even though
            // the crate version (and rustex1.json) are unchanged.
            let mut h: u64 = 0xcbf29ce484222325;
            let mut mix = |bytes: &[u8]| {
                for b in bytes {
                    h ^= *b as u64;
                    h = h.wrapping_mul(0x100000001b3);
                }
            };
            for p in ["pkg/chat_app_bg.wasm", "pkg/chat_app.js", "index.html"] {
                if let Some(f) = WEB.get_file(p) {
                    mix(f.contents());
                }
            }
            format!("{STAMP_FALLBACK}-{h:016x}")
        }
    }
}

pub fn root(data: &Path) -> PathBuf {
    let dir = data.join(".assets").join(stamp());
    let current = std::fs::read_to_string(dir.join("rustex1.json"))
        .map(|s| s == RUSTEX1_JSON)
        .unwrap_or(false);
    if !current {
        let _ = std::fs::remove_dir_all(&dir);
        match extract(&dir) {
            Ok(()) => eprintln!("chat: embedded assets extracted to {}", dir.display()),
            Err(e) => eprintln!("chat: cannot extract embedded assets to {}: {e}", dir.display()),
        }
    }
    // Prune superseded asset extractions.
    if let Ok(entries) = std::fs::read_dir(data.join(".assets")) {
        for e in entries.flatten() {
            if e.path() != dir {
                let _ = std::fs::remove_dir_all(e.path());
            }
        }
    }
    dir
}

fn extract(dir: &Path) -> std::io::Result<()> {
    std::fs::create_dir_all(dir)?;
    let web = dir.join("web");
    std::fs::create_dir_all(&web)?;
    WEB.extract(&web)?;
    let kit = dir.join("vendor/rustex1/kit/web");
    std::fs::create_dir_all(&kit)?;
    KIT_WEB.extract(&kit)?;
    std::fs::write(dir.join("rustex1.json"), RUSTEX1_JSON)
}
