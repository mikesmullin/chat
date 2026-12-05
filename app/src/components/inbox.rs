use wasm_bindgen::JsValue;

use rustex1_kit::mjs::Def;
use rustex1_kit::{js, mjs};

use crate::api;

pub const STORE: &str = "inbox";
pub const EXPR: &str = "$store.inbox";

const FILTERS_OPEN_KEY: &str = "chat.inbox.filtersOpen";
const ITEM_FILTERS_KEY: &str = "chat.inbox.itemFilters";
const OPEN_FOLDERS_KEY: &str = "chat.inbox.openFolders";

fn saved_open_folders() -> JsValue {
    crate::helpers::ls_object(OPEN_FOLDERS_KEY).unwrap_or_else(|| js::obj().into())
}

fn saved_item_filters() -> JsValue {
    crate::helpers::ls_str_list(ITEM_FILTERS_KEY)
        .unwrap_or_else(|| crate::helpers::str_array(&["idle", "running"]))
}

fn saved_filters_open() -> bool {
    crate::helpers::ls_bool(FILTERS_OPEN_KEY, false)
}

fn redraw() {
    mjs::redraw();
}

fn note(text: &str) {
    crate::components::validation_info::note(STORE, "notice", text);
}

fn error_text(v: &JsValue) -> String {
    let err = js::get(v, "error");
    let msg = js::get_str(&err, "message");
    if msg.is_empty() {
        "the inbox request failed".to_string()
    } else {
        msg
    }
}

fn failed(v: &JsValue) -> bool {
    js::get(v, "ok").as_bool() == Some(false)
}

/// The project names the folder forms offer. Copied from the live store
/// when it is loaded; fetched otherwise so the guide and a cold boot both
/// have something to pick from.
/// Ids arrive from templates as numbers as often as strings; coerce both.
fn arg_id(args: &js_sys::Array, i: usize) -> String {
    let v = js::arg(args, i);
    if let Some(s) = v.as_string() {
        return s;
    }
    match v.as_f64() {
        Some(n) if n.is_finite() => format!("{}", n as i64),
        _ => String::new(),
    }
}

fn refresh_projects() {
    let s = mjs::store_ref(STORE);
    let names = project_name_rows(&mjs::store_ref("live"));
    if js_sys::Array::from(&names).length() > 0 {
        js::set(&s, "projects", &names);
        return;
    }
    api::inbox_get_projects(|v| {
        let s = mjs::store_ref(STORE);
        let rows = project_name_rows_value(&js::get(&v, "projects"));
        js::set(&s, "projects", &rows);
        redraw();
    });
}

fn project_name_rows(from: &JsValue) -> JsValue {
    project_name_rows_value(&js::get(from, "projects"))
}

fn project_name_rows_value(projects: &JsValue) -> JsValue {
    let out = js_sys::Array::new();
    for row in js_sys::Array::from(projects).iter() {
        let name = js::get_str(&row, "name");
        if !name.is_empty() {
            let o = js::obj();
            js::set_str(&o, "id", &name);
            js::set_str(&o, "name", &name);
            js::set_str(&o, "icon", "brackets-angle");
            js::set_str(&o, "hint", "");
            out.push(&o);
        }
    }
    out.into()
}

/// The picker keys rows by `id`; folder rows come straight from the server.
fn shape_folders(folders: &JsValue) -> JsValue {
    let out = js_sys::Array::new();
    for row in js_sys::Array::from(folders).iter() {
        js::set_str(&row, "id", &js::get_str(&row, "name"));
        out.push(&row);
    }
    out.into()
}

pub(crate) fn load_folders(_this: JsValue, _args: js_sys::Array) -> JsValue {
    refresh_projects();
    api::inbox_get("inbox", "", |v| {
        let s = mjs::store_ref(STORE);
        js::set(&s, "folders", &shape_folders(&js::get(&v, "folders")));
        redraw();
    });
    JsValue::UNDEFINED
}

