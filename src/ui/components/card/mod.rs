//! Tarjeta de la galería: vista previa arriba, datos y acciones abajo.

use eframe::egui::{
    CornerRadius, Rect, Role, Sense, Stroke, StrokeKind, Ui, UiBuilder, Vec2, WidgetInfo, pos2, vec2,
};

use super::controls::{ButtonStyle, buttonAt, clippedText};
use crate::core::skill::Skill;
use crate::core::skill::precedence::Conflict;
use crate::core::storage::files::displayPath;
use crate::core::storage::marks::Mark;
use crate::ui::context::ViewContext;
use crate::ui::i18n::{formatDate, originLabel};
use crate::ui::theme::{bold, coverColor, regular};

mod badges;
mod menu;
mod preview;
mod star;

use preview::{paintIcon, paintPreview};

/// Ancho con el que las medidas de la tarjeta se usan sin reducir.
const FULL_WIDTH: f32 = 580.0;
const DETAILS_HEIGHT: f32 = 224.0;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum CardAction {
    Select,
    Edit,
    OpenFolder,
    CopyCommand,
    Duplicate,
    Rename,
    Copy,
    Move,
    Toggle,
    Export,
    ShowUsage,
    Favorite,
    Tags,
    Delete,
    ShowConflicts,
}

pub struct CardData<'a> {
    pub skill: &'a Skill,
    pub conflicts: &'a [Conflict],
    pub mark: &'a Mark,
    /// Resumen de usos; vacío mientras se cargan.
    pub usage: &'a str,
    pub selected: bool,
}

/// Reduce la tarjeta entera al estrecharse, para que conserve las proporciones.
fn scaleFor(width: f32) -> f32 {
    (width / FULL_WIDTH).clamp(0.8, 1.0)
}

pub fn cardHeight(width: f32) -> f32 {
    coverHeight(width) + DETAILS_HEIGHT * scaleFor(width)
}

fn coverHeight(width: f32) -> f32 {
    (width * 0.72).min(424.0)
}

pub fn show(ui: &mut Ui, rect: Rect, data: &CardData<'_>, context: &ViewContext<'_>) -> Option<CardAction> {
    // Un hijo suelto no mueve el cursor de la cuadrícula, que ya reservó el hueco.
    let mut child = ui.new_child(UiBuilder::new().id_salt(&data.skill.file).max_rect(rect));
    draw(&mut child, rect, data, context)
}

fn draw(ui: &mut Ui, rect: Rect, data: &CardData<'_>, context: &ViewContext<'_>) -> Option<CardAction> {
    let ViewContext { palette, texts, language, home } = *context;
    let scale = scaleFor(rect.width());
    let radius = (20.0 * scale) as u8;
    let CardData { skill, mark, usage, selected, .. } = *data;
    let mut action = None;
    let response = ui.interact(rect, ui.scope_id().with("card"), Sense::click());
    response.widget_info(|| WidgetInfo::selected(Role::ListItem, true, selected, &skill.command));
    if response.clicked() {
        action = Some(CardAction::Select);
    }
    if response.double_clicked() {
        action = Some(CardAction::Edit);
    }

    let mut painter = ui.painter().clone();
    painter.rect_filled(rect, CornerRadius::same(radius), palette.card);
    if !skill.enabled {
        painter.set_opacity(0.55);
    }
    let cover = Rect::from_min_size(rect.min, vec2(rect.width(), coverHeight(rect.width())));
    let color = coverColor(&skill.key);
    painter.rect_filled(cover, CornerRadius { nw: radius, ne: radius, sw: 0, se: 0 }, color);
    paintPreview(&painter, cover, skill, color, scale);

    let left = rect.left() + 24.0 * scale;
    let right = rect.right() - 24.0 * scale;
    let mut y = cover.bottom() + 20.0 * scale;

    // Icono, nombre y fecha.
    let icon = Rect::from_min_size(pos2(left, y), Vec2::splat(40.0 * scale));
    paintIcon(&painter, icon, &skill.name, color);
    let mut titleRight = right;
    if let Some(modified) = skill.modified {
        let font = bold(14.0 * scale);
        let galley = painter.layout_no_wrap(formatDate(language, modified), font, palette.text);
        let size = vec2(galley.size().x + 22.0 * scale, 28.0 * scale);
        let tag = Rect::from_min_size(pos2(right - size.x, icon.center().y - size.y / 2.0), size);
        painter.rect_filled(tag, CornerRadius::same((size.y / 2.0) as u8), palette.tag);
        painter.galley(tag.center() - galley.size() / 2.0, galley, palette.text);
        titleRight = tag.left() - 10.0 * scale;
    }
    let titleLeft = icon.right() + 14.0 * scale;
    let title =
        clippedText(&painter, &skill.name, bold(22.0 * scale), palette.text, titleRight - titleLeft, 1);
    painter.galley(pos2(titleLeft, icon.center().y - title.size().y / 2.0), title, palette.text);
    y = icon.bottom() + 11.0 * scale;

    let description = if skill.description.is_empty() { texts.noDescription } else { &skill.description };
    let galley = clippedText(&painter, description, regular(17.0 * scale), palette.text, right - left, 2);
    let descriptionBottom = y + galley.size().y;
    painter.galley(pos2(left, y), galley, palette.text);

    // Datos cortos en una línea; la ruta completa sale al pasar el ratón.
    let mut facts = originLabel(texts, &skill.origin);
    if !usage.is_empty() {
        facts = format!("{facts} · {usage}");
    }
    let galley = clippedText(&painter, &facts, regular(15.0 * scale), palette.textMuted, right - left, 1);
    let factsRect = Rect::from_min_size(pos2(left, descriptionBottom + 7.0 * scale), galley.size());
    painter.galley(factsRect.min, galley, palette.textMuted);
    ui.interact(factsRect, ui.scope_id().with("facts"), Sense::hover())
        .on_hover_text(displayPath(skill.target(), home));

    // Botones.
    let height = 44.0 * scale;
    let size = (17.0 * scale, height);
    let top = rect.bottom() - 24.0 * scale - height;
    let editLabel = if skill.isReadOnly() { texts.view } else { texts.edit };
    let edit = buttonAt(ui, palette, pos2(left, top), size, editLabel, ButtonStyle::Primary);
    if edit.clicked() {
        action = Some(CardAction::Edit);
    }
    let corner = pos2(edit.rect.right() + 10.0 * scale, top);
    if buttonAt(ui, palette, corner, size, texts.openFolder, ButtonStyle::Outline).clicked() {
        action = Some(CardAction::OpenFolder);
    }
    let menuRect = Rect::from_min_size(pos2(right - height, top), Vec2::splat(height));
    action = menu::show(ui, menuRect, skill, mark.favorite, context).or(action);
    action = badges::show(ui, cover, scale, data, context).or(action);
    action = star::show(ui, cover, scale, mark.favorite, skill, context).or(action);

    // El borde va al final para quedar por encima de la portada.
    let active = selected || response.has_focus() || ui.rect_contains_pointer(rect);
    let border = if active {
        Stroke::new(3.0, palette.cardBorderActive)
    } else {
        Stroke::new(1.0, palette.cardBorder)
    };
    ui.painter().rect_stroke(rect, CornerRadius::same(radius), border, StrokeKind::Inside);
    action
}
