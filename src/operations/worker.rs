use std::{
    collections::{HashMap, HashSet},
    sync::{
        atomic::{AtomicU8, Ordering},
        mpsc::{self, Receiver, SyncSender, TrySendError},
        Arc,
    },
    thread,
    time::{SystemTime, UNIX_EPOCH},
};

use serde::Deserialize;

use crate::{
    db::Database,
    catalog::{CatalogEntry, EntryOrigin},
    integrations::{
        github::{HttpTransport, HttpValidators, ReqwestTransport},
        model::{PackageArchitecture, PackageDependency, ReleaseResolution, ReleaseResolutionStatus},
        registry::IntegrationRegistry,
        resolver::ReleaseResolver,
    },
};

use super::{
    download::{
        cleanup_staging_directory, create_default_staging_dir, download_to_part,
        finalize_downloads, verify_download_digest, DownloadedFile, MAX_TOTAL_STAGED_BYTES,
    },
    error::OperationError,
    model::{
        DownloadArtifact, OperationId, OperationProgress, OperationResult, OperationState,
        OperationType, PlannedAsset, SignatureVerification, VerifiedPackage,
    },
    plan::{build_install_plan, ResolvedDependencyAsset},
    verification::{verify_package_identity_asset, verify_signature_file},
};

const COMMAND_CAPACITY: usize = 8;
const MAX_QUEUED_OPERATIONS: usize = 8;
const RESULT_CAPACITY: usize = 32;
const MAX_PENDING_DOWNLOADS: usize = MAX_QUEUED_OPERATIONS + 1;

#[derive(Clone, Debug)]
pub enum OperationWorkerMessage {
    PlanReady {
        request_id: u64,
        catalog_id: String,
        result: Result<super::model::OperationPlan, OperationError>,
    },
    StateChanged {
        operation_id: OperationId,
        catalog_id: String,
        state: OperationState,
        detail: String,
    },
    Progress(OperationProgress),
    Completed(OperationResult),
}

enum WorkerCommand {
    PreparePlan {
        request_id: u64,
        entry: CatalogEntry,
        architecture: PackageArchitecture,
    },
    Download {
        plan: super::model::OperationPlan,
        cancel: Arc<AtomicU8>,
    },
    DiscardPlan {
        operation_id: OperationId,
        catalog_id: String,
    },
}

pub struct OperationWorker {
    commands: SyncSender<WorkerCommand>,
    results: Receiver<OperationWorkerMessage>,
    next_request_id: u64,
    plan_requests: HashMap<u64, String>,
    busy_catalogs: HashSet<String>,
    cancel_tokens: HashMap<OperationId, Arc<AtomicU8>>,
    download_catalogs: HashMap<OperationId, String>,
    pending_discards: HashSet<OperationId>,
    pending_downloads: usize,
}

