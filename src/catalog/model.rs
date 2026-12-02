use super::CategoryId;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Deserialize, Eq, Hash, PartialEq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum EntryOrigin {
    BundledSuggested,
    UserOwned,
}

/// Shared catalog-facing representation. Storage ownership is explicit and is
/// never inferred from an ID prefix or the displayed program name.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CatalogEntry {
    pub id: String,
    pub name: String,
    pub description: String,
    pub website: Option<String>,
    pub category_id: Option<CategoryId>,
    pub origin: EntryOrigin,
}

impl CatalogEntry {
    pub fn user_owned(
        id: String,
        name: String,
        description: String,
        website: Option<String>,
        category_id: Option<CategoryId>,
    ) -> Self {
        Self {
            id,
            name,
            description,
            website,
            category_id,
            origin: EntryOrigin::UserOwned,
        }
    }
}
