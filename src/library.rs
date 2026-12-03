use std::{collections::HashSet, fmt};

use serde::Deserialize;

use crate::catalog::{
    CatalogEntry, CategoryId, EntryOrigin,
    validation::{ValidationError, validate_entry},
};

/// Legacy JSON shape retained only for the transactional v1 -> v2 import.
#[derive(Clone, Debug, Deserialize, serde::Serialize, PartialEq, Eq)]
pub struct LibraryEntry {
    pub id: String,
    pub name: String,
    pub description: String,
    #[serde(default)]
    pub website: Option<String>,
}

#[derive(Debug, Deserialize)]
struct BundledCatalogConfig {
    schema_version: u32,
    entries: Vec<BundledCatalogEntry>,
}

#[derive(Debug, Deserialize)]
struct BundledCatalogEntry {
    id: String,
    name: String,
    description: String,
    #[serde(default)]
    website: Option<String>,
    #[serde(default)]
    category_id: Option<CategoryId>,
}

#[derive(Debug)]
pub enum CatalogConfigError {
    Json(serde_json::Error),
    UnsupportedSchemaVersion(u32),
    EmptyCatalog,
    DuplicateId(String),
    InvalidEntry {
        index: usize,
        source: ValidationError,
    },
}

impl fmt::Display for CatalogConfigError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Json(error) => write!(formatter, "could not decode bundled catalog: {error}"),
            Self::UnsupportedSchemaVersion(version) => {
                write!(
                    formatter,
                    "bundled catalog schema version {version} is unsupported"
                )
            }
            Self::EmptyCatalog => formatter.write_str("bundled catalog must contain entries"),
            Self::DuplicateId(id) => {
                write!(formatter, "bundled catalog contains duplicate ID '{id}'")
            }
            Self::InvalidEntry { index, source } => {
                write!(
                    formatter,
                    "bundled entry {} is invalid: {source}",
                    index + 1
                )
            }
        }
    }
}

impl std::error::Error for CatalogConfigError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Json(error) => Some(error),
            Self::InvalidEntry { source, .. } => Some(source),
            Self::UnsupportedSchemaVersion(_) | Self::EmptyCatalog | Self::DuplicateId(_) => None,
        }
    }
}

pub fn bundled_entries() -> Result<Vec<CatalogEntry>, CatalogConfigError> {
    parse_bundled_catalog(include_str!("config/default_tools.json"))
}

fn parse_bundled_catalog(raw: &str) -> Result<Vec<CatalogEntry>, CatalogConfigError> {
    let config: BundledCatalogConfig =
        serde_json::from_str(raw).map_err(CatalogConfigError::Json)?;
    if config.schema_version != 1 {
        return Err(CatalogConfigError::UnsupportedSchemaVersion(
            config.schema_version,
        ));
    }
    if config.entries.is_empty() {
        return Err(CatalogConfigError::EmptyCatalog);
    }

    let mut ids = HashSet::with_capacity(config.entries.len());
    let mut entries = Vec::with_capacity(config.entries.len());

    for (index, source) in config.entries.into_iter().enumerate() {
        if !ids.insert(source.id.clone()) {
            return Err(CatalogConfigError::DuplicateId(source.id));
        }

        let entry = CatalogEntry {
            id: source.id,
            name: source.name,
            description: source.description,
            website: source.website,
            category_id: source.category_id,
            origin: EntryOrigin::BundledSuggested,
        };
        validate_entry(&entry)
            .map_err(|source| CatalogConfigError::InvalidEntry { index, source })?;
        entries.push(entry);
    }

    Ok(entries)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bundled_catalog_keeps_existing_suggestions_and_stable_ids() {
        let entries = bundled_entries().expect("bundled catalog must be valid");
        assert_eq!(entries.len(), 13);

        let mut ids = HashSet::new();
        for entry in &entries {
            assert_eq!(entry.origin, EntryOrigin::BundledSuggested);
            assert!(
                ids.insert(entry.id.as_str()),
                "duplicate entry ID: {}",
                entry.id
            );
        }

        for expected in [
            "seelen-ui",
            "windhawk",
            "oyenza-studio",
            "snowhush",
            "nilesoft-shell",
            "skydimo",
            "hyperhdr",
            "crest-dynamic-island",
            "uwidgets",
            "rainmeter",
            "lively-wallpaper",
            "translucenttb",
            "windynamicdesktop",
        ] {
            assert!(ids.contains(expected), "missing bundled ID: {expected}");
        }
        assert!(!ids.contains("microsoft-powertoys"));
    }

    #[test]
    fn bundled_category_assignments_use_only_the_approved_taxonomy() {
        let entries = bundled_entries().unwrap();
        assert_eq!(
            entries
                .iter()
                .find(|entry| entry.id == "seelen-ui")
                .unwrap()
                .category_id,
            Some(CategoryId::DesktopEnvironment)
        );
        assert_eq!(
            entries
                .iter()
                .find(|entry| entry.id == "nilesoft-shell")
                .unwrap()
                .category_id,
            Some(CategoryId::ExplorerContextMenu)
        );
        assert!(entries.iter().all(|entry| entry.category_id.is_none()
            || CategoryId::ALL.contains(&entry.category_id.unwrap())));
    }

    #[test]
    fn unsupported_bundled_schema_versions_fail_clearly() {
        let error = parse_bundled_catalog(r#"{"schema_version":2,"entries":[]}"#)
            .expect_err("unsupported versions must be rejected");
        assert!(matches!(
            error,
            CatalogConfigError::UnsupportedSchemaVersion(2)
        ));
    }

    #[test]
    fn duplicate_ids_and_invalid_entry_fields_are_rejected() {
        let duplicate = r#"{"schema_version":1,"entries":[{"id":"same","name":"One","description":""},{"id":"same","name":"Two","description":""}]}"#;
        assert!(matches!(
            parse_bundled_catalog(duplicate),
            Err(CatalogConfigError::DuplicateId(id)) if id == "same"
        ));

        let invalid = r#"{"schema_version":1,"entries":[{"id":"x","name":" ","description":""}]}"#;
        assert!(matches!(
            parse_bundled_catalog(invalid),
            Err(CatalogConfigError::InvalidEntry { .. })
        ));
    }

    #[test]
    fn legacy_user_program_records_keep_the_existing_serde_shape() {
        let legacy = r#"[
            {
                "id": "user-example",
                "name": "Example Tool",
                "description": "A locally added tool."
            }
        ]"#;
        let entries: Vec<LibraryEntry> =
            serde_json::from_str(legacy).expect("legacy records must remain readable");

        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0].id, "user-example");
        assert_eq!(entries[0].website, None);

        let encoded = serde_json::to_value(&entries).expect("records must serialize");
        assert_eq!(encoded[0]["id"], "user-example");
        assert_eq!(encoded[0]["name"], "Example Tool");
        assert_eq!(encoded[0]["description"], "A locally added tool.");
        assert!(encoded[0]["website"].is_null());
    }
}
