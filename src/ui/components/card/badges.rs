//! Avisos sobre la portada de la tarjeta.

use eframe::egui::{
    Color32, CornerRadius, Rect, Role, Sense, Stroke, StrokeKind, Ui, WidgetInfo, pos2, vec2,
};

use super::CardAction;
use crate::core::skill::Skill;
use crate::core::skill::precedence::Conflict;
use crate::ui::context::ViewContext;
use crate::ui::theme::bold;

pub(super) fn show(
    ui: &mut Ui,
    cover: Rect,
    skill: &Skill,
    conflicts: &[Conflict],
    context: &ViewContext<'_>,
) -> Option<CardAction> {
    let texts = context.texts;
    let mut items: Vec<(&str, Option<&str>)> = Vec::new();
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
    let mut action = None;
    let mut x = cover.left() + 14.0;
    for (label, help) in items {
        let galley = ui.painter().layout_no_wrap(label.to_owned(), bold(13.0), Color32::WHITE);
        let rect = Rect::from_min_size(pos2(x, cover.bottom() - 38.0), vec2(galley.size().x + 20.0, 26.0));
        x = rect.right() + 8.0;
        let clickable = label == texts.repeatedName;
        let sense = if clickable { Sense::click() } else { Sense::hover() };
        let mut response = ui.interact(rect, ui.scope_id().with(label), sense);
        let edge = if clickable && (response.hovered() || response.has_focus()) {
            Color32::WHITE
        } else {
            Color32::from_white_alpha(70)
        };
        ui.painter().rect(
            rect,
            CornerRadius::same(13),
            Color32::from_rgb(0x2A, 0x14, 0x32),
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
