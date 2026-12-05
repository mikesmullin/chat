use rustex1_kit::h::{lit, m, Node};

use crate::components::{form_toolbar, picker, radio_input, session_editor, validation_info};
use crate::css;

fn head_row(icon: &str, title: &str) -> Node {
    m("div").class("agent-editor-head").kids(vec![
        Node::icon(icon),
        m("span").class("agent-editor-title").text(title),
    ])
}

fn state_mode(st: &str, value: &str, icon: &str, color: &str) -> Node {
    m("button")
        .class("ae-mode")
        .attr("type", "button")
        .bind(
            "class",
            &format!("('ae-mode' + ({st}.editState === '{value}' ? ' is-on' : ''))"),
        )
        .on("click", &format!("{st}.setEditingState('{value}')"))
        .kids(vec![
            m("i").class(&format!("ph ph-{icon} inbox-state-{color}")),
            m("span").child(lit(value)),
        ])
}

fn interaction_mode(st: &str, value: &str, icon: &str) -> Node {
    m("button")
        .class("ae-mode")
        .attr("type", "button")
        .bind(
            "class",
            &format!("('ae-mode' + ({st}.formInteraction === '{value}' ? ' is-on' : ''))"),
        )
        .on("click", &format!("{st}.setInteraction('{value}')"))
        .kids(vec![
            m("i").class(&format!("ph ph-{icon}")),
            m("span").child(lit(value)),
        ])
}

fn project_field(st: &str, label: &str, model: &str, key: &str, setter: &str) -> Node {
    m("div").class("ae-field").kids(vec![
        m("label")
            .class("ae-label")
            .kids(vec![
                m("span").child(lit(label)),
                m("span").class("hint").child(lit("required")),
            ]),
        picker::picker(&picker::Picker {
            key,
            icon: "folder",
            extra: "picker-down",
            search: "Search projects…",
            items: &format!("{st}.projects"),
            value: model,
            null: None,
            null_icon: "cube",
            on_pick: &format!("{st}.{setter}({{}}); $store.dropdown.closeIf('{key}')"),
            on_edit: "",
            actions: &[],
        }),
    ])
}

fn create_view(st: &str) -> Node {
    m("div")
        .class("agent-editor")
        .show(&format!("{st}.folderFormOpen"))
        .kids(vec![
            form_toolbar::bar(vec![form_toolbar::tool_save(
                "'Save'",
                "inbox",
                &format!("{st}.saveFolder()"),
            )]),
            head_row("folder-plus", "'New inbox folder'"),
            session_editor::field(
                "Name",
                "the folder's rail name",
                &format!("{st}.formName"),
                "folder name",
                0,
            ),
            project_field(st, "Project", &format!("{st}.formProject"), "inbox-project-create", "setFormProject"),
            m("div").class("ae-field").kids(vec![
                m("label")
                    .class("ae-label")
                    .kids(vec![
                        m("span").child(lit("Interaction")),
                        m("span").class("hint").child(lit("manual waits for Play")),
                    ]),
                radio_input::input(
                    "interaction",
                    &format!("{st}.formInteraction"),
                    &["manual", "automatic"],
                ),
            ]),
            m("div").class("ae-field").kids(vec![
                m("label")
                    .class("ae-label")
                    .kids(vec![
                        m("span").child(lit("Concurrency")),
                        m("span").class("hint").child(lit("items running at once")),
                    ]),
                m("input")
                    .class("ae-num")
                    .attr("type", "number")
                    .attr("min", "1")
                    .attr("placeholder", "1")
                    .model(&format!("{st}.formConcurrency")),
            ]),
            validation_info::error(&format!("{st}.formError")),
        ])
}

