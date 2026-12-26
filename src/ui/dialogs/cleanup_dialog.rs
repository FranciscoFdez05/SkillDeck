//! Diálogo de limpieza.

use eframe::egui::{Align, Checkbox, Label, Layout, RichText, ScrollArea, TextWrapMode, Ui};

use super::{CleanupForm, DialogAction, DialogView};
use crate::core::cleanup::{Candidate, History};
use crate::ui::components::controls::{ButtonStyle, button};
use crate::ui::i18n::{cleanupText, originLabel};
use crate::ui::theme::regular;

impl DialogView<'_> {
    pub(super) fn cleanup(&self, ui: &mut Ui, form: &mut CleanupForm) -> Option<DialogAction> {
        let texts = self.context.texts;
        self.title(ui, texts.cleanup);
        let note = match form.history {
            History::Since(_) => None,
            History::Loading => Some(texts.usageLoading),
            History::Unknown => Some(texts.cleanupUnknown),
            History::TooShort => Some(texts.cleanupTooShort),
        };
        if form.candidates.is_empty() {
            ui.label(texts.cleanupEmpty);
            if let Some(note) = note {
                self.hint(ui, note);
            }
            self.showError(ui);
            return self.closeFooter(ui);
        }
        ui.label(texts.cleanupHelp);
        if let Some(note) = note {
            self.hint(ui, note);
        }
        ui.horizontal(|ui| {
            for (label, value) in [(texts.selectAll, true), (texts.selectNone, false)] {
                if button(ui, self.context.palette, label, ButtonStyle::Outline).clicked() {
                    for (selected, found) in form.selected.iter_mut().zip(&form.candidates) {
                        *selected = value && !found.sharesKey;
                    }
                }
            }
        });
        ui.separator();
        let mut action = None;
        let reserved = if self.error.is_some() { 320.0 } else { 250.0 };
        ScrollArea::vertical().max_height(Self::scrollHeight(ui, reserved)).auto_shrink([false, true]).show(
            ui,
            |ui| {
                // Margen para que la barra de desplazamiento no tape los botones.
                ui.set_max_width(ui.available_width() - 14.0);
                for (index, (found, selected)) in form.candidates.iter().zip(&mut form.selected).enumerate() {
                    if index > 0 {
                        ui.separator();
                    }
                    if ui.push_id(index, |ui| self.candidate(ui, found, selected)).inner {
                        action = Some(DialogAction::ShowSkill(found.skill.file.clone()));
                    }
                }
            },
        );
        ui.separator();
        self.showError(ui);
        let count = form.selected.iter().filter(|selected| **selected).count();
        let confirm = format!("{} ({count})", texts.disable);
        self.footer(ui, &confirm, ButtonStyle::Primary, false, count > 0)
            .map(|confirmed| if confirmed { DialogAction::DisableSelected } else { DialogAction::Close })
            .or(action)
    }

    /// Una skill y por qué aparece; devuelve si se quiere ver en la lista.
    fn candidate(&self, ui: &mut Ui, found: &Candidate, selected: &mut bool) -> bool {
        let texts = self.context.texts;
        let label = format!("{} · {}", found.skill.command, originLabel(texts, &found.skill.origin));
        let clicked = ui
            .horizontal(|ui| {
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    let clicked =
                        button(ui, self.context.palette, texts.showInList, ButtonStyle::Outline).clicked();
                    ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                        ui.style_mut().wrap_mode = Some(TextWrapMode::Truncate);
                        ui.add_enabled(!found.sharesKey, Checkbox::new(selected, label));
                    });
                    clicked
                })
                .inner
            })
            .inner;
        for reason in &found.reasons {
            ui.add(Label::new(cleanupText(self.context.language, texts, reason)).wrap());
        }
        if found.sharesKey {
            let text = RichText::new(texts.cleanupShared).font(regular(12.0));
            ui.add(Label::new(text.color(self.context.palette.textMuted)).wrap());
        }
        clicked
    }
}
