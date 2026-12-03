use std::collections::HashMap;

use serde::Deserialize;

use super::{
    error::IntegrationError,
    github::{HttpResponse, HttpValidators},
    model::{
        AppInstallerFeed, AppInstallerMetadata, AssetPolicy, GitHubSource, IntegrityMetadata,
        PackageArchitecture, PackageCandidate, PackageFormat, PackageIdentity, ReleaseAsset,
        ReleaseMetadata,
    },
};

#[derive(Debug, Deserialize)]
struct GitHubReleaseRecord {
    id: u64,
    tag_name: String,
    draft: bool,
    prerelease: bool,
    created_at: Option<String>,
    published_at: Option<String>,
    updated_at: Option<String>,
    html_url: String,
    #[serde(default)]
    assets: Vec<GitHubAssetRecord>,
}

#[derive(Debug, Deserialize)]
struct GitHubAssetRecord {
    name: String,
    size: u64,
    browser_download_url: String,
    #[serde(default)]
    content_type: Option<String>,
    #[serde(default)]
    digest: Option<String>,
}

#[derive(Clone, Debug, Default)]
pub struct ValidatedFeed {
    pub metadata: Option<AppInstallerMetadata>,
    pub etag: Option<String>,
    pub last_modified: Option<String>,
}

pub fn parse_release_list(
    response: &HttpResponse,
    source: &GitHubSource,
    retrieved_at_epoch: u64,
) -> Result<(Vec<ReleaseMetadata>, HttpValidators), IntegrationError> {
    if response.status != 200 {
        return Err(IntegrationError::HttpError);
    }
    let records: Vec<GitHubReleaseRecord> =
        serde_json::from_slice(&response.body).map_err(|_| IntegrationError::InvalidReleaseMetadata)?;
    let canonical_prefix = format!(
        "https://github.com/{}/{}/releases/tag/",
        source.owner, source.repository
    );
    let mut valid = Vec::with_capacity(records.len());

    for record in records {
        for timestamp in [
            record.created_at.as_deref(),
            record.published_at.as_deref(),
            record.updated_at.as_deref(),
        ]
        .into_iter()
        .flatten()
        {
            if !is_rfc3339_timestamp(timestamp) {
                return Err(IntegrationError::InvalidReleaseMetadata);
            }
        }

        if record.draft || record.prerelease {
            continue;
        }
        let Some(version_parts) = parse_numeric_version(&record.tag_name) else {
            continue;
        };
        let Some(created_at) = record.created_at else {
            return Err(IntegrationError::InvalidReleaseMetadata);
        };
        let Some(published_at) = record.published_at else {
            continue;
        };
        let Some(updated_at) = record.updated_at else {
            return Err(IntegrationError::InvalidReleaseMetadata);
        };
        let expected_release_url = format!("{canonical_prefix}{}", record.tag_name);
        if record.id == 0 || record.html_url != expected_release_url {
            return Err(IntegrationError::InvalidReleaseMetadata);
        }

        let mut assets = Vec::with_capacity(record.assets.len());
        for asset in record.assets {
            if asset.name.is_empty()
                || asset.name.len() > 180
                || asset.size == 0
                || !is_single_filename(&asset.name)
            {
                return Err(IntegrationError::InvalidReleaseMetadata);
            }
            let expected_url = format!(
                "https://github.com/{}/{}/releases/download/{}/{}",
                source.owner, source.repository, record.tag_name, asset.name
            );
            if asset.browser_download_url != expected_url {
                return Err(IntegrationError::InvalidReleaseMetadata);
            }
            assets.push(ReleaseAsset {
                name: asset.name,
                size: asset.size,
                download_url: asset.browser_download_url,
                content_type: asset.content_type.unwrap_or_default(),
                digest: asset.digest,
            });
        }

        valid.push((
            version_parts,
            ReleaseMetadata {
                tag: record.tag_name.clone(),
                version: record
                    .tag_name
                    .strip_prefix('v')
                    .unwrap_or(&record.tag_name)
                    .to_owned(),
                release_url: expected_release_url,
                created_at,
                published_at,
                updated_at,
                retrieved_at_epoch,
                release_id: record.id,
                assets,
            },
        ));
    }

    if valid.is_empty() {
        return Err(IntegrationError::NoStableRelease);
    }
    valid.sort_by(|left, right| {
        left.0
            .cmp(&right.0)
            .then_with(|| left.1.published_at.cmp(&right.1.published_at))
    });
    let newest = valid.pop().ok_or(IntegrationError::NoStableRelease)?.1;
    Ok((vec![newest], HttpValidators {
        etag: response.validators.etag.clone(),
        last_modified: response.validators.last_modified.clone(),
    }))
}

