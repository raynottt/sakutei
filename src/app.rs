use std::sync::Arc;

use eframe::egui::{self, Align, Layout, RichText, Stroke};

use crate::{db::Database, theme::ThemeDefinition};

const NAVIGATION_ITEMS: [(&str, &str); 5] = [
    ("Desktop environments", "Desktop shells and workspaces"),
    ("Taskbar", "Taskbar and system UI"),
    ("Widgets", "Desktop widgets and panels"),
    ("Shell extensions", "Explorer and context menus"),
    ("Visual resources", "Wallpapers, cursors and themes"),
];

type CachedText = Arc<RichText>;

fn cached_text(
    text: impl Into<String>,
    size: Option<f32>,
    color: Option<egui::Color32>,
    strong: bool,
    heading: bool,
) -> CachedText {
    let mut text = RichText::new(text);

    if let Some(size) = size {
        text = text.size(size);
    }
    if let Some(color) = color {
        text = text.color(color);
    }
    if strong {
        text = text.strong();
    }
    if heading {
        text = text.heading();
    }

    Arc::new(text)
}

fn show_label(ui: &mut egui::Ui, text: &CachedText) {
    // WidgetText accepts Arc<RichText>; cloning this value only increments
    // the reference count and does not clone or allocate the underlying String.
    ui.label(Arc::clone(text));
}

struct AppTexts {
    brand_mark: CachedText,
    brand_name: CachedText,
    tagline: CachedText,
    studio_label: CachedText,

    workspace_heading: CachedText,
    unified_catalog: CachedText,
    workspace_description: CachedText,
    categories_heading: CachedText,
    navigation_marker: CachedText,
    categories: [(CachedText, CachedText); 5],
    navigation_preview: CachedText,
    navigation_placeholder: CachedText,

    inspector_heading: CachedText,
    nothing_selected: CachedText,
    component_information: CachedText,
    selection_heading: CachedText,
    no_components: CachedText,

    stage: CachedText,
    active_theme: CachedText,
    intro_heading: CachedText,
    intro_description: CachedText,
    catalog_label: CachedText,
    catalog_heading: CachedText,
    catalog_description: CachedText,
    unavailable: CachedText,

    status_dot: CachedText,
    status_text: CachedText,
    schema_version: CachedText,
    renderer: CachedText,
}

