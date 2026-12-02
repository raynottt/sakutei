use super::*;

use crate::catalog::{CatalogEntry, CategoryFilter, CategoryId};

impl SakuteiApp {
    fn commit_new_item(&mut self) {
        let name = self.new_item_name.trim();
        let description = self.new_item_description.trim();
        let website = self.new_item_website.trim();

        let website = if website.is_empty() {
            None
        } else {
            Some(website.to_owned())
        };

        let slug = name
            .chars()
            .filter(|character| character.is_ascii_alphanumeric())
            .collect::<String>()
            .to_ascii_lowercase();
        let base_id = if slug.is_empty() {
            "user-item".to_owned()
        } else {
            format!("user-{slug}")
        };
        let mut id = base_id.clone();
        let mut suffix = 2;
        while self
            .default_items
            .iter()
            .chain(self.user_items.iter())
            .any(|entry| entry.id == id)
        {
            id = format!("{base_id}-{suffix}");
            suffix += 1;
        }

        let entry = CatalogEntry::user_owned(
            id.clone(),
            name.to_owned(),
            if description.is_empty() {
                "Added to your personal collection.".to_owned()
            } else {
                description.chars().take(180).collect()
            },
            website,
            self.new_item_category,
        );
        if let Err(error) = crate::catalog::validation::validate_entry(&entry) {
            self.add_item_error = Some(error.to_string());
            return;
        }

        match self.database.catalog().add_user_program(&entry) {
            Ok(()) => {
                self.user_items.push(entry);
                self.active_section = WorkspaceSection::UserPrograms;
                self.selected_item_id = Some(id);
                self.search_query.clear();
                self.normalized_search_query.clear();
                self.category_filter = self
                    .new_item_category
                    .map(CategoryFilter::Category)
                    .unwrap_or(CategoryFilter::All);
                self.rebuild_catalog_search_index();
                self.new_item_name.clear();
                self.new_item_description.clear();
                self.new_item_website.clear();
                self.new_item_category = None;
                self.add_item_error = None;
                self.add_item_dialog_open = false;
            }
            Err(error) => {
                self.add_item_error = Some(format!("Could not save this item: {error}"));
            }
        }
    }

    pub(super) fn draw_add_item_dialog(&mut self, context: &egui::Context) {
        if !self.add_item_dialog_open {
            return;
        }

        let colors = self.tokens();
        let mut is_open = self.add_item_dialog_open;
        let mut save_requested = false;
        let mut cancel_requested = false;

        egui::Window::new("Add to your collection")
            .id(egui::Id::unique("sakutei_add_library_item"))
            .collapsible(false)
            .resizable(false)
            .open(&mut is_open)
            .show(context, |ui| {
                ui.set_min_width(350.0);
                ui.label("Keep a useful app or tool close at hand.");
                ui.add_space(10.0);
                ui.label(egui::RichText::new("NAME").size(9.5).strong());
                ui.add(
                    egui::TextEdit::singleline(&mut self.new_item_name)
                        .hint_text("App or tool name")
                        .desired_width(f32::INFINITY),
                );
                ui.add_space(7.0);
                ui.label(egui::RichText::new("DESCRIPTION").size(9.5).strong());
                ui.add(
                    egui::TextEdit::multiline(&mut self.new_item_description)
                        .hint_text("What do you use it for? (optional)")
                        .desired_rows(2)
                        .desired_width(f32::INFINITY),
                );
                ui.add_space(7.0);
                ui.label(egui::RichText::new("WEBSITE").size(9.5).strong());
                ui.add(
                    egui::TextEdit::singleline(&mut self.new_item_website)
                        .hint_text("https://… (optional)")
                        .desired_width(f32::INFINITY),
                );
                ui.add_space(7.0);
                ui.label(egui::RichText::new("CATEGORY").size(9.5).strong());
                egui::ComboBox::from_id_salt("sakutei-new-program-category")
                    .selected_text(
                        self.new_item_category
                            .map(CategoryId::display_name)
                            .unwrap_or("Uncategorized"),
                    )
                    .width(f32::INFINITY)
                    .show_ui(ui, |ui| {
                        ui.selectable_value(
                            &mut self.new_item_category,
                            None,
                            "Uncategorized",
                        );
                        for category in CategoryId::ALL {
                            ui.selectable_value(
                                &mut self.new_item_category,
                                Some(category),
                                category.display_name(),
                            );
                        }
                    });
                if let Some(error) = self.add_item_error.as_ref() {
                    ui.add_space(6.0);
                    ui.colored_label(colors.error.to_color32(), error);
                }
                ui.add_space(11.0);
                ui.horizontal(|ui| {
                    if ui.button("Add item").clicked() {
                        save_requested = true;
                    }
                    if ui.button("Cancel").clicked() {
                        cancel_requested = true;
                    }
                });
            });

        if cancel_requested {
            is_open = false;
        }
        self.add_item_dialog_open = is_open;
        if save_requested {
            self.commit_new_item();
        }
    }
}
