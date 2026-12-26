use rustex1_kit::h::{lit, m, Node};
use rustex1_kit::{js, mjs};
use wasm_bindgen::JsValue;

use crate::components::{name_tag, samples};
use crate::css;

pub const CSS: &str = r#"
.mjs-chat .composer {
  --composer-glow: #1f3b9b;
  border-top: 1px solid var(--mjs-line);
  background: var(--mjs-panel);
  padding: 12px 16px 16px;
  flex-shrink: 0;
  position: relative;
  isolation: isolate;
}
.mjs-chat .composer::before {
  content: "";
  position: absolute;
  left: 0;
  right: 0;
  bottom: 0;
  height: 170px;
  z-index: -1;
  pointer-events: none;
  opacity: 0;
  transition: opacity .22s ease;
  background: linear-gradient(
    to top,
    color-mix(in srgb, var(--composer-glow) 62%, transparent) 0%,
    color-mix(in srgb, var(--composer-glow) 26%, transparent) 46%,
    transparent 100%
  );
}
.mjs-chat .composer:has(.draft-ta:focus)::before { opacity: 1; }
.mjs-chat.mode-sidebar .composer { padding: 8px; }
.mjs-chat .composer-inner {
  max-width: 900px;
  margin: 0 auto;
  display: flex;
  flex-direction: column;
  gap: 8px;
}
.mjs-chat .composer-presets {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 6px;
}
.mjs-chat .composer-preset {
  display: inline-flex;
  align-items: center;
  border: 1px solid var(--mjs-line);
  border-radius: 999px;
  background: var(--mjs-panel-2);
  padding: 0 0 0 2px;
}
.mjs-chat .composer-preset-text {
  appearance: none;
  border: 0;
  background: transparent;
  cursor: pointer;
  display: block;
  max-width: 75px;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
  padding: 4px 10px 4px 4px;
  font: inherit;
  font-size: 12px;
  line-height: 18px;
  color: var(--mjs-ink);
  transition: max-width .18s ease;
}
.mjs-chat .composer-preset:hover .composer-preset-text,
.mjs-chat .composer-preset:focus-within .composer-preset-text {
  max-width: 200px;
}
.mjs-chat .composer-preset-text:hover { color: var(--mjs-accent); }
.mjs-chat .composer-preset-x {
  appearance: none;
  border: 0;
  background: transparent;
  cursor: pointer;
  width: 0;
  height: 18px;
  padding: 0;
  border-radius: 999px;
  display: inline-flex;
  align-items: center;
  justify-content: center;
  color: var(--gray-dim, var(--mjs-dim, #8b9bb4));
  font-size: 11px;
  overflow: hidden;
  visibility: hidden;
  transition: width .18s ease, color .18s ease, background-color .18s ease;
}
.mjs-chat .composer-preset:hover .composer-preset-x,
.mjs-chat .composer-preset:focus-within .composer-preset-x {
  width: 18px;
  visibility: visible;
}
.mjs-chat .composer-preset-x:hover { background: color-mix(in srgb, var(--danger, #d9534f) 16%, transparent); color: var(--danger, #d9534f); }
.mjs-chat.mode-sidebar .composer-inner { max-width: none; }
.mjs-chat .draft-ta {
  width: 100%;
  min-height: 72px;
  max-height: 200px;
  resize: vertical;
  border-radius: 12px;
  border: 1px solid var(--mjs-line);
  background: var(--mjs-bg);
  color: var(--mjs-ink);
  padding: 12px 14px;
  font: 14px/1.4 var(--mjs-sans);
  outline: none;
}
.mjs-chat.mode-sidebar .draft-ta { min-height: 56px; font-size: 13px; padding: 8px 10px; border-radius: 8px; }
.mjs-chat .draft-ta:focus { border-color: var(--mjs-accent); }
.mjs-chat .composer-row {
  display: flex;
  justify-content: flex-start;
  gap: 8px;
  align-items: center;
  flex-wrap: wrap;
}
.mjs-chat .btn-primary,
.mjs-chat .btn-stop {
  appearance: none;
  border-radius: 10px;
  padding: 8px 16px;
  font-size: 13px;
  font-weight: 600;
  cursor: pointer;
  display: inline-flex;
  align-items: center;
  gap: 6px;
}
.mjs-chat .btn-primary { background: var(--mjs-accent); color: #fff; border: 0; margin-left: auto; }
.mjs-chat .btn-primary:disabled { opacity: 0.5; cursor: not-allowed; }
.mjs-chat .btn-stop { background: #7f1d1d; color: #fecaca; border: 1px solid #991b1b; }
.mjs-chat .composer-attach {
  appearance: none; border: 0; background: transparent; cursor: pointer;
  width: 28px; height: 28px; border-radius: 8px; padding: 0;
  display: inline-flex; align-items: center; justify-content: center;
  color: var(--mjs-dim, var(--muted));
}
.mjs-chat .composer-attach:hover { background: var(--panel-2); color: var(--text); }
.mjs-chat .composer-attach-chip {
  display: flex; align-items: center; gap: 8px; padding: 6px 8px;
  margin-bottom: 6px; width: fit-content;
  border: 1px solid var(--line); border-radius: 10px; background: var(--panel-2);
}
.mjs-chat .composer-attach-chip img {
  width: 56px; height: 56px; object-fit: cover;
  border-radius: 8px; display: block; cursor: zoom-in;
}
.mjs-chat .composer-attach-chip button {
  appearance: none; border: 0; background: transparent; cursor: pointer;
  color: var(--mjs-dim, var(--muted)); width: 22px; height: 22px;
  border-radius: 6px; display: inline-flex; align-items: center;
  justify-content: center;
}
.mjs-chat .composer-attach-chip button:hover { background: var(--panel); color: var(--text); }
.mjs-chat.mode-sidebar .btn-primary,
.mjs-chat.mode-sidebar .btn-stop {
  height: 30px;
  padding: 0 12px;
  border-radius: 7px;
  font-size: 12px;
  background: var(--mjs-panel-2);
}
.mjs-chat.mode-sidebar .btn-primary { border: 1px solid var(--mjs-accent); color: var(--mjs-accent-2); }
.mjs-chat.mode-sidebar .btn-stop { border: 1px solid var(--mjs-err); color: var(--mjs-err); }

.composer-demo { width: min(560px, 100%); }
.composer-demo .mjs-chat,
.composer-demo .mjs-chat.mode-sidebar {
  background: transparent;
  border-left: 0;
}

.mjs-chat .composer.composer-flat,
.mjs-chat.mode-sidebar .composer.composer-flat {
  background: transparent;
  border-top: 0;
  padding: 0;
}

.mjs-chat .composer-box {
  background: var(--mjs-panel-2);
  border: 1px solid var(--mjs-line);
  border-radius: 14px;
  padding: 2px 6px 6px;
  display: flex;
  flex-direction: column;
  gap: 2px;
}

.mjs-chat .composer-box.reply-attached {
  border-top-left-radius: 0;
  border-top-right-radius: 0;
}

.mjs-chat .composer-reply {
  display: flex;
  align-items: center;
  gap: 6px;
  margin-bottom: -8px;
  padding: 6px 10px;
  background: color-mix(in srgb, var(--agent-accent, var(--mjs-accent)) 14%, var(--mjs-panel-2));
  border: 1px solid var(--mjs-line);
  border-bottom: 0;
  border-radius: 14px 14px 0 0;
  font-size: 12px;
  line-height: 18px;
  color: var(--mjs-dim, var(--muted));
  position: relative;
  z-index: 1;
}
.mjs-chat .composer-reply .name-tag {
  min-width: 0;
  overflow: hidden;
}
.mjs-chat .composer-reply .name-tag-who span { overflow: hidden; text-overflow: ellipsis; }
.mjs-chat .composer-reply-x {
  appearance: none;
  border: 0;
  background: transparent;
  cursor: pointer;
  width: 22px;
  height: 22px;
  border-radius: 6px;
  display: inline-flex;
  align-items: center;
  justify-content: center;
  color: var(--mjs-dim, var(--muted));
  padding: 0;
}
.mjs-chat .composer-reply-x:hover { background: var(--panel-2); color: var(--text); }
.mjs-chat .composer-reply-x:focus-visible { outline: 2px solid var(--accent); outline-offset: 1px; }

.mjs-chat .composer-box .draft-ta,
.mjs-chat.mode-sidebar .composer-box .draft-ta {
  background: transparent;
  border: 0;
  border-radius: 0;
  padding: 8px 6px 2px;
  min-height: 46px;
  resize: none;
}
.mjs-chat .composer-box .draft-ta:focus { border: 0; outline: none; box-shadow: none; }
:is(#sb, #home) .composer-box .draft-ta:focus {
  border: 0;
  outline: none;
  box-shadow: none;
}

.mjs-chat .composer-box .composer-row {
  gap: 4px;
  flex-wrap: nowrap;
  padding: 0 2px;
}


    .mjs-chat .composer-box .composer-attach { margin-right: auto; }

.mjs-chat .composer-metrics {
  display: flex;
  justify-content: flex-start;
  align-items: center;
  flex-wrap: wrap;
  gap: 0;
  padding: 2px 14px 4px 12px;
  font-size: 11px;
  color: var(--mjs-dim);
  user-select: none;
}
.mjs-chat .composer-metrics .metric-chip:last-child { margin-right: 0; }


.mjs-chat .composer-box .btn-primary,
.mjs-chat .composer-box .btn-stop,
.mjs-chat.mode-sidebar .composer-box .btn-primary,
.mjs-chat.mode-sidebar .composer-box .btn-stop {
  margin-left: 0;
  flex: 0 0 auto;
  width: 30px;
  height: 30px;
  padding: 0;
  border-radius: 999px;
  font-size: 15px;
  display: inline-flex;
  align-items: center;
  justify-content: center;
  gap: 0;
}
.mjs-chat .composer-box .btn-primary,
.mjs-chat.mode-sidebar .composer-box .btn-primary {
  background: var(--mjs-accent);
  border: 0;
  color: #fff;
}
.mjs-chat .composer-box .btn-primary:disabled { opacity: 0.4; }
.mjs-chat .composer-box .btn-stop,
.mjs-chat.mode-sidebar .composer-box .btn-stop {
  background: color-mix(in srgb, var(--mjs-err) 18%, transparent);
  border: 1px solid var(--mjs-err);
  color: var(--mjs-err);
  cursor: pointer;
}
.mjs-chat .composer-box .btn-stop:hover {
  background: color-mix(in srgb, var(--mjs-err) 30%, transparent);
}
.mjs-chat .composer-box .btn-stop:disabled {
  opacity: 0.5;
  cursor: default;
}
"#;

pub fn composer(st: &str) -> Node {
    m("div").class("mjs-chat mode-sidebar").child(panel(st))
}

pub fn demo() -> Node {
    m("div").class("composer-demo").child(composer(samples::EXPR))
}

pub fn register() {
    css::inject("composer", CSS);
}

pub fn reset_history(st: &JsValue) {
    js::set_num(st, "historyPosition", -1.0);
    js::set_str(st, "historyDraft", "");
}

fn textarea() -> Option<JsValue> {
    let nodes = js::query_all(".composer .draft-ta")?;
    let count = js::get_num(&nodes, "length") as u32;
    for i in 0..count {
        let node = js_sys::Reflect::get(&nodes, &JsValue::from(i)).unwrap_or(JsValue::UNDEFINED);
        if !js::is_missing(&node) && !js::is_missing(&js::get(&node, "offsetParent")) {
            return Some(node);
        }
    }
    None
}

pub fn draft_text(st: &JsValue) -> String {
    match textarea() {
        Some(el) => js::get_str(&el, "value"),
        None => js::get_str(st, "draft"),
    }
}

pub fn set_draft(st: &JsValue, text: &str) {
    js::set_str(st, "draft", text);
    if let Some(el) = textarea() {
        if js::get_str(&el, "value") != text {
            js::set_str(&el, "value", text);
        }
    }
}

pub fn draft_input(st: &JsValue, args: js_sys::Array) -> JsValue {
    let event = js::arg(&args, 0);
    let value = js::get_str(&js::get(&event, "target"), "value");
    js::set_str(st, "draft", &value);
    JsValue::UNDEFINED
}

pub fn history_move(st: &JsValue, args: js_sys::Array) -> JsValue {
    if js::get_str(st, "activeId").is_empty() { return JsValue::UNDEFINED; }
    let items: Vec<String> = js_sys::Array::from(&js::get(st, "messages"))
        .iter()
        .filter(|row| js::get_str(row, "kind") == "user")
        .map(|row| js::get_str(&row, "text"))
        .filter(|text| !text.trim().is_empty())
        .collect();
    let count = items.len() as i64;
    if count == 0 { return JsValue::UNDEFINED; }
    let stored = js::get(st, "historyPosition").as_f64().unwrap_or(-1.0) as i64;
    let position = if stored < 0 { count } else { stored.min(count) };
    let direction = js::arg(&args, 0).as_f64().unwrap_or(0.0) as i64;
    if stored < 0 && direction > 0 { return JsValue::UNDEFINED; }
    let next = (position + direction).clamp(0, count);
    if position == count && next < count {
        js::set_str(st, "historyDraft", &draft_text(st));
    }
    let text = if next == count { js::get_str(st, "historyDraft") }
        else { items[next as usize].clone() };
    js::set_num(st, "historyPosition", if next == count { -1.0 } else { next as f64 });
    set_draft(st, &text);
    let event = js::arg(&args, 1);
    js::call(&event, "preventDefault", &[]);
    mjs::redraw();
    let target = js::get(&event, "target");
    let end = js_sys::JsString::from(text).length() as f64;
    js::call(&target, "setSelectionRange", &[JsValue::from_f64(end), JsValue::from_f64(end)]);
    JsValue::UNDEFINED
}

pub fn metrics(st: &str) -> Node {
    m("div").class("composer-metrics")
        .show(&format!("$store.mode.advanced && {st}.lastMetrics"))
        .inner_html(&format!("{st}.lastMetrics"))
}

pub fn panel(st: &str) -> Node {
    panel_with_extra(st, Vec::new(), "Message… (Enter send, Shift+Enter newline)", false)
}

pub fn panel_with_extra(st: &str, extra: Vec<Node>, placeholder: &str, new_chat: bool) -> Node {
    let box_class = if new_chat {
        "''".to_string()
    } else {
        format!("({st}.replyTo ? 'reply-attached' : '')")
    };
    let send_show = if new_chat {
        "true".to_string()
    } else {
        format!("!{st}.waiting")
    };
    let send_disabled = if new_chat {
        format!("!{st}.draft.trim()")
    } else {
        format!("{st}.treeOpen || !{st}.draft.trim()")
    };
    let enter = if new_chat {
        format!("($event.shiftKey || ($event.preventDefault(), {st}.send()))")
    } else {
        format!("{st}.treeOpen ? ($event.preventDefault(), {st}.treeChooseSelected()) : ($event.shiftKey || ($event.preventDefault(), {st}.send()))")
    };
    let mut textarea = m("textarea")
        .class("draft-ta")
        .model(&format!("{st}.draft"))
        .on("input", &format!("{st}.draftInput($event)"))
        .attr("placeholder", placeholder)
        .on("keydown.enter", &enter);
    if !new_chat {
        textarea = textarea
            .on("click", &format!("{st}.markSessionRead({st}.activeId)"))
            .on("keydown", &format!("$event.key !== 'Escape' && {st}.treeResetEscape()"))
            .on("keydown.escape", &format!("({st}.waiting ? {st}.stop() : {st}.treeEscape($event))"))
            .on("keydown.up", &format!("{st}.treeOpen ? ($event.preventDefault(), {st}.treeMove(-1)) : (!$event.shiftKey && !$event.ctrlKey && !$event.altKey && !$event.metaKey && $el.selectionStart === $el.selectionEnd && !$el.value.slice(0, $el.selectionStart).includes('\\n') && {st}.historyMove(-1, $event))"))
            .on("keydown.down", &format!("{st}.treeOpen ? ($event.preventDefault(), {st}.treeMove(1)) : (!$event.shiftKey && !$event.ctrlKey && !$event.altKey && !$event.metaKey && $el.selectionStart === $el.selectionEnd && !$el.value.slice($el.selectionEnd).includes('\\n') && {st}.historyMove(1, $event))"));
    }
    m("footer").class("composer composer-flat").child(
        m("div").class("composer-inner").kids(vec![
            m("div")
                .class("composer-presets")
                .show(&format!("{st}.phrases.length > 0"))
                .kids(vec![m("div")
                    .class("composer-preset")
                    .for_each(&format!("(p, i) in {st}.phrases"))
                    .key("p")
                    .kids(vec![
                        m("button")
                            .class("composer-preset-x")
                            .attr("type", "button")
                            .attr("title", "Remove phrase")
                            .attr("aria-label", "Remove phrase")
                            .on("click", &format!("{st}.removePhrase(i)"))
                            .child(Node::icon("x")),
                        m("button")
                            .class("composer-preset-text")
                            .attr("type", "button")
                            .bind("title", "p")
                            .on("click", &format!("{st}.usePhrase(i)"))
                            .text("p"),
                    ]),
                ]),
            m("div")
                .class("composer-reply")
                .show(&format!("{st}.replyToEvent"))
                .bind(
                    "style",
                    &format!("('--agent-accent: ' + {st}.accentOf({st}.replyTo))"),
                )
                .kids(vec![
                    m("span").child(lit("Replying to ")),
                    name_tag::inline(st, &format!("{st}.replyTo")),
                    m("button")
                        .class("composer-reply-x")
                        .attr("type", "button")
                        .attr("title", "Cancel direct reply")
                        .attr("aria-label", "Cancel direct reply")
                        .on("click", &format!("{st}.cancelReply()"))
                        .child(Node::icon("x")),
                ]),
            m("div")
                .class("composer-box")
                .bind("class", &box_class)
                .kids(vec![
                textarea,
                m("div").class("composer-attach-chip").show(&format!("{st}.image")).kids(vec![
                    m("img")
                        .bind("src", &format!("{st}.image"))
                        .attr("alt", "attached")
                        .on("click", &format!("$store.lightbox.open({st}.image)")),
                    m("button")
                        .attr("type", "button")
                        .attr("title", "Remove image")
                        .on("click", &format!("{st}.dropImage()"))
                        .child(Node::icon("x")),
                ]),
                m("div").class("composer-row").kids(extra).kids({
                    let mut row: Vec<Node> = vec![
                        m("button")
                            .class("composer-attach")
                            .attr("type", "button")
                            .attr("title", "Attach an image")
                            .attr("aria-label", "Attach an image")
                            .on("click", &format!("{st}.pickImage()"))
                            .child(Node::icon("image-square")),
                        m("input")
                            .class("composer-image-input")
                            .attr("type", "file")
                            .attr("accept", "image/png,image/jpeg,image/gif,image/webp")
                            .attr("style", "display:none")
                            .on("change", &format!("{st}.imageChosen($event)")),
                    ];
                    if !new_chat {
                        row.push(
                            m("button")
                                .class("btn-stop")
                                .attr("type", "button")
                                .show(&format!("{st}.waiting"))
                                .on("click", &format!("{st}.stop()"))
                                .bind("disabled", &format!("{st}.stopping"))
                                .bind(
                                    "title",
                                    &format!("({st}.stopping ? 'Stopping…' : 'Stop')"),
                                )
                                .child(Node::icon("stop")),
                        );
                    }
                    row.push(
                        m("button")
                            .class("btn-primary")
                            .attr("type", "button")
                            .show(&send_show)
                            .bind("disabled", &send_disabled)
                            .on("click", &format!("{st}.send()"))
                            .attr("title", "Send")
                            .child(Node::icon("arrow-up")),
                    );
                    row
                }),
            ]),
        ]),
    )
}