impl OperationWorker {
    pub fn spawn() -> Result<Self, OperationError> {
        let (command_tx, command_rx) = mpsc::sync_channel::<WorkerCommand>(COMMAND_CAPACITY);
        let (result_tx, result_rx) = mpsc::sync_channel::<OperationWorkerMessage>(RESULT_CAPACITY);
        let (ready_tx, ready_rx) = mpsc::sync_channel::<Result<(), OperationError>>(1);
        thread::Builder::new()
            .name("sakutei-package-operations".to_owned())
            .spawn(move || {
                let database = match Database::open_default() {
                    Ok(database) => {
                        let _ = ready_tx.send(Ok(()));
                        database
                    }
                    Err(_) => {
                        let _ = ready_tx.send(Err(OperationError::JournalFailure));
                        return;
                    }
                };

                while let Ok(command) = command_rx.recv() {
                    match command {
                        WorkerCommand::PreparePlan {
                            request_id,
                            entry,
                            architecture,
                        } => {
                            let catalog_id = entry.id.clone();
                            let result = prepare_fresh_plan(
                                &entry,
                                architecture,
                                OperationId::new(),
                            )
                            .and_then(|plan| {
                                database
                                    .create_operation_journal(&plan)
                                    .map_err(|_| OperationError::JournalFailure)?;
                                if !plan.is_installable_candidate() {
                                    database
                                        .transition_operation_journal(
                                            &plan.id,
                                            OperationState::Blocked,
                                            "SIGNER_POLICY_UNRESOLVED",
                                            &OperationError::SignerIdentityUnresolved.to_string(),
                                            Some("SIGNER_IDENTITY_UNRESOLVED"),
                                        )
                                        .map_err(|_| OperationError::JournalFailure)?;
                                }
                                Ok(plan)
                            });
                            let _ = result_tx.send(OperationWorkerMessage::PlanReady {
                                request_id,
                                catalog_id,
                                result,
                            });
                        }
                        WorkerCommand::DiscardPlan {
                            operation_id,
                            catalog_id,
                        } => {
                            let detail = "The unconfirmed package review was discarded.";
                            match database.transition_operation_journal(
                                &operation_id,
                                OperationState::Cancelled,
                                "PLAN_DISCARDED",
                                detail,
                                None,
                            ) {
                                Ok(()) => {
                                    let _ = result_tx.send(OperationWorkerMessage::StateChanged {
                                        operation_id,
                                        catalog_id,
                                        state: OperationState::Cancelled,
                                        detail: detail.to_owned(),
                                    });
                                }
                                Err(_) => {
                                    let _ = result_tx.send(OperationWorkerMessage::StateChanged {
                                        operation_id,
                                        catalog_id,
                                        state: OperationState::Failed,
                                        detail: OperationError::JournalFailure.to_string(),
                                    });
                                }
                            }
                        }
                        WorkerCommand::Download { plan, cancel } => {
                            match database.confirm_operation_journal(&plan.id) {
                                Ok(()) => {
                                    send_state(
                                        &result_tx,
                                        &plan,
                                        OperationState::Queued,
                                        "Download & Verify confirmation durably recorded. No installation is authorized.",
                                    );
                                    let mut result =
                                        execute_confirmed_download(&database, &plan, &cancel, &result_tx);
                                    if let Some(package) = result.package.as_ref()
                                        && result.error.is_none()
                                    {
                                        match database.record_verified_package_evidence(
                                            &result.operation_id,
                                            package,
                                        ) {
                                            Ok(()) => {
                                                match database.transition_operation_journal(
                                                    &result.operation_id,
                                                    OperationState::ReadyForInstallation,
                                                    "PACKAGE_VERIFIED",
                                                    "All package bytes, publisher signatures, package identity, architecture and dependencies passed verification. No installation occurred.",
                                                    None,
                                                ) {
                                                    Ok(()) => {
                                                        result.state = OperationState::ReadyForInstallation;
                                                        send_state(
                                                            &result_tx,
                                                            &plan,
                                                            OperationState::ReadyForInstallation,
                                                            "Package downloaded and verified. No installation has been performed.",
                                                        );
                                                    }
                                                    Err(_) => {
                                                        let cleanup_succeeded = package
                                                            .artifacts
                                                            .first()
                                                            .and_then(|artifact| artifact.path.parent())
                                                            .map(cleanup_staging_directory)
                                                            .unwrap_or(false);
                                                        result.state = OperationState::Failed;
                                                        result.error = Some(OperationError::JournalFailure);
                                                        result.package = None;
                                                        result.cleanup_succeeded = cleanup_succeeded;
                                                        let _ = database.transition_operation_journal(
                                                            &result.operation_id,
                                                            OperationState::Failed,
                                                            "JOURNAL_FAILURE",
                                                            "The READY transition could not be durably committed; staged files were removed.",
                                                            Some("JOURNAL_FAILURE"),
                                                        );
                                                        send_state(&result_tx, &plan, OperationState::Failed, &OperationError::JournalFailure.to_string());
                                                    }
                                                }
                                            }
                                            Err(_) => {
                                                let cleanup_succeeded = package
                                                    .artifacts
                                                    .first()
                                                    .and_then(|artifact| artifact.path.parent())
                                                    .map(cleanup_staging_directory)
                                                    .unwrap_or(false);
                                                result.state = OperationState::Failed;
                                                result.error = Some(OperationError::JournalFailure);
                                                result.package = None;
                                                result.cleanup_succeeded = cleanup_succeeded;
                                                let _ = database.transition_operation_journal(
                                                    &result.operation_id,
                                                    OperationState::Failed,
                                                    "VERIFICATION_EVIDENCE_FAILURE",
                                                    "Verification evidence could not be stored; staged files were removed.",
                                                    Some("JOURNAL_FAILURE"),
                                                );
                                                send_state(&result_tx, &plan, OperationState::Failed, &OperationError::JournalFailure.to_string());
                                            }
                                        }
                                    } else {
                                        let detail = result.error.as_ref().map_or_else(
                                            || result.state.label().to_owned(),
                                            ToString::to_string,
                                        );
                                        let code = result.error.as_ref().map(error_code);
                                        let _ = database.transition_operation_journal(
                                            &result.operation_id,
                                            result.state,
                                            result.state.as_str(),
                                            &detail,
                                            code,
                                        );
                                        send_state(&result_tx, &plan, result.state, &detail);
                                    }
                                    let _ = database.set_operation_cleanup_result(
                                        &result.operation_id,
                                        result.cleanup_succeeded,
                                    );
                                    let _ = result_tx.send(OperationWorkerMessage::Completed(result));
                                }
                                Err(_) => {
                                    let detail = OperationError::JournalFailure.to_string();
                                    let _ = database.transition_operation_journal(
                                        &plan.id,
                                        OperationState::Blocked,
                                        "CONSENT_JOURNAL_FAILURE",
                                        &detail,
                                        Some("JOURNAL_FAILURE"),
                                    );
                                    send_state(&result_tx, &plan, OperationState::Blocked, &detail);
                                    let _ = result_tx.send(OperationWorkerMessage::Completed(OperationResult {
                                        operation_id: plan.id.clone(),
                                        catalog_id: plan.catalog_id.clone(),
                                        state: OperationState::Blocked,
                                        error: Some(OperationError::JournalFailure),
                                        package: None,
                                        cleanup_succeeded: true,
                                    }));
                                }
                            }
                        }
                    }
                }
            })
            .map_err(|_| OperationError::DownloadUnavailable)?;
        ready_rx
            .recv()
            .map_err(|_| OperationError::JournalFailure)??;

        Ok(Self {
            commands: command_tx,
            results: result_rx,
            next_request_id: 1,
            plan_requests: HashMap::new(),
            busy_catalogs: HashSet::new(),
            cancel_tokens: HashMap::new(),
            download_catalogs: HashMap::new(),
            pending_discards: HashSet::new(),
            pending_downloads: 0,
        })
    }

