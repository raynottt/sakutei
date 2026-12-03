use std::{
    collections::HashMap,
    fs::{self, File, OpenOptions},
    io::{Read, Write},
    path::Path,
};

use zip::ZipArchive;

use crate::integrations::model::{PackageArchitecture, PackageIdentity};

use super::{
    download::{path_is_safe_file, validate_asset_filename, MAX_PACKAGE_BYTES},
    error::OperationError,
    model::{ExpectedSignerPolicy, OperationId, PlannedAsset, SignatureVerification},
};

const MAX_MANIFEST_BYTES: u64 = 128 * 1024;
const MAX_ARCHIVE_ENTRIES: usize = 8_192;

pub fn verify_signature_file(
    path: &Path,
    expected_signer: &ExpectedSignerPolicy,
) -> Result<SignatureVerification, OperationError> {
    if !path_is_safe_file(path) {
        return Err(OperationError::StagingFailure);
    }
    let signature = verify_authenticode(path)?;
    verify_expected_signer(&signature, expected_signer)?;
    Ok(signature)
}

pub fn verify_package_identity_asset(
    path: &Path,
    asset: &PlannedAsset,
    staging_directory: &Path,
    operation_id: &OperationId,
) -> Result<Option<SignatureVerification>, OperationError> {
    let Some(expected_identity) = asset.package_identity.as_ref() else {
        if asset.asset_name.ends_with(".exe") {
            return Ok(None);
        }
        return Err(OperationError::PackageIdentityMismatch);
    };

    if asset.asset_name.ends_with(".msixbundle") {
        let inner_signature = verify_bundle_contents(
            path,
            expected_identity,
            asset.architecture,
            &asset.expected_signer,
            staging_directory,
            operation_id,
        )?;
        return Ok(Some(inner_signature));
    }

    if asset.asset_name.ends_with(".appx") || asset.asset_name.ends_with(".msix") {
        let (actual, architecture) = read_msix_identity(path)?;
        ensure_identity(&actual, expected_identity, architecture, asset.architecture)
            .map_err(|_| OperationError::DependencyVerificationFailed)?;
        return Ok(None);
    }

    Err(OperationError::PackageIdentityMismatch)
}

pub fn verify_package_asset(
    path: &Path,
    asset: &PlannedAsset,
    staging_directory: &Path,
    operation_id: &OperationId,
) -> Result<Vec<SignatureVerification>, OperationError> {
    let signature = verify_signature_file(path, &asset.expected_signer)?;
    let mut signatures = vec![signature];
    if let Some(inner) =
        verify_package_identity_asset(path, asset, staging_directory, operation_id)?
    {
        signatures.push(inner);
    }
    Ok(signatures)
}

fn verify_expected_signer(
    signature: &SignatureVerification,
    expected: &ExpectedSignerPolicy,
) -> Result<(), OperationError> {
    match expected {
        ExpectedSignerPolicy::Unresolved { .. } => Err(OperationError::SignerIdentityUnresolved),
        ExpectedSignerPolicy::ExactSubject {
            common_name,
            organization,
            country,
        } => {
            if signature.common_name.as_deref() != Some(common_name.as_str())
                || organization.as_deref().is_some_and(|value| {
                    signature.organization.as_deref() != Some(value)
                })
                || country
                    .as_deref()
                    .is_some_and(|value| signature.country.as_deref() != Some(value))
            {
                return Err(OperationError::SignerMismatch);
            }
            Ok(())
        }
    }
}

#[cfg(windows)]
fn verify_authenticode(path: &Path) -> Result<SignatureVerification, OperationError> {
    use verifysign::{CodeSignVerifier, Error as VerifyError, Revocation, VerifyPolicy};

    // The policy explicitly requires chain revocation and permits the OS to
    // reach revocation services. An offline/revocation-service failure is fail-closed.
    let verifier = CodeSignVerifier::new(
        VerifyPolicy::new()
            .revocation(Revocation::Chain)
            .allow_network(true),
    )
    .map_err(|_| OperationError::RevocationCheckFailed)?;
    let signature = verifier.verify_file(path).map_err(|error| match error {
        VerifyError::Unsigned => OperationError::SignatureMissing,
        VerifyError::OsError(code)
            if matches!(code as u32, 0x800B010E | 0x80092013 | 0x80092012) =>
        {
            OperationError::RevocationCheckFailed
        }
        _ => OperationError::SignatureInvalid,
    })?;

    let subject = signature.subject_name();
    Ok(SignatureVerification {
        verified: true,
        common_name: subject.common_name.clone(),
        organization: subject.organization.clone(),
        country: subject.country.clone(),
        sha256_thumbprint: Some(signature.sha256_thumbprint().to_string()),
        revocation_checked: true,
        detail: "Windows WinTrust accepted the signature with chain revocation checking enabled.".to_owned(),
    })
}

