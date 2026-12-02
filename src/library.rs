use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
pub struct LibraryEntry {
    pub id: String,
    pub name: String,
    pub description: String,
    #[serde(default)]
    pub website: Option<String>,
}

pub fn bundled_entries() -> Result<Vec<LibraryEntry>, serde_json::Error> {
    serde_json::from_str(include_str!("config/default_tools.json"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bundled_entries_have_unique_ids_and_nonempty_copy() {
        let entries = bundled_entries().expect("bundled tools config must be valid");
        assert!(!entries.is_empty());
        assert!(
            !entries.iter().any(|entry| {
                entry.id == "microsoft-powertoys"
                    || entry.name.to_ascii_lowercase().contains("powertoys")
            }),
            "PowerToys is intentionally excluded from SAKUTEI suggestions"
        );

        let mut ids = std::collections::HashSet::new();
        for entry in entries {
            assert!(
                ids.insert(entry.id.clone()),
                "duplicate entry id: {}",
                entry.id
            );
            assert!(!entry.name.trim().is_empty());
            assert!(!entry.description.trim().is_empty());
            if let Some(url) = entry.website {
                assert!(url.starts_with("https://"), "non-HTTPS bundled URL: {url}");
            }
        }
    }
}