    pub fn request_plan(
        &mut self,
        entry: CatalogEntry,
        architecture: PackageArchitecture,
    ) -> Result<u64, OperationError> {
        if entry.origin != EntryOrigin::BundledSuggested {
            return Err(OperationError::UserProgramBlocked);
        }
        if !matches!(entry.id.as_str(), "rainmeter" | "translucenttb" | "windynamicdesktop") {
            return Err(OperationError::HoldForReview);
        }
        if !self.busy_catalogs.insert(entry.id.clone()) {
            return Err(OperationError::DuplicateOperation);
        }
        let request_id = self.next_request_id;
        self.next_request_id = self.next_request_id.wrapping_add(1).max(1);
        match self.commands.try_send(WorkerCommand::PreparePlan {
            request_id,
            entry: entry.clone(),
            architecture,
        }) {
            Ok(()) => {
                self.plan_requests.insert(request_id, entry.id);
                Ok(request_id)
            }
            Err(TrySendError::Full(_)) | Err(TrySendError::Disconnected(_)) => {
                self.busy_catalogs.remove(&entry.id);
                Err(OperationError::OperationQueueFull)
            }
        }
    }

    pub fn confirm_download(
        &mut self,
        plan: super::model::OperationPlan,
    ) -> Result<(), OperationError> {
        if plan.operation_type != OperationType::Install {
            return Err(OperationError::OperationTypeBlocked);
        }
        if plan.reviewed_fingerprint != plan.computed_fingerprint() {
            return Err(OperationError::SourceChanged);
        }
        if !self.busy_catalogs.contains(&plan.catalog_id) {
            return Err(OperationError::OperationNotFound);
        }
        if self.cancel_tokens.contains_key(&plan.id) {
            return Err(OperationError::DuplicateOperation);
        }
        if !plan.is_installable_candidate() {
            return Err(OperationError::SignerIdentityUnresolved);
        }
        if self.pending_downloads >= MAX_PENDING_DOWNLOADS {
            return Err(OperationError::OperationQueueFull);
        }
        let cancel = Arc::new(AtomicU8::new(0));
        self.commands
            .try_send(WorkerCommand::Download {
                plan: plan.clone(),
                cancel: Arc::clone(&cancel),
            })
            .map_err(|error| match error {
                TrySendError::Full(_) => OperationError::OperationQueueFull,
                TrySendError::Disconnected(_) => OperationError::DownloadUnavailable,
            })?;
        self.download_catalogs.insert(plan.id.clone(), plan.catalog_id.clone());
        self.cancel_tokens.insert(plan.id, cancel);
        self.pending_downloads += 1;
        Ok(())
    }

