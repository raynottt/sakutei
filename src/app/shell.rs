use super::*;

impl eframe::App for SakuteiApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.poll_release_results(ui.ctx());
        self.poll_operation_messages(ui.ctx());
        handle_window_resize(ui);
        let screen_width = ui.max_rect().width();
        let context = ui.ctx().clone();

        let show_navigation = screen_width >= 1024.0 || self.navigation_expanded;
        let show_inspector = screen_width >= 1160.0 || self.inspector_expanded;

        let prism = PrismTheme::from_ctx(ui.ctx());
        paint_prism_backdrop_ui(ui, ui.max_rect(), &prism, ui.input(|i| i.time) as f32, 1.0);
        self.draw_header(ui, &context, screen_width);
        self.draw_status_bar(ui);

        if show_navigation {
            self.draw_navigation(ui, screen_width);
        }
        if show_inspector {
            self.draw_inspector(ui, screen_width);
        }

        self.draw_workspace(ui);
        self.draw_add_item_dialog(&context);
        self.draw_selection_review_dialog(&context);

        if !self.tokens().is_dark {
            ui.painter().rect_stroke(
                ui.max_rect().shrink(0.5),
                egui::CornerRadius::same(4),
                Stroke::new(0.8, glass_color(self.tokens().border_subtle, 82)),
                egui::StrokeKind::Inside,
            );
        }
    }
}

pub(super) fn section_nav_item(
    ui: &mut egui::Ui,
    label: &str,
    glyph: &str,
    selected: bool,
    tokens: ThemeTokens,
) -> egui::Response {
    let (rect, response) =
        ui.allocate_exact_size(egui::vec2(ui.available_width(), 43.0), egui::Sense::click());
    let painter = ui.painter();

    if selected {
        painter.rect_filled(
            rect.shrink(0.5),
            egui::CornerRadius::same(12),
            glass_color(tokens.accent, if tokens.is_dark { 58 } else { 30 }),
        );
        painter.rect_stroke(
            rect.shrink(0.5),
            egui::CornerRadius::same(12),
            Stroke::new(
                0.8,
                glass_color(tokens.focus_ring, if tokens.is_dark { 96 } else { 82 }),
            ),
            egui::StrokeKind::Inside,
        );
        painter.rect_filled(
            egui::Rect::from_min_size(
                egui::pos2(rect.left() + 1.0, rect.top() + 10.0),
                egui::vec2(2.5, rect.height() - 20.0),
            ),
            egui::CornerRadius::same(2),
            tokens.accent.to_color32(),
        );
    }

    let icon_center = egui::pos2(rect.left() + 23.0, rect.center().y);
    painter.circle_filled(
        icon_center,
        12.0,
        glass_color(
            tokens.accent,
            if selected {
                if tokens.is_dark { 72 } else { 55 }
            } else if tokens.is_dark {
                30
            } else {
                20
            },
        ),
    );
    painter.text(
        icon_center,
        egui::Align2::CENTER_CENTER,
        glyph,
        egui::FontId::proportional(14.0),
        if selected {
            tokens.text_primary.to_color32()
        } else {
            tokens.text_muted.to_color32()
        },
    );
    painter.text(
        egui::pos2(rect.left() + 45.0, rect.center().y),
        egui::Align2::LEFT_CENTER,
        label,
        egui::FontId::proportional(12.5),
        if selected {
            tokens.text_primary.to_color32()
        } else {
            tokens.text_secondary.to_color32()
        },
    );
    response
}

pub(super) fn inspector_meta_row(ui: &mut egui::Ui, label: &str, value: &str, tokens: ThemeTokens) {
    ui.horizontal(|ui| {
        ui.label(
            egui::RichText::new(label)
                .size(10.0)
                .color(tokens.text_muted.to_color32()),
        );
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.label(
                egui::RichText::new(value)
                    .size(10.5)
                    .color(tokens.text_secondary.to_color32()),
            );
        });
    });
    ui.add_space(5.0);
    ui.separator();
    ui.add_space(7.0);
}

pub(super) enum WindowControl {
    Minimize,
    Maximize,
    Close,
}

