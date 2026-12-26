use wasm_bindgen::JsValue;

use rustex1_kit::h::{lit, m, Node};
use rustex1_kit::mjs::Def;
use rustex1_kit::{js, mjs};

use crate::components::{
    agent_editor, agents, agents_grid, confirm_delete, identity_switcher, inbox, inbox_menu,
    inbox_panel, job_panel,
    jobs_menu, lightbox, mcp_menu, mode_toggle, perf_badge, pipelines_menu, profile_panel,
    pr_panel, prs_menu, repo_panel, repos_menu, chats_panel, composer, page_nav, picker,
    page, automations_table, automation_form, webhooks_table, webhook_form,
    scope, scope_switcher,
    resource_editor, sandboxes_menu, session_editor, session_panel, share_dialog, target_form, worktrees_menu,
    blueprint_page, factory, factory_definition, metrics_page, run_panel, runs_panel,
    global_metrics_page, session_metrics_page, cycle_metrics_page,
    judges_table, judge_detail, suggestions_table,
    benchmarks_table, suite_detail,
};
use crate::css;

const LIVE: &str = session_panel::LIVE_STORE;

const STORE: &str = "home";

pub const CSS: &str = r#"
#home {
  display: grid;
  grid-template-columns: var(--rail-w, 300px) 1fr var(--aside-w, 320px);
  height: 100vh;
  height: 100dvh;
  min-height: 0;
  position: relative;
  background: var(--bg);
  color: var(--text);
  font-family: var(--sans, ui-sans-serif, system-ui, sans-serif);
  transition: grid-template-columns .3s ease-in-out;
}
#home.home-resizing { transition: none; }
#home.aside-collapsed { grid-template-columns: var(--rail-w, 300px) 1fr 0px; }
#home.aside-collapsed .home-aside { display: none; }
#home.rail-collapsed { grid-template-columns: 0px 1fr var(--aside-w, 320px); }
#home.rail-collapsed .home-rail { display: none; }
#home.rail-collapsed .home-col { margin-left: 10px; }
#home.rail-collapsed.aside-collapsed { grid-template-columns: 0px 1fr 0px; }

.home-gutter {
  position: absolute;
  top: 0;
  bottom: 0;
  width: 7px;
  cursor: col-resize;
  touch-action: none;
  user-select: none;
  z-index: 40;
  background: transparent;
}
.home-gutter:hover, .home-gutter:active { background: var(--accent); opacity: .4; }
.home-gutter.g-left { left: calc(var(--rail-w, 300px) - 3px); }
.home-gutter.g-right { right: calc(var(--aside-w, 320px) - 3px); }
#home.rail-collapsed .home-gutter.g-left { display: none; }
#home.aside-collapsed .home-gutter.g-right { display: none; }
.home-rail { grid-column: 1; }

.home-rail { --group-gap: 8px; }
.home-col { grid-column: 2; }
.home-aside { grid-column: 3; }

.home-rail {
  min-width: 0;
  min-height: 0;
  display: flex;
  flex-direction: column;
  gap: var(--group-gap);
  overflow: hidden;
  padding: 10px 0 10px 4px;
  margin-right: 10px;
}
.home-rail-content {
  flex: 1 1 auto;
  min-height: 0;
  display: flex;
  flex-direction: column;
  gap: var(--group-gap);
  overflow-y: auto;
}
.home-nav { padding: 0 6px; }
.home-rail-head { flex: 0 0 auto; }

/* Icon-only rail: when the left sidebar is dragged below 90px it becomes a
   vertical toolbar of icon buttons (labels, group headers and carets hidden). */
