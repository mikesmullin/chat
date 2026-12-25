use rustex1_kit::h::{m, Node};
use rustex1_kit::mjs::{self, Def};
use rustex1_kit::{js, lifecycle, Runtime};
use wasm_bindgen::closure::Closure;
use wasm_bindgen::{JsCast, JsValue};
use crate::components::{
    agents_menu,
    approval_card,
    ask_card,
    stage_event_card,
    slack_tool_card,
    task_card,
    assistant_card,
    browser_pane,
    composer,
    confirm_delete,
    automations_table,
    automation_form,
    agents_grid,
    tool_access,
    commit_box,
    webhooks_table,
    webhook_form,
    run_timeline,
    run_details,
    decision_card,
    samples,
    mode_toggle,
    dropdown,
    error_card,
    fold_card,
    identity_switcher,
    icon_picker,
    auto_textarea,
    picker,
    project_tree,
    prompt_card,
    queued_card,
    rail_head,
    search_input,
    share_dialog,
    target_form,
    diff_card,
    diff_view,
    color_field,
    cron_field,
    field,
    hint_text,
    history_tree,
    input_prompt,
    item_group,
    job_card,
    job_panel,
    job_row,
    inbox_menu,
    inbox_panel,
    job_run_chip,
    automation_chip,
    jobs_menu,
    journal_tail,
    label,
    mcp_menu,
    md_diff_preview,
    merge_panel,
    nav_rail,
    notification_toggle,
    perf_badge,
    page,
    pipeline_graph,
    pr_avatar,
    pr_card,
    pr_panel,
    pr_state_badge,
    pr_state_pill,
    copy_button,
    pr_thread,
    prs_menu,
    radio_input,
    range_input,
    repo_card,
    repo_panel,
    repos_menu,
    review_form,
    presence,
    pat_section,
    profile_panel,
    reasoning_card,
    relative_timestamp,
    sandboxes_menu,
    session,
    session_editor,
    session_panel,
    session_state,
    run_state_badge,
    chats_panel,
    sandbox_chip_state,
    stage_timeline,
    system_card,
    tag_input,
    task_list,
    text_area,
    page_nav,
    blueprint_graph,
    judge_detail,
    action_menu,
    modal,
    date_range,
    meter_bar,
    dot_plot,
    time_chart,
    stat_card,
    sparkline,
    bar_list,
    data_table,
    metrics_page,
    global_metrics_page,
    session_metrics_page,
    cycle_metrics_page,
    file_tree,
    code_editor,
    scope_switcher,
    runners_list,
    live_status_bar,
    state_tabs,
    text_input,
    toggle_button,
    tool_bash_card,
    tool_browser_evaluate_card,
    tool_browser_open_card,
    thought_group_card,
    tool_call_card,
    tool_codemode_card,
    tool_group_card,
    tool_label_card,
    tool_vcs_pr_card,
    work_group_card,
    ui_duration,
    ui_tooltip,
    user_card,
    validation_info,
    switch,
    worktrees_menu,
};

fn shell(active: &str, content: Node) -> Node {
    m("div")
        .attr("id", "sb")
        .class("sb")
        .kids(vec![
            nav_rail::page_rail(active),
            m("main")
                .class("sb-content")
                .child(m("section").class("feature").child(content)),
            crate::components::lightbox::lightbox(),
        ])
}

fn route_def(name: &str, active: &str, content: Node) -> JsValue {
    let mut d = Def::new().named(name);
    d.tree(shell(active, content));
    d.method("toggleRail", toggle_rail);
    d.finish()
}

