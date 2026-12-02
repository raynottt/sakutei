use std::sync::Arc;

use egui_prismglass::blur_wgpu::WgpuBlurProvider;

use crate::{
    db::Database,
    library::LibraryEntry,
    theme::{ThemeDefinition, ThemeId},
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
    pub(super) navigation_expanded: bool,
    pub(super) inspector_expanded: bool,
    pub(super) active_section: WorkspaceSection,
    pub(super) default_items: Vec<LibraryEntry>,
    pub(super) user_items: Vec<LibraryEntry>,
    pub(super) selected_item_id: Option<String>,
    pub(super) add_item_dialog_open: bool,
    pub(super) new_item_name: String,
    pub(super) new_item_description: String,
    pub(super) new_item_website: String,
    pub(super) add_item_error: Option<String>,
    pub(super) theme_save_failed: bool,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum WorkspaceSection {
    Suggested,
    UserPrograms,
}
