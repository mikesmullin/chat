use rustex1_kit::h::{lit, m, Node};

use crate::components::{name_tag, rail, samples};
use crate::css;

pub const CSS: &str = r#"
:is(#sb, #home) .pr-thread { display: flex; flex-direction: column; gap: 12px; }
:is(#sb, #home) .prt-item {
  display: flex; align-items: flex-start; gap: 8px;
  --dot-center: 10px;
  --turn-gap: 12px;
}
:is(#sb, #home) .prt-item > .turn-rail { align-self: stretch; }
:is(#sb, #home) .prt-col { flex: 1 1 auto; min-width: 0; }
:is(#sb, #home) .prt-col > .name-tag { margin-top: 4px; }
:is(#sb, #home) .prt-cc {
  flex: 1 1 auto; min-width: 0;
  border: 1px solid var(--border); border-radius: 10px; background: var(--panel-2);
  padding: 0 10px;
}
:is(#sb, #home) .prt-cc.cc-ok { border-color: color-mix(in srgb, var(--pastel-green, #22c55e) 45%, transparent); }
:is(#sb, #home) .prt-cc.cc-warn { border-color: color-mix(in srgb, var(--mjs-yellow) 45%, transparent); }
:is(#sb, #home) .prt-cc.cc-danger { border-color: color-mix(in srgb, var(--danger, #d9534f) 45%, transparent); }
:is(#sb, #home) .prt-head {
  display: flex; align-items: center; gap: 6px; flex-wrap: wrap;
  font-size: 11px; color: var(--gray-dim);
}
:is(#sb, #home) .prt-body { margin-top: 5px; font-size: 12px; color: var(--fg); }
:is(#sb, #home) .prt-line {
  display: flex; align-items: center; gap: 7px; flex-wrap: wrap;
  min-height: 18px;
  font-size: 11.5px; color: var(--gray-dim);
}
:is(#sb, #home) .prt-verb { display: inline-flex; align-items: center; gap: 4px; }
:is(#sb, #home) .prt-verb i { font-size: 11px; line-height: 1; }
:is(#sb, #home) .prt-line code {
  display: inline-flex; align-items: center; gap: 4px;
  background: var(--panel-2); border: 1px solid var(--border); border-radius: 5px;
  padding: 0 6px;
}
:is(#sb, #home) .prt-line code i { font-size: 11px; line-height: 1; color: var(--gray-dim); }
:is(#sb, #home) .prt-verb-ok { color: var(--pastel-green, #22c55e); }
:is(#sb, #home) .prt-verb-warn { color: var(--mjs-yellow); }
:is(#sb, #home) .prt-verb-danger { color: var(--danger, #d9534f); }
.pr-thread-demo { width: min(560px, 100%); }
"#;

const DEC_ICON: &str = "({comment:'chat-circle-text',approve:'check',request_changes:'pencil-simple',reject:'x'}[rv.decision] || 'chat-circle-text')";
const DEC_VERB: &str = "({comment:'commented',approve:'approved these changes',request_changes:'requested changes',reject:'rejected these changes'}[rv.decision] || rv.decision)";
const DEC_TONE: &str = "({comment:'',approve:'ok',request_changes:'warn',reject:'danger'}[rv.decision] || '')";

const EV_VERB: &str = "({worktree_removed:'deleted worktree',branch_deleted:'deleted branch',cleaned:'cleaned up'}[ev.kind] || ev.kind)";
const EV_ICON: &str = "({worktree_removed:'git-fork',branch_deleted:'git-branch',cleaned:'broom'}[ev.kind] || 'info')";

fn decision() -> Node {
    m("span")
        .bind("class", &format!("('prt-verb prt-verb-' + {DEC_TONE})"))
        .kids(vec![
            Node::icon_dyn(DEC_ICON),
            m("span").text(DEC_VERB),
        ])
}

fn chip(icon: &str, text: &str) -> Node {
    m("code").kids(vec![Node::icon_dyn(icon), m("span").text(text)])
}

fn rail_at(st: &str, kind: &str, index: &str) -> Node {
    rail::rail(&format!("{st}.threadEdge('{kind}', {index})"))
}

fn row(st: &str, handle_expr: &str) -> Node {
    m("div")
        .class("prt-item")
        .bind(
            "style",
            &format!("('--agent-accent: ' + {})", name_tag::accent_expr(st, handle_expr)),
        )
}

pub fn parts(st: &str, v: &str) -> Vec<Node> {
    vec![m("div").class("pr-thread").kids(items(st, v))]
}

fn items(st: &str, v: &str) -> Vec<Node> {
    vec![
        row(st, &format!("{v}.authorName || {v}.author || ''"))
            .show(&format!("{v}.description"))
            .kids(vec![
                rail_at(st, "desc", "0"),
                m("div").class("prt-col").kids(vec![
                    m("div").class("prt-cc").child(
                        m("div").class("prt-body md-body").inner_html(&format!("{st}.descriptionHtml")),
                    ),
                    name_tag::byline(
                        st,
                        &format!("{v}.authorName || {v}.author || 'someone'"),
                        &format!("{v}.createdAt"),
                        &format!("{v}.authorName || {v}.author"),
                        vec![],
                    ),
                ]),
            ]),
        row(st, "rv.reviewer")
            .for_each(&format!("(rv, i) in {v}.reviews"))
            .key("rv.id")
            .show("rv.comment")
            .kids(vec![
                rail_at(st, "review", "i"),
                m("div").class("prt-col").kids(vec![m("div")
                    .bind("class", &format!("('prt-cc cc-' + {DEC_TONE})"))
                    .kids(vec![
                        m("div").class("prt-head").kids(vec![
                            name_tag::inline(st, "rv.reviewer"),
                            decision(),
                            Node::host(crate::components::reltime::NAME, &[]).bind("at", "rv.createdAt"),
                        ]),
                        m("div").class("prt-body md-body").text("rv.comment"),
                    ])]),
            ]),
        row(st, "rv.reviewer")
            .for_each(&format!("(rv, i) in {v}.reviews"))
            .key(&format!("'thin' + rv.id"))
            .show("!rv.comment")
            .kids(vec![
                rail_at(st, "review", "i"),
                m("div").class("prt-line").kids(vec![
                    name_tag::inline(st, "rv.reviewer"),
                    decision(),
                    Node::host(crate::components::reltime::NAME, &[]).bind("at", "rv.createdAt"),
                ]),
            ]),
        row(st, &format!("{v}.mergedBy"))
            .show(&format!("{v}.state === 'merged' && {v}.mergeCommit"))
            .kids(vec![
                rail_at(st, "merge", "0"),
                m("div").class("prt-line").kids(vec![
                    name_tag::inline(st, &format!("{v}.mergedBy")),
                    m("span").child(lit("merged branch")),
                    chip("'git-branch'", &format!("{v}.sourceBranch")),
                    m("span").child(lit("into")),
                    chip("'git-branch'", &format!("{v}.targetBranch")),
                    Node::host(crate::components::reltime::NAME, &[]).bind("at", &format!("{v}.updatedAt")),
                ]),
            ]),
        row(st, "ev.actor")
            .for_each(&format!("(ev, i) in ({v}.events || [])"))
            .key("'ev' + ev.id")
            .kids(vec![
                rail_at(st, "event", "i"),
                m("div").class("prt-line").kids(vec![
                    name_tag::inline(st, "ev.actor"),
                    m("span").text(EV_VERB),
                    chip(EV_ICON, "ev.detail").show("ev.detail"),
                    Node::host(crate::components::reltime::NAME, &[]).bind("at", "ev.createdAt"),
                ]),
            ]),
    ]
}

pub fn demo() -> Node {
    let (st, v) = (samples::EXPR, samples::sample("pr"));
    m("div").class("pr-thread-demo").kids(parts(st, &v))
}

pub fn register() {
    css::inject("pr-thread", CSS);
}