pub(crate) fn load_items(_this: JsValue, _args: js_sys::Array) -> JsValue {
    // All items, every folder: the rail renders one expandable group per
    // folder and indents its items underneath, so the store keeps the
    // whole queue rather than one folder's slice.
    api::inbox_get("items", "limit=500", |v| {
        let s = mjs::store_ref(STORE);
        js::set(&s, "items", &js::get(&v, "items"));
        redraw();
    });
    JsValue::UNDEFINED
}

/// Clicking a folder label toggles its edit form in the aside; the open
/// form also makes that folder the "selected" one for the contextual `+`.
fn toggle_folder_edit(_this: JsValue, args: js_sys::Array) -> JsValue {
    let name = js::arg_str(&args, 0);
    if name.is_empty() {
        return JsValue::UNDEFINED;
    }
    let s = _this.clone();
    let was_open = js::get_bool(&s, "folderOpen") && js::get_str(&s, "selectedFolder") == name;
    crate::components::aside_panels::close();
    if was_open {
        js::set_bool(&s, "folderOpen", false);
        js::set_str(&s, "selectedFolder", "");
    } else {
        js::set_str(&s, "selectedFolder", &name);
        js::set_bool(&s, "folderOpen", true);
        js::set_bool(&s, "folderFormOpen", false);
        js::set_bool(&s, "itemFormOpen", false);
        js::set_str(&s, "itemEditing", "");
        js::set_bool(&s, "confirmDelete", false);
        js::set_bool(&s, "confirmFolderDelete", false);
        for f in js_sys::Array::from(&js::get(&s, "folders")).iter() {
            if js::get_str(&f, "name") == name {
                js::set_str(&s, "formConcurrency", &js::get_num(&f, "concurrency").to_string());
                js::set_str(&s, "formProject", &js::get_str(&f, "project"));
                js::set_str(&s, "formInteraction", &js::get_str(&f, "interaction"));
                break;
            }
        }
        js::set_bool(&mjs::store_ref("home"), "asideOpen", true);
    }
    redraw();
    JsValue::UNDEFINED
}

pub fn toggle_folder(_this: JsValue, args: js_sys::Array) -> JsValue {
    let name = js::arg_str(&args, 0);
    if name.is_empty() {
        return JsValue::UNDEFINED;
    }
    // Replace the map rather than mutating it in place: a nested mutation
    // is not a tracked store write, and the tree would keep the old state.
    // The key universe is the folder list.
    let map = js::get(&_this, "openFolders");
    let next = js::obj();
    for f in js_sys::Array::from(&js::get(&_this, "folders")).iter() {
        let fname = js::get_str(&f, "name");
        if fname.is_empty() {
            continue;
        }
        let was = js::get_bool(&map, &fname);
        js::set_bool(&next, &fname, if fname == name { !was } else { was });
    }
    js::set(&_this, "openFolders", &next.into());
    crate::helpers::ls_set_object(OPEN_FOLDERS_KEY, &js::get(&_this, "openFolders"));
    redraw();
    JsValue::UNDEFINED
}

fn plus(_this: JsValue, _args: js_sys::Array) -> JsValue {
    let s = _this.clone();
    let selected = js::get_str(&s, "selectedFolder");
    if selected.is_empty() {
        open_create(_this, js_sys::Array::new());
    } else {
        open_item_form(_this, js_sys::Array::new());
    }
    JsValue::UNDEFINED
}

fn open_create(_this: JsValue, _args: js_sys::Array) -> JsValue {
    crate::components::aside_panels::close();
    let s = _this.clone();
    js::set_str(&s, "formName", "");
    js::set_str(&s, "formProject", "");
    js::set_str(&s, "formInteraction", "manual");
    js::set_str(&s, "formConcurrency", "1");
    js::set_str(&s, "formError", "");
    js::set_bool(&s, "folderOpen", false);
    js::set_bool(&s, "folderFormOpen", true);
    js::set_bool(&s, "itemFormOpen", false);
    js::set_str(&s, "itemEditing", "");
    js::set_bool(&mjs::store_ref("home"), "asideOpen", true);
    redraw();
    JsValue::UNDEFINED
}

