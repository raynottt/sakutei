use serde::{Deserialize, Serialize};

/// The fixed, owner-approved catalog taxonomy. Ordering and labels live here so
/// UI and persistence code never maintain their own category dictionaries.
#[derive(Clone, Copy, Debug, Deserialize, Eq, Hash, PartialEq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum CategoryId {
    DesktopEnvironment,
    DynamicIsland,
    TaskbarTweaks,
    Widgets,
    ExplorerContextMenu,
    Appearance,
    AmbientLighting,
}

impl CategoryId {
    pub const ALL: [Self; 7] = [
        Self::DesktopEnvironment,
        Self::DynamicIsland,
        Self::TaskbarTweaks,
        Self::Widgets,
        Self::ExplorerContextMenu,
        Self::Appearance,
        Self::AmbientLighting,
    ];

    pub const fn as_key(self) -> &'static str {
        match self {
            Self::DesktopEnvironment => "desktop-environment",
            Self::DynamicIsland => "dynamic-island",
            Self::TaskbarTweaks => "taskbar-tweaks",
            Self::Widgets => "widgets",
            Self::ExplorerContextMenu => "explorer-context-menu",
            Self::Appearance => "appearance",
            Self::AmbientLighting => "ambient-lighting",
        }
    }

    pub const fn display_name(self) -> &'static str {
        match self {
            Self::DesktopEnvironment => "Desktop Environment",
            Self::DynamicIsland => "Dynamic Island",
            Self::TaskbarTweaks => "Taskbar & Windows Tweaks",
            Self::Widgets => "Widgets & Desktop Components",
            Self::ExplorerContextMenu => "Explorer & Context Menu",
            Self::Appearance => "Appearance",
            Self::AmbientLighting => "Ambient Lighting",
        }
    }

    pub const fn sort_order(self) -> i64 {
        match self {
            Self::DesktopEnvironment => 0,
            Self::DynamicIsland => 1,
            Self::TaskbarTweaks => 2,
            Self::Widgets => 3,
            Self::ExplorerContextMenu => 4,
            Self::Appearance => 5,
            Self::AmbientLighting => 6,
        }
    }

    pub fn from_key(value: &str) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|category| category.as_key() == value)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn category_keys_labels_and_order_are_unique_and_stable() {
        let keys = CategoryId::ALL.map(CategoryId::as_key);
        let orders = CategoryId::ALL.map(CategoryId::sort_order);
        let labels = CategoryId::ALL.map(CategoryId::display_name);
        assert_eq!(
            keys.into_iter()
                .collect::<std::collections::HashSet<_>>()
                .len(),
            7
        );
        assert_eq!(orders, [0, 1, 2, 3, 4, 5, 6]);
        assert_eq!(
            labels
                .into_iter()
                .collect::<std::collections::HashSet<_>>()
                .len(),
            7
        );

        for category in CategoryId::ALL {
            assert_eq!(CategoryId::from_key(category.as_key()), Some(category));
        }
        assert_eq!(CategoryId::from_key("unapproved-category"), None);
    }
}
