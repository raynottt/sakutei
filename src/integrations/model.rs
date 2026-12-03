use serde::Deserialize;

use super::error::IntegrationError;

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum IntegrationClassification {
    AutoInstallSupported,
    AutoInstallWithElevation,
    HoldForReview,
}

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum PackageArchitecture {
    X86,
    X64,
    Arm64,
    Bundle,
}

impl PackageArchitecture {
    pub fn display_name(self) -> &'static str {
        match self {
            Self::X86 => "x86",
            Self::X64 => "x64",
            Self::Arm64 => "ARM64",
            Self::Bundle => "MSIX bundle",
        }
    }
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, Hash, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum ReleaseChannel {
    Stable,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PackageFormat {
    Exe,
    MsixBundle,
}

impl PackageFormat {
    pub fn display_name(self) -> &'static str {
        match self {
            Self::Exe => "Windows executable",
            Self::MsixBundle => "MSIX bundle",
        }
    }
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct IntegrationSource {
    pub catalog_id: String,
    pub classification: IntegrationClassification,
    pub source: Option<GitHubSource>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GitHubSource {
    pub kind: String,
    pub owner: String,
    pub repository: String,
    pub repository_id: u64,
    pub release_endpoint: String,
    pub asset_policy: AssetPolicy,
    pub appinstaller_feed: Option<AppInstallerFeed>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum AssetPolicy {
    RainmeterInstaller {
        supported_architectures: Vec<String>,
    },
    TranslucentTbBundle {
        supported_architectures: Vec<String>,
        bundle_asset: String,
    },
    WinDynamicDesktopSetup {
        supported_architectures: Vec<String>,
    },
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AppInstallerFeed {
    pub url: String,
    pub manifest_uri: String,
    pub package_name: String,
    pub publisher: String,
}

impl GitHubSource {
    pub fn validate_policy(&self, catalog_id: &str) -> Result<(), IntegrationError> {
        if self.kind != "github_releases"
            || self.repository_id == 0
            || !valid_segment(&self.owner)
            || !valid_segment(&self.repository)
        {
            return Err(IntegrationError::UnknownSource);
        }

        let valid_arches = |values: &[String], expected: &[&str]| {
            values.iter().map(String::as_str).eq(expected.iter().copied())
        };
        let valid = match (&self.asset_policy, catalog_id) {
            (
                AssetPolicy::RainmeterInstaller {
                    supported_architectures,
                },
                "rainmeter",
            ) => valid_arches(supported_architectures, &["x86", "x64"]),
            (
                AssetPolicy::TranslucentTbBundle {
                    supported_architectures,
                    bundle_asset,
                },
                "translucenttb",
            ) => {
                valid_arches(supported_architectures, &["x64", "arm64"])
                    && bundle_asset == "bundle.msixbundle"
            }
            (
                AssetPolicy::WinDynamicDesktopSetup {
                    supported_architectures,
                },
                "windynamicdesktop",
            ) => valid_arches(supported_architectures, &["x86", "x64", "arm64"]),
            _ => false,
        };
        if !valid {
            return Err(IntegrationError::UnknownSource);
        }

        match (catalog_id, &self.appinstaller_feed) {
            ("translucenttb", Some(feed))
                if feed.url
                    == "https://raw.githubusercontent.com/TranslucentTB/TranslucentTB.github.io/master/TranslucentTB.appinstaller"
                    && feed.manifest_uri
                        == "https://translucenttb.github.io/TranslucentTB.appinstaller"
                    && feed.package_name == "28017CharlesMilette.TranslucentTB"
                    && feed.publisher == "CN=04797BBC-C7BB-462F-9B66-331C81E27C0E" => {}
            ("translucenttb", _) => return Err(IntegrationError::UnknownSource),
            (_, None) => {}
            (_, Some(_)) => return Err(IntegrationError::UnknownSource),
        }

        Ok(())
    }
}

fn valid_segment(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= 100
        && value
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-' || byte == b'_')
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ReleaseMetadata {
    pub tag: String,
    pub version: String,
    pub release_url: String,
    pub created_at: String,
    pub published_at: String,
    pub updated_at: String,
    pub retrieved_at_epoch: u64,
    pub release_id: u64,
    pub assets: Vec<ReleaseAsset>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ReleaseAsset {
    pub name: String,
    pub size: u64,
    pub download_url: String,
    pub content_type: String,
    pub digest: Option<String>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct IntegrityMetadata {
    pub algorithm: String,
    pub value: String,
    pub source_url: String,
    pub retrieved_at_epoch: u64,
    pub release_id: u64,
    pub asset_name: String,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PackageIdentity {
    pub name: String,
    pub publisher: String,
    pub version: String,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PackageDependency {
    pub name: String,
    pub publisher: String,
    pub version: String,
    pub processor_architecture: String,
    pub package_uri: String,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AppInstallerMetadata {
    pub manifest_uri: String,
    pub package_uri: String,
    pub identity: PackageIdentity,
    pub dependencies: Vec<PackageDependency>,
    pub force_update_from_any_version: bool,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PackageCandidate {
    pub asset: ReleaseAsset,
    pub format: PackageFormat,
    pub architecture: PackageArchitecture,
    pub asset_architecture: PackageArchitecture,
    pub identity: Option<PackageIdentity>,
    pub integrity: IntegrityMetadata,
    pub dependencies: Vec<PackageDependency>,
    pub force_update_from_any_version: bool,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ReleaseResolutionStatus {
    Fresh,
    Cached,
    Stale,
    Unavailable,
    HoldForReview,
    Error,
}

impl ReleaseResolutionStatus {
    pub fn label(self) -> &'static str {
        match self {
            Self::Fresh => "Fresh",
            Self::Cached => "Cached",
            Self::Stale => "Stale",
            Self::Unavailable => "Unavailable",
            Self::HoldForReview => "Integration pending review",
            Self::Error => "Check failed",
        }
    }
}

#[derive(Clone, Debug)]
pub struct ReleaseResolution {
    pub catalog_id: String,
    pub status: ReleaseResolutionStatus,
    pub architecture: Option<PackageArchitecture>,
    pub release: Option<ReleaseMetadata>,
    pub candidate: Option<PackageCandidate>,
    pub appinstaller: Option<AppInstallerMetadata>,
    pub last_checked_at: Option<u64>,
    pub error: Option<IntegrationError>,
}

impl ReleaseResolution {
    pub fn hold(catalog_id: &str) -> Self {
        Self {
            catalog_id: catalog_id.to_owned(),
            status: ReleaseResolutionStatus::HoldForReview,
            architecture: None,
            release: None,
            candidate: None,
            appinstaller: None,
            last_checked_at: None,
            error: Some(IntegrationError::HoldForReview),
        }
    }
}