fn open_item_form(_this: JsValue, _args: js_sys::Array) -> JsValue {
    crate::components::aside_panels::close();
    let s = _this.clone();
    js::set_str(&s, "formBody", "");
    js::set_str(&s, "formError", "");
    js::set_bool(&s, "folderOpen", false);
    js::set_bool(&s, "folderFormOpen", false);
    js::set_bool(&s, "itemFormOpen", true);
    js::set_str(&s, "itemEditing", "");
    js::set_bool(&mjs::store_ref("home"), "asideOpen", true);
    redraw();
    JsValue::UNDEFINED
}

fn find_item(id: &str) -> Option<JsValue> {
    let s = mjs::store_ref(STORE);
    let want: i64 = id.parse().ok()?;
    for item in js_sys::Array::from(&js::get(&s, "items")).iter() {
        if js::get_num(&item, "id") as i64 == want {
            return Some(item);
        }
    }
    None
}

/// Clicking an item label toggles its edit form; the item's folder becomes
/// the selected one while the form is open.
fn toggle_item_edit(_this: JsValue, args: js_sys::Array) -> JsValue {
    let id = arg_id(&args, 0);
    if id.is_empty() {
        return JsValue::UNDEFINED;
    }
    let s = _this.clone();
    let was_open = js::get_str(&s, "itemEditing") == id;
    crate::components::aside_panels::close();
    if was_open {
        js::set_str(&s, "itemEditing", "");
        js::set_bool(&s, "confirmDelete", false);
        if !js::get_bool(&s, "folderOpen")
            && !js::get_bool(&s, "folderFormOpen")
            && !js::get_bool(&s, "itemFormOpen")
        {
            js::set_str(&s, "selectedFolder", "");
        }
    } else {
        let Some(item) = find_item(&id) else {
            return JsValue::UNDEFINED;
        };
        js::set_str(&s, "itemEditing", &id);
        js::set_str(&s, "selectedFolder", &js::get_str(&item, "folder"));
        js::set_bool(&s, "folderOpen", false);
        js::set_bool(&s, "folderFormOpen", false);
        js::set_bool(&s, "itemFormOpen", false);
        js::set_bool(&s, "confirmDelete", false);
        js::set_str(&s, "editBody", &js::get_str(&item, "body"));
        js::set_str(&s, "editState", &state_word(js::get_num(&item, "state") as i64));
        js::set_bool(&mjs::store_ref("home"), "asideOpen", true);
    }
    redraw();
    JsValue::UNDEFINED
}

fn state_selected(filters: &JsValue, state: i64) -> bool {
    let word = state_word(state);
    crate::helpers::arr_has(filters, word)
}

pub const ALL_ITEM_FILTERS: &[&str] = &["idle", "running", "success", "fail"];

pub fn toggle_all_filters(_this: JsValue, _args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    let cur = js::get(&s, "itemFilters");
    let all_on = ALL_ITEM_FILTERS.iter().all(|f| crate::helpers::arr_has(&cur, f));
    let next = if all_on {
        js_sys::Array::new().into()
    } else {
        crate::helpers::str_array(ALL_ITEM_FILTERS)
    };
    js::set(&s, "itemFilters", &next);
    crate::helpers::ls_set_str_list(ITEM_FILTERS_KEY, &next);
    redraw();
    JsValue::UNDEFINED
}

fn state_word(state: i64) -> &'static str {
    match state {
        1 => "running",
        2 => "success",
        3 => "fail",
        _ => "idle",
    }
}

