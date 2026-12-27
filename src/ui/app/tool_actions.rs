//! Prueba de activación de skills y búsqueda de versiones nuevas.

use std::sync::mpsc::{TryRecvError, channel};

use eframe::egui;

use super::SkillDeckApp;
use crate::core::claude::assistant::AssistantError;
use crate::core::claude::listing::listed;
use crate::core::claude::trial::{self, Trial};
use crate::core::error::CoreError;
use crate::core::update::{RELEASES_PAGE, UpdateError};
use crate::ui::dialogs::{Dialog, TrialForm, UpdateState};
use crate::ui::i18n::assistantErrorText;

impl SkillDeckApp {
    pub(super) fn openTrial(&mut self) {
        // Puede haber cambios hechos desde fuera.
        self.refresh();
        self.openDialog(Dialog::Trial(TrialForm::default()));
    }

    pub(super) fn startTrial(&mut self, ctx: &egui::Context) {
        let language = self.config.language;
        let Some(Dialog::Trial(form)) = &mut self.dialog else { return };
        form.result = None;
        self.dialogError = None;
        // La primera ubicación es la personal.
        let project = form.level.checked_sub(1).and_then(|index| self.config.projects.get(index));
        let skills = listed(&self.skills, &self.workspace.claudeDir, project.map(|root| root.as_path()));
        if skills.is_empty() {
            self.dialogError = Some(self.texts().trialNoSkills.to_owned());
            return;
        }
        let Some(program) = (self.system.findClaude)() else {
            self.dialogError = Some(assistantErrorText(language, &AssistantError::NotInstalled));
            return;
        };
        let request = Trial::new(&form.request, &skills, language);
        let folder = self.workspace.dataDir.join("assistant");
        let ctx = ctx.clone();
        form.job = Some(trial::start(program, folder, request, move || ctx.request_repaint()));
    }

    pub(super) fn pollTrial(&mut self) {
        let Some(Dialog::Trial(form)) = &mut self.dialog else { return };
        let Some(result) = form.job.as_ref().and_then(|job| job.poll()) else { return };
        form.job = None;
        match result {
            Ok(choice) => {
                let project = form.level.checked_sub(1).and_then(|index| self.config.projects.get(index));
                let skills =
                    listed(&self.skills, &self.workspace.claudeDir, project.map(|root| root.as_path()));
                let chosen = skills.iter().find(|found| Some(found.name) == choice.skill.as_deref());
                let file = chosen.map(|found| found.skill.file.clone());
                form.result = Some((choice, file));
            }
            Err(AssistantError::Unreadable) => {
                self.dialogError = Some(self.texts().trialUnreadable.to_owned());
            }
            Err(error) => self.dialogError = Some(assistantErrorText(self.config.language, &error)),
        }
    }

    /// Consulta la última versión en otro hilo.
    pub(super) fn checkUpdates(&mut self, ctx: &egui::Context) {
        let (sender, receiver) = channel();
        let check = self.system.checkUpdate;
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let _ = sender.send(check());
            ctx.request_repaint();
        });
        self.openDialog(Dialog::Update(UpdateState::Checking(receiver)));
    }

    pub(super) fn pollUpdate(&mut self) {
        let Some(Dialog::Update(state)) = &mut self.dialog else { return };
        let UpdateState::Checking(receiver) = state else { return };
        let result = match receiver.try_recv() {
            Ok(result) => result,
            Err(TryRecvError::Empty) => return,
            Err(TryRecvError::Disconnected) => Err(UpdateError::Failed(String::new())),
        };
        *state = UpdateState::Done(result);
    }

    pub(super) fn openReleases(&mut self) {
        self.dialog = None;
        if let Err(error) = (self.system.openPage)(RELEASES_PAGE) {
            self.notifyError(&CoreError::io(RELEASES_PAGE.as_ref(), error));
        }
    }
}
