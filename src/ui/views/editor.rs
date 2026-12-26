//! Editor de texto de una skill.

use eframe::egui::{self, Align, FontId, Layout, RichText, ScrollArea, TextEdit, Ui};

use crate::core::error::CoreResult;
use crate::core::skill::Skill;
use crate::core::storage::files::{self, displayPath};
use crate::ui::components::controls::{ButtonStyle, button};
use crate::ui::context::ViewContext;
use crate::ui::theme::{bold, regular};

const BOM: char = '\u{feff}';

pub struct Editor {
    pub skill: Skill,
    /// Contenido exacto del archivo al abrirlo o guardarlo.
    pub loaded: String,
    /// El mismo contenido tal y como se muestra, para saber si hay cambios.
    baseline: String,
    pub text: String,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum EditorAction {
    Back,
    Save,
    OpenFolder,
}

fn displayed(contents: &str) -> String {
    contents.trim_start_matches(BOM).replace("\r\n", "\n")
}

impl Editor {
    pub fn open(skill: Skill) -> CoreResult<Self> {
        let loaded = files::readText(&skill.file)?;
        let baseline = displayed(&loaded);
        Ok(Self { skill, text: baseline.clone(), baseline, loaded })
    }

    pub fn isDirty(&self) -> bool {
        self.text != self.baseline
    }

    /// Texto listo para guardar, con la marca BOM si el archivo la tenía.
    pub fn textToSave(&self) -> String {
        if self.loaded.starts_with(BOM) { format!("{BOM}{}", self.text) } else { self.text.clone() }
    }

    pub fn markSaved(&mut self, contents: String) {
        self.baseline = displayed(&contents);
        self.loaded = contents;
    }

    pub fn show(&mut self, ui: &mut Ui, context: &ViewContext<'_>) -> Option<EditorAction> {
        let ViewContext { palette, texts, home, .. } = *context;
        let readOnly = self.skill.isReadOnly();
        let mut action = None;
        ui.horizontal(|ui| {
            if button(ui, palette, texts.back, ButtonStyle::Outline).clicked() {
                action = Some(EditorAction::Back);
            }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if !readOnly {
                    let dirty = self.isDirty();
                    let save = ui
                        .add_enabled_ui(dirty, |ui| button(ui, palette, texts.save, ButtonStyle::Primary))
                        .inner;
                    if save.clicked() {
                        action = Some(EditorAction::Save);
                    }
                }
                if button(ui, palette, texts.openFolder, ButtonStyle::Outline).clicked() {
                    action = Some(EditorAction::OpenFolder);
                }
                let status = if readOnly {
                    texts.readOnly
                } else if self.isDirty() {
                    texts.unsaved
                } else {
                    ""
                };
                ui.label(RichText::new(status).color(palette.textMuted));
                ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                    ui.add(egui::Label::new(RichText::new(&self.skill.name).font(bold(22.0))).truncate());
                });
            });
        });
        let path = displayPath(&self.skill.file, home);
        ui.label(RichText::new(path).font(regular(13.5)).color(palette.textMuted));

        let height = ui.available_height();
        ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
            // Con `&str` el texto se puede seleccionar y copiar, pero no cambiar.
            let mut readable = self.text.as_str();
            let edit = if readOnly {
                TextEdit::multiline(&mut readable)
            } else {
                TextEdit::multiline(&mut self.text)
            };
            let response = ui.add(
                edit.id_salt("skillText")
                    .font(FontId::monospace(14.5))
                    .margin(egui::Margin::same(16))
                    .lock_focus(true)
                    .desired_width(f32::INFINITY)
                    .min_size(egui::vec2(0.0, height)),
            );
            response.widget_info(|| {
                egui::WidgetInfo::labeled(egui::Role::MultilineTextInput, !readOnly, &self.skill.command)
            });
        });
        action
    }
}
