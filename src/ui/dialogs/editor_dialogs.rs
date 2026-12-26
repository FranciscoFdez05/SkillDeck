//! Partes de los diálogos relacionadas con el contenido de una skill.

use eframe::egui::{TextEdit, Ui};

use super::{DialogAction, DialogView};
use crate::core::skill::templates::Template;
use crate::ui::components::controls::{ButtonStyle, dropdown};

impl DialogView<'_> {
    pub(super) fn templatePicker(&self, ui: &mut Ui, template: &mut Template) {
        let texts = self.context.texts;
        self.fieldLabel(ui, texts.template);
        dropdown(ui, texts.template, template, &Template::ALL, |template| match template {
            Template::Blank => texts.templateBlank,
            Template::ManualTask => texts.templateTask,
            Template::Reference => texts.templateReference,
            Template::Research => texts.templateResearch,
        });
    }

    /// Avisa de que gasta cuota antes de llamar a Claude.
    pub(super) fn assistant(&self, ui: &mut Ui, wishes: &mut String) -> Option<DialogAction> {
        let texts = self.context.texts;
        self.title(ui, texts.improve);
        ui.label(texts.assistantCost);
        ui.label(texts.assistantPrivacy);
        let label = ui.label(texts.assistantWishes);
        let edit = TextEdit::multiline(wishes).id_salt("wishes").desired_rows(3).desired_width(f32::INFINITY);
        ui.add(edit).labelled_by(label.id);
        self.showError(ui);
        self.footer(ui, texts.assistantStart, ButtonStyle::Primary, false, true).map(|confirmed| {
            if confirmed {
                DialogAction::StartAssistant { wishes: wishes.clone() }
            } else {
                DialogAction::Close
            }
        })
    }

    pub(super) fn restore(&self, ui: &mut Ui) -> Option<DialogAction> {
        let texts = self.context.texts;
        self.title(ui, texts.restoreQuestion);
        ui.label(texts.restoreDetail);
        self.showError(ui);
        self.footer(ui, texts.restore, ButtonStyle::Primary, false, true)
            .map(|confirmed| if confirmed { DialogAction::RestoreVersion } else { DialogAction::Close })
    }
}