#home.rail-icon .home-rail { padding: 10px 0; margin-right: 6px; }
#home.rail-icon .page-nav { padding: 0 4px; }
#home.rail-icon .page-nav-group { display: none; }
#home.rail-icon .page-nav-item {
  justify-content: center; gap: 0; padding: 9px 0; font-size: 0;
}
#home.rail-icon .page-nav-item > span { display: none; }
#home.rail-icon .page-nav-item .ph { font-size: 17px; }
#home.rail-icon .ss { padding: 0 4px; }
#home.rail-icon .ss-btn { justify-content: center; gap: 0; padding: 9px 0; }
#home.rail-icon .ss-name, #home.rail-icon .ss-caret { display: none; }
#home.rail-icon .ss-btn > i { font-size: 17px; }
#home.rail-icon .ss-pop { left: 46px; right: auto; top: 0; width: 240px; }
#home.rail-icon.rail-menu-open .home-rail,
#home.rail-icon.rail-menu-open .home-rail-content { overflow: visible; }
#home.rail-icon .home-settings { padding: 0 4px; }
#home.rail-icon .home-settings-row { flex-direction: column; align-items: center; gap: 4px; }
#home.rail-icon .home-settings-spacer { display: none; }
#home.rail-icon .rail-settings { width: 100%; justify-content: center; gap: 0; padding: 9px 0; }
#home.rail-icon .rail-settings span { display: none; }
#home.rail-icon .rail-settings i { font-size: 17px; }
#home.rail-icon .home-settings-row .mode-toggle { order: -1; }
#home.rail-icon .ident { width: 100%; }
#home.rail-icon .ident-btn { justify-content: center; gap: 0; padding: 6px 0; }
#home.rail-icon .ident-name { display: none; }
#home.rail-icon .ident-btn > i.ph { display: none; }
#home.rail-icon .ident-menu { left: 46px; bottom: 0; }

.home-col {
  min-width: 0;
  min-height: 0;
  display: flex;
  flex-direction: column;
  margin-right: 10px;
}

.home-tabs {
  flex: 0 0 auto;
  display: flex; align-items: center; gap: 6px;
  padding: 10px 2px 8px;
  position: relative;
}
.home-tabs-spacer { flex: 1 1 auto; }
.home-tabs-name {
  position: absolute; left: 50%; top: 50%;
  transform: translateX(-50%) translateY(-50%);
  max-width: 55%; overflow: hidden; text-overflow: ellipsis; white-space: nowrap;
  font-size: 13px; font-weight: 600; color: var(--muted);
  pointer-events: none; user-select: none;
}
.tabs-toggle {
  flex: 0 0 auto;
  width: 30px; height: 30px;
  display: inline-flex; align-items: center; justify-content: center;
  border: 1px solid transparent;
  border-radius: 7px;
  background: transparent;
  color: var(--muted);
  font-size: 16px;
  cursor: pointer;
  transition: color .13s, border-color .13s, background-color .13s;
}
.tabs-toggle:hover { color: var(--text); background: var(--panel-2); border-color: var(--border); }
.tabs-toggle:focus-visible { outline: 2px solid var(--accent); outline-offset: 2px; }
#home.aside-collapsed .tabs-toggle.for-aside .ph { transform: scaleX(-1); }
#home.rail-collapsed .tabs-toggle.for-rail .ph { transform: scaleX(-1); }

.home-main,
.home-aside {
  min-width: 0;
  min-height: 0;
  background: var(--panel);
  border: 1px solid var(--border);
  border-radius: 14px;
  display: flex;
  flex-direction: column;
  overflow: hidden;
}
.home-main { flex: 1 1 auto; margin-bottom: 10px; }
.home-page {
  --page-pad-y: 4px;
  --page-pad-x: 6px;
  height: 100%; min-height: 0; display: flex; flex-direction: column;
  gap: 12px; overflow: auto; padding: var(--page-pad-y) var(--page-pad-x);
}
/* Non-chat pages get the same content inset as the chats list (which adds
   .runs-page padding 12px on top of .home-page). Keeps spacing balanced
   across every section. */
.home-page.page-pad {
  --page-pad-y: 16px;
  --page-pad-x: 18px;
  padding: var(--page-pad-y) var(--page-pad-x);
}
.home-page .agents-page-list,
.home-page .agents-page-edit,
.home-page .sandboxes-page-list,
.home-page .repos-page-list,
.home-page .queues-page-list,
.home-page .jobs-page-list { display: flex; flex-direction: column; gap: 12px; min-height: 0; }
.home-aside { margin: 10px 10px 10px 0; }

