use std::cell::Cell;

use wasm_bindgen::JsValue;

use rustex1_kit::mjs::Def;
use rustex1_kit::{js, mjs};

use crate::api;
use crate::helpers;

thread_local! {
    static REMOVE_ARM: Cell<u32> = const { Cell::new(0) };
}

pub const STORE: &str = "vcs";
pub const EXPR: &str = "$store.vcs";

fn redraw() {
    mjs::redraw();
}

fn notice(s: &JsValue, text: &str) {
    js::set_str(s, "notice", text);
    crate::components::validation_info::note("vcs-notice", "vcs", text);
}

pub fn load_repos(_this: JsValue, _args: js_sys::Array) -> JsValue {
    api::vcs_get("repos", &api::scope_query(), |v| {
        let s = mjs::store_ref(STORE);
        js::set(&s, "repos", &js::get(&v, "repos"));
        js::set(&s, "worktrees", &js::get(&v, "worktrees"));
        if js::get_bool(&s, "repoPanelOpen") {
            let name = js::get_str(&s, "repoOpen");
            if !name.is_empty() && js::get_str(&s, "repoLoadedFor") != name {
                for repo in js_sys::Array::from(&js::get(&v, "repos")).iter() {
                    if js::get_str(&repo, "name") == name {
                        js::set_str(&s, "repoDesc", &js::get_str(&repo, "description"));
                        js::set_str(&s, "repoBranch", &js::get_str(&repo, "defaultBranch"));
                        js::set_str(&s, "repoLoadedFor", &name);
                        break;
                    }
                }
            }
        }
        redraw();
    });
    JsValue::UNDEFINED
}

fn load_prs(_this: JsValue, _args: js_sys::Array) -> JsValue {
    // The server fetches everything; the pill row filters client-side.
    api::vcs_get("prs", &api::scoped_query("state=all&limit=100"), |v| {
        let s = mjs::store_ref(STORE);
        js::set(&s, "prs", &js::get(&v, "prs"));
    });
    JsValue::UNDEFINED
}

fn toggle_pr_state(_this: JsValue, args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    let next =
        crate::helpers::toggle_in_array(&js::get(&s, "prStates"), &js::arg_str(&args, 0));
    js::set(&s, "prStates", &next);
    crate::helpers::ls_set_str_list(PR_FILTERS_KEY, &next);
    redraw();
    JsValue::UNDEFINED
}

fn toggle_filters_open(_this: JsValue, _args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    let open = !js::get_bool(&s, "filtersOpen");
    js::set_bool(&s, "filtersOpen", open);
    crate::helpers::ls_set_bool(PR_FILTERS_OPEN_KEY, open);
    redraw();
    JsValue::UNDEFINED
}

fn state_selected(states: &JsValue, state: &str) -> bool {
    crate::helpers::arr_has(states, state)
}

pub const ALL_PR_FILTERS: &[&str] = &["open", "review", "approved", "merged", "rejected"];

fn toggle_all_pr_states(_this: JsValue, _args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    let cur = js::get(&s, "prStates");
    let all_on = ALL_PR_FILTERS.iter().all(|f| crate::helpers::arr_has(&cur, f));
    let next = if all_on {
        js_sys::Array::new().into()
    } else {
        crate::helpers::str_array(ALL_PR_FILTERS)
    };
    js::set(&s, "prStates", &next);
    crate::helpers::ls_set_str_list(PR_FILTERS_KEY, &next);
    redraw();
    JsValue::UNDEFINED
}

fn fetch_pr_detail(repo: &str, number: &str) {
    let repo_q = repo.to_string();
    let number_q = number.to_string();
    api::vcs_get("pr", &api::scoped_query(&format!("repo={repo}&number={number}")), move |v| {
        let s = mjs::store_ref(STORE);
        let pr = js::get(&v, "pr");
        if js::get_str(&s, "prRepo") == repo_q && js::get_str(&s, "prNumber") == number_q {
            js::set(&s, "pr", &pr);
            let desc = js::get_str(&pr, "description");
            js::set_str(&s, "descriptionHtml", &helpers::markdown_to_html(&if desc.trim().is_empty() { "_No description._".to_string() } else { desc }));
            redraw();
        }
    });
    let repo_q = repo.to_string();
    let number_q = number.to_string();
    api::vcs_get("pr-status", &api::scoped_query(&format!("repo={repo}&number={number}")), move |v| {
        let s = mjs::store_ref(STORE);
        if js::get_str(&s, "prRepo") == repo_q && js::get_str(&s, "prNumber") == number_q {
            js::set(&s, "status", &js::get(&v, "status"));
            js::set(&s, "checks", &js::get(&v, "checks"));
            redraw();
        }
    });
    let repo_q = repo.to_string();
    let number_q = number.to_string();
    api::vcs_text("pr-diff", &format!("repo={repo_q}&number={number_q}"), move |v| {
        let s = mjs::store_ref(STORE);
        let text = v.as_string().unwrap_or_default();
        if js::get_str(&s, "prRepo") == repo_q && js::get_str(&s, "prNumber") == number_q {
            js::set_str(&s, "diffText", &text);
            js::set(&s, "diffFiles", &crate::components::diff_view::parse_json(&text));
            js::set_bool(&s, "diffLoading", false);
            redraw();
        }
    });
}

