//! Avisos y etiquetas sobre la portada de la tarjeta.

use eframe::egui::{
    Color32, CornerRadius, Rect, Role, Sense, Stroke, StrokeKind, Ui, WidgetInfo, pos2, vec2,
};

use super::preview::COVER_MARGIN;
use super::{CardAction, CardData};
use crate::ui::components::controls::clippedText;
use crate::ui::context::ViewContext;
use crate::ui::theme::bold;

pub(super) fn show(
    ui: &mut Ui,
    cover: Rect,
    scale: f32,
    data: &CardData<'_>,
    context: &ViewContext<'_>,
) -> Option<CardAction> {
    let texts = context.texts;
    let CardData { skill, conflicts, mark, .. } = *data;
    let mut items: Vec<(&str, Option<&str>)> = Vec::new();
    let allTags = mark.tags.iter().map(String::as_str).collect::<Vec<_>>().join(", ");
    if !skill.enabled {
        items.push((texts.disabled, None));
    }
    if !conflicts.is_empty() {
        items.push((texts.repeatedName, None));
    }
    if skill.invalidFrontmatter {
        items.push((texts.invalidFrontmatter, Some(texts.invalidFrontmatterHelp)));
    }
    if skill.linked {
        items.push((texts.linked, Some(texts.linkedHelp)));
    }
    let notices = items.len();
    items.extend(mark.tags.iter().map(|tag| (tag.as_str(), Some(allTags.as_str()))));
    let mut action = None;
    // En la franja de color, para no tapar la ventana.
    let height = 27.0 * scale;
    let middle = cover.bottom() - COVER_MARGIN * scale / 2.0;
    let mut x = cover.left() + 30.0 * scale;
    for (index, (label, help)) in items.into_iter().enumerate() {
        // Lo que no cabe se corta; al pasar el ratón salen todas las etiquetas.
        let room = cover.right() - 50.0 * scale - x;
        if room < 24.0 {
            break;
        }
        let isTag = index >= notices;
        let galley = clippedText(ui.painter(), label, bold(14.0 * scale), Color32::WHITE, room, 1);
        let rect =
            Rect::from_min_size(pos2(x, middle - height / 2.0), vec2(galley.size().x + 20.0 * scale, height));
        x = rect.right() + 8.0;
        let clickable = !isTag && label == texts.repeatedName;
        let sense = if clickable { Sense::click() } else { Sense::hover() };
        let mut response = ui.interact(rect, ui.scope_id().with(("badge", index)), sense);
        let edge = if clickable && (response.hovered() || response.has_focus()) {
            Color32::WHITE
        } else {
            Color32::from_white_alpha(70)
        };
        ui.painter().rect(
            rect,
            CornerRadius::same((height / 2.0) as u8),
            if isTag { Color32::from_rgb(0x1F, 0x4E, 0x8C) } else { Color32::from_rgb(0x2A, 0x14, 0x32) },
            Stroke::new(1.0, edge),
            StrokeKind::Inside,
        );
        ui.painter().galley(rect.center() - galley.size() / 2.0, galley, Color32::WHITE);
        if let Some(help) = help {
            response = response.on_hover_text(help);
        }
        if clickable {
            response.widget_info(|| WidgetInfo::labeled(Role::Button, true, label));
            if response.clicked() {
                action = Some(CardAction::ShowConflicts);
            }
        }
    }
    action
}
