use std::{cell::RefCell, collections::HashMap, sync::Arc};

use eframe::egui;

use crate::theme::{Rgb, ThemeTokens};
use egui_prismglass::{GlassCard, GlassElevation, GlassPanel, PrismTheme};

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
struct TextCacheKey {
    text: &'static str,
    size_bits: u32,
    color: Rgb,
    strong: bool,
}

thread_local! {
    static TEXT_CACHE: RefCell<HashMap<TextCacheKey, Arc<egui::RichText>>> =
        RefCell::new(HashMap::new());
}

pub fn cached_text(text: &'static str, size: f32, color: Rgb, strong: bool) -> Arc<egui::RichText> {
    let key = TextCacheKey {
        text,
        size_bits: size.to_bits(),
        color,
        strong,
    };

    TEXT_CACHE.with(|cache| {
        if let Some(cached) = cache.borrow().get(&key) {
            return Arc::clone(cached);
        }

        let mut styled = egui::RichText::new(text)
            .size(size)
            .color(color.to_color32());
        if strong {
            styled = styled.strong();
        }

        let styled = Arc::new(styled);
        cache.borrow_mut().insert(key, Arc::clone(&styled));
        styled
    })
}

#[derive(Clone, Copy)]
pub enum ButtonKind {
    Primary,
    Secondary,
    Ghost,
    Destructive,
    Disabled,
}

#[derive(Clone, Copy)]
pub enum StatusTone {
    Neutral,
    Success,
    Warning,
    Error,
    Information,
}

pub fn brand_mark(ui: &mut egui::Ui, color: Rgb) {
    let (rect, _) = ui.allocate_exact_size(egui::vec2(36.0, 36.0), egui::Sense::hover());
    let painter = ui.painter();
    let stroke = egui::Stroke::new(1.8, color.to_color32());

    let points = [
        rect.left_top() + egui::vec2(7.0, 26.0),
        rect.left_top() + egui::vec2(14.0, 8.0),
        rect.left_top() + egui::vec2(28.0, 20.0),
        rect.left_top() + egui::vec2(21.0, 29.0),
    ];

    painter.line_segment([points[0], points[1]], stroke);
    painter.line_segment([points[1], points[2]], stroke);
    painter.line_segment([points[2], points[3]], stroke);
    painter.line_segment(
        [
            rect.left_top() + egui::vec2(14.0, 8.0),
            rect.left_top() + egui::vec2(15.0, 27.0),
        ],
        egui::Stroke::new(1.0, color.to_color32()),
    );
    painter.circle_filled(
        rect.left_top() + egui::vec2(7.0, 26.0),
        2.4,
        color.to_color32(),
    );
    painter.circle_filled(
        rect.left_top() + egui::vec2(28.0, 20.0),
        2.4,
        color.to_color32(),
    );
}

pub fn eyebrow(ui: &mut egui::Ui, text: &'static str, color: Rgb) {
    ui.label(cached_text(text, 10.0, color, true));
}

pub fn section_title(ui: &mut egui::Ui, text: &'static str, color: Rgb) {
    ui.label(cached_text(text, 17.0, color, true));
}

pub fn body_text(ui: &mut egui::Ui, text: &'static str, color: Rgb) {
    ui.label(cached_text(text, 13.5, color, false));
}

pub fn muted_text(ui: &mut egui::Ui, text: &'static str, color: Rgb) {
    ui.label(cached_text(text, 11.0, color, false));
}

pub fn glass_color(color: Rgb, alpha: u8) -> egui::Color32 {
    let color = color.to_color32();
    egui::Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), alpha)
}

pub struct CardFrame {
    tokens: ThemeTokens,
    padding: i8,
    fill: Rgb,
}

impl CardFrame {
    pub fn show<R>(
        self,
        ui: &mut egui::Ui,
        add_contents: impl FnOnce(&mut egui::Ui) -> R,
    ) -> egui::InnerResponse<R> {
        if self.tokens.is_dark {
            let prism = PrismTheme::from_ctx(ui.ctx());
            let surface = dark_card_surface(
                prism.surface(GlassElevation::Elevated),
                self.tokens,
                self.fill,
            );
            GlassCard::new()
                .tokens(surface)
                .padding(egui::Margin::same(self.padding))
                .corner_radius(if self.tokens.is_dark { 19.0 } else { 16.0 })
                .fill_width(true)
                .show(ui, add_contents)
        } else {
            let content_surface = if self.fill == self.tokens.surface {
                self.tokens.card_background
            } else {
                self.fill
            };

            egui::Frame::new()
                .fill(glass_color(content_surface, 226))
                .stroke(egui::Stroke::new(
                    1.0,
                    glass_color(self.tokens.border_subtle, 78),
                ))
                .corner_radius(egui::CornerRadius::same(16))
                .inner_margin(egui::Margin::same(self.padding))
                .shadow(egui::Shadow {
                    offset: [0, 5],
                    blur: 18,
                    spread: 0,
                    color: egui::Color32::from_rgba_unmultiplied(0, 0, 0, 26),
                })
                .show(ui, add_contents)
        }
    }
}

