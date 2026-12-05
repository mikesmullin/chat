use rustex1_kit::h::{lit, m, Node};

const ALL: [&str; 4] = ["idle", "running", "success", "fail"];

use crate::components::rail_head;
use crate::css;

fn filter_toggle(st: &str) -> Node {
    m("div")
        .class("inbox-filter rail-middle")
        .bind(
            "class",
            &format!("('inbox-filter rail-middle' + ({st}.filtersOpen ? ' is-open' : ''))"),
        )
        .kids(vec![m("button")
            .class("rail-add")
            .attr("type", "button")
            .attr("title", "Filter items")
            .attr("aria-label", "Filter items")
            .on("click", &format!("{st}.toggleFiltersOpen()"))
            .child(Node::icon("funnel"))])
}

fn filter_pill(st: &str, value: &str) -> Node {
    m("button")
        .class("filter-pill")
        .attr("type", "button")
        .bind(
            "class",
            &format!(
                "('filter-pill' + ({st}.itemFilters.indexOf('{value}') >= 0 ? ' on' : ''))"
            ),
        )
        .on("click", &format!("{st}.toggleItemFilter('{value}')"))
        .child(lit(value))
}

fn filter_pill_all(st: &str) -> Node {
    let expr = format!(
        "['{}'].every((s) => {st}.itemFilters.indexOf(s) >= 0)",
        ALL.join("','")
    );
    m("button")
        .class("filter-pill")
        .attr("type", "button")
        .bind("class", &format!("('filter-pill' + ({expr} ? ' on' : ''))"))
        .on("click", &format!("{st}.toggleAllFilters()"))
        .child(lit("all"))
}

fn filter_pills(st: &str) -> Node {
    m("div")
        .class("filter-pills")
        .show(&format!("{st}.filtersOpen"))
        .kids(vec![
            filter_pill_all(st),
            filter_pill(st, "idle"),
            filter_pill(st, "running"),
            filter_pill(st, "success"),
            filter_pill(st, "fail"),
        ])
}

/// Folder groups and their items render as one flat project-tree-style
/// list: a folder row (caret + folder-open/folder icon + name + waiting
/// count) followed, when expanded, by its items indented one step as
/// leaf rows (state dot + body + age), exactly like sessions sit under
/// their project.
fn tree(st: &str) -> Node {
    m("div")
        .class("ptree-list")
        .show("$store.home.inboxOpen")
        .kids(vec![
            m("div")
                .for_each(&format!("r in {st}.rows()"))
                .key("r.key")
                .bind("style", "('--d:' + r.depth)")
                .bind(
                    "class",
                    &format!(
                        "('ptree-row' + (r.kind === 'item' ? ' is-session is-leaf' : '') \
                         + (r.open ? ' is-open' : '') \
                         + (r.kind === 'folder' && {st}.folderOpen \
                            && {st}.selectedFolder === r.name ? ' is-current' : '') \
                         + (r.kind === 'item' && {st}.itemEditing === ('' + r.id) ? ' is-current' : ''))"
                    ),
                )
                .on(
                    "click",
                    &format!(
                        "(r.kind === 'folder' \
                            ? {st}.toggleFolder(r.name) \
                            : {st}.toggleItemEdit(r.id))"
                    ),
                )
                .kids(vec![
                    m("i")
                        .class("ph ph-caret-right ptree-caret")
                        .on("click", &format!("$event.stopPropagation(); {st}.toggleFolder(r.name)")),
                    Node::icon_dyn("r.icon")
                        .class("ph ptree-icon")
                        .iff("r.kind === 'folder'"),
                    m("span")
                        .class("inbox-dot")
                        .bind("class", &format!("'inbox-dot ib-' + r.tone"))
                        .iff("r.kind === 'item'"),
                    m("span")
                        .class("ptree-name")
                        .iff("r.kind === 'folder'")
                        .attr("title", "")
                        .bind("title", "r.name")
                        .on(
                            "click",
                            &format!("$event.stopPropagation(); {st}.openFolderEdit(r.name)"),
                        )
                        .text("r.name"),
                    m("span")
                        .class("ptree-name")
                        .iff("r.kind === 'item'")
                        .bind("title", "r.body")
                        .text("r.body"),
                    m("span")
                        .class("inbox-count")
                        .show("r.kind === 'folder' && r.waiting > 0")
                        .text("r.waiting"),
                    Node::host("uiRelTime", &[])
                        .class("ptree-time relative-timestamp")
                        .bind("at", "r.updatedAt")
                        .iff("r.kind === 'item'"),
                    m("button")
                        .class("inbox-row-btn")
                        .attr("type", "button")
                        .attr("title", "play (enqueue)")
                        .show("r.kind === 'item' && r.manual && r.state === 0")
                        .on(
                            "click",
                            &format!("$event.stopPropagation(); {st}.playItem(r.id)"),
                        )
                        .child(Node::icon("play")),
                ]),
            m("p")
                .class("ptree-empty")
                .show(&format!("{st}.folders.length === 0"))
                .child(lit("No inbox folders yet.")),
        ])
}

pub fn menu(st: &str) -> Node {
    m("div")
        .class("inbox-menu")
        .bind("class", "($store.home.inboxOpen ? '' : 'is-collapsed')")
        .kids(vec![
            rail_head::head_with(
                "Inbox",
                "tray",
                Some(filter_toggle(st)),
                Some((
                    "New inbox folder or item",
                    &format!("{st}.plus()"),
                    "$store.ident.can('inbox.manage')",
                )),
                Some("inbox"),
            ),
            filter_pills(st),
            tree(st),
        ])
}

pub fn register() {
    css::inject(
        "inbox-menu",
        r#"
:is(#sb, #home) .inbox-filter { position: relative; display: inline-flex; flex: 0 0 auto; }
:is(#sb, #home) .inbox-filter.is-open .rail-add { background: var(--panel-2); color: var(--accent); }
:is(#sb, #home) .filter-pills {
  display: flex; flex-wrap: wrap; gap: 4px;
  padding: 2px 8px 6px;
}
:is(#sb, #home) .filter-pill {
  border: 0; border-radius: 999px;
  background: var(--panel-2); color: var(--gray-dim);
  padding: 2px 10px; font: inherit; font-size: 11px; line-height: 16px;
  cursor: pointer;
}
:is(#sb, #home) .filter-pill:hover { color: var(--fg); }
:is(#sb, #home) .filter-pill.on { background: var(--accent); color: #fff; }
:is(#sb, #home) .inbox-dot {
  flex: 0 0 auto; width: 7px; height: 7px; border-radius: 50%;
  background: var(--gray-dim);
}
:is(#sb, #home) .inbox-dot.ib-running { background: var(--accent); }
:is(#sb, #home) .inbox-dot.ib-success { background: var(--pastel-green, #22c55e); }
:is(#sb, #home) .inbox-dot.ib-fail { background: var(--danger, #d9534f); }
:is(#sb, #home) .inbox-count {
  flex: 0 0 auto; font-size: 10.5px; color: var(--gray-dim);
  padding: 0 6px; border-radius: 999px;
  background: var(--panel-2); border: 1px solid var(--border);
}
:is(#sb, #home) .inbox-row-btn {
  flex: 0 0 auto; width: 20px; height: 20px; padding: 0;
  display: inline-flex; align-items: center; justify-content: center;
  border: 0; border-radius: 6px;
  background: transparent; color: var(--gray-dim);
  cursor: pointer; font: inherit; line-height: 1;
}
:is(#sb, #home) .inbox-row-btn:hover { color: var(--fg); background: var(--panel); }
"#,
    );
}