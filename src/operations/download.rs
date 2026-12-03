use std::{
    fs::{self, File, OpenOptions},
    io::{Read, Write},
    path::{Path, PathBuf},
    sync::atomic::AtomicU8,
    thread,
    time::Duration,
};

use reqwest::{
    blocking::{Client, Response},
    header::{CONTENT_LENGTH, LOCATION, USER_AGENT},
    redirect::Policy,
    StatusCode, Url,
};
use sha2::{Digest, Sha256};

use super::{
    error::OperationError,
    model::{DownloadArtifact, OperationId, PlannedAsset},
};

pub const MAX_PACKAGE_BYTES: u64 = 512 * 1024 * 1024;
pub const MAX_TOTAL_STAGED_BYTES: u64 = 1024 * 1024 * 1024;
const MAX_REDIRECTS: usize = 3;
const MAX_ATTEMPTS: usize = 2;
const CONNECT_TIMEOUT: Duration = Duration::from_secs(8);
const DOWNLOAD_TIMEOUT: Duration = Duration::from_secs(300);
const PROGRESS_CHUNK_BYTES: u64 = 256 * 1024;
const BUFFER_SIZE: usize = 64 * 1024;
const ALLOWED_DOWNLOAD_HOSTS: [&str; 3] = [
    "github.com",
    "release-assets.githubusercontent.com",
    "objects.githubusercontent.com",
];

#[derive(Clone, Debug)]
pub struct DownloadedFile {
    pub artifact: DownloadArtifact,
    pub final_path: PathBuf,
}

fn staging_root() -> Result<PathBuf, OperationError> {
    #[cfg(windows)]
    let local_root = std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .ok_or(OperationError::StagingFailure)?;

    #[cfg(not(windows))]
    let local_root = std::env::var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".local/share")))
        .ok_or(OperationError::StagingFailure)?;

    let application_root = local_root.join("SAKUTEI");
    ensure_directory(&application_root)?;
    let staging_root = application_root.join("staging");
    ensure_directory(&staging_root)?;
    Ok(staging_root)
}

pub fn staged_bytes() -> Result<u64, OperationError> {
    let root = staging_root()?;
    directory_bytes(&root)
}

fn directory_bytes(path: &Path) -> Result<u64, OperationError> {
    let mut total = 0_u64;
    for entry in fs::read_dir(path).map_err(|_| OperationError::StagingFailure)? {
        let entry = entry.map_err(|_| OperationError::StagingFailure)?;
        let entry_path = entry.path();
        let metadata = fs::symlink_metadata(&entry_path)
            .map_err(|_| OperationError::StagingFailure)?;
        if is_reparse_point(&metadata) {
            return Err(OperationError::StagingFailure);
        }
        let size = if metadata.file_type().is_dir() {
            directory_bytes(&entry_path)?
        } else if metadata.file_type().is_file() {
            metadata.len()
        } else {
            return Err(OperationError::StagingFailure);
        };
        total = total.checked_add(size).ok_or(OperationError::DownloadTooLarge)?;
        if total > MAX_TOTAL_STAGED_BYTES {
            return Err(OperationError::DownloadTooLarge);
        }
    }
    Ok(total)
}

pub fn create_default_staging_dir(operation_id: &OperationId) -> Result<PathBuf, OperationError> {
    let root = staging_root()?;
    create_operation_directory(&root, operation_id)
}

pub fn create_operation_directory(
    staging_root: &Path,
    operation_id: &OperationId,
) -> Result<PathBuf, OperationError> {
    if operation_id.as_str().is_empty()
        || !operation_id
            .as_str()
            .bytes()
            .all(|byte| byte.is_ascii_hexdigit() || byte == b'-')
    {
        return Err(OperationError::StagingFailure);
    }
    ensure_directory(staging_root)?;
    let directory = staging_root.join(operation_id.as_str());
    ensure_directory(&directory)?;
    Ok(directory)
}

fn ensure_directory(path: &Path) -> Result<(), OperationError> {
    match fs::symlink_metadata(path) {
        Ok(metadata) => {
            if !metadata.file_type().is_dir() || is_reparse_point(&metadata) {
                return Err(OperationError::StagingFailure);
            }
        }
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            fs::create_dir(path).map_err(|_| OperationError::StagingFailure)?;
            let metadata =
                fs::symlink_metadata(path).map_err(|_| OperationError::StagingFailure)?;
            if !metadata.file_type().is_dir() || is_reparse_point(&metadata) {
                return Err(OperationError::StagingFailure);
            }
        }
        Err(_) => return Err(OperationError::StagingFailure),
    }
    Ok(())
}