fn show_pr(_this: JsValue, args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    let repo = js::arg_str(&args, 0);
    let number = js::arg_str(&args, 1);
    js::set_str(&s, "prRepo", &repo);
    js::set_str(&s, "prNumber", &number);
    js::set_bool(&s, "prOpen", true);
    js::set_bool(&s, "prFormOpen", false);
    js::set(&s, "pr", &js::obj());
    js::set(&s, "status", &js::obj());
    js::set_str(&s, "diffText", "");
    js::set_bool(&s, "diffLoading", true);
    js::set_str(&mjs::store_ref("home"), "primary", "pr");
    fetch_pr_detail(&repo, &number);
    JsValue::UNDEFINED
}

fn open_pr(this: JsValue, args: js_sys::Array) -> JsValue {
    let (repo, number) = (js::arg_str(&args, 0), js::arg_str(&args, 1));
    mjs::router_set(&crate::components::scope::pr_path(&repo, &number));
    show_pr(this, args)
}

fn leave_to_list() {
    let s = mjs::store_ref(STORE);
    js::set_bool(&s, "prOpen", false);
    js::set_str(&mjs::store_ref("home"), "primary", "prs");
    mjs::router_set(&crate::components::scope::prs_path());
}

fn toggle_pr(_this: JsValue, args: js_sys::Array) -> JsValue {
    let repo = js::arg_str(&args, 0);
    let number = js::arg_str(&args, 1);
    if repo.is_empty() || number.is_empty() {
        return JsValue::UNDEFINED;
    }
    open_pr(_this, args)
}

fn set_diff_mode(_this: JsValue, args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    js::set_str(&s, "diffMode", &js::arg_str(&args, 0));
    redraw();
    JsValue::UNDEFINED
}

const DIFF_OPEN_KEY: &str = "vcs.diffOpen";
const PR_FILTERS_OPEN_KEY: &str = "chat.vcs.filtersOpen";
const PR_FILTERS_KEY: &str = "chat.vcs.prStates";
const WT_OPEN_KEY: &str = "chat.vcs.wtOpen";
const PRS_OPEN_KEY: &str = "chat.vcs.prsOpen";

fn saved_wt_open() -> JsValue {
    crate::helpers::ls_object(WT_OPEN_KEY).unwrap_or_else(|| js::obj().into())
}

fn saved_prs_open() -> JsValue {
    crate::helpers::ls_object(PRS_OPEN_KEY).unwrap_or_else(|| js::obj().into())
}

fn saved_pr_states() -> JsValue {
    crate::helpers::ls_str_list(PR_FILTERS_KEY)
        .unwrap_or_else(|| crate::helpers::str_array(&["open", "review", "approved"]))
}

fn saved_pr_filters_open() -> bool {
    crate::helpers::ls_bool(PR_FILTERS_OPEN_KEY, false)
}

fn diff_open_from_storage() -> bool {
    crate::helpers::ls_bool_flag(DIFF_OPEN_KEY)
}

fn toggle_diff(_this: JsValue, _args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    let open = !js::get_bool(&s, "diffOpen");
    js::set_bool(&s, "diffOpen", open);
    crate::helpers::ls_set_flag(DIFF_OPEN_KEY, open);
    redraw();
    JsValue::UNDEFINED
}

fn show_pr_form(_this: JsValue, args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    let repo = if args.length() > 0 { js::arg_str(&args, 0) } else { String::new() };
    js::set_bool(&s, "prFormOpen", true);
    js::set_bool(&s, "prOpen", false);
    js::set_str(&s, "formError", "");
    if !repo.is_empty() {
        js::set_str(&s, "formRepo", &repo);
        load_branches_of(&repo);
    }
    js::set_str(&mjs::store_ref("home"), "primary", "pr");
    JsValue::UNDEFINED
}

fn open_pr_form(this: JsValue, args: js_sys::Array) -> JsValue {
    let repo = if args.length() > 0 { js::arg_str(&args, 0) } else { String::new() };
    mjs::router_set(&crate::components::scope::pr_form_path(&repo));
    show_pr_form(this, args)
}

fn load_branches_of(repo: &str) {
    let repo_owned = repo.to_string();
    api::vcs_get("branches", &api::scoped_query(&format!("repo={repo_owned}")), move |v| {
        let s = mjs::store_ref(STORE);
        if js::get_str(&s, "formRepo") != repo_owned {
            return;
        }
        let branches = js_sys::Array::from(&js::get(&v, "branches"));
        let source = js_sys::Array::new();
        let target = js_sys::Array::new();
        for b in branches.iter() {
            let name = js::get_str(&b, "name");
            let row = js::obj();
            js::set_str(&row, "name", &name);
            js::set_bool(&row, "isDefault", js::get_bool(&b, "isDefault"));
            source.push(&row);
            if js::get_bool(&b, "isDefault") {
                js::set_str(&mjs::store_ref(STORE), "formTarget", &name);
            }
            target.push(&row);
        }
        js::set(&s, "formSourceBranches", &source);
        js::set(&s, "formTargetBranches", &target);
        redraw();
    });
}

