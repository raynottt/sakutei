use std::{
    path::PathBuf,
    sync::atomic::{AtomicU64, Ordering},
    time::{SystemTime, UNIX_EPOCH},
};

use sha2::{Digest, Sha256};

use crate::integrations::model::{PackageArchitecture, PackageFormat, PackageIdentity};

use super::error::OperationError;

static NEXT_OPERATION_ID: AtomicU64 = AtomicU64::new(0);

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct OperationId(pub String);

impl OperationId {
    pub fn new() -> Self {
        let epoch_nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |duration| duration.as_nanos());
        let sequence = NEXT_OPERATION_ID.fetch_add(1, Ordering::Relaxed);
        Self(format!("{epoch_nanos:032x}-{:x}-{sequence:x}", std::process::id()))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl Default for OperationId {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum OperationType {
    Install,
    Update,
    Uninstall,
}

impl OperationType {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Install => "INSTALL",
            Self::Update => "UPDATE",
            Self::Uninstall => "UNINSTALL",
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum OperationState {
    PendingReview,
    AwaitingDownloadConfirmation,
    Queued,
    ResolvingSource,
    Downloading,
    VerifyingDigest,
    VerifyingSignature,
    VerifyingPackageIdentity,
    ReadyForInstallation,
    Cancelled,
    Failed,
    Interrupted,
    Blocked,
}

impl OperationState {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::PendingReview => "PENDING_REVIEW",
            Self::AwaitingDownloadConfirmation => "AWAITING_DOWNLOAD_CONFIRMATION",
            Self::Queued => "QUEUED",
            Self::ResolvingSource => "RESOLVING_SOURCE",
            Self::Downloading => "DOWNLOADING",
            Self::VerifyingDigest => "VERIFYING_DIGEST",
            Self::VerifyingSignature => "VERIFYING_SIGNATURE",
            Self::VerifyingPackageIdentity => "VERIFYING_PACKAGE_IDENTITY",
            Self::ReadyForInstallation => "READY_FOR_INSTALLATION",
            Self::Cancelled => "CANCELLED",
            Self::Failed => "FAILED",
            Self::Interrupted => "INTERRUPTED",
            Self::Blocked => "BLOCKED",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::PendingReview => "Review required",
            Self::AwaitingDownloadConfirmation => "Awaiting download confirmation",
            Self::Queued => "Queued",
            Self::ResolvingSource => "Refreshing official source",
            Self::Downloading => "Downloading",
            Self::VerifyingDigest => "Verifying SHA-256",
            Self::VerifyingSignature => "Verifying publisher signature",
            Self::VerifyingPackageIdentity => "Verifying package identity",
            Self::ReadyForInstallation => "Ready for Stage 09",
            Self::Cancelled => "Cancelled",
            Self::Failed => "Failed",
            Self::Interrupted => "Interrupted",
            Self::Blocked => "Blocked pending verification",
        }
    }

    pub fn from_str(value: &str) -> Option<Self> {
        Some(match value {
            "PENDING_REVIEW" => Self::PendingReview,
            "AWAITING_DOWNLOAD_CONFIRMATION" => Self::AwaitingDownloadConfirmation,
            "QUEUED" => Self::Queued,
            "RESOLVING_SOURCE" => Self::ResolvingSource,
            "DOWNLOADING" => Self::Downloading,
            "VERIFYING_DIGEST" => Self::VerifyingDigest,
            "VERIFYING_SIGNATURE" => Self::VerifyingSignature,
            "VERIFYING_PACKAGE_IDENTITY" => Self::VerifyingPackageIdentity,
            "READY_FOR_INSTALLATION" => Self::ReadyForInstallation,
            "CANCELLED" => Self::Cancelled,
            "FAILED" => Self::Failed,
            "INTERRUPTED" => Self::Interrupted,
            "BLOCKED" => Self::Blocked,
            _ => return None,
        })
    }

    pub fn is_terminal(self) -> bool {
        matches!(
            self,
            Self::ReadyForInstallation | Self::Cancelled | Self::Failed | Self::Interrupted | Self::Blocked
        )
    }

    pub fn can_transition_to(self, next: Self) -> bool {
        use OperationState as S;
        matches!(
            (self, next),
            (S::PendingReview, S::AwaitingDownloadConfirmation | S::Blocked | S::Cancelled)
                | (S::AwaitingDownloadConfirmation, S::Queued | S::Blocked | S::Cancelled)
                | (S::Queued, S::ResolvingSource | S::Cancelled | S::Interrupted | S::Failed)
                | (S::ResolvingSource, S::Downloading | S::Blocked | S::Failed | S::Cancelled | S::Interrupted)
                | (S::Downloading, S::VerifyingDigest | S::Failed | S::Cancelled | S::Interrupted)
                | (S::VerifyingDigest, S::VerifyingSignature | S::Failed | S::Blocked | S::Cancelled)
                | (S::VerifyingSignature, S::VerifyingPackageIdentity | S::Failed | S::Blocked | S::Cancelled)
                | (S::VerifyingPackageIdentity, S::ReadyForInstallation | S::Failed | S::Blocked | S::Cancelled)
        )
    }

    pub fn transition(&mut self, next: Self) -> Result<(), OperationError> {
        if !self.can_transition_to(next) {
            return Err(OperationError::InvalidStateTransition);
        }
        *self = next;
        Ok(())
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ExpectedSignerPolicy {
    ExactSubject {
        common_name: String,
        organization: Option<String>,
        country: Option<String>,
    },
    Unresolved {
        reason: String,
    },
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PlannedAsset {
    pub role: String,
    pub asset_name: String,
    pub exact_url: String,
    pub size_bytes: u64,
    pub expected_sha256: String,
    pub digest_source: String,
    pub expected_signer: ExpectedSignerPolicy,
    pub package_identity: Option<PackageIdentity>,
    pub architecture: PackageArchitecture,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PlannedDependency {
    pub identity: PackageIdentity,
    pub architecture: PackageArchitecture,
    pub asset: PlannedAsset,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct OperationPlan {
    pub id: OperationId,
    pub operation_type: OperationType,
    pub catalog_id: String,
    pub display_name: String,
    pub publisher: String,
    pub canonical_source: String,
    pub repository_owner: String,
    pub repository_name: String,
    pub repository_id: u64,
    pub release_tag: String,
    pub release_id: u64,
    pub version: String,
    pub release_published_at: String,
    pub metadata_retrieved_at: u64,
    pub native_architecture: PackageArchitecture,
    pub package_format: PackageFormat,
    pub primary_asset: PlannedAsset,
    pub package_identity: Option<PackageIdentity>,
    pub dependencies: Vec<PlannedDependency>,
    pub install_scope: String,
    pub elevation_required: bool,
    pub known_system_effects: Vec<String>,
    pub configuration_concerns: Vec<String>,
    pub force_update_from_any_version: bool,
    pub reviewed_fingerprint: String,
}

impl OperationPlan {
    pub fn computed_fingerprint(&self) -> String {
        fn add(hasher: &mut Sha256, value: &[u8]) {
            hasher.update((value.len() as u64).to_le_bytes());
            hasher.update(value);
        }

        let mut hasher = Sha256::new();
        add(&mut hasher, self.catalog_id.as_bytes());
        add(&mut hasher, self.publisher.as_bytes());
        add(&mut hasher, self.canonical_source.as_bytes());
        add(&mut hasher, self.repository_owner.as_bytes());
        add(&mut hasher, self.repository_name.as_bytes());
        add(&mut hasher, &self.repository_id.to_le_bytes());
        add(&mut hasher, self.release_tag.as_bytes());
        add(&mut hasher, self.version.as_bytes());
        add(&mut hasher, self.release_published_at.as_bytes());
        add(&mut hasher, &self.release_id.to_le_bytes());
        add(&mut hasher, self.native_architecture.display_name().as_bytes());
        add(&mut hasher, self.package_format.display_name().as_bytes());
        add(&mut hasher, self.primary_asset.asset_name.as_bytes());
        add(&mut hasher, self.primary_asset.exact_url.as_bytes());
        add(&mut hasher, &self.primary_asset.size_bytes.to_le_bytes());
        add(&mut hasher, self.primary_asset.expected_sha256.as_bytes());
        add(&mut hasher, self.primary_asset.digest_source.as_bytes());
        add(&mut hasher, self.install_scope.as_bytes());
        add(&mut hasher, &[u8::from(self.elevation_required)]);
        add(&mut hasher, &[u8::from(self.force_update_from_any_version)]);
        add_signer(&mut hasher, &self.primary_asset.expected_signer);
        for dependency in &self.dependencies {
            add(&mut hasher, dependency.identity.name.as_bytes());
            add(&mut hasher, dependency.identity.publisher.as_bytes());
            add(&mut hasher, dependency.identity.version.as_bytes());
            add(&mut hasher, dependency.architecture.display_name().as_bytes());
            add(&mut hasher, dependency.asset.asset_name.as_bytes());
            add(&mut hasher, dependency.asset.exact_url.as_bytes());
            add(&mut hasher, &dependency.asset.size_bytes.to_le_bytes());
            add(&mut hasher, dependency.asset.expected_sha256.as_bytes());
            add(&mut hasher, dependency.asset.digest_source.as_bytes());
            add_signer(&mut hasher, &dependency.asset.expected_signer);
        }
        hasher.finalize().iter().map(|byte| format!("{byte:02x}")).collect()
    }

    pub fn is_installable_candidate(&self) -> bool {
        !matches!(&self.primary_asset.expected_signer, ExpectedSignerPolicy::Unresolved { .. })
            && self.dependencies.iter().all(|dependency| {
                !matches!(
                    &dependency.asset.expected_signer,
                    ExpectedSignerPolicy::Unresolved { .. }
                )
            })
    }

    pub fn total_download_bytes(&self) -> Option<u64> {
        self.dependencies
            .iter()
            .try_fold(self.primary_asset.size_bytes, |total, dependency| {
                total.checked_add(dependency.asset.size_bytes)
            })
    }
}

fn add_signer(hasher: &mut Sha256, signer: &ExpectedSignerPolicy) {
    match signer {
        ExpectedSignerPolicy::ExactSubject {
            common_name,
            organization,
            country,
        } => {
            hasher.update(b"signer:exact");
            hasher.update(common_name.as_bytes());
            hasher.update(organization.as_deref().unwrap_or_default().as_bytes());
            hasher.update(country.as_deref().unwrap_or_default().as_bytes());
        }
        ExpectedSignerPolicy::Unresolved { reason } => {
            hasher.update(b"signer:unresolved");
            hasher.update(reason.as_bytes());
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct OperationItem {
    pub operation_id: OperationId,
    pub catalog_id: String,
    pub operation_type: OperationType,
    pub state: OperationState,
    pub detail: String,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct OperationProgress {
    pub operation_id: OperationId,
    pub phase: OperationState,
    pub downloaded_bytes: u64,
    pub total_bytes: u64,
    pub current_asset: String,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DownloadArtifact {
    pub path: PathBuf,
    pub asset_name: String,
    pub downloaded_bytes: u64,
    pub expected_sha256: String,
    pub actual_sha256: Option<String>,
    pub final_url: String,
    pub redirect_chain: Vec<String>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SignatureVerification {
    pub verified: bool,
    pub common_name: Option<String>,
    pub organization: Option<String>,
    pub country: Option<String>,
    pub sha256_thumbprint: Option<String>,
    pub revocation_checked: bool,
    pub detail: String,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct VerifiedPackage {
    pub catalog_id: String,
    pub version: String,
    pub architecture: PackageArchitecture,
    pub artifacts: Vec<DownloadArtifact>,
    pub signatures: Vec<SignatureVerification>,
    pub package_identity: Option<PackageIdentity>,
    pub verified_at_epoch: u64,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct InstalledPackageIdentity {
    pub package_name: String,
    pub publisher: String,
    pub version: String,
    pub architecture: PackageArchitecture,
    pub install_path: PathBuf,
    pub evidence: Vec<String>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct OperationResult {
    pub operation_id: OperationId,
    pub catalog_id: String,
    pub state: OperationState,
    pub error: Option<OperationError>,
    pub package: Option<VerifiedPackage>,
    pub cleanup_succeeded: bool,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn state_machine_rejects_invalid_and_terminal_transitions() {
        let mut state = OperationState::PendingReview;
        assert!(state.transition(OperationState::AwaitingDownloadConfirmation).is_ok());
        assert!(state.transition(OperationState::Blocked).is_ok());
        assert!(!state.can_transition_to(OperationState::Downloading));
        assert!(!state.can_transition_to(OperationState::ReadyForInstallation));
        assert!(!OperationState::Cancelled.can_transition_to(OperationState::ReadyForInstallation));
        assert!(!OperationState::Failed.can_transition_to(OperationState::ReadyForInstallation));
        assert!(!OperationState::Blocked.can_transition_to(OperationState::Downloading));
    }

    #[test]
    fn ready_state_is_only_reachable_after_all_verification_phases() {
        let mut state = OperationState::PendingReview;
        for next in [
            OperationState::AwaitingDownloadConfirmation,
            OperationState::Queued,
            OperationState::ResolvingSource,
            OperationState::Downloading,
            OperationState::VerifyingDigest,
            OperationState::VerifyingSignature,
            OperationState::VerifyingPackageIdentity,
            OperationState::ReadyForInstallation,
        ] {
            state.transition(next).unwrap();
        }
        assert_eq!(state, OperationState::ReadyForInstallation);
        assert!(state.is_terminal());
    }
}
