use rustex1_kit::h::{m, Node};

use crate::components::samples;
use crate::css;

pub const CSS: &str = r#"
:is(#sb, #home, #runtime) .sparkline {
  display: block; width: 100%; height: 30px;
  overflow: visible; color: var(--accent);
}
:is(#sb, #home, #runtime) .sparkline polyline { fill: none; }
:is(#sb, #home, #runtime) .sparkline .spark-baseline { stroke: currentColor; stroke-opacity: .16; }
.spark-demo { display: flex; flex-direction: column; gap: 12px; width: min(420px, 100%); }
.spark-demo .spark-row { display: flex; align-items: center; gap: 10px; }
.spark-demo .spark-row .sparkline { flex: 1 1 auto; }
.spark-demo .spark-cap { width: 54px; font: 400 11px/1.6 var(--mono); color: var(--gray-dim); }
"#;

pub fn view(points: &str) -> Node {
    m("svg")
        .at(&[
            ("class", "sparkline"),
            ("viewBox", "0 0 100 100"),
            ("preserveAspectRatio", "none"),
            ("aria-hidden", "true"),
        ])
        .kids(vec![
            m("polyline").at(&[
                ("class", "spark-baseline"),
                ("points", "0,100 100,100"),
                ("stroke", "currentColor"),
                ("stroke-width", "1"),
                ("vector-effect", "non-scaling-stroke"),
            ]),
            m("polyline")
                .at(&[
                    ("stroke", "currentColor"),
                    ("stroke-width", "1.6"),
                    ("stroke-linejoin", "round"),
                    ("stroke-linecap", "round"),
                    ("vector-effect", "non-scaling-stroke"),
                ])
                .bind("points", points),
        ])
}

pub fn demo() -> Node {
    m("div").class("spark-demo").kids(vec![
        m("div").class("spark-row").kids(vec![
            m("span").class("spark-cap").child(rustex1_kit::h::lit("cpu")),
            view(&format!(
                "{}.spark([3,7,4,9,12,8,15,11,18,14,21,17,24,20,27], 0)",
                samples::EXPR
            )),
        ]),
        m("div").class("spark-row").kids(vec![
            m("span").class("spark-cap").child(rustex1_kit::h::lit("util")),
            view(&format!(
                "{}.spark([0.31,0.44,0.52,0.48,0.61,0.72,0.66,0.8,0.74,0.9,0.83,0.87], 1)",
                samples::EXPR
            )),
        ]),
    ])
}

pub fn register() {
    css::inject("sparkline", CSS);
}