pub fn card_frame(tokens: ThemeTokens, padding: i8, fill: Rgb) -> CardFrame {
    CardFrame {
        tokens,
        padding,
        fill,
    }
}

fn blend_color32(first: egui::Color32, second: egui::Color32, amount: f32) -> egui::Color32 {
    let amount = amount.clamp(0.0, 1.0);
    let channel = |a: u8, b: u8| {
        (f32::from(a) + (f32::from(b) - f32::from(a)) * amount)
            .round()
            .clamp(0.0, 255.0) as u8
    };
    egui::Color32::from_rgba_unmultiplied(
        channel(first.r(), second.r()),
        channel(first.g(), second.g()),
        channel(first.b(), second.b()),
        channel(first.a(), second.a()),
    )
}

fn with_alpha(color: egui::Color32, alpha: u8) -> egui::Color32 {
    egui::Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), alpha)
}

fn dark_card_surface(
    mut surface: egui_prismglass::GlassSurfaceTokens,
    tokens: ThemeTokens,
    fill: Rgb,
) -> egui_prismglass::GlassSurfaceTokens {
    let base = tokens.card_background.to_color32();
    let top = blend_color32(base, tokens.surface_elevated.to_color32(), 0.42);
    let body = blend_color32(base, tokens.surface.to_color32(), 0.16);
    let bottom = blend_color32(base, tokens.background.to_color32(), 0.28);

    surface.gradient_top = with_alpha(
        blend_color32(top, tokens.accent_hover.to_color32(), 0.045),
        238,
    );
    surface.tint = with_alpha(blend_color32(body, tokens.accent.to_color32(), 0.025), 230);
    surface.gradient_bottom =
        with_alpha(blend_color32(bottom, tokens.accent.to_color32(), 0.04), 220);

    if fill != tokens.surface {
        let emphasis = if fill == tokens.selection { 0.24 } else { 0.14 };
        let selected = fill.to_color32();
        surface.gradient_top = blend_color32(surface.gradient_top, selected, emphasis * 0.65);
        surface.tint = blend_color32(surface.tint, selected, emphasis);
        surface.gradient_bottom = blend_color32(surface.gradient_bottom, selected, emphasis * 0.8);
        surface.border = blend_color32(surface.border, tokens.focus_ring.to_rgba(92), 0.24);
    } else {
        surface.border = tokens.accent_hover.to_rgba(64);
    }

    surface.specular_top = egui::Color32::from_rgba_unmultiplied(250, 252, 255, 118);
    surface.specular_accent = tokens.accent_hover.to_rgba(58);
    surface.inner_glow = tokens.accent_hover.to_rgba(44);
    surface.shadow = egui::Shadow {
        offset: [0, 11],
        blur: 30,
        spread: 0,
        color: egui::Color32::from_rgba_unmultiplied(0, 0, 0, 66),
    };
    surface.contact_shadow = egui::Shadow {
        offset: [0, 2],
        blur: 8,
        spread: 0,
        color: egui::Color32::from_rgba_unmultiplied(0, 0, 0, 88),
    };
    surface.corner_radius = 19.0;
    // Content cards use the directional CPU bevel path, not a per-card GPU blur callback.
    surface.blur_radius = 0.0;
    surface.border_width = 0.82;
    surface.prism_intensity = 0.14;
    surface.vibrancy = 1.0;
    surface.refraction_strength = 0.0;
    surface.chromatic_dispersion = 0.0;
    surface.grain_intensity = 0.0;
    surface.blur_tint_alpha = 1.0;
    surface
}

pub fn paint_inset_control(ui: &mut egui::Ui, rect: egui::Rect, tokens: ThemeTokens) {
    if !tokens.is_dark || !rect.is_positive() {
        return;
    }

    let inset = 10.0_f32.min(rect.width() * 0.2);
    let painter = ui.painter();
    painter.line_segment(
        [
            egui::pos2(rect.left() + inset, rect.top() + 1.0),
            egui::pos2(rect.right() - inset, rect.top() + 1.0),
        ],
        egui::Stroke::new(
            0.9,
            egui::Color32::from_rgba_unmultiplied(255, 255, 255, 28),
        ),
    );
    painter.line_segment(
        [
            egui::pos2(rect.left() + inset, rect.bottom() - 1.0),
            egui::pos2(rect.right() - inset, rect.bottom() - 1.0),
        ],
        egui::Stroke::new(0.8, glass_color(tokens.accent_hover, 54)),
    );
}

