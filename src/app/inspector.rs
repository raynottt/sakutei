use super::*;

use crate::catalog::{CatalogSelectionKey, EntryOrigin};

impl SakuteiApp {
    pub(super) fn draw_inspector(&mut self, ui: &mut egui::Ui, screen_width: f32) {
        let colors = self.tokens();
        let width = WorkspaceLayout::for_screen_width(screen_width).inspector_width;
        let selected_id = self.selected_item_id.as_deref();
        let selected_program = selected_id.and_then(|id| {
            self.default_items
                .iter()
                .chain(self.user_items.iter())
                .find(|entry| entry.id == id)
        });
        let is_user_program =
            selected_id.is_some_and(|id| self.user_items.iter().any(|entry| entry.id == id));
        let mut open_website: Option<(String, bool)> = None;
        let mut remove_program = false;

        egui::Panel::right("sakutei_inspector")
            .resizable(false)
            .exact_size(width)
            .frame(edge_safe_panel_frame(colors))
            .show(ui, |ui| {
                glass_panel_frame(colors, egui::Margin::symmetric(16, 17), colors.accent).show(
                    ui,
                    |ui| {
                        eyebrow(ui, "INSPECTOR", colors.text_muted);
                        ui.add_space(14.0);

                        if let Some(entry) = selected_program {
                            ui.label(
                                egui::RichText::new(&entry.name)
                                    .size(18.0)
                                    .strong()
                                    .color(colors.text_primary.to_color32()),
                            );
                            ui.add_space(7.0);
                            ui.label(
                                egui::RichText::new(&entry.description)
                                    .size(12.5)
                                    .color(colors.text_secondary.to_color32()),
                            );
                            ui.add_space(13.0);
                            status_pill(
                                ui,
                                if is_user_program {
                                    "USER PROGRAM"
                                } else {
                                    "SUGGESTED"
                                },
                                if is_user_program {
                                    StatusTone::Information
                                } else {
                                    StatusTone::Neutral
                                },
                                colors,
                            );
                            if let Some(category) = entry.category_id {
                                inspector_meta_row(
                                    ui,
                                    "Category",
                                    category.display_name(),
                                    colors,
                                );
                            } else {
                                inspector_meta_row(ui, "Category", "Uncategorized", colors);
                            }
                            inspector_meta_row(ui, "Installation", "Not implemented", colors);
                            ui.add_space(16.0);
                            ui.separator();
                            ui.add_space(12.0);
                            eyebrow(ui, "SOURCE", colors.text_muted);
                            ui.add_space(7.0);
                            if let Some(website) = entry.website.as_deref() {
                                ui.label(
                                    egui::RichText::new(website)
                                        .size(10.0)
                                        .color(colors.text_secondary.to_color32()),
                                );
                                if styled_button(ui, "Open website", ButtonKind::Secondary, colors)
                                    .clicked()
                                {
                                    open_website = Some((
                                        if is_user_program {
                                            entry.id.clone()
                                        } else {
                                            website.to_owned()
                                        },
                                        is_user_program,
                                    ));
                                }
                            } else {
                                muted_text(ui, "No source supplied.", colors.text_muted);
                            }
                            ui.add_space(14.0);
                            ui.separator();
                            ui.add_space(10.0);
                            inspector_meta_row(ui, "Version", "Not tracked", colors);
                            inspector_meta_row(ui, "Compatibility", "Not assessed", colors);
                            if is_user_program {
                                ui.add_space(10.0);
                                if styled_button(
                                    ui,
                                    "Remove program",
                                    ButtonKind::Destructive,
                                    colors,
                                )
                                .clicked()
                                {
                                    remove_program = true;
                                }
                            }
                        } else {
                            let (title, description, badge) = match self.active_section {
                                WorkspaceSection::Suggested => (
                                    "Suggested",
                                    "Owner-curated programs for your Windows environment.",
                                    "CURATED PROGRAMS",
                                ),
                                WorkspaceSection::UserPrograms => (
                                    "User Programs",
                                    "Apps and tools you have added to your own collection.",
                                    "PERSONAL LIBRARY",
                                ),
                            };
                            ui.label(
                                egui::RichText::new(title)
                                    .size(17.0)
                                    .strong()
                                    .color(colors.text_primary.to_color32()),
                            );
                            ui.add_space(7.0);
                            ui.label(
                                egui::RichText::new(description)
                                    .size(12.5)
                                    .color(colors.text_secondary.to_color32()),
                            );
                            ui.add_space(14.0);
                            status_pill(ui, badge, StatusTone::Information, colors);
                            ui.add_space(17.0);
                            ui.separator();
                            ui.add_space(11.0);
                            inspector_meta_row(
                                ui,
                                "Suggested",
                                &self.default_items.len().to_string(),
                                colors,
                            );
                            inspector_meta_row(
                                ui,
                                "User Programs",
                                &self.user_items.len().to_string(),
                                colors,
                            );
                        }

                        if let Some(error) = self.add_item_error.as_deref() {
                            ui.add_space(10.0);
                            ui.colored_label(colors.error.to_color32(), error);
                        }
                    },
                );
            });

        if let Some((value, is_user_program)) = open_website {
            let url = if is_user_program {
                match self.database.catalog().get_user_program(&value) {
                    Ok(Some(entry)) => entry.website,
                    Ok(None) => {
                        self.add_item_error =
                            Some("This program no longer exists in your collection.".to_owned());
                        None
                    }
                    Err(error) => {
                        self.add_item_error =
                            Some(format!("Could not retrieve this program: {error}"));
                        None
                    }
                }
            } else {
                Some(value)
            };

            if let Some(url) = url
                && url.starts_with("https://")
            {
                ui.ctx().open_url(egui::OpenUrl::new_tab(url));
            }
        }
        if remove_program
            && let Some(id) = selected_id
            && let Some(index) = self.user_items.iter().position(|entry| entry.id == id)
        {
            let user_key = CatalogSelectionKey::new(id, EntryOrigin::UserOwned);
            let next_selection = self
                .selected_programs
                .iter()
                .filter(|key| *key != &user_key)
                .cloned()
                .collect::<Vec<_>>();
            match self
                .database
                .catalog()
                .remove_user_program_and_update_preference(
                    id,
                    CATALOG_SELECTION_PREFERENCE,
                    &next_selection,
                )
            {
                Ok(true) => {
                    self.user_items.remove(index);
                    self.selected_programs = next_selection;
                    self.selection_count_label =
                        format!("{} SELECTED", self.selected_programs.len());
                    self.selected_item_id = None;
                    self.selection_error = None;
                    self.add_item_error = None;
                    self.rebuild_catalog_search_index();
                }
                Ok(false) => {
                    self.add_item_error =
                        Some("This program was already removed from your database.".to_owned());
                }
                Err(error) => {
                    self.add_item_error = Some(format!(
                        "Could not remove this program or clear its saved selection: {error}"
                    ));
                }
            }
        }
    }
}