fn webhook_view(st: &str) -> Node {
    m("div").class("ae-field").kids(vec![
        m("label")
            .class("ae-label")
            .kids(vec![
                m("span").child(lit("Webhook")),
                m("span").class("hint").child(lit("per-folder ingest token")),
            ]),
        m("div").class("inboxp-token-row").kids(vec![
            m("input")
                .attr("type", "text")
                .attr("readonly", "readonly")
                .attr("spellcheck", "false")
                .bind("value", &format!("{st}.tokenDisplay()")),
            m("button")
                .class("inboxp-icon")
                .attr("type", "button")
                .bind("title", &format!("({st}.tokenShown ? 'hide token' : 'show token')"))
                .on("click", &format!("{st}.toggleToken()"))
                .child(Node::icon_dyn(&format!(
                    "({st}.tokenShown ? 'eye-slash' : 'eye')"
                ))),
            m("button")
                .class("inboxp-icon")
                .attr("type", "button")
                .attr("title", "copy token")
                .on("click", &format!("{st}.copyToken()"))
                .child(Node::icon("copy")),
            m("button")
                .class("inboxp-icon")
                .attr("type", "button")
                .attr("title", "rotate token")
                .on("click", &format!("{st}.rotateToken()"))
                .child(Node::icon("arrow-clockwise")),
        ]),
    ])
}

fn detail_view(st: &str) -> Node {
    m("div")
        .class("agent-editor")
        .show(&format!("{st}.folderOpen"))
        .kids(vec![
            form_toolbar::bar(vec![
                form_toolbar::tool_save(
                    "'Save'",
                    "inbox",
                    &format!("{st}.saveFolderSettings()"),
                ),
                form_toolbar::tool(
                    &format!(
                        "({st}.confirmFolderDelete ? 'Really delete this folder and its items?' : 'Delete folder')"
                    ),
                    "trash",
                    &format!("{st}.deleteFolder()"),
                )
                .class("ae-tool danger")
                .bind("class", &format!("({st}.confirmFolderDelete ? ' is-confirm' : '')")),
            ]),
            head_row("folder-open", "'Edit folder'"),
            m("div").class("ae-field").kids(vec![
                m("label")
                    .class("ae-label")
                    .kids(vec![
                        m("span").child(lit("Inbox Folder")),
                        m("span").class("hint").child(lit("switch which folder this form edits")),
                    ]),
                picker::picker(&picker::Picker {
                    key: "inbox-folder",
                    icon: "folder",
                    extra: "picker-down",
                    search: "Search folders…",
                    items: &format!("{st}.folders"),
                    value: &format!("{st}.selectedFolder"),
                    null: None,
                    null_icon: "cube",
                    on_pick: &format!(
                        "{st}.openFolderEdit({{}}); $store.dropdown.closeIf('inbox-folder')"
                    ),
                    on_edit: "",
                    actions: &[],
                }),
            ]),
            project_field(st, "Project", &format!("{st}.formProject"), "inbox-project-detail", "setFormProject"),
            m("div").class("ae-field").kids(vec![
                m("label")
                    .class("ae-label")
                    .kids(vec![
                        m("span").child(lit("Interaction")),
                        m("span").class("hint").child(lit("manual waits for Play")),
                    ]),
                m("div").class("ae-modes").kids(vec![
                    interaction_mode(st, "manual", "hand-tap"),
                    interaction_mode(st, "automatic", "play"),
                ]),
            ]),
            m("div").class("ae-field").kids(vec![
                m("label")
                    .class("ae-label")
                    .kids(vec![
                        m("span").child(lit("Concurrency")),
                        m("span").class("hint").child(lit("items running at once")),
                    ]),
                m("input")
                    .class("ae-num")
                    .attr("type", "number")
                    .attr("min", "1")
                    .attr("placeholder", "1")
                    .on("input", &format!("{st}.setConcurrency($event.target.value)")),
            ]),
            m("div")
                .class("inboxp-block")
                .show(&format!("!{st}.projectValid()"))
                .kids(vec![
                    m("div").class("inboxp-block-row").kids(vec![
                        Node::icon("warning"),
                        m("span")
                            .class("inboxp-block-text")
                            .child(lit("project missing — items wait until one is assigned")),
                    ]),
                    project_field(st, "Project", &format!("{st}.reassignProject"), "inbox-reassign", "setReassignProject"),
                    m("div").class("jobp-actions").kids(vec![
                        m("button")
                            .class("jobp-submit")
                            .attr("type", "button")
                            .on("click", &format!("{st}.assignProject()"))
                            .kids(vec![Node::icon("check"), m("span").child(lit("Assign"))]),
                    ]),
                ]),
            webhook_view(st),
        ])
}

