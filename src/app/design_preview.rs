use super::*;

const TYPEFACE_NOTE: &str = "System interface fonts with Windows Japanese fallback.";

impl SakuteiApp {
    pub(super) fn draw_theme_gallery(&self, ui: &mut egui::Ui) {
        let tokens = self.tokens();
        section_title(ui, "Six official themes", tokens.text_primary);
        muted_text(
            ui,
            "Distinct surface systems for the same SAKUTEI workspace.",
            tokens.text_muted,
        );
        ui.add_space(8.0);

        ui.columns(3, |columns| {
            for (index, theme) in THEMES.iter().enumerate() {
                let colors = theme.colors;
                card_frame(colors, 9, colors.surface).show(&mut columns[index % 3], |ui| {
                    ui.horizontal(|ui| {
                        section_title(ui, theme.name, colors.text_primary);
                        muted_text(ui, theme.japanese, colors.accent);
                    });
                    muted_text(
                        ui,
                        if theme.mode == theme::ThemeMode::Dark {
                            "DARK EDITORIAL"
                        } else {
                            "LIGHT EDITORIAL"
                        },
                        colors.text_muted,
                    );
                    ui.add_space(5.0);
                    ui.horizontal(|ui| {
                        for color in [colors.background, colors.surface, colors.accent] {
                            let (rect, _) = ui
                                .allocate_exact_size(egui::vec2(18.0, 18.0), egui::Sense::hover());
                            ui.painter().rect_filled(
                                rect,
                                egui::CornerRadius::same(4),
                                color.to_color32(),
                            );
                        }
                    });
                });
                columns[index % 3].add_space(7.0);
            }
        });
    }

    pub(super) fn draw_design_preview(&mut self, ui: &mut egui::Ui) {
        let colors = self.tokens();

        ui.horizontal(|ui| {
            eyebrow(ui, "DESIGN SYSTEM", colors.accent);
            status_pill(ui, "ILLUSTRATIVE FIXTURES", StatusTone::Information, colors);
        });
        ui.add_space(7.0);
        ui.label(cached_text(
            "Component atelier",
            24.0,
            colors.text_primary,
            true,
        ));
        body_text(
            ui,
            "Interactive style samples only. No catalog records or installation actions are created.",
            colors.text_secondary,
        );

        ui.add_space(16.0);
        self.draw_theme_gallery(ui);

        ui.add_space(18.0);
        section_title(ui, "Button language", colors.text_primary);
        ui.add_space(8.0);
        ui.horizontal_wrapped(|ui| {
            for (label, kind) in [
                ("Primary", ButtonKind::Primary),
                ("Secondary", ButtonKind::Secondary),
                ("Ghost", ButtonKind::Ghost),
                ("Destructive", ButtonKind::Destructive),
                ("Disabled", ButtonKind::Disabled),
            ] {
                if styled_button(ui, label, kind, colors).clicked() {
                    self.preview_feedback = match label {
                        "Primary" => "Preview interaction: primary button.",
                        "Secondary" => "Preview interaction: secondary button.",
                        "Ghost" => "Preview interaction: ghost button.",
                        "Destructive" => "Preview interaction: destructive button.",
                        _ => "This button is intentionally disabled.",
                    };
                }
            }
        });

        ui.add_space(16.0);
        section_title(ui, "Inputs & focus", colors.text_primary);
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            ui.add_sized(
                [230.0, 32.0],
                egui::TextEdit::singleline(&mut self.preview_input)
                    .hint_text(cached_text(
                        "Standard input",
                        10.5,
                        colors.text_muted,
                        false,
                    ))
                    .margin(egui::Margin::symmetric(9, 5)),
            );
            ui.add_sized(
                [250.0, 32.0],
                egui::TextEdit::singleline(&mut self.preview_search)
                    .hint_text(cached_text(
                        "Search field sample",
                        10.5,
                        colors.text_muted,
                        false,
                    ))
                    .margin(egui::Margin::symmetric(9, 5)),
            );
        });
        muted_text(ui, TYPEFACE_NOTE, colors.text_muted);

        ui.add_space(16.0);
        section_title(ui, "Surface states", colors.text_primary);
        ui.add_space(8.0);
        ui.columns(3, |columns| {
            card_frame(colors, 11, colors.surface).show(&mut columns[0], |ui| {
                eyebrow(ui, "DEFAULT", colors.text_muted);
                ui.add_space(5.0);
                section_title(ui, "Standard card", colors.text_primary);
                muted_text(
                    ui,
                    "Neutral surface and subtle edge.",
                    colors.text_secondary,
                );
            });
            card_frame(colors, 11, colors.selection).show(&mut columns[1], |ui| {
                eyebrow(ui, "SELECTED", colors.accent);
                ui.add_space(5.0);
                section_title(ui, "Selected card", colors.text_primary);
                muted_text(
                    ui,
                    "Selection uses tone and outline.",
                    colors.text_secondary,
                );
            });
            card_frame(colors, 11, colors.background_secondary).show(&mut columns[2], |ui| {
                eyebrow(ui, "DISABLED", colors.text_disabled);
                ui.add_space(5.0);
                section_title(ui, "Unavailable card", colors.text_disabled);
                muted_text(ui, "Reduced emphasis, clear label.", colors.text_disabled);
            });
        });

        ui.add_space(16.0);
        section_title(ui, "Status vocabulary", colors.text_primary);
        muted_text(
            ui,
            "Illustrative states, not live installation status.",
            colors.text_muted,
        );
        ui.add_space(7.0);
        ui.horizontal_wrapped(|ui| {
            status_pill(ui, "AVAILABLE", StatusTone::Success, colors);
            status_pill(ui, "INSTALLED", StatusTone::Information, colors);
            status_pill(ui, "UPDATE AVAILABLE", StatusTone::Warning, colors);
            status_pill(ui, "INSTALLING", StatusTone::Neutral, colors);
            status_pill(ui, "FAILED", StatusTone::Error, colors);
            status_pill(ui, "UNSUPPORTED", StatusTone::Warning, colors);
            status_pill(ui, "UNVERIFIED", StatusTone::Neutral, colors);
        });

        ui.add_space(16.0);
        ui.columns(2, |columns| {
            card_frame(colors, 13, colors.surface).show(&mut columns[0], |ui| {
                eyebrow(ui, "EMPTY STATE", colors.text_muted);
                ui.add_space(7.0);
                section_title(ui, "Nothing to display yet", colors.text_primary);
                body_text(
                    ui,
                    "This space will be filled by real catalog content in its own milestone.",
                    colors.text_secondary,
                );
            });
            card_frame(colors, 13, colors.surface).show(&mut columns[1], |ui| {
                eyebrow(ui, "INSPECTOR SAMPLE", colors.text_muted);
                ui.add_space(7.0);
                section_title(ui, "No item selected", colors.text_primary);
                information_row(ui, "Category", "—", colors);
                information_row(ui, "Source", "—", colors);
            });
        });

        ui.add_space(12.0);
        muted_text(ui, self.preview_feedback, colors.information);
    }
}