#[cfg(not(windows))]
fn verify_authenticode(_path: &Path) -> Result<SignatureVerification, OperationError> {
    Err(OperationError::SignatureInvalid)
}

fn verify_bundle_contents(
    bundle_path: &Path,
    expected_identity: &PackageIdentity,
    architecture: PackageArchitecture,
    signer_policy: &ExpectedSignerPolicy,
    staging_directory: &Path,
    operation_id: &OperationId,
) -> Result<SignatureVerification, OperationError> {
    let manifest = read_zip_entry(bundle_path, "AppxMetadata/AppxBundleManifest.xml")?;
    let xml = parse_manifest(&manifest)?;
    let identity = read_identity(&xml)?;
    if identity.name != expected_identity.name
        || identity.publisher != expected_identity.publisher
        || identity.version != expected_identity.version
    {
        return Err(OperationError::PackageIdentityMismatch);
    }

    let architecture_name = architecture_token(architecture)?;
    let packages = xml_tag_attributes(&xml, "Package")?;
    let selected = packages
        .iter()
        .filter(|attrs| {
            attrs.get("Type").map(String::as_str) == Some("application")
                && attrs.get("Architecture").map(String::as_str) == Some(architecture_name)
        })
        .collect::<Vec<_>>();
    if selected.len() != 1 {
        return Err(OperationError::ArchitectureMismatch);
    }
    let filename = required_attribute(selected[0], "FileName")?;
    validate_asset_filename(&filename)?;

    if !operation_id
        .as_str()
        .bytes()
        .all(|byte| byte.is_ascii_hexdigit() || byte == b'-')
    {
        return Err(OperationError::StagingFailure);
    }
    let nested_path = staging_directory.join(format!("nested-{}-{}", operation_id.as_str(), filename));
    if nested_path.exists() {
        return Err(OperationError::StagingFailure);
    }
    if let Err(error) = extract_archive_entry(bundle_path, &filename, &nested_path) {
        let _ = fs::remove_file(&nested_path);
        return Err(error);
    }

    let nested_result = (|| {
        if !path_is_safe_file(&nested_path) {
            return Err(OperationError::StagingFailure);
        }
        let signature = verify_authenticode(&nested_path)?;
        verify_expected_signer(&signature, signer_policy)?;
        let (inner_identity, inner_architecture) = read_msix_identity(&nested_path)?;
        ensure_identity(&inner_identity, expected_identity, inner_architecture, architecture)?;
        Ok(signature)
    })();
    let _ = fs::remove_file(&nested_path);
    nested_result
}

fn read_msix_identity(
    package_path: &Path,
) -> Result<(PackageIdentity, String), OperationError> {
    let manifest = read_zip_entry(package_path, "AppxManifest.xml")?;
    let xml = parse_manifest(&manifest)?;
    let identity = read_identity(&xml)?;
    let attrs = xml_tag_attributes(&xml, "Identity")?;
    if attrs.len() != 1 {
        return Err(OperationError::PackageIdentityMismatch);
    }
    let architecture = required_attribute(&attrs[0], "ProcessorArchitecture")?;
    Ok((identity, architecture))
}

fn ensure_identity(
    actual: &PackageIdentity,
    expected: &PackageIdentity,
    actual_architecture: String,
    expected_architecture: PackageArchitecture,
) -> Result<(), OperationError> {
    if actual.name != expected.name
        || actual.publisher != expected.publisher
        || actual.version != expected.version
        || actual_architecture != architecture_token(expected_architecture)?
    {
        return Err(OperationError::PackageIdentityMismatch);
    }
    Ok(())
}

fn read_identity(xml: &str) -> Result<PackageIdentity, OperationError> {
    let attributes = xml_tag_attributes(xml, "Identity")?;
    if attributes.len() != 1 {
        return Err(OperationError::PackageIdentityMismatch);
    }
    Ok(PackageIdentity {
        name: required_attribute(&attributes[0], "Name")?,
        publisher: required_attribute(&attributes[0], "Publisher")?,
        version: required_attribute(&attributes[0], "Version")?,
    })
}

