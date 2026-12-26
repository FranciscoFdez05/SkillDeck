//! Barra superior, filtros y cuadrícula de tarjetas.

use std::path::PathBuf;

use eframe::egui::{self, Align, Key, Layout, Modifiers, Rect, RichText, ScrollArea, Sense, TextEdit, Ui, vec2};

use super::card::{self, CardAction, CardContext};
use super::texts::{Texts, countText};
use super::theme::bold;
use super::widgets::{BUTTON_HEIGHT, ButtonStyle, button, chip, dropdown};
use crate::core::config::SortOrder;
use crate::core::precedence::Conflict;
use crate::core::skill::{Kind, Origin, Skill};

const GAP: f32 = 22.0;
const TWO_COLUMNS_FROM: f32 = 860.0;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum OriginFilter {
    All,
    Personal,
    Projects,
    Commands,
    Plugins,
    Synced,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum StateFilter {
    Any,
    Enabled,
    Disabled,
    Repeated,
}

pub struct Filters {
    pub search: String,
    pub origin: OriginFilter,
    pub state: StateFilter,
}

impl Default for Filters {
    fn default() -> Self {
        Self { search: String::new(), origin: OriginFilter::All, state: StateFilter::Any }
    }
}

impl Filters {
    /// Índices visibles, ya ordenados.
    pub fn apply(&self, skills: &[Skill], conflicts: &[Vec<Conflict>], order: SortOrder) -> Vec<usize> {
        let words: Vec<String> = self.search.split_whitespace().map(simplify).collect();
        let mut visible: Vec<usize> = (0..skills.len())
            .filter(|&index| {
                let skill = &skills[index];
                let originOk = match self.origin {
                    OriginFilter::All => true,
                    OriginFilter::Personal => skill.origin == Origin::Personal,
                    OriginFilter::Projects => matches!(skill.origin, Origin::Project(_)),
                    OriginFilter::Commands => skill.kind == Kind::Command,
                    OriginFilter::Plugins => matches!(skill.origin, Origin::Plugin(_)),
                    OriginFilter::Synced => skill.origin == Origin::Synced,
                };
                let stateOk = match self.state {
                    StateFilter::Any => true,
                    StateFilter::Enabled => skill.enabled,
                    StateFilter::Disabled => !skill.enabled,
                    StateFilter::Repeated => !conflicts[index].is_empty(),
                };
                if !originOk || !stateOk {
                    return false;
                }
                if words.is_empty() {
                    return true;
                }
                let origin = match &skill.origin {
                    Origin::Project(root) => root.file_name().unwrap_or_default().to_string_lossy().into_owned(),
                    Origin::Plugin(name) => name.clone(),
                    _ => String::new(),
                };
                let haystack = simplify(&format!("{} {} {} {origin}", skill.command, skill.key, skill.description));
                words.iter().all(|word| haystack.contains(word))
            })
            .collect();
        match order {
            SortOrder::Name => visible.sort_by_cached_key(|&index| simplify(&skills[index].name)),
            SortOrder::Newest => visible.sort_by_key(|&index| std::cmp::Reverse(skills[index].modified)),
        }
        visible
    }
}

/// Minúsculas y sin acentos, para que "version" encuentre "versión".
fn simplify(text: &str) -> String {
    text.to_lowercase()
        .chars()
        .map(|c| match c {
            'á' | 'à' | 'ä' | 'â' => 'a',
            'é' | 'è' | 'ë' | 'ê' => 'e',
            'í' | 'ì' | 'ï' | 'î' => 'i',
            'ó' | 'ò' | 'ö' | 'ô' => 'o',
            'ú' | 'ù' | 'ü' | 'û' => 'u',
            'ñ' => 'n',
            other => other,
        })
        .collect()
}

pub enum GalleryAction {
    NewSkill,
    Settings,
    SortChanged,
    Card(usize, CardAction),
}

pub struct GalleryView<'a> {
    pub context: CardContext<'a>,
    pub skills: &'a [Skill],
    pub conflicts: &'a [Vec<Conflict>],
    pub selected: Option<&'a PathBuf>,
    pub logo: &'a egui::TextureHandle,
}

impl GalleryView<'_> {
    pub fn show(&self, ui: &mut Ui, filters: &mut Filters, order: &mut SortOrder) -> Option<GalleryAction> {
        let mut action = self.toolbar(ui, filters);
        ui.add_space(4.0);
        let visible = {
            let before = *order;
            self.filterBar(ui, filters, order);
            if *order != before {
                action = Some(GalleryAction::SortChanged);
            }
            filters.apply(self.skills, self.conflicts, *order)
        };
        ui.add_space(6.0);
        if visible.is_empty() {
            self.emptyState(ui, filters);
            return action;
        }
        self.grid(ui, &visible).or(action)
    }

    fn toolbar(&self, ui: &mut Ui, filters: &mut Filters) -> Option<GalleryAction> {
        let CardContext { palette, texts, .. } = self.context;
        let mut action = None;
        ui.horizontal(|ui| {
            ui.set_min_height(BUTTON_HEIGHT);
            ui.image((self.logo.id(), vec2(34.0, 34.0)));
            ui.label(RichText::new("SkillDeck").font(bold(24.0)));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if button(ui, palette, texts.settings, ButtonStyle::Outline).clicked() {
                    action = Some(GalleryAction::Settings);
                }
                if button(ui, palette, texts.newSkill, ButtonStyle::Primary).clicked() {
                    action = Some(GalleryAction::NewSkill);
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
        let CardContext { palette, texts, language, .. } = self.context;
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
            let states = [StateFilter::Any, StateFilter::Enabled, StateFilter::Disabled, StateFilter::Repeated];
            dropdown(ui, texts.state, &mut filters.state, &states, |state| stateLabel(texts, state));
            dropdown(ui, texts.sort, order, &[SortOrder::Name, SortOrder::Newest], |order| match order {
                SortOrder::Name => texts.sortName,
                SortOrder::Newest => texts.sortNewest,
            });
            let count = filters.apply(self.skills, self.conflicts, *order).len();
            ui.label(RichText::new(countText(language, count)).color(palette.textMuted));
        });
    }

    fn emptyState(&self, ui: &mut Ui, filters: &mut Filters) {
        let CardContext { palette, texts, .. } = self.context;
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
        let columns = if width >= TWO_COLUMNS_FROM { 2 } else { 1 };
        let cardWidth = (width - GAP * (columns as f32 - 1.0)) / columns as f32;
        let height = card::cardHeight(cardWidth);
        ui.spacing_mut().item_spacing.y = GAP;
        // Solo se dibujan las filas que se ven.
        ScrollArea::vertical().auto_shrink([false, false]).show_rows(
            ui,
            height,
            visible.len().div_ceil(columns),
            |ui, rows| {
                for row in rows {
                    let (rowRect, _) = ui.allocate_exact_size(vec2(width, height), Sense::hover());
                    for column in 0..columns {
                        let Some(&index) = visible.get(row * columns + column) else { break };
                        let left = rowRect.left() + (cardWidth + GAP) * column as f32;
                        let rect = Rect::from_min_size(egui::pos2(left, rowRect.top()), vec2(cardWidth, height));
                        let skill = &self.skills[index];
                        let selected = self.selected == Some(&skill.file);
                        let result = card::show(ui, rect, skill, &self.conflicts[index], selected, &self.context);
                        if let Some(cardAction) = result {
                            action = Some(GalleryAction::Card(index, cardAction));
                        }
                    }
                }
            },
        );
        action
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
