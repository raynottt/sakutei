use eframe::egui::{self, Align, Layout, RichText, Stroke};

use crate::{
    db::Database,
    theme::ThemeDefinition,
};

const NAVIGATION_ITEMS: [(&str, &str); 5] = [
    ("Desktop environments", "Desktop shells and workspaces"),
    ("Taskbar", "Taskbar and system UI"),
    ("Widgets", "Desktop widgets and panels"),
    ("Shell extensions", "Explorer and context menus"),
    ("Visual resources", "Wallpapers, cursors and themes"),
];

pub struct SakuteiApp {
    // Keep the single SQLite connection alive for the application lifetime.
    // Database access remains outside the per-frame UI path.
    _database: Database,
    theme: &'static ThemeDefinition,
    schema_version_label: String,
}

impl SakuteiApp {
    pub fn new(
        creation_context: &eframe::CreationContext<'_>,
        database: Database,
        active_theme: &'static ThemeDefinition,
    ) -> Self {
        active_theme.apply(&creation_context.egui_ctx);

        let schema_version_label = format!("SCHEMA  {:02}", database.schema_version());

        Self {
            _database: database,
            theme: active_theme,
            schema_version_label,
        }
    }

    fn draw_header(&self, context: &egui::Context) {
        let colors = self.theme.colors;

        egui::TopBottomPanel::top("sakutei_header")
            .frame(
                egui::Frame::default()
                    .fill(colors.surface.to_color32())
                    .stroke(Stroke::new(1.0, colors.border.to_color32()))
                    .inner_margin(egui::Margin::symmetric(22, 12)),
            )
            .show(context, |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("作庭")
                            .size(23.0)
                            .strong()
                            .color(colors.accent_hover.to_color32()),
                    );

                    ui.separator();

                    ui.vertical(|ui| {
                        ui.label(RichText::new("SAKUTEI").size(16.0).strong());
                        ui.label(
                            RichText::new("Create your own digital landscape.")
                                .size(11.0)
                                .color(colors.text_muted.to_color32()),
                        );
                    });

                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.label(
                            RichText::new("NATIVE WINDOWS PERSONALIZATION STUDIO")
                                .size(10.0)
                                .strong()
                                .color(colors.text_secondary.to_color32()),
                        );
                    });
                });
            });
    }

    fn draw_navigation(&self, context: &egui::Context) {
        let colors = self.theme.colors;

        egui::SidePanel::left("sakutei_navigation")
            .resizable(false)
            .exact_width(226.0)
            .frame(
                egui::Frame::default()
                    .fill(colors.surface.to_color32())
                    .inner_margin(egui::Margin::symmetric(18, 20)),
            )
            .show(context, |ui| {
                ui.label(
                    RichText::new("WORKSPACE")
                        .size(10.0)
                        .strong()
                        .color(colors.text_muted.to_color32()),
                );
                ui.add_space(12.0);
                ui.label(RichText::new("Unified catalog").strong());
                ui.label(
                    RichText::new("The central place for your choices.")
                        .size(11.0)
                        .color(colors.text_muted.to_color32()),
                );

                ui.add_space(28.0);
                ui.label(
                    RichText::new("CATEGORIES")
                        .size(10.0)
                        .strong()
                        .color(colors.text_muted.to_color32()),
                );
                ui.add_space(10.0);

                for (title, description) in NAVIGATION_ITEMS {
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new("—")
                                .color(colors.accent.to_color32())
                                .strong(),
                        );
                        ui.vertical(|ui| {
                            ui.label(
                                RichText::new(title)
                                    .size(12.0)
                                    .color(colors.text_secondary.to_color32()),
                            );
                            ui.label(
                                RichText::new(description)
                                    .size(10.0)
                                    .color(colors.text_muted.to_color32()),
                            );
                        });
                    });
                    ui.add_space(13.0);
                }

                ui.with_layout(Layout::bottom_up(Align::Min), |ui| {
                    ui.separator();
                    ui.label(
                        RichText::new("Navigation preview")
                            .size(10.0)
                            .color(colors.text_muted.to_color32()),
                    );
                    ui.label(
                        RichText::new("Catalog categories are placeholders in this milestone.")
                            .size(10.0)
                            .color(colors.text_muted.to_color32()),
                    );
                });
            });
    }

    fn draw_inspector(&self, context: &egui::Context) {
        let colors = self.theme.colors;

        egui::SidePanel::right("sakutei_inspector")
            .resizable(false)
            .exact_width(258.0)
            .frame(
                egui::Frame::default()
                    .fill(colors.surface.to_color32())
                    .inner_margin(egui::Margin::symmetric(18, 20)),
            )
            .show(context, |ui| {
                ui.label(
                    RichText::new("INSPECTOR")
                        .size(10.0)
                        .strong()
                        .color(colors.text_muted.to_color32()),
                );
                ui.add_space(18.0);
                ui.label(RichText::new("Nothing selected").size(16.0).strong());
                ui.add_space(6.0);
                ui.label(
                    RichText::new(
                        "Component information and source details will appear here                          when the catalog is introduced.",
                    )
                    .size(11.0)
                    .color(colors.text_muted.to_color32()),
                );

                ui.add_space(24.0);
                ui.separator();
                ui.add_space(12.0);
                ui.label(
                    RichText::new("SELECTION")
                        .size(10.0)
                        .strong()
                        .color(colors.text_muted.to_color32()),
                );
                ui.add_space(6.0);
                ui.label(
                    RichText::new("No components selected")
                        .size(11.0)
                        .color(colors.text_secondary.to_color32()),
                );
            });
    }

    fn draw_workspace(&self, context: &egui::Context) {
        let colors = self.theme.colors;

        egui::CentralPanel::default()
            .frame(
                egui::Frame::default()
                    .fill(colors.background.to_color32())
                    .inner_margin(egui::Margin::same(26)),
            )
            .show(context, |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("STAGE 01  /  NATIVE FOUNDATION")
                            .size(10.0)
                            .strong()
                            .color(colors.accent_hover.to_color32()),
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.label(
                            RichText::new("SORA  ·  空")
                                .size(10.0)
                                .color(colors.text_muted.to_color32()),
                        );
                    });
                });

                ui.add_space(18.0);
                ui.heading(
                    RichText::new("Your desktop, composed with intention.")
                        .size(25.0)
                        .strong(),
                );
                ui.add_space(7.0);
                ui.label(
                    RichText::new(
                        "Discover the elements that make a Windows environment your own.",
                    )
                    .size(13.0)
                    .color(colors.text_secondary.to_color32()),
                );

                ui.add_space(30.0);
                egui::Frame::group(ui.style())
                    .fill(colors.surface.to_color32())
                    .stroke(Stroke::new(1.0, colors.border.to_color32()))
                    .inner_margin(egui::Margin::same(26))
                    .show(ui, |ui| {
                        ui.label(
                            RichText::new("THE CATALOG")
                                .size(10.0)
                                .strong()
                                .color(colors.text_muted.to_color32()),
                        );
                        ui.add_space(14.0);
                        ui.heading("A considered space for your choices.");
                        ui.add_space(8.0);
                        ui.label(
                            RichText::new(
                                "The unified catalog is under development. This foundation                                  milestone establishes the native application, persistent                                  preferences, and visual system.",
                            )
                            .size(12.0)
                            .color(colors.text_secondary.to_color32()),
                        );
                        ui.add_space(20.0);
                        ui.label(
                            RichText::new("NOT AVAILABLE IN THIS MILESTONE")
                                .size(9.0)
                                .strong()
                                .color(colors.warning.to_color32()),
                        );
                    });
            });
    }

    fn draw_status_bar(&self, context: &egui::Context) {
        let colors = self.theme.colors;

        egui::TopBottomPanel::bottom("sakutei_status")
            .frame(
                egui::Frame::default()
                    .fill(colors.surface.to_color32())
                    .stroke(Stroke::new(1.0, colors.border.to_color32()))
                    .inner_margin(egui::Margin::symmetric(18, 7)),
            )
            .show(context, |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("●")
                            .size(9.0)
                            .color(colors.success.to_color32()),
                    );
                    ui.label(
                        RichText::new("LOCAL DATABASE READY")
                            .size(9.0)
                            .color(colors.text_secondary.to_color32()),
                    );
                    ui.separator();
                    ui.label(
                        RichText::new(&self.schema_version_label)
                            .size(9.0)
                            .color(colors.text_muted.to_color32()),
                    );

                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.label(
                            RichText::new("GLOW / OPENGL")
                                .size(9.0)
                                .color(colors.text_muted.to_color32()),
                        );
                    });
                });
            });
    }
}

impl eframe::App for SakuteiApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let context = ui.ctx().clone();

        self.draw_header(&context);
        self.draw_status_bar(&context);
        self.draw_navigation(&context);
        self.draw_inspector(&context);
        self.draw_workspace(&context);
    }
}
