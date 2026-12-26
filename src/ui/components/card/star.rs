//! Estrella de favorita, en la esquina de la portada.

use std::f32::consts::TAU;

use eframe::egui::{Color32, Pos2, Rect, Role, Sense, Shape, Stroke, Ui, Vec2, WidgetInfo, pos2, vec2};

use super::CardAction;
use super::preview::COVER_MARGIN;
use crate::core::skill::Skill;
use crate::ui::context::ViewContext;

pub(super) fn show(
    ui: &mut Ui,
    cover: Rect,
    scale: f32,
    favorite: bool,
    skill: &Skill,
    context: &ViewContext<'_>,
) -> Option<CardAction> {
    let texts = context.texts;
    let middle = COVER_MARGIN * scale / 2.0;
    let center = pos2(cover.right() - middle, cover.top() + middle);
    let rect = Rect::from_center_size(center, Vec2::splat(30.0 * scale));
    let help = if favorite { texts.removeFavorite } else { texts.addFavorite };
    let response = ui.interact(rect, ui.scope_id().with("star"), Sense::click()).on_hover_text(help);
    response.widget_info(|| {
        WidgetInfo::selected(Role::CheckBox, true, favorite, format!("{}: {}", texts.favorite, skill.command))
    });
    let active = response.hovered() || response.has_focus();
    let color = if favorite { Color32::from_rgb(0xFF, 0xD2, 0x4A) } else { Color32::from_white_alpha(190) };
    let color = if active && !favorite { Color32::WHITE } else { color };
    let radius = if active { 11.5 } else { 10.0 } * scale;
    let points: Vec<Pos2> = (0..10)
        .map(|index| {
            let length = if index % 2 == 0 { radius } else { radius * 0.45 };
            let angle = TAU * (index as f32 / 10.0 - 0.25);
            center + vec2(angle.cos(), angle.sin()) * length
        })
        .collect();
    if favorite {
        // egui solo rellena bien figuras convexas: un triángulo por punta y el centro.
        for tip in (0..10).step_by(2) {
            let corners = vec![points[(tip + 9) % 10], points[tip], points[tip + 1]];
            ui.painter().add(Shape::convex_polygon(corners, color, Stroke::NONE));
        }
        let inner = points.iter().skip(1).step_by(2).copied().collect();
        ui.painter().add(Shape::convex_polygon(inner, color, Stroke::NONE));
    }
    ui.painter().add(Shape::closed_line(points, Stroke::new(1.6 * scale, color)));
    response.clicked().then_some(CardAction::Favorite)
}