pub fn select_package_candidate(
    catalog_id: &str,
    source: &GitHubSource,
    release: &ReleaseMetadata,
    architecture: PackageArchitecture,
    appinstaller: Option<&AppInstallerMetadata>,
) -> Result<PackageCandidate, IntegrationError> {
    let (asset, format, asset_architecture, identity, dependencies, force_update) =
        match (&source.asset_policy, catalog_id) {
            (
                AssetPolicy::RainmeterInstaller {
                    supported_architectures,
                },
                "rainmeter",
            ) => {
                ensure_supported_architecture(architecture, supported_architectures)?;
                let parts = parse_numeric_version(&release.tag).ok_or(IntegrationError::InvalidReleaseMetadata)?;
                if parts.len() < 3 {
                    return Err(IntegrationError::InvalidReleaseMetadata);
                }
                let expected_name = format!("Rainmeter-{}.{}.{}.exe", parts[0], parts[1], parts[2]);
                let asset = exact_asset(&release.assets, &expected_name)?;
                (
                    asset,
                    PackageFormat::Exe,
                    architecture,
                    None,
                    Vec::new(),
                    false,
                )
            }
            (
                AssetPolicy::WinDynamicDesktopSetup {
                    supported_architectures,
                },
                "windynamicdesktop",
            ) => {
                ensure_supported_architecture(architecture, supported_architectures)?;
                let version = release.version.as_str();
                let arch = architecture_token(architecture)?;
                let expected_name =
                    format!("WinDynamicDesktop_{version}_{arch}_Setup.exe");
                let asset = exact_asset(&release.assets, &expected_name)?;
                (
                    asset,
                    PackageFormat::Exe,
                    architecture,
                    None,
                    Vec::new(),
                    false,
                )
            }
            (
                AssetPolicy::TranslucentTbBundle {
                    supported_architectures,
                    bundle_asset,
                },
                "translucenttb",
            ) => {
                ensure_supported_architecture(architecture, supported_architectures)?;
                let feed = appinstaller.ok_or(IntegrationError::InvalidReleaseMetadata)?;
                if !same_major_minor(&feed.identity.version, &release.version) {
                    return Err(IntegrationError::InvalidReleaseMetadata);
                }
                let asset = exact_asset(&release.assets, bundle_asset)?;
                if asset.download_url != feed.package_uri {
                    return Err(IntegrationError::InvalidReleaseMetadata);
                }
                (
                    asset,
                    PackageFormat::MsixBundle,
                    PackageArchitecture::Bundle,
                    Some(feed.identity.clone()),
                    feed.dependencies.clone(),
                    feed.force_update_from_any_version,
                )
            }
            _ => return Err(IntegrationError::UnknownSource),
        };

    let expected_asset_prefix = format!(
        "https://github.com/{}/{}/releases/download/{}/",
        source.owner, source.repository, release.tag
    );
    if !asset.download_url.starts_with(&expected_asset_prefix)
        || asset.download_url.contains('@')
    {
        return Err(IntegrationError::InvalidReleaseMetadata);
    }

    let digest = parse_sha256(asset.digest.as_deref().ok_or(IntegrationError::InvalidIntegrityMetadata)?)?;
    let integrity = IntegrityMetadata {
        algorithm: "SHA-256".to_owned(),
        value: digest,
        source_url: format!(
            "https://api.github.com/repos/{}/{}/releases",
            source.owner, source.repository
        ),
        retrieved_at_epoch: release.retrieved_at_epoch,
        release_id: release.release_id,
        asset_name: asset.name.clone(),
    };

    Ok(PackageCandidate {
        asset,
        format,
        architecture,
        asset_architecture,
        identity,
        integrity,
        dependencies,
        force_update_from_any_version: force_update,
    })
}

