//! ASCII Circuit – draw electronic circuits with ASCII characters.
//! One code base for macOS, Linux, Windows (native window) and the browser (WebAssembly).

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod draw;
mod export;
mod grid;
mod i18n;
mod io;
mod symbols;
mod theme;
mod view;
mod widgets;
#[cfg(all(test, not(target_arch = "wasm32")))]
mod preview;

#[cfg(not(target_arch = "wasm32"))]
fn main() -> eframe::Result {
    env_logger::init();
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("ASCII Circuit")
            .with_inner_size([1360.0, 860.0])
            .with_min_inner_size([720.0, 480.0])
            .with_app_id("ascii-circuit")
            .with_icon(std::sync::Arc::new(eframe::icon_data::from_png_bytes(include_bytes!("../../../assets/icon/icon-256.png")).unwrap_or_default())),
        ..Default::default()
    };
    eframe::run_native("ASCII Circuit", options, Box::new(|cc| Ok(Box::new(app::AsciiCircuitApp::new(cc)))))
}

#[cfg(target_arch = "wasm32")]
fn main() {
    use wasm_bindgen::JsCast;
    eframe::WebLogger::init(log::LevelFilter::Warn).ok();
    wasm_bindgen_futures::spawn_local(async {
        let document = web_sys::window().expect("no window").document().expect("no document");
        let canvas = document
            .get_element_by_id("app_canvas")
            .expect("canvas #app_canvas missing")
            .dyn_into::<web_sys::HtmlCanvasElement>()
            .expect("#app_canvas is not a canvas");
        let result = eframe::WebRunner::new()
            .start(canvas, eframe::WebOptions::default(), Box::new(|cc| Ok(Box::new(app::AsciiCircuitApp::new(cc)))))
            .await;
        if let Some(loading) = document.get_element_by_id("loading") {
            loading.remove();
        }
        if let Err(e) = result {
            // No WebGL (or another start problem): show the still preview instead.
            log::warn!("could not start: {e:?}");
            if let Some(fallback) = document.get_element_by_id("fallback") {
                let _ = fallback.set_attribute("class", "show");
            }
            if let Some(canvas) = document.get_element_by_id("app_canvas") {
                canvas.remove();
            }
        }
    });
}
