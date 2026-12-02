use eframe::egui::{self, Align, Layout, Stroke};
use egui_prismglass::{
    BackdropScene, GlassSurfaceTokens, PrismTheme, SurfaceStyle, paint_prism_backdrop_ui,
};
use std::{path::PathBuf, sync::Arc};

use crate::{
    db::Database,
    library::{LibraryEntry, bundled_entries},
    profiles::{UserProfile, load_profiles, profiles_path, save_profiles},
    theme::{self, THEMES, ThemeDefinition, ThemeId, ThemeTokens},
    ui::{
        ButtonKind, StatusTone, body_text, brand_mark, cached_text, card_frame, eyebrow,
        glass_color, glass_panel_frame, information_row, muted_text, section_title,
        status_pill, styled_button,
    },
};

const TYPEFACE_NOTE: &str = "System interface fonts with Windows Japanese fallback.";

fn edge_safe_panel_frame(tokens: ThemeTokens) -> egui::Frame {
    if tokens.is_dark {
        egui::Frame::NONE.inner_margin(egui::Margin::same(16))
    } else {
        egui::Frame::NONE
    }
}

pub struct SakuteiApp {
    database: Database,
    blur_provider: Arc<egui_prismglass::blur_wgpu::WgpuBlurProvider>,
    theme_id: ThemeId,
    design_preview: bool,
    preview_input: String,
    preview_feedback: &'static str,
    preview_search: String,
    navigation_expanded: bool,
    inspector_expanded: bool,
    active_section: WorkspaceSection,
    default_items: Vec<LibraryEntry>,
    user_items: Vec<LibraryEntry>,
    saved_profiles: Vec<UserProfile>,
    profiles_file: PathBuf,
    selected_item_id: Option<String>,
    selected_profile_id: Option<String>,
    add_item_dialog_open: bool,
    new_item_name: String,
    new_item_description: String,
    new_item_website: String,
    add_item_error: Option<String>,
    add_profile_dialog_open: bool,
    new_profile_name: String,
    new_profile_description: String,
    new_profile_program_ids: Vec<String>,
    profile_error: Option<String>,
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

        let default_items =
            bundled_entries().map_err(|error| format!("invalid default tools config: {error}"))?;
        let user_items = database
            .get_preference::<Vec<LibraryEntry>>("library_user_entries")
            .map_err(|error| format!("could not load your collection: {error}"))?
            .unwrap_or_default();
        let config_directory =
            crate::db::user_config_directory().map_err(|error| error.to_string())?;
        let profiles_file = profiles_path(&config_directory);
        let saved_profiles = load_profiles(&profiles_file)?;