fn pick_form_repo(_this: JsValue, args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    let repo = js::arg_str(&args, 0);
    js::set_str(&s, "formRepo", &repo);
    js::set_str(&s, "formSource", "");
    load_branches_of(&repo);
    redraw();
    JsValue::UNDEFINED
}

fn pick_form_branch(_this: JsValue, args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    let which = js::arg_str(&args, 0);
    let name = js::arg_str(&args, 1);
    if which == "source" {
        js::set_str(&s, "formSource", &name);
    } else {
        js::set_str(&s, "formTarget", &name);
    }
    redraw();
    JsValue::UNDEFINED
}

fn form_input(_this: JsValue, args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    let field = js::arg_str(&args, 0);
    let value = js::arg_str(&args, 1);
    js::set_str(&s, &field, &value);
    JsValue::UNDEFINED
}

fn create_pr(_this: JsValue, _args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    let repo = js::get_str(&s, "formRepo");
    let source = js::get_str(&s, "formSource");
    let target = js::get_str(&s, "formTarget");
    let title = js::get_str(&s, "formTitle");
    let description = js::get_str(&s, "formDescription");
    let attachments = js::get_str(&s, "formAttachments");
    if repo.is_empty() || source.is_empty() || title.trim().is_empty() {
        notice(&s, "a pull request needs a repo, a source branch and a title");
        redraw();
        return JsValue::UNDEFINED;
    }
    let payload = js::obj();
    js::set_str(&payload, "repo", &repo);
    js::set_str(&payload, "sourceBranch", &source);
    js::set_str(&payload, "targetBranch", &target);
    js::set_str(&payload, "title", &title);
    js::set_str(&payload, "description", &description);
    let list = js_sys::Array::new();
    for line in attachments.lines() {
        let path = line.trim();
        if path.is_empty() {
            continue;
        }
        let item = js::obj();
        js::set_str(&item, "path", path);
        list.push(&item);
    }
    if list.length() > 0 {
        js::set(&payload, "attachments", &list);
    }
    api::vcs_post("pr-create", &payload.into(), move |v| {
        let s = mjs::store_ref(STORE);
        if js::get(&v, "ok").as_bool() == Some(false) {
            let error = js::get_str(&v, "error");
            js::set_str(&s, "formError", &if error.is_empty() { "could not open the pull request".to_string() } else { error });
            redraw();
            return;
        }
        let pr = js::get(&v, "pr");
        let repo = js::get_str(&pr, "repo");
        let number = js::get_str(&pr, "number");
        js::set_bool(&s, "prFormOpen", false);
        load_prs(JsValue::UNDEFINED, js_sys::Array::new());
        let args = js_sys::Array::new();
        args.push(&JsValue::from_str(&repo));
        args.push(&JsValue::from_str(&number));
        open_pr(JsValue::UNDEFINED, args);
    });
    redraw();
    JsValue::UNDEFINED
}

fn submit_review(_this: JsValue, _args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    let repo = js::get_str(&s, "prRepo");
    let number = js::get_str(&s, "prNumber");
    let decision = js::get_str(&s, "reviewDecision");
    let comment = js::get_str(&s, "reviewComment");
    if decision.is_empty() {
        notice(&s, "pick a decision first");
        redraw();
        return JsValue::UNDEFINED;
    }
    let payload = js::obj();
    js::set_str(&payload, "repo", &repo);
    js::set_str(&payload, "number", &number);
    js::set_str(&payload, "decision", &decision);
    js::set_str(&payload, "comment", &comment);
    api::vcs_post("pr-review", &payload.into(), move |v| {
        let s = mjs::store_ref(STORE);
        if js::get(&v, "ok").as_bool() == Some(false) {
            notice(&s, &js::get_str(&v, "error"));
            redraw();
            return;
        }
        js::set_str(&s, "reviewComment", "");
        load_prs(JsValue::UNDEFINED, js_sys::Array::new());
        let args = js_sys::Array::new();
        args.push(&JsValue::from_str(&js::get_str(&s, "prRepo")));
        args.push(&JsValue::from_str(&js::get_str(&s, "prNumber")));
        open_pr(JsValue::UNDEFINED, args);
    });
    redraw();
    JsValue::UNDEFINED
}

fn set_review_decision(_this: JsValue, args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    js::set_str(&s, "reviewDecision", &js::arg_str(&args, 0));
    redraw();
    JsValue::UNDEFINED
}

