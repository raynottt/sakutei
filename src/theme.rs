use eframe::egui;

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum ThemeId {
    Sora,
    Matcha,
    Fuji,
    Hinoki,
    Suiren,
    Kohaku,
}

impl ThemeId {
    pub const fn storage_key(self) -> &'static str {
        match self {
            Self::Sora => "sora",
            Self::Matcha => "matcha",
            Self::Fuji => "fuji",
            Self::Hinoki => "hinoki",
            Self::Suiren => "suiren",
            Self::Kohaku => "kohaku",
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ThemeMode {
    Dark,
    Light,
}

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct Rgb(u8, u8, u8);

impl Rgb {
    pub const fn new(red: u8, green: u8, blue: u8) -> Self {
        Self(red, green, blue)
    }

    pub fn to_color32(self) -> egui::Color32 {
        egui::Color32::from_rgb(self.0, self.1, self.2)
    }

    pub fn to_rgba(self, alpha: u8) -> egui::Color32 {
        egui::Color32::from_rgba_unmultiplied(self.0, self.1, self.2, alpha)
    }

    #[cfg(test)]
    fn linear_channel(channel: u8) -> f32 {
        let value = f32::from(channel) / 255.0;
        if value <= 0.04045 {
            value / 12.92
        } else {
            ((value + 0.055) / 1.055).powf(2.4)
        }
    }

    #[cfg(test)]
    fn relative_luminance(self) -> f32 {
        0.2126 * Self::linear_channel(self.0)
            + 0.7152 * Self::linear_channel(self.1)
            + 0.0722 * Self::linear_channel(self.2)
    }

    #[cfg(test)]
    pub fn contrast_ratio(self, other: Self) -> f32 {
        let first = self.relative_luminance();
        let second = other.relative_luminance();
        let (lighter, darker) = if first >= second {
            (first, second)
        } else {
            (second, first)
        };

        (lighter + 0.05) / (darker + 0.05)
    }
}

#[derive(Clone, Copy, Debug)]
pub struct ThemeTokens {
    pub is_dark: bool,
    pub background: Rgb,
    pub background_secondary: Rgb,
    pub surface: Rgb,
    pub surface_secondary: Rgb,
    pub surface_elevated: Rgb,
    pub surface_overlay: Rgb,
    pub card_background: Rgb,

    pub text_primary: Rgb,
    pub text_secondary: Rgb,
    pub text_muted: Rgb,
    pub text_disabled: Rgb,
    pub text_on_accent: Rgb,

    pub border: Rgb,
    pub border_subtle: Rgb,
    pub border_strong: Rgb,

    pub accent: Rgb,
    pub accent_hover: Rgb,
    pub accent_pressed: Rgb,
    pub accent_subtle: Rgb,

    pub selection: Rgb,
    pub focus_ring: Rgb,
    pub hover: Rgb,
    pub disabled: Rgb,

    pub success: Rgb,
    pub success_background: Rgb,
    pub warning: Rgb,
    pub warning_background: Rgb,
    pub error: Rgb,
    pub error_background: Rgb,
    pub information: Rgb,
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
        visuals.extreme_bg_color = colors.background_secondary.to_color32();
        visuals.faint_bg_color = colors.surface.to_color32();
        visuals.code_bg_color = colors.surface_secondary.to_color32();
        visuals.override_text_color = Some(colors.text_primary.to_color32());
        visuals.hyperlink_color = colors.accent.to_color32();
        visuals.error_fg_color = colors.error.to_color32();
        visuals.warn_fg_color = colors.warning.to_color32();
        visuals.selection.bg_fill = colors.selection.to_color32();
        visuals.selection.stroke = egui::Stroke::new(1.0, colors.focus_ring.to_color32());

        visuals.widgets.noninteractive.bg_fill = colors.surface.to_color32();
        visuals.widgets.noninteractive.bg_stroke =
            egui::Stroke::new(1.0, colors.border_subtle.to_color32());
        visuals.widgets.noninteractive.fg_stroke =
            egui::Stroke::new(1.0, colors.text_primary.to_color32());

        visuals.widgets.inactive.bg_fill = colors.surface_secondary.to_color32();
        visuals.widgets.inactive.bg_stroke = egui::Stroke::new(1.0, colors.border.to_color32());
        visuals.widgets.inactive.fg_stroke =
            egui::Stroke::new(1.0, colors.text_secondary.to_color32());

        visuals.widgets.hovered.bg_fill = colors.hover.to_color32();
        visuals.widgets.hovered.bg_stroke =
            egui::Stroke::new(1.0, colors.border_strong.to_color32());
        visuals.widgets.hovered.fg_stroke =
            egui::Stroke::new(1.0, colors.text_primary.to_color32());

        visuals.widgets.active.bg_fill = colors.accent_pressed.to_color32();
        visuals.widgets.active.bg_stroke = egui::Stroke::new(1.0, colors.focus_ring.to_color32());
        visuals.widgets.active.fg_stroke =
            egui::Stroke::new(1.0, colors.text_on_accent.to_color32());

        visuals.widgets.open.bg_fill = colors.surface_elevated.to_color32();
        visuals.widgets.open.bg_stroke = egui::Stroke::new(1.0, colors.border_strong.to_color32());
        visuals.widgets.open.fg_stroke = egui::Stroke::new(1.0, colors.text_primary.to_color32());

        let egui_theme = match self.mode {
            ThemeMode::Dark => egui::Theme::Dark,
            ThemeMode::Light => egui::Theme::Light,
        };
        let mut style = (*context.style_of(egui_theme)).clone();
        style.visuals = visuals;
        // Reserve a dedicated right-side lane for the scrollbar instead of
        // letting a floating thumb paint over text and program rows. egui draws
        // the track and thumb from theme-owned visual tokens below.
        let mut scroll_style = egui::style::ScrollStyle::solid();
        scroll_style.bar_width = 8.0;
        scroll_style.bar_inner_margin = 8.0;
        scroll_style.bar_outer_margin = 6.0;
        scroll_style.content_margin = egui::Margin::ZERO;
        scroll_style.foreground_color = false;
        style.spacing.scroll = scroll_style;
        style.spacing.item_spacing = egui::vec2(10.0, 8.0);
        style.spacing.button_padding = egui::vec2(12.0, 7.0);
        style.spacing.interact_size = egui::vec2(32.0, 30.0);
        style.spacing.indent = 14.0;
        style.text_styles.insert(
            egui::TextStyle::Heading,
            egui::FontId::new(23.0, egui::FontFamily::Proportional),
        );
        style.text_styles.insert(
            egui::TextStyle::Body,
            egui::FontId::new(13.5, egui::FontFamily::Proportional),
        );
        style.text_styles.insert(
            egui::TextStyle::Button,
            egui::FontId::new(12.5, egui::FontFamily::Proportional),
        );
        style.text_styles.insert(
            egui::TextStyle::Small,
            egui::FontId::new(10.5, egui::FontFamily::Proportional),
        );
        context.set_style_of(egui_theme, style);
        context.set_theme(egui_theme);
    }
}

pub const THEMES: [ThemeDefinition; 6] = [
    ThemeDefinition {
        id: ThemeId::Sora,
        name: "SORA",
        japanese: "空",
        mode: ThemeMode::Dark,
        colors: ThemeTokens {
            is_dark: true,
            background: Rgb::new(11, 14, 21),
            background_secondary: Rgb::new(17, 23, 34),
            surface: Rgb::new(26, 34, 48),
            surface_secondary: Rgb::new(32, 43, 58),
            surface_elevated: Rgb::new(41, 54, 74),
            surface_overlay: Rgb::new(18, 26, 39),
            card_background: Rgb::new(28, 38, 54),
            text_primary: Rgb::new(242, 246, 252),
            text_secondary: Rgb::new(198, 211, 229),
            text_muted: Rgb::new(145, 163, 188),
            text_disabled: Rgb::new(148, 166, 190),
            text_on_accent: Rgb::new(9, 17, 30),
            border: Rgb::new(46, 64, 88),
            border_subtle: Rgb::new(36, 50, 72),
            border_strong: Rgb::new(153, 181, 216),
            accent: Rgb::new(132, 173, 239),
            accent_hover: Rgb::new(181, 205, 255),
            accent_pressed: Rgb::new(95, 143, 220),
            accent_subtle: Rgb::new(37, 60, 89),
            selection: Rgb::new(36, 58, 86),
            focus_ring: Rgb::new(175, 203, 250),
            hover: Rgb::new(37, 54, 75),
            disabled: Rgb::new(20, 29, 43),
            success: Rgb::new(139, 199, 165),
            success_background: Rgb::new(29, 61, 54),
            warning: Rgb::new(230, 194, 122),
            warning_background: Rgb::new(75, 60, 34),
            error: Rgb::new(226, 143, 145),
            error_background: Rgb::new(76, 42, 53),
            information: Rgb::new(156, 203, 240),
        },
    },
    ThemeDefinition {
        id: ThemeId::Matcha,
        name: "MATCHA",
        japanese: "抹茶",
        mode: ThemeMode::Light,
        colors: ThemeTokens {
            is_dark: false,
            background: Rgb::new(241, 244, 234),
            background_secondary: Rgb::new(248, 250, 243),
            surface: Rgb::new(228, 235, 217),
            surface_secondary: Rgb::new(237, 242, 229),
            surface_elevated: Rgb::new(252, 253, 248),
            surface_overlay: Rgb::new(255, 255, 255),
            card_background: Rgb::new(250, 252, 245),
            text_primary: Rgb::new(41, 58, 42),
            text_secondary: Rgb::new(71, 90, 69),
            text_muted: Rgb::new(90, 109, 84),
            text_disabled: Rgb::new(90, 109, 84),
            text_on_accent: Rgb::new(255, 255, 255),
            border: Rgb::new(199, 211, 185),
            border_subtle: Rgb::new(220, 229, 210),
            border_strong: Rgb::new(88, 111, 71),
            accent: Rgb::new(82, 108, 61),
            accent_hover: Rgb::new(68, 91, 51),
            accent_pressed: Rgb::new(56, 74, 42),
            accent_subtle: Rgb::new(229, 237, 217),
            selection: Rgb::new(215, 227, 200),
            focus_ring: Rgb::new(85, 113, 66),
            hover: Rgb::new(236, 242, 229),
            disabled: Rgb::new(241, 244, 236),
            success: Rgb::new(53, 104, 73),
            success_background: Rgb::new(224, 238, 227),
            warning: Rgb::new(128, 92, 29),
            warning_background: Rgb::new(245, 235, 209),
            error: Rgb::new(157, 69, 80),
            error_background: Rgb::new(246, 230, 232),
            information: Rgb::new(71, 108, 90),
        },
    },
    ThemeDefinition {
        id: ThemeId::Fuji,
        name: "FUJI",
        japanese: "藤",
        mode: ThemeMode::Light,
        colors: ThemeTokens {
            is_dark: false,
            background: Rgb::new(242, 239, 249),
            background_secondary: Rgb::new(247, 244, 251),
            surface: Rgb::new(229, 221, 242),
            surface_secondary: Rgb::new(238, 232, 247),
            surface_elevated: Rgb::new(250, 248, 253),
            surface_overlay: Rgb::new(255, 255, 255),
            card_background: Rgb::new(249, 246, 253),
            text_primary: Rgb::new(64, 51, 88),
            text_secondary: Rgb::new(91, 77, 116),
            text_muted: Rgb::new(107, 93, 131),
            text_disabled: Rgb::new(107, 93, 131),
            text_on_accent: Rgb::new(255, 255, 255),
            border: Rgb::new(204, 192, 223),
            border_subtle: Rgb::new(221, 212, 235),
            border_strong: Rgb::new(106, 77, 153),
            accent: Rgb::new(128, 101, 176),
            accent_hover: Rgb::new(111, 85, 156),
            accent_pressed: Rgb::new(94, 71, 135),
            accent_subtle: Rgb::new(227, 216, 242),
            selection: Rgb::new(216, 201, 235),
            focus_ring: Rgb::new(106, 77, 153),
            hover: Rgb::new(237, 229, 247),
            disabled: Rgb::new(247, 244, 251),
            success: Rgb::new(47, 117, 87),
            success_background: Rgb::new(220, 239, 228),
            warning: Rgb::new(133, 91, 32),
            warning_background: Rgb::new(245, 233, 207),
            error: Rgb::new(161, 63, 84),
            error_background: Rgb::new(247, 226, 230),
            information: Rgb::new(86, 65, 138),
        },
    },
    ThemeDefinition {
        id: ThemeId::Hinoki,
        name: "HINOKI",
        japanese: "檜",
        mode: ThemeMode::Dark,
        colors: ThemeTokens {
            is_dark: true,
            background: Rgb::new(33, 31, 25),
            background_secondary: Rgb::new(40, 37, 30),
            surface: Rgb::new(48, 44, 34),
            surface_secondary: Rgb::new(58, 53, 41),
            surface_elevated: Rgb::new(68, 59, 44),
            surface_overlay: Rgb::new(41, 38, 31),
            card_background: Rgb::new(57, 51, 38),
            text_primary: Rgb::new(244, 238, 226),
            text_secondary: Rgb::new(218, 206, 185),
            text_muted: Rgb::new(192, 179, 151),
            text_disabled: Rgb::new(192, 179, 151),
            text_on_accent: Rgb::new(33, 31, 25),
            border: Rgb::new(83, 72, 54),
            border_subtle: Rgb::new(61, 55, 42),
            border_strong: Rgb::new(213, 174, 120),
            accent: Rgb::new(178, 138, 89),
            accent_hover: Rgb::new(196, 154, 104),
            accent_pressed: Rgb::new(167, 127, 80),
            accent_subtle: Rgb::new(74, 61, 44),
            selection: Rgb::new(91, 72, 48),
            focus_ring: Rgb::new(213, 174, 120),
            hover: Rgb::new(74, 61, 44),
            disabled: Rgb::new(40, 37, 30),
            success: Rgb::new(145, 180, 135),
            success_background: Rgb::new(47, 65, 48),
            warning: Rgb::new(210, 168, 99),
            warning_background: Rgb::new(73, 59, 38),
            error: Rgb::new(233, 155, 139),
            error_background: Rgb::new(73, 45, 41),
            information: Rgb::new(213, 174, 120),
        },
    },
    ThemeDefinition {
        id: ThemeId::Suiren,
        name: "SUIREN",
        japanese: "睡蓮",
        mode: ThemeMode::Dark,
        colors: ThemeTokens {
            is_dark: true,
            background: Rgb::new(16, 40, 45),
            background_secondary: Rgb::new(21, 53, 59),
            surface: Rgb::new(25, 64, 71),
            surface_secondary: Rgb::new(30, 75, 82),
            surface_elevated: Rgb::new(36, 90, 96),
            surface_overlay: Rgb::new(20, 52, 58),
            card_background: Rgb::new(32, 81, 89),
            text_primary: Rgb::new(221, 242, 234),
            text_secondary: Rgb::new(177, 216, 205),
            text_muted: Rgb::new(166, 208, 198),
            text_disabled: Rgb::new(166, 208, 198),
            text_on_accent: Rgb::new(16, 40, 45),
            border: Rgb::new(48, 91, 95),
            border_subtle: Rgb::new(37, 76, 81),
            border_strong: Rgb::new(154, 217, 206),
            accent: Rgb::new(121, 200, 185),
            accent_hover: Rgb::new(145, 215, 200),
            accent_pressed: Rgb::new(95, 179, 166),
            accent_subtle: Rgb::new(34, 86, 91),
            selection: Rgb::new(36, 105, 104),
            focus_ring: Rgb::new(154, 223, 209),
            hover: Rgb::new(29, 74, 80),
            disabled: Rgb::new(21, 53, 59),
            success: Rgb::new(137, 203, 164),
            success_background: Rgb::new(29, 68, 59),
            warning: Rgb::new(218, 188, 113),
            warning_background: Rgb::new(71, 61, 37),
            error: Rgb::new(222, 131, 126),
            error_background: Rgb::new(73, 45, 45),
            information: Rgb::new(154, 217, 206),
        },
    },
    ThemeDefinition {
        id: ThemeId::Kohaku,
        name: "KOHAKU",
        japanese: "琥珀",
        mode: ThemeMode::Light,
        colors: ThemeTokens {
            is_dark: false,
            background: Rgb::new(245, 240, 222),
            background_secondary: Rgb::new(251, 248, 238),
            surface: Rgb::new(234, 224, 189),
            surface_secondary: Rgb::new(241, 233, 205),
            surface_elevated: Rgb::new(255, 252, 243),
            surface_overlay: Rgb::new(255, 255, 255),
            card_background: Rgb::new(252, 249, 239),
            text_primary: Rgb::new(57, 53, 34),
            text_secondary: Rgb::new(88, 78, 49),
            text_muted: Rgb::new(109, 97, 60),
            text_disabled: Rgb::new(109, 97, 60),
            text_on_accent: Rgb::new(255, 255, 255),
            border: Rgb::new(205, 190, 145),
            border_subtle: Rgb::new(224, 212, 176),
            border_strong: Rgb::new(106, 89, 44),
            accent: Rgb::new(137, 115, 60),
            accent_hover: Rgb::new(119, 99, 47),
            accent_pressed: Rgb::new(100, 81, 36),
            accent_subtle: Rgb::new(233, 218, 180),
            selection: Rgb::new(220, 203, 145),
            focus_ring: Rgb::new(106, 89, 44),
            hover: Rgb::new(240, 230, 200),
            disabled: Rgb::new(251, 248, 238),
            success: Rgb::new(57, 112, 75),
            success_background: Rgb::new(220, 235, 221),
            warning: Rgb::new(128, 83, 19),
            warning_background: Rgb::new(243, 228, 195),
            error: Rgb::new(160, 62, 50),
            error_background: Rgb::new(244, 222, 218),
            information: Rgb::new(92, 81, 45),
        },
    },
];

pub fn theme_by_id(id: ThemeId) -> &'static ThemeDefinition {
    THEMES
        .iter()
        .find(|theme| theme.id == id)
        .expect("all six approved themes are registered")
}