.home-main .mjs-chat { height: 100%; background: transparent; border-left: 0; }

.home-main .composer-inner { padding: 0 10px 10px; }
.home-main .messages { padding-left: 10px; padding-right: 10px; }
.home-composer {
  flex: 1 1 auto; min-height: 0;
  display: flex; align-items: center; justify-content: center;
  padding: 24px;
}
.home-composer > .composer { width: min(900px, 100%); }
.home-composer .composer-inner { width: 100%; max-width: none; }
.home-composer .composer-box .draft-ta { min-height: 96px; height: 96px; }
.home-composer .composer-presets,
.home-composer .composer-reply,
.home-composer .composer-attach-chip { display: none; }
.home-composer .composer-row .dropdown { margin-right: 0; }
.home-composer .composer-row .composer-attach { order: -1; margin-right: 0; }
#home .home-composer .composer-row .btn-primary { margin-left: auto; }
#home .home-composer .composer { overflow: visible; }
#home .home-composer .composer-inner { overflow: visible; }
#home .home-composer .composer::before { display: none; }
#home .home-composer .composer-box { box-shadow: none; }
#home .home-composer .home-project-picker .picker-tile {
  width: 16px;
  height: 16px;
  background: transparent;
  border: 0;
  border-radius: 0;
  color: var(--accent-soft);
}
#home .home-composer .home-project-picker .picker-item {
  height: 24px;
  padding: 0 4px;
  line-height: 16px;
}
#home .home-composer .home-project-picker .picker-search {
  padding: 6px;
}
#home .home-composer .home-project-picker .picker-list {
  gap: 1px;
}
#home .home-composer .home-project-picker .picker-row:has(.picker-check.is-on) {
  background: color-mix(in srgb, var(--text) 20%, var(--panel-2));
}
#home .home-composer .home-project-picker .picker-null .picker-item-label {
  color: var(--gray-dim);
}
#home .home-composer .composer:has(.draft-ta:focus) .composer-box {
  box-shadow:
    0 0 20px 3px color-mix(in srgb, var(--composer-glow) 35%, transparent),
    0 0 36px 6px color-mix(in srgb, var(--composer-glow) 18%, transparent);
}

.home-aside-body { flex: 1 1 auto; min-height: 0; overflow-y: auto; padding: 12px 12px 12px; }
.home-aside-toggle-row { display: none; }

.home-settings {
  flex: 0 0 auto; display: flex; flex-direction: column;
  gap: 0; padding-top: 0;
}
.home-settings-row { display: flex; align-items: center; gap: 6px; }
.home-settings-spacer { margin-left: auto; }

.home-rail-content > div { flex: 0 0 auto; }
.rail-settings {
  display: inline-flex; align-items: center; gap: 8px;
  flex: 1 1 auto; min-width: 0; border: 0; border-radius: 8px;
  background: transparent; color: var(--gray-dim);
  padding: 7px 8px; cursor: pointer; font: inherit; font-size: 13px;
  text-align: left;
}
.rail-settings:hover { background: var(--panel-2); color: var(--fg); }
.rail-settings i { font-size: 15px; line-height: 18px; }
#home.aside-collapsed .home-aside-body { display: none; }

