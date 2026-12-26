use rustex1_kit::{self as kit, js, App, Runtime};
use wasm_bindgen::closure::Closure;
use wasm_bindgen::prelude::*;

mod api;
mod cron;
mod events;
mod helpers;
mod pages;
mod permalink;
mod shortcuts;
mod components;
mod css;

struct Chat;

impl App for Chat {
    fn register_components(&self, _rt: &mut Runtime) {
        let short = Closure::wrap(Box::new(|id: JsValue| -> JsValue {
            let raw = id.as_string().unwrap_or_default();
            if raw.len() == 32 && raw.chars().all(|c| c.is_ascii_hexdigit()) {
                JsValue::from_str(&raw[..6])
            } else {
                JsValue::from_str(&raw)
            }
        }) as Box<dyn FnMut(JsValue) -> JsValue>);
        js::set(&js::global(), "chatShortSession", &short.into_js_value());
        components::register();
    }

    fn register_routes(&self, rt: &mut Runtime) {
        pages::register(rt);
    }

    fn boot_toast(&self) -> Option<(String, String)> {
        None
    }

    fn kit_dev_telemetry(&self) -> bool { false }

    fn started(&self, _rt: &mut Runtime) {
        permalink::start();
        components::scope::follow_history();
        components::highlight::start();
        shortcuts::start();
        components::live::start_scroll_watch();
        components::notification_toggle::start();
        components::live::load_models();
        events::start();
    }
}

#[wasm_bindgen]
pub fn boot(m: JsValue, router: JsValue, hooks: JsValue, opts: JsValue) -> Result<(), JsValue> {
    kit::boot(m, router, hooks, opts, &Chat)
}


#[wasm_bindgen(js_name = buildInfo)]
pub fn build_info() -> String {
    kit::build_info()
}

#[wasm_bindgen(js_name = debugState)]
pub fn debug_state() -> String {
    kit::debug_state()
}

#[wasm_bindgen(js_name = dumpTemplate)]
pub fn dump_template(name: &str) -> String {
    kit::template_of(name)
}

#[wasm_bindgen(js_name = lintReport)]
pub fn lint_report() -> String {
    kit::lint_report()
}
