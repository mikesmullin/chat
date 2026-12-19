//! Phosphor icon names, parsed from the vendored stylesheet.
//!
//! The icon picker needs the full glyph list; the CSS is the source of truth
//! for which names actually render, so parse it once and cache.

use std::sync::OnceLock;

const CSS: &str = include_str!("../../vendor/rustex1/kit/web/vendor/phosphor/phosphor.css");

fn parse(css: &str) -> Vec<String> {
    let bytes = css.as_bytes();
    let mut out: Vec<String> = Vec::new();
    let mut seen: std::collections::HashSet<String> = std::collections::HashSet::new();
    let mut i = 0;
    while i + 4 <= bytes.len() {
        if &bytes[i..i + 4] == b".ph-" {
            let start = i + 4;
            let mut j = start;
            while j < bytes.len()
                && (bytes[j].is_ascii_lowercase() || bytes[j].is_ascii_digit() || bytes[j] == b'-')
            {
                j += 1;
            }
            if j > start && bytes[j..].starts_with(b":before") {
                let name = &css[start..j];
                if seen.insert(name.to_string()) {
                    out.push(name.to_string());
                }
            }
            i = j;
        } else {
            i += 1;
        }
    }
    out.sort();
    out
}

pub fn names() -> &'static [String] {
    static CACHE: OnceLock<Vec<String>> = OnceLock::new();
    CACHE.get_or_init(|| parse(CSS))
}