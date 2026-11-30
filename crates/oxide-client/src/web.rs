//! The browser build's entry (DocOps docs/WEB.md). The page asks the player for their own Beta 1.7.3
//! jar and a name, then calls `start`, which runs `main` with them in place of the command
//! line. Nothing of the game is bundled with the page.

use std::cell::RefCell;

use wasm_bindgen::prelude::*;

pub struct Launch {
    pub jar: Vec<u8>,
    pub username: String,
    /// A server (its WebSocket bridge) to offer in Direct Connect; may be empty.
    pub server: String,
}

thread_local! {
    static LAUNCH: RefCell<Option<Launch>> = const { RefCell::new(None) };
}

/// Starts the game with the player's jar. Errors before the event loop starts are returned to
/// the page; later ones are reported through `report_error`.
#[wasm_bindgen]
pub fn start(jar: Vec<u8>, username: String, server: String) -> Result<(), JsValue> {
    std::panic::set_hook(Box::new(|info| {
        web_sys::console::error_1(&info.to_string().into());
        report_error(&format!("The game stopped: {info}"));
    }));
    LAUNCH.with(|launch| {
        *launch.borrow_mut() = Some(Launch {
            jar,
            username,
            server: server.trim().to_owned(),
        })
    });
    crate::main().map_err(|error| JsValue::from_str(&format!("{error:#}")))
}

/// What the page handed to `start`; `None` while wasm-bindgen runs `main` as the module loads.
pub fn launch() -> Option<Launch> {
    LAUNCH.with(|launch| launch.borrow_mut().take())
}

#[wasm_bindgen(inline_js = "export function oxide_report_error(message) { \
    if (globalThis.oxideError) { globalThis.oxideError(message); } else { console.error(message); } }")]
extern "C" {
    fn oxide_report_error(message: &str);
}

/// Shows an error that ends the game on the page, which has no terminal.
pub fn report_error(message: &str) {
    web_sys::console::error_1(&message.into());
    oxide_report_error(message);
}

/// Runs `job` on the game thread after the browser has had time to draw a frame, which shows
/// a screen such as "Loading world" before a long job holds the thread.
pub fn defer(job: impl FnOnce() + 'static) {
    let run = Closure::once_into_js(job);
    let scheduled = web_sys::window().map(|window| {
        window.set_timeout_with_callback_and_timeout_and_arguments_0(run.unchecked_ref(), 50)
    });
    if !matches!(scheduled, Some(Ok(_))) {
        report_error("Could not schedule work on the page");
    }
}

/// The canvas's drawing pixels per CSS pixel. It isn't always the device pixel ratio winit
/// scales touches by (some browsers size the canvas without it), so touches use this.
pub fn canvas_pixels_per_css() -> f32 {
    canvas()
        .filter(|canvas| canvas.client_width() > 0)
        .map_or(1., |canvas| {
            canvas.width() as f32 / canvas.client_width() as f32
        })
}

/// The page's canvas for the game, `<canvas id="oxide">`.
pub fn canvas() -> Option<web_sys::HtmlCanvasElement> {
    web_sys::window()?
        .document()?
        .get_element_by_id("oxide")?
        .dyn_into()
        .ok()
}