    pub fn cancel_operation(&self, operation_id: &OperationId) -> bool {
        self.cancel_tokens
            .get(operation_id)
            .is_some_and(|token| token.compare_exchange(0, 1, Ordering::AcqRel, Ordering::Acquire).is_ok())
    }

    pub fn discard_plan(
        &mut self,
        operation_id: OperationId,
        catalog_id: String,
    ) -> Result<(), OperationError> {
        if self.pending_discards.contains(&operation_id)
            || self.download_catalogs.contains_key(&operation_id)
        {
            return Err(OperationError::DuplicateOperation);
        }
        self.commands
            .try_send(WorkerCommand::DiscardPlan {
                operation_id: operation_id.clone(),
                catalog_id,
            })
            .map_err(|error| match error {
                TrySendError::Full(_) => OperationError::OperationQueueFull,
                TrySendError::Disconnected(_) => OperationError::DownloadUnavailable,
            })?;
        self.pending_discards.insert(operation_id);
        Ok(())
    }

    pub fn discard_unconfirmed_plan(&mut self, catalog_id: &str) {
        let has_download = self
            .download_catalogs
            .values()
            .any(|active_catalog_id| active_catalog_id == catalog_id);
        let has_plan_request = self
            .plan_requests
            .values()
            .any(|pending_catalog_id| pending_catalog_id == catalog_id);
        if !has_download && !has_plan_request {
            self.busy_catalogs.remove(catalog_id);
        }
    }

    pub fn poll(&mut self) -> Vec<OperationWorkerMessage> {
        let mut messages = Vec::new();
        while let Ok(message) = self.results.try_recv() {
            match &message {
                OperationWorkerMessage::PlanReady {
                    request_id,
                    catalog_id,
                    result,
                } => {
                    self.plan_requests.remove(request_id);
                    if result.is_err() {
                        self.busy_catalogs.remove(catalog_id);
                    }
                }
                OperationWorkerMessage::StateChanged {
                    operation_id,
                    catalog_id,
                    state: OperationState::Cancelled,
                    ..
                } => {
                    self.pending_discards.remove(&operation_id);
                    if !self.download_catalogs.contains_key(&operation_id) {
                        self.busy_catalogs.remove(&catalog_id);
                    }
                }
                OperationWorkerMessage::Completed(result) => {
                    self.busy_catalogs.remove(&result.catalog_id);
                    self.cancel_tokens.remove(&result.operation_id);
                    self.download_catalogs.remove(&result.operation_id);
                    self.pending_downloads = self.pending_downloads.saturating_sub(1);
                }
                OperationWorkerMessage::StateChanged { .. }
                | OperationWorkerMessage::Progress(_) => {}
            }
            messages.push(message);
        }
        messages
    }

    pub fn has_pending_work(&self) -> bool {
        !self.plan_requests.is_empty()
            || !self.cancel_tokens.is_empty()
            || !self.pending_discards.is_empty()
    }

    pub fn is_busy(&self, catalog_id: &str) -> bool {
        self.busy_catalogs.contains(catalog_id)
    }
}