pub(super) fn window_control_button(
    ui: &mut egui::Ui,
    control: WindowControl,
    maximized: bool,
    tokens: ThemeTokens,
) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(egui::vec2(38.0, 34.0), egui::Sense::click());
    let painter = ui.painter();
    let is_close = matches!(control, WindowControl::Close);
    let hovered = response.hovered() || response.is_pointer_button_down_on();

    if hovered {
        let fill = if is_close {
            glass_color(
                tokens.error,
                if response.is_pointer_button_down_on() {
                    90
                } else {
                    60
                },
            )
        } else {
            glass_color(
                tokens.accent,
                if response.is_pointer_button_down_on() {
                    72
                } else {
                    42
                },
            )
        };
        painter.rect_filled(rect.shrink(1.0), egui::CornerRadius::same(7), fill);
    }

    let icon_color = if is_close && hovered {
        tokens.error.to_color32()
    } else {
        tokens.text_secondary.to_color32()
    };
    let icon_stroke = Stroke::new(1.2, icon_color);
    let center = rect.center();

    match control {
        WindowControl::Minimize => {
            painter.line_segment(
                [
                    center + egui::vec2(-5.0, 4.0),
                    center + egui::vec2(5.0, 4.0),
                ],
                icon_stroke,
            );
        }
        WindowControl::Maximize if maximized => {
            let back =
                egui::Rect::from_center_size(center + egui::vec2(1.5, -1.5), egui::vec2(9.0, 8.0));
            let front =
                egui::Rect::from_center_size(center + egui::vec2(-1.5, 1.5), egui::vec2(9.0, 8.0));
            painter.rect_stroke(
                back,
                egui::CornerRadius::same(1),
                icon_stroke,
                egui::StrokeKind::Inside,
            );
            painter.rect_stroke(
                front,
                egui::CornerRadius::same(1),
                icon_stroke,
                egui::StrokeKind::Inside,
            );
        }
        WindowControl::Maximize => {
            let icon_rect = egui::Rect::from_center_size(center, egui::vec2(10.0, 10.0));
            painter.rect_stroke(
                icon_rect,
                egui::CornerRadius::same(1),
                icon_stroke,
                egui::StrokeKind::Inside,
            );
        }
        WindowControl::Close => {
            painter.line_segment(
                [
                    center + egui::vec2(-4.5, -4.5),
                    center + egui::vec2(4.5, 4.5),
                ],
                icon_stroke,
            );
            painter.line_segment(
                [
                    center + egui::vec2(4.5, -4.5),
                    center + egui::vec2(-4.5, 4.5),
                ],
                icon_stroke,
            );
        }
    }

    let hint = match control {
        WindowControl::Minimize => "Minimize",
        WindowControl::Maximize if maximized => "Restore",
        WindowControl::Maximize => "Maximize",
        WindowControl::Close => "Close",
    };
    response.on_hover_text(hint)
}

fn handle_window_resize(ui: &mut egui::Ui) {
    let rect = ui.max_rect();
    let edge = 6.0;
    let corner = 12.0;
    let left = rect.left();
    let right = rect.right();
    let top = rect.top();
    let bottom = rect.bottom();

    let handles = [
        (
            egui::Rect::from_min_max(
                egui::pos2(left, top),
                egui::pos2(left + corner, top + corner),
            ),
            egui::ResizeDirection::NorthWest,
        ),
        (
            egui::Rect::from_min_max(
                egui::pos2(left + corner, top),
                egui::pos2(right - corner, top + edge),
            ),
            egui::ResizeDirection::North,
        ),
        (
            egui::Rect::from_min_max(
                egui::pos2(right - corner, top),
                egui::pos2(right, top + corner),
            ),
            egui::ResizeDirection::NorthEast,
        ),
        (
            egui::Rect::from_min_max(
                egui::pos2(right - edge, top + corner),
                egui::pos2(right, bottom - corner),
            ),
            egui::ResizeDirection::East,
        ),
        (
            egui::Rect::from_min_max(
                egui::pos2(right - corner, bottom - corner),
                egui::pos2(right, bottom),
            ),
            egui::ResizeDirection::SouthEast,
        ),
        (
            egui::Rect::from_min_max(
                egui::pos2(left + corner, bottom - edge),
                egui::pos2(right - corner, bottom),
            ),
            egui::ResizeDirection::South,
        ),
        (
            egui::Rect::from_min_max(
                egui::pos2(left, bottom - corner),
                egui::pos2(left + corner, bottom),
            ),
            egui::ResizeDirection::SouthWest,
        ),
        (
            egui::Rect::from_min_max(
                egui::pos2(left, top + corner),
                egui::pos2(left + edge, bottom - corner),
            ),
            egui::ResizeDirection::West,
        ),
    ];

    for (index, (handle, direction)) in handles.into_iter().enumerate() {
        let response = ui.interact(
            handle,
            ui.scope_id().with(("sakutei-window-resize", index)),
            egui::Sense::drag(),
        );
        if response.drag_started() {
            ui.ctx()
                .send_viewport_cmd(egui::ViewportCommand::BeginResize(direction));
        }
    }
}
