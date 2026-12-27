//! Lista de skills en columnas. Al pulsar una cabecera se ordena por ella.

use eframe::egui::{CornerRadius, Rect, Role, ScrollArea, Sense, Shape, Stroke, Ui, WidgetInfo, pos2, vec2};

use super::{Filters, GalleryAction, GalleryView, SkillAction};
use crate::core::storage::config::SortOrder;
use crate::ui::components::controls::{ButtonStyle, button, clippedText, compactMenu};
use crate::ui::components::icons::{self, Icon};
use crate::ui::context::ViewContext;
use crate::ui::i18n::{formatDate, originLabel, tokensText};
use crate::ui::theme::{TEXT_SIZE, bold, regular};

const ROW_HEIGHT: f32 = 28.0;
const HEADER_HEIGHT: f32 = 28.0;
const STAR_WIDTH: f32 = 30.0;
const ROUNDED: CornerRadius = CornerRadius::same(4);

/// Posición de algunas columnas.
const NAME: usize = 1;
/// Desde esta, son cifras y van a la derecha.
const USES: usize = 4;

/// Izquierda y derecha de cada columna: estrella, nombre, origen, fecha, usos,
/// tokens y media. Si falta sitio, la media y la fecha se quedan sin ancho; las
/// dos se ven también en la ficha.
fn columns(rect: Rect) -> [(f32, f32); 7] {
    let width = rect.width();
    let average = if width < 500.0 { 0.0 } else { 66.0 };
    let date = if width < 430.0 { 0.0 } else { 92.0 };
    let (uses, tokens) = (64.0, 72.0);
    let origin = ((width - STAR_WIDTH - uses - tokens - average - date) * 0.32).clamp(60.0, 150.0);
    let mut right = rect.right();
    let mut take = |width: f32| {
        right -= width;
        (right, right + width)
    };
    let (average, tokens, uses) = (take(average), take(tokens), take(uses));
    let (date, origin) = (take(date), take(origin));
    let start = rect.left() + STAR_WIDTH;
    [(rect.left(), start), (start, origin.0), origin, date, uses, tokens, average]
}

