//! Diálogos de añadir una skill y de sus etiquetas.

use eframe::egui::{Frame, Key, RichText, ScrollArea, Stroke, TextEdit, Ui};

use super::{AddForm, DialogAction, DialogView, TagsForm, levels};
use crate::core::skill::{draft, frontmatter};
use crate::core::storage::marks::cleanTag;
use crate::ui::components::controls::{ButtonStyle, chip, smallButton};
use crate::ui::context::ViewContext;
use crate::ui::theme::bold;

impl DialogView<'_> {
    pub(super) fn add(&self, ui: &mut Ui, form: &mut AddForm) -> Option<DialogAction> {
        let texts = self.context.texts;
        self.title(ui, texts.addSkill);
        let entered = self.nameField(ui, &mut form.name);
        let options = levels(self.config);
        self.levelPicker(ui, &options, &mut form.level);
        ui.add_space(2.0);
        ui.horizontal(|ui| {
            for (upload, label) in [(false, texts.write), (true, texts.upload)] {
                if chip(ui, self.context.palette, label, form.upload == upload).clicked() {
                    form.upload = upload;
                }
            }
        });
        if form.upload {
            return self.upload(ui);
        }
        let replacing = form.conflict.as_ref() == Some(&(form.name.clone(), form.level));
        // Deja sitio para lo que hay encima y para los botones.
        let height = Self::scrollHeight(ui, if replacing { 410.0 } else { 340.0 });
        ScrollArea::vertical().max_height(height).show(ui, |ui| {
            ui.set_max_width(ui.available_width() - 14.0);
            let label = ui.label(RichText::new(texts.content).font(bold(14.0)));
            let edit = TextEdit::multiline(&mut form.content)
                .id_salt("content")
                .code_editor()
                .hint_text(texts.contentHint)
                .desired_rows(9)
                .desired_width(f32::INFINITY);
            if ui.add(edit).labelled_by(label.id).changed() {
                form.propose();
            }
            if form.content.trim().is_empty() {
                self.templatePicker(ui, &mut form.template);
            }
            self.descriptionField(ui, &mut form.description);
            if frontmatter::readMetadata(form.content.trim_start()).invalid {
                ui.label(RichText::new(texts.headerBroken).color(self.context.palette.danger));
            }
        });
        self.showError(ui);
        self.placeFooter(ui, texts.create, replacing, entered, !form.name.is_empty()).map(|confirmed| {
            if confirmed {
                let level = options[form.level.min(options.len() - 1)].clone();
                DialogAction::Create { level, replace: replacing }
            } else {
                DialogAction::Close
            }
        })
    }

    fn upload(&self, ui: &mut Ui) -> Option<DialogAction> {
        let ViewContext { palette, texts, .. } = self.context;
        let hovering = ui.input(|input| !input.raw.hovered_files.is_empty());
        let mut action = None;
        let edge = if hovering { palette.cardBorderActive } else { palette.outline };
        Frame::new()
            .fill(palette.field)
            .stroke(Stroke::new(if hovering { 2.0 } else { 1.0 }, edge))
            .corner_radius(10)
            .inner_margin(18.0)
            .show(ui, |ui| {
                ui.vertical_centered(|ui| {
                    ui.label(RichText::new(texts.dropHere).font(bold(15.0)));
                    self.hint(ui, texts.dropHelp);
                    ui.add_space(4.0);
                    if smallButton(ui, palette, texts.chooseFile, ButtonStyle::Primary).clicked() {
                        action = Some(DialogAction::ChooseFile);
                    }
                });
            });
        self.showError(ui);
        action.or(self.cancelFooter(ui))
    }

    pub(super) fn descriptionField(&self, ui: &mut Ui, description: &mut String) {
        let label = ui.label(RichText::new(self.context.texts.description).font(bold(14.0)));
        let edit = TextEdit::multiline(description).id_salt("description").desired_rows(2);
        ui.add(edit.desired_width(f32::INFINITY)).labelled_by(label.id);
        self.hint(ui, self.context.texts.descriptionHelp);
    }

    /// Confirmar una skill nueva. Si ya existe otra igual, antes pregunta.
    pub(super) fn placeFooter(
        &self,
        ui: &mut Ui,
        confirm: &str,
        replacing: bool,
        entered: bool,
        enabled: bool,
    ) -> Option<bool> {
        let texts = self.context.texts;
        if replacing {
            ui.label(RichText::new(texts.replaceQuestion).color(self.context.palette.danger));
            // Intro no basta para reemplazar.
            return self.footer(ui, texts.replace, ButtonStyle::Danger, false, enabled);
        }
        self.footer(ui, confirm, ButtonStyle::Primary, entered, enabled)
    }

    pub(super) fn tags(&self, ui: &mut Ui, form: &mut TagsForm) -> Option<DialogAction> {
        let texts = self.context.texts;
        self.title(ui, &format!("{}: {}", texts.tags, form.skill.name));
        if !form.known.is_empty() {
            self.hint(ui, texts.tagsHelp);
            let height = Self::scrollHeight(ui, 260.0).min(220.0);
            ScrollArea::vertical().max_height(height).show(ui, |ui| {
                ui.horizontal_wrapped(|ui| {
                    for tag in &form.known {
                        let selected = form.selected.contains(tag);
                        if chip(ui, self.context.palette, tag, selected).clicked()
                            && !form.selected.remove(tag)
                        {
                            form.selected.insert(tag.clone());
                        }
                    }
                });
            });
        }
        let label = ui.label(RichText::new(texts.newTag).font(bold(14.0)));
        ui.horizontal(|ui| {
            let width = ui.available_width() - 110.0;
            let edit = TextEdit::singleline(&mut form.input).id_salt("tag").desired_width(width);
            let response = ui.add(edit).labelled_by(label.id);
            let entered = response.lost_focus() && ui.input(|input| input.key_pressed(Key::Enter));
            let added = smallButton(ui, self.context.palette, texts.add, ButtonStyle::Outline).clicked();
            if entered || added {
                form.commit();
                response.request_focus();
            }
        });
        self.showError(ui);
        self.footer(ui, texts.save, ButtonStyle::Primary, false, true).map(|confirmed| {
            if confirmed {
                // Lo que quedó escrito sin pulsar "Añadir" también cuenta.
                form.commit();
                DialogAction::SetTags { id: form.skill.id(), tags: form.selected.clone() }
            } else {
                DialogAction::Close
            }
        })
    }
}

impl AddForm {
    /// Rellena el nombre y la descripción a partir del contenido, sin pisar lo
    /// que ya se haya escrito a mano.
    fn propose(&mut self) {
        if self.description == self.proposed {
            self.proposed = draft::proposeDescription(&self.content);
            self.description.clone_from(&self.proposed);
        }
        if self.name.is_empty() {
            self.name = draft::proposeName(&self.content).unwrap_or_default();
        }
    }
}

impl TagsForm {
    /// Pasa lo escrito a la lista. Las comas separan varias etiquetas.
    fn commit(&mut self) {
        for written in std::mem::take(&mut self.input).split(',') {
            if let Some(tag) = cleanTag(written, self.known.iter().map(String::as_str)) {
                self.known.insert(tag.clone());
                self.selected.insert(tag);
            }
        }
    }
}