fn save_folder(_this: JsValue, _args: js_sys::Array) -> JsValue {
    let s = _this.clone();
    let name = js::get_str(&s, "formName").trim().to_string();
    let project = js::get_str(&s, "formProject").trim().to_string();
    if name.is_empty() {
        js::set_str(&s, "formError", "a folder needs a name");
        redraw();
        return JsValue::UNDEFINED;
    }
    if project.is_empty() {
        js::set_str(&s, "formError", "a folder needs a project");
        redraw();
        return JsValue::UNDEFINED;
    }
    let interaction = if js::get_str(&s, "formInteraction") == "automatic" {
        "automatic"
    } else {
        "manual"
    };
    let concurrency: i64 = js::get_str(&s, "formConcurrency")
        .trim()
        .parse()
        .unwrap_or(1)
        .max(1);
    let payload = js::obj();
    js::set_str(&payload, "name", &name);
    js::set_str(&payload, "project", &project);
    js::set_str(&payload, "interaction", interaction);
    js::set_num(&payload, "concurrency", concurrency as f64);
    api::inbox_post("folder-create", &payload.into(), move |v| {
        if failed(&v) {
            let s = mjs::store_ref(STORE);
            js::set_str(&s, "formError", &error_text(&v));
            redraw();
            return;
        }
        let s = mjs::store_ref(STORE);
        js::set_bool(&s, "folderFormOpen", false);
        js::set_str(&s, "formError", "");
        load_folders(JsValue::UNDEFINED, js_sys::Array::new());
        let map = js::get(&s, "openFolders");
        let next = js::obj();
        for f in js_sys::Array::from(&js::get(&s, "folders")).iter() {
            let fname = js::get_str(&f, "name");
            if fname.is_empty() {
                continue;
            }
            let was = js::get_bool(&map, &fname);
            js::set_bool(&next, &fname, if fname == name { true } else { was });
        }
        // The new folder may not be in `folders` yet (load is async).
        js::set_bool(&next, &name, true);
        js::set(&s, "openFolders", &next.into());
        crate::helpers::ls_set_object(OPEN_FOLDERS_KEY, &js::get(&s, "openFolders"));
        redraw();
    });
    JsValue::UNDEFINED
}

fn save_item(_this: JsValue, _args: js_sys::Array) -> JsValue {
    let s = _this.clone();
    let folder = js::get_str(&s, "selectedFolder");
    let body = js::get_str(&s, "formBody");
    if folder.is_empty() || body.trim().is_empty() {
        note("an item needs some text");
        redraw();
        return JsValue::UNDEFINED;
    }
    let payload = js::obj();
    js::set_str(&payload, "folder", &folder);
    js::set_str(&payload, "body", &body);
    api::inbox_post("item-add", &payload.into(), move |v| {
        if failed(&v) {
            note(&error_text(&v));
            redraw();
            return;
        }
        let s = mjs::store_ref(STORE);
        js::set_bool(&s, "itemFormOpen", false);
        js::set_str(&s, "formBody", "");
        load_items(JsValue::UNDEFINED, js_sys::Array::new());
        load_folders(JsValue::UNDEFINED, js_sys::Array::new());
    });
    JsValue::UNDEFINED
}

fn save_item_update(_this: JsValue, _args: js_sys::Array) -> JsValue {
    let s = _this.clone();
    let id = js::get_str(&s, "itemEditing");
    if id.is_empty() {
        return JsValue::UNDEFINED;
    }
    let body = js::get_str(&s, "editBody");
    if body.trim().is_empty() {
        note("an item needs some text");
        redraw();
        return JsValue::UNDEFINED;
    }
    let state = match js::get_str(&s, "editState").as_str() {
        "running" => 1,
        "success" => 2,
        "fail" => 3,
        _ => 0,
    };
    let payload = js::obj();
    js::set_str(&payload, "id", &id);
    js::set_str(&payload, "body", &body);
    js::set_num(&payload, "state", state as f64);
    api::inbox_post("item-update", &payload.into(), move |v| {
        if failed(&v) {
            note(&error_text(&v));
            redraw();
            return;
        }
        let s = mjs::store_ref(STORE);
        js::set_str(&s, "itemEditing", "");
        js::set_bool(&s, "confirmDelete", false);
        crate::components::form_toolbar::saved_flash(STORE);
        load_items(JsValue::UNDEFINED, js_sys::Array::new());
        load_folders(JsValue::UNDEFINED, js_sys::Array::new());
    });
    JsValue::UNDEFINED
}

