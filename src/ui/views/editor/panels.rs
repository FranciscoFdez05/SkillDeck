//! Paneles de revisión, versiones e historial.

use eframe::egui::{Label, RichText, TextEdit, Ui};

use super::EditorAction;
use crate::core::skill::review::{Issue, Severity};
use crate::core::storage::backup::Version;
use crate::ui::components::controls::{ButtonStyle, button};
use crate::ui::context::ViewContext;
use crate::ui::i18n::{formatDateTime, issueText, reasonText};
use crate::ui::theme::bold;

/// Devuelve la línea a la que se quiere ir.
pub fn showReview(ui: &mut Ui, context: &ViewContext<'_>, issues: &[Issue]) -> Option<usize> {
    let ViewContext { palette, texts, language, .. } = *context;
    let mut target = None;
    if issues.is_empty() {
        ui.label(texts.noIssues);
    }
    for (index, issue) in issues.iter().enumerate() {
        ui.push_id(index, |ui| {
            let (label, color) = match issue.severity {
                Severity::Error => (texts.severityError, palette.danger),
                Severity::Warning => (texts.severityWarning, palette.text),
                Severity::Tip => (texts.severityTip, palette.textMuted),
            };
            ui.horizontal(|ui| {
                ui.label(RichText::new(label).font(bold(13.0)).color(color));
                if let Some(line) = issue.line
                    && ui.link(format!("{} {line}", texts.line)).clicked()
                {
                    target = Some(line);
                }
            });
            ui.add(Label::new(issueText(language, &issue.kind)).wrap());
            ui.separator();
        });
    }
    target
}

/// Versiones guardadas a mano. Sin `note` (solo lectura) no se pueden guardar más.
pub fn showVersions(
    ui: &mut Ui,
    context: &ViewContext<'_>,
    history: &[Version],
    note: Option<&mut String>,
    dirty: bool,
) -> Option<EditorAction> {
    let ViewContext { palette, texts, language, .. } = *context;
    let mut action = None;
    if let Some(note) = note {
        ui.add(Label::new(RichText::new(texts.versionsHelp).color(palette.textMuted)).wrap());
        let label = ui.label(texts.versionNote);
        ui.add(TextEdit::singleline(note).id_salt("versionNote").desired_width(f32::INFINITY))
            .labelled_by(label.id);
        // Se guarda lo que hay en el disco, así que antes hay que guardar el texto.
        let save =
            ui.add_enabled_ui(!dirty, |ui| button(ui, palette, texts.saveVersion, ButtonStyle::Primary));
        if save.inner.clicked() {
            action = Some(EditorAction::SaveVersion);
        }
        if dirty {
            ui.label(texts.versionNeedsSave);
        }
        ui.separator();
    }
    let mut empty = true;
    for (index, version) in history.iter().enumerate() {
        let Some(label) = &version.info.label else { continue };
        empty = false;
        ui.push_id(index, |ui| {
            let date = version.info.time().map(|time| formatDateTime(language, time)).unwrap_or_default();
            ui.horizontal(|ui| {
                ui.label(RichText::new(format!("v{}", label.number)).font(bold(13.0)));
                ui.label(RichText::new(date).color(palette.textMuted));
            });
            if !label.note.is_empty() {
                ui.add(Label::new(&label.note).wrap());
            }
            if button(ui, palette, texts.compare, ButtonStyle::Outline).clicked() {
                action = Some(EditorAction::CompareVersion(index));
            }
            ui.separator();
        });
    }
    if empty {
        ui.label(texts.noVersions);
    }
    action
}

/// Copias automáticas previas a cada cambio.
pub fn showHistory(ui: &mut Ui, context: &ViewContext<'_>, versions: &[Version]) -> Option<EditorAction> {
    let ViewContext { palette, texts, language, .. } = *context;
    let mut action = None;
    if versions.iter().all(|version| version.info.label.is_some()) {
        ui.label(texts.noHistory);
    } else {
        ui.label(RichText::new(texts.historyHelp).color(palette.textMuted));
    }
    for (index, version) in versions.iter().enumerate() {
        if version.info.label.is_some() {
            continue;
        }
        ui.push_id(index, |ui| {
            let date = version.info.time().map(|time| formatDateTime(language, time)).unwrap_or_default();
            ui.label(RichText::new(date).font(bold(13.0)));
            ui.label(RichText::new(reasonText(language, &version.info.reason)).color(palette.textMuted));
            if button(ui, palette, texts.compare, ButtonStyle::Outline).clicked() {
                action = Some(EditorAction::CompareVersion(index));
            }
            ui.separator();
        });
    }
    action
}