impl GalleryView<'_> {
    pub(super) fn table(
        &self,
        ui: &mut Ui,
        visible: &[usize],
        current: Option<usize>,
        filters: &mut Filters,
        order: &mut SortOrder,
    ) -> Option<GalleryAction> {
        ui.spacing_mut().item_spacing.y = 0.0;
        let mut action = self.tableHeader(ui, order).then_some(GalleryAction::SortChanged);
        if visible.is_empty() {
            self.emptyState(ui, filters);
            return action;
        }
        let mut scroll = ScrollArea::vertical().auto_shrink([false, false]);
        if self.reveal
            && let Some(position) = visible.iter().position(|&index| Some(index) == current)
        {
            scroll = scroll.vertical_scroll_offset((position as f32 - 3.0).max(0.0) * ROW_HEIGHT);
        }
        scroll.show_rows(ui, ROW_HEIGHT, visible.len(), |ui, rows| {
            for row in rows {
                let index = visible[row];
                if let Some(chosen) = self.tableRow(ui, index, Some(index) == current) {
                    action = Some(GalleryAction::Skill(index, chosen));
                }
            }
        });
        action
    }

    fn tableHeader(&self, ui: &mut Ui, order: &mut SortOrder) -> bool {
        let ViewContext { palette, texts, .. } = self.context;
        let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), HEADER_HEIGHT), Sense::hover());
        let headers = [
            ("", None),
            (texts.name, Some(SortOrder::Name)),
            (texts.origin, None),
            (texts.modified, Some(SortOrder::Newest)),
            (texts.usage, Some(SortOrder::MostUsed)),
            (texts.tokens, Some(SortOrder::MostTokens)),
            (texts.average, None),
        ];
        let mut changed = false;
        for (position, ((left, right), (label, sort))) in columns(rect).into_iter().zip(headers).enumerate() {
            if right <= left {
                continue;
            }
            let cell = Rect::from_min_max(pos2(left, rect.top()), pos2(right, rect.bottom()));
            if let Some(sort) = sort {
                let response = ui.interact(cell, ui.scope_id().with(("header", position)), Sense::click());
                response.widget_info(|| WidgetInfo::labeled(Role::ColumnHeader, true, label));
                if response.hovered() || response.has_focus() {
                    ui.painter().rect_filled(cell, ROUNDED, palette.hover);
                }
                if response.clicked() && *order != sort {
                    *order = sort;
                    changed = true;
                }
                if *order == sort {
                    // De la A a la Z hacia arriba; lo más reciente o con más gasto, hacia abajo.
                    let up = if sort == SortOrder::Name { 1.0 } else { -1.0 };
                    let tip = pos2(right - 9.0, cell.center().y);
                    let points = vec![
                        tip + vec2(-3.0, 1.5 * up),
                        tip + vec2(0.0, -1.5 * up),
                        tip + vec2(3.0, 1.5 * up),
                    ];
                    ui.painter().add(Shape::line(points, Stroke::new(1.0, palette.textMuted)));
                }
            }
            let active = sort == Some(*order);
            let color = if active { palette.text } else { palette.textMuted };
            let galley = clippedText(ui.painter(), label, bold(12.0), color, right - left - 24.0);
            // Las cifras y sus títulos van a la derecha, dejando sitio a la flecha.
            let x = if position >= USES { right - 18.0 - galley.size().x } else { left + 6.0 };
            ui.painter().galley(pos2(x, cell.center().y - galley.size().y / 2.0), galley, color);
        }
        ui.painter().hline(rect.x_range(), rect.bottom(), Stroke::new(1.0, palette.line));
        changed
    }

    fn tableRow(&self, ui: &mut Ui, index: usize, selected: bool) -> Option<SkillAction> {
        let ViewContext { palette, texts, language, .. } = self.context;
        let skill = &self.skills[index];
        let favorite = self.marks[index].favorite;
        let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), ROW_HEIGHT), Sense::hover());
        let response = ui.interact(rect, ui.scope_id().with(&skill.file), Sense::click());
        response.widget_info(|| WidgetInfo::selected(Role::ListItem, true, selected, &skill.command));
        let mut action = None;
        if response.clicked() || response.secondary_clicked() {
            action = Some(SkillAction::Select);
        }
        if response.double_clicked() && skill.hasFile() {
            action = Some(SkillAction::Edit);
        }

        // La estrella ocupa parte de la fila, pero no debe apagar su fondo.
        let hovered = ui.rect_contains_pointer(rect);
        if selected {
            ui.painter().rect_filled(rect, ROUNDED, palette.selection);
            let mark = Rect::from_center_size(pos2(rect.left() + 1.5, rect.center().y), vec2(3.0, 16.0));
            ui.painter().rect_filled(mark, CornerRadius::same(2), palette.accent);
        } else if hovered {
            ui.painter().rect_filled(rect, ROUNDED, palette.hover);
        }
        if response.has_focus() {
            let ring = Stroke::new(1.0, palette.accent);
            ui.painter().rect_stroke(rect, ROUNDED, ring, eframe::egui::StrokeKind::Inside);
        }
        let mut name = skill.name.clone();
        if !skill.enabled {
            name = format!("{name} ({})", texts.disabled.to_lowercase());
        }
        let cost = self.costs[index];
        let amount = |value: Option<u64>| value.map(|value| tokensText(language, value)).unwrap_or_default();
        let cells = [
            String::new(),
            name,
            originLabel(texts, &skill.origin),
            skill.modified.map(|time| formatDate(language, time)).unwrap_or_default(),
            if self.usage.is_some() { self.uses[index].len().to_string() } else { String::new() },
            amount(cost.map(|cost| cost.tokens.total())),
            amount(cost.map(|cost| cost.average())),
        ];
        let places = columns(rect);
        for (position, ((left, right), text)) in places.into_iter().zip(&cells).enumerate() {
            if right <= left {
                continue;
            }
            let main = position == NAME && skill.enabled;
            let color = if main { palette.text } else { palette.textMuted };
            let galley = clippedText(ui.painter(), text, regular(TEXT_SIZE), color, right - left - 10.0);
            let x = if position >= USES { right - 18.0 - galley.size().x } else { left + 6.0 };
            ui.painter().galley(pos2(x, rect.center().y - galley.size().y / 2.0), galley, color);
        }

        let (left, right) = places[0];
        let starRect = Rect::from_min_max(pos2(left, rect.top()), pos2(right, rect.bottom()));
        let help = if favorite { texts.removeFavorite } else { texts.addFavorite };
        let star = ui
            .interact(starRect, ui.scope_id().with((&skill.file, "star")), Sense::click())
            .on_hover_text(help);
        star.widget_info(|| {
            let label = format!("{}: {}", texts.favorite, skill.command);
            WidgetInfo::selected(Role::CheckBox, true, favorite, label)
        });
        // Sin marcar, solo aparece donde se puede usar en ese momento.
        let center = starRect.center() + vec2(2.0, 0.0);
        if favorite {
            icons::paint(ui.painter(), center, Icon::StarFilled, 13.0, palette.star);
        } else if hovered || selected || star.has_focus() {
            let active = star.hovered() || star.has_focus();
            let color = if active { palette.text } else { palette.textMuted };
            icons::paint(ui.painter(), center, Icon::Star, 13.0, color);
        }
        if star.clicked() {
            action = Some(SkillAction::Favorite);
        }

        response.context_menu(|ui| {
            compactMenu(ui, 190.0);
            if let Some(chosen) = self.skillMenu(ui, index) {
                action = Some(chosen);
            }
        });
        action
    }

    fn emptyState(&self, ui: &mut Ui, filters: &mut Filters) {
        let ViewContext { palette, texts, .. } = self.context;
        ui.vertical_centered(|ui| {
            ui.set_min_height(ui.available_height());
            ui.add_space(30.0);
            if self.skills.is_empty() {
                ui.label(texts.noSkills);
            } else {
                ui.label(texts.noResults);
                ui.add_space(8.0);
                if button(ui, palette, texts.clearFilters, ButtonStyle::Outline).clicked() {
                    *filters = Filters::default();
                }
            }
        });
    }
}
