use eframe::egui;

use crate::{
    catalog::{CatalogSelectionKey, EntryOrigin},
    operations::{
        error::OperationError,
        model::{ExpectedSignerPolicy, OperationPlan, OperationState},
        worker::OperationWorkerMessage,
    },
};

use super::SakuteiApp;

impl SakuteiApp {
    pub(super) fn request_package_plan(&mut self, catalog_id: &str) {
        if self.design_preview {
            self.operation_details.insert(
                catalog_id.to_owned(),
                "Package acquisition is disabled in Design Preview.".to_owned(),
            );
            return;
        }
        let Some(architecture) = self.native_architecture else {
            self.operation_states.insert(catalog_id.to_owned(), OperationState::Blocked);
            self.operation_details.insert(
                catalog_id.to_owned(),
                self.architecture_error.clone().unwrap_or_else(|| "Native architecture is unknown.".to_owned()),
            );
            return;
        };
        let Some(entry) = self.default_items.iter().find(|entry| entry.id == catalog_id).cloned() else {
            self.operation_states.insert(catalog_id.to_owned(), OperationState::Blocked);
            self.operation_details.insert(catalog_id.to_owned(), OperationError::HoldForReview.to_string());
            return;
        };
        match self.operation_worker.request_plan(entry, architecture) {
            Ok(request_id) => {
                self.operation_requests.insert(request_id, catalog_id.to_owned());
                self.operation_states.insert(catalog_id.to_owned(), OperationState::PendingReview);
                self.operation_details.insert(
                    catalog_id.to_owned(),
                    "Force-refreshing the approved release source and validating package dependencies.".to_owned(),
                );
            }
            Err(error) => {
                self.operation_states.insert(catalog_id.to_owned(), OperationState::Blocked);
                self.operation_details.insert(catalog_id.to_owned(), error.to_string());
            }
        }
    }

    pub(super) fn confirm_package_download(&mut self, catalog_id: &str) {
        let Some(plan) = self.operation_plans.get(catalog_id).cloned() else {
            self.operation_details.insert(catalog_id.to_owned(), OperationError::ApprovalRequired.to_string());
            return;
        };
        if !plan.is_installable_candidate() {
            self.operation_states.insert(catalog_id.to_owned(), OperationState::Blocked);
            self.operation_details.insert(catalog_id.to_owned(), OperationError::SignerIdentityUnresolved.to_string());
            return;
        }

        match self.operation_worker.confirm_download(plan.clone()) {
            Ok(()) => {
                self.operation_details.insert(
                    catalog_id.to_owned(),
                    "Download confirmation submitted. Waiting for the worker to record consent before starting network access.".to_owned(),
                );
            }
            Err(error) => {
                let detail = format!("The confirmed operation could not be queued: {error}");
                self.operation_states.insert(catalog_id.to_owned(), OperationState::Failed);
                if let Some(item) = self.operation_items.get_mut(catalog_id) {
                    item.state = OperationState::Failed;
                    item.detail = detail.clone();
                }
                self.operation_details.insert(catalog_id.to_owned(), detail);
            }
        }
    }

    pub(super) fn cancel_package_operation(&mut self, catalog_id: &str) {
        let Some(plan) = self.operation_plans.get(catalog_id) else {
            self.operation_worker.discard_unconfirmed_plan(catalog_id);
            self.operation_states.insert(catalog_id.to_owned(), OperationState::Cancelled);
            self.operation_details.insert(catalog_id.to_owned(), "The unconfirmed review plan was discarded.".to_owned());
            return;
        };
        let active = matches!(
            self.operation_states.get(catalog_id),
            Some(
                OperationState::Queued
                    | OperationState::ResolvingSource
                    | OperationState::Downloading
                    | OperationState::VerifyingDigest
                    | OperationState::VerifyingSignature
                    | OperationState::VerifyingPackageIdentity
            )
        );
        if self.operation_worker.cancel_operation(&plan.id) {
            self.operation_details.insert(
                catalog_id.to_owned(),
                "Cancellation requested. Waiting for the worker to stop and remove partial files.".to_owned(),
            );
        } else if active {
            self.operation_details.insert(
                catalog_id.to_owned(),
                "The safe cancellation window has closed; verified artifacts are being finalized.".to_owned(),
            );
        } else if self.operation_states.get(catalog_id) == Some(&OperationState::AwaitingDownloadConfirmation) {
            match self.operation_worker.discard_plan(plan.id.clone(), catalog_id.to_owned()) {
                Ok(()) => {
                    self.operation_details.insert(
                        catalog_id.to_owned(),
                        "Discarding the unconfirmed review plan…".to_owned(),
                    );
                }
                Err(error) => {
                    self.operation_details.insert(catalog_id.to_owned(), error.to_string());
                }
            }
        } else {
            self.operation_worker.discard_unconfirmed_plan(catalog_id);
            self.operation_details.insert(
                catalog_id.to_owned(),
                "The review plan was discarded from this session.".to_owned(),
            );
        }
    }