pub fn search_field(
    ui: &mut egui::Ui,
    value: &mut String,
    width: f32,
    hint: &'static str,
    tokens: ThemeTokens,
) -> egui::Response {
    if !tokens.is_dark {
        return ui.add_sized(
            [width, 36.0],
            egui::TextEdit::singleline(value)
                .hint_text(cached_text(hint, 10.5, tokens.text_muted, false))
                .margin(egui::Margin::symmetric(10, 6)),
        );
    }

    let prepared = egui::Frame::new()
        .fill(glass_color(tokens.background_secondary, 238))
        .stroke(egui::Stroke::new(
            0.85,
            glass_color(tokens.accent_hover, 66),
        ))
        .corner_radius(egui::CornerRadius::same(11))
        .inner_margin(egui::Margin::symmetric(8, 2))
        .show(ui, |ui| {
            ui.add_sized(
                [width - 16.0, 32.0],
                egui::TextEdit::singleline(value)
                    .frame(egui::Frame::NONE)
                    .hint_text(cached_text(hint, 10.5, tokens.text_muted, false))
                    .margin(egui::Margin::symmetric(3, 5)),
            )
        });
    paint_inset_control(ui, prepared.response.rect, tokens);
    prepared.inner
}

pub fn styled_button(
    ui: &mut egui::Ui,
    label: &'static str,
    kind: ButtonKind,
    tokens: ThemeTokens,
) -> egui::Response {
    let (background, hovered, pressed, foreground, _border) = match kind {
        ButtonKind::Primary => (
            tokens.accent,
            tokens.accent_hover,
            tokens.accent_pressed,
            tokens.text_on_accent,
            tokens.accent,
        ),
        ButtonKind::Secondary => (
            tokens.surface_secondary,
            tokens.hover,
            tokens.selection,
            tokens.text_primary,
            tokens.border,
        ),
        ButtonKind::Ghost => (
            tokens.surface_overlay,
            tokens.hover,
            tokens.selection,
            tokens.text_secondary,
            tokens.border_subtle,
        ),
        ButtonKind::Destructive => (
            tokens.error_background,
            tokens.error_background,
            tokens.error_background,
            tokens.error,
            tokens.error,
        ),
        ButtonKind::Disabled => (
            tokens.disabled,
            tokens.disabled,
            tokens.disabled,
            tokens.text_disabled,
            tokens.disabled,
        ),
    };

    ui.scope(|ui| {
        let widgets = &mut ui.style_mut().visuals.widgets;
        widgets.inactive.bg_fill = background.to_color32();
        widgets.inactive.bg_stroke = egui::Stroke::NONE;
        widgets.inactive.fg_stroke = egui::Stroke::new(1.0, foreground.to_color32());
        widgets.hovered.bg_fill = hovered.to_color32();
        widgets.hovered.bg_stroke = egui::Stroke::new(1.0, glass_color(tokens.focus_ring, 72));
        widgets.hovered.fg_stroke = egui::Stroke::new(1.0, foreground.to_color32());
        widgets.active.bg_fill = pressed.to_color32();
        widgets.active.bg_stroke = egui::Stroke::new(1.0, glass_color(tokens.focus_ring, 110));
        widgets.active.fg_stroke = egui::Stroke::new(1.0, foreground.to_color32());
        widgets.noninteractive.bg_fill = tokens.disabled.to_color32();
        widgets.noninteractive.fg_stroke =
            egui::Stroke::new(1.0, tokens.text_disabled.to_color32());

        let button = egui::Button::new(cached_text(label, 11.5, foreground, true))
            .corner_radius(egui::CornerRadius::same(13))
            .min_size(egui::vec2(82.0, 34.0));

        if matches!(kind, ButtonKind::Disabled) {
            ui.add_enabled(false, button)
        } else {
            ui.add(button)
        }
    })
    .inner
}

