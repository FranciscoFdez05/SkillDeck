use std::sync::Arc;

use eframe::egui::text::{LayoutJob, TextWrapping};
use eframe::egui::{
    Color32, ComboBox, CornerRadius, FontId, Galley, Painter, Rect, Response, Role, Sense, Stroke,
    StrokeKind, Ui, WidgetInfo, vec2,
};

use crate::ui::theme::{Palette, bold};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ButtonStyle {
    Primary,
    Outline,
    Danger,
}

pub const BUTTON_HEIGHT: f32 = 38.0;

fn buttonFont() -> FontId {
    bold(15.0)
}

pub fn buttonWidth(ui: &Ui, label: &str) -> f32 {
    ui.painter().layout_no_wrap(label.to_owned(), buttonFont(), Color32::WHITE).size().x + 34.0
}

/// Botón en un rectángulo concreto.
pub fn buttonAt(ui: &mut Ui, palette: &Palette, rect: Rect, label: &str, style: ButtonStyle) -> Response {
    let id = ui.scope_id().with(("button", label));
    let response = ui.interact(rect, id, Sense::click());
    paintButton(ui, palette, rect, &response, label, style);
    response
}

/// Botón en el flujo normal de la interfaz.
pub fn button(ui: &mut Ui, palette: &Palette, label: &str, style: ButtonStyle) -> Response {
    let size = vec2(buttonWidth(ui, label), BUTTON_HEIGHT);
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());
    paintButton(ui, palette, rect, &response, label, style);
    response
}

fn paintButton(ui: &Ui, palette: &Palette, rect: Rect, response: &Response, label: &str, style: ButtonStyle) {
    let enabled = ui.is_enabled();
    response.widget_info(|| WidgetInfo::labeled(Role::Button, enabled, label));
    let (fill, textColor, stroke) = match style {
        ButtonStyle::Primary => (palette.primary, palette.primaryText, Stroke::NONE),
        ButtonStyle::Outline => (Color32::TRANSPARENT, palette.text, Stroke::new(1.0, palette.outline)),
        ButtonStyle::Danger => (Color32::TRANSPARENT, palette.danger, Stroke::new(1.0, palette.danger)),
    };
    let active = response.hovered() || response.is_pointer_button_down_on();
    let fill = match (style, active) {
        (ButtonStyle::Primary, true) => fill.lerp_to_gamma(palette.outline, 0.25),
        (_, true) => palette.tag,
        _ => fill,
    };
    let painter = ui.painter();
    painter.rect(rect, CornerRadius::same(9), fill, stroke, StrokeKind::Inside);
    if response.has_focus() {
        let ring = Stroke::new(2.0, palette.cardBorderActive);
        painter.rect_stroke(rect.expand(3.0), CornerRadius::same(11), ring, StrokeKind::Inside);
    }
    let galley = painter.layout_no_wrap(label.to_owned(), buttonFont(), textColor);
    painter.galley(rect.center() - galley.size() / 2.0, galley, textColor);
}

/// Filtro con forma de píldora.
pub fn chip(ui: &mut Ui, palette: &Palette, label: &str, selected: bool) -> Response {
    let (fill, textColor) =
        if selected { (palette.primary, palette.primaryText) } else { (palette.tag, palette.text) };
    let galley = ui.painter().layout_no_wrap(label.to_owned(), bold(14.0), textColor);
    let (rect, response) = ui.allocate_exact_size(vec2(galley.size().x + 26.0, 30.0), Sense::click());
    let enabled = ui.is_enabled();
    response.widget_info(|| WidgetInfo::selected(Role::RadioButton, enabled, selected, label));
    let stroke = if response.hovered() || response.has_focus() {
        Stroke::new(1.5, palette.cardBorderActive)
    } else {
        Stroke::NONE
    };
    ui.painter().rect(rect, CornerRadius::same(15), fill, stroke, StrokeKind::Inside);
    ui.painter().galley(rect.center() - galley.size() / 2.0, galley, textColor);
    response
}

/// Texto que se corta con puntos suspensivos al llegar a `rows` líneas.
pub fn clippedText(
    painter: &Painter,
    text: &str,
    font: FontId,
    color: Color32,
    width: f32,
    rows: usize,
) -> Arc<Galley> {
    let mut job = LayoutJob::simple(text.to_owned(), font, color, width);
    job.wrap = TextWrapping {
        max_width: width,
        max_rows: rows,
        break_anywhere: rows == 1,
        ..TextWrapping::default()
    };
    painter.layout_job(job)
}

/// Desplegable con nombre para los lectores de pantalla.
pub fn dropdown<T: PartialEq + Copy>(
    ui: &mut Ui,
    name: &str,
    value: &mut T,
    options: &[T],
    label: impl Fn(T) -> &'static str,
) {
    let current = label(*value);
    let response = ComboBox::from_id_salt(name)
        .selected_text(current)
        .show_ui(ui, |ui| {
            for &option in options {
                ui.selectable_value(value, option, label(option));
            }
        })
        .response;
    response.widget_info(|| WidgetInfo::labeled(Role::ComboBox, true, format!("{name}: {current}")));
}
