use std::collections::HashMap;

use crate::{
    catalog::{CatalogEntry, EntryOrigin},
    integrations::{
        model::{
            IntegrationClassification, PackageArchitecture, PackageDependency, PackageFormat,
            PackageIdentity, ReleaseResolution, ReleaseResolutionStatus,
        },
        registry::IntegrationRegistry,
    },
};

use super::{
    error::OperationError,
    model::{
        ExpectedSignerPolicy, OperationId, OperationPlan, OperationType, PlannedAsset,
        PlannedDependency,
    },
};

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ResolvedDependencyAsset {
    pub package_uri: String,
    pub asset_name: String,
    pub size_bytes: u64,
    pub sha256: String,
    pub digest_source: String,
}

pub fn build_install_plan(
    entry: &CatalogEntry,
    resolution: &ReleaseResolution,
    architecture: PackageArchitecture,
    operation_id: OperationId,
    resolved_dependencies: &[ResolvedDependencyAsset],
) -> Result<OperationPlan, OperationError> {
    if entry.origin != EntryOrigin::BundledSuggested {
        return Err(OperationError::UserProgramBlocked);
    }
    if resolution.catalog_id != entry.id {
        return Err(OperationError::InvalidPlan);
    }
    if resolution.status != ReleaseResolutionStatus::Fresh {
        return Err(OperationError::StaleReleaseMetadata);
    }
    if resolution.architecture != Some(architecture) {
        return Err(OperationError::ArchitectureMismatch);
    }

    let (publisher, expected_repo_id, owner, repository, scope, elevation, effects, concerns) =
        match entry.id.as_str() {
            "rainmeter" => (
                "Rainmeter Project",
                3_887_375_u64,
                "rainmeter",
                "rainmeter",
                "Machine scope (publisher's fully silent path requires elevation)",
                true,
                vec![
                    "The documented silent install requires an elevated command prompt; SAKUTEI itself remains unelevated.".to_owned(),
                    "The default Program Files installation is machine-scoped.".to_owned(),
                    "Startup registration is explicitly disabled in the Stage 09 adapter plan.".to_owned(),
                ],
                vec![
                    "Preserve %USERPROFILE%\\Documents\\Rainmeter\\Skins.".to_owned(),
                    "Preserve %APPDATA%\\Rainmeter layouts and settings.".to_owned(),
                    "Silent uninstall is not approved by the Stage 06 research.".to_owned(),
                ],
            ),
            "translucenttb" => (
                "TranslucentTB",
                78_483_432_u64,
                "TranslucentTB",
                "TranslucentTB",
                "Current user (MSIX package identity)",
                false,
                vec![
                    "The reviewed channel is an MSIX bundle; this stage does not deploy it.".to_owned(),
                    "AppInstaller ForceUpdateFromAnyVersion is metadata only and never overrides SAKUTEI's version policy.".to_owned(),
                ],
                vec![
                    "User settings/export path and uninstall-data preservation still require Windows validation.".to_owned(),
                    "Every required dependency is a separate verified package input.".to_owned(),
                ],
            ),
            "windynamicdesktop" => (
                "Timothy Johnson",
                136_674_885_u64,
                "t1m0thyj",
                "WinDynamicDesktop",
                "Current user only",
                false,
                vec![
                    "The publisher's default Start with Windows task is enabled unless the later adapter explicitly overrides it.".to_owned(),
                    "The publisher's default .ddw file-association task is enabled unless the later adapter explicitly overrides it.".to_owned(),
                    "The upstream installer launches the application after installation; this stage never launches it.".to_owned(),
                ],
                vec![
                    "Preserve themes, scripts, settings.json, logs and .pth marker.".to_owned(),
                    "The uninstaller can offer data deletion; SAKUTEI must never auto-accept it.".to_owned(),
                    "Signer identity and exact per-user runtime behavior still require Windows validation.".to_owned(),
                ],
            ),
            _ => return Err(OperationError::HoldForReview),
        };

    let registry = IntegrationRegistry::load_embedded().map_err(|_| OperationError::UnknownSource)?;
    let source_entry = registry.get(&entry.id).map_err(|_| OperationError::UnknownSource)?;
    if source_entry.classification == IntegrationClassification::HoldForReview {
        return Err(OperationError::HoldForReview);
    }
    let source = source_entry.source.as_ref().ok_or(OperationError::UnknownSource)?;
    if source.repository_id != expected_repo_id
        || source.owner != owner
        || source.repository != repository
        || source.release_endpoint
            != format!("https://api.github.com/repos/{owner}/{repository}/releases?per_page=100")
    {
        return Err(OperationError::UnknownSource);
    }
    source.validate_policy(&entry.id).map_err(|_| OperationError::UnknownSource)?;

    let release = resolution.release.as_ref().ok_or(OperationError::InvalidPlan)?;
    let candidate = resolution.candidate.as_ref().ok_or(OperationError::InvalidPlan)?;
    if release.release_id == 0
        || release.tag.is_empty()
        || release.version.is_empty()
        || release.published_at.is_empty()
        || release.retrieved_at_epoch == 0
        || candidate.architecture != architecture
        || candidate.integrity.algorithm != "SHA-256"
        || candidate.integrity.asset_name != candidate.asset.name
        || candidate.integrity.release_id != release.release_id
        || candidate.integrity.retrieved_at_epoch != release.retrieved_at_epoch
        || candidate.asset.size == 0
        || !valid_sha256(&candidate.integrity.value)
        || candidate.asset.name.is_empty()
        || candidate.asset.name != filename_from_url(&candidate.asset.download_url).unwrap_or_default()
    {
        return Err(OperationError::InvalidPlan);
    }
    let expected_asset_prefix = format!(
        "https://github.com/{owner}/{repository}/releases/download/{}/",
        release.tag
    );
    if !candidate.asset.download_url.starts_with(&expected_asset_prefix)
        || candidate.asset.download_url.contains('@')
    {
        return Err(OperationError::InvalidPlan);
    }

    let expected_signer = signer_policy(&entry.id);
    let package_identity = candidate.identity.clone();
    if entry.id == "translucenttb" {
        let identity = package_identity.as_ref().ok_or(OperationError::PackageIdentityMismatch)?;
        if identity.name != "28017CharlesMilette.TranslucentTB"
            || identity.publisher != "CN=04797BBC-C7BB-462F-9B66-331C81E27C0E"
            || candidate.format != PackageFormat::MsixBundle
        {
            return Err(OperationError::PackageIdentityMismatch);
        }
    } else if candidate.format != PackageFormat::Exe || package_identity.is_some() {
        return Err(OperationError::InvalidPlan);
    }

    let primary_asset = PlannedAsset {
        role: "primary".to_owned(),
        asset_name: candidate.asset.name.clone(),
        exact_url: candidate.asset.download_url.clone(),
        size_bytes: candidate.asset.size,
        expected_sha256: candidate.integrity.value.to_ascii_lowercase(),
        digest_source: candidate.integrity.source_url.clone(),
        expected_signer,
        package_identity: package_identity.clone(),
        architecture,
    };

    let dependencies = if entry.id == "translucenttb" {
        build_dependencies(
            &candidate.dependencies,
            architecture,
            resolved_dependencies,
        )?
    } else {
        if !candidate.dependencies.is_empty() || !resolved_dependencies.is_empty() {
            return Err(OperationError::InvalidPlan);
        }
        Vec::new()
    };

    let canonical_source = format!("https://github.com/{owner}/{repository}");
    let mut plan = OperationPlan {
        id: operation_id,
        operation_type: OperationType::Install,
        catalog_id: entry.id.clone(),
        display_name: entry.name.clone(),
        publisher: publisher.to_owned(),
        canonical_source,
        repository_owner: owner.to_owned(),
        repository_name: repository.to_owned(),
        repository_id: expected_repo_id,
        release_tag: release.tag.clone(),
        release_id: release.release_id,
        version: release.version.clone(),
        release_published_at: release.published_at.clone(),
        metadata_retrieved_at: release.retrieved_at_epoch,
        native_architecture: architecture,
        package_format: candidate.format,
        primary_asset,
        package_identity,
        dependencies,
        install_scope: scope.to_owned(),
        elevation_required: elevation,
        known_system_effects: effects,
        configuration_concerns: concerns,
        force_update_from_any_version: candidate.force_update_from_any_version,
        reviewed_fingerprint: String::new(),
    };
    plan.reviewed_fingerprint = plan.computed_fingerprint();
    Ok(plan)
}

