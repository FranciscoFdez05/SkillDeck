//! Diálogo de ajustes.

use eframe::egui::{self, Align, Layout, ScrollArea, Ui};

use super::{DialogAction, DialogView};
use crate::core::storage::config::{Language, ThemeChoice};
use crate::core::storage::files::displayPath;
use crate::ui::components::controls::{ButtonStyle, chip, smallButton};
use crate::ui::context::ViewContext;

impl DialogView<'_> {
    pub(super) fn settings(&self, ui: &mut Ui) -> Option<DialogAction> {
        let ViewContext { palette, texts, language, home } = self.context;
        let mut action = None;
        self.title(ui, texts.settings);
        ui.horizontal(|ui| {
            self.rowLabel(ui, texts.language);
            for (value, label) in [(Language::Spanish, "Español"), (Language::English, "English")] {
                if chip(ui, palette, label, language == value).clicked() {
                    action = Some(DialogAction::SetLanguage(value));
                }
            }
        });
        ui.horizontal(|ui| {
            self.rowLabel(ui, texts.theme);
            for (value, label) in [(ThemeChoice::Dark, texts.dark), (ThemeChoice::Light, texts.light)] {
                if chip(ui, palette, label, self.config.theme == value).clicked() {
                    action = Some(DialogAction::SetTheme(value));
                }
            }
        });
        ui.separator();
        if self.titleWithButton(ui, texts.projects, texts.addProject) {
            action = Some(DialogAction::AddProject);
        }
        if self.config.projects.is_empty() {
            self.hint(ui, texts.noProjects);
        }
        ScrollArea::vertical().max_height(170.0).show(ui, |ui| {
            for project in &self.config.projects {
                ui.push_id(project, |ui| {
                    if self.pathWithButton(ui, &displayPath(project, home), texts.remove) {
                        action = Some(DialogAction::RemoveProject(project.clone()));
                    }
                });
            }
        });
        if !self.config.projects.is_empty() {
            self.hint(ui, texts.projectNote);
        }
        self.showError(ui);
        ui.separator();
        if self.titleWithButton(ui, texts.backups, texts.openFolder) {
            action = Some(DialogAction::OpenBackups);
        }
        self.hint(ui, &displayPath(&self.dataDir.join("backups"), home));
        ui.separator();
        self.hint(ui, &format!("SkillDeck {} · {}", env!("CARGO_PKG_VERSION"), texts.notOfficial));
        self.closeFooter(ui).or(action)
    }

    /// Nombre del ajuste en una columna de ancho fijo.
    fn rowLabel(&self, ui: &mut Ui, text: &str) {
        let start = ui.cursor().left();
        self.fieldLabel(ui, text);
        ui.add_space((start + 90.0 - ui.cursor().left()).max(0.0));
    }

    /// Título de apartado con un botón a la derecha; devuelve si se pulsó.
    fn titleWithButton(&self, ui: &mut Ui, title: &str, label: &str) -> bool {
        self.rowWithButton(ui, label, |ui| self.fieldLabel(ui, title))
    }

    fn pathWithButton(&self, ui: &mut Ui, path: &str, label: &str) -> bool {
        self.rowWithButton(ui, label, |ui| {
            ui.add(egui::Label::new(path).truncate());
        })
    }

    fn rowWithButton(&self, ui: &mut Ui, label: &str, content: impl FnOnce(&mut Ui)) -> bool {
        ui.horizontal(|ui| {
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let clicked = smallButton(ui, self.context.palette, label, ButtonStyle::Outline).clicked();
                ui.with_layout(Layout::left_to_right(Align::Center), content);
                clicked
            })
            .inner
        })
        .inner
    }
}
