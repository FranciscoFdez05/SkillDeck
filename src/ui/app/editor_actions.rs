//! Acciones del editor.

use eframe::egui::{self, Ui};

use super::{SkillDeckApp, viewContext};
use crate::core::claude::assistant::{self, AssistantError, Proposal, Request};
use crate::core::diff;
use crate::core::error::{CoreError, CoreResult};
use crate::core::workspace::versionText;
use crate::ui::dialogs::{Dialog, Leave, ReplaceForm};
use crate::ui::i18n::{assistantErrorText, issueText};
use crate::ui::views::editor::{Comparison, Editor, EditorAction, Purpose, Tab, displayed};

impl SkillDeckApp {
    pub(super) fn drawEditor(&mut self, ui: &mut Ui) {
        self.pollAssistant();
        let context = viewContext(&self.config, self.home.as_ref());
        let Some(editor) = &mut self.editor else { return };
        let Some(action) = editor.show(ui, &context) else { return };
        match action {
            EditorAction::Save => self.saveEditor(false),
            EditorAction::OpenFolder => {
                let folder = editor.skill.folder.clone();
                self.openFolder(&folder);
            }
            EditorAction::Back => {
                if editor.comparison.take().is_some() {
                    return;
                }
                if editor.isDirty() {
                    self.openDialog(Dialog::Unsaved { leave: Leave::ToGallery });
                } else {
                    self.editor = None;
                    self.refresh();
                }
            }
            EditorAction::LoadHistory => {
                editor.history = Some(self.workspace.history(&editor.skill));
                ui.ctx().request_repaint();
            }
            EditorAction::SaveVersion => {
                match self.workspace.saveVersion(&editor.skill, &editor.versionNote) {
                    Ok(()) => {
                        editor.versionNote.clear();
                        editor.history = None;
                        self.notify(self.texts().versionSaved);
                    }
                    Err(error) => self.notifyError(&error),
                }
            }
            EditorAction::CompareVersion(index) => {
                if let Err(error) = self.compareVersion(index) {
                    self.notifyError(&error);
                }
            }
            EditorAction::AskRestore => self.openDialog(Dialog::Restore),
            EditorAction::AskReplace => {
                let form = ReplaceForm::new(editor.skill.clone());
                self.openDialog(Dialog::Replace(form));
            }
            EditorAction::AskAssistant => self.openDialog(Dialog::Assistant { wishes: String::new() }),
            EditorAction::CancelAssistant => editor.job = None,
            EditorAction::ApplyProposal => {
                if let Some(comparison) = editor.comparison.take() {
                    editor.text = diff::apply(&comparison.blocks);
                    if editor.isDirty() {
                        self.notify(self.texts().proposalApplied);
                    }
                }
            }
        }
    }

    pub(super) fn saveEditor(&mut self, force: bool) {
        let Some(editor) = &mut self.editor else { return };
        let busy = editor.job.is_some() || editor.comparison.is_some();
        if editor.skill.isReadOnly() || busy || (!editor.isDirty() && !force) {
            return;
        }
        let result = self.workspace.saveText(&editor.skill, &editor.loaded, &editor.textToSave(), force);
        match result {
            Ok(contents) => {
                editor.markSaved(contents);
                self.dialog = None;
                self.refresh();
                self.reloadEditorSkill();
                self.notify(self.texts().saved);
            }
            Err(CoreError::ChangedOnDisk) => self.openDialog(Dialog::ChangedOnDisk),
            Err(error) => self.notifyError(&error),
        }
    }

    /// El nombre o el comando pueden haber cambiado al guardar.
    fn reloadEditorSkill(&mut self) {
        if let Some(editor) = &mut self.editor
            && let Some(skill) = self.skills.iter().find(|skill| skill.file == editor.skill.file)
        {
            editor.skill = skill.clone();
        }
    }

    fn compareVersion(&mut self, index: usize) -> CoreResult<()> {
        let Some(editor) = &mut self.editor else { return Ok(()) };
        let Some(version) = editor.history.as_ref().and_then(|versions| versions.get(index)) else {
            return Ok(());
        };
        let text = displayed(&versionText(&editor.skill, version)?);
        let mainFile = editor.skill.file.file_name().unwrap_or_default();
        let otherFiles = self
            .workspace
            .changedFiles(&editor.skill, version)?
            .into_iter()
            .filter(|path| path.as_os_str() != mainFile)
            .collect();
        editor.comparison = Some(Comparison {
            blocks: diff::compare(&editor.text, &text),
            purpose: Purpose::Version { version: version.clone(), otherFiles },
        });
        Ok(())
    }

    pub(super) fn restoreVersion(&mut self) -> CoreResult<()> {
        let Some(editor) = &mut self.editor else { return Ok(()) };
        let Some(Comparison { purpose: Purpose::Version { version, .. }, .. }) = &editor.comparison else {
            return Ok(());
        };
        self.workspace.restore(&editor.skill, version)?;
        let tab = if version.number().is_some() { Tab::Versions } else { Tab::History };
        *editor = Editor::open(editor.skill.clone())?;
        editor.showTab(tab);
        Ok(())
    }

    /// Lanza la petición; devuelve el error si Claude Code no está instalado.
    pub(super) fn startAssistant(
        &mut self,
        ctx: &egui::Context,
        wishes: String,
    ) -> Result<(), AssistantError> {
        let program = (self.system.findClaude)().ok_or(AssistantError::NotInstalled)?;
        let language = self.config.language;
        let Some(editor) = &mut self.editor else { return Ok(()) };
        let findings = editor.issues().iter().map(|issue| issueText(language, &issue.kind)).collect();
        let request = Request { text: editor.text.clone(), wishes, findings, language };
        let repaint = ctx.clone();
        let folder = self.workspace.dataDir.join("assistant");
        editor.job = Some(assistant::start(program, folder, request, move || repaint.request_repaint()));
        Ok(())
    }

    fn pollAssistant(&mut self) {
        let Some(editor) = &mut self.editor else { return };
        let Some(result) = editor.job.as_ref().and_then(assistant::Job::poll) else { return };
        editor.job = None;
        match result {
            Ok(Proposal { text, summary }) => {
                let blocks = diff::compare(&editor.text, &text);
                if diff::hasChanges(&blocks) {
                    editor.comparison = Some(Comparison { blocks, purpose: Purpose::Proposal { summary } });
                } else {
                    self.notify(self.texts().noProposal);
                }
            }
            Err(error) => self.notifyFailure(assistantErrorText(self.config.language, &error)),
        }
    }
}