fn build_dependencies(
    feed_dependencies: &[PackageDependency],
    architecture: PackageArchitecture,
    resolved: &[ResolvedDependencyAsset],
) -> Result<Vec<PlannedDependency>, OperationError> {
    let architecture_name = architecture_token(architecture)?;
    let selected = feed_dependencies
        .iter()
        .filter(|dependency| dependency.processor_architecture == architecture_name)
        .collect::<Vec<_>>();
    if selected.len() != 3 {
        return Err(OperationError::DependencyVerificationFailed);
    }
    let resolved_by_uri = resolved
        .iter()
        .map(|asset| (asset.package_uri.as_str(), asset))
        .collect::<HashMap<_, _>>();
    if resolved_by_uri.len() != resolved.len() || resolved.len() != selected.len() {
        return Err(OperationError::DependencyVerificationFailed);
    }

    let mut result = Vec::with_capacity(selected.len());
    for dependency in selected {
        let asset = resolved_by_uri
            .get(dependency.package_uri.as_str())
            .ok_or(OperationError::DependencyVerificationFailed)?;
        if !valid_sha256(&asset.sha256)
            || asset.size_bytes == 0
            || filename_from_url(&dependency.package_uri).as_deref()
                != Some(asset.asset_name.as_str())
            || !asset.package_uri.starts_with(
                "https://github.com/TranslucentTB/TranslucentTB/releases/download/",
            )
        {
            return Err(OperationError::DependencyVerificationFailed);
        }
        result.push(PlannedDependency {
            identity: PackageIdentity {
                name: dependency.name.clone(),
                publisher: dependency.publisher.clone(),
                version: dependency.version.clone(),
            },
            architecture,
            asset: PlannedAsset {
                role: "dependency".to_owned(),
                asset_name: asset.asset_name.clone(),
                exact_url: dependency.package_uri.clone(),
                size_bytes: asset.size_bytes,
                expected_sha256: asset.sha256.to_ascii_lowercase(),
                digest_source: asset.digest_source.clone(),
                expected_signer: ExpectedSignerPolicy::ExactSubject {
                    common_name: "Microsoft Corporation".to_owned(),
                    organization: Some("Microsoft Corporation".to_owned()),
                    country: Some("US".to_owned()),
                },
                package_identity: Some(PackageIdentity {
                    name: dependency.name.clone(),
                    publisher: dependency.publisher.clone(),
                    version: dependency.version.clone(),
                }),
                architecture,
            },
        });
    }
    result.sort_by(|left, right| left.identity.name.cmp(&right.identity.name));
    Ok(result)
}

