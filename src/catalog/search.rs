use super::{CatalogEntry, CategoryId, EntryOrigin};
use crate::catalog::selection::CatalogSelectionKey;

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum CategoryFilter {
    #[default]
    All,
    Category(CategoryId),
    Uncategorized,
}

#[derive(Clone, Debug)]
struct SearchRecord {
    key: CatalogSelectionKey,
    name: String,
    description: String,
    website: String,
    category_label: String,
    category_id: Option<CategoryId>,
}

impl SearchRecord {
    fn from_entry(entry: &CatalogEntry) -> Self {
        Self {
            key: CatalogSelectionKey::new(entry.id.clone(), entry.origin),
            name: normalize_search_text(&entry.name),
            description: normalize_search_text(&entry.description),
            website: entry
                .website
                .as_deref()
                .map_or_else(String::new, normalize_search_text),
            category_label: entry.category_id.map_or_else(String::new, |category| {
                normalize_search_text(category.display_name())
            }),
            category_id: entry.category_id,
        }
    }

    fn matches(&self, query: &str, filter: CategoryFilter, origin: EntryOrigin) -> bool {
        let category_matches = match filter {
            CategoryFilter::All => true,
            CategoryFilter::Category(category) => self.category_id == Some(category),
            CategoryFilter::Uncategorized => {
                origin == EntryOrigin::UserOwned && self.category_id.is_none()
            }
        };
        if !category_matches {
            return false;
        }
        if query.is_empty() {
            return true;
        }

        self.name.contains(query)
            || self.description.contains(query)
            || self.website.contains(query)
            || self.category_label.contains(query)
    }
}

/// Small derived index. It stores normalized searchable strings and stable keys,
/// not cloned catalog entries. Rebuild only when a source catalog changes.
#[derive(Clone, Debug, Default)]
pub struct CatalogSearchIndex {
    suggested: Vec<SearchRecord>,
    user_programs: Vec<SearchRecord>,
}

impl CatalogSearchIndex {
    pub fn new(suggested: &[CatalogEntry], user_programs: &[CatalogEntry]) -> Self {
        Self {
            suggested: suggested.iter().map(SearchRecord::from_entry).collect(),
            user_programs: user_programs.iter().map(SearchRecord::from_entry).collect(),
        }
    }

    pub fn matching_keys(
        &self,
        origin: EntryOrigin,
        normalized_query: &str,
        filter: CategoryFilter,
    ) -> Vec<CatalogSelectionKey> {
        let records = match origin {
            EntryOrigin::BundledSuggested => &self.suggested,
            EntryOrigin::UserOwned => &self.user_programs,
        };
        records
            .iter()
            .filter(|record| record.matches(normalized_query, filter, origin))
            .map(|record| record.key.clone())
            .collect()
    }
}

