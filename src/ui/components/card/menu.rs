//! Menú con el resto de acciones de la tarjeta.

use eframe::egui::{
    Button, Color32, CornerRadius, Popup, Rect, Role, Sense, Stroke, StrokeKind, Ui, WidgetInfo, vec2,
};

use super::CardAction;
use crate::core::skill::Skill;
use crate::ui::context::ViewContext;

pub(super) fn show(ui: &mut Ui, rect: Rect, skill: &Skill, context: &ViewContext<'_>) -> Option<CardAction> {
    let ViewContext { palette, texts, .. } = *context;
    let response =
        ui.interact(rect, ui.scope_id().with("menu"), Sense::click()).on_hover_text(texts.moreActions);
    response.widget_info(|| {
        WidgetInfo::labeled(Role::Button, true, format!("{}: {}", texts.moreActions, skill.command))
    });
    let fill = if response.hovered() { palette.tag } else { Color32::TRANSPARENT };
    let edge = if response.has_focus() { palette.cardBorderActive } else { palette.outline };
    ui.painter().rect(rect, CornerRadius::same(9), fill, Stroke::new(1.0, edge), StrokeKind::Inside);
    for offset in [-6.0, 0.0, 6.0] {
        ui.painter().circle_filled(rect.center() + vec2(offset, 0.0), 1.8, palette.text);
    }

    let mut action = None;
    Popup::menu(&response).show(|ui| {
        ui.set_min_width(180.0);
        let mut item = |ui: &mut Ui, enabled: bool, label: &str, value: CardAction| {
            if ui.add_enabled(enabled, Button::new(label)).clicked() {
                action = Some(value);
                ui.close();
            }
        };
        let writable = !skill.isReadOnly();
        let owned = writable && !skill.linked;
        item(ui, true, texts.copyCommand, CardAction::CopyCommand);
        item(ui, true, texts.copyTo, CardAction::Copy);
        item(ui, owned, texts.moveTo, CardAction::Move);
        item(ui, writable, texts.duplicate, CardAction::Duplicate);
        item(ui, owned, texts.rename, CardAction::Rename);
        let toggle = if skill.enabled { texts.disable } else { texts.enable };
        item(ui, writable, toggle, CardAction::Toggle);
        ui.separator();
        item(ui, owned, texts.delete, CardAction::Delete);
    });
    action
}
