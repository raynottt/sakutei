use eframe::egui::{self, Align, Layout, Stroke};

use crate::{
    db::Database,
    theme::{self, THEMES, ThemeDefinition, ThemeId, ThemeTokens},
    ui::{
        ButtonKind, StatusTone, body_text, brand_mark, cached_text, card_frame, eyebrow,
        information_row, muted_text, navigation_item, section_title, status_pill, styled_button,
    },
};

const NAVIGATION_ITEMS: [&str; 8] = [
    "Desktop Environment",
    "Dynamic Island",
    "Taskbar & Windows Tweaks",
    "Widgets",
    "Explorer & Context Menu",
    "Appearance",
    "Ambient Lighting",
    "Visual Resources",
];

const TYPEFACE_NOTE: &str = "System interface fonts with Windows Japanese fallback.";

pub struct SakuteiApp {
    database: Database,
    theme_id: ThemeId,
    design_preview: bool,
    search_query: String,
    preview_input: String,
    preview_feedback: &'static str,
    preview_search: String,
    navigation_expanded: bool,
    inspector_expanded: bool,
    theme_save_failed: bool,
}

impl SakuteiApp {
    pub fn new(
        creation_context: &eframe::CreationContext<'_>,
        database: Database,
        active_theme: &'static ThemeDefinition,
        design_preview: bool,
    ) -> Self {
        active_theme.apply(&creation_context.egui_ctx);

        Self {
            database,
            theme_id: active_theme.id,
            design_preview,
            search_query: String::new(),
            preview_input: String::new(),
            preview_feedback: "No preview interaction yet.",
            preview_search: String::new(),
            navigation_expanded: false,
            inspector_expanded: false,
            theme_save_failed: false,
        }
    }