fn delete_item(_this: JsValue, _args: js_sys::Array) -> JsValue {
    let s = _this.clone();
    let id = js::get_str(&s, "itemEditing");
    if id.is_empty() {
        return JsValue::UNDEFINED;
    }
    if !js::get_bool(&s, "confirmDelete") {
        js::set_bool(&s, "confirmDelete", true);
        redraw();
        return JsValue::UNDEFINED;
    }
    js::set_bool(&s, "confirmDelete", false);
    js::set_str(&s, "itemEditing", "");
    let payload = js::obj();
    js::set_str(&payload, "id", &id);
    api::inbox_post("item-delete", &payload.into(), move |v| {
        if failed(&v) {
            note(&error_text(&v));
        }
        load_items(JsValue::UNDEFINED, js_sys::Array::new());
        load_folders(JsValue::UNDEFINED, js_sys::Array::new());
    });
    redraw();
    JsValue::UNDEFINED
}

fn play_item(_this: JsValue, args: js_sys::Array) -> JsValue {
    let id = arg_id(&args, 0);
    let s = _this.clone();
    let folder = js::get_str(&s, "selectedFolder");
    if folder.is_empty() {
        return JsValue::UNDEFINED;
    }
    let payload = js::obj();
    js::set_str(&payload, "folder", &folder);
    js::set_str(&payload, "id", &id);
    api::inbox_post("item-play", &payload.into(), move |v| {
        if failed(&v) {
            note(&error_text(&v));
            redraw();
            return;
        }
        load_items(JsValue::UNDEFINED, js_sys::Array::new());
    });
    JsValue::UNDEFINED
}

fn delete_folder(_this: JsValue, _args: js_sys::Array) -> JsValue {
    let s = _this.clone();
    let name = js::get_str(&s, "selectedFolder");
    if name.is_empty() {
        return JsValue::UNDEFINED;
    }
    if !js::get_bool(&s, "confirmFolderDelete") {
        js::set_bool(&s, "confirmFolderDelete", true);
        redraw();
        return JsValue::UNDEFINED;
    }
    js::set_bool(&s, "confirmFolderDelete", false);
    let payload = js::obj();
    js::set_str(&payload, "name", &name);
    api::inbox_post("folder-delete", &payload.into(), move |v| {
        if failed(&v) {
            note(&error_text(&v));
            redraw();
            return;
        }
        let s = mjs::store_ref(STORE);
        js::set_str(&s, "selectedFolder", "");
        js::set_bool(&s, "folderOpen", false);
        js::set(&s, "items", &js_sys::Array::new().into());
        load_folders(JsValue::UNDEFINED, js_sys::Array::new());
    });
    redraw();
    JsValue::UNDEFINED
}

fn assign_project(_this: JsValue, _args: js_sys::Array) -> JsValue {
    let s = _this.clone();
    let name = js::get_str(&s, "selectedFolder");
    let project = js::get_str(&s, "reassignProject").trim().to_string();
    if name.is_empty() || project.is_empty() {
        note("pick or type a project first");
        redraw();
        return JsValue::UNDEFINED;
    }
    let payload = js::obj();
    js::set_str(&payload, "name", &name);
    js::set_str(&payload, "project", &project);
    api::inbox_post("folder-update", &payload.into(), move |v| {
        if failed(&v) {
            note(&error_text(&v));
            redraw();
            return;
        }
        let s = mjs::store_ref(STORE);
        js::set_str(&s, "reassignProject", "");
        load_folders(JsValue::UNDEFINED, js_sys::Array::new());
    });
    JsValue::UNDEFINED
}