pub fn parse_appinstaller_feed(
    body: &[u8],
    feed: &AppInstallerFeed,
    release: &ReleaseMetadata,
) -> Result<AppInstallerMetadata, IntegrationError> {
    if body.len() > 64 * 1024 {
        return Err(IntegrationError::InvalidReleaseMetadata);
    }
    let xml = std::str::from_utf8(body).map_err(|_| IntegrationError::InvalidReleaseMetadata)?;
    if xml.contains("<!DOCTYPE") || xml.contains("<!ENTITY") {
        return Err(IntegrationError::InvalidReleaseMetadata);
    }

    let root = first_tag_attributes(xml, "AppInstaller")?;
    if root.get("Uri").map(String::as_str) != Some(feed.manifest_uri.as_str()) {
        return Err(IntegrationError::InvalidReleaseMetadata);
    }

    let main = first_tag_attributes(xml, "MainBundle")?;
    let name = required_attribute(&main, "Name")?;
    let publisher = required_attribute(&main, "Publisher")?;
    let version = required_attribute(&main, "Version")?;
    let package_uri = required_attribute(&main, "Uri")?;
    if name != feed.package_name || publisher != feed.publisher {
        return Err(IntegrationError::InvalidReleaseMetadata);
    }
    if !same_major_minor(&version, &release.version) {
        return Err(IntegrationError::InvalidReleaseMetadata);
    }
    if !package_uri.starts_with("https://github.com/TranslucentTB/TranslucentTB/releases/download/")
    {
        return Err(IntegrationError::InvalidReleaseMetadata);
    }

    let mut dependencies = Vec::new();
    let mut required_architectures: HashMap<(String, String), bool> = HashMap::new();
    let microsoft_publisher =
        "CN=Microsoft Corporation, O=Microsoft Corporation, L=Redmond, S=Washington, C=US";
    for attrs in all_tag_attributes(xml, "Package")? {
        let dependency_name = required_attribute(&attrs, "Name")?;
        let dependency_publisher = required_attribute(&attrs, "Publisher")?;
        let dependency_version = required_attribute(&attrs, "Version")?;
        let dependency_arch = required_attribute(&attrs, "ProcessorArchitecture")?;
        let dependency_uri = required_attribute(&attrs, "Uri")?;

        if dependency_publisher != microsoft_publisher
            || !matches!(dependency_arch.as_str(), "x64" | "arm64")
            || !dependency_uri.starts_with(
                "https://github.com/TranslucentTB/TranslucentTB/releases/download/",
            )
            || parse_numeric_version(&dependency_version).is_none()
        {
            return Err(IntegrationError::InvalidReleaseMetadata);
        }

        let key = (dependency_name.clone(), dependency_arch.clone());
        if required_architectures.insert(key, true).is_some() {
            return Err(IntegrationError::InvalidReleaseMetadata);
        }
        dependencies.push(PackageIdentity {
            name: dependency_name,
            publisher: dependency_publisher,
            version: dependency_version,
        });
    }

    if required_architectures.len() != 6 {
        return Err(IntegrationError::InvalidReleaseMetadata);
    }

    for name in [
        "Microsoft.VCLibs.140.00.UWPDesktop",
        "Microsoft.VCLibs.140.00",
        "Microsoft.UI.Xaml.2.8",
    ] {
        for architecture in ["x64", "arm64"] {
            if !required_architectures.contains_key(&(name.to_owned(), architecture.to_owned())) {
                return Err(IntegrationError::InvalidReleaseMetadata);
            }
        }
    }

    let force_update_from_any_version = xml.contains("<ForceUpdateFromAnyVersion>true</ForceUpdateFromAnyVersion>");
    if !xml.contains("<OnLaunch") || !xml.contains("<AutomaticBackgroundTask") {
        return Err(IntegrationError::InvalidReleaseMetadata);
    }

    Ok(AppInstallerMetadata {
        manifest_uri: feed.manifest_uri.clone(),
        package_uri,
        identity: PackageIdentity {
            name,
            publisher,
            version,
        },
        dependencies,
        force_update_from_any_version,
    })
}

fn ensure_supported_architecture(
    architecture: PackageArchitecture,
    supported: &[String],
) -> Result<(), IntegrationError> {
    let token = match architecture {
        PackageArchitecture::X86 => "x86",
        PackageArchitecture::X64 => "x64",
        PackageArchitecture::Arm64 => "arm64",
        PackageArchitecture::Bundle => return Err(IntegrationError::UnsupportedArchitecture),
    };
    if supported.iter().any(|value| value == token) {
        Ok(())
    } else {
        Err(IntegrationError::UnsupportedArchitecture)
    }
}

fn architecture_token(architecture: PackageArchitecture) -> Result<&'static str, IntegrationError> {
    match architecture {
        PackageArchitecture::X86 => Ok("x86"),
        PackageArchitecture::X64 => Ok("x64"),
        PackageArchitecture::Arm64 => Ok("arm64"),
        PackageArchitecture::Bundle => Err(IntegrationError::UnsupportedArchitecture),
    }
}

fn exact_asset(assets: &[ReleaseAsset], expected_name: &str) -> Result<ReleaseAsset, IntegrationError> {
    let matches = assets
        .iter()
        .filter(|asset| asset.name == expected_name)
        .collect::<Vec<_>>();
    match matches.as_slice() {
        [] => Err(IntegrationError::NoMatchingAsset),
        [asset] => Ok((*asset).clone()),
        _ => Err(IntegrationError::AmbiguousAsset),
    }
}

