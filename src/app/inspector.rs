use super::*;

use crate::catalog::{CatalogEntry, CatalogSelectionKey, EntryOrigin};
use crate::integrations::{
    PackageArchitecture, ReleaseResolution, ReleaseResolutionStatus, format_epoch_utc,
};

impl SakuteiApp {
    pub(super) fn draw_inspector(&mut self, ui: &mut egui::Ui, screen_width: f32) {
        let colors = self.tokens();
        let width = WorkspaceLayout::for_screen_width(screen_width).inspector_width;
        let selected_id = self.selected_item_id.clone();
        let selected_program = selected_id.as_deref().and_then(|id| {
            self.default_items
                .iter()
                .chain(self.user_items.iter())
                .find(|entry| entry.id == id)
        });
        let is_user_program =
            selected_id.as_deref().is_some_and(|id| self.user_items.iter().any(|entry| entry.id == id));
        let mut open_website: Option<(String, bool)> = None;
        let mut remove_program = false;
        let mut request_release_refresh: Option<String> = None;
        let native_architecture = self.native_architecture;
        let architecture_error = self.architecture_error.as_deref();
        let release_results = &self.release_results;
        let release_in_flight = selected_id
            .as_deref()
            .zip(native_architecture)
            .is_some_and(|(id, architecture)| self.release_worker.is_in_flight(id, architecture));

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
                                inspector_meta_row(ui, "Category", category.display_name(), colors);
                            } else {
                                inspector_meta_row(ui, "Category", "Uncategorized", colors);
                            }
                            inspector_meta_row(ui, "Installation", "Not implemented in Stage 07", colors);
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
                            if is_user_program {
                                inspector_meta_row(ui, "Version", "Not tracked", colors);
                                inspector_meta_row(ui, "Compatibility", "Not assessed", colors);
                                ui.add_space(8.0);
                                muted_text(ui, "Release discovery is disabled for User Programs.", colors.text_muted);
                            } else {
                                request_release_refresh = draw_release_discovery(
                                    ui,
                                    entry,
                                    release_results,
                                    native_architecture,
                                    architecture_error,
                                    release_in_flight,
                                    colors,
                                );
                            }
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