fn toggle_rail(_this: JsValue, args: js_sys::Array) -> JsValue {
    let ev = js::arg(&args, 0);
    let btn = js::get(&ev, "currentTarget");
    if js::is_missing(&btn) {
        return JsValue::UNDEFINED;
    }
    let rail = js::call(
        &btn,
        "closest",
        &[JsValue::from_str(".sb-rail,.nav-demo")],
    );
    if js::is_missing(&rail) {
        return JsValue::UNDEFINED;
    }
    let cls = js::get(&rail, "classList");
    let toggle = |el_cls: &JsValue| {
        js::call(el_cls, "toggle", &[JsValue::from_str("collapsed")]);
    };
    let is_collapsed = |el_cls: &JsValue| {
        js::call(el_cls, "contains", &[JsValue::from_str("collapsed")])
            .as_bool()
            .unwrap_or(false)
    };
    let set_expanded = |collapsed: bool| {
        js::call(
            &btn,
            "setAttribute",
            &[
                JsValue::from_str("aria-expanded"),
                JsValue::from_str(if collapsed { "false" } else { "true" }),
            ],
        );
    };
    let is_live = js::call(&cls, "contains", &[JsValue::from_str("sb-rail")])
        .as_bool()
        .unwrap_or(false);
    if is_live {
        if let Some(page) = js::query("#sb") {
            let page_cls = js::get(&page, "classList");
            toggle(&page_cls);
            set_expanded(is_collapsed(&page_cls));
        }
        toggle(&cls);
    } else {
        toggle(&cls);
        set_expanded(is_collapsed(&cls));
    }
    JsValue::UNDEFINED
}

