//! Acciones de la galería y de sus tarjetas.

use std::path::Path;

use eframe::egui::{self, Ui};

use super::{SkillDeckApp, viewContext};
use crate::core::error::CoreError;
use crate::core::skill::{Origin, Skill};
use crate::ui::components::card::CardAction;
use crate::ui::dialogs::{Dialog, NameChange};
use crate::ui::views::editor::Editor;
use crate::ui::views::gallery::{GalleryAction, GalleryView};

impl SkillDeckApp {
    pub(super) fn drawGallery(&mut self, ui: &mut Ui) {
        let view = GalleryView {
            context: viewContext(&self.config, self.home.as_ref()),
            skills: &self.skills,
            conflicts: &self.conflicts,
            marks: &self.marks,
            usage: self.usage.as_ref(),
            uses: &self.uses,
            selected: self.selected.as_ref(),
            reveal: std::mem::take(&mut self.reveal),
            logo: &self.logo,
        };
        match view.show(ui, &mut self.filters, &mut self.config.sortOrder) {
            None => {}
            Some(GalleryAction::AddSkill) => self.openAddDialog(),
            Some(GalleryAction::Import) => self.chooseImport(),
            Some(GalleryAction::Settings) => self.openDialog(Dialog::Settings),
            Some(GalleryAction::SortChanged) => self.saveConfig(),
            Some(GalleryAction::Card(index, action)) => self.handleCard(ui.ctx(), index, action),
        }
    }

    pub(super) fn handleCard(&mut self, ctx: &egui::Context, index: usize, action: CardAction) {
        let skill = self.skills[index].clone();
        self.selected = Some(skill.file.clone());
        match action {
            CardAction::Select => {}
            CardAction::Edit => match Editor::open(skill) {
                Ok(editor) => self.editor = Some(editor),
                Err(error) => self.notifyError(&error),
            },
            CardAction::OpenFolder => self.openFolder(&skill.folder),
            CardAction::CopyCommand => {
                ctx.copy_text(skill.command);
                self.notify(self.texts().commandCopied);
            }
            CardAction::Duplicate => {
                let name = self.freeName(&skill);
                self.openDialog(Dialog::Name { skill, name, change: NameChange::Duplicate });
            }
            CardAction::Rename => {
                let name = skill.shortName().to_owned();
                self.openDialog(Dialog::Name { skill, name, change: NameChange::Rename });
            }
            CardAction::Copy => self.openDialog(Dialog::Transfer { skill, level: 0, moving: false }),
            CardAction::Move => self.openDialog(Dialog::Transfer { skill, level: 0, moving: true }),
            CardAction::Toggle => self.toggle(&skill),
            CardAction::Favorite => self.toggleFavorite(&skill),
            CardAction::Tags => self.openTags(skill, index),
            CardAction::Export => self.openExport(skill),
            CardAction::ShowUsage => {
                let detail = self.usageDetail(index);
                self.openDialog(Dialog::Usage { skill, detail });
            }
            CardAction::Delete => self.openDialog(Dialog::Delete { skill }),
            CardAction::ShowConflicts => {
                let others = self.conflicts[index]
                    .iter()
                    .map(|conflict| (self.skills[conflict.other].clone(), *conflict))
                    .collect();
                self.openDialog(Dialog::Conflicts { skill, others });
            }
        }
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