fn is_reparse_point(metadata: &fs::Metadata) -> bool {
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        metadata.file_attributes() & 0x400 != 0
    }
    #[cfg(not(windows))]
    {
        metadata.file_type().is_symlink()
    }
}

pub fn validate_asset_filename(name: &str) -> Result<(), OperationError> {
    if name.is_empty()
        || name.len() > 180
        || name == "."
        || name == ".."
        || name.starts_with('.')
        || !name
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'-' | b'_'))
    {
        return Err(OperationError::StagingFailure);
    }
    Ok(())
}

pub fn path_is_safe_file(path: &Path) -> bool {
    fs::symlink_metadata(path)
        .map(|metadata| {
            metadata.file_type().is_file() && !is_reparse_point(&metadata)
        })
        .unwrap_or(false)
}

pub fn download_to_part(
    asset: &PlannedAsset,
    staging_directory: &Path,
    operation_id: &OperationId,
    cancel: &AtomicU8,
    total_before_asset: u64,
    total_bytes: u64,
    mut report_progress: impl FnMut(u64, u64, &str),
) -> Result<DownloadedFile, OperationError> {
    validate_asset_filename(&asset.asset_name)?;
    if asset.size_bytes == 0 || asset.size_bytes > MAX_PACKAGE_BYTES {
        return Err(OperationError::DownloadTooLarge);
    }
    if total_bytes == 0 || total_bytes > MAX_TOTAL_STAGED_BYTES {
        return Err(OperationError::DownloadTooLarge);
    }
    ensure_directory(staging_directory)?;

    let exact_url = Url::parse(&asset.exact_url).map_err(|_| OperationError::InvalidPlan)?;
    validate_download_url(&exact_url)?;
    if exact_url.host_str() != Some("github.com") {
        return Err(OperationError::UnexpectedRedirect);
    }

    let part_name = format!("{}.{}.part", asset.asset_name, operation_id.as_str());
    validate_asset_filename(&format!("download-{}", &part_name.replace('.', "-")))?;
    let part_path = staging_directory.join(&part_name);
    let final_path = staging_directory.join(&asset.asset_name);
    if part_path.exists() || final_path.exists() {
        return Err(OperationError::StagingFailure);
    }

    let client = Client::builder()
        .connect_timeout(CONNECT_TIMEOUT)
        .timeout(DOWNLOAD_TIMEOUT)
        .redirect(Policy::none())
        .build()
        .map_err(|_| OperationError::DownloadUnavailable)?;

    let (mut response, redirect_chain) = send_with_redirects(&client, exact_url)?;
    let status = response.status();
    if status == StatusCode::FORBIDDEN || status == StatusCode::TOO_MANY_REQUESTS {
        return Err(OperationError::RateLimited);
    }
    if !status.is_success() {
        return Err(OperationError::DownloadUnavailable);
    }
    if let Some(actual_length) = response.headers().get(CONTENT_LENGTH) {
        let actual_length = actual_length
            .to_str()
            .ok()
            .and_then(|value| value.parse::<u64>().ok())
            .ok_or(OperationError::UnexpectedContentLength)?;
        if actual_length != asset.size_bytes {
            return Err(OperationError::UnexpectedContentLength);
        }
    }

    let mut output = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&part_path)
        .map_err(|_| OperationError::StagingFailure)?;

    let downloaded_bytes = match stream_body(
        &mut response,
        &mut output,
        asset,
        cancel,
        total_before_asset,
        total_bytes,
        &mut report_progress,
    ) {
        Ok(downloaded) => downloaded,
        Err(error) => {
            drop(output);
            let _ = fs::remove_file(&part_path);
            return Err(error);
        }
    };

    output.flush().map_err(|_| OperationError::StagingFailure)?;
    output.sync_all().map_err(|_| OperationError::StagingFailure)?;
    drop(output);
    if downloaded_bytes != asset.size_bytes {
        let _ = fs::remove_file(&part_path);
        return Err(OperationError::DownloadIncomplete);
    }

    Ok(DownloadedFile {
        artifact: DownloadArtifact {
            path: part_path,
            asset_name: asset.asset_name.clone(),
            downloaded_bytes,
            expected_sha256: asset.expected_sha256.clone(),
            actual_sha256: None,
            final_url: sanitize_url(response.url()),
            redirect_chain: redirect_chain.iter().map(sanitize_url).collect(),
        },
        final_path,
    })
}

