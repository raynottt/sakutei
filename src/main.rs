#![forbid(unsafe_code)]

mod app;
mod catalog;
mod db;
mod integrations;
mod operations;
mod library;
mod theme;
mod ui;

fn main() -> eframe::Result {
    let design_preview = std::env::args().any(|argument| argument == "--design-preview");

    let database = db::Database::open_default()
        .map_err(|error| eframe::Error::AppCreation(Box::new(error)))?;

    let stored_theme = database
        .get_preference::<String>("theme")
        .map_err(|error| eframe::Error::AppCreation(Box::new(error)))?;

    let active_theme = theme::resolve_theme_preference(stored_theme.as_deref());
    let canonical_theme_key = active_theme.id.storage_key();

    // Migrate the original display-name preference to the stable theme key.
    // Missing or invalid values resolve to SORA before being persisted.
    if stored_theme.as_deref() != Some(canonical_theme_key) {
        database
            .set_preference("theme", &canonical_theme_key)
            .map_err(|error| eframe::Error::AppCreation(Box::new(error)))?;
    }

    let native_options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_title("SAKUTEI — 作庭")
            .with_inner_size([1440.0, 900.0])
            .with_min_inner_size([860.0, 600.0])
            .with_decorations(false)
            .with_resizable(true),
        renderer: eframe::Renderer::Wgpu,
        centered: true,
        ..Default::default()
    };

    eframe::run_native(
        "SAKUTEI — 作庭",
        native_options,
        Box::new(move |creation_context| {
            let app =
                app::SakuteiApp::new(creation_context, database, active_theme, design_preview)
                    .map_err(std::io::Error::other)?;
            Ok(Box::new(app))
        }),
    )
}
