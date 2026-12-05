use rustex1_kit::h::{lit, m, Node};

use crate::components::{pr_card, rail_head, vcs};
use crate::css;

pub const CSS: &str = r#"
:is(#sb, #home) .prs-filter { position: relative; display: inline-flex; flex: 0 0 auto; }
:is(#sb, #home) .prs-filter.is-open .rail-add { background: var(--panel-2); color: var(--accent); }
.prs-menu-demo { width: 300px; }
"#;

fn filter_toggle() -> Node {
    let st = vcs::EXPR;
    m("div")
        .class("prs-filter rail-middle")
        .bind(
            "class",
            &format!("('prs-filter rail-middle' + ({st}.filtersOpen ? ' is-open' : ''))"),
        )
        .kids(vec![m("button")
            .class("rail-add")
            .attr("type", "button")
            .attr("title", "Filter pull requests")
            .attr("aria-label", "Filter pull requests")
            .on("click", &format!("{st}.toggleFiltersOpen()"))
            .child(Node::icon("funnel"))])
}

fn filter_pill(value: &str) -> Node {
    let st = vcs::EXPR;
    m("button")
        .class("filter-pill")
        .attr("type", "button")
        .bind(
            "class",
            &format!("('filter-pill' + ({st}.prStates.indexOf('{value}') >= 0 ? ' on' : ''))"),
        )
        .on("click", &format!("{st}.togglePrState('{value}')"))
        .child(lit(value))
}

const ALL: [&str; 5] = ["open", "review", "approved", "merged", "rejected"];

fn filter_pill_all() -> Node {
    let st = vcs::EXPR;
    let expr = format!(
        "['{}'].every((s) => {st}.prStates.indexOf(s) >= 0)",
        ALL.join("','")
    );
    m("button")
        .class("filter-pill")
        .attr("type", "button")
        .bind("class", &format!("('filter-pill' + ({expr} ? ' on' : ''))"))
        .on("click", &format!("{st}.toggleAllPrStates()"))
        .child(lit("all"))
}

fn filter_pills() -> Node {
    let st = vcs::EXPR;
    m("div")
        .class("filter-pills")
        .show(&format!("{st}.filtersOpen"))
        .kids(vec![
            filter_pill_all(),
            filter_pill("open"),
            filter_pill("review"),
            filter_pill("approved"),
            filter_pill("merged"),
            filter_pill("rejected"),
        ])
}

pub fn menu() -> Node {
    let st = vcs::EXPR;
    m("div")
        .class("prs-menu")
        .bind("class", "($store.home.prsOpen ? '' : 'is-collapsed')")
        .kids(vec![
            rail_head::head_with(
                "Pull Requests",
                "git-pull-request",
                Some(filter_toggle()),
                Some((
                    "Open PR",
                    &format!("{st}.openPrForm()"),
                    "$store.ident.can('pr.create')",
                )),
                Some("prs"),
            ),
            filter_pills(),
            m("div")
                .class("wt-list")
                .show("$store.home.prsOpen")
                .kids(vec![
                    m("div").for_each(&format!("r in {st}.repos")).key(&format!("'pr' + r.id")).kids(vec![
                        m("div")
                            .class("ptree-row wt-group")
                            .bind("class", &format!("({st}.prsOpen[r.name] === false ? '' : 'is-open')"))
                            .show(&format!("{st}.prsForRepo(r.name).length > 0"))
                            .bind("title", "r.name")
                            .on("click", &format!("{st}.togglePrsGroup(r.name)"))
                            .kids(vec![
                                m("i").class("ph ph-caret-right ptree-caret"),
                                m("i").class("ph ph-github-logo ptree-icon"),
                                m("span").class("ptree-name").text("r.name"),
                            ]),
                        m("div").class("wt-rows").show(&format!("{st}.prsOpen[r.name] !== false")).kids(vec![
                            m("div")
                                .for_each(&format!("p in {st}.prsForRepo(r.name)"))
                                .key("p.id")
                                .kids(pr_card::parts(st, "p")),
                        ]),
                    ]),
                    m("p")
                        .class("wt-empty")
                        .show(&format!("{st}.prs.length === 0"))
                        .child(lit("No pull requests yet.")),
                ]),
        ])
}

pub fn demo() -> Node {
    menu()
}

pub fn register() {
    css::inject("prs-menu", CSS);
}