    pub(super) fn poll_operation_messages(&mut self, context: &egui::Context) {
        let messages = self.operation_worker.poll();
        for message in messages {
            match message {
                OperationWorkerMessage::PlanReady {
                    request_id,
                    catalog_id,
                    result,
                } => {
                    self.operation_requests.remove(&request_id);
                    match result {
                        Ok(plan) => {
                            let installable = plan.is_installable_candidate();
                            let operation_id = plan.id.clone();
                            let still_selected = self.selected_programs.iter().any(|key| {
                                key.id == catalog_id && key.origin == EntryOrigin::BundledSuggested
                            });
                            if !still_selected {
                                if plan.is_installable_candidate() {
                                    if let Err(error) = self.operation_worker.discard_plan(
                                        plan.id.clone(),
                                        catalog_id.clone(),
                                    ) {
                                        self.operation_details.insert(catalog_id, error.to_string());
                                    }
                                } else {
                                    self.operation_worker.discard_unconfirmed_plan(&catalog_id);
                                }
                                continue;
                            }
                            self.operation_plans.insert(catalog_id.clone(), plan.clone());
                            let initial_state = if installable {
                                OperationState::AwaitingDownloadConfirmation
                            } else {
                                OperationState::Blocked
                            };
                            self.operation_items.insert(
                                catalog_id.clone(),
                                crate::operations::model::OperationItem {
                                    operation_id: operation_id.clone(),
                                    catalog_id: catalog_id.clone(),
                                    operation_type: plan.operation_type,
                                    state: initial_state,
                                    detail: if installable {
                                        "Review every source and package field. No download has started.".to_owned()
                                    } else {
                                        OperationError::SignerIdentityUnresolved.to_string()
                                    },
                                },
                            );
                            if installable {
                                self.operation_states.insert(
                                    catalog_id.clone(),
                                    OperationState::AwaitingDownloadConfirmation,
                                );
                                self.operation_details.insert(
                                    catalog_id,
                                    "Review every source and package field. No download has started.".to_owned(),
                                );
                            } else {
                                let detail = OperationError::SignerIdentityUnresolved.to_string();
                                self.operation_states.insert(catalog_id.clone(), OperationState::Blocked);
                                self.operation_details.insert(
                                    catalog_id,
                                    "Signer identity is not independently pinned. ".to_owned() + &detail,
                                );
                            }
                        }
                        Err(error) => {
                            let blocked = matches!(
                                &error,
                                OperationError::HoldForReview
                                    | OperationError::UserProgramBlocked
                                    | OperationError::StaleReleaseMetadata
                                    | OperationError::UnknownSource
                                    | OperationError::ArchitectureMismatch
                                    | OperationError::DependencyVerificationFailed
                                    | OperationError::SignerIdentityUnresolved
                                    | OperationError::PackageIdentityMismatch
                            );
                            self.operation_states.insert(
                                catalog_id.clone(),
                                if blocked { OperationState::Blocked } else { OperationState::Failed },
                            );
                            self.operation_details.insert(catalog_id, error.to_string());
                        }
                    }
                }
                OperationWorkerMessage::StateChanged {
                    operation_id: _,
                    catalog_id,
                    state,
                    detail,
                } => {
                    self.operation_states.insert(catalog_id.clone(), state);
                    if let Some(item) = self.operation_items.get_mut(&catalog_id) {
                        item.state = state;
                        item.detail = detail.clone();
                    }
                    self.operation_details.insert(catalog_id, detail);
                }
                OperationWorkerMessage::Progress(progress) => {
                    self.operation_progress.insert(
                        progress.operation_id.0.clone(),
                        progress,
                    );
                }
                OperationWorkerMessage::Completed(result) => {
                    let final_state = result.state;
                    let final_detail = if final_state == OperationState::ReadyForInstallation {
                        "Package downloaded and verified. No installation has been performed.".to_owned()
                    } else {
                        result.error.map_or_else(
                            || final_state.label().to_owned(),
                            |error| error.to_string(),
                        )
                    };
                    self.operation_states.insert(result.catalog_id.clone(), final_state);
                    if let Some(item) = self.operation_items.get_mut(&result.catalog_id) {
                        item.state = final_state;
                        item.detail = final_detail.clone();
                    }
                    self.operation_details.insert(result.catalog_id.clone(), final_detail);
                    self.operation_progress.remove(&result.operation_id.0);
                }
            }
        }
        if self.operation_worker.has_pending_work() {
            context.request_repaint_after(std::time::Duration::from_millis(200));
        }
    }