@media (max-width: 1180px) {
  #home { grid-template-columns: var(--rail-w, 248px) minmax(0, 1fr) var(--aside-w, 288px); }
  #home.aside-collapsed { grid-template-columns: var(--rail-w, 248px) minmax(0, 1fr) 0px; }
  .home-gutter.g-left { left: calc(var(--rail-w, 248px) - 3px); }
  .home-gutter.g-right { right: calc(var(--aside-w, 288px) - 3px); }
}
@media (max-width: 1020px) {
  #home { grid-template-columns: var(--rail-w, 216px) minmax(0, 1fr) var(--aside-w, 256px); }
  #home.aside-collapsed { grid-template-columns: var(--rail-w, 216px) minmax(0, 1fr) 0px; }
  .home-gutter.g-left { left: calc(var(--rail-w, 216px) - 3px); }
  .home-gutter.g-right { right: calc(var(--aside-w, 256px) - 3px); }
}
@media (max-width: 900px) {
  /* Phones: the aside becomes a fixed overlay, so its right grabber is moot;
     the left rail is still a grid column, so keep its grabber usable. */
  .home-gutter.g-right { display: none; }
  #home,
  #home.aside-collapsed { grid-template-columns: var(--rail-w, 216px) minmax(0, 1fr); }
  #home.rail-collapsed,
  #home.rail-collapsed.aside-collapsed { grid-template-columns: 0px minmax(0, 1fr); }
  .home-aside-toggle-row {
    display: flex; justify-content: flex-end; flex: 0 0 auto;
    padding: 6px 8px 0;
  }
  .home-aside {
    position: fixed; top: 10px; right: 10px; bottom: 10px;
    width: min(340px, calc(100vw - 100px));
    margin: 0; z-index: 120;
    box-shadow: 0 16px 48px rgba(0, 0, 0, .55);
  }
  .home-aside .tabs-toggle.for-aside { position: relative; z-index: 130; }
}
"#;

fn rail() -> Node {
    m("aside")
        .class("home-rail")
        .attr("aria-label", "Projects, agents and automations")
        .kids(vec![
            m("div").class("home-rail-content").kids(vec![
                m("div")
                    .class("home-rail-head")
                    .child(scope_switcher::widget(scope::EXPR)),
                m("div")
                    .class("home-nav")
                    .kids(page_nav::list()),
            ]),
            m("div").class("home-settings").kids(vec![
                m("div").class("home-settings-row").kids(vec![
                    m("button")
                        .class("rail-settings")
                        .attr("type", "button")
                        .attr("aria-label", "Settings")
                        .on("click", "$store.settings.openPage()")
                        .kids(vec![
                            Node::icon("gear").class("ph ph-gear"),
                            m("span").child(lit("Settings")),
                        ]),
                ]),
                m("div").class("home-settings-row").kids(vec![
                    identity_switcher::widget(),
                    m("span").class("home-settings-spacer"),
                    mode_toggle::button(),
                ]),
            ]),
        ])
}

fn aside_toggle() -> Node {
    m("button")
        .class("tabs-toggle for-aside")
        .attr("type", "button")
        .attr("title", "Toggle inspector")
        .attr("aria-label", "Toggle inspector")
        .attr("aria-controls", "home-aside")
        .bind("aria-expanded", "($store.home.asideOpen ? 'true' : 'false')")
        .on("click", "$store.home.toggleAside()")
        .child(Node::icon("sidebar-simple"))
}

fn home_composer() -> Node {
    let project = picker::picker_with_item_icon(&picker::Picker {
        key: "home-project",
        icon: "folder",
        extra: "home-project-picker",
        search: "Search project groups…",
        items: "$store.live.projects",
        value: "$store.ptree.homeProject",
        null: Some(("(ungrouped)", "")),
        null_icon: "folder",
        on_pick: "$store.ptree.selectGroup({})",
        on_edit: "",
        actions: &[],
    }, Some("folder"));
    m("div")
        .class("mjs-chat mode-sidebar home-composer")
        .child(composer::panel_with_extra(
            "$store.live",
            vec![project],
            "Tell me what you'd like to build…",
            true,
        ))
}

