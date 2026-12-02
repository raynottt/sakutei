use std::{
    fs::{self, File},
    io::Write,
    path::{Path, PathBuf},
};

use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
pub struct UserProfile {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub program_ids: Vec<String>,
}

pub fn profiles_path(config_directory: &Path) -> PathBuf {
    config_directory.join("profiles.json")
}

pub fn load_profiles(path: &Path) -> Result<Vec<UserProfile>, String> {
    if !path.exists() {
        return Ok(Vec::new());
    }
    let contents = fs::read_to_string(path)
        .map_err(|error| format!("Could not read profiles config: {error}"))?;
    let profiles: Vec<UserProfile> = serde_json::from_str(&contents)
        .map_err(|error| format!("Profiles config is invalid: {error}"))?;

    let mut ids = std::collections::HashSet::new();
    for profile in &profiles {
        if profile.id.trim().is_empty() || profile.name.trim().is_empty() {
            return Err("Profiles config contains an entry without an ID or name.".to_owned());
        }
        if !ids.insert(profile.id.clone()) {
            return Err(format!(
                "Profiles config contains duplicate ID: {}",
                profile.id
            ));
        }
    }
    Ok(profiles)
}

pub fn save_profiles(path: &Path, profiles: &[UserProfile]) -> Result<(), String> {
    let parent = path
        .parent()
        .ok_or_else(|| "Profiles config has no parent directory.".to_owned())?;
    fs::create_dir_all(parent)
        .map_err(|error| format!("Could not create config directory: {error}"))?;
    let serialized = serde_json::to_vec_pretty(profiles)
        .map_err(|error| format!("Could not serialize profiles: {error}"))?;
    let temporary = path.with_extension("json.tmp");
    let backup = path.with_extension("json.bak");

    let mut file = File::create(&temporary)
        .map_err(|error| format!("Could not create temporary profiles config: {error}"))?;
    file.write_all(&serialized)
        .and_then(|()| file.sync_all())
        .map_err(|error| format!("Could not write profiles config: {error}"))?;
    drop(file);

    let had_previous = path.exists();
    if had_previous {
        if backup.exists() {
            fs::remove_file(&backup)
                .map_err(|error| format!("Could not rotate profiles backup: {error}"))?;
        }
        fs::rename(path, &backup)
            .map_err(|error| format!("Could not preserve previous profiles config: {error}"))?;
    }
    if let Err(error) = fs::rename(&temporary, path) {
        if had_previous {
            let _ = fs::rename(&backup, path);
        }
        let _ = fs::remove_file(&temporary);
        return Err(format!("Could not replace profiles config: {error}"));
    }
    if had_previous {
        let _ = fs::remove_file(backup);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU64, Ordering};

    static NEXT_FILE: AtomicU64 = AtomicU64::new(0);

    fn test_path() -> PathBuf {
        let sequence = NEXT_FILE.fetch_add(1, Ordering::Relaxed);
        std::env::temp_dir()
            .join(format!(
                "sakutei-profiles-{}-{sequence}",
                std::process::id()
            ))
            .join("profiles.json")
    }

    #[test]
    fn profiles_round_trip_through_json_config() {
        let path = test_path();
        let expected = vec![UserProfile {
            id: "profile-studio".to_owned(),
            name: "Studio".to_owned(),
            description: "A calm creative workspace.".to_owned(),
            program_ids: vec!["rainmeter".to_owned(), "windhawk".to_owned()],
        }];
        save_profiles(&path, &expected).expect("profiles should save");
        assert_eq!(
            load_profiles(&path).expect("profiles should load"),
            expected
        );
        let _ = fs::remove_dir_all(path.parent().expect("test path has parent"));
    }

    #[test]
    fn missing_profile_config_starts_empty() {
        assert!(
            load_profiles(&test_path())
                .expect("missing config is valid")
                .is_empty()
        );
    }

    #[test]
    fn duplicate_profile_ids_are_rejected() {
        let path = test_path();
        let parent = path.parent().expect("test path has parent");
        fs::create_dir_all(parent).expect("test directory should exist");
        fs::write(
            &path,
            r#"[{"id":"same","name":"One"},{"id":"same","name":"Two"}]"#,
        )
        .expect("fixture should write");
        assert!(load_profiles(&path).is_err());
        let _ = fs::remove_dir_all(parent);
    }
}