        Ok(Self {
            database,
            blur_provider,
            theme_id: active_theme.id,
            design_preview,
            preview_input: String::new(),
            preview_feedback: "No preview interaction yet.",
            preview_search: String::new(),
            navigation_expanded: false,
            inspector_expanded: false,
            active_section: WorkspaceSection::Suggested,
            default_items,
            user_items,
            saved_profiles,
            profiles_file,
            selected_item_id: None,
            selected_profile_id: None,
            add_item_dialog_open: false,
            new_item_name: String::new(),
            new_item_description: String::new(),
            new_item_website: String::new(),
            add_item_error: None,
            add_profile_dialog_open: false,
            new_profile_name: String::new(),
            new_profile_description: String::new(),
            new_profile_program_ids: Vec::new(),
            profile_error: None,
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
                glass_panel_frame(
                    colors,
                    if colors.is_dark {
                        egui::Margin::symmetric(24, 14)
                    } else {
                        egui::Margin::symmetric(18, 10)
                    },
                    colors.accent,
                )
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        let title_area = ui.scope(|ui| {
                            ui.horizontal(|ui| {
                                brand_mark(ui, colors.accent);
                                ui.add_space(10.0);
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

                        if screen_width < 1024.0
                            && ui
                                .add_sized(
                                    [112.0, 34.0],
                                    egui::Button::new("SECTIONS")
                                        .corner_radius(egui::CornerRadius::same(9)),
                                )
                                .clicked()
                        {
                            self.navigation_expanded = !self.navigation_expanded;
                        }

                        if screen_width < 1160.0
                            && ui
                                .add_sized(
                                    [76.0, 34.0],
                                    egui::Button::new("DETAILS")
                                        .corner_radius(egui::CornerRadius::same(9)),
                                )
                                .clicked()
                        {
                            self.inspector_expanded = !self.inspector_expanded;
                        }

                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            let maximized = context
                                .input(|input| input.viewport().maximized.unwrap_or(false));

                            if window_control_button(ui, WindowControl::Close, maximized, colors)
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
                                context.send_viewport_cmd(egui::ViewportCommand::Minimized(true));
                            }
                            ui.add_space(12.0);

                            if self.design_preview {
                                status_pill(
                                    ui,
                                    "DESIGN PREVIEW",
                                    StatusTone::Information,
                                    colors,
                                );
                                ui.add_space(10.0);
                            }

                            ui.scope(|ui| {
                                if colors.is_dark {
                                    let widgets = &mut ui.style_mut().visuals.widgets;
                                    widgets.inactive.bg_fill =
                                        glass_color(colors.surface_overlay, 210).to_color32();
                                    widgets.inactive.bg_stroke = Stroke::new(
                                        0.65,
                                        glass_color(colors.border_subtle, 74),
                                    );
                                    widgets.hovered.bg_fill =
                                        glass_color(colors.accent, 24).to_color32();
                                    widgets.hovered.bg_stroke = Stroke::new(
                                        0.8,
                                        glass_color(colors.focus_ring, 86),
                                    );
                                    widgets.active.bg_fill =
                                        glass_color(colors.accent_pressed, 52).to_color32();
                                    widgets.active.bg_stroke = Stroke::new(
                                        0.8,
                                        glass_color(colors.focus_ring, 104),
                                    );
                                }

                                egui::ComboBox::from_id_salt("sakutei-theme-selector")
                                    .selected_text(format!(
                                        "{}  {}",
                                        active_theme.name, active_theme.japanese
                                    ))
                                    .width(if screen_width >= 1280.0 {
                                        if colors.is_dark { 164.0 } else { 154.0 }
                                    } else if colors.is_dark {
                                        138.0
                                    } else {
                                        126.0
                                    })
                                    .show_ui(ui, |ui| {
                                        ui.set_min_width(192.0);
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
                });
            });

        if selected_theme != self.theme_id {
            self.select_theme(selected_theme, context);
        }
    }

    fn draw_navigation(&mut self, ui: &mut egui::Ui, screen_width: f32) {
        let colors = self.tokens();
        let width = if colors.is_dark {
            if screen_width >= 1280.0 { 246.0 } else { 210.0 }
        } else if screen_width >= 1280.0 {
            224.0
        } else {
            194.0
        };

        egui::Panel::left("sakutei_sidebar")
            .resizable(false)
            .exact_size(width)
            .frame(edge_safe_panel_frame(colors))
            .show(ui, |ui| {
                glass_panel_frame(
                    colors,
                    if colors.is_dark {
                        egui::Margin::symmetric(23, 24)
                    } else {
                        egui::Margin::symmetric(14, 16)
                    },
                    colors.accent,
                )
                .show(
                    ui,
                    |ui| {
                        eyebrow(ui, "YOUR WORKSPACE", colors.text_muted);
                        ui.add_space(8.0);
                        let sections = [
                            (WorkspaceSection::Suggested, "Suggested", "✦"),
                            (WorkspaceSection::UserPrograms, "User Programs", "＋"),
                            (
                                WorkspaceSection::SuggestedProfiles,
                                "Suggested Profiles",
                                "◇",
                            ),
                            (WorkspaceSection::MyProfiles, "My Profiles", "▧"),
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
                            if colors.is_dark {
                                ui.add_space(7.0);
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

    fn set_section(&mut self, section: WorkspaceSection) {
        if self.active_section != section {
            self.active_section = section;
            self.selected_item_id = None;
            self.selected_profile_id = None;
            self.add_item_error = None;
            self.profile_error = None;
        }
    }

    fn draw_inspector(&mut self, ui: &mut egui::Ui, screen_width: f32) {
        let colors = self.tokens();
        let width = if colors.is_dark {
            if screen_width >= 1280.0 { 310.0 } else { 236.0 }
        } else if screen_width >= 1280.0 {
            284.0
        } else {
            218.0
        };
        let selected_id = self.selected_item_id.clone();
        let selected_profile_id = self.selected_profile_id.clone();
        let selected_program = selected_id.as_deref().and_then(|id| {
            self.default_items
                .iter()
                .chain(self.user_items.iter())
                .find(|entry| entry.id == id)
                .cloned()
        });
        let is_user_program = selected_id
            .as_deref()
            .is_some_and(|id| self.user_items.iter().any(|entry| entry.id == id));
        let selected_profile = selected_profile_id.as_deref().and_then(|id| {
            self.saved_profiles
                .iter()
                .find(|profile| profile.id == id)
                .cloned()
        });
        let mut open_website: Option<String> = None;
        let mut remove_program = false;
        let mut remove_profile = false;

        egui::Panel::right("sakutei_inspector")
            .resizable(false)
            .exact_size(width)
            .frame(edge_safe_panel_frame(colors))
            .show(ui, |ui| {
                glass_panel_frame(
                    colors,
                    if colors.is_dark {
                        egui::Margin::symmetric(24, 24)
                    } else {
                        egui::Margin::symmetric(16, 17)
                    },
                    colors.accent,
                )
                .show(
                    ui,
                    |ui| {
                        eyebrow(ui, "INSPECTOR", colors.text_muted);
                        ui.add_space(14.0);

                        if let Some(profile) = selected_profile.as_ref() {
                            ui.label(
                                egui::RichText::new(&profile.name)
                                    .size(18.0)
                                    .strong()
                                    .color(colors.text_primary.to_color32()),
                            );
                            ui.add_space(7.0);
                            ui.label(
                                egui::RichText::new(if profile.description.is_empty() {
                                    "A personal desktop profile saved on this device."
                                } else {
                                    &profile.description
                                })
                                .size(12.5)
                                .color(colors.text_secondary.to_color32()),
                            );
                            ui.add_space(12.0);
                            status_pill(ui, "MY PROFILE", StatusTone::Information, colors);
                            ui.add_space(16.0);
                            ui.separator();
                            ui.add_space(10.0);
                            eyebrow(ui, "INCLUDED PROGRAMS", colors.text_muted);
                            ui.add_space(7.0);
                            for program_id in &profile.program_ids {
                                if let Some(program) = self
                                    .default_items
                                    .iter()
                                    .chain(self.user_items.iter())
                                    .find(|entry| entry.id == *program_id)
                                {
                                    ui.label(
                                        egui::RichText::new(&program.name)
                                            .size(11.5)
                                            .color(colors.text_primary.to_color32()),
                                    );
                                }
                            }
                            ui.add_space(15.0);
                            muted_text(
                                ui,
                                "Saved composition only. Applying system changes is a later feature.",
                                colors.text_muted,
                            );
                            ui.add_space(12.0);
                            if styled_button(
                                ui,
                                "Delete profile",
                                ButtonKind::Destructive,
                                colors,
                            )
                            .clicked()
                            {
                                remove_profile = true;
                            }
                        } else if let Some(entry) = selected_program.as_ref() {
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
                                if is_user_program { "USER PROGRAM" } else { "SUGGESTED" },
                                if is_user_program {
                                    StatusTone::Information
                                } else {
                                    StatusTone::Neutral
                                },
                                colors,
                            );
                            ui.add_space(16.0);
                            ui.separator();
                            ui.add_space(12.0);
                            eyebrow(ui, "SOURCE", colors.text_muted);
                            ui.add_space(7.0);
                            if let Some(website) = entry.website.as_ref() {
                                ui.label(
                                    egui::RichText::new(website)
                                        .size(10.0)
                                        .color(colors.text_secondary.to_color32()),
                                );
                                if styled_button(
                                    ui,
                                    "Open website",
                                    ButtonKind::Secondary,
                                    colors,
                                )
                                .clicked()
                                {
                                    open_website = Some(website.clone());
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
                                WorkspaceSection::SuggestedProfiles => (
                                    "Suggested Profiles",
                                    "Curated desktop compositions will appear here when ready.",
                                    "COMING LATER",
                                ),
                                WorkspaceSection::MyProfiles => (
                                    "My Profiles",
                                    "Build and save your own combinations of programs.",
                                    "LOCAL CONFIG",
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
                            inspector_meta_row(
                                ui,
                                "My Profiles",
                                &self.saved_profiles.len().to_string(),
                                colors,
                            );
                        }

                        if let Some(error) = self.add_item_error.as_deref() {
                            ui.add_space(10.0);
                            ui.colored_label(colors.error.to_color32(), error);
                        }
                        if let Some(error) = self.profile_error.as_deref() {
                            ui.add_space(8.0);
                            ui.colored_label(colors.error.to_color32(), error);
                        }
                    },
                );
            });

        if let Some(url) = open_website
            && url.starts_with("https://")
        {
            ui.ctx().open_url(egui::OpenUrl::new_tab(url));
        }
        if remove_program && let Some(id) = selected_id {
            let previous_items = self.user_items.clone();
            let previous_selection = self.selected_item_id.clone();
            self.user_items.retain(|entry| entry.id != id);
            if let Err(error) = self.persist_user_items() {
                self.user_items = previous_items;
                self.selected_item_id = previous_selection;
                self.add_item_error = Some(error);
            } else {
                self.selected_item_id = None;
                self.add_item_error = None;
            }
        }
        if remove_profile && let Some(id) = selected_profile_id {
            let previous = self.saved_profiles.clone();
            self.saved_profiles.retain(|profile| profile.id != id);
            if let Err(error) = save_profiles(&self.profiles_file, &self.saved_profiles) {
                self.saved_profiles = previous;
                self.profile_error = Some(error);
            } else {
                self.selected_profile_id = None;
                self.profile_error = None;
            }
        }
    }

    fn persist_user_items(&self) -> Result<(), String> {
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
                self.selected_profile_id = None;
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

    fn persist_profiles(&self) -> Result<(), String> {
        save_profiles(&self.profiles_file, &self.saved_profiles)
    }

    fn commit_new_profile(&mut self) {
        let name = self.new_profile_name.trim();
        if name.is_empty() {
            self.profile_error = Some("Enter a name for this profile.".to_owned());
            return;
        }
        if name.chars().count() > 64 {
            self.profile_error = Some("Profile names must be 64 characters or fewer.".to_owned());
            return;
        }
        if self.new_profile_program_ids.is_empty() {
            self.profile_error = Some("Choose at least one program for this profile.".to_owned());
            return;
        }

        let slug = name
            .chars()
            .filter(|character| character.is_ascii_alphanumeric())
            .collect::<String>()
            .to_ascii_lowercase();
        let base_id = if slug.is_empty() {
            "profile".to_owned()
        } else {
            format!("profile-{slug}")
        };
        let mut id = base_id.clone();
        let mut suffix = 2;
        while self.saved_profiles.iter().any(|profile| profile.id == id) {
            id = format!("{base_id}-{suffix}");
            suffix += 1;
        }

        self.saved_profiles.push(UserProfile {
            id: id.clone(),
            name: name.to_owned(),
            description: self
                .new_profile_description
                .trim()
                .chars()
                .take(180)
                .collect(),
            program_ids: self.new_profile_program_ids.clone(),
        });
        if let Err(error) = self.persist_profiles() {
            self.saved_profiles.pop();
            self.profile_error = Some(error);
            return;
        }

        self.active_section = WorkspaceSection::MyProfiles;
        self.selected_profile_id = Some(id);
        self.selected_item_id = None;
        self.new_profile_name.clear();
        self.new_profile_description.clear();
        self.new_profile_program_ids.clear();
        self.profile_error = None;
        self.add_profile_dialog_open = false;
    }

    fn draw_add_profile_dialog(&mut self, context: &egui::Context) {
        if !self.add_profile_dialog_open {
            return;
        }

        let colors = self.tokens();
        let programs = self
            .default_items
            .iter()
            .chain(self.user_items.iter())
            .cloned()
            .collect::<Vec<_>>();
        let mut is_open = self.add_profile_dialog_open;
        let mut create_requested = false;
        let mut cancel_requested = false;

        egui::Window::new("Create profile")
            .id(egui::Id::unique("sakutei_create_profile"))
            .collapsible(false)
            .resizable(true)
            .open(&mut is_open)
            .show(context, |ui| {
                ui.set_min_width(390.0);
                ui.label("Give this combination a name.");
                ui.add_space(8.0);
                ui.label(egui::RichText::new("PROFILE NAME").size(9.5).strong());
                ui.add(
                    egui::TextEdit::singleline(&mut self.new_profile_name)
                        .hint_text("e.g. Creative workspace")
                        .desired_width(f32::INFINITY),
                );
                ui.add_space(7.0);
                ui.label(egui::RichText::new("DESCRIPTION").size(9.5).strong());
                ui.add(
                    egui::TextEdit::singleline(&mut self.new_profile_description)
                        .hint_text("Optional note")
                        .desired_width(f32::INFINITY),
                );
                ui.add_space(12.0);
                eyebrow(ui, "PROGRAMS IN THIS PROFILE", colors.text_muted);
                ui.add_space(5.0);
                egui::ScrollArea::vertical()
                    .max_height(240.0)
                    .show(ui, |ui| {
                        for program in &programs {
                            let mut selected = self.new_profile_program_ids.contains(&program.id);
                            if ui.checkbox(&mut selected, &program.name).changed() {
                                if selected {
                                    self.new_profile_program_ids.push(program.id.clone());
                                } else {
                                    self.new_profile_program_ids.retain(|id| id != &program.id);
                                }
                            }
                        }
                    });
                ui.add_space(9.0);
                muted_text(
                    ui,
                    if self.new_profile_program_ids.is_empty() {
                        "No programs selected"
                    } else {
                        "Programs selected for this profile"
                    },
                    colors.text_muted,
                );
                if let Some(error) = self.profile_error.as_deref() {
                    ui.add_space(6.0);
                    ui.colored_label(colors.error.to_color32(), error);
                }
                ui.add_space(11.0);
                ui.horizontal(|ui| {
                    if styled_button(ui, "Create profile", ButtonKind::Primary, colors).clicked() {
                        create_requested = true;
                    }
                    if styled_button(ui, "Cancel", ButtonKind::Secondary, colors).clicked() {
                        cancel_requested = true;
                    }
                });
            });

        if cancel_requested {
            is_open = false;
        }
        self.add_profile_dialog_open = is_open;
        if create_requested {
            self.commit_new_profile();
        }
    }

    fn draw_status_bar(&self, ui: &mut egui::Ui) {
        let colors = self.tokens();

        egui::Panel::bottom("sakutei_operation_bar")
            .resizable(false)
            .frame(edge_safe_panel_frame(colors))
            .show(ui, |ui| {
                glass_panel_frame(
                    colors,
                    if colors.is_dark {
                        egui::Margin::symmetric(24, 12)
                    } else {
                        egui::Margin::symmetric(18, 8)
                    },
                    colors.accent,
                )
                .show(
                    ui,
                    |ui| {
                        ui.horizontal(|ui| {
                            status_pill(ui, "PERSONAL WORKSPACE", StatusTone::Neutral, colors);
                            ui.add_space(8.0);
                            ui.label(cached_text(
                                "Your programs and profiles are saved locally.",
                                10.5,
                                colors.text_secondary,
                                false,
                            ));

                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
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

    fn draw_add_item_dialog(&mut self, context: &egui::Context) {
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

    fn draw_workspace(&mut self, ui: &mut egui::Ui) {
        egui::CentralPanel::default()
            .frame(egui::Frame::NONE.inner_margin(if self.tokens().is_dark {
                egui::Margin::symmetric(56, 46)
            } else {
                egui::Margin::symmetric(32, 28)
            }))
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

    fn draw_home(&mut self, ui: &mut egui::Ui) {
        match self.active_section {
            WorkspaceSection::Suggested => self.draw_programs_section(ui, false),
            WorkspaceSection::UserPrograms => self.draw_programs_section(ui, true),
            WorkspaceSection::SuggestedProfiles => self.draw_suggested_profiles(ui),
            WorkspaceSection::MyProfiles => self.draw_my_profiles(ui),
        }
    }

    fn draw_programs_section(&mut self, ui: &mut egui::Ui, user_programs: bool) {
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
        ui.add_space(if colors.is_dark { 32.0 } else { 23.0 });

        let entries = if user_programs {
            self.user_items.clone()
        } else {
            self.default_items.clone()
        };
        let mut visible_count = 0usize;
        let mut selected_after_render = None;

        for entry in &entries {
            visible_count += 1;
            if self.draw_library_row(ui, entry, user_programs) {
                selected_after_render = Some(entry.id.clone());
            }
            ui.add_space(if colors.is_dark { 11.0 } else { 9.0 });
        }

        if let Some(id) = selected_after_render {
            self.selected_item_id = Some(id);
            self.selected_profile_id = None;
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

    fn draw_suggested_profiles(&self, ui: &mut egui::Ui) {
        let colors = self.tokens();
        eyebrow(ui, "SAKUTEI  /  PROFILES", colors.accent);
        ui.add_space(7.0);
        ui.label(
            egui::RichText::new("Suggested Profiles")
                .size(29.0)
                .strong()
                .color(colors.text_primary.to_color32()),
        );
        ui.add_space(5.0);
        body_text(
            ui,
            "Curated combinations for different ways of using your Windows desktop.",
            colors.text_secondary,
        );
        ui.add_space(24.0);
        self.draw_empty_state(
            ui,
            "Curated profiles are coming later",
            "This space is reserved for profiles prepared by SAKUTEI. It will be populated when the profile catalogue and its functionality are defined.",
        );
    }

    fn draw_my_profiles(&mut self, ui: &mut egui::Ui) {
        let colors = self.tokens();
        ui.horizontal(|ui| {
            ui.vertical(|ui| {
                eyebrow(ui, "SAKUTEI  /  PROFILES", colors.accent);
                ui.add_space(7.0);
                ui.label(
                    egui::RichText::new("My Profiles")
                        .size(29.0)
                        .strong()
                        .color(colors.text_primary.to_color32()),
                );
                ui.add_space(5.0);
                body_text(
                    ui,
                    "Create and save your own combinations of desktop programs.",
                    colors.text_secondary,
                );
            });
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if styled_button(ui, "New profile", ButtonKind::Primary, colors).clicked() {
                    self.add_profile_dialog_open = true;
                    self.profile_error = None;
                }
                ui.label(
                    egui::RichText::new(format!("{} SAVED", self.saved_profiles.len()))
                        .size(9.5)
                        .strong()
                        .color(colors.text_muted.to_color32()),
                );
            });
        });
        ui.add_space(23.0);

        let profiles = self.saved_profiles.clone();
        let mut selected_after_render = None;
        for profile in &profiles {
            if self.draw_profile_row(ui, profile) {
                selected_after_render = Some(profile.id.clone());
            }
            ui.add_space(10.0);
        }

        if let Some(id) = selected_after_render {
            self.selected_profile_id = Some(id);
            self.selected_item_id = None;
        }

        if self.saved_profiles.is_empty() {
            self.draw_empty_state(
                ui,
                "Your profile collection starts here",
                "Combine the programs you use into named desktop setups. Profiles are stored in your local SAKUTEI config and stay on this device.",
            );
            ui.add_space(12.0);
            if styled_button(ui, "Create your first profile", ButtonKind::Primary, colors).clicked()
            {
                self.add_profile_dialog_open = true;
                self.profile_error = None;
            }
        }

        if let Some(error) = self.profile_error.as_deref() {
            ui.add_space(10.0);
            ui.colored_label(colors.error.to_color32(), error);
        }
    }

    fn draw_empty_state(&self, ui: &mut egui::Ui, title: &str, description: &str) {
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

    fn draw_profile_row(&self, ui: &mut egui::Ui, profile: &UserProfile) -> bool {
        let colors = self.tokens();
        let selected = self.selected_profile_id.as_deref() == Some(profile.id.as_str());
        let fill = if selected {
            glass_color(colors.selection, if colors.is_dark { 146 } else { 196 })
        } else {
            glass_color(
                colors.surface_elevated,
                if colors.is_dark { 126 } else { 178 },
            )
        };
        let frame = egui::Frame::new()
            .fill(fill)
            .stroke(Stroke::new(
                if selected { 1.1 } else { 0.7 },
                glass_color(
                    if selected {
                        colors.focus_ring
                    } else {
                        colors.border_subtle
                    },
                    if selected { 150 } else { 82 },
                ),
            ))
            .corner_radius(egui::CornerRadius::same(17))
            .inner_margin(egui::Margin::symmetric(16, 13))
            .show(ui, |ui| {
                ui.set_min_height(58.0);
                ui.horizontal(|ui| {
                    ui.vertical(|ui| {
                        ui.label(
                            egui::RichText::new(&profile.name)
                                .size(16.0)
                                .strong()
                                .color(colors.text_primary.to_color32()),
                        );
                        ui.add_space(3.0);
                        ui.label(
                            egui::RichText::new(if profile.description.is_empty() {
                                "Personal desktop profile"
                            } else {
                                &profile.description
                            })
                            .size(11.0)
                            .color(colors.text_secondary.to_color32()),
                        );
                    });
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.label(
                            egui::RichText::new(format!("{} PROGRAMS", profile.program_ids.len()))
                                .size(9.5)
                                .strong()
                                .color(colors.accent.to_color32()),
                        );
                    });
                });
            });
        let response = ui.interact(
            frame.response.rect,
            ui.scope_id()
                .with(("sakutei-profile-row", profile.id.as_str())),
            egui::Sense::click(),
        );
        response.clicked()
    }

    fn draw_library_row(
        &self,
        ui: &mut egui::Ui,
        entry: &LibraryEntry,
        is_user_entry: bool,
    ) -> bool {
        if self.tokens().is_dark {
            return self.draw_dark_library_row(ui, entry);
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

    fn draw_dark_library_row(
        &self,
        ui: &mut egui::Ui,
        entry: &LibraryEntry,
    ) -> bool {
        let colors = self.tokens();
        let selected = self.selected_item_id.as_deref() == Some(entry.id.as_str());
        let row = egui::Frame::new()
            .fill(if selected {
                glass_color(colors.selection, 58)
            } else {
                egui::Color32::TRANSPARENT
            })
            .stroke(Stroke::NONE)
            .corner_radius(egui::CornerRadius::same(20))
            .inner_margin(egui::Margin::symmetric(28, 15))
            .show(ui, |ui| {
                ui.set_min_width((ui.available_width() - 1.0).max(1.0));
                ui.set_min_height(54.0);
                ui.horizontal(|ui| {
                    let initials = entry
                        .name
                        .split_whitespace()
                        .filter_map(|word| word.chars().next())
                        .take(2)
                        .collect::<String>()
                        .to_uppercase();
                    let (mark_rect, _) =
                        ui.allocate_exact_size(egui::vec2(42.0, 42.0), egui::Sense::hover());
                    ui.painter().rect_filled(
                        mark_rect,
                        egui::CornerRadius::same(12),
                        glass_color(colors.accent, 34),
                    );
                    ui.painter().text(
                        mark_rect.center(),
                        egui::Align2::CENTER_CENTER,
                        if initials.is_empty() {
                            "•".to_owned()
                        } else {
                            initials
                        },
                        egui::FontId::proportional(13.5),
                        colors.accent.to_color32(),
                    );
                    ui.add_space(18.0);
                    ui.vertical(|ui| {
                        ui.add(
                            egui::Label::new(
                                egui::RichText::new(&entry.name)
                                    .size(14.5)
                                    .strong()
                                    .color(colors.text_primary.to_color32()),
                            )
                            .truncate(),
                        );
                        ui.add(
                            egui::Label::new(
                                egui::RichText::new(&entry.description)
                                    .size(12.0)
                                    .color(colors.text_secondary.to_color32()),
                            )
                            .truncate(),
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
                egui::CornerRadius::same(20),
                Stroke::new(0.55, glass_color(colors.focus_ring, 48)),
                egui::StrokeKind::Inside,
            );
        }
        if selected {
            let indicator = egui::Rect::from_min_max(
                egui::pos2(row.response.rect.left() + 2.0, row.response.rect.top() + 20.0),
                egui::pos2(row.response.rect.left() + 4.5, row.response.rect.bottom() - 20.0),
            );
            ui.painter().rect_filled(
                indicator,
                egui::CornerRadius::same(2),
                glass_color(colors.accent, 190),
            );
        }

        response.clicked()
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
            tint_alpha: 74,
            gradient_top_alpha: 38,
            gradient_bottom_alpha: 30,
            border_alpha: 54,
            specular_alpha: 112,
            accent_alpha: 48,
            inner_glow_alpha: 36,
            blur_tint_alpha: 0.32,
            vibrancy: 1.12,
            prism_intensity: 0.08,
            dispersion_scale: 0.78,
            refraction_scale: 0.92,
            shadow_alpha: 76,
            contact_shadow_alpha: 100,
        },
        ThemeId::Hinoki => DarkGlassProfile {
            tint_alpha: 76,
            gradient_top_alpha: 40,
            gradient_bottom_alpha: 32,
            border_alpha: 52,
            specular_alpha: 108,
            accent_alpha: 45,
            inner_glow_alpha: 34,
            blur_tint_alpha: 0.34,
            vibrancy: 1.10,
            prism_intensity: 0.07,
            dispersion_scale: 0.56,
            refraction_scale: 0.82,
            shadow_alpha: 80,
            contact_shadow_alpha: 104,
        },
        ThemeId::Suiren => DarkGlassProfile {
            tint_alpha: 72,
            gradient_top_alpha: 38,
            gradient_bottom_alpha: 28,
            border_alpha: 56,
            specular_alpha: 116,
            accent_alpha: 50,
            inner_glow_alpha: 40,
            blur_tint_alpha: 0.30,
            vibrancy: 1.12,
            prism_intensity: 0.08,
            dispersion_scale: 0.88,
            refraction_scale: 0.96,
            shadow_alpha: 72,
            contact_shadow_alpha: 94,
        },
        ThemeId::Matcha | ThemeId::Fuji | ThemeId::Kohaku => return None,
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
    let matcha_light = definition.id == ThemeId::Matcha;
    let accent_glow = if let Some(profile) = dark_profile {
        colors.accent_hover.to_rgba(profile.accent_alpha)
    } else {
        egui::Color32::from_rgba_unmultiplied(accent.r(), accent.g(), accent.b(), 60)
    };

    if let Some(profile) = dark_profile {
        let panel_mid = mix_color32(
            colors.surface.to_color32(),
            colors.background.to_color32(),
            0.18,
        );
        let panel_top = mix_color32(
            colors.surface_elevated.to_color32(),
            colors.accent_hover.to_color32(),
            0.025,
        );
        let panel_bottom = mix_color32(
            colors.background_secondary.to_color32(),
            colors.accent.to_color32(),
            0.02,
        );
        surface.tint = with_alpha(panel_mid, profile.tint_alpha);
        surface.gradient_top = with_alpha(panel_top, profile.gradient_top_alpha);
        surface.gradient_bottom = with_alpha(panel_bottom, profile.gradient_bottom_alpha);
        surface.border = colors.accent_hover.to_rgba(profile.border_alpha);
        surface.specular_top =
            egui::Color32::from_rgba_unmultiplied(250, 252, 255, profile.specular_alpha);
        surface.inner_glow = colors.accent_hover.to_rgba(profile.inner_glow_alpha);
    } else if matcha_light {
        surface.tint = egui::Color32::from_rgba_unmultiplied(244, 249, 237, 142);
        surface.gradient_top = egui::Color32::from_rgba_unmultiplied(255, 255, 251, 226);
        surface.gradient_bottom = egui::Color32::from_rgba_unmultiplied(220, 233, 207, 104);
        surface.border = colors.accent.to_rgba(54);
        surface.specular_top = egui::Color32::from_rgba_unmultiplied(255, 255, 255, 204);
        surface.inner_glow = colors.accent_hover.to_rgba(42);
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
    surface.border_width = if dark_profile.is_some() {
        1.25
    } else if matcha_light {
        0.88
    } else {
        0.75
    };
    surface.prism_intensity = dark_profile.map_or(
        if matcha_light {
            if floating { 0.18 } else { 0.12 }
        } else if floating {
            0.24
        } else {
            0.16
        },
        |profile| profile.prism_intensity,
    );
    surface.vibrancy = dark_profile.map_or(if matcha_light { 1.12 } else { 1.16 }, |profile| {
        profile.vibrancy
    });
    surface.refraction_strength = refraction
        * dark_profile.map_or(if matcha_light { 0.92 } else { 1.0 }, |profile| {
            profile.refraction_scale
        });
    surface.chromatic_dispersion = dispersion
        * dark_profile.map_or(if matcha_light { 0.84 } else { 1.0 }, |profile| {
            profile.dispersion_scale
        });
    surface.grain_intensity = if dark_profile.is_some() {
        0.0015
    } else if matcha_light {
        0.003
    } else {
        0.006
    };
    surface.blur_tint_alpha = dark_profile
        .map_or(if matcha_light { 0.68 } else { 0.58 }, |profile| {
            profile.blur_tint_alpha
        });
    surface.shadow = if floating {
        egui::Shadow {
            offset: [0, 12],
            blur: 32,
            spread: 0,
            color: egui::Color32::from_rgba_unmultiplied(
                0,
                0,
                0,
                dark_profile.map_or(if matcha_light { 22 } else { 28 }, |profile| {
                    profile.shadow_alpha
                }),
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
                dark_profile.map_or(if matcha_light { 24 } else { 18 }, |profile| {
                    profile.contact_shadow_alpha
                }),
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

    let primary_strength = if is_dark { 0.10 } else { 0.15 };
    let secondary_strength = if is_dark { 0.065 } else { 0.10 };
    let tertiary_strength = if is_dark { 0.025 } else { 0.055 };

    let (detail_center, detail_radius, detail_strength, soft_center, soft_radius, soft_strength) =
        match definition.id {
            ThemeId::Sora => (
                [0.72, 0.62],
                [0.30, 0.38],
                0.055,
                [0.18, 0.26],
                [0.34, 0.30],
                0.03,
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
                0.05,
                [0.23, 0.22],
                [0.30, 0.34],
                0.03,
            ),
            ThemeId::Suiren => (
                [0.24, 0.27],
                [0.30, 0.34],
                0.06,
                [0.81, 0.76],
                [0.34, 0.30],
                0.035,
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
        self.draw_add_item_dialog(&context);
        self.draw_add_profile_dialog(&context);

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

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum WorkspaceSection {
    Suggested,
    UserPrograms,
    SuggestedProfiles,
    MyProfiles,
}

fn section_nav_item(
    ui: &mut egui::Ui,
    label: &str,
    glyph: &str,
    selected: bool,
    tokens: ThemeTokens,
) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(
        egui::vec2(
            ui.available_width(),
            if tokens.is_dark { 48.0 } else { 43.0 },
        ),
        egui::Sense::click(),
    );
    let painter = ui.painter();

    if selected {
        painter.rect_filled(
            rect.shrink(0.5),
            egui::CornerRadius::same(12),
            glass_color(tokens.accent, if tokens.is_dark { 58 } else { 30 }),
        );
        painter.rect_stroke(
            rect.shrink(0.5),
            egui::CornerRadius::same(12),
            Stroke::new(
                0.8,
                glass_color(tokens.focus_ring, if tokens.is_dark { 96 } else { 82 }),
            ),
            egui::StrokeKind::Inside,
        );
        painter.rect_filled(
            egui::Rect::from_min_size(
                egui::pos2(rect.left() + 1.0, rect.top() + 10.0),
                egui::vec2(2.5, rect.height() - 20.0),
            ),
            egui::CornerRadius::same(2),
            tokens.accent.to_color32(),
        );
    }

    let icon_center = egui::pos2(rect.left() + 23.0, rect.center().y);
    painter.circle_filled(
        icon_center,
        12.0,
        glass_color(
            tokens.accent,
            if selected {
                if tokens.is_dark { 72 } else { 55 }
            } else if tokens.is_dark {
                30
            } else {
                20
            },
        ),
    );
    painter.text(
        icon_center,
        egui::Align2::CENTER_CENTER,
        glyph,
        egui::FontId::proportional(14.0),
        if selected {
            tokens.text_primary.to_color32()
        } else {
            tokens.text_muted.to_color32()
        },
    );
    painter.text(
        egui::pos2(rect.left() + 45.0, rect.center().y),
        egui::Align2::LEFT_CENTER,
        label,
        egui::FontId::proportional(12.5),
        if selected {
            tokens.text_primary.to_color32()
        } else {
            tokens.text_secondary.to_color32()
        },
    );
    response
}

fn inspector_meta_row(ui: &mut egui::Ui, label: &str, value: &str, tokens: ThemeTokens) {
    ui.horizontal(|ui| {
        ui.label(
            egui::RichText::new(label)
                .size(10.0)
                .color(tokens.text_muted.to_color32()),
        );
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.label(
                egui::RichText::new(value)
                    .size(10.5)
                    .color(tokens.text_secondary.to_color32()),
            );
        });
    });
    ui.add_space(5.0);
    ui.separator();
    ui.add_space(7.0);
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
        for theme_id in [ThemeId::Sora, ThemeId::Hinoki, ThemeId::Suiren] {
            assert!(
                dark_glass_profile(theme_id).is_some(),
                "{theme_id:?} must have a dark glass profile"
            );
        }
        assert!(dark_glass_profile(ThemeId::Fuji).is_none());
        assert!(dark_glass_profile(ThemeId::Kohaku).is_none());

        assert!(dark_glass_profile(ThemeId::Matcha).is_none());
        let profiles = [
            dark_glass_profile(ThemeId::Sora).unwrap(),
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
        assert!(
            profiles.iter().all(|profile| {
                profile.gradient_top_alpha <= 40
                    && profile.gradient_bottom_alpha <= 32
                    && profile.specular_alpha <= 116
                    && profile.accent_alpha <= 50
            }),
            "dark glass gradients and highlights must remain restrained"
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
