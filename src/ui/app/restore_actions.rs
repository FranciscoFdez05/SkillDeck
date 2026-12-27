//! Restaurar la copia de todas las skills.

use eframe::egui;

use super::SkillDeckApp;
use crate::core::claude::blocks;
use crate::core::error::CoreError;
use crate::core::skill::skillId;
use crate::core::workspace::{ItemState, readBackup, samePath};
use crate::ui::dialogs::{Dialog, RestoreForm};
use crate::ui::i18n::{errorText, restoredText};
use crate::ui::theme;

/// Con más fallos, el diálogo no cabría en la ventana.
const MAX_SHOWN_FAILURES: usize = 3;

impl SkillDeckApp {
    /// Lee una copia y enseña lo que contiene, sin escribir nada todavía.
    pub(super) fn openRestore(&mut self) {
        let Some(path) = (self.system.pickZip)() else { return };
        match readBackup(&path) {
            Ok(backup) => {
                let mut folders = backup.findProjects(&self.config.projects);
                folders.retain(|_, folder| folder.join(".claude") != self.workspace.claudeDir);
                let mut form = RestoreForm {
                    states: vec![None; backup.items.len()],
                    selected: vec![false; backup.items.len()],
                    settings: backup.settings.is_some(),
                    blocks: !backup.blocks.is_empty(),
                    folders,
                    backup,
                };
                self.updateStates(&mut form);
                self.openDialog(Dialog::RestoreBackup(form));
            }
            Err(error) => self.notifyError(&error),
        }
    }

    /// Compara la copia con el disco. Solo marca de entrada lo que falta.
    fn updateStates(&self, form: &mut RestoreForm) {
        for index in 0..form.backup.items.len() {
            let item = &form.backup.items[index];
            let state = form.levelOf(item).map(|level| self.workspace.backupItemState(item, &level));
            if form.states[index] != state {
                form.states[index] = state;
                form.selected[index] = state == Some(ItemState::Missing);
            }
        }
    }

    pub(super) fn chooseProjectFolder(&mut self, name: &str) {
        let Some(chosen) = (self.system.pickFolder)() else { return };
        let texts = self.texts();
        let Some(Dialog::RestoreBackup(mut form)) = self.dialog.take() else { return };
        self.dialogError = None;
        if chosen.join(".claude") == self.workspace.claudeDir {
            self.dialogError = Some(texts.projectIsHome.to_owned());
        } else if form.folders.iter().any(|(other, folder)| other != name && samePath(folder, &chosen)) {
            self.dialogError = Some(texts.projectRepeated.to_owned());
        } else {
            // La misma grafía que en los ajustes, para no añadir el proyecto dos veces.
            let known = self.config.projects.iter().find(|project| samePath(project, &chosen)).cloned();
            form.folders.insert(name.to_owned(), known.unwrap_or(chosen));
            self.updateStates(&mut form);
        }
        self.dialog = Some(Dialog::RestoreBackup(form));
    }

    pub(super) fn restoreBackup(&mut self, ctx: &egui::Context) {
        let Some(Dialog::RestoreBackup(mut form)) = self.dialog.take() else { return };
        let mut restored = 0;
        let mut failures = Vec::new();
        for (index, item) in form.backup.items.iter().enumerate() {
            let (Some(level), Some(state)) = (form.levelOf(item), form.states[index]) else { continue };
            if form.selected[index] {
                let result = self.workspace.restoreItem(item, &level, state == ItemState::Different);
                let written = matches!(result, Ok(()) | Err(CoreError::Partial(_)));
                if let Err(error) = result {
                    failures.push(format!("{}: {}", item.key, errorText(self.config.language, &error)));
                }
                if !written {
                    continue;
                }
                restored += 1;
            } else if state != ItemState::Same {
                continue;
            }
            let origin = level.origin();
            self.config.marks.merge(&skillId(&origin, item.kind, &item.key), &item.saved.mark);
            if let Some(project) = level.project()
                && !self.config.projects.iter().any(|known| known == project)
            {
                self.config.projects.push(project.to_path_buf());
            }
        }
        if form.settings
            && let Some(settings) = &form.backup.settings
        {
            self.config.language = settings.language;
            self.config.theme = settings.theme;
            self.config.sortOrder = settings.sortOrder;
            theme::apply(ctx, settings.theme);
        }
        if form.blocks {
            blocks::merge(&mut self.config.blocks, &form.backup.blocks);
        }
        if failures.is_empty() {
            self.dialogError = None;
            self.notify(restoredText(self.config.language, restored));
        } else {
            // Lo que falló sigue a la vista para poder reintentarlo.
            self.updateStates(&mut form);
            let hidden = failures.len().saturating_sub(MAX_SHOWN_FAILURES);
            failures.truncate(MAX_SHOWN_FAILURES);
            if hidden > 0 {
                failures.push(format!("+{hidden}"));
            }
            self.dialogError = Some(failures.join("\n"));
            self.dialog = Some(Dialog::RestoreBackup(form));
        }
        self.saveConfig();
        self.refresh();
    }
}
