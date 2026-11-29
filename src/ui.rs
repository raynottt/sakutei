use std::{cell::RefCell, collections::HashMap, sync::Arc};

use eframe::egui;

use crate::theme::{Rgb, ThemeTokens};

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
    ui.label(cached_text(text, 9.5, color, true));
}

pub fn section_title(ui: &mut egui::Ui, text: &'static str, color: Rgb) {
    ui.label(cached_text(text, 15.0, color, true));
}

pub fn body_text(ui: &mut egui::Ui, text: &'static str, color: Rgb) {
    ui.label(cached_text(text, 12.0, color, false));
}

pub fn muted_text(ui: &mut egui::Ui, text: &'static str, color: Rgb) {
    ui.label(cached_text(text, 10.5, color, false));
}

pub fn glass_color(color: Rgb, alpha: u8) -> egui::Color32 {
    let color = color.to_color32();
    egui::Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), alpha)
}

pub fn paint_ambient_backdrop(ui: &mut egui::Ui, tokens: ThemeTokens) {
    let rect = ui.max_rect();
    let painter = ui.painter();
    painter.rect_filled(
        rect,
        egui::CornerRadius::ZERO,
        tokens.background.to_color32(),
    );

    let first_glow = egui::pos2(
        rect.left() + rect.width() * 0.20,
        rect.top() + rect.height() * 0.40,
    );
    let second_glow = egui::pos2(
        rect.right() - rect.width() * 0.16,
        rect.bottom() - rect.height() * 0.16,
    );

    for (radius, alpha) in [
        (250.0, 2),
        (205.0, 3),
        (160.0, 4),
        (118.0, 5),
        (78.0, 7),
        (42.0, 9),
    ] {
        painter.circle_filled(first_glow, radius, glass_color(tokens.accent, alpha));
    }
    for (radius, alpha) in [(210.0, 2), (168.0, 3), (126.0, 4), (88.0, 5), (52.0, 7)] {
        painter.circle_filled(second_glow, radius, glass_color(tokens.accent_hover, alpha));
    }

    let grid_color = glass_color(tokens.text_primary, 5);
    let mut x = rect.left() + 72.0;
    while x < rect.right() {
        painter.line_segment(
            [egui::pos2(x, rect.top()), egui::pos2(x, rect.bottom())],
            egui::Stroke::new(1.0, grid_color),
        );
        x += 72.0;
    }
    let mut y = rect.top() + 72.0;
    while y < rect.bottom() {
        painter.line_segment(
            [egui::pos2(rect.left(), y), egui::pos2(rect.right(), y)],
            egui::Stroke::new(1.0, grid_color),
        );
        y += 72.0;
    }
}

pub fn glass_panel_frame(tokens: ThemeTokens, padding: egui::Margin, fill: Rgb) -> egui::Frame {
    egui::Frame::new()
        .fill(glass_color(fill, 220))
        .stroke(egui::Stroke::new(
            1.0,
            glass_color(tokens.border_strong, 92),
        ))
        .corner_radius(egui::CornerRadius::same(14))
        .inner_margin(padding)
        .shadow(egui::epaint::Shadow {
            offset: [0, 8],
            blur: 22,
            spread: 0,
            color: egui::Color32::from_rgba_unmultiplied(0, 0, 0, 76),
        })
}

pub fn card_frame(tokens: ThemeTokens, padding: i8, fill: Rgb) -> egui::Frame {
    glass_panel_frame(tokens, egui::Margin::same(padding), fill)
}

pub fn styled_button(
    ui: &mut egui::Ui,
    label: &'static str,
    kind: ButtonKind,
    tokens: ThemeTokens,
) -> egui::Response {
    let (background, hovered, pressed, foreground, border) = match kind {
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
        widgets.inactive.bg_stroke = egui::Stroke::new(1.0, border.to_color32());
        widgets.inactive.fg_stroke = egui::Stroke::new(1.0, foreground.to_color32());
        widgets.hovered.bg_fill = hovered.to_color32();
        widgets.hovered.bg_stroke = egui::Stroke::new(1.0, tokens.focus_ring.to_color32());
        widgets.hovered.fg_stroke = egui::Stroke::new(1.0, foreground.to_color32());
        widgets.active.bg_fill = pressed.to_color32();
        widgets.active.bg_stroke = egui::Stroke::new(1.0, tokens.focus_ring.to_color32());
        widgets.active.fg_stroke = egui::Stroke::new(1.0, foreground.to_color32());
        widgets.noninteractive.bg_fill = tokens.disabled.to_color32();
        widgets.noninteractive.fg_stroke =
            egui::Stroke::new(1.0, tokens.text_disabled.to_color32());

        let button = egui::Button::new(cached_text(label, 11.5, foreground, true))
            .corner_radius(egui::CornerRadius::same(6))
            .min_size(egui::vec2(74.0, 30.0));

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
    let fill = if active {
        tokens.selection
    } else {
        tokens.background
    };
    let text = if active {
        tokens.text_primary
    } else {
        tokens.text_secondary
    };
    let border = if active {
        tokens.accent
    } else {
        tokens.border_subtle
    };

    ui.add(
        egui::Button::new(cached_text(label, 11.5, text, true))
            .fill(fill.to_color32())
            .stroke(egui::Stroke::new(
                if active { 1.0 } else { 0.0 },
                border.to_color32(),
            ))
            .corner_radius(egui::CornerRadius::same(6))
            .min_size(egui::vec2(ui.available_width(), 30.0)),
    )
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
        .corner_radius(egui::CornerRadius::same(5))
        .inner_margin(egui::Margin::symmetric(8, 4))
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
