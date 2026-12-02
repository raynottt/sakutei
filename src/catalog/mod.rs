pub mod category;
pub mod model;
pub mod search;
pub mod selection;
pub mod validation;

pub use category::CategoryId;
pub use model::{CatalogEntry, EntryOrigin};
pub use search::{CatalogSearchIndex, CategoryFilter, normalize_search_text};
pub use selection::{
    CATALOG_SELECTION_PREFERENCE, CatalogSelectionKey, MAX_CATALOG_SELECTION, SelectionLimitError,
    apply_selection_change, normalize_selection,
};