#[derive(Debug, Deserialize)]
struct ReleaseByTag {
    id: u64,
    tag_name: String,
    draft: bool,
    prerelease: bool,
    html_url: String,
    #[serde(default)]
    assets: Vec<ReleaseByTagAsset>,
}

#[derive(Debug, Deserialize)]
struct ReleaseByTagAsset {
    name: String,
    size: u64,
    browser_download_url: String,
    digest: Option<String>,
}

fn prepare_fresh_plan(
    entry: &CatalogEntry,
    architecture: PackageArchitecture,
    operation_id: OperationId,
) -> Result<super::model::OperationPlan, OperationError> {
    let registry = IntegrationRegistry::load_embedded().map_err(|_| OperationError::UnknownSource)?;
    let transport = ReqwestTransport::new().map_err(|_| OperationError::DownloadUnavailable)?;
    let mut resolver = ReleaseResolver::new(transport.clone(), registry);
    let resolution = resolver.resolve(&entry.id, architecture, true);
    if resolution.status != ReleaseResolutionStatus::Fresh {
        return Err(OperationError::StaleReleaseMetadata);
    }
    let dependencies = resolve_dependency_assets(&transport, &resolution, architecture)?;
    build_install_plan(entry, &resolution, architecture, operation_id, &dependencies)
}

fn resolve_dependency_assets<T: HttpTransport>(
    transport: &T,
    resolution: &ReleaseResolution,
    architecture: PackageArchitecture,
) -> Result<Vec<ResolvedDependencyAsset>, OperationError> {
    if resolution.catalog_id != "translucenttb" {
        return Ok(Vec::new());
    }
    let architecture_token = match architecture {
        PackageArchitecture::X64 => "x64",
        PackageArchitecture::Arm64 => "arm64",
        _ => return Err(OperationError::ArchitectureMismatch),
    };
    let candidate = resolution.candidate.as_ref().ok_or(OperationError::InvalidPlan)?;
    let selected = candidate
        .dependencies
        .iter()
        .filter(|dependency| dependency.processor_architecture == architecture_token)
        .collect::<Vec<_>>();
    if selected.len() != 3 {
        return Err(OperationError::DependencyVerificationFailed);
    }

    let mut release_cache: HashMap<String, ReleaseByTag> = HashMap::new();
    let mut resolved = Vec::with_capacity(selected.len());
    for dependency in selected {
        let (tag, filename) = dependency_tag_and_filename(dependency)?;
        if !release_cache.contains_key(&tag) {
            let endpoint = format!(
                "https://api.github.com/repos/TranslucentTB/TranslucentTB/releases/tags/{tag}"
            );
            let response = transport.get(&endpoint, &HttpValidators::default())
                .map_err(|_| OperationError::DependencyVerificationFailed)?;
            if response.status != 200 {
                return Err(OperationError::DependencyVerificationFailed);
            }
            let release: ReleaseByTag = serde_json::from_slice(&response.body)
                .map_err(|_| OperationError::DependencyVerificationFailed)?;
            if release.id == 0
                || release.tag_name != tag
                || release.draft
                || release.prerelease
                || release.html_url
                    != format!("https://github.com/TranslucentTB/TranslucentTB/releases/tag/{tag}")
            {
                return Err(OperationError::DependencyVerificationFailed);
            }
            release_cache.insert(tag.clone(), release);
        }
        let release = release_cache.get(&tag).ok_or(OperationError::DependencyVerificationFailed)?;
        let matching = release
            .assets
            .iter()
            .filter(|asset| {
                asset.name == filename && asset.browser_download_url == dependency.package_uri
            })
            .collect::<Vec<_>>();
        if matching.len() != 1 {
            return Err(OperationError::DependencyVerificationFailed);
        }
        let asset = matching[0];
        let digest = asset
            .digest
            .as_deref()
            .and_then(|value| value.strip_prefix("sha256:"))
            .ok_or(OperationError::DigestMissing)?
            .to_ascii_lowercase();
        if !valid_sha256(&digest) || asset.size == 0 || asset.size > super::download::MAX_PACKAGE_BYTES {
            return Err(OperationError::DigestMissing);
        }
        resolved.push(ResolvedDependencyAsset {
            package_uri: dependency.package_uri.clone(),
            asset_name: asset.name.clone(),
            size_bytes: asset.size,
            sha256: digest,
            digest_source: format!(
                "https://api.github.com/repos/TranslucentTB/TranslucentTB/releases/tags/{tag}"
            ),
        });
    }
    Ok(resolved)
}

