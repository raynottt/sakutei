use super::*;

impl SakuteiApp {
    pub(super) fn draw_navigation(&mut self, ui: &mut egui::Ui, screen_width: f32) {
        let colors = self.tokens();
        let width = WorkspaceLayout::for_screen_width(screen_width).sidebar_width;

        egui::Panel::left("sakutei_sidebar")
            .resizable(false)
            .exact_size(width)
            .frame(edge_safe_panel_frame(colors))
            .show(ui, |ui| {
                glass_panel_frame(colors, egui::Margin::symmetric(14, 16), colors.accent).show(
                    ui,
                    |ui| {
                        eyebrow(ui, "YOUR WORKSPACE", colors.text_muted);
                        ui.add_space(8.0);
                        let sections = [
                            (WorkspaceSection::Suggested, "Suggested", "✦"),
                            (WorkspaceSection::UserPrograms, "User Programs", "＋"),
                        ];
                        for (section, label, glyph) in sections {
                            if section_nav_item(
                                ui,
                                label,
                                glyph,
                                self.active_section == section,
                                colors,
                            )
                            .clicked()
                            {
                                self.set_section(section);
                            }
                        }
                        ui.with_layout(Layout::bottom_up(Align::Min), |ui| {
                            ui.separator();
                            ui.add_space(7.0);
                            muted_text(ui, "A PERSONAL DESKTOP ATELIER", colors.text_muted);
                            ui.add_space(4.0);
                            eyebrow(ui, "SAKUTEI  /  LIBRARY", colors.accent);
                        });
                    },
                );
            });
    }

    pub(super) fn set_section(&mut self, section: WorkspaceSection) {
        if self.active_section != section {
            self.active_section = section;
            self.selected_item_id = None;
            if section == WorkspaceSection::Suggested
                && self.category_filter == crate::catalog::CategoryFilter::Uncategorized
            {
                self.category_filter = crate::catalog::CategoryFilter::All;
            }
            self.refresh_visible_entries();
            self.add_item_error = None;
        }
    }
}