fn parse_sha256(value: &str) -> Result<String, IntegrationError> {
    let digest = value
        .strip_prefix("sha256:")
        .ok_or(IntegrationError::InvalidIntegrityMetadata)?;
    if digest.len() != 64 || !digest.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return Err(IntegrationError::InvalidIntegrityMetadata);
    }
    Ok(digest.to_ascii_lowercase())
}

fn parse_numeric_version(value: &str) -> Option<Vec<u64>> {
    let normalized = value.strip_prefix('v').unwrap_or(value);
    let components = normalized.split('.').collect::<Vec<_>>();
    if !(2..=4).contains(&components.len()) {
        return None;
    }
    let mut result = Vec::with_capacity(components.len());
    for component in components {
        if component.is_empty() || !component.bytes().all(|byte| byte.is_ascii_digit()) {
            return None;
        }
        result.push(component.parse().ok()?);
    }
    Some(result)
}

fn same_major_minor(left: &str, right: &str) -> bool {
    let Some(mut left) = parse_numeric_version(left) else {
        return false;
    };
    let Some(mut right) = parse_numeric_version(right) else {
        return false;
    };
    while left.len() > 2 && left.last() == Some(&0) {
        left.pop();
    }
    while right.len() > 2 && right.last() == Some(&0) {
        right.pop();
    }
    left == right
}

fn is_single_filename(value: &str) -> bool {
    !value.is_empty()
        && !value.contains('/')
        && !value.contains('\\')
        && value != "."
        && value != ".."
}

pub fn is_rfc3339_timestamp(value: &str) -> bool {
    let bytes = value.as_bytes();
    if bytes.len() < 20
        || bytes.get(4) != Some(&b'-')
        || bytes.get(7) != Some(&b'-')
        || !matches!(bytes.get(10), Some(b'T' | b't'))
        || bytes.get(13) != Some(&b':')
        || bytes.get(16) != Some(&b':')
    {
        return false;
    }
    let digits = |range: std::ops::Range<usize>| {
        bytes
            .get(range)
            .is_some_and(|part| part.iter().all(u8::is_ascii_digit))
    };
    if !digits(0..4)
        || !digits(5..7)
        || !digits(8..10)
        || !digits(11..13)
        || !digits(14..16)
        || !digits(17..19)
    {
        return false;
    }

    let year = value[0..4].parse::<u32>().ok();
    let month = value[5..7].parse::<u32>().ok();
    let day = value[8..10].parse::<u32>().ok();
    let hour = value[11..13].parse::<u32>().ok();
    let minute = value[14..16].parse::<u32>().ok();
    let second = value[17..19].parse::<u32>().ok();
    let (Some(year), Some(month), Some(day), Some(hour), Some(minute), Some(second)) =
        (year, month, day, hour, minute, second)
    else {
        return false;
    };
    let leap = year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
    let month_days = match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if leap => 29,
        2 => 28,
        _ => return false,
    };
    if day == 0 || day > month_days || hour > 23 || minute > 59 || second > 60 {
        return false;
    }

    let mut index = 19;
    if bytes.get(index) == Some(&b'.') {
        index += 1;
        let start = index;
        while bytes.get(index).is_some_and(u8::is_ascii_digit) {
            index += 1;
        }
        if index == start {
            return false;
        }
    }
    match bytes.get(index) {
        Some(b'Z' | b'z') => index += 1,
        Some(b'+' | b'-') => {
            index += 1;
            if bytes.len() < index + 5
                || !digits(index..index + 2)
                || bytes.get(index + 2) != Some(&b':')
                || !digits(index + 3..index + 5)
            {
                return false;
            }
            let offset_hour = value[index..index + 2].parse::<u32>().ok();
            let offset_minute = value[index + 3..index + 5].parse::<u32>().ok();
            if offset_hour.is_none_or(|number| number > 23)
                || offset_minute.is_none_or(|number| number > 59)
            {
                return false;
            }
            index += 5;
        }
        _ => return false,
    }
    index == bytes.len()
}

fn first_tag_attributes(xml: &str, tag: &str) -> Result<HashMap<String, String>, IntegrationError> {
    all_tag_attributes(xml, tag)?
        .into_iter()
        .next()
        .ok_or(IntegrationError::InvalidReleaseMetadata)
}

fn all_tag_attributes(
    xml: &str,
    tag: &str,
) -> Result<Vec<HashMap<String, String>>, IntegrationError> {
    let needle = format!("<{tag}");
    let mut search_from = 0;
    let mut items = Vec::new();
    while let Some(relative) = xml[search_from..].find(&needle) {
        let start = search_from + relative;
        let boundary = xml.as_bytes().get(start + needle.len()).copied();
        if !matches!(boundary, Some(b' ' | b'\t' | b'\r' | b'\n' | b'/' | b'>')) {
            search_from = start + needle.len();
            continue;
        }
        let close = xml[start..]
            .find('>')
            .map(|offset| start + offset)
            .ok_or(IntegrationError::InvalidReleaseMetadata)?;
        let body = &xml[start + needle.len()..close];
        items.push(parse_attributes(body)?);
        search_from = close + 1;
    }
    Ok(items)
}

