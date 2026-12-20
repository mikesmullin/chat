// page — the reusable middle-column page chrome: `uiPage` (padded page
// wrapper), `uiPageTitle` (white 15px heading with its icon + trailing action
// slot), and `uiPageAction` (the header action button). Every middle-column
// page reuses these so padding, heading style and icon/text gap can never
// drift apart again.
use rustex1_kit::h::{m, Node};
use rustex1_kit::mjs::{self, Def};

use crate::css;

pub const PAGE: &str = "uiPage";
pub const TITLE: &str = "uiPageTitle";
pub const ACTION: &str = "uiPageAction";
pub const TOOLBAR: &str = "uiPageToolbar";

pub const CSS: &str = r#"
:is(#sb, #home) .page-head {
  display: flex; align-items: center; gap: 8px; flex-wrap: wrap;
  min-width: 0;
  position: sticky;
  top: calc(-1 * var(--page-pad-y, 0px));
  z-index: 2;
  margin: calc(-1 * var(--page-pad-y, 0px)) calc(-1 * var(--page-pad-x, 0px)) 0;
  padding: var(--page-pad-y, 0px) var(--page-pad-x, 0px) 0;
  background-color: var(--panel);
}
:is(#sb, #home) .page-head-title {
  flex: 1 1 auto; min-width: 0;
  display: inline-flex; align-items: center; gap: 8px;
  font-size: 15px; font-weight: 700; color: var(--text); line-height: 1.4;
  background-color: var(--panel);
}
:is(#sb, #home) .page-head-title .ph {
  font-size: 16px; line-height: 1; color: inherit;
}
:is(#sb, #home) .page-action {
  flex: 0 0 auto;
  display: inline-flex; align-items: center; gap: 5px;
  padding: 4px 8px; border: 1px solid var(--border); border-radius: 8px;
  background: var(--panel-2); color: var(--muted); font: inherit; font-size: 12px;
  cursor: pointer; white-space: nowrap;
}
:is(#sb, #home) .page-action:hover { color: var(--text); border-color: var(--accent); }
:is(#sb, #home) .page-action.primary {
  color: var(--accent); border-color: color-mix(in srgb, var(--accent) 50%, transparent);
}
:is(#sb, #home) .page-action[disabled] { opacity: .5; cursor: default; }
:is(#sb, #home) .page-action .ph { font-size: 13px; line-height: 1; }
:is(#sb, #home) .page-action:empty { display: none; }
:is(#sb, #home) .page-toolbar {
  display: flex; align-items: center; gap: 6px; flex-wrap: wrap;
  min-width: 0;
  position: sticky;
  top: calc(-1 * var(--page-pad-y, 0px));
  z-index: 3;
  margin: calc(-1 * var(--page-pad-y, 0px)) calc(-1 * var(--page-pad-x, 0px)) 0;
  padding: var(--page-pad-y, 0px) var(--page-pad-x, 0px) 0;
  background-color: var(--panel);
}
:is(#sb, #home) .page-toolbar + .page-head {
  top: 28px;
  margin-top: 0;
  padding-top: 0;
}
/* Page content wrappers align their heading row with a 12px gap. */
:is(#sb, #home) .repos-menu,
:is(#sb, #home) .worktrees-menu,
:is(#sb, #home) .prs-menu,
:is(#sb, #home) .jobs-menu,
:is(#sb, #home) .pipelines-menu,
:is(#sb, #home) .mcp-menu,
:is(#sb, #home) .sandboxes-menu,
:is(#sb, #home) .inbox-menu {
  display: flex; flex-direction: column; gap: 12px; min-width: 0;
}
"#;

/// Padded middle-column page wrapper (root `<div class="home-page page-pad">`).
pub fn page() -> Node {
    Node::host(PAGE, &[])
}

/// Page heading: white bold label with a Phosphor icon; extra children go in
/// the trailing action slot.
pub fn title(label: &str, icon: &str) -> Node {
    let mut attrs: Vec<(&str, &str)> = vec![("label", label)];
    if !icon.is_empty() {
        attrs.push(("icon", icon));
    }
    Node::host(TITLE, &attrs)
}

/// Page heading with JS expressions for dynamic label/icon.
pub fn title_expr(label_expr: &str, icon_expr: &str) -> Node {
    Node::host_bound(TITLE, &[("label", label_expr), ("icon", icon_expr)])
}

/// Optional page toolbar row rendered above the heading.
pub fn toolbar(kids: Vec<Node>) -> Node {
    Node::host(TOOLBAR, &[]).kids(kids)
}

/// Header action button. `variant` is "" or "primary"; `tip` is the hover
/// tooltip / aria-label (falls back to `label`).
pub fn action(label: &str, icon: &str, variant: &str, tip: &str) -> Node {
    let mut attrs: Vec<(&str, &str)> = Vec::new();
    if !label.is_empty() {
        attrs.push(("label", label));
    }
    if !icon.is_empty() {
        attrs.push(("icon", icon));
    }
    if !variant.is_empty() {
        attrs.push(("variant", variant));
    }
    if !tip.is_empty() {
        attrs.push(("tip", tip));
    }
    Node::host(ACTION, &attrs)
}

/// Header action button with a JS expression for the dynamic label.
pub fn action_expr(label_expr: &str, icon: &str, variant: &str, tip: &str) -> Node {
    let mut node = Node::host(ACTION, &[]).bind("label", label_expr);
    if !tip.is_empty() {
        node = node.attr("tip", tip);
    }
    if !icon.is_empty() {
        node = node.attr("icon", icon);
    }
    if !variant.is_empty() {
        node = node.attr("variant", variant);
    }
    node
}

pub fn demo() -> Node {
    m("div")
        .class("home-page page-pad")
        .kids(vec![
            toolbar(vec![]),
            title("Page Title", "robot").kids(vec![action("New thing", "plus", "primary", "create one")]),
            m("p").child(rustex1_kit::h::lit("Page body content.")),
        ])
}

pub fn register() {
    css::inject("page", CSS);
    let mut p = Def::new().named(PAGE);
    p.prop_bool("pad", true).tree(
        m("div")
            .class("home-page")
            .bind("class", "(pad ? 'page-pad' : '')")
            .child(m("slot")),
    );
    mjs::component(PAGE, &p.finish());

    let mut t = Def::new().named(TITLE);
    t.prop_str("label", "")
        .prop_str("icon", "")
        .tree(
            m("div").class("page-head").kids(vec![
                m("div").class("page-head-title").kids(vec![
                    m("i")
                        .class("ph")
                        .bind("class", "(icon ? 'ph-' + icon : '')")
                        .show("icon"),
                    m("span").text("label"),
                ]),
                m("slot"),
            ]),
        );
    mjs::component(TITLE, &t.finish());

    let mut tb = Def::new().named(TOOLBAR);
    tb.tree(m("div").class("page-toolbar").child(m("slot")));
    mjs::component(TOOLBAR, &tb.finish());

    let mut a = Def::new().named(ACTION);
    a.prop_str("label", "")
        .prop_str("icon", "")
        .prop_str("variant", "")
        .prop_str("tip", "")
        .tree(
            m("button")
                .class("page-action")
                .attr("type", "button")
                .bind("class", "(variant || '')")
                .bind("title", "(tip || label || '')")
                .bind("aria-label", "(tip || label || '')")
                .kids(vec![
                    m("i")
                        .class("ph")
                        .bind("class", "(icon ? 'ph-' + icon : '')")
                        .show("icon"),
                    m("span").show("label").text("label"),
                ]),
        );
    mjs::component(ACTION, &a.finish());
}
