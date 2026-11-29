#![forbid(unsafe_code)]

mod app;
mod db;
mod theme;

fn main() -> eframe::Result {
    let database = db::Database::open_default()
        .map_err(|error| eframe::Error::AppCreation(Box::new(error)))?;

    let native_options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_title("SAKUTEI — 作庭")
            .with_inner_size([1280.0, 820.0])
            .with_min_inner_size([1040.0, 680.0]),
        renderer: eframe::Renderer::Glow,
        centered: true,
        ..Default::default()
    };

    eframe::run_native(
        "SAKUTEI — 作庭",
        native_options,
        Box::new(move |creation_context| {
            Ok(Box::new(app::SakuteiApp::new(
                creation_context,
                database,
            )))
        }),
    )
}