pub fn theme_by_storage_key(value: &str) -> Option<&'static ThemeDefinition> {
    THEMES
        .iter()
        .find(|theme| theme.id.storage_key() == value || theme.name.eq_ignore_ascii_case(value))
}

pub fn resolve_theme_preference(value: Option<&str>) -> &'static ThemeDefinition {
    value
        .and_then(theme_by_storage_key)
        .unwrap_or_else(|| theme_by_id(ThemeId::Sora))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn solid_scrollbar_uses_reserved_space_and_theme_colors_for_every_theme() {
        for definition in THEMES {
            let context = egui::Context::default();
            definition.apply(&context);
            let egui_theme = match definition.mode {
                ThemeMode::Dark => egui::Theme::Dark,
                ThemeMode::Light => egui::Theme::Light,
            };
            let style = context.style_of(egui_theme);

            assert!(
                !style.spacing.scroll.floating,
                "{} scrollbar must reserve a separate content lane",
                definition.name
            );
            assert!(
                !style.spacing.scroll.foreground_color,
                "{} scrollbar thumb must use theme widget fills",
                definition.name
            );
            assert_eq!(
                style.visuals.extreme_bg_color,
                definition.colors.background_secondary.to_color32(),
                "{} scrollbar track must follow the active theme",
                definition.name
            );
            assert_eq!(
                style.visuals.widgets.inactive.bg_fill,
                definition.colors.surface_secondary.to_color32(),
                "{} scrollbar thumb must follow the active theme",
                definition.name
            );
        }
    }

    #[test]
    fn all_six_approved_themes_are_registered_once() {
        assert_eq!(THEMES.len(), 6);
        let mut ids = std::collections::HashSet::new();

        for theme in THEMES {
            assert!(ids.insert(theme.id), "duplicate theme id: {}", theme.name);
        }

        assert_eq!(theme_by_id(ThemeId::Sora).name, "SORA");
        assert_eq!(theme_by_id(ThemeId::Matcha).name, "MATCHA");
        assert_eq!(theme_by_id(ThemeId::Fuji).name, "FUJI");
        assert_eq!(theme_by_id(ThemeId::Hinoki).name, "HINOKI");
        assert_eq!(theme_by_id(ThemeId::Suiren).name, "SUIREN");
        assert_eq!(theme_by_id(ThemeId::Kohaku).name, "KOHAKU");
    }

    #[test]
    fn matcha_is_light_without_changing_the_other_light_themes() {
        assert_eq!(theme_by_id(ThemeId::Matcha).mode, ThemeMode::Light);
        assert!(!theme_by_id(ThemeId::Matcha).colors.is_dark);
        assert_eq!(theme_by_id(ThemeId::Fuji).mode, ThemeMode::Light);
        assert_eq!(theme_by_id(ThemeId::Kohaku).mode, ThemeMode::Light);
    }

    #[test]
    fn stable_theme_keys_and_legacy_names_are_resolved_centrally() {
        for theme in THEMES {
            assert_eq!(
                theme_by_storage_key(theme.id.storage_key()).map(|item| item.id),
                Some(theme.id)
            );
            assert_eq!(
                theme_by_storage_key(theme.name).map(|item| item.id),
                Some(theme.id)
            );
        }

        assert!(theme_by_storage_key("SORA").is_some());
        assert!(theme_by_storage_key("not-a-theme").is_none());
    }

    #[test]
    fn invalid_or_missing_preferences_fall_back_to_sora() {
        assert_eq!(resolve_theme_preference(None).id, ThemeId::Sora);
        assert_eq!(
            resolve_theme_preference(Some("not-a-theme")).id,
            ThemeId::Sora
        );
        assert_eq!(resolve_theme_preference(Some("fuji")).id, ThemeId::Fuji);
    }

    #[test]
    fn normal_text_meets_wcag_aa_on_every_semantic_surface() {
        for theme in THEMES {
            let colors = theme.colors;
            let surfaces = [
                colors.background,
                colors.background_secondary,
                colors.surface,
                colors.surface_secondary,
                colors.surface_elevated,
                colors.surface_overlay,
                colors.card_background,
            ];
            let text_roles = [
                ("primary", colors.text_primary),
                ("secondary", colors.text_secondary),
                ("muted", colors.text_muted),
                ("disabled", colors.text_disabled),
            ];

            for (role, foreground) in text_roles {
                for surface in surfaces {
                    let ratio = foreground.contrast_ratio(surface);
                    assert!(
                        ratio >= 4.5,
                        "{} {} text contrast {:.2}:1 is below 4.5:1",
                        theme.name,
                        role,
                        ratio
                    );
                }
            }
        }
    }

    #[test]
    fn accent_and_status_combinations_meet_wcag_aa() {
        for theme in THEMES {
            let colors = theme.colors;
            for (surface_name, surface) in
                [("hover", colors.hover), ("selection", colors.selection)]
            {
                let ratio = colors.text_primary.contrast_ratio(surface);
                assert!(
                    ratio >= 4.5,
                    "{} primary text on {} surface is {:.2}:1",
                    theme.name,
                    surface_name,
                    ratio
                );
            }
            assert!(
                colors.text_primary.contrast_ratio(colors.accent_subtle) >= 4.5,
                "{} primary text on accent subtle does not meet 4.5:1",
                theme.name
            );
            assert!(
                colors.text_on_accent.contrast_ratio(colors.accent) >= 4.5,
                "{} text on accent does not meet 4.5:1",
                theme.name
            );
            assert!(
                colors.text_on_accent.contrast_ratio(colors.accent_hover) >= 4.5,
                "{} hover accent text does not meet 4.5:1",
                theme.name
            );
            assert!(
                colors.text_on_accent.contrast_ratio(colors.accent_pressed) >= 4.5,
                "{} pressed accent text does not meet 4.5:1",
                theme.name
            );
            assert!(
                colors.text_disabled.contrast_ratio(colors.disabled) >= 4.5,
                "{} disabled text does not meet 4.5:1",
                theme.name
            );
            assert!(
                colors.success.contrast_ratio(colors.success_background) >= 4.5,
                "{} success status does not meet 4.5:1",
                theme.name
            );
            assert!(
                colors.warning.contrast_ratio(colors.warning_background) >= 4.5,
                "{} warning status does not meet 4.5:1",
                theme.name
            );
            assert!(
                colors.error.contrast_ratio(colors.error_background) >= 4.5,
                "{} error status does not meet 4.5:1",
                theme.name
            );
            assert!(
                colors.information.contrast_ratio(colors.accent_subtle) >= 4.5,
                "{} information status does not meet 4.5:1",
                theme.name
            );
            assert!(
                colors.focus_ring.contrast_ratio(colors.background) >= 3.0
                    && colors.focus_ring.contrast_ratio(colors.surface) >= 3.0,
                "{} focus ring does not meet 3:1 against the workspace",
                theme.name
            );
            assert!(
                colors.border_strong.contrast_ratio(colors.background) >= 3.0
                    && colors.border_strong.contrast_ratio(colors.surface) >= 3.0,
                "{} strong boundary does not meet 3:1 against the workspace",
                theme.name
            );
        }
    }
}
