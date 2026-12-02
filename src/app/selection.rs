use eframe::egui;

use crate::catalog::{
    CATALOG_SELECTION_PREFERENCE, CatalogEntry, CatalogSelectionKey, EntryOrigin,
    MAX_CATALOG_SELECTION, apply_selection_change,
};

use super::{SakuteiApp, glass_panel_frame};

impl SakuteiApp {
    pub(super) fn entry_for_selection_key(
        &self,
        key: &CatalogSelectionKey,
    ) -> Option<&CatalogEntry> {
        let entries = match key.origin {
            EntryOrigin::BundledSuggested => &self.default_items,
            EntryOrigin::UserOwned => &self.user_items,
        };
        entries
            .iter()
            .find(|entry| entry.id == key.id && entry.origin == key.origin)
    }

    pub(super) fn is_program_selected(&self, id: &str, origin: EntryOrigin) -> bool {
        self.selected_programs
            .iter()
            .any(|key| key.id == id && key.origin == origin)
    }

    /// Persist first and only then commit the in-memory selection. On failure,
    /// the previous in-memory value remains identical to the stored preference.
    pub(super) fn set_program_selected(&mut self, key: CatalogSelectionKey, selected: bool) {
        let current = self.selected_programs.contains(&key);
        if current == selected {
            return;
        }

        let candidate = match apply_selection_change(&self.selected_programs, key, selected) {
            Ok(candidate) => candidate,
            Err(_) => {
                self.selection_error = Some(format!(
                    "Selection is limited to {MAX_CATALOG_SELECTION} programs."
                ));
                return;
            }
        };

        match self
            .database
            .set_preference(CATALOG_SELECTION_PREFERENCE, &candidate)
        {
            Ok(()) => {
                self.selected_programs = candidate;
                self.selection_count_label = format!("{} SELECTED", self.selected_programs.len());
                self.selection_error = None;
            }
            Err(error) => {
                self.selection_error = Some(format!("Could not save your selection: {error}"));
            }
        }
    }

    pub(super) fn draw_selection_review_dialog(&mut self, context: &egui::Context) {
        if !self.selection_review_open {
            return;
        }

        let colors = self.tokens();
        let mut is_open = self.selection_review_open;
        let mut close_requested = false;
        let mut remove_key: Option<CatalogSelectionKey> = None;

        egui::Window::new("Review selection")
            .id(egui::Id::unique("sakutei-selection-review"))
            .collapsible(false)
            .resizable(false)
            .frame(egui::Frame::NONE)
            .open(&mut is_open)
            .show(context, |ui| {
                glass_panel_frame(colors, egui::Margin::symmetric(16, 14), colors.accent).show(
                    ui,
                    |ui| {
                        ui.set_min_width(420.0);
                        ui.label(&self.selection_count_label);
                        ui.add_space(8.0);
                        ui.separator();

                        if self.selected_programs.is_empty() {
                            ui.add_space(8.0);
                            ui.label("No programs selected yet.");
                        } else {
                            egui::ScrollArea::vertical()
                                .max_height(360.0)
                                .show(ui, |ui| {
                                    for key in &self.selected_programs {
                                        let entry = self.entry_for_selection_key(key);
                                        ui.horizontal(|ui| {
                                            ui.vertical(|ui| {
                                                if let Some(entry) = entry {
                                                    ui.label(
                                                        egui::RichText::new(&entry.name)
                                                            .strong()
                                                            .color(
                                                                colors.text_primary.to_color32(),
                                                            ),
                                                    );
                                                    let origin = match key.origin {
                                                        EntryOrigin::BundledSuggested => {
                                                            "SUGGESTED"
                                                        }
                                                        EntryOrigin::UserOwned => "USER PROGRAM",
                                                    };
                                                    let category = entry
                                                        .category_id
                                                        .map_or("Uncategorized", |value| {
                                                            value.display_name()
                                                        });
                                                    ui.horizontal(|ui| {
                                                        ui.label(
                                                            egui::RichText::new(origin)
                                                                .size(10.5)
                                                                .color(
                                                                    colors.text_muted.to_color32(),
                                                                ),
                                                        );
                                                        ui.label(
                                                            egui::RichText::new("·")
                                                                .size(10.5)
                                                                .color(
                                                                    colors.text_muted.to_color32(),
                                                                ),
                                                        );
                                                        ui.label(
                                                            egui::RichText::new(category)
                                                                .size(10.5)
                                                                .color(
                                                                    colors.text_muted.to_color32(),
                                                                ),
                                                        );
                                                    });
                                                } else {
                                                    ui.label(
                                                        egui::RichText::new(&key.id)
                                                            .strong()
                                                            .color(colors.error.to_color32()),
                                                    );
                                                    ui.label(
                                                        egui::RichText::new(
                                                            "Saved item is no longer available.",
                                                        )
                                                        .size(10.5)
                                                        .color(colors.text_muted.to_color32()),
                                                    );
                                                }
                                            });
                                            ui.with_layout(
                                                egui::Layout::right_to_left(egui::Align::Center),
                                                |ui| {
                                                    if ui.small_button("Remove").clicked() {
                                                        remove_key = Some(key.clone());
                                                    }
                                                },
                                            );
                                        });
                                        ui.add_space(7.0);
                                        ui.separator();
                                    }
                                });
                        }

                        if let Some(error) = self.selection_error.as_deref() {
                            ui.add_space(8.0);
                            ui.colored_label(colors.error.to_color32(), error);
                        }

                        ui.add_space(10.0);
                        ui.label(
                            egui::RichText::new(
                                "Installation integrations are not implemented in this milestone.",
                            )
                            .size(10.5)
                            .color(colors.text_muted.to_color32()),
                        );
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui.button("Done").clicked() {
                                close_requested = true;
                            }
                        });
                    },
                );
            });

        self.selection_review_open = is_open && !close_requested;
        if let Some(key) = remove_key {
            self.set_program_selected(key, false);
        }
    }
}