fn merge_pr(_this: JsValue, _args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    let repo = js::get_str(&s, "prRepo");
    let number = js::get_str(&s, "prNumber");
    let payload = js::obj();
    js::set_str(&payload, "repo", &repo);
    js::set_str(&payload, "number", &number);
    api::vcs_post("pr-merge", &payload.into(), move |v| {
        let s = mjs::store_ref(STORE);
        if js::get(&v, "ok").as_bool() == Some(false) {
            notice(&s, &js::get_str(&v, "error"));
            redraw();
            return;
        }
        load_prs(JsValue::UNDEFINED, js_sys::Array::new());
        let args = js_sys::Array::new();
        args.push(&JsValue::from_str(&js::get_str(&s, "prRepo")));
        args.push(&JsValue::from_str(&js::get_str(&s, "prNumber")));
        open_pr(JsValue::UNDEFINED, args);
    });
    redraw();
    JsValue::UNDEFINED
}

fn cleanup_pr(_this: JsValue, args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    let delete_branch = js::arg_str(&args, 0) == "branch";
    let payload = js::obj();
    js::set_str(&payload, "repo", &js::get_str(&s, "prRepo"));
    js::set_str(&payload, "number", &js::get_str(&s, "prNumber"));
    js::set_bool(&payload, "deleteBranch", delete_branch);
    js::set_bool(&payload, "reapWorktree", true);
    api::vcs_post("pr-cleanup", &payload.into(), move |v| {
        let s = mjs::store_ref(STORE);
        if js::get(&v, "ok").as_bool() == Some(false) {
            notice(&s, &js::get_str(&v, "error"));
        } else {
            notice(&s, "cleaned up");
        }
        load_repos(JsValue::UNDEFINED, js_sys::Array::new());
        let args = js_sys::Array::new();
        args.push(&JsValue::from_str(&js::get_str(&s, "prRepo")));
        args.push(&JsValue::from_str(&js::get_str(&s, "prNumber")));
        open_pr(JsValue::UNDEFINED, args);
    });
    redraw();
    JsValue::UNDEFINED
}

fn delete_pr(_this: JsValue, _args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    let repo = js::get_str(&s, "prRepo");
    let number = js::get_str(&s, "prNumber");
    if js::get_str(&s, "deleteArmed") != number {
        js::set_str(&s, "deleteArmed", &number);
        notice(&s, "press delete again to remove this pull request and its attachments");
        redraw();
        return JsValue::UNDEFINED;
    }
    js::set_str(&s, "deleteArmed", "");
    api::vcs_delete("pr-delete", &format!("repo={repo}&number={number}"), move |v| {
        let s = mjs::store_ref(STORE);
        if js::get(&v, "ok").as_bool() == Some(false) {
            notice(&s, &js::get_str(&v, "error"));
        }
        leave_to_list();
        load_prs(JsValue::UNDEFINED, js_sys::Array::new());
    });
    redraw();
    JsValue::UNDEFINED
}

fn add_attachment(_this: JsValue, _args: js_sys::Array) -> JsValue {
    let doc = js::get(&js::global(), "document");
    let input = js::call(&doc, "querySelector", &[JsValue::from_str("#home .pr-attach-input")]);
    if !js::is_missing(&input) {
        js::call(&input, "click", &[]);
    }
    JsValue::UNDEFINED
}

fn attachment_chosen(_this: JsValue, args: js_sys::Array) -> JsValue {
    let ev = js::arg(&args, 0);
    let target = js::get(&ev, "target");
    let files = js::get(&target, "files");
    let file = js_sys::Array::from(&files).get(0);
    if file.is_null() || file.is_undefined() {
        return JsValue::UNDEFINED;
    }
    let s = mjs::store_ref(STORE);
    let repo = js::get_str(&s, "prRepo");
    let number = js::get_str(&s, "prNumber");
    if repo.is_empty() || number.is_empty() {
        notice(&s, "open a pull request before attaching files");
        redraw();
        return JsValue::UNDEFINED;
    }
    let name = js::get_str(&file, "name");
    let url = format!("/api/vcs/pr-attach?repo={repo}&number={number}&name={name}");
    let done = wasm_bindgen::closure::Closure::once_into_js(move |resp: JsValue| {
        let parsed = wasm_bindgen::closure::Closure::once_into_js(move |_v: JsValue| {
            let args = js_sys::Array::new();
            args.push(&JsValue::from_str(&repo));
            args.push(&JsValue::from_str(&number));
            open_pr(JsValue::UNDEFINED, args);
        });
        let body = js::call(&resp, "json", &[]);
        js::call(&body, "then", &[parsed]);
    });
    let opts = js::obj();
    js::set_str(&opts, "method", "POST");
    js::set(&opts, "body", &file);
    let fetch = js::call(&js::global(), "fetch", &[JsValue::from_str(&url), opts.into()]);
    js::call(&fetch, "then", &[done]);
    JsValue::UNDEFINED
}

fn accent_of(_this: JsValue, args: js_sys::Array) -> JsValue {
    JsValue::from_str(&crate::components::live::accent_for(&js::arg_str(&args, 0)))
}

fn icon_of(_this: JsValue, args: js_sys::Array) -> JsValue {
    JsValue::from_str(&crate::components::live::icon_for(&js::arg_str(&args, 0)))
}

