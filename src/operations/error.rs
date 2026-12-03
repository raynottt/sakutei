use std::fmt;

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum OperationError {
    OperationQueueFull,
    DuplicateOperation,
    ConflictingOperation,
    OperationNotFound,
    InvalidStateTransition,
    ApprovalRequired,
    SourceChanged,
    StaleReleaseMetadata,
    DownloadUnavailable,
    DownloadTooLarge,
    UnexpectedRedirect,
    UnexpectedContentLength,
    DownloadIncomplete,
    DownloadCancelled,
    DigestMissing,
    DigestMismatch,
    SignatureMissing,
    SignatureInvalid,
    SignerMismatch,
    SignerIdentityUnresolved,
    RevocationCheckFailed,
    PackageIdentityMismatch,
    DependencyVerificationFailed,
    ArchitectureMismatch,
    StagingFailure,
    JournalFailure,
    Interrupted,
    HoldForReview,
    UserProgramBlocked,
    OperationTypeBlocked,
    UnknownSource,
    InvalidPlan,
}

impl fmt::Display for OperationError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let message = match self {
            Self::OperationQueueFull => "The operation queue is full.",
            Self::DuplicateOperation => "An operation for this program is already queued or active.",
            Self::ConflictingOperation => "A conflicting operation for this program is already active.",
            Self::OperationNotFound => "The requested operation no longer exists.",
            Self::InvalidStateTransition => "This operation cannot move to the requested state.",
            Self::ApprovalRequired => "Explicit download confirmation is required.",
            Self::SourceChanged => "The official source or package changed after review. Review the new plan.",
            Self::StaleReleaseMetadata => "Fresh official release metadata is unavailable.",
            Self::DownloadUnavailable => "The official package could not be downloaded.",
            Self::DownloadTooLarge => "The package exceeds the approved download limit.",
            Self::UnexpectedRedirect => "The package source redirected to an unapproved host.",
            Self::UnexpectedContentLength => "The server reported an unexpected package size.",
            Self::DownloadIncomplete => "The downloaded byte count does not match the package size.",
            Self::DownloadCancelled => "The package download was cancelled and partial data was removed.",
            Self::DigestMissing => "The official source did not provide a valid SHA-256 digest.",
            Self::DigestMismatch => "The downloaded package failed SHA-256 verification.",
            Self::SignatureMissing => "The package does not contain a verifiable publisher signature.",
            Self::SignatureInvalid => "Windows could not validate the package signature.",
            Self::SignerMismatch => "The package signer does not match the audited publisher identity.",
            Self::SignerIdentityUnresolved => "The expected signer identity has not been independently established.",
            Self::RevocationCheckFailed => "The certificate revocation check could not be completed.",
            Self::PackageIdentityMismatch => "The package identity, publisher, version or architecture did not match the reviewed plan.",
            Self::DependencyVerificationFailed => "A required package dependency could not be verified.",
            Self::ArchitectureMismatch => "The package architecture does not match this Windows installation.",
            Self::StagingFailure => "The package could not be safely staged.",
            Self::JournalFailure => "The operation journal could not be updated.",
            Self::Interrupted => "The operation was interrupted. Review and confirm a new attempt.",
            Self::HoldForReview => "This catalog integration is held pending security review.",
            Self::UserProgramBlocked => "User Programs are not eligible for release discovery or package acquisition.",
            Self::OperationTypeBlocked => "Update and uninstall require installed-state evidence and are not available in this stage.",
            Self::UnknownSource => "The official package source is not approved.",
            Self::InvalidPlan => "The package plan is incomplete or does not match the audited source.",
        };
        formatter.write_str(message)
    }
}

impl std::error::Error for OperationError {}
