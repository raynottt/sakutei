use super::*;

use crate::catalog::CatalogEntry;

impl SakuteiApp {
    pub(super) fn draw_workspace(&mut self, ui: &mut egui::Ui) {
        egui::CentralPanel::default()
            .frame(egui::Frame::NONE.inner_margin(egui::Margin::symmetric(32, 28)))
            .show(ui, |ui| {
                egui::ScrollArea::vertical()
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        if self.design_preview {
                            self.draw_design_preview(ui);
                        } else {
                            self.draw_home(ui);
                        }
                    });
            });
    }

    pub(super) fn draw_home(&mut self, ui: &mut egui::Ui) {
        match self.active_section {
            WorkspaceSection::Suggested => self.draw_programs_section(ui, false),
            WorkspaceSection::UserPrograms => self.draw_programs_section(ui, true),
        }
    }

    pub(super) fn draw_programs_section(&mut self, ui: &mut egui::Ui, user_programs: bool) {
        let colors = self.tokens();
        let title = if user_programs {
            "User Programs"
        } else {
            "Suggested"
        };
        let subtitle = if user_programs {
            "Your personal collection of apps and tools."
        } else {
            "A considered starting point for shaping your Windows environment."
        };
        let count = if user_programs {
            self.user_items.len()
        } else {
            self.default_items.len()
        };

        ui.horizontal(|ui| {
            ui.vertical(|ui| {
                eyebrow(ui, "SAKUTEI  /  LIBRARY", colors.accent);
                ui.add_space(7.0);
                ui.label(
                    egui::RichText::new(title)
                        .size(29.0)
                        .strong()
                        .color(colors.text_primary.to_color32()),
                );
                ui.add_space(5.0);
                body_text(ui, subtitle, colors.text_secondary);
            });
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if user_programs
                    && styled_button(ui, "Add program", ButtonKind::Primary, colors).clicked()
                {
                    self.add_item_dialog_open = true;
                    self.add_item_error = None;
                }
                ui.label(
                    egui::RichText::new(format!("{count} PROGRAMS"))
                        .size(9.5)
                        .strong()
                        .color(colors.text_muted.to_color32()),
                );
            });
        });
        ui.add_space(23.0);

        let entries = if user_programs {
            &self.user_items
        } else {
            &self.default_items
        };
        let mut visible_count = 0usize;
        let mut selected_after_render = None;

        for entry in entries {
            visible_count += 1;
            if self.draw_library_row(ui, entry, user_programs) {
                selected_after_render = Some(entry.id.clone());
            }
            ui.add_space(9.0);
        }

        if let Some(id) = selected_after_render {
            self.selected_item_id = Some(id);
        }

        if visible_count == 0 {
            self.draw_empty_state(
                ui,
                if user_programs {
                    "Your program library starts here"
                } else {
                    "No suggested programs found"
                },
                if user_programs {
                    "Add the apps and tools you personally use. They will live here, separate from curated suggestions."
                } else {
                    "There are no suggested programs matching this search."
                },
            );
            if user_programs {
                ui.add_space(12.0);
                if styled_button(ui, "Add your first program", ButtonKind::Primary, colors)
                    .clicked()
                {
                    self.add_item_dialog_open = true;
                    self.add_item_error = None;
                }
            }
        }

        if let Some(error) = self.add_item_error.as_deref() {
            ui.add_space(10.0);
            ui.colored_label(colors.error.to_color32(), error);
        }
    }

    pub(super) fn draw_empty_state(&self, ui: &mut egui::Ui, title: &str, description: &str) {
        let colors = self.tokens();
        egui::Frame::new()
            .fill(glass_color(
                colors.surface_elevated,
                if colors.is_dark { 104 } else { 148 },
            ))
            .stroke(Stroke::new(0.75, glass_color(colors.border_subtle, 70)))
            .corner_radius(egui::CornerRadius::same(19))
            .inner_margin(egui::Margin::symmetric(24, 24))
            .show(ui, |ui| {
                let (rect, _) =
                    ui.allocate_exact_size(egui::vec2(42.0, 42.0), egui::Sense::hover());
                ui.painter().circle_filled(
                    rect.center(),
                    20.0,
                    glass_color(colors.accent, if colors.is_dark { 48 } else { 34 }),
                );
                ui.painter().text(
                    rect.center(),
                    egui::Align2::CENTER_CENTER,
                    "✦",
                    egui::FontId::proportional(20.0),
                    colors.accent.to_color32(),
                );
                ui.add_space(12.0);
                ui.label(
                    egui::RichText::new(title)
                        .size(17.0)
                        .strong()
                        .color(colors.text_primary.to_color32()),
                );
                ui.add_space(6.0);
                ui.label(
                    egui::RichText::new(description)
                        .size(12.5)
                        .color(colors.text_secondary.to_color32()),
                );
            });
    }

    pub(super) fn draw_library_row(
        &self,
        ui: &mut egui::Ui,
        entry: &CatalogEntry,
        is_user_entry: bool,
    ) -> bool {
        if self.tokens().is_dark {
            return self.draw_dark_library_row(ui, entry, is_user_entry);
        }

        let colors = self.tokens();
        let selected = self.selected_item_id.as_deref() == Some(entry.id.as_str());
        let fill = if selected {
            colors.selection.to_color32()
        } else {
            glass_color(colors.card_background, 238)
        };
        let stroke = if selected {
            Stroke::new(1.0, glass_color(colors.focus_ring, 150))
        } else {
            Stroke::new(0.75, glass_color(colors.border_subtle, 145))
        };
        let row = egui::Frame::new()
            .fill(fill)
            .stroke(stroke)
            .corner_radius(egui::CornerRadius::same(15))
            .inner_margin(egui::Margin::symmetric(14, 10))
            .show(ui, |ui| {
                ui.set_min_width((ui.available_width() - 1.0).max(1.0));
                ui.set_min_height(46.0);
                ui.horizontal(|ui| {
                    let initials = entry
                        .name
                        .split_whitespace()
                        .filter_map(|word| word.chars().next())
                        .take(2)
                        .collect::<String>()
                        .to_uppercase();
                    let (mark_rect, _) =
                        ui.allocate_exact_size(egui::vec2(36.0, 36.0), egui::Sense::hover());
                    ui.painter().rect_filled(
                        mark_rect,
                        egui::CornerRadius::same(9),
                        colors.accent_subtle.to_color32(),
                    );
                    ui.painter().rect_stroke(
                        mark_rect,
                        egui::CornerRadius::same(9),
                        Stroke::new(0.75, glass_color(colors.border_subtle, 190)),
                        egui::StrokeKind::Inside,
                    );
                    ui.painter().text(
                        mark_rect.center(),
                        egui::Align2::CENTER_CENTER,
                        if initials.is_empty() {
                            "•".to_owned()
                        } else {
                            initials
                        },
                        egui::FontId::proportional(12.5),
                        colors.accent.to_color32(),
                    );
                    ui.add_space(10.0);
                    ui.vertical(|ui| {
                        ui.add(
                            egui::Label::new(
                                egui::RichText::new(&entry.name)
                                    .size(13.0)
                                    .strong()
                                    .color(colors.text_primary.to_color32()),
                            )
                            .truncate(),
                        );
                        ui.add(
                            egui::Label::new(
                                egui::RichText::new(&entry.description)
                                    .size(10.5)
                                    .color(colors.text_secondary.to_color32()),
                            )
                            .truncate(),
                        );
                    });
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        status_pill(
                            ui,
                            if is_user_entry {
                                "YOUR ITEM"
                            } else {
                                "SUGGESTED"
                            },
                            if is_user_entry {
                                StatusTone::Information
                            } else {
                                StatusTone::Neutral
                            },
                            colors,
                        );
                    });
                });
            });
        let response = ui.interact(
            row.response.rect,
            ui.scope_id()
                .with(("sakutei-library-entry", entry.id.as_str())),
            egui::Sense::click(),
        );
        if response.hovered() && !selected {
            ui.painter().rect_stroke(
                row.response.rect.shrink(0.5),
                egui::CornerRadius::same(15),
                Stroke::new(0.9, glass_color(colors.focus_ring, 90)),
                egui::StrokeKind::Inside,
            );
        }
        response.clicked()
    }

    pub(super) fn draw_dark_library_row(
        &self,
        ui: &mut egui::Ui,
        entry: &CatalogEntry,
        is_user_entry: bool,
    ) -> bool {
        let colors = self.tokens();
        let selected = self.selected_item_id.as_deref() == Some(entry.id.as_str());
        let fill = if selected {
            colors.selection
        } else {
            colors.surface
        };
        let row = crate::ui::card_frame_with_padding(colors, egui::Margin::symmetric(14, 10), fill)
            .show(ui, |ui| {
                ui.set_min_width((ui.available_width() - 1.0).max(1.0));
                ui.set_min_height(46.0);
                ui.horizontal(|ui| {
                    let initials = entry
                        .name
                        .split_whitespace()
                        .filter_map(|word| word.chars().next())
                        .take(2)
                        .collect::<String>()
                        .to_uppercase();
                    let (mark_rect, _) =
                        ui.allocate_exact_size(egui::vec2(36.0, 36.0), egui::Sense::hover());
                    ui.painter().rect_filled(
                        mark_rect,
                        egui::CornerRadius::same(9),
                        glass_color(colors.accent, 28),
                    );
                    ui.painter().text(
                        mark_rect.center(),
                        egui::Align2::CENTER_CENTER,
                        if initials.is_empty() {
                            "•".to_owned()
                        } else {
                            initials
                        },
                        egui::FontId::proportional(12.5),
                        colors.accent.to_color32(),
                    );
                    ui.add_space(10.0);
                    ui.vertical(|ui| {
                        ui.add(
                            egui::Label::new(
                                egui::RichText::new(&entry.name)
                                    .size(13.0)
                                    .strong()
                                    .color(colors.text_primary.to_color32()),
                            )
                            .truncate(),
                        );
                        ui.add(
                            egui::Label::new(
                                egui::RichText::new(&entry.description)
                                    .size(10.5)
                                    .color(colors.text_secondary.to_color32()),
                            )
                            .truncate(),
                        );
                    });
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        status_pill(
                            ui,
                            if is_user_entry {
                                "YOUR ITEM"
                            } else {
                                "SUGGESTED"
                            },
                            if is_user_entry {
                                StatusTone::Information
                            } else {
                                StatusTone::Neutral
                            },
                            colors,
                        );
                    });
                });
            });

        let response = ui.interact(
            row.response.rect,
            ui.scope_id()
                .with(("sakutei-library-entry", entry.id.as_str())),
            egui::Sense::click(),
        );
        if response.hovered() && !selected {
            ui.painter().rect_stroke(
                row.response.rect.shrink(0.5),
                egui::CornerRadius::same(16),
                Stroke::new(0.9, glass_color(colors.focus_ring, 72)),
                egui::StrokeKind::Inside,
            );
        }
        response.clicked()
    }
}