fn detach_attachment(_this: JsValue, args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    let repo = js::get_str(&s, "prRepo");
    let number = js::get_str(&s, "prNumber");
    let id = js::arg_num(&args, 0, 0.0) as i64;
    if repo.is_empty() || number.is_empty() || id <= 0 {
        return JsValue::UNDEFINED;
    }
    let repo_c = repo.clone();
    let number_c = number.clone();
    api::vcs_delete("pr-detach", &format!("repo={repo}&number={number}&id={id}"), move |v| {
        let s = mjs::store_ref(STORE);
        if js::get(&v, "ok").as_bool() == Some(false) {
            notice(&s, &js::get_str(&v, "error"));
            redraw();
            return;
        }
        let args = js_sys::Array::new();
        args.push(&JsValue::from_str(&repo_c));
        args.push(&JsValue::from_str(&number_c));
        open_pr(JsValue::UNDEFINED, args);
    });
    JsValue::UNDEFINED
}

fn repo_remove(_this: JsValue, _args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    let name = js::get_str(&s, "repoOpen");
    if js::get_str(&s, "removeArmed") != name {
        js::set_str(&s, "removeArmed", &name);
        redraw();
        let gen = REMOVE_ARM.with(|g| {
            let next = g.get() + 1;
            g.set(next);
            next
        });
        let name_owned = name.clone();
        rustex1_kit::lifecycle::after(3000.0, move || {
            let current = REMOVE_ARM.with(|g| g.get());
            if current != gen {
                return;
            }
            let s = mjs::store_ref(STORE);
            if js::get_str(&s, "removeArmed") != name_owned {
                return;
            }
            js::set_str(&s, "removeArmed", "");
            redraw();
        });
        return JsValue::UNDEFINED;
    }
    js::set_str(&s, "removeArmed", "");
    let mut repo_id = String::new();
    for repo in js_sys::Array::from(&js::get(&s, "repos")).iter() {
        if js::get_str(&repo, "name") == name {
            repo_id = js::get_str(&repo, "id");
            break;
        }
    }
    let payload = js::obj();
    js::set_str(&payload, "id", &repo_id);
    api::vcs_post("repo-remove", &payload.into(), move |v| {
        let s = mjs::store_ref(STORE);
        if js::get(&v, "ok").as_bool() == Some(false) {
            js::set_str(&s, "repoError", &js::get_str(&v, "error"));
            redraw();
            return;
        }
        js::set_bool(&s, "repoPanelOpen", false);
        js::set_str(&s, "repoOpen", "");
        leave_repo_edit();
        notice(&s, "untracked — the repo on disk is untouched");
        load_repos(JsValue::UNDEFINED, js_sys::Array::new());
    });
    redraw();
    JsValue::UNDEFINED
}

fn prs_for_repo(_this: JsValue, args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    let repo = js::arg_str(&args, 0);
    let states = js::get(&s, "prStates");
    let out = js_sys::Array::new();
    for pr in js_sys::Array::from(&js::get(&s, "prs")).iter() {
        if js::get_str(&pr, "repo") != repo {
            continue;
        }
        let state = js::get_str(&pr, "state");
        if !state_selected(&states, &state) {
            continue;
        }
        out.push(&pr);
    }
    out.into()
}

fn repo_names(_this: JsValue, _args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    let out = js_sys::Array::new();
    for repo in js_sys::Array::from(&js::get(&s, "repos")).iter() {
        out.push(&js::get(&repo, "name"));
    }
    out.into()
}

fn repo_label(_this: JsValue, args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    let name = js::arg_str(&args, 0);
    for repo in js_sys::Array::from(&js::get(&s, "repos")).iter() {
        if js::get_str(&repo, "name") == name {
            return js::get(&repo, "name");
        }
    }
    JsValue::from_str(&name)
}

fn enc_repo(v: &str) -> String {
    js_sys::encode_uri_component(v).as_string().unwrap_or_default()
}

fn repo_path(s: &JsValue) -> String {
    let team = if mjs::has_store("scope") { js::get_str(&mjs::store_ref("scope"), "team") } else { String::new() };
    let slug = if mjs::has_store("scope") { js::get_str(&mjs::store_ref("scope"), "slug") } else { String::new() };
    if !team.is_empty() && !slug.is_empty() {
        format!("/team/{}/activity/{}/repos", enc_repo(&team), enc_repo(&slug))
    } else {
        let _ = s;
        "/repos".to_string()
    }
}

fn repo_edit_path(s: &JsValue, name: &str) -> String {
    format!("{}/{}", repo_path(s), enc_repo(name))
}

fn set_repo_route(path: &str) {
    let current = js::get_str(&js::get(&js::global(), "location"), "pathname");
    if current != path {
        mjs::router_set(path);
    }
}

fn leave_repo_edit() {
    let path = js::get_str(&js::get(&js::global(), "location"), "pathname");
    let parts: Vec<&str> = path.trim_matches('/').split('/').collect();
    let tail: &[&str] = if parts.len() >= 4 && parts[0] == "team" && parts[2] == "activity" {
        &parts[4..]
    } else {
        &parts[..]
    };
    if matches!(tail, ["repos", _]) {
        let s = mjs::store_ref(STORE);
        let target = repo_path(&s);
        set_repo_route(&target);
    }
}

