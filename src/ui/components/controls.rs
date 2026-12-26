use std::sync::Arc;

use eframe::egui::text::{LayoutJob, TextWrapping};
use eframe::egui::{
    Button, Color32, ComboBox, CornerRadius, FontId, Galley, Painter, Pos2, Rect, Response, RichText, Role,
    Sense, Stroke, StrokeKind, TextWrapMode, Ui, WidgetInfo, vec2,
};

use crate::ui::theme::{Palette, bold, regular};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ButtonStyle {
    Primary,
    Outline,
    Danger,
}

pub const BUTTON_HEIGHT: f32 = 38.0;
const SMALL_BUTTON_HEIGHT: f32 = 30.0;
const CHIP_HEIGHT: f32 = 28.0;

fn buttonFont() -> FontId {
    bold(15.0)
}

fn smallButtonFont() -> FontId {
    bold(14.0)
}

fn buttonWidth(ui: &Ui, label: &str) -> f32 {
    ui.painter().layout_no_wrap(label.to_owned(), buttonFont(), Color32::WHITE).size().x + 34.0
}

/// Botón en un punto concreto, con el tamaño de letra y el alto indicados.
pub fn buttonAt(
    ui: &mut Ui,
    palette: &Palette,
    corner: Pos2,
    (fontSize, height): (f32, f32),
    label: &str,
    style: ButtonStyle,
) -> Response {
    let font = bold(fontSize);
    let textWidth = ui.painter().layout_no_wrap(label.to_owned(), font.clone(), Color32::WHITE).size().x;
    let rect = Rect::from_min_size(corner, vec2(textWidth + height * 0.8, height));
    let response = ui.interact(rect, ui.scope_id().with(("button", label)), Sense::click());
    paintButton(ui, palette, rect, &response, label, style, font);
    response
}

/// Botón en el flujo normal de la interfaz.
pub fn button(ui: &mut Ui, palette: &Palette, label: &str, style: ButtonStyle) -> Response {
    let size = vec2(buttonWidth(ui, label), BUTTON_HEIGHT);
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());
    paintButton(ui, palette, rect, &response, label, style, buttonFont());
    response
}

/// Botón más bajo, para los diálogos.
pub fn smallButton(ui: &mut Ui, palette: &Palette, label: &str, style: ButtonStyle) -> Response {
    let width = ui.painter().layout_no_wrap(label.to_owned(), smallButtonFont(), Color32::WHITE).size().x;
    let (rect, response) = ui.allocate_exact_size(vec2(width + 26.0, SMALL_BUTTON_HEIGHT), Sense::click());
    paintButton(ui, palette, rect, &response, label, style, smallButtonFont());
    response
}

fn paintButton(
    ui: &Ui,
    palette: &Palette,
    rect: Rect,
    response: &Response,
    label: &str,
    style: ButtonStyle,
    font: FontId,
) {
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
    let galley = painter.layout_no_wrap(label.to_owned(), font, textColor);
    painter.galley(rect.center() - galley.size() / 2.0, galley, textColor);
}

/// Filtro con forma de píldora.
pub fn chip(ui: &mut Ui, palette: &Palette, label: &str, selected: bool) -> Response {
    let (fill, textColor) =
        if selected { (palette.primary, palette.primaryText) } else { (palette.tag, palette.text) };
    let galley = ui.painter().layout_no_wrap(label.to_owned(), bold(13.5), textColor);
    let (rect, response) = ui.allocate_exact_size(vec2(galley.size().x + 24.0, CHIP_HEIGHT), Sense::click());
    let enabled = ui.is_enabled();
    response.widget_info(|| WidgetInfo::selected(Role::RadioButton, enabled, selected, label));
    let stroke = if response.hovered() || response.has_focus() {
        Stroke::new(1.5, palette.cardBorderActive)
    } else {
        Stroke::NONE
    };
    ui.painter().rect(rect, CornerRadius::same(14), fill, stroke, StrokeKind::Inside);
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

/// Medidas comunes de los menús emergentes. `minWidth` no incluye el margen.
pub fn compactMenu(ui: &mut Ui, minWidth: f32) {
    ui.set_min_width(minWidth);
    let spacing = ui.spacing_mut();
    spacing.item_spacing.y = 1.0;
    spacing.button_padding = vec2(9.0, 3.0);
    spacing.interact_size.y = 27.0;
}

/// Fila de un menú emergente.
pub fn menuItem(ui: &mut Ui, enabled: bool, label: &str, color: Color32) -> Response {
    let text = RichText::new(label).font(regular(14.0)).color(color);
    ui.add_enabled(enabled, Button::new(text).corner_radius(6))
}

/// Desplegable con forma de píldora y nombre para los lectores de pantalla.
pub fn dropdown<T: PartialEq + Copy>(
    ui: &mut Ui,
    name: &str,
    value: &mut T,
    options: &[T],
    label: impl Fn(T) -> &'static str,
) {
    let current = label(*value);
    let previous = ui.style().clone();
    let style = ui.style_mut();
    style.spacing.button_padding = vec2(12.0, 3.0);
    style.spacing.interact_size.y = CHIP_HEIGHT;
    let widgets = &mut style.visuals.widgets;
    for state in [&mut widgets.inactive, &mut widgets.hovered, &mut widgets.active, &mut widgets.open] {
        state.corner_radius = CornerRadius::same(14);
        state.weak_bg_fill = Color32::TRANSPARENT;
    }
    let response = ComboBox::from_id_salt(name)
        .selected_text(RichText::new(current).font(bold(13.5)))
        .show_ui(ui, |ui| {
            ui.set_style(previous.clone());
            compactMenu(ui, 150.0);
            ui.style_mut().wrap_mode = Some(TextWrapMode::Extend);
            for &option in options {
                ui.selectable_value(value, option, RichText::new(label(option)).font(regular(14.0)));
            }
        })
        .response;
    ui.set_style(previous);
    response.widget_info(|| WidgetInfo::labeled(Role::ComboBox, true, format!("{name}: {current}")));
}