fn main_col() -> Node {
    m("div").class("home-col").kids(vec![
        m("div").class("home-tabs").kids(vec![
                m("button")
                    .class("tabs-toggle for-rail")
                    .attr("type", "button")
                    .attr("title", "Toggle left sidebar")
                    .attr("aria-label", "Toggle left sidebar")
                    .bind("aria-expanded", "($store.home.railOpen ? 'true' : 'false')")
                    .on("click", "$store.home.toggleRail()")
                    .child(Node::icon("sidebar-simple")),
                m("span")
                    .class("home-tabs-name")
                    .bind("title", "$store.live.projectRoot")
                    .text("$store.live.rootName()"),
                m("span").class("home-tabs-spacer"),
                perf_badge::badge().show("$store.mode.advanced"),
                aside_toggle(),
            ]),
        m("section").class("home-main").kids(vec![
            page::page()
                .iff("$store.home.primary == 'home'")
                .child(home_composer()),
            m("div")
                .class("home-page")
                .show("$store.home.primary == '' && $store.live.tabs.length > 0")
                .child(session_panel::session_panel()),
            page::page()
                .iff("$store.home.primary == 'session-edit'")
                .child(session_editor::panel(LIVE)),
            page::page()
                .iff("$store.home.primary == 'sandboxes'")
                .kids(vec![
                    m("div")
                        .class("sandboxes-page-list")
                        .show("!($store.tform.open && $store.tform.kind === 'sandbox')")
                        .kids(vec![sandboxes_menu::page(LIVE)]),
                    target_form::panel_sandbox(),
                ]),
            page::page()
                .iff("$store.home.primary == 'repos'")
                .kids(vec![
                    m("div")
                        .class("repos-page-list")
                        .show("!$store.vcs.repoPanelOpen")
                        .kids(vec![repos_menu::page(LIVE)]),
                    repo_panel::panel(),
                ]),
            page::page()
                .iff("$store.home.primary == 'worktrees'")
                .kids(vec![worktrees_menu::page(LIVE)]),
            page::page()
                .iff("$store.home.primary == 'prs'")
                .kids(vec![prs_menu::page()]),
            page::page()
                .iff("$store.home.primary == 'pr'")
                .kids(vec![pr_panel::panel()]),
            page::page()
                .iff("$store.home.primary == 'jobs'")
                .kids(vec![
                    m("div")
                        .class("jobs-page-list")
                        .show("!($store.jobs.jobOpen || $store.jobs.jobFormOpen)")
                        .kids(vec![jobs_menu::page(LIVE), pipelines_menu::page()]),
                    job_panel::panel(),
                ]),
            page::page()
                .iff("$store.home.primary == 'inbox'")
                .kids(vec![
                    m("div")
                        .class("queues-page-list")
                        .show("!($store.inbox.folderOpen || $store.inbox.folderFormOpen || $store.inbox.itemFormOpen || $store.inbox.itemEditing)")
                        .kids(vec![inbox_menu::page(inbox::EXPR)]),
                    inbox_panel::panel(inbox::EXPR),
                ]),
            page::page()
                .iff("$store.home.primary == 'mcps'")
                .kids(vec![mcp_menu::page(LIVE)]),
            page::page()
                .iff("$store.home.primary == 'settings'")
                .child(agent_editor::settings_panel()),
            page::page()
                .iff("$store.home.primary == 'chats'")
                .child(chats_panel::page(LIVE)),
            page::page()
                .iff("$store.home.primary == 'crons' || $store.home.primary == 'webhooks'")
                .kids(vec![
                    m("div")
                        .class("auto-table")
                        .show("$store.home.primary == 'crons' && !($store.resedit.open && $store.resedit.kind === 'Cron')")
                        .kids(automations_table::table(LIVE, "crons")),
                    m("div")
                        .class("auto-table")
                        .show("$store.home.primary == 'webhooks' && !($store.resedit.open && $store.resedit.kind === 'Webhook')")
                        .kids(webhooks_table::parts(LIVE)),
                    automation_form::panel(LIVE),
                    webhook_form::panel(LIVE),
                    resource_editor::panel(),
                ]),
            page::page()
                .iff("$store.home.primary == 'agents' || $store.home.primary == 'workers'")
                .kids(vec![
                    m("div")
                        .class("agents-page-list")
                        .show("!$store.agents.open")
                        .kids(agents_grid::grid(agents::EXPR)),
                    m("div")
                        .class("agents-page-edit")
                        .child(agent_editor::agent_editor()),
                ]),
            page::page()
                .iff("$store.home.primary == 'runs'")
                .child(runs_panel::page(factory::EXPR)),
            page::page()
                .iff("$store.home.primary == 'judges'")
                .kids(judges_table::table(factory::EXPR, "judges")),
            page::page()
                .iff("$store.home.primary == 'self-improvement'")
                .kids(suggestions_table::table(factory::EXPR, "suggestionRows", "suggestionTab")),
            page::page()
                .iff("$store.home.primary == 'benchmarks'")
                .kids(benchmarks_table::table(factory::EXPR, "benchmarks")),
            m("div")
                .class("home-page page-pad")
                .iff("$store.home.primary == 'definition'")
                .kids(factory_definition::parts(factory::EXPR)),
            m("div")
                .class("home-page page-pad")
                .iff("$store.home.primary == 'benchmark'")
                .kids(suite_detail::parts(factory::EXPR, "benchmark")),
            page::page()
                .iff("$store.home.primary == 'metrics'")
                .kids(metrics_page::parts(factory::EXPR)),
            m("div")
                .class("home-page page-pad")
                .iff("$store.home.primary == 'global-metrics'")
                .kids(global_metrics_page::parts(global_metrics_page::EXPR, "$store.globalMetrics.view")),
            m("div")
                .class("home-page page-pad")
                .iff("$store.home.primary == 'session-metrics'")
                .kids(session_metrics_page::parts(session_metrics_page::EXPR, "$store.sessionMetrics.view")),
            m("div")
                .class("home-page page-pad")
                .iff("$store.home.primary == 'cycle-metrics'")
                .kids(cycle_metrics_page::parts(cycle_metrics_page::EXPR, "$store.cycleMetrics.view")),
            m("div")
                .class("home-page page-pad")
                .iff("$store.home.primary == 'judge'")
                .kids(judge_detail::parts(factory::EXPR, "judge")),
            m("div")
                .class("home-page")
                .iff("$store.home.primary == 'run'")
                .child(run_panel::panel()),
            page::page()
                .iff("$store.home.primary == 'blueprint'")
                .kids(blueprint_page::parts(factory::EXPR, "blueprint")),
        ]),
    ])
}