#[allow(dead_code)]
pub fn leave_repo_edit_from_live() {
    leave_repo_edit();
}

fn open_repo(_this: JsValue, args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    let name = js::arg_str(&args, 0);
    js::set_str(&s, "repoOpen", &name);
    js::set_bool(&s, "repoPanelOpen", true);
    js::set_str(&s, "removeArmed", "");
    js::set_str(&s, "repoLoadedFor", "");
    for repo in js_sys::Array::from(&js::get(&s, "repos")).iter() {
        if js::get_str(&repo, "name") == name {
            js::set_str(&s, "repoDesc", &js::get_str(&repo, "description"));
            js::set_str(&s, "repoBranch", &js::get_str(&repo, "defaultBranch"));
            js::set_str(&s, "repoLoadedFor", &name);
            break;
        }
    }
    js::set_str(&s, "repoError", "");
    let path = repo_edit_path(&s, &name);
    set_repo_route(&path);
    redraw();
    JsValue::UNDEFINED
}

fn toggle_repo(_this: JsValue, args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    let name = js::arg_str(&args, 0);
    if name.is_empty() {
        return JsValue::UNDEFINED;
    }
    if js::get_bool(&s, "repoPanelOpen") && js::get_str(&s, "repoOpen") == name {
        js::set_bool(&s, "repoPanelOpen", false);
        js::set_str(&s, "repoOpen", "");
        js::set_str(&s, "removeArmed", "");
        leave_repo_edit();
        redraw();
        return JsValue::UNDEFINED;
    }
    open_repo(_this, args)
}

fn close_repo(_this: JsValue, _args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    js::set_bool(&s, "repoPanelOpen", false);
    js::set_str(&s, "removeArmed", "");
    leave_repo_edit();
    redraw();
    JsValue::UNDEFINED
}

fn repo_save(_this: JsValue, _args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    let name = js::get_str(&s, "repoOpen");
    let mut repo_id = String::new();
    for repo in js_sys::Array::from(&js::get(&s, "repos")).iter() {
        if js::get_str(&repo, "name") == name {
            repo_id = js::get_str(&repo, "id");
            break;
        }
    }
    if repo_id.is_empty() {
        return JsValue::UNDEFINED;
    }
    let patch = js::obj();
    js::set_str(&patch, "description", &js::get_str(&s, "repoDesc"));
    js::set_str(&patch, "defaultBranch", &js::get_str(&s, "repoBranch"));
    let payload = js::obj();
    js::set_str(&payload, "id", &repo_id);
    js::set(&payload, "patch", &patch);
    api::vcs_post("repo-update", &payload.into(), move |v| {
        let s = mjs::store_ref(STORE);
        if js::get(&v, "ok").as_bool() == Some(false) {
            js::set_str(&s, "repoError", &js::get_str(&v, "error"));
            redraw();
            return;
        }
        notice(&s, "saved");
        crate::components::form_toolbar::saved_flash("vcs");
        load_repos(JsValue::UNDEFINED, js_sys::Array::new());
    });
    redraw();
    JsValue::UNDEFINED
}

fn worktrees_for_repo(_this: JsValue, args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    let repo_id = js::arg_str(&args, 0);
    let out = js_sys::Array::new();
    for wt in js_sys::Array::from(&js::get(&s, "worktrees")).iter() {
        if js::get_str(&wt, "repoId") == repo_id {
            out.push(&wt);
        }
    }
    out.into()
}

fn toggle_prs_group(this: JsValue, args: js_sys::Array) -> JsValue {
    let name = js::arg_str(&args, 0);
    if name.is_empty() {
        return JsValue::UNDEFINED;
    }
    let map = js::get(&this, "prsOpen");
    let open = js::get(&map, &name).as_bool().unwrap_or(true);
    if !map.is_object() {
        js::set(&this, "prsOpen", &js::obj());
    }
    let map = js::get(&this, "prsOpen");
    js::set(&map, &name, &JsValue::from_bool(!open));
    crate::helpers::ls_set_object(PRS_OPEN_KEY, &js::get(&this, "prsOpen"));
    redraw();
    JsValue::UNDEFINED
}

fn toggle_wt_group(this: JsValue, args: js_sys::Array) -> JsValue {
    let id = js::arg_str(&args, 0);
    if id.is_empty() {
        return JsValue::UNDEFINED;
    }
    let map = js::get(&this, "wtOpen");
    let open = js::get(&map, &id).as_bool().unwrap_or(true);
    if !map.is_object() {
        js::set(&this, "wtOpen", &js::obj());
    }
    let map = js::get(&this, "wtOpen");
    js::set(&map, &id, &JsValue::from_bool(!open));
    crate::helpers::ls_set_object(WT_OPEN_KEY, &js::get(&this, "wtOpen"));
    redraw();
    JsValue::UNDEFINED
}