        if let Some(catalog_id) = request_release_refresh {
            let _ = self.request_release_check(&catalog_id, true);
            ui.ctx().request_repaint();
        }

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
            && let Some(id) = selected_id.as_deref()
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
                ) {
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


fn draw_release_discovery(
    ui: &mut egui::Ui,
    entry: &CatalogEntry,
    results: &std::collections::HashMap<String, ReleaseResolution>,
    architecture: Option<PackageArchitecture>,
    architecture_error: Option<&str>,
    in_flight: bool,
    colors: ThemeTokens,
) -> Option<String> {
    ui.add_space(4.0);
    ui.separator();
    ui.add_space(10.0);
    eyebrow(ui, "RELEASE DISCOVERY", colors.text_muted);
    ui.add_space(7.0);

    let eligible = matches!(
        entry.id.as_str(),
        "rainmeter" | "translucenttb" | "windynamicdesktop"
    );
    if !eligible {
        status_pill(ui, "INTEGRATION PENDING REVIEW", StatusTone::Information, colors);
        inspector_meta_row(ui, "Version", "Pending source review", colors);
        inspector_meta_row(ui, "Installation", "Unavailable", colors);
        muted_text(
            ui,
            "No release resolver or package candidate is enabled for this integration.",
            colors.text_muted,
        );
        return None;
    }

    let (repository, classification) = match entry.id.as_str() {
        "rainmeter" => ("rainmeter/rainmeter", "Automatic setup requires elevation"),
        "translucenttb" => ("TranslucentTB/TranslucentTB", "Per-user MSIX path reviewed"),
        "windynamicdesktop" => ("t1m0thyj/WinDynamicDesktop", "Per-user setup path reviewed"),
        _ => unreachable!(),
    };
    inspector_meta_row(ui, "Source", repository, colors);
    inspector_meta_row(ui, "Path", classification, colors);

    let result = results.get(&entry.id);
    if let Some(result) = result {
        let tone = match result.status {
            ReleaseResolutionStatus::Fresh | ReleaseResolutionStatus::Cached => StatusTone::Success,
            ReleaseResolutionStatus::Stale => StatusTone::Warning,
            ReleaseResolutionStatus::Unavailable | ReleaseResolutionStatus::Error => StatusTone::Error,
            ReleaseResolutionStatus::HoldForReview => StatusTone::Information,
        };
        status_pill(ui, result.status.label(), tone, colors);
        if let Some(release) = result.release.as_ref() {
            inspector_meta_row(ui, "Latest stable", &release.version, colors);
            inspector_meta_row(ui, "Release tag", &release.tag, colors);
            inspector_meta_row(
                ui,
                "Metadata retrieved",
                &format_epoch_utc(release.retrieved_at_epoch),
                colors,
            );
            inspector_meta_row(ui, "Published", &release.published_at, colors);
            inspector_meta_row(ui, "Created", &release.created_at, colors);
            inspector_meta_row(ui, "Updated", &release.updated_at, colors);
            if let Some(candidate) = result.candidate.as_ref() {
                inspector_meta_row(
                    ui,
                    "Architecture",
                    candidate.architecture.display_name(),
                    colors,
                );
                inspector_meta_row(ui, "Package", &candidate.asset.name, colors);
                inspector_meta_row(ui, "Format", candidate.format.display_name(), colors);
                inspector_meta_row(
                    ui,
                    "Expected SHA-256",
                    &candidate.integrity.value,
                    colors,
                );
            } else {
                inspector_meta_row(ui, "Package", "Not resolved", colors);
            }
            if let Some(identity) = result
                .appinstaller
                .as_ref()
                .map(|feed| &feed.identity)
            {
                inspector_meta_row(ui, "MSIX identity", &identity.name, colors);
                inspector_meta_row(ui, "Publisher", &identity.publisher, colors);
                inspector_meta_row(ui, "MSIX version", &identity.version, colors);
                if result
                    .appinstaller
                    .as_ref()
                    .is_some_and(|feed| feed.force_update_from_any_version)
                {
                    muted_text(
                        ui,
                        "Publisher feed allows any-version updates; SAKUTEI does not apply or inherit that downgrade policy.",
                        colors.text_muted,
                    );
                }
            }
            inspector_meta_row(ui, "Release source", &release.release_url, colors);
        } else if let Some(error) = result.error.as_ref() {
            muted_text(ui, error.safe_message(), colors.error);
        }
        if let Some(checked) = result.last_checked_at {
            inspector_meta_row(ui, "Last check attempt", &format_epoch_utc(checked), colors);
        }
        if result.status == ReleaseResolutionStatus::Stale {
            muted_text(
                ui,
                "Cached release details are stale and cannot authorize an installation.",
                colors.warning,
            );
        }
    } else if in_flight {
        status_pill(ui, "CHECKING", StatusTone::Information, colors);
        muted_text(ui, "Checking the official repository and stable release metadata…", colors.text_muted);
    } else if architecture_error.is_some() {
        status_pill(ui, "ARCHITECTURE UNKNOWN", StatusTone::Error, colors);
        muted_text(
            ui,
            "Native Windows architecture could not be detected.",
            colors.error,
        );
    } else {
        status_pill(ui, "NOT CHECKED", StatusTone::Neutral, colors);
    }

    if let Some(architecture) = architecture {
        inspector_meta_row(ui, "Native architecture", architecture.display_name(), colors);
    }
    if in_flight {
        muted_text(ui, "A refresh for this integration is already running.", colors.text_muted);
        None
    } else {
        ui.add_space(7.0);
        styled_button(ui, "Check for updates", ButtonKind::Secondary, colors)
            .clicked()
            .then(|| entry.id.clone())
    }
}