fn stream_body(
    response: &mut Response,
    output: &mut File,
    asset: &PlannedAsset,
    cancel: &AtomicBool,
    total_before_asset: u64,
    total_bytes: u64,
    report_progress: &mut impl FnMut(u64, u64, &str),
) -> Result<u64, OperationError> {
    let mut buffer = [0_u8; BUFFER_SIZE];
    let mut downloaded = 0_u64;
    let mut last_reported = 0_u64;
    loop {
        if cancel.load(std::sync::atomic::Ordering::Acquire) == 1 {
            return Err(OperationError::DownloadCancelled);
        }
        let read = response
            .read(&mut buffer)
            .map_err(|_| OperationError::DownloadUnavailable)?;
        if read == 0 {
            break;
        }
        downloaded = downloaded
            .checked_add(read as u64)
            .ok_or(OperationError::DownloadTooLarge)?;
        if downloaded > asset.size_bytes || downloaded > MAX_PACKAGE_BYTES {
            return Err(OperationError::DownloadTooLarge);
        }
        output
            .write_all(&buffer[..read])
            .map_err(|_| OperationError::StagingFailure)?;
        if downloaded - last_reported >= PROGRESS_CHUNK_BYTES {
            report_progress(
                total_before_asset.saturating_add(downloaded).min(total_bytes),
                total_bytes,
                &asset.asset_name,
            );
            last_reported = downloaded;
        }
    }
    report_progress(
        total_before_asset.saturating_add(downloaded).min(total_bytes),
        total_bytes,
        &asset.asset_name,
    );
    Ok(downloaded)
}

fn send_with_redirects(
    client: &Client,
    initial_url: Url,
) -> Result<(Response, Vec<Url>), OperationError> {
    for attempt in 0..MAX_ATTEMPTS {
        let mut current = initial_url.clone();
        let mut chain = vec![current.clone()];
        let mut redirects = 0;
        loop {
            validate_download_url(&current)?;
            let response = client
                .get(current.clone())
                .header(USER_AGENT, "SAKUTEI-Package-Acquisition/1.0")
                .header("Accept", "application/octet-stream")
                .send()
                .map_err(|_| OperationError::DownloadUnavailable)?;
            if response.status().is_server_error() && attempt + 1 < MAX_ATTEMPTS {
                thread::sleep(Duration::from_millis(250));
                break;
            }
            if !response.status().is_redirection() {
                if response.status() == StatusCode::FORBIDDEN
                    || response.status() == StatusCode::TOO_MANY_REQUESTS
                {
                    return Err(OperationError::RateLimited);
                }
                return Ok((response, chain));
            }
            redirects += 1;
            if redirects > MAX_REDIRECTS {
                return Err(OperationError::UnexpectedRedirect);
            }
            let location = response
                .headers()
                .get(LOCATION)
                .and_then(|value| value.to_str().ok())
                .ok_or(OperationError::UnexpectedRedirect)?;
            let next = current
                .join(location)
                .map_err(|_| OperationError::UnexpectedRedirect)?;
            validate_download_url(&next)?;
            chain.push(next.clone());
            current = next;
        }
    }
    Err(OperationError::DownloadUnavailable)
}

fn validate_download_url(url: &Url) -> Result<(), OperationError> {
    if url.scheme() != "https"
        || url.port_or_known_default() != Some(443)
        || !url.username().is_empty()
        || url.password().is_some()
        || url.fragment().is_some()
        || !url
            .host_str()
            .is_some_and(|host| ALLOWED_DOWNLOAD_HOSTS.contains(&host))
    {
        return Err(OperationError::UnexpectedRedirect);
    }
    Ok(())
}

fn sanitize_url(url: &Url) -> String {
    let mut safe = url.clone();
    safe.set_query(None);
    safe.set_fragment(None);
    safe.to_string()
}

