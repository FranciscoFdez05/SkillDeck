//! Tarjeta de la galería: vista previa arriba, datos y acciones abajo.

use eframe::egui::{
    CornerRadius, Rect, Role, Sense, Stroke, StrokeKind, Ui, UiBuilder, WidgetInfo, pos2, vec2,
};

use super::controls::{BUTTON_HEIGHT, ButtonStyle, buttonAt, buttonWidth, clippedText};
use crate::core::skill::Skill;
use crate::core::skill::precedence::Conflict;
use crate::core::storage::files::displayPath;
use crate::ui::context::ViewContext;
use crate::ui::i18n::{formatDate, originLabel};
use crate::ui::theme::{bold, coverColor, regular};

mod badges;
mod menu;
mod preview;

use preview::{paintIcon, paintPreview};

const PADDING: f32 = 24.0;
const DETAILS_HEIGHT: f32 = 222.0;
const RADIUS: u8 = 18;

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
    Delete,
    ShowConflicts,
}

pub fn cardHeight(width: f32) -> f32 {
    coverHeight(width) + DETAILS_HEIGHT
}

fn coverHeight(width: f32) -> f32 {
    (width * 0.46).clamp(190.0, 330.0)
}

pub fn show(
    ui: &mut Ui,
    rect: Rect,
    skill: &Skill,
    conflicts: &[Conflict],
    selected: bool,
    context: &ViewContext<'_>,
) -> Option<CardAction> {
    // Un hijo suelto no mueve el cursor de la cuadrícula, que ya reservó el hueco.
    let mut child = ui.new_child(UiBuilder::new().id_salt(&skill.file).max_rect(rect));
    draw(&mut child, rect, skill, conflicts, selected, context)
}

fn draw(
    ui: &mut Ui,
    rect: Rect,
    skill: &Skill,
    conflicts: &[Conflict],
    selected: bool,
    context: &ViewContext<'_>,
) -> Option<CardAction> {
    let ViewContext { palette, texts, language, home } = *context;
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
    painter.rect_filled(rect, CornerRadius::same(RADIUS), palette.card);
    if !skill.enabled {
        painter.set_opacity(0.55);
    }
    let cover = Rect::from_min_size(rect.min, vec2(rect.width(), coverHeight(rect.width())));
    let color = coverColor(&skill.key);
    painter.rect_filled(cover, CornerRadius { nw: RADIUS, ne: RADIUS, sw: 0, se: 0 }, color);
    paintPreview(&painter, cover, skill, color);

    let left = rect.left() + PADDING;
    let right = rect.right() - PADDING;
    let mut y = cover.bottom() + 20.0;

    // Icono, nombre y etiqueta con origen y fecha.
    let icon = Rect::from_min_size(pos2(left, y), vec2(36.0, 36.0));
    paintIcon(&painter, icon, &skill.name, color);
    let mut tag = originLabel(texts, &skill.origin);
    if let Some(modified) = skill.modified {
        tag = format!("{tag} · {}", formatDate(language, modified));
    }
    let tagGalley = clippedText(&painter, &tag, bold(13.0), palette.text, rect.width() * 0.45, 1);
    let tagRect = Rect::from_min_max(
        pos2(right - tagGalley.size().x - 22.0, icon.center().y - 14.0),
        pos2(right, icon.center().y + 14.0),
    );
    painter.rect_filled(tagRect, CornerRadius::same(14), palette.tag);
    painter.galley(tagRect.center() - tagGalley.size() / 2.0, tagGalley, palette.text);
    let titleLeft = icon.right() + 14.0;
    let title =
        clippedText(&painter, &skill.name, bold(22.0), palette.text, tagRect.left() - 12.0 - titleLeft, 1);
    painter.galley(pos2(titleLeft, icon.center().y - title.size().y / 2.0), title, palette.text);
    y = icon.bottom() + 12.0;

    let description = if skill.description.is_empty() { texts.noDescription } else { &skill.description };
    let galley = clippedText(&painter, description, regular(15.5), palette.text, right - left, 2);
    painter.galley(pos2(left, y), galley, palette.text);
    y += 48.0;

    let line = format!("{} · {}", skill.command, displayPath(skill.target(), home));
    let galley = clippedText(&painter, &line, regular(13.5), palette.textMuted, right - left, 1);
    painter.galley(pos2(left, y), galley, palette.textMuted);

    // Botones.
    let buttonsTop = rect.bottom() - 20.0 - BUTTON_HEIGHT;
    let editLabel = if skill.isReadOnly() { texts.view } else { texts.edit };
    let editRect =
        Rect::from_min_size(pos2(left, buttonsTop), vec2(buttonWidth(ui, editLabel), BUTTON_HEIGHT));
    if buttonAt(ui, palette, editRect, editLabel, ButtonStyle::Primary).clicked() {
        action = Some(CardAction::Edit);
    }
    let folderRect = Rect::from_min_size(
        pos2(editRect.right() + 10.0, buttonsTop),
        vec2(buttonWidth(ui, texts.openFolder), BUTTON_HEIGHT),
    );
    if buttonAt(ui, palette, folderRect, texts.openFolder, ButtonStyle::Outline).clicked() {
        action = Some(CardAction::OpenFolder);
    }
    let menuRect =
        Rect::from_min_max(pos2(right - BUTTON_HEIGHT, buttonsTop), pos2(right, buttonsTop + BUTTON_HEIGHT));
    action = menu::show(ui, menuRect, skill, context).or(action);
    action = badges::show(ui, cover, skill, conflicts, context).or(action);

    // El borde va al final para quedar por encima de la portada.
    let active = selected || response.has_focus() || ui.rect_contains_pointer(rect);
    let border = if active {
        Stroke::new(3.0, palette.cardBorderActive)
    } else {
        Stroke::new(1.0, palette.cardBorder)
    };
    ui.painter().rect_stroke(rect, CornerRadius::same(RADIUS), border, StrokeKind::Inside);
    action
}
