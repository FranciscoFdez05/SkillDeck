//! Barra superior, filtros y cuadrícula de tarjetas.

use std::collections::BTreeSet;
use std::path::PathBuf;

use eframe::egui::{
    self, Align, Key, Layout, Modifiers, Rect, RichText, ScrollArea, Sense, TextEdit, Ui, vec2,
};

use crate::core::claude::usage::UsageData;
use crate::core::skill::Skill;
use crate::core::skill::precedence::Conflict;
use crate::core::storage::config::SortOrder;
use crate::core::storage::marks::Mark;
use crate::ui::components::card::{self, CardAction, CardData};
use crate::ui::components::controls::{BUTTON_HEIGHT, ButtonStyle, button, chip, dropdown};
use crate::ui::context::ViewContext;
use crate::ui::i18n::{Texts, countText, usageLabel};
use crate::ui::theme::bold;

mod filters;

pub use filters::Filters;
use filters::{OriginFilter, StateFilter};

const GAP: f32 = 24.0;

pub enum GalleryAction {
    AddSkill,
    Import,
    Settings,
    SortChanged,
    Card(usize, CardAction),
}

pub struct GalleryView<'a> {
    pub context: ViewContext<'a>,
    pub skills: &'a [Skill],
    pub conflicts: &'a [Vec<Conflict>],
    pub marks: &'a [Mark],
    /// `None` mientras se leen los registros.
    pub usage: Option<&'a UsageData>,
    pub uses: &'a [Vec<usize>],
    pub selected: Option<&'a PathBuf>,
    /// Lleva la vista hasta la tarjeta elegida.
    pub reveal: bool,
    pub logo: &'a egui::TextureHandle,
}

