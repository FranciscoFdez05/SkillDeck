//! Paneles de revisión e historial.

use eframe::egui::{Label, RichText, Ui};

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
                ui.label(RichText::new(label).font(bold(14.0)).color(color));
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

pub fn showHistory(ui: &mut Ui, context: &ViewContext<'_>, versions: &[Version]) -> Option<EditorAction> {
    let ViewContext { palette, texts, language, .. } = *context;
    let mut action = None;
    if versions.is_empty() {
        ui.label(texts.noHistory);
    } else {
        ui.label(RichText::new(texts.historyHelp).color(palette.textMuted));
    }
    for (index, version) in versions.iter().enumerate() {
        ui.push_id(index, |ui| {
            let date = version.info.time().map(|time| formatDateTime(language, time)).unwrap_or_default();
            ui.label(RichText::new(date).font(bold(15.0)));
            ui.label(RichText::new(reasonText(language, &version.info.reason)).color(palette.textMuted));
            if button(ui, palette, texts.compare, ButtonStyle::Outline).clicked() {
                action = Some(EditorAction::CompareVersion(index));
            }
            ui.separator();
        });
    }
    action
}
