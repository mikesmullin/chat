//! Central `ToolCard` registry and dispatcher.
//!
//! All specialized tool cards live in one declarative table (`SPECS`). Any tool
//! call whose function name does not match a specialized entry automatically
//! falls back to the generic `tool_call_card`.
//!
//! To add a new specialized tool card:
//! 1. Create its component module extending `card::render(...)` (or `tool_call_card::card(...)`).
//! 2. Add ONE `ToolSpec` entry to `SPECS` below.
//!
//! `session.rs` and `tool_group_card.rs` delegate kind mapping, default-level
//! propagation, partial-state support, icons, group summaries, preparation, and
//! rendering through this module — zero duplicated `match` tables elsewhere.

use rustex1_kit::h::Node;
use rustex1_kit::js;
use wasm_bindgen::JsValue;

use crate::components::{
    approval_card, ask_card, slack_tool_card, tool_bash_card, tool_browser_evaluate_card,
    tool_browser_open_card, tool_call_card, tool_codemode_card, tool_label_card, tool_vcs_pr_card,
};

pub struct ToolSpec {
    /// Row `kind` value for this specialized card.
    pub kind: &'static str,
    /// Tool function names routed to this `kind` during `pair_tool_rows`.
    pub tool_names: &'static [&'static str],
    /// Whether raw `tool_call` rows of this kind participate in `tool_call` + `tool_result` pairing.
    pub pairable: bool,
    /// Phosphor icon name used for single-kind `ToolGroup` headings.
    pub icon: &'static str,
    /// `false` skips `partial` and cycles strictly `collapsed <-> expanded`.
    pub has_partial: bool,
    /// Per-instance default fold level (`"collapsed"` or `"expanded"`).
    pub default_level: fn(&JsValue) -> &'static str,
    /// Prepare row display fields after pairing.
    pub prepare: fn(&JsValue),
    /// Long phrase for `n` invocations (used in `work_group` / phrases).
    pub phrase: fn(usize, bool) -> String,
    /// Concise pluralized count for `ToolGroup` headings (e.g. `"1 speech"`, `"2 asks"`).
    pub brief: fn(usize) -> String,
    /// Render the card node(s) gated on `{v}.kind === KIND`.
    pub parts: fn(&str, &str) -> Vec<Node>,
}

fn default_collapsed(_row: &JsValue) -> &'static str {
    "collapsed"
}

fn default_expanded(_row: &JsValue) -> &'static str {
    "expanded"
}

fn default_ask(row: &JsValue) -> &'static str {
    if js::get_bool(row, "answered") {
        "collapsed"
    } else {
        "expanded"
    }
}

fn default_approval(row: &JsValue) -> &'static str {
    if js::get_str(row, "status") == "pending" {
        "expanded"
    } else {
        "collapsed"
    }
}

fn noop_prepare(_row: &JsValue) {}

