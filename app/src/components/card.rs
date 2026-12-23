//! Base collapsible `Card` component for all transcript cards.
//!
//! Every collapsible card in the session transcript — `GroupCard`, `ToolCard`
//! (and all specialized tool cards), `ReasoningCard`, `AskCard`, `ApprovalCard`,
//! `LabelCard`, and `UserCard` — shares the same state machine and header
//! anatomy defined here:
//!
//! ```text
//! | (icon) (heading) (summary) [trailing]
//! | (content)
//! ```
//!
//! - **States:** `collapsed`, `partial`, `expanded`.
//! - **Default:** configurable per card via `CardOpts::default` (defaults to
//!   `'collapsed'`).
//! - **Partial opt-out:** set `CardOpts::has_partial = false` to cycle strictly
//!   between `collapsed <-> expanded` (skipping `partial`). Individual rows may
//!   also set `row.twoState = true` dynamically when their content is too short
//!   for a distinct partial view.
//! - **Summary:** `.card-summary` is the single-line CSS-ellipsized preview in
//!   the header that appears *only* while `.is-collapsed`.

use rustex1_kit::h::{m, Node};
use rustex1_kit::{js, mjs};
use wasm_bindgen::JsValue;

use crate::css;

pub const CSS: &str = r#"
/* Unified collapsed-only ellipsized summary slot across all Card & GroupCard heads. */
:is(#sb, #home) .card-summary {
  flex: 1 1 auto;
  min-width: 0;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
  color: inherit;
  font-weight: 400;
}
:is(#sb, #home) .card-summary:empty { display: none; }
:is(#sb, #home) .card-summary.is-digest { margin-left: -6px; opacity: .85; }
:is(#sb, #home) .fold-card:not(.is-collapsed) > .fold-head .card-summary,
:is(#sb, #home) .group-card:not(.is-collapsed) > .group-head .card-summary {
  display: none;
}
/* Cards with interactive controls in their body toggle only from the header. */
:is(#sb, #home) .fold-card.fold-interactive { cursor: default; }
:is(#sb, #home) .fold-card.fold-interactive > .fold-head { cursor: pointer; }
"#;

/// Declarative configuration shared by every `Card`.
#[derive(Clone, Copy)]
pub struct CardOpts<'a> {
    /// Additional CSS class(es) on the outer card element.
    pub class: &'a str,
    /// JS expression evaluating to `'collapsed' | 'partial' | 'expanded'`.
    pub default: &'a str,
    /// When `false`, click-to-toggle skips `partial` and cycles strictly
    /// `collapsed <-> expanded`.
    pub has_partial: bool,
    /// When `true`, only `.fold-head` carries the click-to-toggle handler so
    /// buttons/inputs inside `body` never accidentally collapse the card.
    pub head_only_toggle: bool,
    /// JS boolean expression marking the card as failed.
    pub failed: &'a str,
    /// Optional JS expression appending extra class names (e.g. `' is-pending'`).
    pub extra_class: &'a str,
}

impl Default for CardOpts<'static> {
    fn default() -> Self {
        Self {
            class: "",
            default: "'collapsed'",
            has_partial: true,
            head_only_toggle: false,
            failed: "false",
            extra_class: "",
        }
    }
}

/// Canonical JS expression resolving a card's effective fold level:
/// explicit user override (`v.level`) -> `advanced && running` -> `nested` -> card `default`.
pub fn level_expr(v: &str, default: &str) -> String {
    format!(
        "({v}.level || (($store.mode.advanced && {v}.running) ? 'partial' : ({v}.nested ? 'expanded' : {default})))"
    )
}

/// Click expression invoking `toggleCard(id, default, hasPartial)`.
pub fn toggle_expr(st: &str, v: &str, default: &str, has_partial: bool) -> String {
    let hp = if has_partial { "true" } else { "false" };
    format!("{st}.toggleCard({v}.id, {default}, {hp})")
}

/// Standard `Card` header anatomy: `(icon) (heading) (optional collapsed-only summary) [trailing]`.
pub fn head(
    icon: &str,
    heading: Node,
    summary_expr: Option<&str>,
    trailing: Vec<Node>,
) -> Vec<Node> {
    head_dyn(&format!("'ph ph-{icon}'"), heading, summary_expr, trailing)
}

/// Same as `head`, with a dynamic Phosphor icon class expression.
pub fn head_dyn(
    icon_class_expr: &str,
    heading: Node,
    summary_expr: Option<&str>,
    trailing: Vec<Node>,
) -> Vec<Node> {
    let mut out = vec![m("i").bind("class", icon_class_expr), heading];
    if let Some(expr) = summary_expr {
        out.push(m("span").class("card-summary").text(expr));
    }
    out.extend(trailing);
    out
}

/// Render a base `Card` with unified level classes, toggle behavior, and header/body slots.
pub fn render(st: &str, v: &str, opts: CardOpts<'_>, head: Vec<Node>, body: Node) -> Node {
    let lvl = level_expr(v, opts.default);
    let extra = if opts.extra_class.is_empty() {
        String::new()
    } else {
        format!(" + ({})", opts.extra_class)
    };
    let cls_base = if opts.head_only_toggle {
        format!("fold-card fold-lv fold-interactive {}", opts.class)
    } else {
        format!("fold-card fold-lv {}", opts.class)
    };
    let toggle = toggle_expr(st, v, opts.default, opts.has_partial);
    let mut head_node = m("div").class("fold-head").kids(head);
    let mut card_node = m("div")
        .class(cls_base.trim())
        .bind(
            "class",
            &format!(
                "('is-' + {lvl} + ({v}.running ? ' is-running' : '') + ({} ? ' is-failed' : ''){extra})",
                opts.failed
            ),
        );
    if opts.head_only_toggle {
        head_node = head_node
            .attr("title", "Click to expand or collapse")
            .on("click", &toggle);
    } else {
        card_node = card_node
            .attr("title", "Click to expand or collapse")
            .on("click", &toggle);
    }
    card_node.kids(vec![head_node, body])
}

/// Advance a card row's `level` on click, mirroring `level_expr` precedence
/// identically and honoring both static `has_partial` and dynamic `row.twoState`.
pub fn toggle_level(
    row: &JsValue,
    component_default: &str,
    fallback_default: &str,
    has_partial: bool,
    group_kinds: &[&str],
) {
    let advanced = js::get_bool(&mjs::store_ref("mode"), "advanced");
    let running = js::get_bool(row, "running");
    let base = if component_default.is_empty() {
        fallback_default
    } else {
        component_default
    };
    let default = if advanced && running {
        "partial"
    } else if js::get_bool(row, "nested") {
        "expanded"
    } else {
        base
    };
    let current = js::get_str(row, "level");
    let current = if current.is_empty() {
        default.to_string()
    } else {
        current
    };
    let whole_when_partial = group_kinds.contains(&js::get_str(row, "kind").as_str())
        && js::get(row, "moreRows").as_f64().unwrap_or(0.0) == 0.0;
    let two_state = !has_partial || js::get_bool(row, "twoState");
    let next = match current.as_str() {
        "collapsed" if two_state => "expanded",
        "partial" if two_state => "collapsed",
        "collapsed" => "partial",
        "partial" if whole_when_partial => "collapsed",
        "partial" => "expanded",
        _ => "collapsed",
    };
    js::set_str(row, "level", next);
}

pub fn register() {
    css::inject("card", CSS);
}
