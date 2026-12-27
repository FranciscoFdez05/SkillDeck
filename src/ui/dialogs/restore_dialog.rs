//! Diálogo para restaurar la copia de todas las skills.

use eframe::egui::{Align, Checkbox, Label, Layout, RichText, ScrollArea, TextWrapMode, Ui};

use super::{DialogAction, DialogView, RestoreForm};
use crate::core::package::Risk;
use crate::core::skill::Kind;
use crate::core::storage::files::displayPath;
use crate::core::workspace::ItemState;
use crate::ui::components::controls::{ButtonStyle, button};
use crate::ui::theme::bold;

impl DialogView<'_> {
    pub(super) fn restoreBackup(&self, ui: &mut Ui, form: &mut RestoreForm) -> Option<DialogAction> {
        let texts = self.context.texts;
        let mut action = None;
        self.title(ui, texts.restoreBackup);
        ui.label(texts.restoreBackupHelp);
        let reserved = if self.error.is_some() { 310.0 } else { 240.0 };
        let reserved = if form.backup.blocks.is_empty() { reserved } else { reserved + 30.0 };
        ScrollArea::vertical().max_height(Self::scrollHeight(ui, reserved)).auto_shrink([false, true]).show(
            ui,
            |ui| {
                // Margen para que la barra de desplazamiento no tape los estados.
                ui.set_max_width(ui.available_width() - 14.0);
                action = self.backupItems(ui, form);
                ui.separator();
                let risks: Vec<&Risk> = form
                    .backup
                    .items
                    .iter()
                    .zip(&form.selected)
                    .filter(|(_, selected)| **selected)
                    .flat_map(|(item, _)| &item.risks)
                    .collect();
                self.riskList(ui, &risks);
                if form.backup.hasSynced {
                    ui.separator();
                    self.hint(ui, texts.backupSynced);
                }
                if !form.backup.ignored.is_empty() {
                    ui.separator();
                    self.fieldLabel(ui, texts.backupIgnored);
                    for path in &form.backup.ignored {
                        self.hint(ui, path);
                    }
                }
            },
        );
        ui.separator();
        if form.backup.settings.is_some() {
            ui.checkbox(&mut form.settings, texts.restoreSettings);
        }
        if !form.backup.blocks.is_empty() {
            let label = format!("{} ({})", texts.restoreBlocks, form.backup.blocks.len());
            ui.checkbox(&mut form.blocks, label).on_hover_text(texts.restoreBlocksHelp);
        }
        self.hint(ui, if form.backup.hasDetails { texts.marksMerged } else { texts.noBackupDetails });
        self.showError(ui);
        let enabled = form.backup.hasDetails || form.selected.contains(&true);
        self.footer(ui, texts.restore, ButtonStyle::Primary, false, enabled)
            .map(|confirmed| if confirmed { DialogAction::RestoreBackup } else { DialogAction::Close })
            .or(action)
    }

    /// Skills de la copia, agrupadas por ubicación.
    fn backupItems(&self, ui: &mut Ui, form: &mut RestoreForm) -> Option<DialogAction> {
        let texts = self.context.texts;
        let mut action = None;
        ui.horizontal(|ui| {
            for (label, value) in [(texts.selectAll, true), (texts.selectNone, false)] {
                if button(ui, self.context.palette, label, ButtonStyle::Outline).clicked() {
                    for (selected, state) in form.selected.iter_mut().zip(&form.states) {
                        *selected = value && isSelectable(*state);
                    }
                }
            }
        });
        let mut previous = None;
        for index in 0..form.backup.items.len() {
            let item = &form.backup.items[index];
            if previous != Some(&item.project) {
                ui.add_space(6.0);
                match &item.project {
                    None => {
                        ui.label(RichText::new(texts.personalPlural).font(bold(13.0)));
                    }
                    Some(name) => {
                        if self.projectHeader(ui, form, name) {
                            action = Some(DialogAction::ChooseProjectFolder(name.clone()));
                        }
                    }
                }
                previous = Some(&item.project);
            }
            let label = match item.kind {
                Kind::Skill => item.key.clone(),
                Kind::Command => format!("{} · {}", item.key, texts.command),
                Kind::Agent => format!("{} · {}", item.key, texts.agent),
            };
            let state = form.states[index];
            let selected = &mut form.selected[index];
            ui.push_id(index, |ui| {
                ui.horizontal(|ui| {
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        let text = match state {
                            Some(ItemState::Missing) => texts.stateMissing,
                            Some(ItemState::Different) => texts.stateDifferent,
                            Some(ItemState::Same) => texts.stateSame,
                            Some(ItemState::Linked) => texts.linked,
                            None => "",
                        };
                        self.hint(ui, text);
                        ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                            ui.style_mut().wrap_mode = Some(TextWrapMode::Truncate);
                            ui.add_enabled(isSelectable(state), Checkbox::new(selected, label));
                        });
                    });
                });
            });
        }
        action
    }

    /// Proyecto y su carpeta; devuelve si se quiere elegir otra.
    fn projectHeader(&self, ui: &mut Ui, form: &RestoreForm, name: &str) -> bool {
        let texts = self.context.texts;
        let clicked = ui
            .push_id(("project", name), |ui| {
                ui.horizontal(|ui| {
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        let clicked =
                            button(ui, self.context.palette, texts.chooseFolder, ButtonStyle::Outline)
                                .clicked();
                        ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                            ui.add(Label::new(RichText::new(name).font(bold(13.0))).truncate());
                        });
                        clicked
                    })
                    .inner
                })
                .inner
            })
            .inner;
        match form.folders.get(name) {
            Some(folder) => self.hint(ui, &displayPath(folder, self.context.home)),
            None => self.hint(ui, texts.projectNotFound),
        }
        clicked
    }
}

fn isSelectable(state: Option<ItemState>) -> bool {
    matches!(state, Some(ItemState::Missing | ItemState::Different))
}