fn count_zip_entry(
    archive: &mut ZipArchive<File>,
    expected_name: &str,
) -> Result<usize, OperationError> {
    let mut matches = 0usize;
    for index in 0..archive.len() {
        let entry = archive
            .by_index(index)
            .map_err(|_| OperationError::PackageIdentityMismatch)?;
        if entry.name().map_err(|_| OperationError::PackageIdentityMismatch)? == expected_name {
            matches += 1;
        }
    }
    Ok(matches)
}

fn read_zip_entry(archive_path: &Path, name: &str) -> Result<Vec<u8>, OperationError> {
    let file = File::open(archive_path).map_err(|_| OperationError::PackageIdentityMismatch)?;
    let mut archive =
        ZipArchive::new(file).map_err(|_| OperationError::PackageIdentityMismatch)?;
    if archive.len() > MAX_ARCHIVE_ENTRIES
        || count_zip_entry(&mut archive, name)? != 1
    {
        return Err(OperationError::PackageIdentityMismatch);
    }
    let mut entry = archive
        .by_name(name)
        .map_err(|_| OperationError::PackageIdentityMismatch)?;
    let expected_size = entry.size();
    if expected_size == 0 || expected_size > MAX_MANIFEST_BYTES {
        return Err(OperationError::PackageIdentityMismatch);
    }
    let mut bytes = Vec::with_capacity(expected_size as usize);
    entry
        .take(MAX_MANIFEST_BYTES + 1)
        .read_to_end(&mut bytes)
        .map_err(|_| OperationError::PackageIdentityMismatch)?;
    if bytes.len() as u64 != expected_size {
        return Err(OperationError::PackageIdentityMismatch);
    }
    Ok(bytes)
}

fn extract_archive_entry(
    archive_path: &Path,
    entry_name: &str,
    destination: &Path,
) -> Result<(), OperationError> {
    let file = File::open(archive_path).map_err(|_| OperationError::PackageIdentityMismatch)?;
    let mut archive =
        ZipArchive::new(file).map_err(|_| OperationError::PackageIdentityMismatch)?;
    if archive.len() > MAX_ARCHIVE_ENTRIES
        || count_zip_entry(&mut archive, entry_name)? != 1
    {
        return Err(OperationError::PackageIdentityMismatch);
    }
    let mut entry = archive
        .by_name(entry_name)
        .map_err(|_| OperationError::PackageIdentityMismatch)?;
    let expected_size = entry.size();
    if expected_size == 0 || expected_size > MAX_PACKAGE_BYTES {
        return Err(OperationError::DownloadTooLarge);
    }
    let mut output = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(destination)
        .map_err(|_| OperationError::StagingFailure)?;
    let mut copied = 0_u64;
    let mut buffer = [0_u8; 64 * 1024];
    loop {
        let read = entry
            .read(&mut buffer)
            .map_err(|_| OperationError::PackageIdentityMismatch)?;
        if read == 0 {
            break;
        }
        copied = copied
            .checked_add(read as u64)
            .ok_or(OperationError::DownloadTooLarge)?;
        if copied > expected_size || copied > MAX_PACKAGE_BYTES {
            return Err(OperationError::DownloadTooLarge);
        }
        output
            .write_all(&buffer[..read])
            .map_err(|_| OperationError::StagingFailure)?;
    }
    output.flush().map_err(|_| OperationError::StagingFailure)?;
    output.sync_all().map_err(|_| OperationError::StagingFailure)?;
    if copied != expected_size {
        return Err(OperationError::DownloadIncomplete);
    }
    Ok(())
}

fn parse_manifest(bytes: &[u8]) -> Result<String, OperationError> {
    if bytes.is_empty() || bytes.len() as u64 > MAX_MANIFEST_BYTES {
        return Err(OperationError::PackageIdentityMismatch);
    }
    let xml = std::str::from_utf8(bytes).map_err(|_| OperationError::PackageIdentityMismatch)?;
    if xml.contains("<!DOCTYPE") || xml.contains("<!ENTITY") {
        return Err(OperationError::PackageIdentityMismatch);
    }
    Ok(xml.to_owned())
}

