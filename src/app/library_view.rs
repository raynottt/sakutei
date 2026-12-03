use super::*;

use crate::catalog::{CatalogEntry, CategoryFilter, CategoryId, EntryOrigin};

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
        let total_count = if user_programs {
            self.user_items.len()
        } else {
            self.default_items.len()
        };
        let count = self.visible_keys.len();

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
                    egui::RichText::new(&self.visible_count_label)
                        .size(9.5)
                        .strong()
                        .color(colors.text_muted.to_color32()),
                );
            });
        });
        ui.add_space(14.0);
        self.draw_category_filters(ui, user_programs);
        ui.add_space(12.0);

        let mut inspector_selection = None;
        let mut pending_selection = None;

        for key in &self.visible_keys {
            let entry = match key.origin {
                EntryOrigin::BundledSuggested => self
                    .default_items
                    .iter()
                    .find(|entry| entry.id == key.id && entry.origin == key.origin),
                EntryOrigin::UserOwned => self
                    .user_items
                    .iter()
                    .find(|entry| entry.id == key.id && entry.origin == key.origin),
            };
            let Some(entry) = entry else {
                continue;
            };

            let (row_clicked, selection_change) = self.draw_library_row(ui, entry, user_programs);
            if row_clicked {
                inspector_selection = Some(entry.id.clone());
            }
            if let Some(selected) = selection_change {
                pending_selection = Some((key.clone(), selected));
            }
            ui.add_space(9.0);
        }

        if let Some(id) = inspector_selection {
            self.selected_item_id = Some(id);
        }
        if let Some((key, selected)) = pending_selection {
            self.set_program_selected(key, selected);
        }

        if count == 0 {
            let has_query = !self.normalized_search_query.is_empty();
            let has_filter = self.category_filter != CategoryFilter::All;
            let (empty_title, empty_description) = if has_query {
                (
                    "No matching programs",
                    "Try a different search term or clear the current query.",
                )
            } else if has_filter {
                (
                    "No programs in this category",
                    "Choose another category to see more of the current collection.",
                )
            } else if user_programs {
                (
                    "Your program library starts here",
                    "Add the apps and tools you personally use. They will live here, separate from curated suggestions.",
                )
            } else {
                (
                    "No suggested programs found",
                    "There are no suggested programs available in this collection.",
                )
            };
            self.draw_empty_state(ui, empty_title, empty_description);
            if user_programs && total_count == 0 {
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
        if let Some(error) = self.selection_error.as_deref() {
            ui.add_space(8.0);
            ui.colored_label(colors.error.to_color32(), error);
        }
    }

    fn draw_category_filters(&mut self, ui: &mut egui::Ui, user_programs: bool) {
        let colors = self.tokens();
        let mut next_filter = None;

        egui::ScrollArea::horizontal()
            .id_salt("sakutei-category-filters")
            .auto_shrink([false, true])
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    let all_selected = self.category_filter == CategoryFilter::All;
                    if category_filter_chip(ui, "ALL", "Show all categories", all_selected, colors)
                    {
                        next_filter = Some(CategoryFilter::All);
                    }

                    for category in CategoryId::ALL {
                        let selected = self.category_filter == CategoryFilter::Category(category);
                        if category_filter_chip(
                            ui,
                            category.display_name(),
                            category.display_name(),
                            selected,
                            colors,
                        ) {
                            next_filter = Some(CategoryFilter::Category(category));
                        }
                    }

                    if user_programs {
                        let selected = self.category_filter == CategoryFilter::Uncategorized;
                        if category_filter_chip(
                            ui,
                            "Uncategorized",
                            "Show User Programs without a category",
                            selected,
                            colors,
                        ) {
                            next_filter = Some(CategoryFilter::Uncategorized);
                        }
                    }
                });
            });

        if let Some(filter) = next_filter {
            self.set_category_filter(filter);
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
    ) -> (bool, Option<bool>) {
        if self.tokens().is_dark {
            return self.draw_dark_library_row(ui, entry, is_user_entry);
        }

        let colors = self.tokens();
        let inspector_selected = self.selected_item_id.as_deref() == Some(entry.id.as_str());
        let mut selected_for_install = self.is_program_selected(&entry.id, entry.origin);
        let mut selection_changed = None;
        let mut content_rect = egui::Rect::NOTHING;
        let fill = if inspector_selected {
            colors.selection.to_color32()
        } else {
            glass_color(colors.card_background, 238)
        };
        let stroke = if inspector_selected {
            Stroke::new(1.0, glass_color(colors.focus_ring, 150))
        } else {
            Stroke::new(0.75, glass_color(colors.border_subtle, 145))
        };
        egui::Frame::new()
            .fill(fill)
            .stroke(stroke)
            .corner_radius(egui::CornerRadius::same(15))
            .inner_margin(egui::Margin::symmetric(14, 10))
            .show(ui, |ui| {
                ui.set_min_width((ui.available_width() - 1.0).max(1.0));
                ui.set_min_height(46.0);
                ui.horizontal(|ui| {
                    let previous_selection = selected_for_install;
                    let checkbox = draw_selection_checkbox(ui, &mut selected_for_install, colors);
                    selection_changed =
                        (previous_selection != selected_for_install).then_some(selected_for_install);
                    checkbox.on_hover_text("Add or remove this program from your selection");

                    let content = ui.scope(|ui| {
                        ui.horizontal(|ui| {
                            let initials = entry
                                .name
                                .split_whitespace()
                                .filter_map(|word| word.chars().next())
                                .take(2)
                                .collect::<String>()
                                .to_uppercase();
                            let (mark_rect, _) = ui
                                .allocate_exact_size(egui::vec2(36.0, 36.0), egui::Sense::hover());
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
                                ui.add_space(4.0);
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
                    content_rect = content.response.rect;
                });
            });

        let response = ui.interact(
            content_rect,
            ui.scope_id()
                .with(("sakutei-library-entry", entry.origin, entry.id.as_str())),
            egui::Sense::click(),
        );
        response.widget_info(|| {
            egui::WidgetInfo::labeled(egui::Role::Button, true, "Open program details")
        });
        let clicked = response.clicked();
        if clicked {
            response.request_focus();
        }
        let keyboard_activate = response.has_focus()
            && ui.input(|input| {
                input.key_pressed(egui::Key::Enter) || input.key_pressed(egui::Key::Space)
            });
        if (response.hovered() || response.has_focus()) && !inspector_selected {
            ui.painter().rect_stroke(
                content_rect.shrink(0.5),
                egui::CornerRadius::same(15),
                Stroke::new(
                    if response.has_focus() { 1.25 } else { 0.9 },
                    glass_color(
                        colors.focus_ring,
                        if response.has_focus() { 150 } else { 90 },
                    ),
                ),
                egui::StrokeKind::Inside,
            );
        }
        (clicked || keyboard_activate, selection_changed)
    }

    pub(super) fn draw_dark_library_row(
        &self,
        ui: &mut egui::Ui,
        entry: &CatalogEntry,
        is_user_entry: bool,
    ) -> (bool, Option<bool>) {
        let colors = self.tokens();
        let inspector_selected = self.selected_item_id.as_deref() == Some(entry.id.as_str());
        let mut selected_for_install = self.is_program_selected(&entry.id, entry.origin);
        let mut selection_changed = None;
        let mut content_rect = egui::Rect::NOTHING;
        let fill = if inspector_selected {
            colors.selection
        } else {
            colors.surface
        };
        crate::ui::card_frame_with_padding(colors, egui::Margin::symmetric(14, 10), fill).show(
            ui,
            |ui| {
                ui.set_min_width((ui.available_width() - 1.0).max(1.0));
                ui.set_min_height(46.0);
                ui.horizontal(|ui| {
                    let previous_selection = selected_for_install;
                    let checkbox = draw_selection_checkbox(ui, &mut selected_for_install, colors);
                    selection_changed =
                        (previous_selection != selected_for_install).then_some(selected_for_install);
                    checkbox.on_hover_text("Add or remove this program from your selection");

                    let content = ui.scope(|ui| {
                        ui.horizontal(|ui| {
                            let initials = entry
                                .name
                                .split_whitespace()
                                .filter_map(|word| word.chars().next())
                                .take(2)
                                .collect::<String>()
                                .to_uppercase();
                            let (mark_rect, _) = ui
                                .allocate_exact_size(egui::vec2(36.0, 36.0), egui::Sense::hover());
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
                                ui.add_space(4.0);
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
                    content_rect = content.response.rect;
                });
            },
        );

        let response = ui.interact(
            content_rect,
            ui.scope_id()
                .with(("sakutei-library-entry", entry.origin, entry.id.as_str())),
            egui::Sense::click(),
        );
        response.widget_info(|| {
            egui::WidgetInfo::labeled(egui::Role::Button, true, "Open program details")
        });
        let clicked = response.clicked();
        if clicked {
            response.request_focus();
        }
        let keyboard_activate = response.has_focus()
            && ui.input(|input| {
                input.key_pressed(egui::Key::Enter) || input.key_pressed(egui::Key::Space)
            });
        if (response.hovered() || response.has_focus()) && !inspector_selected {
            ui.painter().rect_stroke(
                content_rect.shrink(0.5),
                egui::CornerRadius::same(16),
                Stroke::new(
                    if response.has_focus() { 1.25 } else { 0.9 },
                    glass_color(
                        colors.focus_ring,
                        if response.has_focus() { 150 } else { 72 },
                    ),
                ),
                egui::StrokeKind::Inside,
            );
        }
        (clicked || keyboard_activate, selection_changed)
    }
}

fn category_filter_chip(
    ui: &mut egui::Ui,
    label: &str,
    tooltip: &str,
    selected: bool,
    colors: ThemeTokens,
) -> bool {
    let fill = if selected {
        glass_color(colors.accent, if colors.is_dark { 72 } else { 46 })
    } else {
        glass_color(
            colors.surface_secondary,
            if colors.is_dark { 148 } else { 186 },
        )
    };
    let foreground = if selected {
        colors.text_primary
    } else {
        colors.text_secondary
    };
    let response = ui.add(
        egui::Button::new(
            egui::RichText::new(label)
                .size(10.0)
                .strong()
                .color(foreground.to_color32()),
        )
        .fill(fill)
        .stroke(Stroke::new(
            0.75,
            glass_color(
                if selected {
                    colors.focus_ring
                } else {
                    colors.border_subtle
                },
                if selected { 128 } else { 90 },
            ),
        ))
        .corner_radius(egui::CornerRadius::same(11))
        .min_size(egui::vec2(42.0, 28.0)),
    );
    response.on_hover_text(tooltip).clicked()
}


fn draw_selection_checkbox(
    ui: &mut egui::Ui,
    selected: &mut bool,
    colors: ThemeTokens,
) -> egui::Response {
    let (rect, response) =
        ui.allocate_exact_size(egui::vec2(30.0, 36.0), egui::Sense::click());
    response.widget_info(|| {
        egui::WidgetInfo::selected(
            egui::Role::CheckBox,
            true,
            *selected,
            "Select program",
        )
    });

    if response.clicked() {
        *selected = !*selected;
        response.request_focus();
    }
    let keyboard_activate = response.has_focus()
        && ui.input(|input| {
            input.key_pressed(egui::Key::Space) || input.key_pressed(egui::Key::Enter)
        });
    if keyboard_activate {
        *selected = !*selected;
    }

    let box_rect = egui::Rect::from_center_size(rect.center(), egui::vec2(20.0, 20.0));
    let fill = if *selected {
        glass_color(colors.accent, if colors.is_dark { 214 } else { 232 })
    } else {
        glass_color(colors.surface_secondary, if colors.is_dark { 176 } else { 220 })
    };
    let border = if response.has_focus() || response.hovered() {
        colors.focus_ring.to_color32()
    } else {
        colors.border_strong.to_color32()
    };
    let painter = ui.painter();
    painter.rect_filled(box_rect, egui::CornerRadius::same(5), fill);
    painter.rect_stroke(
        box_rect,
        egui::CornerRadius::same(5),
        Stroke::new(if response.has_focus() { 1.6 } else { 1.1 }, border),
        egui::StrokeKind::Inside,
    );
    if *selected {
        let a = box_rect.left_top() + egui::vec2(4.5, 10.5);
        let b = box_rect.left_top() + egui::vec2(8.5, 14.0);
        let c = box_rect.left_top() + egui::vec2(15.5, 5.5);
        let check = egui::Stroke::new(2.0, colors.text_on_accent.to_color32());
        painter.line_segment([a, b], check);
        painter.line_segment([b, c], check);
    }

    response
}
