//! Panel de limpieza: skills que quizá sobren.

use std::path::PathBuf;
use std::time::SystemTime;

use super::SkillDeckApp;
use crate::core::cleanup::{self, Data, History};
use crate::ui::dialogs::{CleanupForm, Dialog};
use crate::ui::i18n::{disabledText, errorText};
use crate::ui::views::gallery::Filters;

impl SkillDeckApp {
    pub(super) fn openCleanup(&mut self) {
        // Puede haber cambios hechos desde fuera.
        self.refresh();
        let form = self.cleanupForm();
        self.openDialog(Dialog::Cleanup(form));
    }

    /// De entrada solo se marcan las que no se usan.
    fn cleanupForm(&self) -> CleanupForm {
        let data = Data {
            skills: &self.skills,
            conflicts: &self.conflicts,
            usage: self.usage.as_ref(),
            uses: &self.uses,
            costs: &self.costs,
        };
        let (candidates, history) = cleanup::find(&data, SystemTime::now());
        let selected = candidates.iter().map(|found| found.isUnused() && !found.sharesKey).collect();
        CleanupForm { candidates, history, selected }
    }

    /// El panel se pudo abrir antes de terminar de leer los registros.
    pub(super) fn completeCleanup(&mut self) {
        if matches!(&self.dialog, Some(Dialog::Cleanup(form)) if form.history == History::Loading) {
            self.dialog = Some(Dialog::Cleanup(self.cleanupForm()));
        }
    }

    pub(super) fn disableSelected(&mut self) {
        let Some(Dialog::Cleanup(form)) = self.dialog.take() else { return };
        let mut disabled = 0;
        let mut failure = None;
        for (found, _) in form.candidates.iter().zip(&form.selected).filter(|(_, selected)| **selected) {
            match self.workspace.setEnabled(&found.skill, false) {
                Ok(()) => disabled += 1,
                Err(error) => {
                    let text = errorText(self.config.language, &error);
                    failure.get_or_insert(format!("{}: {text}", found.skill.name));
                }
            }
        }
        self.refresh();
        if disabled > 0 {
            self.notify(disabledText(self.config.language, disabled));
        }
        if failure.is_some() {
            // Las que fallaron siguen activas, así que vuelven a salir.
            self.dialog = Some(Dialog::Cleanup(self.cleanupForm()));
        }
        self.dialogError = failure;
    }

    /// Cierra el diálogo y lleva la lista hasta esa skill.
    pub(super) fn showSkill(&mut self, file: PathBuf) {
        self.dialog = None;
        self.filters = Filters::default();
        self.selected = Some(file);
        self.reveal = true;
    }
}