fn parse_attributes(raw: &str) -> Result<HashMap<String, String>, IntegrationError> {
    let bytes = raw.as_bytes();
    let mut index = 0;
    let mut attributes = HashMap::new();
    while index < bytes.len() {
        while bytes.get(index).is_some_and(u8::is_ascii_whitespace) || bytes.get(index) == Some(&b'/') {
            index += 1;
        }
        if index >= bytes.len() {
            break;
        }
        let name_start = index;
        while bytes.get(index).is_some_and(|byte| {
            byte.is_ascii_alphanumeric() || matches!(*byte, b':' | b'_' | b'-' | b'.')
        }) {
            index += 1;
        }
        if name_start == index {
            return Err(IntegrationError::InvalidReleaseMetadata);
        }
        let name = &raw[name_start..index];
        while bytes.get(index).is_some_and(u8::is_ascii_whitespace) {
            index += 1;
        }
        if bytes.get(index) != Some(&b'=') {
            return Err(IntegrationError::InvalidReleaseMetadata);
        }
        index += 1;
        while bytes.get(index).is_some_and(u8::is_ascii_whitespace) {
            index += 1;
        }
        let quote = *bytes.get(index).ok_or(IntegrationError::InvalidReleaseMetadata)?;
        if quote != b'"' && quote != b'\'' {
            return Err(IntegrationError::InvalidReleaseMetadata);
        }
        index += 1;
        let value_start = index;
        while bytes.get(index).is_some_and(|byte| *byte != quote) {
            if *bytes.get(index).ok_or(IntegrationError::InvalidReleaseMetadata)? == b'&' {
                return Err(IntegrationError::InvalidReleaseMetadata);
            }
            index += 1;
        }
        if index >= bytes.len() {
            return Err(IntegrationError::InvalidReleaseMetadata);
        }
        let value = raw[value_start..index].to_owned();
        index += 1;
        if attributes.insert(name.to_owned(), value).is_some() {
            return Err(IntegrationError::InvalidReleaseMetadata);
        }
    }
    Ok(attributes)
}