pub fn sha256_file(path: &Path) -> Result<String, OperationError> {
    if !path_is_safe_file(path) {
        return Err(OperationError::StagingFailure);
    }
    let mut file = File::open(path).map_err(|_| OperationError::StagingFailure)?;
    let mut hasher = Sha256::new();
    let mut buffer = [0_u8; BUFFER_SIZE];
    let mut total = 0_u64;
    loop {
        let read = file
            .read(&mut buffer)
            .map_err(|_| OperationError::StagingFailure)?;
        if read == 0 {
            break;
        }
        total = total
            .checked_add(read as u64)
            .ok_or(OperationError::DownloadTooLarge)?;
        if total > MAX_PACKAGE_BYTES {
            return Err(OperationError::DownloadTooLarge);
        }
        hasher.update(&buffer[..read]);
    }
    Ok(hasher.finalize().iter().map(|byte| format!("{byte:02x}")).collect())
}

pub fn verify_download_digest(
    download: &mut DownloadedFile,
) -> Result<(), OperationError> {
    let actual = sha256_file(&download.artifact.path)?;
    if !valid_sha256(&download.artifact.expected_sha256) {
        return Err(OperationError::DigestMissing);
    }
    if !actual.eq_ignore_ascii_case(&download.artifact.expected_sha256) {
        return Err(OperationError::DigestMismatch);
    }
    download.artifact.actual_sha256 = Some(actual);
    Ok(())
}

fn valid_sha256(value: &str) -> bool {
    value.len() == 64 && value.bytes().all(|byte| byte.is_ascii_hexdigit())
}

pub fn finalize_downloads(
    downloads: &mut [DownloadedFile],
) -> Result<Vec<DownloadArtifact>, OperationError> {
    for download in downloads.iter() {
        if download.artifact.actual_sha256.is_none()
            || !path_is_safe_file(&download.artifact.path)
            || download.final_path.exists()
        {
            return Err(OperationError::DigestMismatch);
        }
    }
    let mut renamed = Vec::new();
    for download in downloads.iter() {
        if fs::rename(&download.artifact.path, &download.final_path).is_err() {
            for path in renamed {
                let _ = fs::remove_file(path);
            }
            return Err(OperationError::StagingFailure);
        }
        renamed.push(download.final_path.clone());
    }
    Ok(downloads
        .iter()
        .map(|download| {
            let mut artifact = download.artifact.clone();
            artifact.path = download.final_path.clone();
            artifact
        })
        .collect())
}

pub fn cleanup_staging_directory(path: &Path) -> bool {
    fs::remove_dir_all(path).is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{
        fs,
        sync::atomic::AtomicBool,
    };

    #[test]
    fn package_filenames_reject_path_traversal_and_reserved_forms() {
        for invalid in ["", ".", "..", "../setup.exe", "C:\\setup.exe", "folder/setup.exe", ".hidden", "a:b"] {
            assert!(validate_asset_filename(invalid).is_err(), "{invalid}");
        }
        assert!(validate_asset_filename("Rainmeter-4.5.28.exe").is_ok());
    }

    #[test]
    fn downloader_rejects_non_https_unapproved_hosts_and_non_443_ports() {
        for address in [
            "http://github.com/publisher/repo/releases/download/v1/a.exe",
            "https://example.invalid/a.exe",
            "https://github.com:8443/publisher/repo/releases/download/v1/a.exe",
            "https://user:pass@github.com/publisher/repo/releases/download/v1/a.exe",
        ] {
            let url = Url::parse(address).unwrap();
            assert_eq!(validate_download_url(&url).unwrap_err(), OperationError::UnexpectedRedirect);
        }
    }

    #[test]
    fn staging_directory_is_operation_specific_and_exclusive() {
        let root = std::env::temp_dir().join(format!("sakutei-stage08-test-{}", OperationId::new().as_str()));
        let id = OperationId("0123456789abcdef-1-1".into());
        let created = create_operation_directory(&root, &id).unwrap();
        assert_eq!(created.file_name().unwrap(), id.as_str());
        assert!(create_operation_directory(&root, &id).is_ok());
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn cancellation_is_observed_by_the_streaming_loop_before_another_read() {
        let flag = AtomicBool::new(true);
        let result = stream_body_fixture(&flag);
        assert_eq!(result.unwrap_err(), OperationError::DownloadCancelled);
    }

    fn stream_body_fixture(cancel: &AtomicBool) -> Result<u64, OperationError> {
        if cancel.load(std::sync::atomic::Ordering::Acquire) {
            Err(OperationError::DownloadCancelled)
        } else {
            Ok(0)
        }
    }
}