fn aside() -> Node {
    m("aside")
        .class("home-aside")
        .attr("id", "home-aside")
        .attr("aria-label", "Details")
        .kids(vec![
            m("div").class("home-aside-toggle-row").child(aside_toggle()),
            m("div").class("home-aside-body").kids(vec![
                m("div").class("aside-forms").kids(vec![
                profile_panel::panel(),
                target_form::panel(),
                share_dialog::panel(),
                ]),
            ]),
        ])
}

pub fn shell() -> Node {
    let init = "$store.scope.load(); $store.factory.load(); $store.live.loadProjects(); $store.live.loadSessions(); $store.live.loadTargets(); $store.live.loadAutomations(); $store.live.loadMcps(); $store.vcs.loadRepos(); $store.vcs.loadPrs(); $store.jobs.loadJobs(); $store.jobs.loadRuns(); $store.inbox.loadFolders(); $store.inbox.loadItems(); $store.scope.syncRoute();";
    m("div")
        .attr("id", "home")
        .class("home")
        .init(init)
        .effect("$store.home.syncEvents()")
        .bind(
            "class",
            &format!(
                "(($store.{STORE}.asideOpen ? '' : 'aside-collapsed') + ($store.{STORE}.railOpen ? '' : ' rail-collapsed') + ($store.{STORE}.railWidth && $store.{STORE}.railWidth < 90 ? ' rail-icon' : '') + (($store.scope.open || $store.ident.open) ? ' rail-menu-open' : '') + ($store.{STORE}.dragSide ? ' home-resizing' : ''))"
            ),
        )
        .bind(
            "style",
            &format!(
                "('--rail-w:' + ($store.{STORE}.railWidth ? $store.{STORE}.railWidth + 'px' : 'initial') + '; --aside-w:' + ($store.{STORE}.asideWidth ? $store.{STORE}.asideWidth + 'px' : 'initial'))"
            ),
        )
        .kids(vec![rail(), gutter("left"), main_col(), gutter("right"), aside(), lightbox::lightbox(), confirm_delete::dialog()])
}

fn gutter(side: &str) -> Node {
    m("div")
        .class(&format!("home-gutter g-{side}"))
        .attr("title", "drag to resize")
        .on("pointerdown", &format!("$store.home.gutterDown('{side}', $event)"))
        .on("pointermove", "$store.home.gutterMove($event)")
        .on("pointerup", "$store.home.gutterUp($event)")
        .on("pointercancel", "$store.home.gutterUp($event)")
}