pub fn register(rt: &mut Runtime) {
    // Same shields-static mute as the `/` route: storybook never mounts the
    // identity switcher (whose /api/me load applies the body class), so fetch
    // once here and apply it ourselves.
    rustex1_kit::api::get("/api/me", None, |v| {
        identity_switcher::apply_shields_static(js::get_bool(&v, "shields_static"));
    });
    register_spa_nav();
    rt.route("/storybook", "Settings Menu Item", |_| {
        route_def(
            "route /storybook",
            "Settings Menu Item",
            Node::host("uiSettingsMenuItem", &[]),
        )
    });

    rt.route("/storybook/counter", "Counter", |_| {
        let content = m("div")
            .class("counter-demo")
            .kids(vec![
                Node::host("uiCounter", &[]).bind("value", "1"),
                Node::host("uiCounter", &[]).bind("value", "3"),
                Node::host("uiCounter", &[]).bind("value", "24"),
                Node::host("uiCounter", &[]).bind("value", "128"),
            ]);
        route_def("route /storybook/counter", "Counter", content)
    });

    rt.route("/storybook/browser-pane", "Browser Pane", |_| {
        route_def("route /storybook/browser-pane", "Browser Pane", browser_pane::demo())
    });

    rt.route("/storybook/nav-rail", "Left Sidebar Navigation", |_| {
        route_def(
            "route /storybook/nav-rail",
            "Left Sidebar Navigation",
            nav_rail::nav_rail_demo(),
        )
    });

    rt.route("/storybook/perf-badge", "Perf Badge", |_| {
        route_def("route /storybook/perf-badge", "Perf Badge", perf_badge::badge())
    });

    rt.route("/storybook/pie-ring", "Pie Ring Graph", |_| {
        let ring = m("div")
            .class("demo-ring")
            .child(
                Node::host("uiPieRing", &[("color", "var(--accent)")])
                    .bind("fraction", "0.68"),
            );
        route_def("route /storybook/pie-ring", "Pie Ring Graph", ring)
    });

    rt.route("/storybook/reltime", "Relative Timestamp", |_| {
        route_def(
            "route /storybook/reltime",
            "Relative Timestamp",
            relative_timestamp::demo(),
        )
    });

    rt.route("/storybook/item-group", "Item Group", |_| {
        let group = item_group::item_group(
            "done",
            "Done",
            "2",
            &[
                (
                    "Eve".into(),
                    "Finished the onboarding copy and tone guide".into(),
                    "1h".into(),
                ),
                ("Dan".into(), "Fixed the session timeout bug".into(), "45m".into()),
            ],
        );
        route_def("route /storybook/item-group", "Item Group", group)
    });

    rt.route("/storybook/automations-table", "Automations Table", |_| {
        route_def("route /storybook/automations-table", "Automations Table", automations_table::demo())
    });
    rt.route("/storybook/agents-grid", "Agents Grid", |_| {
        route_def("route /storybook/agents-grid", "Agents Grid", agents_grid::demo())
    });
    rt.route("/storybook/icon-picker", "Icon Picker", |_| {
        route_def("route /storybook/icon-picker", "Icon Picker", icon_picker::demo())
    });
    rt.route("/storybook/auto-textarea", "Auto Textarea", |_| {
        route_def("route /storybook/auto-textarea", "Auto Textarea", auto_textarea::demo())
    });
    rt.route("/storybook/automation-form", "Automation Form", |_| {
        route_def("route /storybook/automation-form", "Automation Form", automation_form::demo())
    });
    rt.route("/storybook/webhooks-table", "Webhooks Table", |_| {
        route_def("route /storybook/webhooks-table", "Webhooks Table", webhooks_table::demo())
    });
    rt.route("/storybook/webhook-form", "Webhook Form", |_| {
        route_def("route /storybook/webhook-form", "Webhook Form", webhook_form::demo())
    });
    rt.route("/storybook/run-timeline", "Run Timeline", |_| {
        route_def("route /storybook/run-timeline", "Run Timeline", run_timeline::demo())
    });
    rt.route("/storybook/run-details", "Run Details", |_| {
        route_def("route /storybook/run-details", "Run Details", run_details::demo())
    });
    rt.route("/storybook/commit-box", "Commit Box", |_| {
        route_def("route /storybook/commit-box", "Commit Box", commit_box::demo())
    });



    rt.route("/storybook/action-menu", "Action Menu", |_| {
        route_def("route /storybook/action-menu", "Action Menu", action_menu::demo())
    });

    rt.route("/storybook/modal", "Modal", |_| {
        route_def("route /storybook/modal", "Modal", modal::demo())
    });

    rt.route("/storybook/date-range", "Date Range", |_| {
        route_def("route /storybook/date-range", "Date Range", date_range::demo())
    });

    rt.route("/storybook/judge-detail", "Judge Detail", |_| {
        route_def("route /storybook/judge-detail", "Judge Detail", judge_detail::demo())
    });

    rt.route("/storybook/meter-bar", "Meter Bar", |_| {
        route_def("route /storybook/meter-bar", "Meter Bar", meter_bar::demo())
    });




    rt.route("/storybook/dot-plot", "Dot Plot", |_| {
        route_def("route /storybook/dot-plot", "Dot Plot", dot_plot::demo())
    });

    rt.route("/storybook/time-chart", "Time Chart", |_| {
        route_def("route /storybook/time-chart", "Time Chart", time_chart::demo())
    });

    rt.route("/storybook/stat-cards", "Stat Cards", |_| {
        route_def("route /storybook/stat-cards", "Stat Cards", stat_card::demo())
    });

    rt.route("/storybook/bar-list", "Bar List", |_| {
        route_def("route /storybook/bar-list", "Bar List", bar_list::demo())
    });

    rt.route("/storybook/sparkline", "Sparkline", |_| {
        route_def("route /storybook/sparkline", "Sparkline", sparkline::demo())
    });

    rt.route("/storybook/data-table", "Data Table", |_| {
        route_def("route /storybook/data-table", "Data Table", data_table::demo())
    });

    rt.route("/storybook/metrics", "Metrics Page", |_| {
        route_def("route /storybook/metrics", "Metrics Page", metrics_page::demo())
    });
    rt.route("/storybook/global-metrics", "Global Metrics", |_| {
        route_def("route /storybook/global-metrics", "Global Metrics", global_metrics_page::demo())
    });
    rt.route("/storybook/session-metrics", "Session Metrics", |_| {
        route_def("route /storybook/session-metrics", "Session Metrics", session_metrics_page::demo())
    });
    rt.route("/storybook/cycle-metrics", "Cycle Metrics", |_| {
        route_def("route /storybook/cycle-metrics", "Cycle Metrics", cycle_metrics_page::demo())
    });


    rt.route("/storybook/runners-list", "Runners List", |_| {
        route_def("route /storybook/runners-list", "Runners List", runners_list::demo())
    });

    rt.route("/storybook/scope-switcher", "Scope Switcher", |_| {
        route_def("route /storybook/scope-switcher", "Scope Switcher", scope_switcher::demo())
    });

    rt.route("/storybook/file-tree", "File Tree", |_| {
        route_def("route /storybook/file-tree", "File Tree", file_tree::demo())
    });

    rt.route("/storybook/code-editor", "Code Editor", |_| {
        route_def("route /storybook/code-editor", "Code Editor", code_editor::demo())
    });

    rt.route("/storybook/tool-access", "Tool Access", |_| {
        route_def(
            "route /storybook/tool-access",
            "Tool Access",
            tool_access::demo(),
        )
    });

    rt.route("/storybook/agents", "Agents Menu", |_| {
        route_def(
            "route /storybook/agents",
            "Agents Menu",
            agents_menu::agents_menu(),
        )
    });

    rt.route("/storybook/sandboxes", "Sandboxes Menu", |_| {
        route_def(
            "route /storybook/sandboxes",
            "Sandboxes Menu",
            sandboxes_menu::page(samples::EXPR),
        )
    });

    rt.route("/storybook/field", "Field", |_| {
        route_def("route /storybook/field", "Field", field::demo())
    });

    rt.route("/storybook/cron-field", "Cron Field", |_| {
        route_def("route /storybook/cron-field", "Cron Field", cron_field::demo())
    });

    rt.route("/storybook/label", "Label", |_| {
        route_def("route /storybook/label", "Label", label::demo())
    });

    rt.route("/storybook/hint", "Hint Text", |_| {
        route_def("route /storybook/hint", "Hint Text", hint_text::demo())
    });

    rt.route("/storybook/text-input", "Text Input", |_| {
        route_def(
            "route /storybook/text-input",
            "Text Input",
            text_input::demo(),
        )
    });

    rt.route("/storybook/search-input", "Search Input", |_| {
        route_def(
            "route /storybook/search-input",
            "Search Input",
            search_input::demo(),
        )
    });

    rt.route("/storybook/toggle", "Toggle Button", |_| {
        route_def(
            "route /storybook/toggle",
            "Toggle Button",
            toggle_button::demo(),
        )
    });

    rt.route("/storybook/switch", "Switch", |_| {
        route_def(
            "route /storybook/switch",
            "Switch",
            switch::demo(),
        )
    });

    rt.route("/storybook/range", "Range Input", |_| {
        route_def("route /storybook/range", "Range Input", range_input::demo())
    });

    rt.route("/storybook/radio", "Radio Input", |_| {
        route_def("route /storybook/radio", "Radio Input", radio_input::demo())
    });

    rt.route("/storybook/text-area", "Text Area", |_| {
        route_def("route /storybook/text-area", "Text Area", text_area::demo())
    });

    rt.route("/storybook/tags", "Tag Input", |_| {
        route_def("route /storybook/tags", "Tag Input", tag_input::demo())
    });

    rt.route("/storybook/validation", "Validation Info", |_| {
        route_def(
            "route /storybook/validation",
            "Validation Info",
            validation_info::demo(),
        )
    });

    rt.route("/storybook/session", "Session", |_| {
        route_def("route /storybook/session", "Session", session::demo())
    });
    rt.route("/storybook/session-panel", "Session Panel", |_| {
        route_def(
            "route /storybook/session-panel",
            "Session Panel",
            session_panel::demo(),
        )
    });

    rt.route("/storybook/fold-card", "Fold Card", |_| {
        route_def("route /storybook/fold-card", "Fold Card", fold_card::demo())
    });
    rt.route("/storybook/prompt-card", "Prompt Card", |_| {
        route_def("route /storybook/prompt-card", "Prompt Card", prompt_card::demo())
    });
    rt.route("/storybook/decision-card", "Decision Card", |_| {
        route_def("route /storybook/decision-card", "Decision Card", decision_card::demo())
    });

    rt.route("/storybook/composer", "Composer", |_| {
        route_def("route /storybook/composer", "Composer", composer::demo())
    });

    rt.route("/storybook/dropdown", "Dropdown", |_| {
        route_def("route /storybook/dropdown", "Dropdown", dropdown::demo())
    });

    rt.route("/storybook/picker", "Picker", |_| {
        route_def("route /storybook/picker", "Picker", picker::demo())
    });

    rt.route("/storybook/rail-head", "Rail Head", |_| {
        route_def("route /storybook/rail-head", "Rail Head", rail_head::demo())
    });

    rt.route("/storybook/project-tree", "Project Tree", |_| {
        route_def("route /storybook/project-tree", "Project Tree", project_tree::demo())
    });

    rt.route("/storybook/mode-toggle", "Mode Toggle", |_| {
        route_def("route /storybook/mode-toggle", "Mode Toggle", mode_toggle::button())
    });

    rt.route("/storybook/history-tree", "History Tree", |_| {
        route_def("route /storybook/history-tree", "History Tree", history_tree::demo())
    });

    rt.route("/storybook/target-form", "Target Form", |_| {
        route_def("route /storybook/target-form", "Target Form", target_form::demo())
    });

    rt.route("/storybook/target-automation", "Automation Target Form", |_| {
        route_def("route /storybook/target-automation", "Automation Target Form", target_form::demo_automation())
    });

    rt.route("/storybook/color-field", "Color Field", |_| {
        route_def(
            "route /storybook/color-field",
            "Color Field",
            m("div")
                .class("cp-demo")
                .child(color_field::field("Accent colour", "how it is drawn", "$store.samples.color")),
        )
    });

    rt.route("/storybook/pr-card", "Pull Request Card", |_| {
        route_def("route /storybook/pr-card", "Pull Request Card", pr_card::demo())
    });
    rt.route("/storybook/pr-thread", "PR Thread", |_| {
        route_def("route /storybook/pr-thread", "PR Thread", pr_thread::demo())
    });
    rt.route("/storybook/review-form", "Review Form", |_| {
        route_def("route /storybook/review-form", "Review Form", review_form::demo())
    });
    rt.route("/storybook/diff-card", "Diff Card", |_| {
        route_def("route /storybook/diff-card", "Diff Card", diff_card::demo())
    });
    rt.route("/storybook/diff-view", "Diff View", |_| {
        route_def("route /storybook/diff-view", "Diff View", diff_view::demo())
    });
    rt.route("/storybook/md-diff", "Markdown Diff Preview", |_| {
        route_def("route /storybook/md-diff", "Markdown Diff Preview", md_diff_preview::demo())
    });
    rt.route("/storybook/merge-panel", "Merge Panel", |_| {
        route_def("route /storybook/merge-panel", "Merge Panel", merge_panel::demo())
    });
    rt.route("/storybook/pr-state-badge", "PR State Badge", |_| {
        route_def("route /storybook/pr-state-badge", "PR State Badge", pr_state_badge::demo())
    });
    rt.route("/storybook/pr-state-pill", "PR State Pill", |_| {
        route_def("route /storybook/pr-state-pill", "PR State Pill", pr_state_pill::demo())
    });
    rt.route("/storybook/copy-button", "Copy Button", |_| {
        route_def("route /storybook/copy-button", "Copy Button", copy_button::demo())
    });
    rt.route("/storybook/pr-avatar", "PR Avatar", |_| {
        route_def("route /storybook/pr-avatar", "PR Avatar", pr_avatar::demo())
    });
    rt.route("/storybook/repo-card", "Repo Card", |_| {
        route_def("route /storybook/repo-card", "Repo Card", repo_card::demo())
    });
    rt.route("/storybook/repos-menu", "Repos Menu", |_| {
        route_def("route /storybook/repos-menu", "Repos Menu", repos_menu::demo())
    });
    rt.route("/storybook/worktrees-menu", "Worktrees Menu", |_| {
        route_def("route /storybook/worktrees-menu", "Worktrees Menu", worktrees_menu::demo())
    });
    rt.route("/storybook/prs-menu", "Pull Requests Menu", |_| {
        route_def("route /storybook/prs-menu", "Pull Requests Menu", prs_menu::demo())
    });
    rt.route("/storybook/job-card", "Job Card", |_| {
        route_def("route /storybook/job-card", "Job Card", job_card::demo())
    });
    rt.route("/storybook/job-row", "Job Row", |_| {
        route_def("route /storybook/job-row", "Job Row", job_row::demo())
    });
    rt.route("/storybook/jobs-menu", "Jobs Menu", |_| {
        route_def("route /storybook/jobs-menu", "Jobs Menu", jobs_menu::demo())
    });
    rt.route("/storybook/mcps-menu", "MCPs Menu", |_| {
        route_def("route /storybook/mcps-menu", "MCPs Menu", mcp_menu::demo())
    });
    rt.route("/storybook/page", "Page Chrome", |_| {
        route_def("route /storybook/page", "Page Chrome", page::demo())
    });
    rt.route("/storybook/pipeline-graph", "Pipeline Graph", |_| {
        route_def("route /storybook/pipeline-graph", "Pipeline Graph", pipeline_graph::demo())
    });
    rt.route("/storybook/stage-timeline", "Stage Timeline", |_| {
        route_def("route /storybook/stage-timeline", "Stage Timeline", stage_timeline::demo())
    });
    rt.route("/storybook/journal-tail", "Journal Tail", |_| {
        route_def("route /storybook/journal-tail", "Journal Tail", journal_tail::demo())
    });
    rt.route("/storybook/run-state-badge", "Run State Badge", |_| {
        route_def("route /storybook/run-state-badge", "Run State Badge", run_state_badge::demo())
    });
    rt.route("/storybook/automation-chip", "Automation Chip", |_| {
        route_def("route /storybook/automation-chip", "Automation Chip", automation_chip::demo())
    });
    rt.route("/storybook/job-run-chip", "Job Run Chip", |_| {
        route_def("route /storybook/job-run-chip", "Job Run Chip", job_run_chip::demo())
    });
    rt.route("/storybook/state-tabs", "State Tabs", |_| {
        route_def("route /storybook/state-tabs", "State Tabs", state_tabs::demo())
    });
    rt.route("/storybook/live-status-bar", "Live Status Bar", |_| {
        route_def("route /storybook/live-status-bar", "Live Status Bar", live_status_bar::demo())
    });
    rt.route("/storybook/chats-panel", "Chat Panel", |_| {
        route_def("route /storybook/chats-panel", "Chat Panel", chats_panel::demo())
    });
    rt.route("/storybook/page-nav", "Page Nav", |_| {
        route_def("route /storybook/page-nav", "Page Nav", page_nav::demo())
    });
    rt.route("/storybook/blueprint-graph", "Blueprint Graph", |_| {
        route_def("route /storybook/blueprint-graph", "Blueprint Graph", blueprint_graph::demo())
    });

    rt.route("/storybook/sandbox-chip", "Sandbox Chip", |_| {
        route_def("route /storybook/sandbox-chip", "Sandbox Chip", sandbox_chip_state::demo())
    });
    rt.route("/storybook/input-prompt", "Input Prompt", |_| {
        route_def("route /storybook/input-prompt", "Input Prompt", input_prompt::demo())
    });
    rt.route("/storybook/repo-panel", "Repo Panel", |_| {
        route_def("route /storybook/repo-panel", "Repo Panel", repo_panel::demo())
    });
    rt.route("/storybook/pr-panel", "PR Panel", |_| {
        route_def("route /storybook/pr-panel", "PR Panel", pr_panel::demo())
    });
    rt.route("/storybook/job-panel", "Job Panel", |_| {
        route_def("route /storybook/job-panel", "Job Panel", job_panel::demo())
    });
    rt.route("/storybook/inbox-menu", "Inbox Menu", |_| {
        route_def(
            "route /storybook/inbox-menu",
            "Inbox Menu",
            inbox_menu::page(samples::EXPR),
        )
    });
    rt.route("/storybook/inbox-panel", "Inbox Panel", |_| {
        route_def(
            "route /storybook/inbox-panel",
            "Inbox Panel",
            inbox_panel::panel(samples::EXPR),
        )
    });
    rt.route("/storybook/duration", "Duration", |_| {
        route_def("route /storybook/duration", "Duration", ui_duration::demo())
    });
    rt.route("/storybook/tooltip", "Tooltip", |_| {
        route_def("route /storybook/tooltip", "Tooltip", ui_tooltip::demo())
    });

    rt.route("/storybook/system-card", "System Card", |_| {
        route_def("route /storybook/system-card", "System Card", system_card::demo())
    });
    rt.route("/storybook/queued-card", "Queued Card", |_| {
        route_def("route /storybook/queued-card", "Queued Card", queued_card::demo())
    });
    rt.route("/storybook/identity-switcher", "Identity Switcher", |_| {
        route_def(
            "route /storybook/identity-switcher",
            "Identity Switcher",
            identity_switcher::demo(),
        )
    });
    rt.route("/storybook/share-dialog", "Share Dialog", |_| {
        route_def("route /storybook/share-dialog", "Share Dialog", share_dialog::demo())
    });
    rt.route("/storybook/profile-panel", "Profile Panel", |_| {
        route_def("route /storybook/profile-panel", "Profile Panel", profile_panel::demo())
    });
    rt.route("/storybook/pat-section", "Personal Access Tokens", |_| {
        route_def(
            "route /storybook/pat-section",
            "Personal Access Tokens",
            pat_section::demo(),
        )
    });
    rt.route("/storybook/user-card", "User Card", |_| {
        route_def("route /storybook/user-card", "User Card", user_card::demo())
    });
    rt.route("/storybook/assistant-card", "Assistant Card", |_| {
        route_def(
            "route /storybook/assistant-card",
            "Assistant Card",
            assistant_card::demo(),
        )
    });
    rt.route("/storybook/reasoning-card", "Reasoning Card", |_| {
        route_def(
            "route /storybook/reasoning-card",
            "Reasoning Card",
            reasoning_card::demo(),
        )
    });
    rt.route("/storybook/tool-call-card", "Tool Call Card", |_| {
        route_def(
            "route /storybook/tool-call-card",
            "Tool Call Card",
            tool_call_card::demo(),
        )
    });
    rt.route("/storybook/slack-tool-card", "Slack Tool Card", |_| {
        route_def(
            "route /storybook/slack-tool-card",
            "Slack Tool Card",
            slack_tool_card::demo(),
        )
    });
    rt.route("/storybook/tool-bash-card", "Tool Bash Card", |_| {
        route_def(
            "route /storybook/tool-bash-card",
            "Tool Bash Card",
            tool_bash_card::demo(),
        )
    });
    rt.route("/storybook/tool-codemode-card", "Tool Codemode Card", |_| {
        route_def(
            "route /storybook/tool-codemode-card",
            "Tool Codemode Card",
            tool_codemode_card::demo(),
        )
    });
    rt.route("/storybook/tool-browser-evaluate-card", "Tool Browser Evaluate Card", |_| {
        route_def(
            "route /storybook/tool-browser-evaluate-card",
            "Tool Browser Evaluate Card",
            tool_browser_evaluate_card::demo(),
        )
    });
    rt.route("/storybook/tool-browser-open-card", "Tool Browser Open Card", |_| {
        route_def(
            "route /storybook/tool-browser-open-card",
            "Tool Browser Open Card",
            tool_browser_open_card::demo(),
        )
    });
    rt.route("/storybook/tool-vcs-pr-card", "Tool VCS PR Card", |_| {
        route_def(
            "route /storybook/tool-vcs-pr-card",
            "Tool VCS PR Card",
            tool_vcs_pr_card::demo(),
        )
    });
    rt.route("/storybook/tool-label-card", "Tool Label Card", |_| {
        route_def(
            "route /storybook/tool-label-card",
            "Tool Label Card",
            tool_label_card::demo(),
        )
    });
    rt.route("/storybook/tool-group-card", "Tool Group Card", |_| {
        route_def(
            "route /storybook/tool-group-card",
            "Tool Group Card",
            tool_group_card::demo(),
        )
    });
    rt.route("/storybook/thought-group-card", "Thought Group Card", |_| {
        route_def(
            "route /storybook/thought-group-card",
            "Thought Group Card",
            thought_group_card::demo(),
        )
    });
    rt.route("/storybook/work-group-card", "Work Group Card", |_| {
        route_def(
            "route /storybook/work-group-card",
            "Work Group Card",
            work_group_card::demo(),
        )
    });
    rt.route("/storybook/error-card", "Error Card", |_| {
        route_def("route /storybook/error-card", "Error Card", error_card::demo())
    });
    rt.route("/storybook/approval-card", "Approval Card", |_| {
        route_def(
            "route /storybook/approval-card",
            "Approval Card",
            approval_card::demo(),
        )
    });
    rt.route("/storybook/task-card", "Task Card", |_| {
        route_def("route /storybook/task-card", "Task Card", task_card::demo())
    });
    rt.route("/storybook/stage-event-card", "Stage Event Card", |_| {
        route_def("route /storybook/stage-event-card", "Stage Event Card", stage_event_card::demo())
    });
    rt.route("/storybook/ask-card", "Ask Card", |_| {
        route_def("route /storybook/ask-card", "Ask Card", ask_card::demo())
    });
    rt.route("/storybook/confirm-delete", "Confirm Delete", |_| {
        route_def(
            "route /storybook/confirm-delete",
            "Confirm Delete",
            confirm_delete::demo(),
        )
    });
    rt.route("/storybook/task-list", "Task List", |_| {
        route_def("route /storybook/task-list", "Task List", task_list::demo())
    });

    rt.route("/storybook/session-state", "Session State", |_| {
        route_def(
            "route /storybook/session-state",
            "Session State",
            m("div").class("state-demo").kids(
                (0..5)
                    .map(|i| {
                        let row = format!("$store.samples.sessions[{i}]");
                        Node::host("uiSessionState", &[])
                            .bind("tone", &session_state::tone_of(&row))
                            .bind("title", &session_state::label_of(&row))
                    })
                    .collect(),
            ),
        )
    });
    rt.route("/storybook/notification-toggle", "Notification Toggle", |_| {
        route_def("route /storybook/notification-toggle", "Notification Toggle", notification_toggle::button(samples::EXPR))
    });

    rt.route("/storybook/presence", "Presence", |_| {
        route_def("route /storybook/presence", "Presence", presence::demo())
    });

    rt.route("/storybook/group-editor", "Group Editor", |_| {
        route_def("route /storybook/group-editor", "Group Editor", crate::components::group_editor::demo())
    });
    rt.route("/storybook/session-editor", "Session Editor", |_| {
        route_def(
            "route /storybook/session-editor",
            "Session Editor",
            session_editor::demo(),
        )
    });
}

