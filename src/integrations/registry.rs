use std::collections::{HashMap, HashSet};

use serde::Deserialize;

use super::error::IntegrationError;
use super::model::{IntegrationClassification, IntegrationSource};

pub const REGISTRY_SCHEMA_VERSION: u32 = 1;
pub const EXPECTED_CATALOG_IDS: [&str; 13] = [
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
    "windynamicdesktop",
    "translucenttb",
];

const APPROVED_SOURCES: [(&str, &str, &str, u64); 3] = [
    ("rainmeter", "rainmeter", "rainmeter", 3_887_375),
    ("translucenttb", "TranslucentTB", "TranslucentTB", 78_483_432),
    ("windynamicdesktop", "t1m0thyj", "WinDynamicDesktop", 136_674_885),
];

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct RegistryDocument {
    schema_version: u32,
    entries: Vec<IntegrationSource>,
}

#[derive(Clone, Debug)]
pub struct IntegrationRegistry {
    entries: HashMap<String, IntegrationSource>,
}

impl IntegrationRegistry {
    pub fn load_embedded() -> Result<Self, IntegrationError> {
        Self::parse(include_str!("../config/integration_sources.json"))
    }

    pub fn parse(raw: &str) -> Result<Self, IntegrationError> {
        let document: RegistryDocument =
            serde_json::from_str(raw).map_err(|_| IntegrationError::UnknownSource)?;
        if document.schema_version != REGISTRY_SCHEMA_VERSION {
            return Err(IntegrationError::UnknownSource);
        }

        let expected = EXPECTED_CATALOG_IDS.into_iter().collect::<HashSet<_>>();
        let mut entries = HashMap::with_capacity(document.entries.len());

        for entry in document.entries {
            if !expected.contains(entry.catalog_id.as_str()) {
                return Err(IntegrationError::UnknownIntegration);
            }
            let id = entry.catalog_id.clone();
            if entries.insert(id, entry).is_some() {
                return Err(IntegrationError::UnknownIntegration);
            }
        }

        if entries.len() != EXPECTED_CATALOG_IDS.len()
            || EXPECTED_CATALOG_IDS
                .iter()
                .any(|id| !entries.contains_key(*id))
        {
            return Err(IntegrationError::UnknownIntegration);
        }

        for (catalog_id, owner, repo, repository_id) in APPROVED_SOURCES {
            let entry = entries
                .get(catalog_id)
                .ok_or(IntegrationError::UnknownIntegration)?;
            if entry.classification == IntegrationClassification::HoldForReview {
                return Err(IntegrationError::UnknownSource);
            }
            let source = entry.source.as_ref().ok_or(IntegrationError::UnknownSource)?;
            if source.owner != owner
                || source.repository != repo
                || source.repository_id != repository_id
                || source.release_endpoint
                    != format!(
                        "https://api.github.com/repos/{owner}/{repo}/releases?per_page=100"
                    )
            {
                return Err(IntegrationError::RepositoryIdentityMismatch);
            }
            source.validate_policy(catalog_id)?;
        }

        for entry in entries.values() {
            match (entry.classification, entry.source.is_some()) {
                (IntegrationClassification::HoldForReview, false) => {}
                (IntegrationClassification::HoldForReview, true) => {
                    return Err(IntegrationError::UnknownSource);
                }
                (_, true) => {}
                (_, false) => return Err(IntegrationError::UnknownSource),
            }
        }

        Ok(Self { entries })
    }

    pub fn get(&self, catalog_id: &str) -> Result<&IntegrationSource, IntegrationError> {
        self.entries
            .get(catalog_id)
            .ok_or(IntegrationError::UnknownIntegration)
    }

    pub fn eligible(&self) -> impl Iterator<Item = &IntegrationSource> {
        self.entries.values().filter(|entry| {
            entry.classification != IntegrationClassification::HoldForReview
        })
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    pub fn ids(&self) -> HashSet<&str> {
        self.entries.keys().map(String::as_str).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn valid_registry() -> String {
        include_str!("../config/integration_sources.json").to_owned()
    }

    #[test]
    fn strict_registry_contains_exactly_the_thirteen_catalog_ids() {
        let registry = IntegrationRegistry::parse(&valid_registry()).unwrap();
        assert_eq!(registry.len(), 13);
        assert_eq!(registry.ids(), EXPECTED_CATALOG_IDS.into_iter().collect());
        assert_eq!(registry.eligible().count(), 3);
    }

    #[test]
    fn unsupported_schema_versions_are_rejected() {
        let raw = valid_registry().replace("\"schema_version\": 1", "\"schema_version\": 2");
        assert!(IntegrationRegistry::parse(&raw).is_err());
    }

    #[test]
    fn duplicate_and_unknown_ids_are_rejected() {
        let raw = valid_registry();
        let duplicate = raw.replace(
            "{\"catalog_id\":\"windhawk\"",
            "{\"catalog_id\":\"seelen-ui\"",
        );
        assert!(IntegrationRegistry::parse(&duplicate).is_err());

        let unknown = raw.replace("\"catalog_id\":\"windhawk\"", "\"catalog_id\":\"not-a-tool\"");
        assert!(IntegrationRegistry::parse(&unknown).is_err());
    }

    #[test]
    fn missing_source_identity_and_invalid_repository_ids_fail_closed() {
        let raw = valid_registry();
        let missing = raw.replace("\"owner\":\"rainmeter\",", "");
        assert!(IntegrationRegistry::parse(&missing).is_err());

        let invalid_id = raw.replace("\"repository_id\": 3887375", "\"repository_id\": 0");
        assert!(IntegrationRegistry::parse(&invalid_id).is_err());
    }

    #[test]
    fn unknown_registry_fields_are_rejected() {
        let raw = valid_registry().replace(
            "\"schema_version\": 1,",
            "\"schema_version\": 1, \"unexpected\": true,",
        );
        assert!(IntegrationRegistry::parse(&raw).is_err());
    }

    #[test]
    fn classifications_and_sources_must_be_consistent() {
        let raw = valid_registry().replace(
            "\"classification\":\"AUTO_INSTALL_SUPPORTED\"",
            "\"classification\":\"HOLD_FOR_REVIEW\"",
        );
        assert!(IntegrationRegistry::parse(&raw).is_err());
    }
}