    fn theme(&self) -> &'static ThemeDefinition {
        theme::theme_by_id(self.theme_id)
    }

    fn tokens(&self) -> ThemeTokens {
        self.theme().colors
    }

    fn select_theme(&mut self, id: ThemeId, context: &egui::Context) {
        if self.theme_id == id {
            return;
        }

        self.theme_id = id;
        self.theme().apply(context);
        self.theme_save_failed = self
            .database
            .set_preference("theme", &id.storage_key())
            .is_err();
    }

    fn draw_header(&mut self, ui: &mut egui::Ui, context: &egui::Context, screen_width: f32) {
        let colors = self.tokens();
        let active_theme = self.theme();
        let mut selected_theme = None;

        egui::Panel::top("sakutei_header")
            .resizable(false)
            .frame(
                egui::Frame::new()
                    .fill(colors.surface.to_color32())
                    .stroke(Stroke::new(1.0, colors.border_subtle.to_color32()))
                    .inner_margin(egui::Margin::symmetric(18, 10)),
            )
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    brand_mark(ui, colors.accent);
                    ui.vertical(|ui| {
                        ui.horizontal(|ui| {
                            ui.label(cached_text("SAKUTEI", 15.0, colors.text_primary, true));
                            ui.label(cached_text("作庭", 12.0, colors.accent_hover, false));
                        });
                        ui.label(cached_text(
                            "Create your own digital landscape.",
                            9.5,
                            colors.text_muted,
                            false,
                        ));
                    });

                    ui.add_space(12.0);
                    ui.separator();
                    ui.add_space(6.0);

                    if screen_width < 1024.0
                        && ui
                            .add(
                                egui::Button::new("CATEGORIES")
                                    .corner_radius(egui::CornerRadius::same(5)),
                            )
                            .clicked()
                    {
                        self.navigation_expanded = !self.navigation_expanded;
                    }

                    if screen_width < 1160.0
                        && ui
                            .add(
                                egui::Button::new("DETAILS")
                                    .corner_radius(egui::CornerRadius::same(5)),
                            )
                            .clicked()
                    {
                        self.inspector_expanded = !self.inspector_expanded;
                    }

                    let search_width = if screen_width >= 1280.0 {
                        300.0
                    } else if screen_width >= 1024.0 {
                        220.0
                    } else {
                        148.0
                    };
                    ui.add_sized(
                        [search_width, 32.0],
                        egui::TextEdit::singleline(&mut self.search_query)
                            .hint_text(cached_text(
                                "Search catalog",
                                10.5,
                                colors.text_muted,
                                false,
                            ))
                            .margin(egui::Margin::symmetric(9, 5)),
                    );

                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if self.design_preview {
                            status_pill(ui, "DESIGN PREVIEW", StatusTone::Information, colors);
                        }

                        ui.menu_button(
                            cached_text(active_theme.name, 11.5, colors.text_primary, true),
                            |ui| {
                                eyebrow(ui, "APPLICATION THEME", colors.text_muted);
                                ui.add_space(6.0);
                                for candidate in THEMES {
                                    ui.horizontal(|ui| {
                                        if ui
                                            .selectable_label(
                                                self.theme_id == candidate.id,
                                                cached_text(
                                                    candidate.name,
                                                    11.5,
                                                    colors.text_primary,
                                                    false,
                                                ),
                                            )
                                            .clicked()
                                        {
                                            selected_theme = Some(candidate.id);
                                        }
                                        muted_text(ui, candidate.japanese, colors.text_muted);
                                    });
                                }
                            },
                        );
                        muted_text(ui, active_theme.japanese, colors.text_muted);
                    });
                });
            });

        if let Some(id) = selected_theme {
            self.select_theme(id, context);
        }
    }

    fn draw_navigation(&self, ui: &mut egui::Ui, screen_width: f32) {
        let colors = self.tokens();
        let width = if screen_width >= 1280.0 { 194.0 } else { 172.0 };

        egui::Panel::left("sakutei_navigation")
            .resizable(false)
            .exact_size(width)
            .frame(
                egui::Frame::new()
                    .fill(colors.surface.to_color32())
                    .stroke(Stroke::new(1.0, colors.border_subtle.to_color32()))
                    .inner_margin(egui::Margin::symmetric(12, 16)),
            )
            .show(ui, |ui| {
                eyebrow(ui, "WORKSPACE", colors.text_muted);
                ui.add_space(9.0);
                navigation_item(ui, "All", true, colors);

                ui.add_space(22.0);
                eyebrow(ui, "CATEGORIES", colors.text_muted);
                ui.add_space(8.0);

                for (index, label) in NAVIGATION_ITEMS.iter().enumerate() {
                    ui.horizontal(|ui| {
                        let marker = if index == 5 { "◇" } else { "·" };
                        ui.label(cached_text(
                            marker,
                            14.0,
                            if index == 5 {
                                colors.accent
                            } else {
                                colors.text_muted
                            },
                            false,
                        ));
                        ui.label(cached_text(*label, 10.5, colors.text_secondary, false));
                    });
                    ui.add_space(9.0);
                }

                ui.with_layout(Layout::bottom_up(Align::Min), |ui| {
                    ui.separator();
                    muted_text(
                        ui,
                        "Catalog navigation is staged for the next milestone.",
                        colors.text_muted,
                    );
                    ui.add_space(5.0);
                    eyebrow(ui, "SAKUTEI / 03", colors.accent);
                });
            });
    }

    fn draw_inspector(&self, ui: &mut egui::Ui, screen_width: f32) {
        let colors = self.tokens();
        let width = if screen_width >= 1280.0 { 286.0 } else { 218.0 };

        egui::Panel::right("sakutei_inspector")
            .resizable(false)
            .exact_size(width)
            .frame(
                egui::Frame::new()
                    .fill(colors.surface.to_color32())
                    .stroke(Stroke::new(1.0, colors.border_subtle.to_color32()))
                    .inner_margin(egui::Margin::symmetric(15, 16)),
            )
            .show(ui, |ui| {
                eyebrow(ui, "INSPECTOR", colors.text_muted);
                ui.add_space(17.0);
                section_title(ui, "Nothing selected", colors.text_primary);
                ui.add_space(6.0);
                body_text(
                    ui,
                    "Choose a catalog item to inspect its details, source and compatibility.",
                    colors.text_secondary,
                );

                ui.add_space(18.0);
                status_pill(ui, "EMPTY SELECTION", StatusTone::Neutral, colors);
                ui.add_space(19.0);
                ui.separator();
                ui.add_space(12.0);
                eyebrow(ui, "ITEM DETAILS", colors.text_muted);
                ui.add_space(11.0);
                information_row(ui, "Category", "—", colors);
                information_row(ui, "Source", "—", colors);
                information_row(ui, "Version", "—", colors);
                information_row(ui, "Compatibility", "Unverified", colors);

                ui.add_space(10.0);
                muted_text(
                    ui,
                    "No catalog entries are loaded in this milestone.",
                    colors.text_muted,
                );
            });
    }

    fn draw_status_bar(&self, ui: &mut egui::Ui) {
        let colors = self.tokens();

        egui::Panel::bottom("sakutei_operation_bar")
            .resizable(false)
            .frame(
                egui::Frame::new()
                    .fill(colors.surface.to_color32())
                    .stroke(Stroke::new(1.0, colors.border_subtle.to_color32()))
                    .inner_margin(egui::Margin::symmetric(18, 8)),
            )
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    status_pill(ui, "0 SELECTED", StatusTone::Neutral, colors);
                    ui.add_space(4.0);
                    ui.label(cached_text(
                        "No operations queued",
                        10.5,
                        colors.text_secondary,
                        false,
                    ));

                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        let _ = styled_button(ui, "Review selection", ButtonKind::Disabled, colors);
                        if self.theme_save_failed {
                            status_pill(ui, "THEME NOT SAVED", StatusTone::Error, colors);
                        } else {
                            muted_text(ui, "QUEUE / IDLE", colors.text_muted);
                        }
                    });
                });
            });
    }

    fn draw_workspace(&mut self, ui: &mut egui::Ui) {
        let colors = self.tokens();

        egui::CentralPanel::default()
            .frame(
                egui::Frame::new()
                    .fill(colors.background.to_color32())
                    .inner_margin(egui::Margin::symmetric(24, 20)),
            )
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

    fn draw_home(&self, ui: &mut egui::Ui) {
        let colors = self.tokens();

        ui.horizontal(|ui| {
            eyebrow(ui, "STAGE 03  /  VISUAL SYSTEM", colors.accent);
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                muted_text(ui, self.theme().name, colors.text_muted);
            });
        });

        ui.add_space(16.0);
        ui.label(cached_text(
            "Your desktop, composed with intention.",
            25.0,
            colors.text_primary,
            true,
        ));
        ui.add_space(6.0);
        body_text(
            ui,
            "A native workspace for shaping a personal Windows environment.",
            colors.text_secondary,
        );

        ui.add_space(22.0);
        self.draw_landscape_surface(ui);

        ui.add_space(17.0);
        ui.columns(3, |columns| {
            self.draw_principle_card(
                &mut columns[0],
                "01",
                "Discover",
                "Explore a considered set of desktop tools and visual resources.",
            );
            self.draw_principle_card(
                &mut columns[1],
                "02",
                "Choose",
                "Keep every selection explicit and under your control.",
            );
            self.draw_principle_card(
                &mut columns[2],
                "03",
                "Compose",
                "Build a desktop that feels coherent, useful and personal.",
            );
        });

        ui.add_space(14.0);
        muted_text(
            ui,
            "Catalog content and installation operations are intentionally not part of this stage.",
            colors.text_muted,
        );
    }

    fn draw_landscape_surface(&self, ui: &mut egui::Ui) {
        let colors = self.tokens();
        let width = ui.available_width().max(260.0);
        let (rect, _) = ui.allocate_exact_size(egui::vec2(width, 194.0), egui::Sense::hover());
        let painter = ui.painter_at(rect);
        let radius = egui::CornerRadius::same(9);

        painter.rect_filled(rect, radius, colors.card_background.to_color32());
        painter.rect_stroke(
            rect,
            radius,
            Stroke::new(1.0, colors.border.to_color32()),
            egui::StrokeKind::Inside,
        );

        let left = rect.left() + 22.0;
        let top = rect.top() + 22.0;
        painter.text(
            egui::pos2(left, top),
            egui::Align2::LEFT_TOP,
            "A PERSONAL LANDSCAPE",
            egui::FontId::proportional(9.5),
            colors.text_muted.to_color32(),
        );
        painter.text(
            egui::pos2(left, top + 31.0),
            egui::Align2::LEFT_TOP,
            "Make room for what matters.",
            egui::FontId::proportional(18.0),
            colors.text_primary.to_color32(),
        );
        painter.text(
            egui::pos2(left, top + 59.0),
            egui::Align2::LEFT_TOP,
            "Discover  /  Select  /  Arrange",
            egui::FontId::proportional(10.5),
            colors.text_secondary.to_color32(),
        );
        painter.text(
            egui::pos2(left, rect.bottom() - 22.0),
            egui::Align2::LEFT_BOTTOM,
            "SAKUTEI  —  作庭",
            egui::FontId::proportional(9.0),
            colors.accent.to_color32(),
        );

        let origin = egui::pos2(rect.right() - 196.0, rect.top() + 18.0);
        let path_color = colors.border_strong.to_color32();
        let path = [
            origin + egui::vec2(15.0, 128.0),
            origin + egui::vec2(52.0, 100.0),
            origin + egui::vec2(84.0, 111.0),
            origin + egui::vec2(116.0, 69.0),
            origin + egui::vec2(163.0, 42.0),
        ];
        for segment in path.windows(2) {
            painter.line_segment([segment[0], segment[1]], Stroke::new(1.4, path_color));
        }

        painter.circle_filled(
            origin + egui::vec2(51.0, 100.0),
            7.0,
            colors.accent.to_color32(),
        );
        painter.circle_filled(
            origin + egui::vec2(116.0, 69.0),
            5.0,
            colors.accent_hover.to_color32(),
        );
        painter.circle_stroke(
            origin + egui::vec2(163.0, 42.0),
            12.0,
            Stroke::new(1.3, colors.focus_ring.to_color32()),
        );
        painter.circle_filled(
            origin + egui::vec2(84.0, 111.0),
            3.0,
            colors.text_secondary.to_color32(),
        );

        painter.line_segment(
            [
                origin + egui::vec2(10.0, 147.0),
                origin + egui::vec2(177.0, 147.0),
            ],
            Stroke::new(1.0, colors.border_subtle.to_color32()),
        );
    }

    fn draw_principle_card(
        &self,
        ui: &mut egui::Ui,
        number: &str,
        title: &str,
        description: &'static str,
    ) {
        let colors = self.tokens();
        ui.set_min_width(ui.available_width());
        ui.set_min_height(110.0);

        card_frame(colors, 11, colors.surface).show(ui, |ui| {
            eyebrow(ui, number, colors.accent);
            ui.add_space(5.0);
            section_title(ui, title, colors.text_primary);
            ui.add_space(3.0);
            muted_text(ui, description, colors.text_secondary);
        });
    }


    fn draw_theme_gallery(&self, ui: &mut egui::Ui) {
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

    fn draw_design_preview(&mut self, ui: &mut egui::Ui) {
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
                egui::TextEdit::singleline(&mut self.search_query)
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
            card_frame(colors, 11, colors.selection)
                .stroke(Stroke::new(1.0, colors.accent.to_color32()))
                .show(&mut columns[1], |ui| {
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

impl eframe::App for SakuteiApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let screen_width = ui.max_rect().width();
        let context = ui.ctx().clone();

        let show_navigation = screen_width >= 1024.0 || self.navigation_expanded;
        let show_inspector = screen_width >= 1160.0 || self.inspector_expanded;

        self.draw_header(ui, &context, screen_width);
        self.draw_status_bar(ui);

        if show_navigation {
            self.draw_navigation(ui, screen_width);
        }
        if show_inspector {
            self.draw_inspector(ui, screen_width);
        }

        self.draw_workspace(ui);
    }
}
