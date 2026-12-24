use rustex1_kit::{js, mjs};

fn close_open(store: &str) {
    if mjs::has_store(store) {
        let s = mjs::store_ref(store);
        js::set_bool(&s, "open", false);
    }
}

fn close_field(store: &str, field: &str) {
    if mjs::has_store(store) {
        let s = mjs::store_ref(store);
        js::set_bool(&s, field, false);
    }
}

pub fn close() {
    close_open("settings");
    close_open("tform");
    close_open("sessionDraft");
    close_open("groupDraft");
    close_rest();
}

/// Close the aside panels but keep the session editor open (used when opening
/// a target form alongside the session editor).
pub fn close_keep_session() {
    close_open("settings");
    close_open("tform");
    close_open("groupDraft");
    close_rest();
}

fn close_rest() {
    close_field("ident", "panelOpen");
    close_field("vcs", "repoPanelOpen");
    close_field("jobs", "runOpen");
    close_field("inbox", "folderOpen");
    close_field("inbox", "folderFormOpen");
    close_field("inbox", "itemFormOpen");
    if mjs::has_store("inbox") {
        let s = mjs::store_ref("inbox");
        js::set_str(&s, "itemEditing", "");
    }
}
