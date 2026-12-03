use std::{collections::HashMap, sync::Arc};

use egui_prismglass::blur_wgpu::WgpuBlurProvider;

use crate::{
    catalog::{CatalogEntry, CatalogSearchIndex, CatalogSelectionKey, CategoryFilter, CategoryId},
    db::Database,
    theme::ThemeId,
    integrations::{PackageArchitecture, ReleaseDiscoveryWorker, ReleaseResolution},
    operations::{
        model::{OperationItem, OperationPlan, OperationProgress, OperationState},
        worker::OperationWorker,
    },
};

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct WorkspaceLayout {
    pub(super) sidebar_width: f32,
    pub(super) inspector_width: f32,
}

impl WorkspaceLayout {
    pub(super) fn for_screen_width(screen_width: f32) -> Self {
        if screen_width >= 1280.0 {
            Self {
                sidebar_width: 224.0,
                inspector_width: 284.0,
            }
        } else {
            Self {
                sidebar_width: 194.0,
                inspector_width: 218.0,
            }
        }
    }
}

pub struct SakuteiApp {
    pub(super) database: Database,
    pub(super) blur_provider: Arc<WgpuBlurProvider>,
    pub(super) theme_id: ThemeId,
    pub(super) design_preview: bool,
    pub(super) preview_input: String,
    pub(super) preview_feedback: &'static str,
    pub(super) preview_search: String,
    pub(super) search_query: String,
    pub(super) normalized_search_query: String,
    pub(super) search_index: CatalogSearchIndex,
    pub(super) visible_keys: Vec<CatalogSelectionKey>,
    pub(super) visible_count_label: String,
    pub(super) category_filter: CategoryFilter,
    pub(super) selected_programs: Vec<CatalogSelectionKey>,
    pub(super) selection_count_label: String,
    pub(super) selection_review_open: bool,
    pub(super) selection_error: Option<String>,
    pub(super) navigation_expanded: bool,
    pub(super) inspector_expanded: bool,
    pub(super) active_section: WorkspaceSection,
    pub(super) default_items: Vec<CatalogEntry>,
    pub(super) user_items: Vec<CatalogEntry>,
    pub(super) selected_item_id: Option<String>,
    pub(super) add_item_dialog_open: bool,
    pub(super) new_item_name: String,
    pub(super) new_item_description: String,
    pub(super) new_item_website: String,
    pub(super) new_item_category: Option<CategoryId>,
    pub(super) add_item_error: Option<String>,
    pub(super) theme_save_failed: bool,
    pub(super) release_worker: ReleaseDiscoveryWorker,
    pub(super) release_results: HashMap<String, ReleaseResolution>,
    pub(super) native_architecture: Option<PackageArchitecture>,
    pub(super) architecture_error: Option<String>,
    pub(super) operation_worker: OperationWorker,
    pub(super) operation_plans: HashMap<String, OperationPlan>,
    pub(super) operation_items: HashMap<String, OperationItem>,
    pub(super) operation_states: HashMap<String, OperationState>,
    pub(super) operation_progress: HashMap<String, OperationProgress>,
    pub(super) operation_details: HashMap<String, String>,
    pub(super) operation_requests: HashMap<u64, String>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum WorkspaceSection {
    Suggested,
    UserPrograms,
}