impl AppTexts {
    fn new(theme: &ThemeDefinition, schema_version: i64) -> Self {
        let colors = theme.colors;

        let categories = std::array::from_fn(|index| {
            let (title, description) = NAVIGATION_ITEMS[index];

            (
                cached_text(
                    title,
                    Some(12.0),
                    Some(colors.text_secondary.to_color32()),
                    false,
                    false,
                ),
                cached_text(
                    description,
                    Some(10.0),
                    Some(colors.text_muted.to_color32()),
                    false,
                    false,
                ),
            )
        });

        Self {
            brand_mark: cached_text(
                "作庭",
                Some(23.0),
                Some(colors.accent_hover.to_color32()),
                true,
                false,
            ),
            brand_name: cached_text("SAKUTEI", Some(16.0), None, true, false),
            tagline: cached_text(
                "Create your own digital landscape.",
                Some(11.0),
                Some(colors.text_muted.to_color32()),
                false,
                false,
            ),
            studio_label: cached_text(
                "NATIVE WINDOWS PERSONALIZATION STUDIO",
                Some(10.0),
                Some(colors.text_secondary.to_color32()),
                true,
                false,
            ),

            workspace_heading: cached_text(
                "WORKSPACE",
                Some(10.0),
                Some(colors.text_muted.to_color32()),
                true,
                false,
            ),
            unified_catalog: cached_text("Unified catalog", None, None, true, false),
            workspace_description: cached_text(
                "The central place for your choices.",
                Some(11.0),
                Some(colors.text_muted.to_color32()),
                false,
                false,
            ),
            categories_heading: cached_text(
                "CATEGORIES",
                Some(10.0),
                Some(colors.text_muted.to_color32()),
                true,
                false,
            ),
            navigation_marker: cached_text(
                "—",
                None,
                Some(colors.accent.to_color32()),
                true,
                false,
            ),
            categories,
            navigation_preview: cached_text(
                "Navigation preview",
                Some(10.0),
                Some(colors.text_muted.to_color32()),
                false,
                false,
            ),
            navigation_placeholder: cached_text(
                "Catalog categories are placeholders in this milestone.",
                Some(10.0),
                Some(colors.text_muted.to_color32()),
                false,
                false,
            ),

            inspector_heading: cached_text(
                "INSPECTOR",
                Some(10.0),
                Some(colors.text_muted.to_color32()),
                true,
                false,
            ),
            nothing_selected: cached_text("Nothing selected", Some(16.0), None, true, false),
            component_information: cached_text(
                "Component information and source details will appear here                          when the catalog is introduced.",
                Some(11.0),
                Some(colors.text_muted.to_color32()),
                false,
                false,
            ),
            selection_heading: cached_text(
                "SELECTION",
                Some(10.0),
                Some(colors.text_muted.to_color32()),
                true,
                false,
            ),
            no_components: cached_text(
                "No components selected",
                Some(11.0),
                Some(colors.text_secondary.to_color32()),
                false,
                false,
            ),

            stage: cached_text(
                "STAGE 01  /  NATIVE FOUNDATION",
                Some(10.0),
                Some(colors.accent_hover.to_color32()),
                true,
                false,
            ),
            active_theme: cached_text(
                format!("{}  ·  {}", theme.name, theme.japanese),
                Some(10.0),
                Some(colors.text_muted.to_color32()),
                false,
                false,
            ),
            intro_heading: cached_text(
                "Your desktop, composed with intention.",
                Some(25.0),
                None,
                true,
                false,
            ),
            intro_description: cached_text(
                "Discover the elements that make a Windows environment your own.",
                Some(13.0),
                Some(colors.text_secondary.to_color32()),
                false,
                false,
            ),
            catalog_label: cached_text(
                "THE CATALOG",
                Some(10.0),
                Some(colors.text_muted.to_color32()),
                true,
                false,
            ),
            catalog_heading: cached_text(
                "A considered space for your choices.",
                None,
                None,
                false,
                true,
            ),
            catalog_description: cached_text(
                "The unified catalog is under development. This foundation                                  milestone establishes the native application, persistent                                  preferences, and visual system.",
                Some(12.0),
                Some(colors.text_secondary.to_color32()),
                false,
                false,
            ),
            unavailable: cached_text(
                "NOT AVAILABLE IN THIS MILESTONE",
                Some(9.0),
                Some(colors.warning.to_color32()),
                true,
                false,
            ),

            status_dot: cached_text(
                "●",
                Some(9.0),
                Some(colors.success.to_color32()),
                false,
                false,
            ),
            status_text: cached_text(
                "LOCAL DATABASE READY",
                Some(9.0),
                Some(colors.text_secondary.to_color32()),
                false,
                false,
            ),
            schema_version: cached_text(
                format!("SCHEMA  {schema_version:02}"),
                Some(9.0),
                Some(colors.text_muted.to_color32()),
                false,
                false,
            ),
            renderer: cached_text(
                "GLOW / OPENGL",
                Some(9.0),
                Some(colors.text_muted.to_color32()),
                false,
                false,
            ),
        }
    }
}

pub struct SakuteiApp {
    // Keep the single SQLite connection alive for the application lifetime.
    // Database access remains outside the per-frame UI path.
    _database: Database,
    theme: &'static ThemeDefinition,
    texts: AppTexts,
}

impl SakuteiApp {
    pub fn new(
        creation_context: &eframe::CreationContext<'_>,
        database: Database,
        active_theme: &'static ThemeDefinition,
    ) -> Self {
        active_theme.apply(&creation_context.egui_ctx);

        let texts = AppTexts::new(active_theme, database.schema_version());

        Self {
            _database: database,
            theme: active_theme,
            texts,
        }
    }

