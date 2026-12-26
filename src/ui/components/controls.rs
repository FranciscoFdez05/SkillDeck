//! Botones, opciones y grupos con el aspecto de los programas de Windows.

use std::sync::Arc;

use eframe::egui::style::WidgetVisuals;
use eframe::egui::text::{LayoutJob, TextWrapping};
use eframe::egui::{
    Color32, ComboBox, CornerRadius, FontId, Frame, Galley, Margin, Painter, Rect, Response, RichText, Role,
    Sense, Shape, Stroke, StrokeKind, TextWrapMode, Ui, WidgetInfo, pos2, vec2,
};

use super::icons::{self, Icon};
use crate::ui::theme::{Palette, TEXT_SIZE, bold, regular};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ButtonStyle {
    /// La acción principal, con el color de acento.
    Primary,
    Outline,
    Danger,
}

const BUTTON_HEIGHT: f32 = 28.0;
const MIN_BUTTON_WIDTH: f32 = 78.0;

pub fn button(ui: &mut Ui, palette: &Palette, label: &str, style: ButtonStyle) -> Response {
    let primary = style == ButtonStyle::Primary;
    let textColor = match style {
        ButtonStyle::Primary => palette.accentText,
        ButtonStyle::Outline => palette.text,
        ButtonStyle::Danger => palette.danger,
    };
    let galley = ui.painter().layout_no_wrap(label.to_owned(), regular(TEXT_SIZE), textColor);
    let width = (galley.size().x + 24.0).max(MIN_BUTTON_WIDTH);
    let (rect, response) = ui.allocate_exact_size(vec2(width, BUTTON_HEIGHT), Sense::click());
    let enabled = ui.is_enabled();
    response.widget_info(|| WidgetInfo::labeled(Role::Button, enabled, label));
    let active = response.hovered() || response.has_focus() || response.is_pointer_button_down_on();
    let edge = if primary || active { palette.accent } else { palette.outline };
    let fill = match (primary, response.hovered()) {
        (true, false) => palette.accent,
        (true, true) => palette.accent.gamma_multiply(0.88),
        (false, true) => palette.hover,
        (false, false) => palette.button,
    };
    ui.painter().rect(rect, CornerRadius::same(4), fill, Stroke::new(1.0, edge), StrokeKind::Inside);
    if response.has_focus() {
        let ring = Stroke::new(1.0, if primary { palette.accentText } else { palette.accent });
        ui.painter().rect_stroke(rect.shrink(2.0), CornerRadius::same(3), ring, StrokeKind::Inside);
    }
    ui.painter().galley(rect.center() - galley.size() / 2.0, galley, textColor);
    response
}

/// Botón plano con icono de la barra de herramientas.
pub fn toolButton(ui: &mut Ui, palette: &Palette, icon: Icon, label: &str, enabled: bool) -> Response {
    ui.add_enabled_ui(enabled, |ui| {
        let galley = ui.painter().layout_no_wrap(label.to_owned(), regular(TEXT_SIZE), palette.text);
        let size = vec2(galley.size().x + 38.0, BUTTON_HEIGHT);
        let (rect, response) = ui.allocate_exact_size(size, Sense::click());
        response.widget_info(|| WidgetInfo::labeled(Role::Button, enabled, label));
        if response.hovered() || response.has_focus() {
            let edge = if response.has_focus() { palette.accent } else { Color32::TRANSPARENT };
            let edge = Stroke::new(1.0, edge);
            ui.painter().rect(rect, CornerRadius::same(4), palette.hover, edge, StrokeKind::Inside);
        }
        let color = if icon == Icon::Add { palette.accent } else { palette.textMuted };
        icons::paint(ui.painter(), pos2(rect.left() + 16.0, rect.center().y), icon, 15.0, color);
        ui.painter().galley(
            pos2(rect.left() + 29.0, rect.center().y - galley.size().y / 2.0),
            galley,
            palette.text,
        );
        response
    })
    .inner
}

/// Botón de opción: círculo y texto.
pub fn radio(ui: &mut Ui, palette: &Palette, label: &str, selected: bool) -> Response {
    let galley = ui.painter().layout_no_wrap(label.to_owned(), regular(TEXT_SIZE), palette.text);
    let (rect, response) =
        ui.allocate_exact_size(vec2(galley.size().x + 28.0, BUTTON_HEIGHT), Sense::click());
    let enabled = ui.is_enabled();
    response.widget_info(|| WidgetInfo::selected(Role::RadioButton, enabled, selected, label));
    let active = response.hovered() || response.has_focus();
    let center = pos2(rect.left() + 9.0, rect.center().y);
    if selected {
        ui.painter().circle_filled(center, 6.5, palette.accent);
        ui.painter().circle_filled(center, 3.0, palette.field);
    } else {
        let edge = if active { palette.accent } else { palette.textMuted };
        ui.painter().circle(center, 6.0, palette.field, Stroke::new(1.0, edge));
    }
    if response.has_focus() {
        ui.painter().rect_stroke(
            rect,
            CornerRadius::same(2),
            Stroke::new(1.0, palette.accent),
            StrokeKind::Inside,
        );
    }
    ui.painter().galley(
        pos2(rect.left() + 21.0, rect.center().y - galley.size().y / 2.0),
        galley,
        palette.text,
    );
    response
}

