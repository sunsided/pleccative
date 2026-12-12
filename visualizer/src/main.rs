//! Draws pleccative numbers, on the desktop and in the browser.
//!
//! The first page adds whole numbers and shows the sum in every model. The
//! second page adds two complex numbers and shows where the loss comes from.
#![forbid(unsafe_code)]

mod app;
mod brackets;
mod legend;
mod numbers;
mod pairs;
mod palette;
mod plane;
mod plot;
mod staircase;

/// Opens the visualizer in a desktop window.
///
/// # Errors
///
/// If the window or its graphics context cannot open, returns the
/// [`eframe::Error`].
#[cfg(not(target_arch = "wasm32"))]
fn main() -> eframe::Result {
    let viewport = eframe::egui::ViewportBuilder::default().with_inner_size([1100.0, 860.0]);
    let options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };

    eframe::run_native(
        "Pleccatives",
        options,
        Box::new(|context| Ok(Box::new(app::Visualizer::new(context)))),
    )
}

/// Starts the visualizer on the canvas of the web page.
#[cfg(target_arch = "wasm32")]
fn main() {
    wasm_bindgen_futures::spawn_local(web::start());
}

/// The browser entry point.
#[cfg(target_arch = "wasm32")]
mod web {
    use eframe::wasm_bindgen::JsCast as _;
    use eframe::web_sys::{self, HtmlCanvasElement};

    use crate::app::Visualizer;

    /// Runs the app on the `visualizer` canvas. Then removes the status line,
    /// or writes the start error into it.
    pub async fn start() {
        let document = web_sys::window()
            .and_then(|window| window.document())
            .expect("the program runs in a browser page");
        let canvas = document
            .get_element_by_id("visualizer")
            .and_then(|element| element.dyn_into::<HtmlCanvasElement>().ok())
            .expect("index.html contains the visualizer canvas");

        let started = eframe::WebRunner::new()
            .start(
                canvas,
                eframe::WebOptions::default(),
                Box::new(|context| Ok(Box::new(Visualizer::new(context)))),
            )
            .await;

        let Some(status) = document.get_element_by_id("status") else {
            return;
        };

        match started {
            Ok(()) => status.remove(),
            Err(error) => {
                let message = format!("The visualizer did not start. It needs WebGL. {error:?}");
                status.set_text_content(Some(&message));
            }
        }
    }
}