fn scroll_active_row_into_view() {
    let cb = Closure::once_into_js(move || {
        let document = js::get(&js_sys::global(), "document");
        let row = js::call(&document, "querySelector", &[JsValue::from_str("#sb .nav-item.on a")]);
        if !js::is_missing(&row) {
            let options = js::obj();
            js::set_str(&options, "block", "nearest");
            js::call(&row, "scrollIntoView", &[options.into()]);
        }
    });
    let g = js_sys::global();
    js::call(&g, "requestAnimationFrame", &[cb]);
}

fn register_spa_nav() {
    let token = lifecycle::token();
    let cb = Closure::wrap(Box::new(move |ev: JsValue| {
        if !lifecycle::am_current_token(&token) {
            return;
        }
        if js::get_num(&ev, "button") != 0.0
            || js::get_bool(&ev, "ctrlKey")
            || js::get_bool(&ev, "metaKey")
            || js::get_bool(&ev, "shiftKey")
            || js::get_bool(&ev, "altKey")
        {
            return;
        }
        let target = js::get(&ev, "target");
        if js::is_missing(&target) {
            return;
        }
        let anchor = js::call(&target, "closest", &[JsValue::from_str("a[href]")]);
        if js::is_missing(&anchor) {
            return;
        }
        let href = js::call_string(&anchor, "getAttribute", &[JsValue::from_str("href")]);
        if !(href.starts_with("/storybook") || href == "/") {
            return;
        }
        js::call(&ev, "preventDefault", &[]);
        mjs::router_set(&href);
        scroll_active_row_into_view();
    }) as Box<dyn FnMut(JsValue)>);
    js::call(
        &js::document(),
        "addEventListener",
        &[
            JsValue::from_str("click"),
            cb.as_ref().unchecked_ref::<JsValue>().clone(),
        ],
    );
    cb.forget();
}