fn rotate_token(_this: JsValue, _args: js_sys::Array) -> JsValue {
    let s = _this.clone();
    let name = js::get_str(&s, "selectedFolder");
    if name.is_empty() {
        return JsValue::UNDEFINED;
    }
    let payload = js::obj();
    js::set_str(&payload, "name", &name);
    api::inbox_post("folder-token", &payload.into(), move |v| {
        if failed(&v) {
            note(&error_text(&v));
            redraw();
            return;
        }
        let s = mjs::store_ref(STORE);
        js::set_bool(&s, "tokenShown", true);
        load_folders(JsValue::UNDEFINED, js_sys::Array::new());
    });
    JsValue::UNDEFINED
}

pub fn copy_token(_this: JsValue, _args: js_sys::Array) -> JsValue {
    let token = selected_folder(&_this);
    let token = js::get_str(&token, "ingestToken");
    if token.is_empty() {
        return JsValue::UNDEFINED;
    }
    let nav = js::get(&js::global(), "navigator");
    let clipboard = js::get(&nav, "clipboard");
    if !js::is_missing(&clipboard) {
        js::call(&clipboard, "writeText", &[JsValue::from_str(&token)]);
    }
    JsValue::UNDEFINED
}

pub fn save_folder_settings(_this: JsValue, _args: js_sys::Array) -> JsValue {
    let s = _this.clone();
    let name = js::get_str(&s, "selectedFolder");
    if name.is_empty() {
        return JsValue::UNDEFINED;
    }
    let concurrency: i64 = js::get_str(&s, "formConcurrency")
        .trim()
        .parse()
        .unwrap_or(1)
        .max(1) as i64;
    let project = js::get_str(&s, "formProject").trim().to_string();
    let interaction = if js::get_str(&s, "formInteraction") == "automatic" {
        "automatic"
    } else {
        "manual"
    };
    let payload = js::obj();
    js::set_str(&payload, "name", &name);
    js::set_str(&payload, "project", &project);
    js::set_str(&payload, "interaction", interaction);
    js::set_num(&payload, "concurrency", concurrency as f64);
    api::inbox_post("folder-update", &payload.into(), move |v| {
        if failed(&v) {
            note(&error_text(&v));
            redraw();
            return;
        }
        crate::components::form_toolbar::saved_flash(STORE);
        load_folders(JsValue::UNDEFINED, js_sys::Array::new());
    });
    JsValue::UNDEFINED
}

pub fn set_concurrency(_this: JsValue, args: js_sys::Array) -> JsValue {
    js::set_str(&_this, "formConcurrency", &js::arg_str(&args, 0));
    redraw();
    JsValue::UNDEFINED
}

fn set_editing_state(_this: JsValue, args: js_sys::Array) -> JsValue {
    js::set_str(&_this, "editState", &js::arg_str(&args, 0));
    redraw();
    JsValue::UNDEFINED
}

fn set_form_project(_this: JsValue, args: js_sys::Array) -> JsValue {
    js::set_str(&_this, "formProject", &js::arg_str(&args, 0));
    redraw();
    JsValue::UNDEFINED
}

fn set_reassign_project(_this: JsValue, args: js_sys::Array) -> JsValue {
    js::set_str(&_this, "reassignProject", &js::arg_str(&args, 0));
    redraw();
    JsValue::UNDEFINED
}

pub fn token_display(_this: JsValue, _args: js_sys::Array) -> JsValue {
    if js::get_bool(&_this, "tokenShown") {
        let folder = selected_folder(&_this);
        return JsValue::from_str(&js::get_str(&folder, "ingestToken"));
    }
    JsValue::from_str("\u{2022}\u{2022}\u{2022}\u{2022}\u{2022}\u{2022}\u{2022}\u{2022}\u{2022}\u{2022}\u{2022}\u{2022}\u{2022}\u{2022}\u{2022}\u{2022}")
}

fn set_interaction(_this: JsValue, args: js_sys::Array) -> JsValue {
    let value = if js::arg_str(&args, 0) == "automatic" {
        "automatic"
    } else {
        "manual"
    };
    js::set_str(&_this, "formInteraction", value);
    redraw();
    JsValue::UNDEFINED
}