fn signer_policy(catalog_id: &str) -> ExpectedSignerPolicy {
    match catalog_id {
        "translucenttb" => ExpectedSignerPolicy::ExactSubject {
            common_name: "04797BBC-C7BB-462F-9B66-331C81E27C0E".to_owned(),
            organization: None,
            country: None,
        },
        "rainmeter" => ExpectedSignerPolicy::Unresolved {
            reason: "Stage 06 names SignPath Foundation/SignPath.io but does not pin an independently verified certificate identity.".to_owned(),
        },
        "windynamicdesktop" => ExpectedSignerPolicy::Unresolved {
            reason: "Stage 06 does not establish the expected Authenticode signer identity.".to_owned(),
        },
        _ => ExpectedSignerPolicy::Unresolved {
            reason: "No audited signer policy exists for this integration.".to_owned(),
        },
    }
}

fn architecture_token(architecture: PackageArchitecture) -> Result<&'static str, OperationError> {
    match architecture {
        PackageArchitecture::X86 => Ok("x86"),
        PackageArchitecture::X64 => Ok("x64"),
        PackageArchitecture::Arm64 => Ok("arm64"),
        PackageArchitecture::Bundle => Err(OperationError::ArchitectureMismatch),
    }
}

fn valid_sha256(value: &str) -> bool {
    value.len() == 64 && value.bytes().all(|byte| byte.is_ascii_hexdigit())
}

