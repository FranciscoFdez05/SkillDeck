//! Acciones de la ventana principal y de la skill elegida.

use std::path::Path;

use eframe::egui::{self, Ui};

use super::{SkillDeckApp, viewContext};
use crate::core::error::CoreError;
use crate::core::skill::{Origin, Skill};
use crate::ui::dialogs::{Dialog, NameChange, ReplaceForm};
use crate::ui::views::editor::{Editor, Tab};
use crate::ui::views::gallery::{GalleryAction, GalleryView, SkillAction};

impl SkillDeckApp {
    pub(super) fn drawGallery(&mut self, ui: &mut Ui) {
        let view = GalleryView {
            context: viewContext(&self.config, self.home.as_ref()),
            skills: &self.skills,
            conflicts: &self.conflicts,
            marks: &self.marks,
            usage: self.usage.as_ref(),
            uses: &self.uses,
            costs: &self.costs,
            workspace: &self.workspace,
            latestVersions: &self.latestVersions,
            selected: self.selected.as_ref(),
            reveal: std::mem::take(&mut self.reveal),
        };
        match view.show(ui, &mut self.filters, &mut self.config.sortOrder) {
            None => {}
            Some(GalleryAction::AddSkill) => self.openAddDialog(),
            Some(GalleryAction::Import) => self.chooseImport(),
            Some(GalleryAction::Settings) => self.openDialog(Dialog::Settings),
            Some(GalleryAction::Refresh) => self.reload(ui.ctx()),
            Some(GalleryAction::Cleanup) => self.openCleanup(),
            Some(GalleryAction::Trial) => self.openTrial(),
            Some(GalleryAction::Claude) => self.openClaude(None),
            Some(GalleryAction::Notes) => self.openNotes(),
            Some(GalleryAction::OpenBackups) => self.openBackups(),
            Some(GalleryAction::BackupAll) => self.backupAll(),
            Some(GalleryAction::RestoreBackup) => self.openRestore(),
            Some(GalleryAction::Licenses) => self.openDialog(Dialog::Licenses),
            Some(GalleryAction::CheckUpdates) => self.checkUpdates(ui.ctx()),
            Some(GalleryAction::About) => self.openDialog(Dialog::About),
            Some(GalleryAction::Quit) => ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close),
            Some(GalleryAction::SortChanged) => self.saveConfig(),
            Some(GalleryAction::Skill(index, action)) => self.handleSkill(ui.ctx(), index, action),
        }
    }

    pub(super) fn handleSkill(&mut self, ctx: &egui::Context, index: usize, action: SkillAction) {
        let skill = self.skills[index].clone();
        self.selected = Some(skill.file.clone());
        match action {
            SkillAction::Select => {}
            SkillAction::Edit => match Editor::open(skill) {
                Ok(editor) => self.editor = Some(editor),
                Err(error) => self.notifyError(&error),
            },
            SkillAction::ShowVersions => match Editor::open(skill) {
                Ok(mut editor) => {
                    editor.showTab(Tab::Versions);
                    self.editor = Some(editor);
                }
                Err(error) => self.notifyError(&error),
            },
            SkillAction::Replace => self.openDialog(Dialog::Replace(ReplaceForm::new(skill))),
            SkillAction::OpenFolder => self.openFolder(&skill.folder),
            SkillAction::CopyCommand => {
                ctx.copy_text(skill.command);
                self.notify(self.texts().commandCopied);
            }
            SkillAction::Duplicate => {
                let name = self.freeName(&skill);
                self.openDialog(Dialog::Name { skill, name, change: NameChange::Duplicate });
            }
            SkillAction::Rename => {
                let name = skill.shortName().to_owned();
                self.openDialog(Dialog::Name { skill, name, change: NameChange::Rename });
            }
            SkillAction::Copy => self.openDialog(Dialog::Transfer { skill, level: 0, moving: false }),
            SkillAction::Move => self.openDialog(Dialog::Transfer { skill, level: 0, moving: true }),
            SkillAction::Toggle => self.toggle(&skill),
            SkillAction::Favorite => self.toggleFavorite(&skill),
            SkillAction::Tags => self.openTags(skill, index),
            SkillAction::Export => self.openExport(skill),
            SkillAction::ShowUsage => {
                let detail = self.usageDetail(index);
                self.openDialog(Dialog::Usage { skill, detail });
            }
            SkillAction::Delete => self.openDialog(Dialog::Delete { skill }),
            SkillAction::ShowConflicts => {
                let others = self.conflicts[index]
                    .iter()
                    .map(|conflict| (self.skills[conflict.other].clone(), *conflict))
                    .collect();
                self.openDialog(Dialog::Conflicts { skill, others });
            }
        }
    }

    pub(super) fn openBackups(&mut self) {
        let folder = self.workspace.dataDir.join("backups");
        let _ = std::fs::create_dir_all(&folder);
        self.openFolder(&folder);
    }

    pub(super) fn openFolder(&mut self, folder: &Path) {
        if let Err(error) = (self.system.openFolder)(folder) {
            self.notifyError(&CoreError::io(folder, error));
        }
    }

    /// Primer nombre libre con la forma `nombre-2`, `nombre-3`...
    pub(super) fn freeName(&self, skill: &Skill) -> String {
        let base: String = skill.shortName().chars().take(56).collect();
        (2..)
            .map(|number| format!("{base}-{number}"))
            .find(|name| !self.skills.iter().any(|other| other.shortName() == name))
            .unwrap_or_default()
    }

    pub(super) fn toggle(&mut self, skill: &Skill) {
        let result = self.workspace.setEnabled(skill, !skill.enabled);
        self.refresh();
        match result {
            Ok(()) => {
                let texts = self.texts();
                let mut text = if skill.enabled { texts.nowDisabled } else { texts.nowEnabled }.to_owned();
                // Los ajustes personales también valen dentro de los proyectos.
                let shared = skill.origin == Origin::Personal
                    && self
                        .skills
                        .iter()
                        .any(|other| matches!(other.origin, Origin::Project(_)) && other.key == skill.key);
                if shared {
                    text = format!("{text}. {}", texts.sharedKey);
                }
                self.notify(text);
            }
            Err(error) => self.notifyError(&error),
        }
    }
}
