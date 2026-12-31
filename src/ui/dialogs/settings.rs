//! Diálogo de ajustes.

use std::sync::LazyLock;

use eframe::egui::{self, Align, Layout, RichText, ScrollArea, Sense, TextStyle, Ui, vec2};

use super::{DialogAction, DialogView};
use crate::core::storage::config::{Language, ThemeChoice};
use crate::core::storage::files::displayPath;
use crate::ui::components::controls::{ButtonStyle, button, groupBox, segmented};
use crate::ui::components::icons::{self, Icon};
use crate::ui::components::theme_card::themeCard;
use crate::ui::context::ViewContext;

/// Ancho de cada tarjeta de tema.
const CARD_WIDTH: f32 = 148.0;
const CARD_GAP: f32 = 12.0;

impl DialogView<'_> {
    pub(super) fn settings(&self, ui: &mut Ui) -> Option<DialogAction> {
        self.title(ui, self.context.texts.settings);
        // En ventanas bajas se desplaza el contenido y el botón de cerrar sigue a la vista.
        let maxHeight = (ui.ctx().content_rect().height() - 130.0).max(120.0);
        let action = ScrollArea::vertical().max_height(maxHeight).show(ui, |ui| self.sections(ui)).inner;
        self.closeFooter(ui).or(action)
    }

    fn sections(&self, ui: &mut Ui) -> Option<DialogAction> {
        let ViewContext { palette, texts, language, home } = self.context;
        let mut action = None;
        groupBox(ui, palette, texts.general, |ui| {
            self.settingRow(ui, texts.language, |ui| {
                let options = [(Language::Spanish, "Español"), (Language::English, "English")];
                let width = CARD_WIDTH * 2.0 + CARD_GAP;
                if let Some(value) = segmented(ui, palette, &options, language, width) {
                    action = Some(DialogAction::SetLanguage(value));
                }
            });
            ui.add_space(8.0);
            self.settingRow(ui, texts.theme, |ui| {
                ui.spacing_mut().item_spacing.x = CARD_GAP;
                for (value, label) in [(ThemeChoice::Light, texts.light), (ThemeChoice::Dark, texts.dark)] {
                    let selected = self.config.theme == value;
                    if themeCard(ui, palette, value, label, selected, CARD_WIDTH).clicked() {
                        action = Some(DialogAction::SetTheme(value));
                    }
                }
            });
        });
        groupBox(ui, palette, texts.projects, |ui| {
            for project in &self.config.projects {
                ui.push_id(project, |ui| {
                    if self.pathWithButton(ui, &displayPath(project, home), texts.remove) {
                        action = Some(DialogAction::RemoveProject(project.clone()));
                    }
                });
            }
            if !self.config.projects.is_empty() {
                ui.separator();
            }
            let note = if self.config.projects.is_empty() { texts.noProjects } else { texts.projectNote };
            let add = self.withButton(ui, texts.addProject, |ui| self.hint(ui, note));
            if add {
                action = Some(DialogAction::AddProject);
            }
            self.showError(ui);
        });
        groupBox(ui, palette, texts.updates, |ui| {
            let mut enabled = self.config.checkUpdates;
            if ui.checkbox(&mut enabled, texts.updateOnStart).changed() {
                action = Some(DialogAction::SetCheckUpdates(enabled));
            }
            if self.withButton(ui, texts.updateCheckNow, |ui| self.hint(ui, texts.updateOnStartHelp)) {
                action = Some(DialogAction::CheckUpdates);
            }
        });
        groupBox(ui, palette, texts.backups, |ui| {
            let folder = displayPath(&self.dataDir.join("backups"), home);
            if self.pathWithButton(ui, &folder, texts.openFolder) {
                action = Some(DialogAction::OpenBackups);
            }
        });
        action
    }

    pub(super) fn about(&self, ui: &mut Ui) -> Option<DialogAction> {
        let texts = self.context.texts;
        self.title(ui, texts.about);
        ui.label(concat!("SkillDeck ", env!("CARGO_PKG_VERSION")));
        self.hint(ui, texts.notOfficial);
        self.closeFooter(ui)
    }

    /// Licencia de SkillDeck y las de los componentes que lleva dentro.
    pub(super) fn licenses(&self, ui: &mut Ui) -> Option<DialogAction> {
        static LINES: LazyLock<Vec<&str>> = LazyLock::new(|| {
            let own = include_str!("../../../LICENSE").lines();
            own.chain(["", ""]).chain(include_str!("../../../THIRD-PARTY-NOTICES.txt").lines()).collect()
        });
        self.title(ui, self.context.texts.licenses);
        let maxHeight = (ui.ctx().content_rect().height() - 150.0).clamp(120.0, 460.0);
        let rowHeight = ui.text_style_height(&TextStyle::Monospace);
        // Son miles de líneas: solo se dibujan las que se ven.
        ScrollArea::both().max_height(maxHeight).auto_shrink([false, true]).show_rows(
            ui,
            rowHeight,
            LINES.len(),
            |ui, rows| {
                for line in &LINES[rows] {
                    ui.add(egui::Label::new(RichText::new(*line).monospace()).extend());
                }
            },
        );
        self.closeFooter(ui)
    }

    /// Nombre del ajuste a la izquierda y sus opciones a la derecha.
    fn settingRow(&self, ui: &mut Ui, label: &str, content: impl FnOnce(&mut Ui)) {
        ui.horizontal_top(|ui| {
            let start = ui.cursor().left();
            // El nombre queda a la altura de la primera línea de opciones.
            ui.allocate_ui_with_layout(vec2(80.0, 28.0), Layout::left_to_right(Align::Center), |ui| {
                self.fieldLabel(ui, label);
            });
            ui.add_space((start + 90.0 - ui.cursor().left()).max(0.0));
            content(ui);
        });
    }

    /// Ruta con un botón a la derecha; devuelve si se pulsó.
    fn pathWithButton(&self, ui: &mut Ui, path: &str, label: &str) -> bool {
        self.withButton(ui, label, |ui| {
            let (icon, _) = ui.allocate_exact_size(vec2(16.0, 16.0), Sense::hover());
            icons::paint(ui.painter(), icon.center(), Icon::Folder, 14.0, self.context.palette.textMuted);
            ui.add(egui::Label::new(path).truncate());
        })
    }

    /// Contenido con un botón a la derecha; devuelve si se pulsó.
    fn withButton(&self, ui: &mut Ui, label: &str, content: impl FnOnce(&mut Ui)) -> bool {
        ui.horizontal(|ui| {
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let clicked = button(ui, self.context.palette, label, ButtonStyle::Outline).clicked();
                ui.with_layout(Layout::left_to_right(Align::Center), content);
                clicked
            })
            .inner
        })
        .inner
    }
}