fn dependency_tag_and_filename(
    dependency: &PackageDependency,
) -> Result<(String, String), OperationError> {
    const PREFIX: &str =
        "https://github.com/TranslucentTB/TranslucentTB/releases/download/";
    let suffix = dependency
        .package_uri
        .strip_prefix(PREFIX)
        .ok_or(OperationError::DependencyVerificationFailed)?;
    let (tag, filename) = suffix
        .split_once('/')
        .ok_or(OperationError::DependencyVerificationFailed)?;
    if tag.is_empty()
        || !tag
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'-' | b'_'))
        || filename.is_empty()
        || filename.contains('/')
        || filename.contains('\\')
    {
        return Err(OperationError::DependencyVerificationFailed);
    }
    Ok((tag.to_owned(), filename.to_owned()))
}

fn valid_sha256(value: &str) -> bool {
    value.len() == 64 && value.bytes().all(|byte| byte.is_ascii_hexdigit())
}

fn execute_confirmed_download(
    database: &Database,
    reviewed_plan: &super::model::OperationPlan,
    cancel: &AtomicU8,
    result_tx: &SyncSender<OperationWorkerMessage>,
) -> OperationResult {
    let mut state = OperationState::Queued;
    let mut staging_directory = None;
    let mut downloads: Vec<DownloadedFile> = Vec::new();
    let mut signatures: Vec<SignatureVerification> = Vec::new();

    let result = (|| {
        send_state(result_tx, reviewed_plan, state, "Explicit download confirmation received.");
        transition(database, result_tx, reviewed_plan, &mut state, OperationState::ResolvingSource, "Force-refreshing official source and dependencies.")?;
        if cancel.load(Ordering::Acquire) == 1 {
            return Err(OperationError::DownloadCancelled);
        }

        let entry = CatalogEntry {
            id: reviewed_plan.catalog_id.clone(),
            name: reviewed_plan.display_name.clone(),
            description: String::new(),
            website: None,
            category_id: None,
            origin: EntryOrigin::BundledSuggested,
        };
        let fresh_plan = prepare_fresh_plan(
            &entry,
            reviewed_plan.native_architecture,
            reviewed_plan.id.clone(),
        )?;
        if fresh_plan.reviewed_fingerprint != reviewed_plan.reviewed_fingerprint
            || fresh_plan.computed_fingerprint() != reviewed_plan.computed_fingerprint()
        {
            return Err(OperationError::SourceChanged);
        }

        let total_bytes = fresh_plan
            .total_download_bytes()
            .ok_or(OperationError::DownloadTooLarge)?;
        if total_bytes == 0 || total_bytes > MAX_TOTAL_STAGED_BYTES {
            return Err(OperationError::DownloadTooLarge);
        }

        transition(database, result_tx, reviewed_plan, &mut state, OperationState::Downloading, "Downloading only the reviewed official package assets.")?;
        let already_staged = super::download::staged_bytes()?;
        if already_staged
            .checked_add(total_bytes)
            .is_none_or(|total| total > MAX_TOTAL_STAGED_BYTES)
        {
            return Err(OperationError::DownloadTooLarge);
        }
        let directory = create_default_staging_dir(&reviewed_plan.id)?;
        staging_directory = Some(directory.clone());

        let mut assets = vec![fresh_plan.primary_asset.clone()];
        assets.extend(
            fresh_plan
                .dependencies
                .iter()
                .map(|dependency| dependency.asset.clone()),
        );
        let mut total_before = 0_u64;
        for asset in &assets {
            if cancel.load(Ordering::Acquire) == 1 {
                return Err(OperationError::DownloadCancelled);
            }
            let download = download_to_part(
                asset,
                &directory,
                &reviewed_plan.id,
                cancel,
                total_before,
                total_bytes,
                |downloaded, total, current_asset| {
                    let _ = result_tx.try_send(OperationWorkerMessage::Progress(OperationProgress {
                        operation_id: reviewed_plan.id.clone(),
                        phase: OperationState::Downloading,
                        downloaded_bytes: downloaded,
                        total_bytes: total,
                        current_asset: current_asset.to_owned(),
                    }));
                },
            )?;
            total_before = total_before
                .checked_add(download.artifact.downloaded_bytes)
                .ok_or(OperationError::DownloadTooLarge)?;
            downloads.push(download);
        }

        transition(database, result_tx, reviewed_plan, &mut state, OperationState::VerifyingDigest, "Comparing every staged file with its expected SHA-256.")?;
        for download in &mut downloads {
            if cancel.load(Ordering::Acquire) == 1 {
                return Err(OperationError::DownloadCancelled);
            }
            verify_download_digest(download)?;
        }

        transition(database, result_tx, reviewed_plan, &mut state, OperationState::VerifyingSignature, "Verifying Windows signatures and certificate-chain revocation.")?;
        for (asset, download) in assets.iter().zip(downloads.iter()) {
            if cancel.load(Ordering::Acquire) == 1 {
                return Err(OperationError::DownloadCancelled);
            }
            let signature = verify_signature_file(
                &download.artifact.path,
                &asset.expected_signer,
            )?;
            signatures.push(signature);
        }

        transition(database, result_tx, reviewed_plan, &mut state, OperationState::VerifyingPackageIdentity, "Verifying MSIX identities, publishers, versions, architecture and bundle contents.")?;
        for (asset, download) in assets.iter().zip(downloads.iter()) {
            if cancel.load(Ordering::Acquire) == 1 {
                return Err(OperationError::DownloadCancelled);
            }
            if let Some(inner_signature) = verify_package_identity_asset(
                &download.artifact.path,
                asset,
                &directory,
                &reviewed_plan.id,
            )? {
                signatures.push(inner_signature);
            }
        }

        if cancel.load(Ordering::Acquire) == 1 {
            return Err(OperationError::DownloadCancelled);
        }
        let artifacts = finalize_downloads(&mut downloads)?;
        if cancel
            .compare_exchange(0, 2, Ordering::AcqRel, Ordering::Acquire)
            .is_err()
        {
            return Err(OperationError::DownloadCancelled);
        }

        let package = VerifiedPackage {
            catalog_id: fresh_plan.catalog_id.clone(),
            version: fresh_plan.version.clone(),
            architecture: fresh_plan.native_architecture,
            artifacts,
            signatures,
            package_identity: fresh_plan.package_identity.clone(),
            verified_at_epoch: SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map_or(0, |duration| duration.as_secs()),
        };
        Ok(package)
    })();

    match result {
        Ok(package) => OperationResult {
            operation_id: reviewed_plan.id.clone(),
            catalog_id: reviewed_plan.catalog_id.clone(),
            state,
            error: None,
            package: Some(package),
            cleanup_succeeded: true,
        },
        Err(error) => {
            let target = match error {
                OperationError::DownloadCancelled => OperationState::Cancelled,
                OperationError::Interrupted => OperationState::Interrupted,
                OperationError::SourceChanged
                | OperationError::StaleReleaseMetadata
                | OperationError::SignerIdentityUnresolved
                | OperationError::DependencyVerificationFailed
                | OperationError::PackageIdentityMismatch
                | OperationError::ArchitectureMismatch
                | OperationError::HoldForReview
                | OperationError::UnknownSource => OperationState::Blocked,
                _ => OperationState::Failed,
            };
            if state.can_transition_to(target) {
                let _ = state.transition(target);
            } else if state.can_transition_to(OperationState::Failed) {
                let _ = state.transition(OperationState::Failed);
            }
            let cleanup_succeeded = staging_directory
                .as_deref()
                .map(cleanup_staging_directory)
                .unwrap_or(true);
            OperationResult {
                operation_id: reviewed_plan.id.clone(),
                catalog_id: reviewed_plan.catalog_id.clone(),
                state,
                error: Some(error),
                package: None,
                cleanup_succeeded,
            }
        }
    }
}