    pub(super) fn draw_operation_actions(
        &mut self,
        ui: &mut egui::Ui,
        key: &CatalogSelectionKey,
        colors: crate::theme::ThemeTokens,
    ) {
        let id = key.id.as_str();
        ui.add_space(2.0);
        if key.origin == EntryOrigin::UserOwned {
            ui.colored_label(
                colors.error.to_color32(),
                "BLOCKED — User Programs cannot create network or package operations.",
            );
            return;
        }
        if !matches!(id, "rainmeter" | "translucenttb" | "windynamicdesktop") {
            ui.colored_label(
                colors.text_muted.to_color32(),
                "BLOCKED — HOLD_FOR_REVIEW. Automated package acquisition is not approved.",
            );
            return;
        }

        let state = self.operation_states.get(id).copied();
        let detail = self.operation_details.get(id).cloned();
        let plan = self.operation_plans.get(id).cloned();

        if let Some(plan) = plan {
            ui.label(format!("Operation: {}", state.map_or("Review required", OperationState::label)));
            if let Some(detail) = detail.as_deref() {
                ui.label(egui::RichText::new(detail).small().color(colors.text_secondary.to_color32()));
            }
            self.draw_operation_plan(ui, &plan, colors);

            if state == Some(OperationState::AwaitingDownloadConfirmation) {
                if !plan.is_installable_candidate() {
                    ui.colored_label(colors.error.to_color32(), "BLOCKED — expected signer identity is unresolved.");
                } else if ui.button("Download & Verify").clicked() {
                    self.confirm_package_download(id);
                }
            } else if matches!(
                state,
                Some(
                    OperationState::Queued
                        | OperationState::ResolvingSource
                        | OperationState::Downloading
                        | OperationState::VerifyingDigest
                        | OperationState::VerifyingSignature
                        | OperationState::VerifyingPackageIdentity
                )
            ) {
                if let Some(progress) = self.operation_progress.values().find(|progress| progress.operation_id == plan.id) {
                    ui.label(format!(
                        "{} — {} / {} bytes — {}",
                        progress.phase.label(),
                        format_bytes(progress.downloaded_bytes),
                        format_bytes(progress.total_bytes),
                        progress.current_asset
                    ));
                    if progress.total_bytes > 0 {
                        ui.add(
                            egui::ProgressBar::new(
                                (progress.downloaded_bytes as f32 / progress.total_bytes as f32).clamp(0.0, 1.0)
                            )
                            .text(format!(
                                "{} / {}",
                                format_bytes(progress.downloaded_bytes),
                                format_bytes(progress.total_bytes)
                            )),
                        );
                    }
                }
                if ui.button("Cancel operation").clicked() {
                    self.cancel_package_operation(id);
                }
            } else if state == Some(OperationState::ReadyForInstallation) {
                ui.colored_label(colors.text_primary.to_color32(), "READY FOR INSTALLATION");
                ui.label("Package downloaded and verified. No installation has been performed.");
            } else if state == Some(OperationState::Blocked) {
                ui.colored_label(colors.error.to_color32(), "BLOCKED — pending security evidence.");
            } else if state == Some(OperationState::Failed) {
                ui.colored_label(colors.error.to_color32(), "FAILED — package is not available for installation.");
            } else if state == Some(OperationState::Cancelled) {
                ui.label("CANCELLED — partial package files were removed.");
            } else if state == Some(OperationState::Interrupted) {
                ui.label("INTERRUPTED — review the operation and confirm a new attempt.");
            }
            return;
        }

        if state == Some(OperationState::PendingReview) {
            ui.label(detail.unwrap_or_else(|| "Preparing fresh release information…".to_owned()));
            return;
        }

        if let Some(detail) = detail.as_deref() {
            ui.colored_label(
                if state == Some(OperationState::Failed) { colors.error.to_color32() } else { colors.text_muted.to_color32() },
                detail,
            );
        }
        let enabled = self.native_architecture.is_some() && !self.design_preview;
        if ui.add_enabled(enabled, egui::Button::new("Review package plan")).clicked() {
            self.request_package_plan(id);
        }
    }

