use rustex1_kit::h::{lit, m, Node};

use crate::css;

pub const CSS: &str = r#"
.am { position: relative; display: inline-flex; }
.am-menu {
  position: absolute; top: calc(100% + 4px); right: 0; z-index: 40; min-width: 210px; max-width: 320px; padding: 4px;
  display: flex; flex-direction: column; border: 1px solid var(--border); border-radius: 10px;
  background: var(--panel-2); box-shadow: 0 10px 28px rgba(0, 0, 0, .55);
}
.am.left .am-menu { right: auto; left: 0; }
.am-item {
  display: flex; flex-direction: column; gap: 1px; padding: 6px 9px; border: 0; border-radius: 7px;
  background: transparent; color: var(--text); font: 400 12px/1.4 var(--sans); text-align: left; cursor: pointer;
}
.am-item:hover { background: color-mix(in srgb, var(--accent) 16%, transparent); }
.am-item small { color: var(--gray-dim); font-size: 11px; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; max-width: 100%; }
.am-note { padding: 6px 9px; color: var(--gray-dim); font: 400 12px/1.4 var(--sans); }
.am-demo { display: flex; justify-content: flex-end; min-height: 150px; }
"#;

pub fn menu(key: &str, align: &str, trigger: Node, items: Vec<Node>) -> Node {
    let open = format!("$store.dropdown.open === {key}");
    m("div")
        .bind("class", &format!("('am {align}' + ({open} ? ' open' : ''))"))
        .on("click.outside", &format!("$store.dropdown.closeIf({key})"))
        .kids(vec![
            trigger.on("click", &format!("$store.dropdown.toggle({key})")),
            m("div").class("am-menu").show(&open).kids(items),
        ])
}

pub fn item(key: &str, label: &str, hint: &str, click: &str) -> Node {
    let mut kids = vec![m("span").child(lit(label))];
    if !hint.is_empty() {
        kids.push(m("small").child(lit(hint)));
    }
    m("button")
        .class("am-item")
        .attr("type", "button")
        .on("click", &format!("$store.dropdown.closeIf({key}); {click}"))
        .kids(kids)
}

pub fn note(text: &str) -> Node {
    m("div").class("am-note").child(lit(text))
}

pub fn demo() -> Node {
    let key = "'action-menu-demo'";
    m("div").class("am-demo").child(menu(
        key,
        "right",
        m("button")
            .class("roster-btn")
            .attr("type", "button")
            .attr("aria-label", "Actions")
            .child(Node::icon("dots-three-vertical")),
        vec![
            item(key, "Edit Session", "", "0"),
            item(key, "Judge Session", "run the judges that apply to this session", "0"),
        ],
    ))
}

pub fn register() {
    css::inject("action-menu", CSS);
}
