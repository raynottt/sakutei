use std::collections::HashSet;

use serde::{Deserialize, Serialize};

use super::{CatalogEntry, EntryOrigin};

pub const MAX_CATALOG_SELECTION: usize = 128;
pub const CATALOG_SELECTION_PREFERENCE: &str = "catalog_selection_v1";

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct SelectionLimitError;

pub fn apply_selection_change(
    current: &[CatalogSelectionKey],
    key: CatalogSelectionKey,
    selected: bool,
) -> Result<Vec<CatalogSelectionKey>, SelectionLimitError> {
    let already_selected = current.contains(&key);
    if selected == already_selected {
        return Ok(current.to_vec());
    }

    if selected {
        if current.len() >= MAX_CATALOG_SELECTION {
            return Err(SelectionLimitError);
        }
        let mut updated = Vec::with_capacity(current.len() + 1);
        updated.extend_from_slice(current);
        updated.push(key);
        Ok(updated)
    } else {
        Ok(current
            .iter()
            .filter(|existing| *existing != &key)
            .cloned()
            .collect())
    }
}

#[derive(Clone, Debug, Deserialize, Eq, Hash, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct CatalogSelectionKey {
    pub id: String,
    pub origin: EntryOrigin,
}

impl CatalogSelectionKey {
    pub fn new(id: impl Into<String>, origin: EntryOrigin) -> Self {
        Self {
            id: id.into(),
            origin,
        }
    }

    pub fn resolves_in(&self, suggested: &[CatalogEntry], user_programs: &[CatalogEntry]) -> bool {
        let source = match self.origin {
            EntryOrigin::BundledSuggested => suggested,
            EntryOrigin::UserOwned => user_programs,
        };
        source.iter().any(|entry| entry.id == self.id && entry.origin == self.origin)
    }
}

