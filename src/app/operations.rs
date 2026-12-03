use std::path::Path;

use eframe::egui;

use crate::{
    catalog::{CatalogSelectionKey, EntryOrigin},
    operations::{
        error::OperationError,
        model::{ExpectedSignerPolicy, OperationPlan, OperationState, SignatureVerification},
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

        if let Err(error) = self.database.confirm_operation_journal(&plan.id) {
            self.operation_details.insert(
                catalog_id.to_owned(),
                format!("Could not persist download confirmation: {error}"),
            );
            return;
        }

        match self.operation_worker.confirm_download(plan.clone()) {
            Ok(()) => {
                self.operation_states.insert(catalog_id.to_owned(), OperationState::Queued);
                if let Some(item) = self.operation_items.get_mut(catalog_id) {
                    item.state = OperationState::Queued;
                    item.detail = "Download & Verify confirmed.".to_owned();
                }
                self.operation_details.insert(
                    catalog_id.to_owned(),
                    "Download & Verify confirmed. No installer execution is authorized.".to_owned(),
                );
            }
            Err(error) => {
                let detail = format!("The confirmed operation could not be queued: {error}");
                let _ = self.database.transition_operation_journal(
                    &plan.id,
                    OperationState::Failed,
                    "QUEUE_FAILED",
                    &detail,
                    Some("QUEUE_FAILED"),
                );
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
        } else {
            self.operation_worker.discard_unconfirmed_plan(catalog_id);
            self.operation_details.insert(
                catalog_id.to_owned(),
                "The unconfirmed plan was discarded.".to_owned(),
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
                            if let Err(error) = self.database.create_operation_journal(&plan) {
                                self.operation_states.insert(catalog_id.clone(), OperationState::Failed);
                                self.operation_details.insert(
                                    catalog_id.clone(),
                                    format!("The operation journal could not be created: {error}"),
                                );
                                self.operation_worker.discard_unconfirmed_plan(&catalog_id);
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
                                let _ = self.database.transition_operation_journal(
                                    &operation_id,
                                    OperationState::Blocked,
                                    "SIGNER_POLICY_UNRESOLVED",
                                    &detail,
                                    Some("SIGNER_IDENTITY_UNRESOLVED"),
                                );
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
                    operation_id,
                    catalog_id,
                    state,
                    detail,
                } => {
                    let current = self.database.operation_state(&operation_id).ok().flatten();
                    if state == OperationState::ReadyForInstallation {
                        // READY is persisted only after the Completed message has
                        // successfully committed every digest and signature record.
                        continue;
                    }
                    if current.is_some_and(|current| current != state) {
                        let event_code = state.as_str();
                        let error_code = matches!(state, OperationState::Failed | OperationState::Blocked)
                            .then_some(event_code);
                        if let Err(error) = self.database.transition_operation_journal(
                            &operation_id,
                            state,
                            event_code,
                            &detail,
                            error_code,
                        ) {
                            self.operation_details.insert(
                                catalog_id.clone(),
                                format!("Operation journal update failed: {error}"),
                            );
                            let _ = self.operation_worker.cancel_operation(&operation_id);
                        }
                    }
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
                    let mut final_state = result.state;
                    let mut final_detail = result.error.as_ref().map_or_else(
                        || result.state.label().to_owned(),
                        |error| error.to_string(),
                    );
                    let mut cleanup_succeeded = result.cleanup_succeeded;
                    if result.state == OperationState::ReadyForInstallation {
                        let persisted = result
                            .package
                            .as_ref()
                            .is_some_and(|package| self.persist_verification_result(&result.operation_id, package));
                        if persisted {
                            if let Err(error) = self.database.transition_operation_journal(
                                &result.operation_id,
                                OperationState::ReadyForInstallation,
                                "PACKAGE_VERIFIED",
                                "All package bytes, publisher signatures, package identity and dependencies passed verification. No installation occurred.",
                                None,
                            ) {
                                if let Some(package) = result.package.as_ref()
                                    && let Some(parent) = package.artifacts.first().and_then(|artifact| artifact.path.parent())
                                {
                                    cleanup_succeeded = crate::operations::download::cleanup_staging_directory(parent);
                                }
                                let _ = self.database.transition_operation_journal(
                                    &result.operation_id,
                                    OperationState::Failed,
                                    "JOURNAL_FAILURE",
                                    "Verification evidence could not be durably recorded; staged artifacts were discarded.",
                                    Some("JOURNAL_FAILURE"),
                                );
                                final_state = OperationState::Failed;
                                final_detail = format!("Operation journal failure: {error}");
                            } else {
                                final_detail = "Package downloaded and verified. No installation has been performed.".to_owned();
                            }
                        } else {
                            if let Some(package) = result.package.as_ref()
                                && let Some(parent) = package.artifacts.first().and_then(|artifact| artifact.path.parent())
                            {
                                cleanup_succeeded = crate::operations::download::cleanup_staging_directory(parent);
                            }
                            let _ = self.database.transition_operation_journal(
                                &result.operation_id,
                                OperationState::Failed,
                                "VERIFICATION_EVIDENCE_FAILURE",
                                "Not all verification evidence could be stored. The staged package was discarded.",
                                Some("JOURNAL_FAILURE"),
                            );
                            final_state = OperationState::Failed;
                            final_detail = "Verification evidence could not be saved. Package discarded.".to_owned();
                        }
                    }
                    let _ = self.database.set_operation_cleanup_result(
                        &result.operation_id,
                        cleanup_succeeded,
                    );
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

    fn persist_verification_result(
        &self,
        operation_id: &crate::operations::model::OperationId,
        package: &crate::operations::model::VerifiedPackage,
    ) -> bool {
        let Some(primary) = package.artifacts.first() else {
            return false;
        };
        if package.signatures.len() < package.artifacts.len() {
            return false;
        }
        let Some(primary_signature) = package.signatures.first() else {
            return false;
        };
        let subject = signature_subject(primary_signature);
        let thumbprint = primary_signature.sha256_thumbprint.as_deref().unwrap_or_default();
        if self.database.record_operation_verification(
            operation_id,
            primary.actual_sha256.as_deref().unwrap_or_default(),
            &primary.path,
            &subject,
            thumbprint,
            primary_signature.revocation_checked,
        ).is_err() {
            return false;
        }

        for (index, artifact) in package.artifacts.iter().skip(1).enumerate() {
            let Some(signature) = package.signatures.get(index + 1) else {
                return false;
            };
            if self.database.record_dependency_verification(
                operation_id,
                index,
                artifact.actual_sha256.as_deref().unwrap_or_default(),
                &artifact.path,
                signature.sha256_thumbprint.as_deref().unwrap_or_default(),
            ).is_err() {
                return false;
            }
        }

        let dependency_count = package.artifacts.len().saturating_sub(1);
        for (index, signature) in package.signatures.iter().enumerate() {
            let role = if index == 0 {
                "PRIMARY"
            } else if index <= dependency_count {
                "DEPENDENCY"
            } else {
                "BUNDLE_INNER"
            };
            if self.database.record_operation_signature(
                operation_id,
                index,
                role,
                signature.common_name.as_deref().unwrap_or_default(),
                signature.organization.as_deref().unwrap_or_default(),
                signature.country.as_deref().unwrap_or_default(),
                signature.sha256_thumbprint.as_deref().unwrap_or_default(),
                signature.revocation_checked,
                &signature.detail,
            ).is_err() {
                return false;
            }
        }
        true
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
                operation_row(ui, "Release", &format!("{} ({})", plan.release_tag, plan.version), colors);
                operation_row(ui, "Published", &plan.release_published_at, colors);
                operation_row(ui, "Architecture", plan.native_architecture.display_name(), colors);
                operation_row(ui, "Asset", &plan.primary_asset.asset_name, colors);
                operation_row(ui, "Package type", plan.package_format.display_name(), colors);
                operation_row(ui, "Download size", &format_bytes(plan.total_download_bytes().unwrap_or(u64::MAX)), colors);
                operation_row(ui, "Expected SHA-256", &plan.primary_asset.expected_sha256, colors);
                let signer = match &plan.primary_asset.expected_signer {
                    ExpectedSignerPolicy::ExactSubject { common_name, organization, country } => {
                        format!("CN={common_name}; O={}; C={}", organization.as_deref().unwrap_or("not pinned"), country.as_deref().unwrap_or("not pinned"))
                    }
                    ExpectedSignerPolicy::Unresolved { reason } => format!("UNRESOLVED — {reason}"),
                };
                operation_row(ui, "Expected signer", &signer, colors);
                operation_row(ui, "Installation scope", &plan.install_scope, colors);
                operation_row(ui, "Elevation in later install stage", if plan.elevation_required { "Required" } else { "Not expected" }, colors);
            });
        if !plan.dependencies.is_empty() {
            ui.label(egui::RichText::new("Required verified dependencies").strong());
            for dependency in &plan.dependencies {
                ui.label(format!(
                    "{} {} — {} — {} — {} bytes — SHA-256 {}",
                    dependency.identity.name,
                    dependency.identity.version,
                    dependency.identity.publisher,
                    dependency.architecture.display_name(),
                    dependency.asset.size_bytes,
                    dependency.asset.expected_sha256
                ));
                ui.label(egui::RichText::new(dependency.asset.exact_url.as_str()).small().color(colors.text_muted.to_color32()));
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

fn signature_subject(signature: &SignatureVerification) -> String {
    format!(
        "CN={}; O={}; C={}",
        signature.common_name.as_deref().unwrap_or("unknown"),
        signature.organization.as_deref().unwrap_or("unknown"),
        signature.country.as_deref().unwrap_or("unknown")
    )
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