fn required_attribute(
    attributes: &HashMap<String, String>,
    name: &str,
) -> Result<String, IntegrationError> {
    attributes
        .get(name)
        .filter(|value| !value.is_empty())
        .cloned()
        .ok_or(IntegrationError::InvalidReleaseMetadata)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stable_release_selection_rejects_drafts_prereleases_and_channels() {
        let raw = r#"[
            {"id":1,"tag_name":"v1.0.0","draft":false,"prerelease":false,"created_at":"2026-01-01T00:00:00Z","published_at":"2026-01-01T00:00:00Z","updated_at":"2026-01-01T00:00:00Z","html_url":"https://github.com/owner/repo/releases/tag/v1.0.0","assets":[]},
            {"id":2,"tag_name":"v9.0.0-beta.1","draft":false,"prerelease":true,"created_at":"2026-02-01T00:00:00Z","published_at":"2026-02-01T00:00:00Z","updated_at":"2026-02-01T00:00:00Z","html_url":"https://github.com/owner/repo/releases/tag/v9.0.0-beta.1","assets":[]},
            {"id":3,"tag_name":"v99.0.0","draft":true,"prerelease":false,"created_at":"2026-03-01T00:00:00Z","published_at":"2026-03-01T00:00:00Z","updated_at":"2026-03-01T00:00:00Z","html_url":"https://github.com/owner/repo/releases/tag/v99.0.0","assets":[]},
            {"id":4,"tag_name":"v8.0.0-nightly","draft":false,"prerelease":false,"created_at":"2026-04-01T00:00:00Z","published_at":"2026-04-01T00:00:00Z","updated_at":"2026-04-01T00:00:00Z","html_url":"https://github.com/owner/repo/releases/tag/v8.0.0-nightly","assets":[]}
        ]"#;
        let source = GitHubSource {
            kind: "github_releases".to_owned(),
            owner: "owner".to_owned(),
            repository: "repo".to_owned(),
            repository_id: 1,
            release_endpoint: "https://api.github.com/repos/owner/repo/releases?per_page=100".to_owned(),
            asset_policy: AssetPolicy::RainmeterInstaller { supported_architectures: vec!["x86".into(), "x64".into()] },
            appinstaller_feed: None,
        };
        let response = HttpResponse {
            status: 200,
            body: raw.as_bytes().to_vec(),
            validators: HttpValidators::default(),
        };
        let (selected, _) = parse_release_list(&response, &source, 10).unwrap();
        assert_eq!(selected.len(), 1);
        assert_eq!(selected[0].version, "1.0.0");
    }

    #[test]
    fn appinstaller_version_must_match_full_release_version_after_zero_padding() {
        assert!(same_major_minor("2026.4.0.0", "2026.4"));
        assert!(same_major_minor("2026.4", "2026.4.0.0"));
        assert!(same_major_minor("5.7.0.0", "5.7"));
        assert!(!same_major_minor("2026.4.99.0", "2026.4"));
        assert!(!same_major_minor("2026.5.0.0", "2026.4"));
    }

    #[test]
    fn malformed_timestamps_are_rejected() {
        assert!(!is_rfc3339_timestamp("2026-02-30T12:00:00Z"));
        assert!(!is_rfc3339_timestamp("not-a-date"));
        assert!(is_rfc3339_timestamp("2026-12-03T12:30:45Z"));
    }

    #[test]
    fn exact_assets_are_required_and_duplicate_matches_are_ambiguous() {
        let asset = ReleaseAsset {
            name: "WinDynamicDesktop_5.7.0_x64_Setup.exe".into(),
            size: 10,
            download_url: "https://github.com/t1m0thyj/WinDynamicDesktop/releases/download/v5.7.0/WinDynamicDesktop_5.7.0_x64_Setup.exe".into(),
            content_type: "application/octet-stream".into(),
            digest: Some(format!("sha256:{}", "a".repeat(64))),
        };
        assert!(exact_asset(std::slice::from_ref(&asset), &asset.name).is_ok());
        assert_eq!(exact_asset(&[asset.clone(), asset.clone()], &asset.name).unwrap_err(), IntegrationError::AmbiguousAsset);
        assert_eq!(exact_asset(&[], &asset.name).unwrap_err(), IntegrationError::NoMatchingAsset);
    }

    #[test]
    fn sha256_metadata_is_normalized_and_malformed_values_fail() {
        assert_eq!(parse_sha256(&format!("sha256:{}", "A".repeat(64))).unwrap(), "a".repeat(64));
        assert!(parse_sha256("sha256:1234").is_err());
        assert!(parse_sha256(&format!("sha1:{}", "a".repeat(64))).is_err());
    }

    #[test]
    fn translucent_appinstaller_feed_identity_version_and_dependencies_are_validated() {
        let xml = r#"<?xml version="1.0" encoding="utf-8"?>
<AppInstaller Uri="https://translucenttb.github.io/TranslucentTB.appinstaller">
<MainBundle Name="28017CharlesMilette.TranslucentTB" Publisher="CN=04797BBC-C7BB-462F-9B66-331C81E27C0E" Version="2026.4.0.0" Uri="https://github.com/TranslucentTB/TranslucentTB/releases/download/2026.4/bundle.msixbundle" />
<Dependencies>
<Package Name="Microsoft.VCLibs.140.00.UWPDesktop" Publisher="CN=Microsoft Corporation, O=Microsoft Corporation, L=Redmond, S=Washington, C=US" Version="14.0.33728.0" ProcessorArchitecture="x64" Uri="https://github.com/TranslucentTB/TranslucentTB/releases/download/2024.3/vclibs-desktop-x64.appx" />
<Package Name="Microsoft.VCLibs.140.00.UWPDesktop" Publisher="CN=Microsoft Corporation, O=Microsoft Corporation, L=Redmond, S=Washington, C=US" Version="14.0.33728.0" ProcessorArchitecture="arm64" Uri="https://github.com/TranslucentTB/TranslucentTB/releases/download/2024.3/vclibs-desktop-arm64.appx" />
<Package Name="Microsoft.VCLibs.140.00" Publisher="CN=Microsoft Corporation, O=Microsoft Corporation, L=Redmond, S=Washington, C=US" Version="14.0.33519.0" ProcessorArchitecture="x64" Uri="https://github.com/TranslucentTB/TranslucentTB/releases/download/2024.3/vclibs-uwp-x64.appx" />
<Package Name="Microsoft.VCLibs.140.00" Publisher="CN=Microsoft Corporation, O=Microsoft Corporation, L=Redmond, S=Washington, C=US" Version="14.0.33519.0" ProcessorArchitecture="arm64" Uri="https://github.com/TranslucentTB/TranslucentTB/releases/download/2024.3/vclibs-uwp-arm64.appx" />
<Package Name="Microsoft.UI.Xaml.2.8" Publisher="CN=Microsoft Corporation, O=Microsoft Corporation, L=Redmond, S=Washington, C=US" Version="8.2501.31001.0" ProcessorArchitecture="x64" Uri="https://github.com/TranslucentTB/TranslucentTB/releases/download/2026.1/winui-x64.appx" />
<Package Name="Microsoft.UI.Xaml.2.8" Publisher="CN=Microsoft Corporation, O=Microsoft Corporation, L=Redmond, S=Washington, C=US" Version="8.2501.31001.0" ProcessorArchitecture="arm64" Uri="https://github.com/TranslucentTB/TranslucentTB/releases/download/2026.1/winui-arm64.appx" />
</Dependencies>
<UpdateSettings><OnLaunch HoursBetweenUpdateChecks="24" /><AutomaticBackgroundTask /><ForceUpdateFromAnyVersion>true</ForceUpdateFromAnyVersion></UpdateSettings>
</AppInstaller>"#;
        let feed = AppInstallerFeed {
            url: "https://raw.githubusercontent.com/TranslucentTB/TranslucentTB.github.io/master/TranslucentTB.appinstaller".into(),
            manifest_uri: "https://translucenttb.github.io/TranslucentTB.appinstaller".into(),
            package_name: "28017CharlesMilette.TranslucentTB".into(),
            publisher: "CN=04797BBC-C7BB-462F-9B66-331C81E27C0E".into(),
        };
        let release = ReleaseMetadata {
            tag: "2026.4".into(),
            version: "2026.4".into(),
            release_url: "https://github.com/TranslucentTB/TranslucentTB/releases/tag/2026.4".into(),
            created_at: "2026-11-24T22:17:32Z".into(),
            published_at: "2026-11-25T22:28:37Z".into(),
            updated_at: "2026-11-25T23:53:55Z".into(),
            retrieved_at_epoch: 1,
            release_id: 1,
            assets: vec![ReleaseAsset {
                name: "bundle.msixbundle".to_owned(),
                size: 4096,
                download_url: "https://github.com/TranslucentTB/TranslucentTB/releases/download/2026.4/bundle.msixbundle".to_owned(),
                content_type: "application/octet-stream".to_owned(),
                digest: Some(format!("sha256:{}", "b".repeat(64))),
            }],
        };
        let parsed = parse_appinstaller_feed(xml.as_bytes(), &feed, &release).unwrap();
        assert_eq!(parsed.identity.name, feed.package_name);
        assert!(parsed.force_update_from_any_version);
        assert_eq!(parsed.dependencies.len(), 6);

        let mut source = fixture_source(
            "TranslucentTB",
            "TranslucentTB",
            AssetPolicy::TranslucentTbBundle {
                supported_architectures: vec!["x64".into(), "arm64".into()],
                bundle_asset: "bundle.msixbundle".into(),
            },
        );
        source.appinstaller_feed = Some(feed.clone());
        for architecture in [PackageArchitecture::X64, PackageArchitecture::Arm64] {
            let candidate = select_package_candidate(
                "translucenttb",
                &source,
                &release,
                architecture,
                Some(&parsed),
            )
            .unwrap();
            assert_eq!(candidate.asset.name, "bundle.msixbundle");
            assert_eq!(candidate.identity.as_ref().unwrap().publisher, feed.publisher);
            assert_eq!(candidate.dependencies.len(), 6);
            assert!(candidate.force_update_from_any_version);
        }
        assert_eq!(
            select_package_candidate(
                "translucenttb",
                &source,
                &release,
                PackageArchitecture::X86,
                Some(&parsed),
            )
            .unwrap_err(),
            IntegrationError::UnsupportedArchitecture
        );
        assert!(parse_appinstaller_feed(
            xml.replace("CN=04797BBC-C7BB-462F-9B66-331C81E27C0E", "CN=Unexpected")
                .as_bytes(),
            &feed,
            &release
        ).is_err());
    }

    fn fixture_source(owner: &str, repository: &str, policy: AssetPolicy) -> GitHubSource {
        GitHubSource {
            kind: "github_releases".to_owned(),
            owner: owner.to_owned(),
            repository: repository.to_owned(),
            repository_id: 7,
            release_endpoint: format!(
                "https://api.github.com/repos/{owner}/{repository}/releases?per_page=100"
            ),
            asset_policy: policy,
            appinstaller_feed: None,
        }
    }

    fn fixture_release(version: &str, tag: &str, assets: Vec<ReleaseAsset>) -> ReleaseMetadata {
        ReleaseMetadata {
            tag: tag.to_owned(),
            version: version.to_owned(),
            release_url: format!("https://github.com/fixture/fixture/releases/tag/{tag}"),
            created_at: "2026-01-01T00:00:00Z".to_owned(),
            published_at: "2026-01-01T00:00:00Z".to_owned(),
            updated_at: "2026-01-01T00:00:00Z".to_owned(),
            retrieved_at_epoch: 1_800_000_000,
            release_id: 7,
            assets,
        }
    }

    fn fixture_asset(repository: &str, tag: &str, name: &str) -> ReleaseAsset {
        ReleaseAsset {
            name: name.to_owned(),
            size: 1024,
            download_url: format!(
                "https://github.com/{repository}/releases/download/{tag}/{name}"
            ),
            content_type: "application/octet-stream".to_owned(),
            digest: Some(format!("sha256:{}", "a".repeat(64))),
        }
    }

    #[test]
    fn windynamicdesktop_selects_only_the_exact_setup_for_each_native_architecture() {
        let source = fixture_source("t1m0thyj", "WinDynamicDesktop", AssetPolicy::WinDynamicDesktopSetup {
            supported_architectures: vec!["x86".into(), "x64".into(), "arm64".into()],
        });
        let assets = ["x86", "x64", "arm64"]
            .into_iter()
            .map(|arch| {
                fixture_asset(
                    "t1m0thyj/WinDynamicDesktop",
                    "v5.7.0",
                    &format!("WinDynamicDesktop_5.7.0_{arch}_Setup.exe"),
                )
            })
            .collect::<Vec<_>>();
        let release = fixture_release("5.7.0", "v5.7.0", assets);

        for (architecture, expected) in [
            (PackageArchitecture::X86, "WinDynamicDesktop_5.7.0_x86_Setup.exe"),
            (PackageArchitecture::X64, "WinDynamicDesktop_5.7.0_x64_Setup.exe"),
            (PackageArchitecture::Arm64, "WinDynamicDesktop_5.7.0_arm64_Setup.exe"),
        ] {
            let candidate = select_package_candidate(
                "windynamicdesktop",
                &source,
                &release,
                architecture,
                None,
            )
            .unwrap();
            assert_eq!(candidate.asset.name, expected);
            assert_eq!(candidate.architecture, architecture);
        }
    }

    #[test]
    fn windynamicdesktop_never_falls_back_to_portable_or_source_archives() {
        let source = fixture_source("t1m0thyj", "WinDynamicDesktop", AssetPolicy::WinDynamicDesktopSetup {
            supported_architectures: vec!["x86".into(), "x64".into(), "arm64".into()],
        });
        let release = fixture_release(
            "5.7.0",
            "v5.7.0",
            vec![
                fixture_asset(
                    "t1m0thyj/WinDynamicDesktop",
                    "v5.7.0",
                    "WinDynamicDesktop_5.7.0_x64_Portable.exe",
                ),
                fixture_asset(
                    "t1m0thyj/WinDynamicDesktop",
                    "v5.7.0",
                    "source.zip",
                ),
            ],
        );
        assert_eq!(
            select_package_candidate(
                "windynamicdesktop",
                &source,
                &release,
                PackageArchitecture::X64,
                None,
            )
            .unwrap_err(),
            IntegrationError::NoMatchingAsset
        );
    }

    #[test]
    fn rainmeter_supports_only_reviewed_x86_and_x64_installer_assets() {
        let source = fixture_source("rainmeter", "rainmeter", AssetPolicy::RainmeterInstaller {
            supported_architectures: vec!["x86".into(), "x64".into()],
        });
        let release = fixture_release(
            "4.5.28",
            "v4.5.28.3936",
            vec![fixture_asset(
                "rainmeter/rainmeter",
                "v4.5.28.3936",
                "Rainmeter-4.5.28.exe",
            )],
        );
        for architecture in [PackageArchitecture::X86, PackageArchitecture::X64] {
            assert_eq!(
                select_package_candidate("rainmeter", &source, &release, architecture, None)
                    .unwrap()
                    .asset
                    .name,
                "Rainmeter-4.5.28.exe"
            );
        }
        assert_eq!(
            select_package_candidate(
                "rainmeter",
                &source,
                &release,
                PackageArchitecture::Arm64,
                None,
            )
            .unwrap_err(),
            IntegrationError::UnsupportedArchitecture
        );
    }

    #[test]
    fn sha256_is_required_and_source_archives_are_not_candidates() {
        let source = fixture_source("rainmeter", "rainmeter", AssetPolicy::RainmeterInstaller {
            supported_architectures: vec!["x86".into(), "x64".into()],
        });
        let mut no_digest = fixture_asset(
            "rainmeter/rainmeter",
            "v4.5.28.3936",
            "Rainmeter-4.5.28.exe",
        );
        no_digest.digest = None;
        let release = fixture_release("4.5.28", "v4.5.28.3936", vec![no_digest]);
        assert_eq!(
            select_package_candidate(
                "rainmeter",
                &source,
                &release,
                PackageArchitecture::X64,
                None,
            )
            .unwrap_err(),
            IntegrationError::InvalidIntegrityMetadata
        );
    }

}