pub fn toggle_token(_this: JsValue, _args: js_sys::Array) -> JsValue {
    js::set_bool(&_this, "tokenShown", !js::get_bool(&_this, "tokenShown"));
    redraw();
    JsValue::UNDEFINED
}

/// The folder object matching `_this.selectedFolder` (empty object when
/// nothing is selected). Registered on both the app and the guide stores.
pub fn selected_folder(s: &JsValue) -> JsValue {
    let name = js::get_str(s, "selectedFolder");
    for folder in js_sys::Array::from(&js::get(s, "folders")).iter() {
        if js::get_str(&folder, "name") == name {
            return folder;
        }
    }
    js::obj().into()
}

pub fn selected(_this: JsValue, _args: js_sys::Array) -> JsValue {
    selected_folder(&_this)
}

/// Whether the selected folder's project still exists. An empty project
/// list means "not loaded yet" — assume valid rather than false-alarm.
pub fn project_valid(_this: JsValue, _args: js_sys::Array) -> JsValue {
    let name = js::get_str(&_this, "selectedFolder");
    if name.is_empty() {
        return JsValue::from_bool(true);
    }
    let folder = selected_folder(&_this);
    let project = js::get_str(&folder, "project");
    if project.is_empty() {
        return JsValue::from_bool(false);
    }
    let list = js::get(&_this, "projects");
    if js_sys::Array::from(&list).length() == 0 {
        return JsValue::from_bool(true);
    }
    for row in js_sys::Array::from(&list).iter() {
        if js::get_str(&row, "name") == project {
            return JsValue::from_bool(true);
        }
    }
    JsValue::from_bool(false)
}

pub fn toggle_item_filter(_this: JsValue, args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    let next = crate::helpers::toggle_in_array(&js::get(&s, "itemFilters"), &js::arg_str(&args, 0));
    js::set(&s, "itemFilters", &next);
    crate::helpers::ls_set_str_list(ITEM_FILTERS_KEY, &next);
    redraw();
    JsValue::UNDEFINED
}

pub fn toggle_filters_open(_this: JsValue, _args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    let open = !js::get_bool(&s, "filtersOpen");
    js::set_bool(&s, "filtersOpen", open);
    crate::helpers::ls_set_bool(FILTERS_OPEN_KEY, open);
    redraw();
    JsValue::UNDEFINED
}

pub fn rows(_this: JsValue, _args: js_sys::Array) -> JsValue {
    let filters = js::get(&_this, "itemFilters");
    let open = js::get(&_this, "openFolders");
    let out = js_sys::Array::new();
    for folder in js_sys::Array::from(&js::get(&_this, "folders")).iter() {
        let name = js::get_str(&folder, "name");
        let is_open = js::get_bool(&open, &name);
        let counts = js::get(&folder, "counts");
        let row: JsValue = js::obj().into();
        js::set_str(&row, "key", &format!("f:{name}"));
        js::set_str(&row, "kind", "folder");
        js::set_str(&row, "name", &name);
        js::set_str(&row, "icon", if is_open { "folder-open" } else { "folder" });
        js::set_bool(&row, "open", is_open);
        js::set_num(&row, "depth", 0.0);
        let waiting =
            js::get_num(&counts, "idle") as i64 + js::get_num(&counts, "running") as i64;
        js::set_num(&row, "waiting", waiting as f64);
        out.push(&row);
        if !is_open {
            continue;
        }
        for item in js_sys::Array::from(&js::get(&_this, "items")).iter() {
            if js::get_str(&item, "folder") != name {
                continue;
            }
            let state = js::get_num(&item, "state") as i64;
            let keep = state_selected(&filters, state);
            if !keep {
                continue;
            }
            let leaf: JsValue = js::obj().into();
            js::set_str(&leaf, "key", &format!("i:{}", js::get_num(&item, "id") as i64));
            js::set_str(&leaf, "kind", "item");
            js::set_num(&leaf, "id", js::get_num(&item, "id"));
            js::set_str(&leaf, "body", &js::get_str(&item, "body"));
            js::set_num(&leaf, "state", state as f64);
            js::set_str(&leaf, "tone", state_word(state));
            js::set_str(&leaf, "sessionId", &js::get_str(&item, "sessionId"));
            js::set_str(&leaf, "updatedAt", &js::get_str(&item, "updatedAt"));
            js::set_bool(&leaf, "manual", js::get_str(&folder, "interaction") == "manual");
            js::set_num(&leaf, "depth", 1.0);
            out.push(&leaf);
        }
    }
    out.into()
}