fn transition(
    database: &Database,
    result_tx: &SyncSender<OperationWorkerMessage>,
    plan: &super::model::OperationPlan,
    state: &mut OperationState,
    next: OperationState,
    detail: &str,
) -> Result<(), OperationError> {
    let mut next_state = *state;
    next_state.transition(next)?;
    database
        .transition_operation_journal(
            &plan.id,
            next,
            next.as_str(),
            detail,
            matches!(next, OperationState::Blocked | OperationState::Failed)
                .then_some(next.as_str()),
        )
        .map_err(|_| OperationError::JournalFailure)?;
    *state = next_state;
    send_state(result_tx, plan, next, detail);
    Ok(())
}

fn error_code(error: &OperationError) -> &'static str {
    match error {
        OperationError::DownloadCancelled => "DOWNLOAD_CANCELLED",
        OperationError::SourceChanged => "SOURCE_CHANGED",
        OperationError::StaleReleaseMetadata => "STALE_RELEASE_METADATA",
        OperationError::DownloadTooLarge => "DOWNLOAD_TOO_LARGE",
        OperationError::UnexpectedRedirect => "UNEXPECTED_REDIRECT",
        OperationError::UnexpectedContentLength => "UNEXPECTED_CONTENT_LENGTH",
        OperationError::DownloadIncomplete => "DOWNLOAD_INCOMPLETE",
        OperationError::DigestMissing => "DIGEST_MISSING",
        OperationError::DigestMismatch => "DIGEST_MISMATCH",
        OperationError::SignatureMissing => "SIGNATURE_MISSING",
        OperationError::SignatureInvalid => "SIGNATURE_INVALID",
        OperationError::SignerMismatch => "SIGNER_MISMATCH",
        OperationError::SignerIdentityUnresolved => "SIGNER_IDENTITY_UNRESOLVED",
        OperationError::RevocationCheckFailed => "REVOCATION_CHECK_FAILED",
        OperationError::PackageIdentityMismatch => "PACKAGE_IDENTITY_MISMATCH",
        OperationError::DependencyVerificationFailed => "DEPENDENCY_VERIFICATION_FAILED",
        OperationError::ArchitectureMismatch => "ARCHITECTURE_MISMATCH",
        OperationError::StagingFailure => "STAGING_FAILURE",
        OperationError::JournalFailure => "JOURNAL_FAILURE",
        OperationError::RateLimited => "RATE_LIMITED",
        _ => "OPERATION_FAILED",
    }
}

