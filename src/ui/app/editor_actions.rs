//! Acciones del editor.

use eframe::egui::Ui;

use super::{SkillDeckApp, viewContext};
use crate::core::error::CoreError;
use crate::ui::dialogs::{Dialog, Leave};
use crate::ui::views::editor::EditorAction;

impl SkillDeckApp {
    pub(super) fn drawEditor(&mut self, ui: &mut Ui) {
        let context = viewContext(&self.config, self.home.as_ref());
        let Some(editor) = &mut self.editor else { return };
        match editor.show(ui, &context) {
            None => {}
            Some(EditorAction::Save) => self.saveEditor(false),
            Some(EditorAction::OpenFolder) => {
                let folder = editor.skill.folder.clone();
                self.openFolder(&folder);
            }
            Some(EditorAction::Back) => {
                if editor.isDirty() {
                    self.openDialog(Dialog::Unsaved { leave: Leave::ToGallery });
                } else {
                    self.editor = None;
                    self.refresh();
                }
            }
        }
    }

    pub(super) fn saveEditor(&mut self, force: bool) {
        let Some(editor) = &mut self.editor else { return };
        if editor.skill.isReadOnly() || (!editor.isDirty() && !force) {
            return;
        }
        let result = self.workspace.saveText(&editor.skill, &editor.loaded, &editor.textToSave(), force);
        match result {
            Ok(contents) => {
                editor.markSaved(contents);
                self.dialog = None;
                self.refresh();
                self.notify(self.texts().saved);
            }
            Err(CoreError::ChangedOnDisk) => self.openDialog(Dialog::ChangedOnDisk),
            Err(error) => self.notifyError(&error),
        }
    }
}
