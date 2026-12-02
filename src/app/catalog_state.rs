use crate::catalog::{CatalogSearchIndex, CategoryFilter, EntryOrigin, normalize_search_text};

use super::{SakuteiApp, WorkspaceSection};

impl SakuteiApp {
    pub(super) fn rebuild_catalog_search_index(&mut self) {
        self.search_index = CatalogSearchIndex::new(&self.default_items, &self.user_items);
        self.refresh_visible_entries();
    }

    pub(super) fn refresh_visible_entries(&mut self) {
        let origin = match self.active_section {
            WorkspaceSection::Suggested => EntryOrigin::BundledSuggested,
            WorkspaceSection::UserPrograms => EntryOrigin::UserOwned,
        };
        self.visible_keys = self.search_index.matching_keys(
            origin,
            &self.normalized_search_query,
            self.category_filter,
        );
        let total_count = match self.active_section {
            WorkspaceSection::Suggested => self.default_items.len(),
            WorkspaceSection::UserPrograms => self.user_items.len(),
        };
        self.visible_count_label =
            format!("{}/{} PROGRAMS", self.visible_keys.len(), total_count);
    }

    pub(super) fn update_search_query(&mut self) {
        self.normalized_search_query = normalize_search_text(&self.search_query);
        self.refresh_visible_entries();
    }

    pub(super) fn set_category_filter(&mut self, filter: CategoryFilter) {
        if self.category_filter != filter {
            self.category_filter = filter;
            self.refresh_visible_entries();
        }
    }
}