    fn draw_operation_plan(
        &self,
        ui: &mut egui::Ui,
        plan: &OperationPlan,
        colors: crate::theme::ThemeTokens,
    ) {
        ui.separator();
        egui::Grid::new(("operation-plan", &plan.catalog_id))
            .num_columns(2)
            .spacing([8.0, 3.0])
            .show(ui, |ui| {
                operation_row(ui, "Publisher", &plan.publisher, colors);
                operation_row(ui, "Official source", &plan.canonical_source, colors);
                operation_row(ui, "Repository ID", &plan.repository_id.to_string(), colors);
                operation_row(ui, "Repository", &format!("{}/{} · ID {}", plan.repository_owner, plan.repository_name, plan.repository_id), colors);
                operation_row(ui, "Release", &format!("{} ({}) · ID {}", plan.release_tag, plan.version, plan.release_id), colors);
                operation_row(ui, "Published", &plan.release_published_at, colors);
                operation_row(ui, "Metadata retrieved (Unix epoch)", &plan.metadata_retrieved_at.to_string(), colors);
                operation_row(ui, "Architecture", plan.native_architecture.display_name(), colors);
                operation_row(ui, "Asset", &plan.primary_asset.asset_name, colors);
                operation_row(ui, "Asset URL", &plan.primary_asset.exact_url, colors);
                operation_row(ui, "Package type", plan.package_format.display_name(), colors);
                operation_row(ui, "Download size", &format_bytes(plan.total_download_bytes().unwrap_or(u64::MAX)), colors);
                operation_row(ui, "Expected SHA-256", &plan.primary_asset.expected_sha256, colors);
                operation_row(ui, "Digest provenance", &plan.primary_asset.digest_source, colors);
                let signer = match &plan.primary_asset.expected_signer {
                    ExpectedSignerPolicy::ExactSubject { common_name, organization, country } => {
                        format!("CN={common_name}; O={}; C={}", organization.as_deref().unwrap_or("not pinned"), country.as_deref().unwrap_or("not pinned"))
                    }
                    ExpectedSignerPolicy::Unresolved { reason } => format!("UNRESOLVED — {reason}"),
                };
                operation_row(ui, "Expected signer", &signer, colors);
                if let Some(identity) = plan.package_identity.as_ref() {
                    operation_row(
                        ui,
                        "Package identity",
                        &format!("{} · {} · {}", identity.name, identity.publisher, identity.version),
                        colors,
                    );
                }
                operation_row(ui, "Installation scope", &plan.install_scope, colors);
                operation_row(ui, "Elevation in later install stage", if plan.elevation_required { "Required" } else { "Not expected" }, colors);
            });
        if !plan.dependencies.is_empty() {
            ui.label(egui::RichText::new("Required verified dependencies").strong());
            for dependency in &plan.dependencies {
                ui.label(format!(
                    "{} {} — {} — {} — {} bytes",
                    dependency.identity.name,
                    dependency.identity.version,
                    dependency.identity.publisher,
                    dependency.architecture.display_name(),
                    dependency.asset.size_bytes
                ));
                ui.label(egui::RichText::new(format!(
                    "Asset: {} · SHA-256 {}",
                    dependency.asset.asset_name,
                    dependency.asset.expected_sha256
                )).small().color(colors.text_secondary.to_color32()));
                ui.label(egui::RichText::new(dependency.asset.exact_url.as_str()).small().color(colors.text_muted.to_color32()));
                ui.label(egui::RichText::new(format!(
                    "Digest provenance: {}",
                    dependency.asset.digest_source
                )).small().color(colors.text_muted.to_color32()));
                let signer = match &dependency.asset.expected_signer {
                    ExpectedSignerPolicy::ExactSubject { common_name, organization, country } => {
                        format!(
                            "Expected signer: CN={common_name}; O={}; C={}",
                            organization.as_deref().unwrap_or("not pinned"),
                            country.as_deref().unwrap_or("not pinned")
                        )
                    }
                    ExpectedSignerPolicy::Unresolved { reason } => format!("Expected signer UNRESOLVED: {reason}"),
                };
                ui.label(egui::RichText::new(signer).small().color(colors.text_muted.to_color32()));
            }
        }
        for effect in &plan.known_system_effects {
            ui.label(egui::RichText::new(format!("Known effect: {effect}")).small().color(colors.text_secondary.to_color32()));
        }
        for concern in &plan.configuration_concerns {
            ui.label(egui::RichText::new(format!("Data/configuration: {concern}")).small().color(colors.text_secondary.to_color32()));
        }
        if plan.force_update_from_any_version {
            ui.colored_label(colors.error.to_color32(), "The AppInstaller feed requests ForceUpdateFromAnyVersion; SAKUTEI records but does not honor this flag.");
        }
        ui.label(egui::RichText::new("Download confirmation authorizes acquisition and verification only. It does not authorize installer execution.").small().color(colors.text_muted.to_color32()));
        ui.separator();
    }
}

fn operation_row(
    ui: &mut egui::Ui,
    label: &str,
    value: &str,
    colors: crate::theme::ThemeTokens,
) {
    ui.label(egui::RichText::new(label).small().color(colors.text_muted.to_color32()));
    ui.label(egui::RichText::new(value).small().color(colors.text_primary.to_color32()));
    ui.end_row();
}

fn format_bytes(bytes: u64) -> String {
    if bytes >= 1024 * 1024 {
        format!("{:.1} MiB", bytes as f64 / (1024.0 * 1024.0))
    } else if bytes >= 1024 {
        format!("{:.1} KiB", bytes as f64 / 1024.0)
    } else {
        format!("{bytes} B")
    }
}