/// Authoritative registry of all specialized `ToolCard` subcomponents.
pub const SPECS: &[ToolSpec] = &[
    ToolSpec {
        kind: slack_tool_card::KIND,
        tool_names: &["slack__webhook_reply", "slack__speak", "scv__slack_speak"],
        pairable: true,
        icon: slack_tool_card::ICON,
        has_partial: true,
        default_level: default_expanded,
        prepare: slack_tool_card::prepare,
        phrase: slack_tool_card::phrase,
        brief: slack_tool_card::brief,
        parts: slack_tool_card::parts,
    },
    ToolSpec {
        kind: ask_card::KIND,
        tool_names: &[],
        pairable: false,
        icon: ask_card::ICON,
        has_partial: false,
        default_level: default_ask,
        prepare: noop_prepare,
        phrase: ask_card::phrase,
        brief: ask_card::brief,
        parts: ask_card::parts,
    },
    ToolSpec {
        kind: approval_card::KIND,
        tool_names: &[],
        pairable: false,
        icon: approval_card::ICON,
        has_partial: true,
        default_level: default_approval,
        prepare: noop_prepare,
        phrase: approval_card::phrase,
        brief: approval_card::brief,
        parts: approval_card::parts,
    },
    ToolSpec {
        kind: tool_label_card::KIND,
        tool_names: &["chat__label"],
        pairable: true,
        icon: tool_label_card::ICON,
        has_partial: false,
        default_level: default_expanded,
        prepare: tool_label_card::prepare,
        phrase: tool_label_card::phrase,
        brief: tool_label_card::brief,
        parts: tool_label_card::parts,
    },
    ToolSpec {
        kind: tool_bash_card::KIND,
        tool_names: &["bash", "term_local__bash", "sandbox__bash"],
        pairable: true,
        icon: tool_bash_card::ICON,
        has_partial: true,
        default_level: default_collapsed,
        prepare: tool_bash_card::prepare,
        phrase: tool_bash_card::phrase,
        brief: tool_bash_card::brief,
        parts: tool_bash_card::parts,
    },
    ToolSpec {
        kind: tool_codemode_card::KIND,
        tool_names: &["codemode"],
        pairable: true,
        icon: tool_codemode_card::ICON,
        has_partial: true,
        default_level: default_collapsed,
        prepare: tool_codemode_card::prepare,
        phrase: tool_codemode_card::phrase,
        brief: tool_codemode_card::brief,
        parts: tool_codemode_card::parts,
    },
    ToolSpec {
        kind: tool_browser_evaluate_card::KIND,
        tool_names: &["sandbox__browser_evaluate"],
        pairable: true,
        icon: tool_browser_evaluate_card::ICON,
        has_partial: true,
        default_level: default_collapsed,
        prepare: tool_browser_evaluate_card::prepare,
        phrase: tool_browser_evaluate_card::phrase,
        brief: tool_browser_evaluate_card::brief,
        parts: tool_browser_evaluate_card::parts,
    },
    ToolSpec {
        kind: tool_browser_open_card::KIND,
        tool_names: &["sandbox__browser_open"],
        pairable: true,
        icon: tool_browser_open_card::ICON,
        has_partial: true,
        default_level: default_collapsed,
        prepare: tool_browser_open_card::prepare,
        phrase: tool_browser_open_card::phrase,
        brief: tool_browser_open_card::brief,
        parts: tool_browser_open_card::parts,
    },
    ToolSpec {
        kind: tool_vcs_pr_card::KIND,
        tool_names: &["chat__vcs_open_pr"],
        pairable: true,
        icon: tool_vcs_pr_card::ICON,
        has_partial: true,
        default_level: default_collapsed,
        prepare: tool_vcs_pr_card::prepare,
        phrase: tool_vcs_pr_card::phrase,
        brief: tool_vcs_pr_card::brief,
        parts: tool_vcs_pr_card::parts,
    },
];

pub fn spec_by_kind(kind: &str) -> Option<&'static ToolSpec> {
    SPECS.iter().find(|s| s.kind == kind)
}

/// Map a tool function name to its specialized `kind`, or the generic `tool_call` fallback.
pub fn kind_for(name: &str) -> &'static str {
    SPECS
        .iter()
        .find(|s| s.tool_names.contains(&name))
        .map(|s| s.kind)
        .unwrap_or(tool_call_card::KIND)
}

/// True for any `tool_call` + `tool_result` pairable tool kind (generic or specialized).
pub fn is_pairable_kind(kind: &str) -> bool {
    kind == tool_call_card::KIND
        || spec_by_kind(kind).map(|s| s.pairable).unwrap_or(false)
}

/// True for any tool card kind that belongs inside `WorkGroup` / `ToolGroup`.
pub fn is_work_kind(kind: &str) -> bool {
    kind == tool_call_card::KIND || spec_by_kind(kind).is_some()
}

/// Whether this tool kind supports the `partial` fold state (`false` = 2-state only).
pub fn has_partial(kind: &str) -> bool {
    spec_by_kind(kind).map(|s| s.has_partial).unwrap_or(true)
}

/// Per-instance default fold level for a tool card row.
pub fn default_level(row: &JsValue) -> &'static str {
    let kind = js::get_str(row, "kind");
    spec_by_kind(&kind)
        .map(|s| (s.default_level)(row))
        .unwrap_or("collapsed")
}

/// Prepare display fields on a pairable tool card row.
pub fn prepare(kind: &str, row: &JsValue) {
    match spec_by_kind(kind) {
        Some(spec) => (spec.prepare)(row),
        None => tool_call_card::prepare(row),
    }
    tool_call_card::finish_row(row);
}

pub fn icon(kind: &str) -> &'static str {
    spec_by_kind(kind)
        .map(|s| s.icon)
        .unwrap_or(tool_call_card::ICON)
}

pub fn phrase(kind: &str, name: &str, n: usize, running: bool) -> String {
    match spec_by_kind(kind) {
        Some(spec) => (spec.phrase)(n, running),
        None => tool_call_card::phrase(name, n, running),
    }
}

pub fn brief(kind: &str, name: &str, n: usize) -> String {
    match spec_by_kind(kind) {
        Some(spec) => (spec.brief)(n),
        None => tool_call_card::brief(name, n),
    }
}

/// Emit all tool cards (specialized subcomponents + generic fallback) for row `v`.
pub fn parts(st: &str, v: &str) -> Vec<Node> {
    let mut out = tool_call_card::parts(st, v);
    for spec in SPECS {
        out.extend((spec.parts)(st, v));
    }
    out
}
