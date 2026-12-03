pub mod error;
pub mod github;
pub mod model;
pub mod registry;
pub mod release;
pub mod resolver;
pub mod worker;
mod cache;

pub use error::IntegrationError;
pub use model::{PackageArchitecture, ReleaseResolution, ReleaseResolutionStatus};
pub use worker::ReleaseDiscoveryWorker;

pub fn detect_native_architecture() -> Result<PackageArchitecture, IntegrationError> {
    #[cfg(windows)]
    {
        use winreg::{RegKey, enums::HKEY_LOCAL_MACHINE};

        let machine = RegKey::predef(HKEY_LOCAL_MACHINE);
        let environment = machine
            .open_subkey(r"SYSTEM\CurrentControlSet\Control\Session Manager\Environment")
            .map_err(|_| IntegrationError::UnknownArchitecture)?;
        let native: String = environment
            .get_value("PROCESSOR_ARCHITECTURE")
            .map_err(|_| IntegrationError::UnknownArchitecture)?;
        architecture_from_name(&native)
    }

    #[cfg(not(windows))]
    {
        architecture_from_name(std::env::consts::ARCH)
    }
}

fn architecture_from_name(name: &str) -> Result<PackageArchitecture, IntegrationError> {
    match name.to_ascii_lowercase().as_str() {
        "x86" | "i386" | "i686" => Ok(PackageArchitecture::X86),
        "amd64" | "x86_64" => Ok(PackageArchitecture::X64),
        "arm64" | "aarch64" => Ok(PackageArchitecture::Arm64),
        _ => Err(IntegrationError::UnknownArchitecture),
    }
}

pub fn format_epoch_utc(seconds: u64) -> String {
    let days = (seconds / 86_400) as i64;
    let day_seconds = seconds % 86_400;
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let mut year = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = mp + if mp < 10 { 3 } else { -9 };
    year += if month <= 2 { 1 } else { 0 };
    format!(
        "{year:04}-{:02}-{:02} {:02}:{:02}:{:02} UTC",
        month,
        day,
        day_seconds / 3_600,
        day_seconds % 3_600 / 60,
        day_seconds % 60
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn architecture_detection_maps_native_architecture_names() {
        assert_eq!(architecture_from_name("AMD64").unwrap(), PackageArchitecture::X64);
        assert_eq!(architecture_from_name("ARM64").unwrap(), PackageArchitecture::Arm64);
        assert_eq!(architecture_from_name("x86").unwrap(), PackageArchitecture::X86);
        assert!(architecture_from_name("mystery").is_err());
    }

    #[test]
    fn unix_timestamp_is_formatted_as_utc() {
        assert_eq!(format_epoch_utc(0), "1970-01-01 00:00:00 UTC");
    }
}