impl GalleryView<'_> {
    pub fn show(&self, ui: &mut Ui, filters: &mut Filters, order: &mut SortOrder) -> Option<GalleryAction> {
        let mut action = self.toolbar(ui, filters);
        ui.add_space(4.0);
        let visible = {
            let before = *order;
            self.filterBar(ui, filters, order);
            self.tagBar(ui, filters);
            if *order != before {
                action = Some(GalleryAction::SortChanged);
            }
            filters.apply(self.skills, self.conflicts, self.uses, self.marks, *order)
        };
        ui.add_space(6.0);
        if visible.is_empty() {
            self.emptyState(ui, filters);
            return action;
        }
        self.grid(ui, &visible).or(action)
    }

    fn toolbar(&self, ui: &mut Ui, filters: &mut Filters) -> Option<GalleryAction> {
        let ViewContext { palette, texts, .. } = self.context;
        let mut action = None;
        ui.horizontal(|ui| {
            ui.set_min_height(BUTTON_HEIGHT);
            ui.image((self.logo.id(), vec2(34.0, 34.0)));
            ui.label(RichText::new("SkillDeck").font(bold(24.0)));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if button(ui, palette, texts.settings, ButtonStyle::Outline).clicked() {
                    action = Some(GalleryAction::Settings);
                }
                if button(ui, palette, texts.addSkill, ButtonStyle::Primary).clicked() {
                    action = Some(GalleryAction::AddSkill);
                }
                if button(ui, palette, texts.import, ButtonStyle::Outline).clicked() {
                    action = Some(GalleryAction::Import);
                }
                let width = (ui.available_width() - 16.0).clamp(80.0, 460.0);
                let search = ui.add_sized(
                    vec2(width, BUTTON_HEIGHT),
                    TextEdit::singleline(&mut filters.search)
                        .id_salt("search")
                        .hint_text(RichText::new(texts.search).color(palette.textMuted))
                        .margin(egui::Margin::symmetric(12, 9)),
                );
                if ui.input_mut(|input| input.consume_key(Modifiers::COMMAND, Key::F)) {
                    search.request_focus();
                }
            });
        });
        action
    }

    fn filterBar(&self, ui: &mut Ui, filters: &mut Filters, order: &mut SortOrder) {
        let ViewContext { palette, texts, language, .. } = self.context;
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing.x = 8.0;
            for (filter, label) in [
                (OriginFilter::All, texts.all),
                (OriginFilter::Personal, texts.personalPlural),
                (OriginFilter::Projects, texts.projects),
                (OriginFilter::Commands, texts.commands),
                (OriginFilter::Plugins, texts.plugins),
                (OriginFilter::Synced, texts.synced),
            ] {
                if chip(ui, palette, label, filters.origin == filter).clicked() {
                    filters.origin = filter;
                }
            }
            ui.add_space(6.0);
            let states =
                [StateFilter::Any, StateFilter::Enabled, StateFilter::Disabled, StateFilter::Repeated];
            dropdown(ui, texts.state, &mut filters.state, &states, |state| stateLabel(texts, state));
            let orders = [SortOrder::Name, SortOrder::Newest, SortOrder::MostUsed];
            dropdown(ui, texts.sort, order, &orders, |order| match order {
                SortOrder::Name => texts.sortName,
                SortOrder::Newest => texts.sortNewest,
                SortOrder::MostUsed => texts.sortMostUsed,
            });
            let count = filters.apply(self.skills, self.conflicts, self.uses, self.marks, *order).len();
            ui.label(RichText::new(countText(language, count)).color(palette.textMuted));
        });
    }

    /// Etiquetas en uso, para filtrar. No aparece si no hay ninguna.
    fn tagBar(&self, ui: &mut Ui, filters: &mut Filters) {
        let known: BTreeSet<&String> = self.marks.iter().flat_map(|mark| &mark.tags).collect();
        // Un filtro por una etiqueta que ya no existe ocultaría todo sin explicarlo.
        filters.tags.retain(|tag| known.contains(tag));
        if known.is_empty() {
            return;
        }
        let ViewContext { palette, texts, .. } = self.context;
        ScrollArea::horizontal().id_salt("tags").show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 8.0;
                ui.label(RichText::new(texts.tags).color(palette.textMuted));
                for tag in known {
                    let selected = filters.tags.contains(tag);
                    if chip(ui, palette, tag, selected).clicked() && !filters.tags.remove(tag) {
                        filters.tags.insert(tag.clone());
                    }
                }
            });
        });
    }

    fn usageLabel(&self, index: usize) -> String {
        match self.usage {
            None => String::new(),
            Some(UsageData::Unknown) => self.context.texts.noUsageData.to_owned(),
            Some(UsageData::Known(usage)) => {
                let own = &self.uses[index];
                let last = own.first().map(|&position| usage.uses[position].time());
                usageLabel(self.context.language, own.len(), last)
            }
        }
    }

    fn emptyState(&self, ui: &mut Ui, filters: &mut Filters) {
        let ViewContext { palette, texts, .. } = self.context;
        ui.vertical_centered(|ui| {
            ui.add_space(ui.available_height() * 0.3);
            if self.skills.is_empty() {
                ui.label(RichText::new(texts.noSkills).font(bold(18.0)));
            } else {
                ui.label(RichText::new(texts.noResults).font(bold(18.0)));
                if button(ui, palette, texts.clearFilters, ButtonStyle::Outline).clicked() {
                    *filters = Filters::default();
                }
            }
        });
    }

    fn grid(&self, ui: &mut Ui, visible: &[usize]) -> Option<GalleryAction> {
        let mut action = None;
        // Hueco fijo para que la barra de desplazamiento no tape las tarjetas.
        let width = ui.available_width() - 14.0;
        let columns = columnsFor(width);
        let cardWidth = (width - GAP * (columns as f32 - 1.0)) / columns as f32;
        let height = card::cardHeight(cardWidth);
        ui.spacing_mut().item_spacing.y = GAP;
        // Solo se dibujan las filas que se ven.
        let mut area = ScrollArea::vertical().auto_shrink([false, false]);
        let position = visible.iter().position(|&index| self.selected == Some(&self.skills[index].file));
        if let Some(position) = position.filter(|_| self.reveal) {
            area = area.vertical_scroll_offset((position / columns) as f32 * (height + GAP));
        }
        area.show_rows(ui, height, visible.len().div_ceil(columns), |ui, rows| {
            for row in rows {
                let (rowRect, _) = ui.allocate_exact_size(vec2(width, height), Sense::hover());
                for column in 0..columns {
                    let Some(&index) = visible.get(row * columns + column) else { break };
                    let left = rowRect.left() + (cardWidth + GAP) * column as f32;
                    let rect = Rect::from_min_size(egui::pos2(left, rowRect.top()), vec2(cardWidth, height));
                    let skill = &self.skills[index];
                    let selected = self.selected == Some(&skill.file);
                    let data = CardData {
                        skill,
                        conflicts: &self.conflicts[index],
                        mark: &self.marks[index],
                        usage: &self.usageLabel(index),
                        selected,
                    };
                    let result = card::show(ui, rect, &data, &self.context);
                    if let Some(cardAction) = result {
                        action = Some(GalleryAction::Card(index, cardAction));
                    }
                }
            }
        });
        action
    }
}

/// Tres tarjetas por fila en una ventana normal; menos si es estrecha.
fn columnsFor(width: f32) -> usize {
    match width {
        ..720.0 => 1,
        ..1100.0 => 2,
        ..2100.0 => 3,
        _ => 4,
    }
}

fn stateLabel(texts: &Texts, state: StateFilter) -> &'static str {
    match state {
        StateFilter::Any => texts.anyState,
        StateFilter::Enabled => texts.enabledPlural,
        StateFilter::Disabled => texts.disabledPlural,
        StateFilter::Repeated => texts.repeatedPlural,
    }
}
