//! Barra de herramientas y filtros de la lista.

use std::collections::BTreeSet;

use eframe::egui::{
    Align, Key, Layout, Margin, Modifiers, RichText, ScrollArea, Separator, TextEdit, Ui, pos2, vec2,
};

use super::filters::{OriginFilter, StateFilter};
use super::{Filters, GalleryAction, GalleryView, SkillAction};
use crate::core::skill::Group;
use crate::ui::components::controls::{dropdown, tab, toolButton};
use crate::ui::components::icons::{self, Icon};
use crate::ui::context::ViewContext;

/// Ancho en el que cabe toda la barra de herramientas.
const ONE_ROW_FROM: f32 = 900.0;

impl GalleryView<'_> {
    pub(super) fn toolbar(&self, ui: &mut Ui, current: Option<usize>) -> Option<GalleryAction> {
        let ViewContext { palette, texts, .. } = self.context;
        let skill = current.map(|index| &self.skills[index]);
        let readOnly = skill.is_some_and(|skill| skill.isReadOnly());
        let owned = skill.is_some_and(|skill| !skill.isReadOnly() && !skill.linked);
        let hasFile = skill.is_some_and(|skill| skill.hasFile());
        let mut action = None;
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing.x = 3.0;
            if toolButton(ui, palette, Icon::Add, texts.addSkill, true).clicked() {
                action = Some(GalleryAction::AddSkill);
            }
            if toolButton(ui, palette, Icon::Import, texts.import, true).clicked() {
                action = Some(GalleryAction::Import);
            }
            ui.add(Separator::default().vertical().spacing(7.0));
            for (icon, label, enabled, value) in [
                (
                    if readOnly { Icon::View } else { Icon::Edit },
                    if readOnly { texts.view } else { texts.edit },
                    hasFile,
                    SkillAction::Edit,
                ),
                (Icon::Folder, texts.openFolder, hasFile, SkillAction::OpenFolder),
                (Icon::Delete, texts.delete, owned, SkillAction::Delete),
            ] {
                if toolButton(ui, palette, icon, label, enabled).clicked() {
                    action = current.map(|index| GalleryAction::Skill(index, value));
                }
            }
            // Si no caben todos, los de Claude Code y los ajustes van en otra fila.
            if ui.max_rect().width() < ONE_ROW_FROM {
                ui.end_row();
            } else {
                ui.add(Separator::default().vertical().spacing(7.0));
            }
            if toolButton(ui, palette, Icon::Edit, texts.configureClaude, true).clicked() {
                action = Some(GalleryAction::Claude);
            }
            if toolButton(ui, palette, Icon::Notes, texts.notes, true).clicked() {
                action = Some(GalleryAction::Notes);
            }
            if toolButton(ui, palette, Icon::Settings, texts.settings, true).clicked() {
                action = Some(GalleryAction::Settings);
            }
        });
        action
    }

    /// De quién son las skills y, dentro de cada grupo, solo las favoritas.
    pub(super) fn groupBar(&self, ui: &mut Ui, filters: &mut Filters) {
        let ViewContext { palette, texts, .. } = self.context;
        let count = |group: Option<Group>, favorites: bool| {
            let skills = self.skills.iter().zip(self.marks);
            skills
                .filter(|(skill, mark)| {
                    group.is_none_or(|group| group == skill.group()) && (!favorites || mark.favorite)
                })
                .count()
        };
        let hasPlugins = count(Some(Group::Plugin), false) > 0;
        // Sin plugins no hay pestaña con la que quitar ese filtro.
        if !hasPlugins && filters.group == Some(Group::Plugin) {
            filters.group = None;
        }
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = vec2(4.0, 4.0);
            for (group, label) in [
                (None, texts.all),
                (Some(Group::Own), texts.ownSkills),
                (Some(Group::Claude), texts.claudeSkills),
                (Some(Group::Plugin), texts.plugins),
            ] {
                if group == Some(Group::Plugin) && !hasPlugins {
                    continue;
                }
                let label = format!("{label} ({})", count(group, false));
                if tab(ui, palette, &label, filters.group == group).clicked() {
                    filters.group = group;
                }
            }
            ui.add(Separator::default().vertical().spacing(7.0));
            let label = format!("{} ({})", texts.favorites, count(filters.group, true));
            if tab(ui, palette, &label, filters.onlyFavorites).clicked() {
                filters.onlyFavorites = !filters.onlyFavorites;
            }
        });
        ui.add_space(4.0);
    }

    /// Búsqueda, origen y estado, encima de la lista a la que se aplican.
    pub(super) fn filterBar(&self, ui: &mut Ui, filters: &mut Filters) {
        let ViewContext { palette, texts, .. } = self.context;
        // De derecha a izquierda, para que la búsqueda ocupe lo que sobre.
        let size = vec2(ui.available_width(), ui.spacing().interact_size.y);
        ui.allocate_ui_with_layout(size, Layout::right_to_left(Align::Center), |ui| {
            ui.spacing_mut().item_spacing.x = 6.0;
            ui.spacing_mut().combo_width = 90.0;
            let states =
                [StateFilter::Any, StateFilter::Enabled, StateFilter::Disabled, StateFilter::Repeated];
            dropdown(ui, texts.state, &mut filters.state, &states, |state| match state {
                StateFilter::Any => texts.anyState,
                StateFilter::Enabled => texts.enabledPlural,
                StateFilter::Disabled => texts.disabledPlural,
                StateFilter::Repeated => texts.repeatedPlural,
            });
            let origins = [
                OriginFilter::All,
                OriginFilter::Personal,
                OriginFilter::Projects,
                OriginFilter::Commands,
                OriginFilter::Plugins,
                OriginFilter::Synced,
                OriginFilter::Builtin,
            ];
            dropdown(ui, texts.origin, &mut filters.origin, &origins, |origin| match origin {
                OriginFilter::All => texts.all,
                OriginFilter::Personal => texts.personalPlural,
                OriginFilter::Projects => texts.projects,
                OriginFilter::Commands => texts.commands,
                OriginFilter::Plugins => texts.plugins,
                OriginFilter::Synced => texts.synced,
                OriginFilter::Builtin => texts.builtinPlural,
            });
            let search = TextEdit::singleline(&mut filters.search)
                .id_salt("search")
                .hint_text(RichText::new(texts.searchHint).color(palette.textMuted))
                .margin(Margin { left: 28, right: 8, top: 4, bottom: 4 })
                .desired_width(f32::INFINITY);
            let search = ui.add(search).on_hover_text(texts.search);
            let center = pos2(search.rect.left() + 15.0, search.rect.center().y);
            icons::paint(ui.painter(), center, Icon::Search, 13.0, palette.textMuted);
            if ui.input_mut(|input| input.consume_key(Modifiers::COMMAND, Key::F)) {
                search.request_focus();
            }
        });
    }

    /// Etiquetas en uso, para filtrar. No aparece si no hay ninguna.
    pub(super) fn tagBar(&self, ui: &mut Ui, filters: &mut Filters) {
        let known: BTreeSet<&String> = self.marks.iter().flat_map(|mark| &mark.tags).collect();
        // Un filtro por una etiqueta que ya no existe ocultaría todo sin explicarlo.
        filters.tags.retain(|tag| known.contains(tag));
        if known.is_empty() {
            return;
        }
        let ViewContext { palette, texts, .. } = self.context;
        ScrollArea::horizontal().id_salt("tags").show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 4.0;
                ui.label(format!("{}:", texts.tags));
                for tag in known {
                    let selected = filters.tags.contains(tag);
                    if tab(ui, palette, tag, selected).clicked() && !filters.tags.remove(tag) {
                        filters.tags.insert(tag.clone());
                    }
                }
            });
        });
    }
}