/// Opciones unidas en una sola pieza; devuelve la que se acaba de pulsar.
pub fn segmented<T: PartialEq + Copy>(
    ui: &mut Ui,
    palette: &Palette,
    options: &[(T, &str)],
    current: T,
    width: f32,
) -> Option<T> {
    let mut chosen = None;
    let (rect, _) = ui.allocate_exact_size(vec2(width, BUTTON_HEIGHT), Sense::hover());
    let edge = Stroke::new(1.0, palette.outline);
    ui.painter().rect(rect, CornerRadius::same(5), palette.background, edge, StrokeKind::Inside);
    let step = width / options.len() as f32;
    for (index, &(value, label)) in options.iter().enumerate() {
        let start = pos2(rect.left() + step * index as f32, rect.top());
        let part = Rect::from_min_size(start, vec2(step, BUTTON_HEIGHT));
        let response = ui.interact(part, ui.scope_id().with(("segment", label)), Sense::click());
        let (enabled, selected) = (ui.is_enabled(), value == current);
        response.widget_info(|| WidgetInfo::selected(Role::RadioButton, enabled, selected, label));
        let active = response.hovered() || response.has_focus();
        if selected || active {
            let fill = if selected { palette.selection } else { palette.hover };
            let lit = selected || response.has_focus();
            let edge = Stroke::new(1.0, if lit { palette.accent } else { Color32::TRANSPARENT });
            ui.painter().rect(part.shrink(2.0), CornerRadius::same(4), fill, edge, StrokeKind::Inside);
        }
        let color = if selected || active { palette.text } else { palette.textMuted };
        let galley = ui.painter().layout_no_wrap(label.to_owned(), regular(TEXT_SIZE), color);
        ui.painter().galley(part.center() - galley.size() / 2.0, galley, color);
        if response.clicked() {
            chosen = Some(value);
        }
    }
    chosen
}

/// Pestaña o etiqueta que queda marcada.
pub fn tab(ui: &mut Ui, palette: &Palette, label: &str, selected: bool) -> Response {
    let galley = ui.painter().layout_no_wrap(label.to_owned(), regular(TEXT_SIZE), palette.text);
    let (rect, response) =
        ui.allocate_exact_size(vec2(galley.size().x + 20.0, BUTTON_HEIGHT - 1.0), Sense::click());
    let enabled = ui.is_enabled();
    response.widget_info(|| WidgetInfo::selected(Role::RadioButton, enabled, selected, label));
    let active = selected || response.hovered() || response.has_focus();
    let fill = match (selected, active) {
        (true, _) => palette.selection,
        (false, true) => palette.hover,
        (false, false) => palette.button,
    };
    let edge = if active { palette.accent } else { palette.outline };
    ui.painter().rect(rect, CornerRadius::same(3), fill, Stroke::new(1.0, edge), StrokeKind::Inside);
    ui.painter().galley(rect.center() - galley.size() / 2.0, galley, palette.text);
    response
}

/// Texto que se corta con puntos suspensivos al llegar al ancho.
pub fn clippedText(painter: &Painter, text: &str, font: FontId, color: Color32, width: f32) -> Arc<Galley> {
    let mut job = LayoutJob::simple_singleline(text.to_owned(), font, color);
    job.wrap =
        TextWrapping { max_width: width, max_rows: 1, break_anywhere: true, ..TextWrapping::default() };
    painter.layout_job(job)
}

/// Medidas comunes de los menús emergentes. `minWidth` no incluye el margen.
pub fn compactMenu(ui: &mut Ui, minWidth: f32) {
    ui.set_min_width(minWidth);
    let spacing = ui.spacing_mut();
    spacing.item_spacing.y = 0.0;
    spacing.button_padding = vec2(8.0, 2.0);
    spacing.interact_size.y = 23.0;
}

/// Flecha fina de los desplegables.
pub fn chevron(ui: &Ui, rect: Rect, visuals: &WidgetVisuals, _open: bool) {
    let center = rect.center();
    let points = vec![center + vec2(-4.0, -2.0), center + vec2(0.0, 2.0), center + vec2(4.0, -2.0)];
    ui.painter().add(Shape::line(points, Stroke::new(1.0, visuals.fg_stroke.color)));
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
        .icon(chevron)
        .selected_text(current)
        .show_ui(ui, |ui| {
            compactMenu(ui, 130.0);
            ui.style_mut().wrap_mode = Some(TextWrapMode::Extend);
            for &option in options {
                ui.selectable_value(value, option, label(option));
            }
        })
        .response;
    response.widget_info(|| WidgetInfo::labeled(Role::ComboBox, true, format!("{name}: {current}")));
}

/// Sección con el título encima de su recuadro.
pub fn groupBox<R>(ui: &mut Ui, palette: &Palette, title: &str, content: impl FnOnce(&mut Ui) -> R) -> R {
    ui.add_space(4.0);
    ui.label(RichText::new(title).font(strongFont()));
    Frame::new()
        .fill(palette.field)
        .stroke(Stroke::new(1.0, palette.line))
        .corner_radius(6)
        .inner_margin(Margin::same(12))
        .show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            content(ui)
        })
        .inner
}

/// Negrita del mismo tamaño que el texto normal.
pub fn strongFont() -> FontId {
    bold(TEXT_SIZE)
}