thread_local! {
    static DRAG: std::cell::RefCell<Drag> = std::cell::RefCell::new(Drag::default());
}

#[derive(Default)]
struct Drag {
    side: String,
    x: f64,
    start_w: f64,
}

fn gutter_down(_this: JsValue, args: js_sys::Array) -> JsValue {
    let side = js::arg_str(&args, 0);
    if side != "left" && side != "right" {
        return JsValue::UNDEFINED;
    }
    let ev = args.get(1);
    js::call(&ev, "preventDefault", &[]);
    let col = if side == "left" { ".home-rail" } else { ".home-aside" };
    let doc = js::get(&js::global(), "document");
    let el = js::call(&doc, "querySelector", &[JsValue::from_str(col)]);
    let rect = if js::is_missing(&el) { JsValue::UNDEFINED } else { js::call(&el, "getBoundingClientRect", &[]) };
    let start_w = js::get_num(&rect, "width");
    DRAG.with(|d| {
        *d.borrow_mut() = Drag { side: side.clone(), x: js::get_num(&ev, "clientX"), start_w }
    });
    let s = mjs::store_ref(STORE);
    js::set_str(&s, "dragSide", &side);
    let target = js::get(&ev, "currentTarget");
    if !js::is_missing(&target) {
        js::call(&target, "setPointerCapture", &[js::get(&ev, "pointerId")]);
    }
    mjs::redraw();
    JsValue::UNDEFINED
}

fn gutter_move(_this: JsValue, args: js_sys::Array) -> JsValue {
    let ev = args.get(0);
    let (side, x0, w0) = DRAG.with(|d| {
        let g = d.borrow();
        (g.side.clone(), g.x, g.start_w)
    });
    if side.is_empty() {
        return JsValue::UNDEFINED;
    }
    let delta = js::get_num(&ev, "clientX") - x0;
    let w = if side == "left" { w0 + delta } else { w0 - delta };
    let min = if side == "left" { 50.0 } else { 220.0 };
    let w = w.clamp(min, 1000.0);
    let s = mjs::store_ref(STORE);
    if side == "left" {
        js::set_num(&s, "railWidth", w);
    } else {
        js::set_num(&s, "asideWidth", w);
    }
    mjs::redraw();
    JsValue::UNDEFINED
}

fn gutter_up(_this: JsValue, _args: js_sys::Array) -> JsValue {
    let side = DRAG.with(|d| {
        let mut g = d.borrow_mut();
        let s = std::mem::take(&mut g.side);
        s
    });
    if side.is_empty() {
        return JsValue::UNDEFINED;
    }
    let s = mjs::store_ref(STORE);
    js::set_str(&s, "dragSide", "");
    let (key, v) = if side == "left" {
        ("chat.home.railWidth", js::get_num(&s, "railWidth"))
    } else {
        ("chat.home.asideWidth", js::get_num(&s, "asideWidth"))
    };
    if v > 0.0 {
        let storage = js::get(&js::global(), "localStorage");
        js::call(&storage, "setItem", &[JsValue::from_str(key), JsValue::from_str(&format!("{v:.0}"))]);
    }
    mjs::redraw();
    JsValue::UNDEFINED
}

fn saved_width(key: &str) -> f64 {
    let storage = js::get(&js::global(), "localStorage");
    let v = js::call(&storage, "getItem", &[JsValue::from_str(key)]);
    if js::is_missing(&v) || v.is_null() {
        return 0.0;
    }
    v.as_string()
        .and_then(|s| s.trim().parse::<f64>().ok())
        .filter(|n| *n > 0.0)
        .unwrap_or(0.0)
}

fn saved_bool(key: &str, default: bool) -> bool {
    let storage = js::get(&js::global(), "localStorage");
    let v = js::call(&storage, "getItem", &[JsValue::from_str(key)]);
    match v.as_string().as_deref() {
        Some("true") => true,
        Some("false") => false,
        _ => default,
    }
}

