use eframe::egui::{self, Align, Layout, Stroke};
use egui_prismglass::{
    BackdropScene, GlassSurfaceTokens, PrismTheme, SurfaceStyle, paint_prism_backdrop_ui,
};
use std::sync::Arc;

use crate::{
    db::Database,
    theme::{self, THEMES, ThemeDefinition, ThemeId, ThemeTokens},
    ui::{
        ButtonKind, StatusTone, body_text, brand_mark, cached_text, card_frame, eyebrow,
        glass_color, glass_panel_frame, information_row, muted_text, navigation_item,
        paint_inset_control, search_field, section_title, status_pill, styled_button,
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

fn edge_safe_panel_frame(tokens: ThemeTokens) -> egui::Frame {
    if tokens.is_dark {
        egui::Frame::NONE.inner_margin(egui::Margin::same(7))
    } else {
        egui::Frame::NONE
    }
}

pub struct SakuteiApp {
    database: Database,
    blur_provider: Arc<egui_prismglass::blur_wgpu::WgpuBlurProvider>,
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
        let render_state = creation_context.wgpu_render_state.as_ref().ok_or_else(|| {
            "SAKUTEI requires the WGPU renderer for native Liquid Glass optics.".to_owned()
        })?;
        let blur_provider =
            egui_prismglass::blur_wgpu::install(&creation_context.egui_ctx, render_state);
        set_theme_backdrop(&blur_provider, active_theme);
        apply_prism_theme(&creation_context.egui_ctx, active_theme);

        Ok(Self {
            database,
            blur_provider,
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
        set_theme_backdrop(&self.blur_provider, self.theme());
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
            .frame(edge_safe_panel_frame(colors))
            .show(ui, |ui| {
                glass_panel_frame(colors, egui::Margin::symmetric(18, 10), colors.accent).show(
                    ui,
                    |ui| {
                        ui.horizontal(|ui| {
                            let title_area = ui.scope(|ui| {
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
                                            ui.label(cached_text(
                                                "作庭",
                                                12.0,
                                                colors.accent_hover,
                                                false,
                                            ));
                                        });
                                        ui.label(cached_text(
                                            "A PERSONAL DESKTOP ATELIER",
                                            9.0,
                                            colors.text_muted,
                                            true,
                                        ));
                                    });
                                });
                            });
                            let title_drag = ui.interact(
                                title_area.response.rect,
                                ui.scope_id().with("sakutei-window-title-drag"),
                                egui::Sense::click_and_drag(),
                            );
                            if title_drag.drag_started() {
                                context.send_viewport_cmd(egui::ViewportCommand::StartDrag);
                            }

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
                            search_field(
                                ui,
                                &mut self.search_query,
                                search_width,
                                "Search SAKUTEI",
                                colors,
                            );

                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                let maximized = context
                                    .input(|input| input.viewport().maximized.unwrap_or(false));
                                if window_control_button(
                                    ui,
                                    WindowControl::Close,
                                    maximized,
                                    colors,
                                )
                                .clicked()
                                {
                                    context.send_viewport_cmd(egui::ViewportCommand::Close);
                                }
                                if window_control_button(
                                    ui,
                                    WindowControl::Maximize,
                                    maximized,
                                    colors,
                                )
                                .clicked()
                                {
                                    context.send_viewport_cmd(egui::ViewportCommand::Maximized(
                                        !maximized,
                                    ));
                                }
                                if window_control_button(
                                    ui,
                                    WindowControl::Minimize,
                                    maximized,
                                    colors,
                                )
                                .clicked()
                                {
                                    context
                                        .send_viewport_cmd(egui::ViewportCommand::Minimized(true));
                                }
                                ui.add_space(8.0);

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
                                    if colors.is_dark {
                                        let tray = egui::Frame::new()
                                            .fill(glass_color(colors.background_secondary, 238))
                                            .stroke(Stroke::new(
                                                0.85,
                                                glass_color(colors.accent_hover, 66),
                                            ))
                                            .corner_radius(egui::CornerRadius::same(11))
                                            .inner_margin(egui::Margin::symmetric(5, 1))
                                            .show(ui, |ui| {
                                                egui::ComboBox::from_id_salt(
                                                    "sakutei-theme-selector",
                                                )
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
                                        paint_inset_control(ui, tray.response.rect, colors);
                                    } else {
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
                                    }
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
            .frame(edge_safe_panel_frame(colors))
            .show(ui, |ui| {
                glass_panel_frame(colors, egui::Margin::symmetric(12, 16), colors.accent).show(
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
            .frame(edge_safe_panel_frame(colors))
            .show(ui, |ui| {
                glass_panel_frame(colors, egui::Margin::symmetric(15, 16), colors.accent).show(ui, |ui| {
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
            .frame(edge_safe_panel_frame(colors))
            .show(ui, |ui| {
                glass_panel_frame(colors, egui::Margin::symmetric(18, 8), colors.accent).show(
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
        painter.rect_filled(rect, radius, colors.background_secondary.to_rgba(238));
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

        // Separate points of light keep the hero calm; no diagonal orbital wire or crease.
        painter.circle_filled(
            origin + egui::vec2(-72.0, -24.0),
            3.5,
            glass_color(colors.accent_hover, 172),
        );
        painter.circle_filled(
            origin + egui::vec2(74.0, 28.0),
            3.0,
            glass_color(colors.text_primary, 138),
        );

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

#[derive(Clone, Copy, Debug, PartialEq)]
struct DarkGlassProfile {
    tint_alpha: u8,
    gradient_top_alpha: u8,
    gradient_bottom_alpha: u8,
    border_alpha: u8,
    specular_alpha: u8,
    accent_alpha: u8,
    inner_glow_alpha: u8,
    blur_tint_alpha: f32,
    vibrancy: f32,
    prism_intensity: f32,
    dispersion_scale: f32,
    refraction_scale: f32,
    shadow_alpha: u8,
    contact_shadow_alpha: u8,
}

fn dark_glass_profile(theme_id: ThemeId) -> Option<DarkGlassProfile> {
    let profile = match theme_id {
        ThemeId::Sora => DarkGlassProfile {
            tint_alpha: 82,
            gradient_top_alpha: 86,
            gradient_bottom_alpha: 48,
            border_alpha: 74,
            specular_alpha: 214,
            accent_alpha: 86,
            inner_glow_alpha: 72,
            blur_tint_alpha: 0.40,
            vibrancy: 1.22,
            prism_intensity: 0.12,
            dispersion_scale: 0.78,
            refraction_scale: 0.92,
            shadow_alpha: 86,
            contact_shadow_alpha: 112,
        },
        ThemeId::Matcha => DarkGlassProfile {
            tint_alpha: 84,
            gradient_top_alpha: 78,
            gradient_bottom_alpha: 52,
            border_alpha: 66,
            specular_alpha: 205,
            accent_alpha: 75,
            inner_glow_alpha: 66,
            blur_tint_alpha: 0.44,
            vibrancy: 1.18,
            prism_intensity: 0.10,
            dispersion_scale: 0.62,
            refraction_scale: 0.84,
            shadow_alpha: 76,
            contact_shadow_alpha: 104,
        },
        ThemeId::Hinoki => DarkGlassProfile {
            tint_alpha: 82,
            gradient_top_alpha: 88,
            gradient_bottom_alpha: 54,
            border_alpha: 72,
            specular_alpha: 210,
            accent_alpha: 82,
            inner_glow_alpha: 70,
            blur_tint_alpha: 0.42,
            vibrancy: 1.16,
            prism_intensity: 0.10,
            dispersion_scale: 0.56,
            refraction_scale: 0.82,
            shadow_alpha: 92,
            contact_shadow_alpha: 118,
        },
        ThemeId::Suiren => DarkGlassProfile {
            tint_alpha: 80,
            gradient_top_alpha: 84,
            gradient_bottom_alpha: 48,
            border_alpha: 82,
            specular_alpha: 220,
            accent_alpha: 90,
            inner_glow_alpha: 78,
            blur_tint_alpha: 0.38,
            vibrancy: 1.22,
            prism_intensity: 0.13,
            dispersion_scale: 0.88,
            refraction_scale: 0.96,
            shadow_alpha: 82,
            contact_shadow_alpha: 108,
        },
        ThemeId::Fuji | ThemeId::Kohaku => return None,
    };
    Some(profile)
}

fn mix_color32(first: egui::Color32, second: egui::Color32, amount: f32) -> egui::Color32 {
    let amount = amount.clamp(0.0, 1.0);
    let channel = |a: u8, b: u8| {
        (f32::from(a) + (f32::from(b) - f32::from(a)) * amount)
            .round()
            .clamp(0.0, 255.0) as u8
    };
    egui::Color32::from_rgba_unmultiplied(
        channel(first.r(), second.r()),
        channel(first.g(), second.g()),
        channel(first.b(), second.b()),
        channel(first.a(), second.a()),
    )
}

fn with_alpha(color: egui::Color32, alpha: u8) -> egui::Color32 {
    egui::Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), alpha)
}

fn liquid_surface(
    mut surface: GlassSurfaceTokens,
    accent: egui::Color32,
    definition: &ThemeDefinition,
    optics: [f32; 4],
    floating: bool,
) -> GlassSurfaceTokens {
    let [blur_radius, refraction, dispersion, corner_radius] = optics;
    let colors = definition.colors;
    let dark_profile = dark_glass_profile(definition.id);
    let accent_glow = if let Some(profile) = dark_profile {
        colors.accent_hover.to_rgba(profile.accent_alpha)
    } else {
        egui::Color32::from_rgba_unmultiplied(accent.r(), accent.g(), accent.b(), 60)
    };

    if let Some(profile) = dark_profile {
        let panel_mid = mix_color32(
            colors.surface.to_color32(),
            colors.background.to_color32(),
            0.28,
        );
        let panel_top = mix_color32(
            colors.surface_elevated.to_color32(),
            colors.accent_hover.to_color32(),
            0.055,
        );
        let panel_bottom = mix_color32(
            colors.background_secondary.to_color32(),
            colors.accent.to_color32(),
            0.05,
        );
        surface.tint = with_alpha(panel_mid, profile.tint_alpha);
        surface.gradient_top = with_alpha(panel_top, profile.gradient_top_alpha);
        surface.gradient_bottom = with_alpha(panel_bottom, profile.gradient_bottom_alpha);
        surface.border = colors.accent_hover.to_rgba(profile.border_alpha);
        surface.specular_top =
            egui::Color32::from_rgba_unmultiplied(250, 252, 255, profile.specular_alpha);
        surface.inner_glow = colors.accent_hover.to_rgba(profile.inner_glow_alpha);
    } else {
        surface.tint = egui::Color32::from_rgba_unmultiplied(255, 255, 255, 104);
        surface.gradient_top = egui::Color32::from_rgba_unmultiplied(255, 255, 255, 196);
        surface.gradient_bottom = egui::Color32::from_rgba_unmultiplied(226, 234, 248, 78);
        surface.border = egui::Color32::from_rgba_unmultiplied(45, 55, 76, 38);
        surface.specular_top = egui::Color32::from_rgba_unmultiplied(255, 255, 255, 218);
        surface.inner_glow = egui::Color32::from_rgba_unmultiplied(255, 255, 255, 104);
    }

    surface.specular_accent = accent_glow;
    surface.corner_radius = corner_radius;
    surface.blur_radius = blur_radius;
    surface.border_width = if dark_profile.is_some() { 1.25 } else { 0.75 };
    surface.prism_intensity = dark_profile.map_or(if floating { 0.24 } else { 0.16 }, |profile| {
        profile.prism_intensity
    });
    surface.vibrancy = dark_profile.map_or(1.16, |profile| profile.vibrancy);
    surface.refraction_strength =
        refraction * dark_profile.map_or(1.0, |profile| profile.refraction_scale);
    surface.chromatic_dispersion =
        dispersion * dark_profile.map_or(1.0, |profile| profile.dispersion_scale);
    surface.grain_intensity = if dark_profile.is_some() {
        0.0015
    } else {
        0.006
    };
    surface.blur_tint_alpha = dark_profile.map_or(0.58, |profile| profile.blur_tint_alpha);
    surface.shadow = if floating {
        egui::Shadow {
            offset: [0, 12],
            blur: 32,
            spread: 0,
            color: egui::Color32::from_rgba_unmultiplied(
                0,
                0,
                0,
                dark_profile.map_or(28, |profile| profile.shadow_alpha),
            ),
        }
    } else {
        egui::Shadow {
            offset: [0, 6],
            blur: 20,
            spread: 0,
            color: egui::Color32::from_rgba_unmultiplied(
                0,
                0,
                0,
                dark_profile.map_or(18, |profile| profile.shadow_alpha / 2),
            ),
        }
    };
    surface.contact_shadow = if floating {
        egui::Shadow {
            offset: [0, 2],
            blur: 8,
            spread: 0,
            color: egui::Color32::from_rgba_unmultiplied(
                0,
                0,
                0,
                dark_profile.map_or(18, |profile| profile.contact_shadow_alpha),
            ),
        }
    } else {
        egui::Shadow::NONE
    };
    surface
}

fn set_theme_backdrop(
    provider: &egui_prismglass::blur_wgpu::WgpuBlurProvider,
    definition: &ThemeDefinition,
) {
    const WIDTH: u32 = 1280;
    const HEIGHT: u32 = 720;
    provider.set_external_backdrop_rgba8(
        WIDTH,
        HEIGHT,
        generate_theme_backdrop(definition, WIDTH, HEIGHT),
    );
}

fn color_channels(color: theme::Rgb) -> [f32; 3] {
    let color = color.to_color32();
    [
        f32::from(color.r()),
        f32::from(color.g()),
        f32::from(color.b()),
    ]
}

fn mix_rgb(first: [f32; 3], second: [f32; 3], amount: f32) -> [f32; 3] {
    let amount = amount.clamp(0.0, 1.0);
    [
        first[0] + (second[0] - first[0]) * amount,
        first[1] + (second[1] - first[1]) * amount,
        first[2] + (second[2] - first[2]) * amount,
    ]
}

fn ambient_glow(u: f32, v: f32, center: [f32; 2], radius: [f32; 2]) -> f32 {
    let dx = (u - center[0]) / radius[0];
    let dy = (v - center[1]) / radius[1];
    (-2.35 * (dx * dx + dy * dy)).exp()
}

fn smoothstep01(value: f32) -> f32 {
    let value = value.clamp(0.0, 1.0);
    value * value * (3.0 - 2.0 * value)
}

/// Builds a quiet, theme-specific studio wallpaper. It intentionally contains no
/// diagonal crease, wire, horizon, or sharp vector line: only broad color fields and light.
fn generate_theme_backdrop(definition: &ThemeDefinition, width: u32, height: u32) -> Vec<u8> {
    let width = width.max(1);
    let height = height.max(1);
    let colors = definition.colors;
    let is_dark = definition.mode == theme::ThemeMode::Dark;

    let base_top = color_channels(colors.background);
    let base_bottom = color_channels(colors.background_secondary);
    let middle = color_channels(colors.surface);
    let primary_glow = color_channels(colors.accent);
    let secondary_glow = color_channels(colors.accent_hover);
    let tertiary_glow = color_channels(colors.information);

    let (primary_center, secondary_center, tertiary_center) = match definition.id {
        ThemeId::Sora => ([0.78, 0.22], [0.20, 0.78], [0.50, 0.46]),
        ThemeId::Matcha => ([0.24, 0.72], [0.78, 0.24], [0.54, 0.52]),
        ThemeId::Fuji => ([0.76, 0.24], [0.20, 0.76], [0.52, 0.55]),
        ThemeId::Hinoki => ([0.78, 0.72], [0.19, 0.24], [0.52, 0.48]),
        ThemeId::Suiren => ([0.22, 0.25], [0.80, 0.76], [0.48, 0.55]),
        ThemeId::Kohaku => ([0.76, 0.25], [0.20, 0.78], [0.48, 0.52]),
    };

    let primary_strength = if is_dark { 0.23 } else { 0.15 };
    let secondary_strength = if is_dark { 0.16 } else { 0.10 };
    let tertiary_strength = if is_dark { 0.075 } else { 0.055 };

    let (detail_center, detail_radius, detail_strength, soft_center, soft_radius, soft_strength) =
        match definition.id {
            ThemeId::Sora => (
                [0.72, 0.62],
                [0.30, 0.38],
                0.14,
                [0.18, 0.26],
                [0.34, 0.30],
                0.09,
            ),
            ThemeId::Matcha => (
                [0.25, 0.68],
                [0.29, 0.36],
                0.12,
                [0.79, 0.26],
                [0.32, 0.28],
                0.085,
            ),
            ThemeId::Hinoki => (
                [0.73, 0.72],
                [0.32, 0.30],
                0.13,
                [0.23, 0.22],
                [0.30, 0.34],
                0.08,
            ),
            ThemeId::Suiren => (
                [0.24, 0.27],
                [0.30, 0.34],
                0.15,
                [0.81, 0.76],
                [0.34, 0.30],
                0.10,
            ),
            ThemeId::Fuji | ThemeId::Kohaku => {
                ([0.5, 0.5], [0.3, 0.3], 0.0, [0.5, 0.5], [0.3, 0.3], 0.0)
            }
        };
    let detail_glow = color_channels(colors.focus_ring);

    let mut pixels = Vec::with_capacity((width as usize) * (height as usize) * 4);
    let denominator_x = width.saturating_sub(1).max(1) as f32;
    let denominator_y = height.saturating_sub(1).max(1) as f32;

    for y in 0..height {
        let v = y as f32 / denominator_y;
        let vertical_mix = 0.12 + 0.76 * smoothstep01(v);
        for x in 0..width {
            let u = x as f32 / denominator_x;

            // A vertical tonal bed, gently lifted by the selected theme's own surface color.
            let mut pixel = mix_rgb(base_top, base_bottom, vertical_mix);
            pixel = mix_rgb(pixel, middle, 0.10);

            // Broad, overlapping Gaussian light pools create depth without visible geometry.
            let glow_primary = ambient_glow(u, v, primary_center, [0.76, 0.82]);
            let glow_secondary = ambient_glow(u, v, secondary_center, [0.70, 0.76]);
            let glow_tertiary = ambient_glow(u, v, tertiary_center, [0.90, 0.92]);

            pixel = mix_rgb(pixel, primary_glow, glow_primary * primary_strength);
            pixel = mix_rgb(pixel, secondary_glow, glow_secondary * secondary_strength);
            pixel = mix_rgb(pixel, tertiary_glow, glow_tertiary * tertiary_strength);

            // Smaller, theme-specific luminous pockets give the glass something distinct to refract.
            // Their broad falloff avoids lines, sharp geometry, and the old diagonal crease.
            let detail_amount = ambient_glow(u, v, detail_center, detail_radius) * detail_strength;
            let soft_amount = ambient_glow(u, v, soft_center, soft_radius) * soft_strength;
            pixel = mix_rgb(pixel, detail_glow, detail_amount);
            pixel = mix_rgb(pixel, secondary_glow, soft_amount);

            // Soft edge falloff keeps the brightest color in the scene, not at the window edge.
            let edge_x = (u - 0.5).abs() * 1.55;
            let edge_y = (v - 0.5).abs() * 1.45;
            let vignette = 1.0 - 0.055 * (edge_x * edge_x + edge_y * edge_y).clamp(0.0, 1.0);
            let grain = (((x.wrapping_mul(17) ^ y.wrapping_mul(131) ^ x.wrapping_mul(y * 3)) % 17)
                as f32
                / 16.0
                - 0.5)
                * 0.72;

            for channel in pixel {
                let value = (channel * vignette + grain).round().clamp(0.0, 255.0) as u8;
                pixels.push(value);
            }
            pixels.push(255);
        }
    }

    pixels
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
    prism.palette.canvas = colors.background.to_color32();
    prism.palette.canvas_secondary = colors.background_secondary.to_color32();
    prism.palette.orb_primary = colors.accent.to_color32();
    prism.palette.orb_secondary = colors.accent_hover.to_color32();
    prism.palette.orb_accent = colors.focus_ring.to_color32();
    prism.palette.text_primary = colors.text_primary.to_color32();
    prism.palette.text_secondary = colors.text_secondary.to_color32();
    prism.palette.text_muted = colors.text_muted.to_color32();
    prism.palette.accent = accent;
    prism.palette.accent_warm = colors.accent_hover.to_color32();

    prism.surface_subtle = liquid_surface(
        prism.surface_subtle,
        accent,
        definition,
        [16.0, 0.58, 0.12, 16.0],
        false,
    );
    prism.surface_card = liquid_surface(
        prism.surface_card,
        accent,
        definition,
        [20.0, 0.68, 0.16, 18.0],
        false,
    );
    prism.surface_panel = liquid_surface(
        prism.surface_panel,
        accent,
        definition,
        [28.0, 0.82, 0.18, 22.0],
        true,
    );
    prism.surface_sidebar = liquid_surface(
        prism.surface_sidebar,
        accent,
        definition,
        [32.0, 0.88, 0.20, 24.0],
        true,
    );
    prism.surface_floating = liquid_surface(
        prism.surface_floating,
        accent,
        definition,
        [36.0, 0.94, 0.22, 24.0],
        true,
    );

    prism.real_blur_enabled = true;
    prism.glass_opacity_scale = if is_dark { 0.94 } else { 0.88 };
    prism.specular_scale = if is_dark { 1.0 } else { 0.76 };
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
        handle_window_resize(ui);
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

        if !self.tokens().is_dark {
            ui.painter().rect_stroke(
                ui.max_rect().shrink(0.5),
                egui::CornerRadius::same(4),
                Stroke::new(0.8, glass_color(self.tokens().border_subtle, 82)),
                egui::StrokeKind::Inside,
            );
        }
    }
}

#[derive(Clone, Copy)]
enum WindowControl {
    Minimize,
    Maximize,
    Close,
}

fn window_control_button(
    ui: &mut egui::Ui,
    control: WindowControl,
    maximized: bool,
    tokens: ThemeTokens,
) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(egui::vec2(38.0, 34.0), egui::Sense::click());
    let painter = ui.painter();
    let is_close = matches!(control, WindowControl::Close);
    let hovered = response.hovered() || response.is_pointer_button_down_on();

    if hovered {
        let fill = if is_close {
            glass_color(
                tokens.error,
                if response.is_pointer_button_down_on() {
                    90
                } else {
                    60
                },
            )
        } else {
            glass_color(
                tokens.accent,
                if response.is_pointer_button_down_on() {
                    72
                } else {
                    42
                },
            )
        };
        painter.rect_filled(rect.shrink(1.0), egui::CornerRadius::same(7), fill);
    }

    let icon_color = if is_close && hovered {
        tokens.error.to_color32()
    } else {
        tokens.text_secondary.to_color32()
    };
    let icon_stroke = Stroke::new(1.2, icon_color);
    let center = rect.center();

    match control {
        WindowControl::Minimize => {
            painter.line_segment(
                [
                    center + egui::vec2(-5.0, 4.0),
                    center + egui::vec2(5.0, 4.0),
                ],
                icon_stroke,
            );
        }
        WindowControl::Maximize if maximized => {
            let back =
                egui::Rect::from_center_size(center + egui::vec2(1.5, -1.5), egui::vec2(9.0, 8.0));
            let front =
                egui::Rect::from_center_size(center + egui::vec2(-1.5, 1.5), egui::vec2(9.0, 8.0));
            painter.rect_stroke(
                back,
                egui::CornerRadius::same(1),
                icon_stroke,
                egui::StrokeKind::Inside,
            );
            painter.rect_stroke(
                front,
                egui::CornerRadius::same(1),
                icon_stroke,
                egui::StrokeKind::Inside,
            );
        }
        WindowControl::Maximize => {
            let icon_rect = egui::Rect::from_center_size(center, egui::vec2(10.0, 10.0));
            painter.rect_stroke(
                icon_rect,
                egui::CornerRadius::same(1),
                icon_stroke,
                egui::StrokeKind::Inside,
            );
        }
        WindowControl::Close => {
            painter.line_segment(
                [
                    center + egui::vec2(-4.5, -4.5),
                    center + egui::vec2(4.5, 4.5),
                ],
                icon_stroke,
            );
            painter.line_segment(
                [
                    center + egui::vec2(4.5, -4.5),
                    center + egui::vec2(-4.5, 4.5),
                ],
                icon_stroke,
            );
        }
    }

    let hint = match control {
        WindowControl::Minimize => "Minimize",
        WindowControl::Maximize if maximized => "Restore",
        WindowControl::Maximize => "Maximize",
        WindowControl::Close => "Close",
    };
    response.on_hover_text(hint)
}

fn handle_window_resize(ui: &mut egui::Ui) {
    let rect = ui.max_rect();
    let edge = 6.0;
    let corner = 12.0;
    let left = rect.left();
    let right = rect.right();
    let top = rect.top();
    let bottom = rect.bottom();

    let handles = [
        (
            egui::Rect::from_min_max(
                egui::pos2(left, top),
                egui::pos2(left + corner, top + corner),
            ),
            egui::ResizeDirection::NorthWest,
        ),
        (
            egui::Rect::from_min_max(
                egui::pos2(left + corner, top),
                egui::pos2(right - corner, top + edge),
            ),
            egui::ResizeDirection::North,
        ),
        (
            egui::Rect::from_min_max(
                egui::pos2(right - corner, top),
                egui::pos2(right, top + corner),
            ),
            egui::ResizeDirection::NorthEast,
        ),
        (
            egui::Rect::from_min_max(
                egui::pos2(right - edge, top + corner),
                egui::pos2(right, bottom - corner),
            ),
            egui::ResizeDirection::East,
        ),
        (
            egui::Rect::from_min_max(
                egui::pos2(right - corner, bottom - corner),
                egui::pos2(right, bottom),
            ),
            egui::ResizeDirection::SouthEast,
        ),
        (
            egui::Rect::from_min_max(
                egui::pos2(left + corner, bottom - edge),
                egui::pos2(right - corner, bottom),
            ),
            egui::ResizeDirection::South,
        ),
        (
            egui::Rect::from_min_max(
                egui::pos2(left, bottom - corner),
                egui::pos2(left + corner, bottom),
            ),
            egui::ResizeDirection::SouthWest,
        ),
        (
            egui::Rect::from_min_max(
                egui::pos2(left, top + corner),
                egui::pos2(left + edge, bottom - corner),
            ),
            egui::ResizeDirection::West,
        ),
    ];

    for (index, (handle, direction)) in handles.into_iter().enumerate() {
        let response = ui.interact(
            handle,
            ui.scope_id().with(("sakutei-window-resize", index)),
            egui::Sense::drag(),
        );
        if response.drag_started() {
            ui.ctx()
                .send_viewport_cmd(egui::ViewportCommand::BeginResize(direction));
        }
    }
}

#[cfg(test)]
mod backdrop_tests {
    use super::*;

    #[test]
    fn dark_themes_have_distinct_optical_profiles_and_light_themes_are_untouched() {
        for theme_id in [
            ThemeId::Sora,
            ThemeId::Matcha,
            ThemeId::Hinoki,
            ThemeId::Suiren,
        ] {
            assert!(
                dark_glass_profile(theme_id).is_some(),
                "{theme_id:?} must have a dark glass profile"
            );
        }
        assert!(dark_glass_profile(ThemeId::Fuji).is_none());
        assert!(dark_glass_profile(ThemeId::Kohaku).is_none());

        let profiles = [
            dark_glass_profile(ThemeId::Sora).unwrap(),
            dark_glass_profile(ThemeId::Matcha).unwrap(),
            dark_glass_profile(ThemeId::Hinoki).unwrap(),
            dark_glass_profile(ThemeId::Suiren).unwrap(),
        ];
        assert_eq!(
            profiles
                .iter()
                .map(|profile| profile.specular_alpha)
                .collect::<std::collections::HashSet<_>>()
                .len(),
            profiles.len(),
            "each dark theme must tint its glass differently"
        );
    }

    #[test]
    fn every_theme_has_a_distinct_opaque_ambient_backdrop() {
        let mut unique_backdrops = std::collections::HashSet::new();

        for definition in THEMES {
            let pixels = generate_theme_backdrop(&definition, 96, 54);
            assert_eq!(pixels.len(), 96 * 54 * 4);
            assert!(
                pixels
                    .as_chunks::<4>()
                    .0
                    .iter()
                    .all(|pixel| pixel[3] == 255),
                "{} backdrop contains non-opaque pixels",
                definition.name
            );
            unique_backdrops.insert(pixels);
        }

        assert_eq!(
            unique_backdrops.len(),
            THEMES.len(),
            "each named theme must produce its own background image"
        );
    }
}