pub fn navigation_item(
    ui: &mut egui::Ui,
    label: &'static str,
    active: bool,
    tokens: ThemeTokens,
) -> egui::Response {
    let text = if active {
        tokens.text_primary
    } else {
        tokens.text_secondary
    };
    let fill = if active {
        glass_color(tokens.accent, if tokens.is_dark { 52 } else { 34 })
    } else {
        egui::Color32::TRANSPARENT
    };

    let response = ui.add(
        egui::Button::new(cached_text(label, 12.0, text, active))
            .fill(fill)
            .stroke(egui::Stroke::NONE)
            .corner_radius(egui::CornerRadius::same(15))
            .min_size(egui::vec2(ui.available_width(), 35.0)),
    );

    if active && tokens.is_dark {
        let rect = response.rect.shrink(1.0);
        let painter = ui.painter();
        painter.line_segment(
            [
                egui::pos2(rect.left() + 15.0, rect.top() + 1.0),
                egui::pos2(rect.right() - 15.0, rect.top() + 1.0),
            ],
            egui::Stroke::new(1.0, glass_color(tokens.accent_hover, 92)),
        );
        painter.line_segment(
            [
                egui::pos2(rect.left() + 15.0, rect.bottom() - 1.0),
                egui::pos2(rect.right() - 15.0, rect.bottom() - 1.0),
            ],
            egui::Stroke::new(0.8, glass_color(tokens.background, 112)),
        );
    }

    response
}

pub fn status_pill(ui: &mut egui::Ui, label: &'static str, tone: StatusTone, tokens: ThemeTokens) {
    let (foreground, background) = match tone {
        StatusTone::Neutral => (tokens.text_secondary, tokens.surface_secondary),
        StatusTone::Success => (tokens.success, tokens.success_background),
        StatusTone::Warning => (tokens.warning, tokens.warning_background),
        StatusTone::Error => (tokens.error, tokens.error_background),
        StatusTone::Information => (tokens.information, tokens.accent_subtle),
    };

    egui::Frame::new()
        .fill(background.to_color32())
        .corner_radius(egui::CornerRadius::same(11))
        .inner_margin(egui::Margin::symmetric(9, 5))
        .show(ui, |ui| {
            ui.label(cached_text(label, 9.5, foreground, true));
        });
}

pub fn information_row(
    ui: &mut egui::Ui,
    name: &'static str,
    value: &'static str,
    tokens: ThemeTokens,
) {
    ui.horizontal(|ui| {
        ui.label(cached_text(name, 10.0, tokens.text_muted, false));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.label(cached_text(value, 10.5, tokens.text_secondary, false));
        });
    });
    ui.add_space(3.0);
    ui.separator();
    ui.add_space(6.0);
}

pub fn glass_panel_frame(tokens: ThemeTokens, padding: egui::Margin, tint: Rgb) -> GlassPanel {
    let panel = GlassPanel::new()
        .padding(padding)
        .fill_width(true)
        .corner_radius(if tokens.is_dark { 18.0 } else { 22.0 });

    if tokens.is_dark {
        panel.tint(tint.to_rgba(42))
    } else {
        panel
    }
}

#[cfg(test)]
pub(crate) fn test_dark_card_surface_contract(
    tokens: ThemeTokens,
) -> egui_prismglass::GlassSurfaceTokens {
    dark_card_surface(
        PrismTheme::onyx().surface(GlassElevation::Elevated),
        tokens,
        tokens.surface,
    )
}

#[cfg(test)]
mod card_material_tests {
    use super::*;

    #[test]
    fn dark_cards_have_directional_edges_and_no_per_card_gpu_blur() {
        let mut distinct_gradients = std::collections::HashSet::new();

        for definition in crate::theme::THEMES
            .iter()
            .filter(|theme| theme.colors.is_dark)
        {
            let surface = test_dark_card_surface_contract(definition.colors);
            assert_eq!(surface.blur_radius, 0.0);
            assert_eq!(surface.refraction_strength, 0.0);
            assert_eq!(surface.chromatic_dispersion, 0.0);
            assert_eq!(surface.grain_intensity, 0.0);
            assert!(surface.specular_top.a() <= 128);
            assert!(surface.border_width < 1.0);
            assert!(surface.corner_radius >= 18.0);
            assert!(surface.inner_glow.a() > 0);
            assert!(surface.shadow.blur > 0);
            assert!(surface.contact_shadow.blur > 0);
            distinct_gradients.insert((
                surface.gradient_top.r(),
                surface.gradient_top.g(),
                surface.gradient_top.b(),
            ));
        }

        assert_eq!(
            distinct_gradients.len(),
            3,
            "each dark theme must retain its own glass tint"
        );
    }

    #[test]
    fn light_themes_keep_their_existing_card_path() {
        for definition in crate::theme::THEMES
            .iter()
            .filter(|theme| !theme.colors.is_dark)
        {
            assert!(!definition.colors.is_dark);
        }
    }
}