    fn draw_header(&self, ui: &mut egui::Ui) {
        let colors = self.theme.colors;
        let texts = &self.texts;

        egui::Panel::top("sakutei_header")
            .frame(
                egui::Frame::default()
                    .fill(colors.surface.to_color32())
                    .stroke(Stroke::new(1.0, colors.border.to_color32()))
                    .inner_margin(egui::Margin::symmetric(22, 12)),
            )
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    show_label(ui, &texts.brand_mark);

                    ui.separator();

                    ui.vertical(|ui| {
                        show_label(ui, &texts.brand_name);
                        show_label(ui, &texts.tagline);
                    });

                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        show_label(ui, &texts.studio_label);
                    });
                });
            });
    }

    fn draw_navigation(&self, ui: &mut egui::Ui) {
        let colors = self.theme.colors;
        let texts = &self.texts;

        egui::Panel::left("sakutei_navigation")
            .resizable(false)
            .exact_size(226.0)
            .frame(
                egui::Frame::default()
                    .fill(colors.surface.to_color32())
                    .inner_margin(egui::Margin::symmetric(18, 20)),
            )
            .show(ui, |ui| {
                show_label(ui, &texts.workspace_heading);
                ui.add_space(12.0);
                show_label(ui, &texts.unified_catalog);
                show_label(ui, &texts.workspace_description);

                ui.add_space(28.0);
                show_label(ui, &texts.categories_heading);
                ui.add_space(10.0);

                for (title, description) in &texts.categories {
                    ui.horizontal(|ui| {
                        show_label(ui, &texts.navigation_marker);
                        ui.vertical(|ui| {
                            show_label(ui, title);
                            show_label(ui, description);
                        });
                    });
                    ui.add_space(13.0);
                }

                ui.with_layout(Layout::bottom_up(Align::Min), |ui| {
                    ui.separator();
                    show_label(ui, &texts.navigation_preview);
                    show_label(ui, &texts.navigation_placeholder);
                });
            });
    }

    fn draw_inspector(&self, ui: &mut egui::Ui) {
        let colors = self.theme.colors;
        let texts = &self.texts;

        egui::Panel::right("sakutei_inspector")
            .resizable(false)
            .exact_size(258.0)
            .frame(
                egui::Frame::default()
                    .fill(colors.surface.to_color32())
                    .inner_margin(egui::Margin::symmetric(18, 20)),
            )
            .show(ui, |ui| {
                show_label(ui, &texts.inspector_heading);
                ui.add_space(18.0);
                show_label(ui, &texts.nothing_selected);
                ui.add_space(6.0);
                show_label(ui, &texts.component_information);

                ui.add_space(24.0);
                ui.separator();
                ui.add_space(12.0);
                show_label(ui, &texts.selection_heading);
                ui.add_space(6.0);
                show_label(ui, &texts.no_components);
            });
    }

    fn draw_workspace(&self, ui: &mut egui::Ui) {
        let colors = self.theme.colors;
        let texts = &self.texts;

        egui::CentralPanel::default()
            .frame(
                egui::Frame::default()
                    .fill(colors.background.to_color32())
                    .inner_margin(egui::Margin::same(26)),
            )
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    show_label(ui, &texts.stage);
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        show_label(ui, &texts.active_theme);
                    });
                });

                ui.add_space(18.0);
                show_label(ui, &texts.intro_heading);
                ui.add_space(7.0);
                show_label(ui, &texts.intro_description);

                ui.add_space(30.0);
                egui::Frame::group(ui.style())
                    .fill(colors.surface.to_color32())
                    .stroke(Stroke::new(1.0, colors.border.to_color32()))
                    .inner_margin(egui::Margin::same(26))
                    .show(ui, |ui| {
                        show_label(ui, &texts.catalog_label);
                        ui.add_space(14.0);
                        show_label(ui, &texts.catalog_heading);
                        ui.add_space(8.0);
                        show_label(ui, &texts.catalog_description);
                        ui.add_space(20.0);
                        show_label(ui, &texts.unavailable);
                    });
            });
    }

    fn draw_status_bar(&self, ui: &mut egui::Ui) {
        let colors = self.theme.colors;
        let texts = &self.texts;

        egui::Panel::bottom("sakutei_status")
            .frame(
                egui::Frame::default()
                    .fill(colors.surface.to_color32())
                    .stroke(Stroke::new(1.0, colors.border.to_color32()))
                    .inner_margin(egui::Margin::symmetric(18, 7)),
            )
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    show_label(ui, &texts.status_dot);
                    show_label(ui, &texts.status_text);
                    ui.separator();
                    show_label(ui, &texts.schema_version);

                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        show_label(ui, &texts.renderer);
                    });
                });
            });
    }
}

impl eframe::App for SakuteiApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.draw_header(ui);
        self.draw_status_bar(ui);
        self.draw_navigation(ui);
        self.draw_inspector(ui);
        self.draw_workspace(ui);
    }
}