fn filename_from_url(url: &str) -> Option<String> {
    let (path, filename) = url.rsplit_once('/')?;
    if path.is_empty()
        || filename.is_empty()
        || filename == "."
        || filename == ".."
        || filename.chars().any(|character| matches!(character, '\\' | '/' | ':' | '@'))
    {
        return None;
    }
    Some(filename.to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        catalog::{CategoryId, EntryOrigin},
        integrations::model::{
            AppInstallerMetadata, IntegrityMetadata, PackageCandidate, PackageIdentity,
            ReleaseAsset, ReleaseMetadata,
        },
    };

    fn ttb_dependencies() -> Vec<crate::integrations::model::PackageDependency> {
        let microsoft = "CN=Microsoft Corporation, O=Microsoft Corporation, L=Redmond, S=Washington, C=US";
        [
            ("Microsoft.VCLibs.140.00.UWPDesktop", "14.0.33728.0", "x64", "vclibs-desktop-x64.appx", "2024.3"),
            ("Microsoft.VCLibs.140.00.UWPDesktop", "14.0.33728.0", "arm64", "vclibs-desktop-arm64.appx", "2024.3"),
            ("Microsoft.VCLibs.140.00", "14.0.33519.0", "x64", "vclibs-uwp-x64.appx", "2024.3"),
            ("Microsoft.VCLibs.140.00", "14.0.33519.0", "arm64", "vclibs-uwp-arm64.appx", "2024.3"),
            ("Microsoft.UI.Xaml.2.8", "8.2501.31001.0", "x64", "winui-x64.appx", "2026.1"),
            ("Microsoft.UI.Xaml.2.8", "8.2501.31001.0", "arm64", "winui-arm64.appx", "2026.1"),
        ]
        .into_iter()
        .map(|(name, version, architecture, filename, tag)| {
            crate::integrations::model::PackageDependency {
                name: name.into(),
                publisher: microsoft.into(),
                version: version.into(),
                processor_architecture: architecture.into(),
                package_uri: format!("https://github.com/TranslucentTB/TranslucentTB/releases/download/{tag}/{filename}"),
            }
        })
        .collect()
    }

    fn resolved_ttb_dependencies(id: &str) -> Vec<ResolvedDependencyAsset> {
        if id != "translucenttb" {
            return Vec::new();
        }
        ttb_dependencies()
            .into_iter()
            .filter(|dependency| dependency.processor_architecture == "x64")
            .map(|dependency| {
                let tag = dependency.package_uri.split("/download/").nth(1).unwrap().split('/').next().unwrap();
                ResolvedDependencyAsset {
                    package_uri: dependency.package_uri.clone(),
                    asset_name: filename_from_url(&dependency.package_uri).unwrap(),
                    size_bytes: 4096,
                    sha256: "b".repeat(64),
                    digest_source: format!("https://api.github.com/repos/TranslucentTB/TranslucentTB/releases/tags/{tag}"),
                }
            })
            .collect()
    }

    fn test_entry(id: &str) -> CatalogEntry {
        CatalogEntry {
            id: id.to_owned(),
            name: id.to_owned(),
            description: String::new(),
            website: None,
            category_id: Some(CategoryId::Appearance),
            origin: EntryOrigin::BundledSuggested,
        }
    }

    fn fresh_resolution(id: &str, architecture: PackageArchitecture) -> ReleaseResolution {
        let (owner, repository, repository_id, name, format, identity) = match id {
            "rainmeter" => ("rainmeter", "rainmeter", 3_887_375, "Rainmeter-4.5.28.exe", PackageFormat::Exe, None),
            "windynamicdesktop" => ("t1m0thyj", "WinDynamicDesktop", 136_674_885, "WinDynamicDesktop_5.7.0_x64_Setup.exe", PackageFormat::Exe, None),
            _ => ("TranslucentTB", "TranslucentTB", 78_483_432, "bundle.msixbundle", PackageFormat::MsixBundle, Some(PackageIdentity { name: "28017CharlesMilette.TranslucentTB".into(), publisher: "CN=04797BBC-C7BB-462F-9B66-331C81E27C0E".into(), version: "2026.4.0.0".into() })),
        };
        let tag = if id == "translucenttb" { "2026.4" } else { "v5.7.0" };
        let asset_url = format!("https://github.com/{owner}/{repository}/releases/download/{tag}/{name}");
        ReleaseResolution {
            catalog_id: id.to_owned(),
            status: ReleaseResolutionStatus::Fresh,
            architecture: Some(architecture),
            release: Some(crate::integrations::model::ReleaseMetadata {
                tag: tag.into(), version: if id == "translucenttb" { "2026.4".into() } else { "5.7.0".into() },
                release_url: format!("https://github.com/{owner}/{repository}/releases/tag/{tag}"),
                created_at: "2026-11-24T00:00:00Z".into(), published_at: "2026-11-25T00:00:00Z".into(),
                updated_at: "2026-11-25T00:00:00Z".into(), retrieved_at_epoch: 100, release_id: 1, assets: vec![]
            }),
            candidate: Some(PackageCandidate {
                asset: ReleaseAsset { name: name.into(), size: 4096, download_url: asset_url, content_type: "application/octet-stream".into(), digest: Some(format!("sha256:{}", "a".repeat(64))) },
                format, architecture, asset_architecture: architecture, identity: identity.clone(),
                integrity: IntegrityMetadata { algorithm: "SHA-256".into(), value: "a".repeat(64), source_url: format!("https://api.github.com/repos/{owner}/{repository}/releases?per_page=100"), retrieved_at_epoch: 100, release_id: 1, asset_name: name.into() },
                dependencies: if id == "translucenttb" { ttb_dependencies() } else { vec![] },
                force_update_from_any_version: false,
            }),
            appinstaller: if id == "translucenttb" { Some(AppInstallerMetadata { manifest_uri: String::new(), package_uri: String::new(), identity: identity.unwrap(), dependencies: if id == "translucenttb" { ttb_dependencies() } else { vec![] }, force_update_from_any_version: false }) } else { None },
            last_checked_at: Some(100), error: None,
        }
    }

    #[test]
    fn only_the_three_audited_catalog_ids_create_install_plans() {
        for id in ["rainmeter", "translucenttb", "windynamicdesktop"] {
            let resolution = fresh_resolution(
                id,
                if id == "translucenttb" { PackageArchitecture::X64 } else { PackageArchitecture::X64 },
            );
            assert!(build_install_plan(
                &test_entry(id), &resolution, PackageArchitecture::X64, OperationId::new(), &resolved_ttb_dependencies(id)
            ).is_ok());
        }
        for id in ["seelen-ui", "windhawk", "oyenza-studio", "snowhush", "nilesoft-shell", "skydimo", "hyperhdr", "crest-dynamic-island", "uwidgets", "lively-wallpaper"] {
            assert_eq!(
                build_install_plan(&test_entry(id), &fresh_resolution(id, PackageArchitecture::X64), PackageArchitecture::X64, OperationId::new(), &[]).unwrap_err(),
                OperationError::HoldForReview
            );
        }
    }

    #[test]
    fn user_programs_stale_metadata_and_unknown_architectures_are_blocked() {
        let mut entry = test_entry("rainmeter");
        entry.origin = EntryOrigin::UserOwned;
        assert_eq!(
            build_install_plan(&entry, &fresh_resolution("rainmeter", PackageArchitecture::X64), PackageArchitecture::X64, OperationId::new(), &[]).unwrap_err(),
            OperationError::UserProgramBlocked
        );
        let mut stale = fresh_resolution("rainmeter", PackageArchitecture::X64);
        stale.status = ReleaseResolutionStatus::Stale;
        assert_eq!(
            build_install_plan(&test_entry("rainmeter"), &stale, PackageArchitecture::X64, OperationId::new(), &[]).unwrap_err(),
            OperationError::StaleReleaseMetadata
        );
        assert_eq!(
            build_install_plan(&test_entry("rainmeter"), &fresh_resolution("rainmeter", PackageArchitecture::X64), PackageArchitecture::Bundle, OperationId::new(), &[]).unwrap_err(),
            OperationError::ArchitectureMismatch
        );
    }

    #[test]
    fn unresolved_exe_signers_are_visible_but_never_marked_installable() {
        let rainmeter = build_install_plan(
            &test_entry("rainmeter"),
            &fresh_resolution("rainmeter", PackageArchitecture::X64),
            PackageArchitecture::X64,
            OperationId::new(),
            &[],
        ).unwrap();
        assert!(!rainmeter.is_installable_candidate());
        assert!(rainmeter.elevation_required);
        let windynamicdesktop = build_install_plan(
            &test_entry("windynamicdesktop"),
            &fresh_resolution("windynamicdesktop", PackageArchitecture::X64),
            PackageArchitecture::X64,
            OperationId::new(),
            &[],
        ).unwrap();
        assert!(!windynamicdesktop.is_installable_candidate());
    }

    #[test]
    fn update_and_uninstall_have_no_stage08_plan_builder() {
        assert_eq!(OperationType::Update.as_str(), "UPDATE");
        assert_eq!(OperationType::Uninstall.as_str(), "UNINSTALL");
    }
}