fn rows_of(value: &JsValue) -> js_sys::Array {
    if js_sys::Array::is_array(value) {
        js_sys::Array::from(value)
    } else {
        js_sys::Array::new()
    }
}

pub(crate) fn thread_edges(pr: &JsValue, kind: &str, index: f64) -> String {
    let mut authors: Vec<String> = Vec::new();
    let mut slots: Vec<(&str, usize)> = Vec::new();
    if !js::get_str(pr, "description").trim().is_empty() {
        let named = js::get_str(pr, "authorName");
        authors.push(if named.is_empty() { js::get_str(pr, "author") } else { named });
        slots.push(("desc", 0));
    }
    for (i, rv) in rows_of(&js::get(pr, "reviews")).iter().enumerate() {
        authors.push(js::get_str(&rv, "reviewer"));
        slots.push(("review", i));
    }
    if js::get_str(pr, "state") == "merged" && !js::get_str(pr, "mergeCommit").is_empty() {
        authors.push(js::get_str(pr, "mergedBy"));
        slots.push(("merge", 0));
    }
    for (i, ev) in rows_of(&js::get(pr, "events")).iter().enumerate() {
        authors.push(js::get_str(&ev, "actor"));
        slots.push(("event", i));
    }
    let at = index.max(0.0) as usize;
    let Some(pos) = slots.iter().position(|(k, i)| *k == kind && *i == at) else {
        return String::new();
    };
    let first = pos == 0 || authors[pos - 1] != authors[pos];
    let last = pos + 1 == authors.len() || authors[pos + 1] != authors[pos];
    if first && last {
        return String::new();
    }
    let mut out = String::from("in-turn");
    if first {
        out.push_str(" turn-first");
    }
    if last {
        out.push_str(" turn-last");
    }
    out
}

fn thread_edge(_this: JsValue, args: js_sys::Array) -> JsValue {
    let pr = js::get(&mjs::store_ref(STORE), "pr");
    JsValue::from_str(&thread_edges(&pr, &js::arg_str(&args, 0), js::arg_num(&args, 1, 0.0)))
}

fn checks_ok(_this: JsValue, _args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    for check in js_sys::Array::from(&js::get(&s, "checks")).iter() {
        let state = js::get_str(&check, "state");
        if state != "success" && state != "aborted" {
            return JsValue::FALSE;
        }
    }
    JsValue::TRUE
}

fn checks_pending(_this: JsValue, _args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    for check in js_sys::Array::from(&js::get(&s, "checks")).iter() {
        let state = js::get_str(&check, "state");
        if state != "success" && state != "aborted" && state != "failure" {
            return JsValue::TRUE;
        }
    }
    JsValue::FALSE
}

fn ready_to_merge(_this: JsValue, _args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    let status = js::get(&s, "status");
    let approved = js::get_bool(&status, "approved");
    let mergeable = js::get_str(&status, "mergeable");
    let state = js::get_str(&status, "state");
    if state == "merged" || state == "rejected" {
        return JsValue::FALSE;
    }
    JsValue::from_bool(approved && mergeable == "clean" && checks_ok(JsValue::UNDEFINED, js_sys::Array::new()).as_bool().unwrap_or(false))
}

fn merge_reason(_this: JsValue, _args: js_sys::Array) -> JsValue {
    let s = mjs::store_ref(STORE);
    let status = js::get(&s, "status");
    let state = js::get_str(&status, "state");
    if state == "merged" {
        return JsValue::from_str("merged");
    }
    if state == "rejected" {
        return JsValue::from_str("rejected");
    }
    if !js::get_bool(&status, "approved") {
        let approvals = js::get(&status, "approvals").as_f64().unwrap_or(0.0);
        let need = js::get(&status, "minApprovals").as_f64().unwrap_or(1.0);
        return JsValue::from_str(&format!("{approvals:.0} of {need:.0} approvals"));
    }
    if checks_pending(JsValue::UNDEFINED, js_sys::Array::new()).as_bool().unwrap_or(false) {
        return JsValue::from_str("checks still running");
    }
    if !checks_ok(JsValue::UNDEFINED, js_sys::Array::new()).as_bool().unwrap_or(false) {
        return JsValue::from_str("checks failed");
    }
    if js::get_str(&status, "mergeable") == "conflict" {
        return JsValue::from_str("conflicts with the target branch");
    }
    if js::get_str(&status, "mergeable").is_empty() {
        return JsValue::from_str("mergeability unknown");
    }
    JsValue::from_str("")
}