pub fn close(_this: JsValue, _args: js_sys::Array) -> JsValue {
    js::set_str(&_this, "selectedFolder", "");
    js::set_bool(&_this, "folderOpen", false);
    js::set_bool(&_this, "folderFormOpen", false);
    js::set_bool(&_this, "itemFormOpen", false);
    js::set_str(&_this, "itemEditing", "");
    js::set_bool(&_this, "confirmDelete", false);
    js::set_bool(&_this, "confirmFolderDelete", false);
    redraw();
    JsValue::UNDEFINED
}

pub fn apply_topic(v: JsValue) {
    let s = mjs::store_ref(STORE);
    let folders = js::get(&v, "folders");
    if !js_sys::Array::is_array(&folders) {
        return;
    }
    js::set(&s, "folders", &shape_folders(&folders));
    load_items(JsValue::UNDEFINED, js_sys::Array::new());
    redraw();
}

pub fn register() {
    let mut d = Def::new().named("store inbox");
    d.val("folders", &js_sys::Array::new().into())
        .val("items", &js_sys::Array::new().into())
        .val("projects", &js_sys::Array::new().into())
        .val("openFolders", &saved_open_folders())
        .str("selectedFolder", "")
        .val("itemFilters", &saved_item_filters())
        .bool("filtersOpen", saved_filters_open())
        .bool("folderOpen", false)
        .bool("folderFormOpen", false)
        .bool("itemFormOpen", false)
        .str("itemEditing", "")
        .bool("confirmDelete", false)
        .bool("confirmFolderDelete", false)
        .bool("tokenShown", false)
        .str("formError", "")
        .str("notice", "")
        .str("formName", "")
        .str("formProject", "")
        .str("formInteraction", "manual")
        .str("formConcurrency", "1")
        .str("formBody", "")
        .str("editBody", "")
        .str("editState", "idle")
        .str("reassignProject", "")
        .method("loadFolders", load_folders)
        .method("loadItems", load_items)
        .method("openFolderEdit", toggle_folder_edit)
        .method("toggleFolder", toggle_folder)
        .method("toggleItemFilter", toggle_item_filter)
        .method("toggleAllFilters", toggle_all_filters)
        .method("toggleFiltersOpen", toggle_filters_open)
        .method("rows", rows)
        .method("selected", selected)
        .method("projectValid", project_valid)
        .method("plus", plus)
        .method("openCreate", open_create)
        .method("openItemForm", open_item_form)
        .method("toggleItemEdit", toggle_item_edit)
        .method("saveFolder", save_folder)
        .method("saveItem", save_item)
        .method("saveItemUpdate", save_item_update)
        .method("deleteItem", delete_item)
        .method("playItem", play_item)
        .method("deleteFolder", delete_folder)
        .method("assignProject", assign_project)
        .method("rotateToken", rotate_token)
        .method("saveFolderSettings", save_folder_settings)
        .method("setInteraction", set_interaction)
        .method("setFormProject", set_form_project)
        .method("setEditingState", set_editing_state)
        .method("setReassignProject", set_reassign_project)
        .method("tokenDisplay", token_display)
        .method("setConcurrency", set_concurrency)
        .method("copyToken", copy_token)
        .method("toggleToken", toggle_token)
        .method("close", close);
    mjs::store(STORE, &d.finish());
}