fn remember_bool(key: &str, value: bool) {
    let storage = js::get(&js::global(), "localStorage");
    js::call(&storage, "setItem", &[JsValue::from_str(key), JsValue::from_str(if value { "true" } else { "false" })]);
}

fn toggle_aside(_this: JsValue, _args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    let open = !js::get_bool(&s, "asideOpen");
    js::set_bool(&s, "asideOpen", open);
    remember_bool("chat.home.asideOpen", open);
    mjs::redraw();
    JsValue::UNDEFINED
}

fn toggle_rail(_this: JsValue, _args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    let open = !js::get_bool(&s, "railOpen");
    js::set_bool(&s, "railOpen", open);
    remember_bool("chat.home.railOpen", open);
    mjs::redraw();
    JsValue::UNDEFINED
}

fn section_open(key: &str) -> bool {
    let storage = js::get(&js::global(), "localStorage");
    let value = js::call(&storage, "getItem", &[JsValue::from_str(&format!("chat.rail.{key}"))]);
    value.as_string().as_deref() != Some("false")
}

fn toggle_section(_this: JsValue, args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    let key = match js::arg_str(&args, 0).as_str() {
        "projects" => "projectsOpen",
        "agents" => "agentsOpen",
        _ => return JsValue::UNDEFINED,
    };
    let open = !js::get_bool(&s, key);
    js::set_bool(&s, key, open);
    let storage = js::get(&js::global(), "localStorage");
    js::call(
        &storage,
        "setItem",
        &[
            JsValue::from_str(&format!("chat.rail.{}", &key[..key.len() - 4])),
            JsValue::from_str(if open { "true" } else { "false" }),
        ],
    );
    mjs::redraw();
    JsValue::UNDEFINED
}

fn toggle_nav_group(_this: JsValue, args: js_sys::Array) -> JsValue {
    let key = js::arg_str(&args, 0);
    let field = match key.as_str() {
        "inference" => "navInferenceOpen",
        "version-control" => "navVersionControlOpen",
        "automation" => "navAutomationOpen",
        "factory" => "navFactoryOpen",
        "global" => "navGlobalOpen",
        _ => return JsValue::UNDEFINED,
    };
    let s = mjs::store_ref(STORE);
    let open = !js::get_bool(&s, field);
    js::set_bool(&s, field, open);
    let storage = js::get(&js::global(), "localStorage");
    js::call(
        &storage,
        "setItem",
        &[
            JsValue::from_str(&format!("chat.nav.{key}")),
            JsValue::from_str(if open { "true" } else { "false" }),
        ],
    );
    mjs::redraw();
    JsValue::UNDEFINED
}

fn set_primary(_this: JsValue, args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    js::set_str(&s, "primary", &js::arg_str(&args, 0));
    JsValue::UNDEFINED
}

pub fn register() {
    css::inject("home", CSS);
    let mut d = Def::new().named("store home");
    d.bool("asideOpen", saved_bool("chat.home.asideOpen", false))
        .str("primary", "")
        .bool("railOpen", saved_bool("chat.home.railOpen", true))
        .num("railWidth", saved_width("chat.home.railWidth"))
        .num("asideWidth", saved_width("chat.home.asideWidth"))
        .str("dragSide", "")
        .bool("projectsOpen", section_open("projects"))
        .bool("agentsOpen", section_open("agents"))
        .bool("navInferenceOpen", saved_bool("chat.nav.inference", true))
        .bool("navVersionControlOpen", saved_bool("chat.nav.version-control", true))
        .bool("navAutomationOpen", saved_bool("chat.nav.automation", true))
        .bool("navFactoryOpen", saved_bool("chat.nav.factory", true))
        .bool("navGlobalOpen", saved_bool("chat.nav.global", true))
        .method("toggleAside", toggle_aside)
        .method("toggleRail", toggle_rail)
        .method("toggleSection", toggle_section)
        .method("toggleNavGroup", toggle_nav_group)
        .method("setPrimary", set_primary)
        .method("syncEvents", crate::events::sync_view)
        .method("gutterDown", gutter_down)
        .method("gutterMove", gutter_move)
        .method("gutterUp", gutter_up);
    mjs::store(STORE, &d.finish());
}