fn send_state(
    result_tx: &SyncSender<OperationWorkerMessage>,
    plan: &super::model::OperationPlan,
    state: OperationState,
    detail: &str,
) {
    let _ = result_tx.send(OperationWorkerMessage::StateChanged {
        operation_id: plan.id.clone(),
        catalog_id: plan.catalog_id.clone(),
        state,
        detail: detail.to_owned(),
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dependency_urls_must_be_exact_official_github_release_asset_paths() {
        let valid = PackageDependency {
            name: "Microsoft.UI.Xaml.2.8".into(),
            publisher: "CN=Microsoft Corporation, O=Microsoft Corporation, L=Redmond, S=Washington, C=US".into(),
            version: "8.2501.31001.0".into(),
            processor_architecture: "x64".into(),
            package_uri: "https://github.com/TranslucentTB/TranslucentTB/releases/download/2026.1/winui-x64.appx".into(),
        };
        assert_eq!(dependency_tag_and_filename(&valid).unwrap(), ("2026.1".into(), "winui-x64.appx".into()));
        let mut invalid = valid;
        invalid.package_uri = "https://example.invalid/file.appx".into();
        assert_eq!(dependency_tag_and_filename(&invalid).unwrap_err(), OperationError::DependencyVerificationFailed);
    }

    #[test]
    fn dependency_release_digests_require_exact_sha256_metadata() {
        assert!(valid_sha256(&"a".repeat(64)));
        assert!(!valid_sha256("sha1:1234"));
        assert!(!valid_sha256(&"x".repeat(64)));
    }
}