fn item_form_view(st: &str) -> Node {
    m("div")
        .class("agent-editor")
        .show(&format!("{st}.itemFormOpen"))
        .kids(vec![
            form_toolbar::bar(vec![form_toolbar::tool_save(
                "'Save'",
                "inbox",
                &format!("{st}.saveItem()"),
            )]),
            head_row("tray", "'New item'"),
            session_editor::field(
                "Body",
                "the item's text",
                &format!("{st}.formBody"),
                "item text",
                4,
            ),
        ])
}

fn item_edit_view(st: &str) -> Node {
    m("div")
        .class("agent-editor")
        .show(&format!("{st}.itemEditing"))
        .kids(vec![
            form_toolbar::bar(vec![
                form_toolbar::tool_save(
                    "'Save'",
                    "inbox",
                    &format!("{st}.saveItemUpdate()"),
                ),
                form_toolbar::tool(
                    &format!(
                        "({st}.confirmDelete ? 'Really delete this item?' : 'Delete item')"
                    ),
                    "trash",
                    &format!("{st}.deleteItem()"),
                )
                .class("ae-tool danger")
                .bind("class", &format!("({st}.confirmDelete ? ' is-confirm' : '')")),
            ]),
            head_row("tray", "'Edit item'"),
            session_editor::field(
                "Body",
                "the item's text",
                &format!("{st}.editBody"),
                "item text",
                4,
            ),
            m("div").class("ae-field").kids(vec![
                m("label")
                    .class("ae-label")
                    .kids(vec![
                        m("span").child(lit("State")),
                        m("span").class("hint").child(lit("success ends it; idle requeues")),
                    ]),
                m("div").class("ae-modes").kids(vec![
                    state_mode(st, "idle", "circle-dashed", "idle"),
                    state_mode(st, "running", "person-simple-run", "running"),
                    state_mode(st, "success", "check-circle", "success"),
                    state_mode(st, "fail", "x-circle", "fail"),
                ]),
            ]),
        ])
}

pub fn panel(st: &str) -> Node {
    m("div")
        .show(&format!(
            "{st}.folderOpen || {st}.folderFormOpen || {st}.itemFormOpen || {st}.itemEditing"
        ))
        .kids(vec![
            validation_info::error(&format!("{st}.notice")),
            create_view(st),
            detail_view(st),
            item_form_view(st),
            item_edit_view(st),
        ])
}

pub fn register() {
    css::inject(
        "inbox-panel",
        r#"
:is(#sb, #home) .inboxp-block {
  display: flex; flex-direction: column; gap: 10px;
  border: 1px solid color-mix(in srgb, var(--pastel-amber, #f5d8a6) 45%, transparent);
  border-radius: 10px; padding: 10px;
  font-size: 12px; color: var(--fg);
}
:is(#sb, #home) .inboxp-block-row { display: flex; align-items: center; gap: 8px; }
:is(#sb, #home) .inboxp-block .ph { color: var(--pastel-amber, #f5d8a6); }
:is(#sb, #home) .inboxp-block-text { flex: 1 1 auto; min-width: 120px; }
:is(#sb, #home) .inboxp-icon {
  display: inline-flex; align-items: center; justify-content: center;
  width: 24px; height: 24px; flex: 0 0 auto;
  border: 0; border-radius: 7px;
  background: transparent; color: var(--gray-dim);
  cursor: pointer; font: inherit; line-height: 1;
}
:is(#sb, #home) .inboxp-icon:hover { color: var(--fg); background: var(--panel); }
:is(#sb, #home) .inbox-state-idle { color: var(--gray-dim); }
:is(#sb, #home) .inbox-state-running { color: var(--accent); }
:is(#sb, #home) .inbox-state-success { color: var(--pastel-green, #22c55e); }
:is(#sb, #home) .inbox-state-fail { color: var(--danger, #d9534f); }
:is(#sb, #home) .inboxp-token-row {
  display: flex; align-items: center; gap: 6px; min-width: 0;
}
:is(#sb, #home) .inboxp-token-row input {
  flex: 1 1 auto; min-width: 0; width: auto;
}
:is(#sb, #home) .picker.picker-down .picker-menu {
  top: calc(100% + 8px); bottom: auto;
}
"#,
    );
}