use std::path::Path;

use super::error::OperationError;

pub const MAX_PACKAGE_BYTES: u64 = 512 * 1024 * 1024;
pub const MAX_TOTAL_STAGED_BYTES: u64 = 1024 * 1024 * 1024;

pub fn validate_asset_filename(name: &str) -> Result<(), OperationError> {
    if name.is_empty()
        || name.len() > 180
        || name == "."
        || name == ".."
        || name.starts_with('.')
        || !name.bytes().all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'-' | b'_'))
    {
        return Err(OperationError::StagingFailure);
    }
    Ok(())
}

pub fn path_is_safe_file(path: &Path) -> bool {
    std::fs::symlink_metadata(path)
        .map(|metadata| {
            let kind = metadata.file_type();
            if kind.is_symlink() || !kind.is_file() {
                return false;
            }
            #[cfg(windows)]
            {
                use std::os::windows::fs::MetadataExt;
                return metadata.file_attributes() & 0x400 == 0;
            }
            #[cfg(not(windows))]
            {
                true
            }
        })
        .unwrap_or(false)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn package_filenames_reject_path_traversal_and_reserved_forms() {
        for invalid in ["", ".", "..", "../setup.exe", "C:\\setup.exe", "folder/setup.exe", ".hidden", "a:b"] {
            assert!(validate_asset_filename(invalid).is_err(), "{invalid}");
        }
        assert!(validate_asset_filename("Rainmeter-4.5.28.exe").is_ok());
    }
}