pub fn apply_topic(v: JsValue) {
    let s = mjs::store_ref(STORE);
    let repos = js::get(&v, "repos");
    let prs = js::get(&v, "prs");
    if !js_sys::Array::is_array(&repos) {
        return;
    }
    let scope = mjs::store_ref("scope");
    let (team, activity) = (js::get_str(&scope, "team"), js::get_str(&scope, "slug"));
    if team.is_empty() || activity.is_empty() {
        js::set(&s, "repos", &repos);
        js::set(&s, "worktrees", &js::get(&v, "worktrees"));
        js::set(&s, "prs", &prs);
    } else {
        let keep = js_sys::Array::new();
        let ids = js_sys::Array::new();
        for r in js_sys::Array::from(&repos).iter() {
            if js::get_str(&r, "team") == team && js::get_str(&r, "activity") == activity {
                ids.push(&JsValue::from_str(&js::get_str(&r, "id")));
                keep.push(&r);
            }
        }
        let has = |id: &str| ids.iter().any(|v| v.as_string().as_deref() == Some(id));
        let wts = js_sys::Array::new();
        for w in js_sys::Array::from(&js::get(&v, "worktrees")).iter() {
            if has(&js::get_str(&w, "repoId")) { wts.push(&w); }
        }
        let pkeep = js_sys::Array::new();
        for p in js_sys::Array::from(&prs).iter() {
            if has(&js::get_str(&p, "repoId")) { pkeep.push(&p); }
        }
        js::set(&s, "repos", &keep.into());
        js::set(&s, "worktrees", &wts.into());
        js::set(&s, "prs", &pkeep.into());
    }
    if js::get_bool(&s, "prOpen") {
        let repo = js::get_str(&s, "prRepo");
        let number = js::get_str(&s, "prNumber");
        if !repo.is_empty() && !number.is_empty() {
            fetch_pr_detail(&repo, &number);
        }
    }
}

pub fn register() {
    let mut d = Def::new().named("store vcs");
    d.val("repos", &js_sys::Array::new().into())
        .val("worktrees", &js_sys::Array::new().into())
        .val("prs", &js_sys::Array::new().into())
        .val("checks", &js_sys::Array::new().into())
        .val("wtOpen", &saved_wt_open())
        .val("prsOpen", &saved_prs_open())
        .val("pr", &js::obj().into())
        .val("status", &js::obj().into())
        .val("diffFiles", &js_sys::Array::new().into())
        .val("formSourceBranches", &js_sys::Array::new().into())
        .val("formTargetBranches", &js_sys::Array::new().into())
        .val("prStates", &saved_pr_states())
        .bool("filtersOpen", saved_pr_filters_open())
        .str("prRepo", "")
        .str("prNumber", "")
        .str("diffText", "")
        .str("diffMode", "code")
        .bool("diffOpen", diff_open_from_storage())
        .str("descriptionHtml", "")
        .str("reviewDecision", "comment")
        .str("reviewComment", "")
        .str("formRepo", "")
        .str("formSource", "")
        .str("formTarget", "")
        .str("formTitle", "")
        .str("formDescription", "")
        .str("formAttachments", "")
        .str("formError", "")
        .str("repoOpen", "")
        .str("repoDesc", "")
        .str("repoBranch", "")
        .str("repoError", "")
        .str("repoLoadedFor", "")
        .str("removeArmed", "")
        .bool("repoPanelOpen", false)
        .str("deleteArmed", "")
        .str("notice", "")
        .bool("prOpen", false)
        .bool("prFormOpen", false)
        .bool("diffLoading", false)
        .method("loadRepos", load_repos)
        .method("loadPrs", load_prs)
        .method("togglePrState", toggle_pr_state)
        .method("toggleAllPrStates", toggle_all_pr_states)
        .method("toggleFiltersOpen", toggle_filters_open)
        .method("openPr", open_pr)
        .method("showPr", show_pr)
        .method("showPrForm", show_pr_form)
        .method("togglePr", toggle_pr)
        .method("setDiffMode", set_diff_mode)
        .method("toggleDiff", toggle_diff)
        .method("openPrForm", open_pr_form)
        .method("openRepo", open_repo)
        .method("toggleRepo", toggle_repo)
        .method("closeRepo", close_repo)
        .method("repoSave", repo_save)
        .method("pickFormRepo", pick_form_repo)
        .method("pickFormBranch", pick_form_branch)
        .method("formInput", form_input)
        .method("createPr", create_pr)
        .method("submitReview", submit_review)
        .method("setReviewDecision", set_review_decision)
        .method("mergePr", merge_pr)
        .method("cleanupPr", cleanup_pr)
        .method("deletePr", delete_pr)
        .method("addAttachment", add_attachment)
        .method("attachmentChosen", attachment_chosen)
        .method("accentOf", accent_of)
        .method("iconOf", icon_of)
        .method("relAgo", crate::components::live::rel_ago)
        .method("threadEdge", thread_edge)
        .method("detachAttachment", detach_attachment)
        .method("repoRemove", repo_remove)
        .method("prsForRepo", prs_for_repo)
        .method("repoNames", repo_names)
        .method("repoLabel", repo_label)
        .method("worktreesForRepo", worktrees_for_repo)
        .method("toggleWtGroup", toggle_wt_group)
        .method("togglePrsGroup", toggle_prs_group)
        .method("checksOk", checks_ok)
        .method("checksPending", checks_pending)
        .method("readyToMerge", ready_to_merge)
        .method("mergeReason", merge_reason);
    mjs::store(STORE, &d.finish());
}