/// Removes stale keys and duplicates while preserving the user's original order.
/// The returned list is also bounded so a damaged preference cannot create an
/// unbounded in-memory review model.
pub fn normalize_selection(
    stored: &[CatalogSelectionKey],
    suggested: &[CatalogEntry],
    user_programs: &[CatalogEntry],
) -> Vec<CatalogSelectionKey> {
    let mut seen = HashSet::with_capacity(stored.len().min(MAX_CATALOG_SELECTION));
    let mut normalized = Vec::with_capacity(stored.len().min(MAX_CATALOG_SELECTION));

    for key in stored {
        if normalized.len() == MAX_CATALOG_SELECTION {
            break;
        }
        if key.resolves_in(suggested, user_programs) && seen.insert(key) {
            normalized.push(key.clone());
        }
    }

    normalized
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog::{CategoryId, CatalogEntry};

    fn entry(id: &str, name: &str, origin: EntryOrigin) -> CatalogEntry {
        CatalogEntry {
            id: id.to_owned(),
            name: name.to_owned(),
            description: String::new(),
            website: None,
            category_id: Some(CategoryId::Widgets),
            origin,
        }
    }


    #[test]
    fn explicit_add_remove_prevents_duplicates_and_preserves_insertion_order() {
        let first = CatalogSelectionKey::new("first", EntryOrigin::BundledSuggested);
        let second = CatalogSelectionKey::new("second", EntryOrigin::UserOwned);
        let third = CatalogSelectionKey::new("third", EntryOrigin::BundledSuggested);

        let empty = Vec::new();
        let one = apply_selection_change(&empty, first.clone(), true).unwrap();
        let two = apply_selection_change(&one, second.clone(), true).unwrap();
        let duplicate = apply_selection_change(&two, first.clone(), true).unwrap();
        assert_eq!(duplicate, two);

        let three = apply_selection_change(&duplicate, third.clone(), true).unwrap();
        assert_eq!(three, vec![first.clone(), second.clone(), third]);
        let removed = apply_selection_change(&three, second.clone(), false).unwrap();
        assert_eq!(removed, vec![first]);
        assert_eq!(
            apply_selection_change(&removed, second, false).unwrap(),
            removed
        );
    }

    #[test]
    fn selection_change_rejects_entries_beyond_the_safety_bound() {
        let current = (0..MAX_CATALOG_SELECTION)
            .map(|index| {
                CatalogSelectionKey::new(
                    format!("key-{index}"),
                    EntryOrigin::UserOwned,
                )
            })
            .collect::<Vec<_>>();
        let result = apply_selection_change(
            &current,
            CatalogSelectionKey::new("extra", EntryOrigin::BundledSuggested),
            true,
        );
        assert_eq!(result, Err(SelectionLimitError));
    }

    #[test]
    fn selection_key_serialization_uses_explicit_stable_origin_values() {
        let keys = vec![
            CatalogSelectionKey::new("seelen-ui", EntryOrigin::BundledSuggested),
            CatalogSelectionKey::new("user-example", EntryOrigin::UserOwned),
        ];
        let json = serde_json::to_string(&keys).unwrap();
        assert_eq!(
            json,
            r#"[{"id":"seelen-ui","origin":"bundled-suggested"},{"id":"user-example","origin":"user-owned"}]"#
        );
        assert_eq!(
            serde_json::from_str::<Vec<CatalogSelectionKey>>(&json).unwrap(),
            keys
        );
    }

    #[test]
    fn selection_identity_includes_origin_and_distinct_ids_not_display_names() {
        let suggested = vec![entry(
            "shared-id",
            "Same Display Name",
            EntryOrigin::BundledSuggested,
        )];
        let user = vec![entry(
            "shared-id",
            "Same Display Name",
            EntryOrigin::UserOwned,
        )];
        let suggested_key =
            CatalogSelectionKey::new("shared-id", EntryOrigin::BundledSuggested);
        let user_key = CatalogSelectionKey::new("shared-id", EntryOrigin::UserOwned);
        assert_ne!(suggested_key, user_key);
        assert!(suggested_key.resolves_in(&suggested, &user));
        assert!(user_key.resolves_in(&suggested, &user));

        let distinct = CatalogSelectionKey::new("another-id", EntryOrigin::UserOwned);
        assert_ne!(distinct, user_key);
    }

    #[test]
    fn normalization_prunes_stale_and_duplicate_keys_without_reordering() {
        let suggested = vec![
            entry("one", "One", EntryOrigin::BundledSuggested),
            entry("two", "Two", EntryOrigin::BundledSuggested),
        ];
        let user = vec![entry("mine", "Mine", EntryOrigin::UserOwned)];
        let stored = vec![
            CatalogSelectionKey::new("two", EntryOrigin::BundledSuggested),
            CatalogSelectionKey::new("missing", EntryOrigin::UserOwned),
            CatalogSelectionKey::new("one", EntryOrigin::BundledSuggested),
            CatalogSelectionKey::new("two", EntryOrigin::BundledSuggested),
            CatalogSelectionKey::new("mine", EntryOrigin::UserOwned),
        ];
        let normalized = normalize_selection(&stored, &suggested, &user);
        assert_eq!(
            normalized,
            vec![
                CatalogSelectionKey::new("two", EntryOrigin::BundledSuggested),
                CatalogSelectionKey::new("one", EntryOrigin::BundledSuggested),
                CatalogSelectionKey::new("mine", EntryOrigin::UserOwned),
            ]
        );
    }

    #[test]
    fn normalization_is_bounded() {
        let suggested = (0..MAX_CATALOG_SELECTION + 1)
            .map(|index| {
                entry(
                    &format!("item-{index}"),
                    "Program",
                    EntryOrigin::BundledSuggested,
                )
            })
            .collect::<Vec<_>>();
        let stored = suggested
            .iter()
            .map(|entry| {
                CatalogSelectionKey::new(entry.id.clone(), EntryOrigin::BundledSuggested)
            })
            .collect::<Vec<_>>();
        assert_eq!(
            normalize_selection(&stored, &suggested, &[]).len(),
            MAX_CATALOG_SELECTION
        );
    }
}
