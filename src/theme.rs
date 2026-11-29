use eframe::egui;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ThemeId {
    Sora,
    Matcha,
    Fuji,
    Hinoki,
    Suiren,
    Kohaku,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ThemeMode {
    Dark,
    Light,
}

#[derive(Clone, Copy, Debug)]
pub struct Rgb(u8, u8, u8);

impl Rgb {
    const fn new(red: u8, green: u8, blue: u8) -> Self {
        Self(red, green, blue)
    }

    pub fn to_color32(self) -> egui::Color32 {
        egui::Color32::from_rgb(self.0, self.1, self.2)
    }
}

#[derive(Clone, Copy, Debug)]
pub struct ThemeTokens {
    pub background: Rgb,
    pub surface: Rgb,
    pub surface_secondary: Rgb,
    pub surface_elevated: Rgb,
    pub text_primary: Rgb,
    pub text_secondary: Rgb,
    pub text_muted: Rgb,
    pub border: Rgb,
    pub border_strong: Rgb,
    pub accent: Rgb,
    pub accent_hover: Rgb,
    pub accent_subtle: Rgb,
    pub selection: Rgb,
    pub focus_ring: Rgb,
    pub disabled: Rgb,
    pub success: Rgb,
    pub warning: Rgb,
    pub error: Rgb,
}

#[derive(Clone, Copy, Debug)]
pub struct ThemeDefinition {
    pub id: ThemeId,
    pub name: &'static str,
    pub japanese: &'static str,
    pub mode: ThemeMode,
    pub colors: ThemeTokens,
}

impl ThemeDefinition {
    pub fn apply(&self, context: &egui::Context) {
        let colors = self.colors;
        let mut visuals = match self.mode {
            ThemeMode::Dark => egui::Visuals::dark(),
            ThemeMode::Light => egui::Visuals::light(),
        };

        visuals.panel_fill = colors.background.to_color32();
        visuals.window_fill = colors.surface_elevated.to_color32();
        visuals.extreme_bg_color = colors.surface_secondary.to_color32();
        visuals.faint_bg_color = colors.surface.to_color32();
        visuals.override_text_color = Some(colors.text_primary.to_color32());
        visuals.hyperlink_color = colors.accent.to_color32();
        visuals.selection.bg_fill = colors.selection.to_color32();
        visuals.selection.stroke = egui::Stroke::new(1.0, colors.focus_ring.to_color32());

        visuals.widgets.noninteractive.bg_fill = colors.surface.to_color32();
        visuals.widgets.noninteractive.fg_stroke =
            egui::Stroke::new(1.0, colors.text_primary.to_color32());

        visuals.widgets.inactive.bg_fill = colors.surface_secondary.to_color32();
        visuals.widgets.inactive.fg_stroke =
            egui::Stroke::new(1.0, colors.text_secondary.to_color32());

        visuals.widgets.hovered.bg_fill = colors.accent_subtle.to_color32();
        visuals.widgets.hovered.fg_stroke =
            egui::Stroke::new(1.0, colors.text_primary.to_color32());

        visuals.widgets.active.bg_fill = colors.selection.to_color32();
        visuals.widgets.active.bg_stroke =
            egui::Stroke::new(1.0, colors.border_strong.to_color32());
        visuals.widgets.active.fg_stroke = egui::Stroke::new(1.0, colors.text_primary.to_color32());

        visuals.widgets.inactive.bg_stroke =
            egui::Stroke::new(1.0, colors.disabled.to_color32());

        visuals.error_fg_color = colors.error.to_color32();

        visuals.widgets.open.bg_fill = colors.surface_elevated.to_color32();
        visuals.widgets.open.fg_stroke = egui::Stroke::new(1.0, colors.text_primary.to_color32());

        context.set_visuals(visuals);
    }
}

pub const THEMES: [ThemeDefinition; 6] = [
    ThemeDefinition {
        id: ThemeId::Sora,
        name: "SORA",
        japanese: "空",
        mode: ThemeMode::Dark,
        colors: ThemeTokens {
            background: Rgb::new(17, 29, 50),
            surface: Rgb::new(28, 45, 72),
            surface_secondary: Rgb::new(22, 37, 59),
            surface_elevated: Rgb::new(41, 67, 99),
            text_primary: Rgb::new(234, 243, 252),
            text_secondary: Rgb::new(196, 214, 233),
            text_muted: Rgb::new(141, 166, 194),
            border: Rgb::new(52, 74, 103),
            border_strong: Rgb::new(66, 102, 140),
            accent: Rgb::new(87, 146, 201),
            accent_hover: Rgb::new(111, 165, 216),
            accent_subtle: Rgb::new(37, 63, 94),
            selection: Rgb::new(45, 85, 123),
            focus_ring: Rgb::new(156, 203, 240),
            disabled: Rgb::new(96, 117, 141),
            success: Rgb::new(131, 197, 164),
            warning: Rgb::new(230, 194, 122),
            error: Rgb::new(226, 143, 145),
        },
    },
    ThemeDefinition {
        id: ThemeId::Matcha,
        name: "MATCHA",
        japanese: "抹茶",
        mode: ThemeMode::Dark,
        colors: ThemeTokens {
            background: Rgb::new(23, 37, 29),
            surface: Rgb::new(35, 55, 42),
            surface_secondary: Rgb::new(29, 46, 35),
            surface_elevated: Rgb::new(52, 76, 56),
            text_primary: Rgb::new(234, 240, 217),
            text_secondary: Rgb::new(194, 208, 174),
            text_muted: Rgb::new(142, 170, 127),
            border: Rgb::new(64, 86, 69),
            border_strong: Rgb::new(87, 112, 90),
            accent: Rgb::new(102, 135, 91),
            accent_hover: Rgb::new(122, 153, 109),
            accent_subtle: Rgb::new(53, 77, 54),
            selection: Rgb::new(62, 95, 67),
            focus_ring: Rgb::new(196, 226, 155),
            disabled: Rgb::new(111, 128, 105),
            success: Rgb::new(148, 201, 161),
            warning: Rgb::new(214, 185, 109),
            error: Rgb::new(225, 141, 131),
        },
    },
    ThemeDefinition {
        id: ThemeId::Fuji,
        name: "FUJI",
        japanese: "藤",
        mode: ThemeMode::Light,
        colors: ThemeTokens {
            background: Rgb::new(242, 239, 249),
            surface: Rgb::new(229, 221, 242),
            surface_secondary: Rgb::new(237, 232, 247),
            surface_elevated: Rgb::new(201, 183, 226),
            text_primary: Rgb::new(64, 51, 88),
            text_secondary: Rgb::new(91, 77, 116),
            text_muted: Rgb::new(126, 110, 151),
            border: Rgb::new(204, 192, 223),
            border_strong: Rgb::new(171, 151, 199),
            accent: Rgb::new(165, 139, 202),
            accent_hover: Rgb::new(145, 117, 187),
            accent_subtle: Rgb::new(220, 207, 238),
            selection: Rgb::new(207, 190, 229),
            focus_ring: Rgb::new(128, 101, 176),
            disabled: Rgb::new(169, 158, 186),
            success: Rgb::new(70, 137, 109),
            warning: Rgb::new(165, 116, 42),
            error: Rgb::new(174, 76, 91),
        },
    },
    ThemeDefinition {
        id: ThemeId::Hinoki,
        name: "HINOKI",
        japanese: "檜",
        mode: ThemeMode::Dark,
        colors: ThemeTokens {
            background: Rgb::new(33, 31, 25),
            surface: Rgb::new(48, 44, 34),
            surface_secondary: Rgb::new(40, 37, 30),
            surface_elevated: Rgb::new(68, 59, 44),
            text_primary: Rgb::new(244, 238, 226),
            text_secondary: Rgb::new(218, 207, 187),
            text_muted: Rgb::new(166, 151, 126),
            border: Rgb::new(83, 72, 54),
            border_strong: Rgb::new(117, 96, 68),
            accent: Rgb::new(117, 96, 68),
            accent_hover: Rgb::new(145, 119, 84),
            accent_subtle: Rgb::new(69, 59, 43),
            selection: Rgb::new(91, 72, 48),
            focus_ring: Rgb::new(197, 157, 103),
            disabled: Rgb::new(126, 113, 94),
            success: Rgb::new(145, 180, 135),
            warning: Rgb::new(210, 168, 99),
            error: Rgb::new(214, 126, 105),
        },
    },
    ThemeDefinition {
        id: ThemeId::Suiren,
        name: "SUIREN",
        japanese: "睡蓮",
        mode: ThemeMode::Dark,
        colors: ThemeTokens {
            background: Rgb::new(16, 40, 45),
            surface: Rgb::new(25, 64, 71),
            surface_secondary: Rgb::new(20, 51, 57),
            surface_elevated: Rgb::new(36, 90, 96),
            text_primary: Rgb::new(221, 242, 234),
            text_secondary: Rgb::new(177, 216, 205),
            text_muted: Rgb::new(122, 177, 168),
            border: Rgb::new(48, 91, 95),
            border_strong: Rgb::new(60, 150, 147),
            accent: Rgb::new(60, 150, 147),
            accent_hover: Rgb::new(83, 173, 165),
            accent_subtle: Rgb::new(31, 83, 86),
            selection: Rgb::new(36, 105, 104),
            focus_ring: Rgb::new(121, 200, 185),
            disabled: Rgb::new(93, 132, 130),
            success: Rgb::new(137, 203, 164),
            warning: Rgb::new(218, 188, 113),
            error: Rgb::new(222, 131, 126),
        },
    },
    ThemeDefinition {
        id: ThemeId::Kohaku,
        name: "KOHAKU",
        japanese: "琥珀",
        mode: ThemeMode::Light,
        colors: ThemeTokens {
            background: Rgb::new(245, 240, 222),
            surface: Rgb::new(234, 224, 189),
            surface_secondary: Rgb::new(240, 233, 208),
            surface_elevated: Rgb::new(214, 197, 143),
            text_primary: Rgb::new(57, 53, 34),
            text_secondary: Rgb::new(88, 78, 49),
            text_muted: Rgb::new(128, 113, 72),
            border: Rgb::new(205, 190, 145),
            border_strong: Rgb::new(184, 155, 85),
            accent: Rgb::new(184, 155, 85),
            accent_hover: Rgb::new(162, 134, 69),
            accent_subtle: Rgb::new(229, 215, 174),
            selection: Rgb::new(219, 202, 150),
            focus_ring: Rgb::new(137, 115, 60),
            disabled: Rgb::new(163, 151, 117),
            success: Rgb::new(73, 126, 84),
            warning: Rgb::new(156, 112, 39),
            error: Rgb::new(166, 76, 63),
        },
    },
];

pub fn theme_by_id(id: ThemeId) -> &'static ThemeDefinition {
    THEMES
        .iter()
        .find(|theme| theme.id == id)
        .expect("every approved theme must be registered")
}

pub fn theme_by_name(name: &str) -> Option<&'static ThemeDefinition> {
    THEMES.iter().find(|theme| theme.name == name)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_six_approved_themes_are_registered() {
        assert_eq!(THEMES.len(), 6);
        assert_eq!(theme_by_id(ThemeId::Sora).name, "SORA");
        assert_eq!(theme_by_id(ThemeId::Matcha).name, "MATCHA");
        assert_eq!(theme_by_id(ThemeId::Fuji).name, "FUJI");
        assert_eq!(theme_by_id(ThemeId::Hinoki).name, "HINOKI");
        assert_eq!(theme_by_id(ThemeId::Suiren).name, "SUIREN");
        assert_eq!(theme_by_id(ThemeId::Kohaku).name, "KOHAKU");
    }

    #[test]
    fn theme_names_are_resolved_from_the_central_registry() {
        assert_eq!(
            theme_by_name("SORA").map(|theme| theme.id),
            Some(ThemeId::Sora)
        );
        assert!(theme_by_name("UNKNOWN").is_none());
    }
}