pub fn normalize_search_text(value: &str) -> String {
    value.trim().to_lowercase()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn suggested(
        id: &str,
        name: &str,
        description: &str,
        website: Option<&str>,
        category_id: Option<CategoryId>,
    ) -> CatalogEntry {
        CatalogEntry {
            id: id.to_owned(),
            name: name.to_owned(),
            description: description.to_owned(),
            website: website.map(str::to_owned),
            category_id,
            origin: EntryOrigin::BundledSuggested,
        }
    }

    fn user(id: &str, name: &str, category_id: Option<CategoryId>) -> CatalogEntry {
        CatalogEntry {
            id: id.to_owned(),
            name: name.to_owned(),
            description: "Personal utility".to_owned(),
            website: None,
            category_id,
            origin: EntryOrigin::UserOwned,
        }
    }

    fn ids(keys: Vec<CatalogSelectionKey>) -> Vec<String> {
        keys.into_iter().map(|key| key.id).collect()
    }

    #[test]
    fn search_supports_exact_partial_and_mixed_case_matching() {
        let entries = vec![
            suggested("one", "Rainmeter", "Desktop customization", None, None),
            suggested("two", "Windhawk", "Windows tools", None, None),
        ];
        let index = CatalogSearchIndex::new(&entries, &[]);
        assert_eq!(
            ids(index.matching_keys(
                EntryOrigin::BundledSuggested,
                "rainmeter",
                CategoryFilter::All
            )),
            ["one"]
        );
        assert_eq!(
            ids(index.matching_keys(EntryOrigin::BundledSuggested, "meter", CategoryFilter::All)),
            ["one"]
        );
        assert_eq!(
            ids(index.matching_keys(
                EntryOrigin::BundledSuggested,
                &normalize_search_text("WIND"),
                CategoryFilter::All
            )),
            ["two"]
        );
    }

    #[test]
    fn search_supports_unicode_and_combined_description_website_and_category_fields() {
        let entries = vec![
            suggested(
                "japanese",
                "桜の壁紙",
                "美しいデスクトップ",
                None,
                Some(CategoryId::Appearance),
            ),
            suggested(
                "description",
                "Tool",
                "A visual desktop companion",
                None,
                None,
            ),
            suggested(
                "website",
                "Other",
                "",
                Some("https://example.jp/tools"),
                None,
            ),
            suggested(
                "category",
                "Another",
                "",
                None,
                Some(CategoryId::AmbientLighting),
            ),
        ];
        let index = CatalogSearchIndex::new(&entries, &[]);
        assert_eq!(
            ids(index.matching_keys(EntryOrigin::BundledSuggested, "桜", CategoryFilter::All)),
            ["japanese"]
        );
        assert_eq!(
            ids(index.matching_keys(EntryOrigin::BundledSuggested, "compan", CategoryFilter::All)),
            ["description"]
        );
        assert_eq!(
            ids(index.matching_keys(
                EntryOrigin::BundledSuggested,
                "example.jp",
                CategoryFilter::All
            )),
            ["website"]
        );
        assert_eq!(
            ids(index.matching_keys(
                EntryOrigin::BundledSuggested,
                "ambient lighting",
                CategoryFilter::All
            )),
            ["category"]
        );
    }

    #[test]
    fn empty_query_returns_source_order_and_no_results_are_empty() {
        let entries = vec![
            suggested("first", "First", "", None, None),
            suggested("second", "Second", "", None, None),
        ];
        let index = CatalogSearchIndex::new(&entries, &[]);
        assert_eq!(
            ids(index.matching_keys(EntryOrigin::BundledSuggested, "", CategoryFilter::All)),
            ["first", "second"]
        );
        assert!(
            index
                .matching_keys(
                    EntryOrigin::BundledSuggested,
                    "not-present",
                    CategoryFilter::All
                )
                .is_empty()
        );
    }

    #[test]
    fn category_and_search_filters_combine_and_uncategorized_is_user_only() {
        let suggested_items = vec![
            suggested(
                "taskbar",
                "Utility",
                "Window helper",
                None,
                Some(CategoryId::TaskbarTweaks),
            ),
            suggested(
                "lighting",
                "Utility",
                "Ambient companion",
                None,
                Some(CategoryId::AmbientLighting),
            ),
        ];
        let user_items = vec![
            user("widget", "My widget", Some(CategoryId::Widgets)),
            user("uncategorized", "Loose note", None),
        ];
        let index = CatalogSearchIndex::new(&suggested_items, &user_items);

        assert_eq!(
            ids(index.matching_keys(
                EntryOrigin::BundledSuggested,
                "utility",
                CategoryFilter::Category(CategoryId::TaskbarTweaks)
            )),
            ["taskbar"]
        );
        assert_eq!(
            ids(index.matching_keys(EntryOrigin::UserOwned, "", CategoryFilter::Uncategorized)),
            ["uncategorized"]
        );
        assert!(
            index
                .matching_keys(
                    EntryOrigin::BundledSuggested,
                    "",
                    CategoryFilter::Uncategorized
                )
                .is_empty()
        );
    }
}
