//! Diálogo de ajustes.

use eframe::egui::{self, ScrollArea, Ui};

use super::{DialogAction, DialogView};
use crate::core::storage::config::{Language, ThemeChoice};
use crate::core::storage::files::displayPath;
use crate::ui::components::controls::{ButtonStyle, button, chip};
use crate::ui::context::ViewContext;

impl DialogView<'_> {
    pub(super) fn settings(&self, ui: &mut Ui) -> Option<DialogAction> {
        let ViewContext { palette, texts, language, home } = self.context;
        let mut action = None;
        self.title(ui, texts.settings);
        self.fieldLabel(ui, texts.language);
        ui.horizontal(|ui| {
            for (value, label) in [(Language::Spanish, "Español"), (Language::English, "English")] {
                if chip(ui, palette, label, language == value).clicked() {
                    action = Some(DialogAction::SetLanguage(value));
                }
            }
        });
        self.fieldLabel(ui, texts.theme);
        ui.horizontal(|ui| {
            for (value, label) in [(ThemeChoice::Dark, texts.dark), (ThemeChoice::Light, texts.light)] {
                if chip(ui, palette, label, self.config.theme == value).clicked() {
                    action = Some(DialogAction::SetTheme(value));
                }
            }
        });
        self.fieldLabel(ui, texts.projects);
        if self.config.projects.is_empty() {
            self.hint(ui, texts.noProjects);
        }
        ScrollArea::vertical().max_height(180.0).show(ui, |ui| {
            for project in &self.config.projects {
                ui.push_id(project, |ui| {
                    ui.horizontal(|ui| {
                        if ui.button(texts.remove).clicked() {
                            action = Some(DialogAction::RemoveProject(project.clone()));
                        }
                        ui.add(egui::Label::new(displayPath(project, home)).truncate());
                    });
                });
            }
        });
        if !self.config.projects.is_empty() {
            self.hint(ui, texts.projectNote);
        }
        if button(ui, palette, texts.addProject, ButtonStyle::Outline).clicked() {
            action = Some(DialogAction::AddProject);
        }
        self.showError(ui);
        self.fieldLabel(ui, texts.backups);
        ui.horizontal(|ui| {
            if ui.button(texts.openFolder).clicked() {
                action = Some(DialogAction::OpenBackups);
            }
            ui.add(egui::Label::new(displayPath(&self.dataDir.join("backups"), home)).truncate());
        });
        ui.separator();
        self.hint(ui, &format!("SkillDeck {} · {}", env!("CARGO_PKG_VERSION"), texts.notOfficial));
        self.closeFooter(ui).or(action)
    }
}
