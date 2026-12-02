use super::*;

impl SakuteiApp {
    pub(super) fn persist_user_items(&self) -> Result<(), String> {
        self.database
            .set_preference("library_user_entries", &self.user_items)
            .map_err(|error| format!("Could not save your collection: {error}"))
    }

    fn commit_new_item(&mut self) {
        let name = self.new_item_name.trim();
        if name.is_empty() {
            self.add_item_error = Some("Enter a name for this app or tool.".to_owned());
            return;
        }
        if name.chars().count() > 64 {
            self.add_item_error = Some("Keep the name under 64 characters.".to_owned());
            return;
        }

        let description = self.new_item_description.trim();
        let website = self.new_item_website.trim();
        let website = if website.is_empty() {
            None
        } else if website.starts_with("https://") && website.len() <= 512 {
            Some(website.to_owned())
        } else {
            self.add_item_error =
                Some("Website must be a valid HTTPS address, or left empty.".to_owned());
            return;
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

        let entry = LibraryEntry {
            id: id.clone(),
            name: name.to_owned(),
            description: if description.is_empty() {
                "Added to your personal collection.".to_owned()
            } else {
                description.chars().take(180).collect()
            },
            website,
        };
        self.user_items.push(entry);
        match self
            .database
            .set_preference("library_user_entries", &self.user_items)
        {
            Ok(()) => {
                self.active_section = WorkspaceSection::UserPrograms;
                    self.selected_item_id = Some(id);
                self.new_item_name.clear();
                self.new_item_description.clear();
                self.new_item_website.clear();
                self.add_item_error = None;
                self.add_item_dialog_open = false;
            }
            Err(error) => {
                self.user_items.pop();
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
