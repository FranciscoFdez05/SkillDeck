//! Diálogo de sustituir el contenido de una skill que ya existe.

use eframe::egui::{RichText, ScrollArea, TextEdit, Ui};

use super::{DialogAction, DialogView, ReplaceForm};
use crate::core::skill::frontmatter;
use crate::ui::components::controls::{ButtonStyle, button, radio};

impl DialogView<'_> {
    pub(super) fn replaceContents(&self, ui: &mut Ui, form: &mut ReplaceForm) -> Option<DialogAction> {
        let texts = self.context.texts;
        self.title(ui, &format!("{}: {}", texts.replaceContents, form.skill.name));
        ui.horizontal(|ui| {
            for (upload, label) in [(false, texts.paste), (true, texts.upload)] {
                if radio(ui, self.context.palette, label, form.upload == upload).clicked() {
                    form.upload = upload;
                }
            }
        });
        let mut action = None;
        let ready = if form.upload {
            if form.package.is_none() {
                return self.upload(ui);
            }
            action = self.replacementFiles(ui, form);
            true
        } else {
            self.replacementText(ui, &mut form.content);
            !form.content.trim().is_empty()
        };
        self.hint(ui, texts.updateBackup);
        self.showError(ui);
        let confirmed = self.footer(ui, texts.replace, ButtonStyle::Primary, false, ready);
        action.or(confirmed.map(
            |confirmed| {
                if confirmed { DialogAction::ReplaceContents } else { DialogAction::Close }
            },
        ))
    }

    fn replacementText(&self, ui: &mut Ui, content: &mut String) {
        let texts = self.context.texts;
        let label = ui.label(texts.content);
        let height = Self::scrollHeight(ui, 330.0);
        ScrollArea::vertical().max_height(height).show(ui, |ui| {
            ui.set_max_width(ui.available_width() - 14.0);
            let edit = TextEdit::multiline(content)
                .id_salt("replacement")
                .code_editor()
                .hint_text(texts.pasteHint)
                .desired_rows(12)
                .desired_width(f32::INFINITY);
            ui.add(edit).labelled_by(label.id);
        });
        self.hint(ui, texts.pasteHelp);
        self.brokenHeader(ui, frontmatter::readMetadata(content.trim_start()).invalid);
    }

    /// Lo que trae el archivo elegido y lo que se perdería.
    fn replacementFiles(&self, ui: &mut Ui, form: &mut ReplaceForm) -> Option<DialogAction> {
        let texts = self.context.texts;
        let ReplaceForm { package: Some(package), removed, shown, .. } = form else { return None };
        self.hint(ui, if package.wholeFolder { texts.wholeFolderHelp } else { texts.pasteHelp });
        let height = Self::scrollHeight(ui, 330.0);
        ScrollArea::vertical().max_height(height).auto_shrink([false, true]).show(ui, |ui| {
            ui.set_max_width(ui.available_width() - 14.0);
            self.riskList(ui, &package.risks.iter().collect::<Vec<_>>());
            self.brokenHeader(ui, package.invalidHeader);
            if !removed.is_empty() {
                ui.separator();
                ui.label(RichText::new(texts.removedFiles).color(self.context.palette.danger));
                for path in removed.iter() {
                    self.hint(ui, path);
                }
            }
            ui.separator();
            self.fileList(ui, package, shown);
        });
        button(ui, self.context.palette, texts.chooseFile, ButtonStyle::Outline)
            .clicked()
            .then_some(DialogAction::ChooseFile)
    }

    fn brokenHeader(&self, ui: &mut Ui, invalid: bool) {
        if invalid {
            ui.label(RichText::new(self.context.texts.headerBroken).color(self.context.palette.danger));
        }
    }
}
