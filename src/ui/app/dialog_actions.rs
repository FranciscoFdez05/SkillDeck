//! Acciones confirmadas en los diálogos.

use eframe::egui::{self, ViewportCommand};

use super::{SkillDeckApp, viewContext};
use crate::core::error::{CoreError, CoreResult};
use crate::core::skill::Skill;
use crate::core::workspace::Workspace;
use crate::ui::dialogs::{DialogAction, DialogView, Leave, NameChange};
use crate::ui::i18n::{assistantErrorText, errorText};
use crate::ui::theme;
use crate::ui::views::editor::Editor;

impl SkillDeckApp {
    pub(super) fn drawDialog(&mut self, ctx: &egui::Context) {
        let Some(mut dialog) = self.dialog.take() else { return };
        let view = DialogView {
            context: viewContext(&self.config, self.home.as_ref()),
            config: &self.config,
            error: self.dialogError.as_deref(),
            dataDir: &self.workspace.dataDir,
        };
        let action = view.show(ctx, &mut dialog);
        self.dialog = Some(dialog);
        if let Some(action) = action {
            self.handleDialog(ctx, action);
        }
    }

    pub(super) fn handleDialog(&mut self, ctx: &egui::Context, action: DialogAction) {
        let texts = self.texts();
        match action {
            DialogAction::Close => self.dialog = None,
            DialogAction::Create { level, replace } => self.createSkill(&level, replace),
            DialogAction::ChooseFile => self.chooseImport(),
            DialogAction::SetTags { id, tags } => self.saveTags(&id, tags),
            DialogAction::ApplyName { skill, name, change: NameChange::Duplicate } => {
                self.finish(self.workspace.duplicate(&skill, &name), texts.duplicated);
            }
            DialogAction::ApplyName { skill, name, change: NameChange::Rename } => {
                self.finish(self.workspace.rename(&skill, &name, &self.skills), texts.renamed);
                let moved = Skill { key: Workspace::renamedKey(&skill, &name), ..skill.clone() };
                self.carryMarks(&skill, Some(&moved));
            }
            DialogAction::Transfer { skill, level, moving: true } => {
                self.finish(self.workspace.moveTo(&skill, &level, &self.skills), texts.moved);
                let moved = Skill { origin: level.origin(), ..skill.clone() };
                self.carryMarks(&skill, Some(&moved));
            }
            DialogAction::Transfer { skill, level, moving: false } => {
                self.finish(self.workspace.copyTo(&skill, &level), texts.copied);
            }
            DialogAction::Delete { skill } => {
                self.finish(self.workspace.delete(&skill), texts.deleted);
                self.carryMarks(&skill, None);
            }
            DialogAction::Discard(Leave::InClaude) => {
                self.dialog = None;
                self.leaveDocument();
            }
            DialogAction::Discard(leave) => {
                self.dialog = None;
                self.editor = None;
                self.claude = None;
                self.refresh();
                if leave == Leave::Quit {
                    self.allowClose = true;
                    ctx.send_viewport_cmd(ViewportCommand::Close);
                }
            }
            DialogAction::StartAssistant { wishes } => match self.startAssistant(ctx, wishes) {
                Ok(()) => self.dialog = None,
                Err(error) => self.dialogError = Some(assistantErrorText(self.config.language, &error)),
            },
            DialogAction::RestoreVersion => {
                let result = self.restoreVersion();
                self.finish(result, texts.restored);
            }
            DialogAction::Import { level, replace } => self.importPackage(&level, replace),
            DialogAction::ReplaceContents => self.replaceContents(),
            DialogAction::Export { skill } => self.exportSkill(&skill),
            DialogAction::ReplaceOnDisk if self.claude.is_some() => self.saveDocument(true),
            DialogAction::ReloadFromDisk if self.claude.is_some() => self.reloadOpenDocument(),
            DialogAction::ReplaceOnDisk => self.saveEditor(true),
            DialogAction::ReloadFromDisk => {
                if let Some(editor) = &mut self.editor {
                    match Editor::open(editor.skill.clone()) {
                        Ok(reopened) => {
                            *editor = reopened;
                            self.dialog = None;
                        }
                        Err(error) => self.dialogError = Some(errorText(self.config.language, &error)),
                    }
                }
            }
            DialogAction::SetLanguage(language) => {
                self.config.language = language;
                self.saveConfig();
            }
            DialogAction::SetTheme(choice) => {
                self.config.theme = choice;
                theme::apply(ctx, choice);
                self.saveConfig();
            }
            DialogAction::SetCheckUpdates(enabled) => {
                self.config.checkUpdates = enabled;
                self.saveConfig();
            }
            DialogAction::AddProject => self.addProject(),
            DialogAction::RemoveProject(project) => {
                self.config.projects.retain(|other| *other != project);
                self.saveConfig();
                self.refresh();
            }
            DialogAction::EditNote(path) => self.openClaude(Some(&path)),
            DialogAction::DeleteDocument(document) => self.deleteDocument(&document),
            DialogAction::CreateRule { level, name, patterns } => self.createRule(&level, &name, &patterns),
            DialogAction::CreateAgent => self.createAgent(),
            DialogAction::AddPermission { path, rule } => self.addPermission(&path, &rule),
            DialogAction::StartTrial => self.startTrial(ctx),
            DialogAction::CheckUpdates => self.checkUpdates(ctx),
            DialogAction::DownloadUpdate => self.downloadUpdate(ctx),
            DialogAction::OpenReleases => self.openReleases(),
            DialogAction::SetRuleFiles(patterns) => self.setRuleFiles(&patterns),
            DialogAction::SaveBlocks(blocks) => self.saveBlocks(blocks),
            DialogAction::InstallPlugin(id) => self.installPlugin(ctx, id),
            DialogAction::OpenFolder(folder) => self.openFolder(&folder),
            DialogAction::OpenBackups => self.openBackups(),
            DialogAction::ChooseProjectFolder(name) => self.chooseProjectFolder(&name),
            DialogAction::DisableSelected => self.disableSelected(),
            DialogAction::ShowSkill(file) => self.showSkill(file),
            DialogAction::RestoreBackup => self.restoreBackup(ctx),
        }
    }

    /// Cierra el diálogo si salió bien; si no, deja el error a la vista.
    pub(super) fn finish(&mut self, result: CoreResult<()>, success: &str) {
        self.refresh();
        match result {
            Ok(()) => {
                self.dialog = None;
                self.notify(success);
            }
            Err(error @ CoreError::Partial(_)) => {
                self.dialog = None;
                self.notifyError(&error);
            }
            Err(error) => self.dialogError = Some(errorText(self.config.language, &error)),
        }
    }

    pub(super) fn addProject(&mut self) {
        let texts = self.texts();
        self.dialogError = None;
        let Some(project) = (self.system.pickFolder)() else { return };
        if project.join(".claude") == self.workspace.claudeDir {
            self.dialogError = Some(texts.projectIsHome.to_owned());
        } else if self.config.projects.contains(&project) {
            self.dialogError = Some(texts.projectRepeated.to_owned());
        } else {
            self.config.projects.push(project);
            self.saveConfig();
            self.refresh();
        }
    }
}
