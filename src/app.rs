use eframe::egui::{self, Align, Layout, Stroke};
use egui_prismglass::{
    BackdropScene, GlassSurfaceTokens, PrismTheme, SurfaceStyle, paint_prism_backdrop_ui,
};

use crate::{
    db::Database,
    theme::{self, THEMES, ThemeDefinition, ThemeId, ThemeTokens},
    ui::{
        ButtonKind, StatusTone, body_text, brand_mark, cached_text, card_frame, eyebrow,
        glass_color, glass_panel_frame, information_row, muted_text, navigation_item,
        section_title, status_pill, styled_button,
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
    selected_category: Option<usize>,
    inspector_expanded: bool,
    theme_save_failed: bool,
}

impl SakuteiApp {
    pub fn new(
        creation_context: &eframe::CreationContext<'_>,
        database: Database,
        active_theme: &'static ThemeDefinition,
        design_preview: bool,
    ) -> Result<Self, String> {
        active_theme.apply(&creation_context.egui_ctx);
        let render_state = creation_context
            .wgpu_render_state
            .as_ref()
            .ok_or_else(|| "SAKUTEI requires the WGPU renderer for native Liquid Glass optics.".to_owned())?;
        egui_prismglass::blur_wgpu::install(&creation_context.egui_ctx, render_state);
        apply_prism_theme(&creation_context.egui_ctx, active_theme);

        Ok(Self {
            database,
            theme_id: active_theme.id,
            design_preview,
            search_query: String::new(),
            preview_input: String::new(),
            preview_feedback: "No preview interaction yet.",
            preview_search: String::new(),
            navigation_expanded: false,
            selected_category: None,
            inspector_expanded: false,
            theme_save_failed: false,
        })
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
        apply_prism_theme(context, self.theme());
        self.theme_save_failed = self
            .database
            .set_preference("theme", &id.storage_key())
            .is_err();
    }

    fn draw_header(&mut self, ui: &mut egui::Ui, context: &egui::Context, screen_width: f32) {
        let colors = self.tokens();
        let active_theme = self.theme();
        let mut selected_theme = self.theme_id;

        egui::Panel::top("sakutei_header")
            .resizable(false)
            .frame(egui::Frame::NONE)
            .show(ui, |ui| {
                glass_panel_frame(colors, egui::Margin::symmetric(18, 10), colors.surface).show(
                    ui,
                    |ui| {
                        ui.horizontal(|ui| {
                            brand_mark(ui, colors.accent);
                            ui.vertical(|ui| {
                                ui.horizontal(|ui| {
                                    ui.label(cached_text(
                                        "SAKUTEI",
                                        15.0,
                                        colors.text_primary,
                                        true,
                                    ));
                                    ui.label(cached_text("作庭", 12.0, colors.accent_hover, false));
                                });
                                ui.label(cached_text(
                                    "A PERSONAL DESKTOP ATELIER",
                                    9.0,
                                    colors.text_muted,
                                    true,
                                ));
                            });

                            ui.add_space(12.0);
                            ui.separator();
                            ui.add_space(6.0);

                            if screen_width < 1024.0
                                && ui
                                    .add_sized(
                                        [88.0, 34.0],
                                        egui::Button::new("CATEGORIES")
                                            .corner_radius(egui::CornerRadius::same(8)),
                                    )
                                    .clicked()
                            {
                                self.navigation_expanded = !self.navigation_expanded;
                            }

                            if screen_width < 1160.0
                                && ui
                                    .add_sized(
                                        [72.0, 34.0],
                                        egui::Button::new("DETAILS")
                                            .corner_radius(egui::CornerRadius::same(8)),
                                    )
                                    .clicked()
                            {
                                self.inspector_expanded = !self.inspector_expanded;
                            }

                            let search_width = if screen_width >= 1280.0 {
                                250.0
                            } else if screen_width >= 1024.0 {
                                180.0
                            } else {
                                112.0
                            };
                            ui.add_sized(
                                [search_width, 36.0],
                                egui::TextEdit::singleline(&mut self.search_query)
                                    .hint_text(cached_text(
                                        "Search SAKUTEI",
                                        10.5,
                                        colors.text_muted,
                                        false,
                                    ))
                                    .margin(egui::Margin::symmetric(10, 6)),
                            );

                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                if self.design_preview {
                                    status_pill(
                                        ui,
                                        "DESIGN PREVIEW",
                                        StatusTone::Information,
                                        colors,
                                    );
                                    ui.add_space(8.0);
                                }

                                ui.horizontal(|ui| {
                                    eyebrow(ui, "THEME", colors.text_muted);
                                    egui::ComboBox::from_id_salt("sakutei-theme-selector")
                                        .selected_text(format!(
                                            "{}  {}",
                                            active_theme.name, active_theme.japanese
                                        ))
                                        .width(if screen_width >= 1280.0 {
                                            154.0
                                        } else {
                                            126.0
                                        })
                                        .show_ui(ui, |ui| {
                                            ui.set_min_width(184.0);
                                            for candidate in THEMES {
                                                ui.selectable_value(
                                                    &mut selected_theme,
                                                    candidate.id,
                                                    format!(
                                                        "{}    {}",
                                                        candidate.name, candidate.japanese
                                                    ),
                                                );
                                            }
                                        });
                                });
                            });
                        });
                    },
                );
            });

        if selected_theme != self.theme_id {
            self.select_theme(selected_theme, context);
        }
    }

    fn draw_navigation(&mut self, ui: &mut egui::Ui, screen_width: f32) {
        let colors = self.tokens();
        let width = if screen_width >= 1280.0 { 194.0 } else { 172.0 };

        egui::Panel::left("sakutei_navigation")
            .resizable(false)
            .exact_size(width)
            .frame(egui::Frame::NONE)
            .show(ui, |ui| {
                glass_panel_frame(colors, egui::Margin::symmetric(12, 16), colors.surface).show(
                    ui,
                    |ui| {
                        eyebrow(ui, "WORKSPACE", colors.text_muted);
                        ui.add_space(9.0);
                        if navigation_item(ui, "All", self.selected_category.is_none(), colors)
                            .clicked()
                        {
                            self.selected_category = None;
                        }

                        ui.add_space(22.0);
                        eyebrow(ui, "CATEGORIES", colors.text_muted);
                        ui.add_space(8.0);

                        for (index, label) in NAVIGATION_ITEMS.iter().enumerate() {
                            if navigation_item(
                                ui,
                                label,
                                self.selected_category == Some(index),
                                colors,
                            )
                            .clicked()
                            {
                                self.selected_category = Some(index);
                            }
                            ui.add_space(5.0);
                        }

                        ui.with_layout(Layout::bottom_up(Align::Min), |ui| {
                            ui.separator();
                            muted_text(
                                ui,
                                "A considered space for your desktop.",
                                colors.text_muted,
                            );
                            ui.add_space(5.0);
                            eyebrow(ui, "SAKUTEI / 03", colors.accent);
                        });
                    },
                );
            });
    }

    fn draw_inspector(&self, ui: &mut egui::Ui, screen_width: f32) {
        let colors = self.tokens();
        let width = if screen_width >= 1280.0 { 286.0 } else { 218.0 };

        egui::Panel::right("sakutei_inspector")
            .resizable(false)
            .exact_size(width)
            .frame(egui::Frame::NONE)
            .show(ui, |ui| {
                glass_panel_frame(colors, egui::Margin::symmetric(15, 16), colors.surface).show(ui, |ui| {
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
            });
    }

    fn draw_status_bar(&self, ui: &mut egui::Ui) {
        let colors = self.tokens();

        egui::Panel::bottom("sakutei_operation_bar")
            .resizable(false)
            .frame(egui::Frame::NONE)
            .show(ui, |ui| {
                glass_panel_frame(colors, egui::Margin::symmetric(18, 8), colors.surface).show(
                    ui,
                    |ui| {
                        ui.horizontal(|ui| {
                            status_pill(ui, "0 SELECTED", StatusTone::Neutral, colors);
                            ui.add_space(7.0);
                            ui.label(cached_text(
                                "No operations queued",
                                10.5,
                                colors.text_secondary,
                                false,
                            ));

                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                let _ = styled_button(
                                    ui,
                                    "Review selection",
                                    ButtonKind::Disabled,
                                    colors,
                                );
                                if self.theme_save_failed {
                                    status_pill(ui, "THEME NOT SAVED", StatusTone::Error, colors);
                                } else {
                                    muted_text(ui, "LOCAL WORKSPACE  /  READY", colors.text_muted);
                                }
                            });
                        });
                    },
                );
            });
    }

    fn draw_workspace(&mut self, ui: &mut egui::Ui) {
        let colors = self.tokens();

        egui::CentralPanel::default()
            .frame(
                egui::Frame::NONE
                    .inner_margin(egui::Margin::symmetric(32, 28)),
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
            28.0,
            colors.text_primary,
            true,
        ));
        ui.add_space(6.0);
        body_text(
            ui,
            "A native workspace for shaping a personal Windows environment.",
            colors.text_secondary,
        );

        ui.add_space(26.0);
        self.draw_landscape_surface(ui);

        ui.add_space(20.0);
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
        let (rect, _) = ui.allocate_exact_size(egui::vec2(width, 238.0), egui::Sense::hover());
        let painter = ui.painter_at(rect);
        let radius = egui::CornerRadius::same(24);

        // The hero is a standard content surface. Liquid Glass is reserved for floating
        // navigation and controls above the content layer.
        painter.rect_filled(
            rect.translate(egui::vec2(0.0, 7.0)),
            radius,
            egui::Color32::from_rgba_unmultiplied(0, 0, 0, 30),
        );
        painter.rect_filled(rect, radius, glass_color(colors.background_secondary, 238));
        painter.rect_stroke(
            rect,
            radius,
            Stroke::new(1.0, glass_color(colors.border_subtle, 92)),
            egui::StrokeKind::Inside,
        );

        let left = rect.left() + 32.0;
        let top = rect.top() + 34.0;
        painter.text(
            egui::pos2(left, top),
            egui::Align2::LEFT_TOP,
            "SAKUTEI  /  THE DESKTOP ATELIER",
            egui::FontId::proportional(10.0),
            colors.accent_hover.to_color32(),
        );
        painter.text(
            egui::pos2(left, top + 39.0),
            egui::Align2::LEFT_TOP,
            "Make room for what matters.",
            egui::FontId::proportional(25.0),
            colors.text_primary.to_color32(),
        );
        painter.text(
            egui::pos2(left, top + 78.0),
            egui::Align2::LEFT_TOP,
            "A quieter canvas. A more personal Windows.",
            egui::FontId::proportional(13.0),
            colors.text_secondary.to_color32(),
        );
        painter.text(
            egui::pos2(left, rect.bottom() - 30.0),
            egui::Align2::LEFT_BOTTOM,
            "DISCOVER     /     COMPOSE     /     REFINE",
            egui::FontId::proportional(9.5),
            colors.text_muted.to_color32(),
        );

        // Soft, layered light without the old stack of bevel boxes and borders.
        let origin = egui::pos2(rect.right() - 170.0, rect.center().y + 3.0);
        for (glow_radius, alpha) in [(112.0, 3), (88.0, 5), (66.0, 8), (48.0, 12), (32.0, 17)] {
            painter.circle_filled(origin, glow_radius, glass_color(colors.accent, alpha));
        }
        for (ring, alpha) in [(82.0, 22), (67.0, 28), (48.0, 42)] {
            painter.circle_stroke(
                origin,
                ring,
                Stroke::new(1.0, glass_color(colors.accent_hover, alpha)),
            );
        }
        painter.circle_filled(origin, 31.0, glass_color(colors.surface_elevated, 176));
        painter.circle_stroke(
            origin,
            31.0,
            Stroke::new(1.0, glass_color(colors.text_primary, 96)),
        );
        painter.circle_stroke(
            origin,
            25.0,
            Stroke::new(1.0, glass_color(colors.accent_hover, 118)),
        );
        painter.circle_filled(
            origin + egui::vec2(-10.0, -11.0),
            6.0,
            egui::Color32::from_rgba_unmultiplied(255, 255, 255, 148),
        );
        painter.circle_filled(
            origin + egui::vec2(12.0, 10.0),
            3.0,
            glass_color(colors.accent_hover, 190),
        );

        let orbit = [
            origin + egui::vec2(-82.0, 16.0),
            origin + egui::vec2(-55.0, -28.0),
            origin + egui::vec2(-8.0, -43.0),
            origin + egui::vec2(48.0, -20.0),
            origin + egui::vec2(78.0, 18.0),
        ];
        for segment in orbit.windows(2) {
            painter.line_segment(
                [segment[0], segment[1]],
                Stroke::new(1.0, glass_color(colors.focus_ring, 36)),
            );
        }
        painter.circle_filled(orbit[1], 3.5, glass_color(colors.accent_hover, 172));
        painter.circle_filled(orbit[3], 3.0, glass_color(colors.text_primary, 138));

        painter.text(
            egui::pos2(rect.right() - 30.0, rect.top() + 28.0),
            egui::Align2::RIGHT_TOP,
            format!("{}  /  ACTIVE THEME", self.theme().name),
            egui::FontId::proportional(9.0),
            colors.text_muted.to_color32(),
        );
    }

    fn draw_principle_card(
        &self,
        ui: &mut egui::Ui,
        number: &'static str,
        title: &'static str,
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

fn liquid_surface(
    mut surface: GlassSurfaceTokens,
    accent: egui::Color32,
    is_dark: bool,
    blur_radius: f32,
    refraction: f32,
    dispersion: f32,
    corner_radius: f32,
    floating: bool,
) -> GlassSurfaceTokens {
    let accent_glow = egui::Color32::from_rgba_unmultiplied(
        accent.r(),
        accent.g(),
        accent.b(),
        if is_dark { 74 } else { 60 },
    );

    surface.tint = if is_dark {
        egui::Color32::from_rgba_unmultiplied(174, 190, 218, 40)
    } else {
        egui::Color32::from_rgba_unmultiplied(255, 255, 255, 104)
    };
    surface.gradient_top = if is_dark {
        egui::Color32::from_rgba_unmultiplied(255, 255, 255, 52)
    } else {
        egui::Color32::from_rgba_unmultiplied(255, 255, 255, 196)
    };
    surface.gradient_bottom = if is_dark {
        egui::Color32::from_rgba_unmultiplied(116, 135, 176, 22)
    } else {
        egui::Color32::from_rgba_unmultiplied(226, 234, 248, 78)
    };
    surface.border = if is_dark {
        egui::Color32::from_rgba_unmultiplied(255, 255, 255, 44)
    } else {
        egui::Color32::from_rgba_unmultiplied(45, 55, 76, 38)
    };
    surface.specular_top = if is_dark {
        egui::Color32::from_rgba_unmultiplied(255, 255, 255, 142)
    } else {
        egui::Color32::from_rgba_unmultiplied(255, 255, 255, 218)
    };
    surface.specular_accent = accent_glow;
    surface.inner_glow = if is_dark {
        egui::Color32::from_rgba_unmultiplied(255, 255, 255, 24)
    } else {
        egui::Color32::from_rgba_unmultiplied(255, 255, 255, 104)
    };
    surface.corner_radius = corner_radius;
    surface.blur_radius = blur_radius;
    surface.border_width = 0.75;
    surface.prism_intensity = if floating { 0.24 } else { 0.16 };
    surface.vibrancy = 1.16;
    surface.refraction_strength = refraction;
    surface.chromatic_dispersion = dispersion;
    surface.grain_intensity = 0.006;
    surface.blur_tint_alpha = if is_dark { 0.50 } else { 0.58 };
    surface.shadow = if floating {
        egui::Shadow {
            offset: [0, 12],
            blur: 30,
            spread: 0,
            color: egui::Color32::from_rgba_unmultiplied(
                0, 0, 0, if is_dark { 84 } else { 28 },
            ),
        }
    } else {
        egui::Shadow {
            offset: [0, 6],
            blur: 20,
            spread: 0,
            color: egui::Color32::from_rgba_unmultiplied(
                0, 0, 0, if is_dark { 52 } else { 18 },
            ),
        }
    };
    surface.contact_shadow = if floating {
        egui::Shadow {
            offset: [0, 2],
            blur: 7,
            spread: 0,
            color: egui::Color32::from_rgba_unmultiplied(
                0, 0, 0, if is_dark { 72 } else { 18 },
            ),
        }
    } else {
        egui::Shadow::NONE
    };
    surface
}

fn apply_prism_theme(context: &egui::Context, definition: &ThemeDefinition) {
    let is_dark = definition.mode == theme::ThemeMode::Dark;
    let mut prism = if is_dark {
        PrismTheme::onyx()
    } else {
        PrismTheme::frost()
    };
    let colors = definition.colors;
    let accent = colors.accent.to_color32();

    prism.name = definition.name.to_owned();
    prism.surface_style = SurfaceStyle::Glass;
    prism.backdrop_scene = BackdropScene::LiquidPrism;
    prism.palette.canvas = if is_dark {
        egui::Color32::from_rgb(9, 11, 17)
    } else {
        egui::Color32::from_rgb(244, 245, 250)
    };
    prism.palette.canvas_secondary = if is_dark {
        egui::Color32::from_rgb(17, 20, 29)
    } else {
        egui::Color32::from_rgb(229, 233, 243)
    };
    prism.palette.orb_primary = colors.accent.to_color32();
    prism.palette.orb_secondary = colors.accent_hover.to_color32();
    prism.palette.orb_accent = colors.focus_ring.to_color32();
    prism.palette.text_primary = colors.text_primary.to_color32();
    prism.palette.text_secondary = colors.text_secondary.to_color32();
    prism.palette.text_muted = colors.text_muted.to_color32();
    prism.palette.accent = accent;
    prism.palette.accent_warm = colors.accent_hover.to_color32();

    prism.surface_subtle = liquid_surface(prism.surface_subtle, accent, is_dark, 16.0, 0.58, 0.12, 16.0, false);
    prism.surface_card = liquid_surface(prism.surface_card, accent, is_dark, 20.0, 0.68, 0.16, 18.0, false);
    prism.surface_panel = liquid_surface(prism.surface_panel, accent, is_dark, 28.0, 0.82, 0.18, 22.0, true);
    prism.surface_sidebar = liquid_surface(prism.surface_sidebar, accent, is_dark, 32.0, 0.88, 0.20, 24.0, true);
    prism.surface_floating = liquid_surface(prism.surface_floating, accent, is_dark, 36.0, 0.94, 0.22, 24.0, true);

    prism.real_blur_enabled = true;
    prism.glass_opacity_scale = 0.88;
    prism.specular_scale = 0.76;
    prism.radius_scale = 1.06;
    prism.prism_scale = 0.78;
    prism.blur_radius_scale = 1.0;
    prism.refraction_scale = 0.96;
    prism.dispersion_scale = 0.78;
    prism.vibrancy_scale = 1.08;
    prism.grain_scale = 0.55;
    prism.apply(context);
}

impl eframe::App for SakuteiApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let screen_width = ui.max_rect().width();
        let context = ui.ctx().clone();

        let show_navigation = screen_width >= 1024.0 || self.navigation_expanded;
        let show_inspector = screen_width >= 1160.0 || self.inspector_expanded;

        let prism = PrismTheme::from_ctx(ui.ctx());
        paint_prism_backdrop_ui(ui, ui.max_rect(), &prism, ui.input(|i| i.time) as f32, 1.0);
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
