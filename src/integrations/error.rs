use std::fmt;

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum IntegrationError {
    UnknownIntegration,
    HoldForReview,
    UnknownSource,
    RepositoryIdentityMismatch,
    RepositoryUnavailable,
    ReleaseNotFound,
    NoStableRelease,
    InvalidReleaseMetadata,
    UnknownArchitecture,
    UnsupportedArchitecture,
    NoMatchingAsset,
    AmbiguousAsset,
    InvalidIntegrityMetadata,
    RateLimited,
    NetworkUnavailable,
    HttpError,
    CacheExpired,
}

impl IntegrationError {
    pub fn safe_message(&self) -> &'static str {
        match self {
            Self::UnknownIntegration => "This catalog entry is not in the audited integration registry.",
            Self::HoldForReview => "This integration is awaiting source and installation review.",
            Self::UnknownSource => "The audited source configuration is incomplete or invalid.",
            Self::RepositoryIdentityMismatch => "The upstream repository identity did not match the audited publisher.",
            Self::RepositoryUnavailable => "The audited upstream repository could not be verified.",
            Self::ReleaseNotFound => "No release metadata was available from the audited source.",
            Self::NoStableRelease => "No valid stable release was found.",
            Self::InvalidReleaseMetadata => "The release metadata is incomplete or malformed.",
            Self::UnknownArchitecture => "The native Windows architecture could not be determined.",
            Self::UnsupportedArchitecture => "This integration does not publish a package for this architecture.",
            Self::NoMatchingAsset => "No exact approved release asset matches this architecture.",
            Self::AmbiguousAsset => "More than one approved asset matched; package selection was stopped.",
            Self::InvalidIntegrityMetadata => "The selected release asset has no valid SHA-256 metadata.",
            Self::RateLimited => "The source rate-limited this request. Try again later.",
            Self::NetworkUnavailable => "The release source is unreachable.",
            Self::HttpError => "The source returned an unexpected HTTP response.",
            Self::CacheExpired => "Only expired cached release metadata is available.",
        }
    }
}

impl fmt::Display for IntegrationError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.safe_message())
    }
}

impl std::error::Error for IntegrationError {}
