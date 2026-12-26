//! Tarjeta para elegir el tema, con una miniatura de la ventana en sus colores.

use eframe::egui::{
    CornerRadius, Painter, Rect, Response, Role, Sense, Stroke, StrokeKind, Ui, WidgetInfo, pos2, vec2,
};

use super::icons::{self, Icon};
use crate::core::storage::config::ThemeChoice;
use crate::ui::theme::{self, Palette, TEXT_SIZE, bold, regular};

const PREVIEW_HEIGHT: f32 = 74.0;
const LABEL_HEIGHT: f32 = 24.0;

pub fn themeCard(
    ui: &mut Ui,
    palette: &Palette,
    choice: ThemeChoice,
    label: &str,
    selected: bool,
    width: f32,
) -> Response {
    let (rect, response) = ui.allocate_exact_size(vec2(width, PREVIEW_HEIGHT + LABEL_HEIGHT), Sense::click());
    let enabled = ui.is_enabled();
    response.widget_info(|| WidgetInfo::selected(Role::RadioButton, enabled, selected, label));
    let active = response.hovered() || response.has_focus();
    let painter = ui.painter();
    let preview = Rect::from_min_size(rect.min, vec2(width, PREVIEW_HEIGHT));
    miniature(painter, preview.shrink(3.0), theme::palette(choice));
    let edge = match (selected, active) {
        (true, _) => Stroke::new(2.0, palette.accent),
        (false, true) => Stroke::new(1.0, palette.accent),
        (false, false) => Stroke::new(1.0, palette.outline),
    };
    painter.rect_stroke(preview, CornerRadius::same(7), edge, StrokeKind::Inside);
    if response.has_focus() {
        painter.rect_stroke(
            rect.expand(2.0),
            CornerRadius::same(8),
            Stroke::new(1.0, palette.accent),
            StrokeKind::Inside,
        );
    }
    if selected {
        let center = preview.right_bottom() - vec2(14.0, 14.0);
        painter.circle_filled(center, 8.0, palette.accent);
        icons::paint(painter, center, Icon::Check, 9.0, palette.accentText);
    }
    let (font, color) = if selected {
        (bold(TEXT_SIZE), palette.text)
    } else {
        (regular(TEXT_SIZE), if active { palette.text } else { palette.textMuted })
    };
    let galley = painter.layout_no_wrap(label.to_owned(), font, color);
    let center = pos2(rect.center().x, rect.bottom() - LABEL_HEIGHT / 2.0 + 1.0);
    painter.galley(center - galley.size() / 2.0, galley, color);
    response
}

/// La galería en pequeño: barra, lista con una fila elegida y panel de detalles.
fn miniature(painter: &Painter, rect: Rect, colors: &Palette) {
    let bar = |x: f32, y: f32, width: f32, color| {
        let line = Rect::from_min_size(rect.min + vec2(x, y), vec2(width, 3.0));
        painter.rect_filled(line, CornerRadius::same(1), color);
    };
    painter.rect_filled(rect, CornerRadius::same(4), colors.background);
    let top = Rect::from_min_size(rect.min, vec2(rect.width(), 13.0));
    painter.rect_filled(top, CornerRadius { nw: 4, ne: 4, sw: 0, se: 0 }, colors.bar);
    painter.hline(top.x_range(), top.bottom(), Stroke::new(1.0, colors.line));
    bar(6.0, 5.0, 14.0, colors.accent);
    bar(24.0, 5.0, 18.0, colors.textMuted);

    let split = (rect.width() * 0.56).round();
    let panel = |left: f32, right: f32| {
        let area =
            Rect::from_min_max(rect.min + vec2(left, 19.0), pos2(rect.left() + right, rect.bottom() - 6.0));
        let edge = Stroke::new(1.0, colors.line);
        painter.rect(area, CornerRadius::same(3), colors.field, edge, StrokeKind::Inside);
    };
    panel(6.0, split);
    panel(split + 5.0, rect.width() - 6.0);
    let chosen = Rect::from_min_size(rect.min + vec2(8.0, 21.0), vec2(split - 10.0, 11.0));
    painter.rect_filled(chosen, CornerRadius::same(2), colors.selection);
    bar(12.0, 25.0, split * 0.5, colors.text);
    bar(12.0, 37.0, split * 0.62, colors.textMuted);
    bar(12.0, 48.0, split * 0.42, colors.textMuted);
    bar(split + 10.0, 25.0, 20.0, colors.text);
    bar(split + 10.0, 33.0, 28.0, colors.textMuted);
}