fn xml_tag_attributes(
    xml: &str,
    tag: &str,
) -> Result<Vec<HashMap<String, String>>, OperationError> {
    let needle = format!("<{tag}");
    let mut search_from = 0usize;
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
            .ok_or(OperationError::PackageIdentityMismatch)?;
        items.push(parse_xml_attributes(&xml[start + needle.len()..close])?);
        search_from = close + 1;
        if items.len() > 256 {
            return Err(OperationError::PackageIdentityMismatch);
        }
    }
    Ok(items)
}

fn parse_xml_attributes(raw: &str) -> Result<HashMap<String, String>, OperationError> {
    let bytes = raw.as_bytes();
    let mut index = 0usize;
    let mut attributes = HashMap::new();
    while index < bytes.len() {
        while bytes.get(index).is_some_and(u8::is_ascii_whitespace)
            || bytes.get(index) == Some(&b'/')
        {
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
            return Err(OperationError::PackageIdentityMismatch);
        }
        let name = &raw[name_start..index];
        while bytes.get(index).is_some_and(u8::is_ascii_whitespace) {
            index += 1;
        }
        if bytes.get(index) != Some(&b'=') {
            return Err(OperationError::PackageIdentityMismatch);
        }
        index += 1;
        while bytes.get(index).is_some_and(u8::is_ascii_whitespace) {
            index += 1;
        }
        let quote = *bytes.get(index).ok_or(OperationError::PackageIdentityMismatch)?;
        if quote != b'"' && quote != b'\'' {
            return Err(OperationError::PackageIdentityMismatch);
        }
        index += 1;
        let value_start = index;
        while bytes.get(index).is_some_and(|byte| *byte != quote) {
            if *bytes.get(index).ok_or(OperationError::PackageIdentityMismatch)? == b'&' {
                return Err(OperationError::PackageIdentityMismatch);
            }
            index += 1;
        }
        if index >= bytes.len() {
            return Err(OperationError::PackageIdentityMismatch);
        }
        let value = raw[value_start..index].to_owned();
        index += 1;
        if attributes.insert(name.to_owned(), value).is_some() {
            return Err(OperationError::PackageIdentityMismatch);
        }
    }
    Ok(attributes)
}

fn required_attribute(
    attributes: &HashMap<String, String>,
    name: &str,
) -> Result<String, OperationError> {
    attributes
        .get(name)
        .filter(|value| !value.is_empty())
        .cloned()
        .ok_or(OperationError::PackageIdentityMismatch)
}

fn architecture_token(architecture: PackageArchitecture) -> Result<&'static str, OperationError> {
    match architecture {
        PackageArchitecture::X86 => Ok("x86"),
        PackageArchitecture::X64 => Ok("x64"),
        PackageArchitecture::Arm64 => Ok("arm64"),
        PackageArchitecture::Bundle => Err(OperationError::ArchitectureMismatch),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn manifest_parser_rejects_entities_and_duplicate_attributes() {
        assert!(parse_manifest(b"<!DOCTYPE x [<!ENTITY y SYSTEM 'file:///secret'>]><x/>").is_err());
        assert!(parse_xml_attributes(r#"Name="first" Name="second""#).is_err());
        assert!(parse_xml_attributes(r#"Name="one &amp; two""#).is_err());
    }

    #[test]
    fn package_identity_is_checked_with_exact_architecture() {
        let expected = PackageIdentity {
            name: "Microsoft.UI.Xaml.2.8".into(),
            publisher: "CN=Microsoft Corporation, O=Microsoft Corporation, L=Redmond, S=Washington, C=US".into(),
            version: "8.2501.31001.0".into(),
        };
        assert!(ensure_identity(&expected, &expected, "x64".into(), PackageArchitecture::X64).is_ok());
        assert_eq!(
            ensure_identity(&expected, &expected, "arm64".into(), PackageArchitecture::X64).unwrap_err(),
            OperationError::PackageIdentityMismatch
        );
    }

    #[test]
    fn unresolved_signer_identity_never_passes() {
        let signature = SignatureVerification {
            verified: true,
            common_name: Some("unreviewed".into()),
            organization: None,
            country: None,
            sha256_thumbprint: Some("a".repeat(64)),
            revocation_checked: true,
            detail: "fixture".into(),
        };
        assert_eq!(
            verify_expected_signer(
                &signature,
                &ExpectedSignerPolicy::Unresolved { reason: "not pinned".into() }
            ).unwrap_err(),
            OperationError::SignerIdentityUnresolved
        );
    }
}
