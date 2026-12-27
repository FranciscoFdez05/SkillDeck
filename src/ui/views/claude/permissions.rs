//! Reglas de permisos de cada archivo de ajustes.

use eframe::egui::{Align, Checkbox, Label, Layout, RichText, ScrollArea, Ui, vec2};

use super::{ClaudeAction, ClaudePanel};
use crate::core::claude::permissions::{Decision, PermissionFile, Reach, Rule, problemOf, riskOf};
use crate::core::storage::files::displayPath;
use crate::ui::components::controls::{ButtonStyle, button, groupBox, strongFont};
use crate::ui::context::ViewContext;
use crate::ui::i18n::{Texts, ruleProblemText, ruleRiskText};

const DECISION_WIDTH: f32 = 80.0;

pub fn decisionLabel(texts: &Texts, decision: Decision) -> &'static str {
    match decision {
        Decision::Deny => texts.decisionDeny,
        Decision::Ask => texts.decisionAsk,
        Decision::Allow => texts.decisionAllow,
    }
}

fn reachLabel(texts: &Texts, reach: Reach) -> &'static str {
    match reach {
        Reach::Personal => texts.reachPersonal,
        Reach::Shared => texts.reachShared,
        Reach::Local => texts.reachLocal,
    }
}

/// Avisos de una regla: por qué no sirve o por qué es peligrosa.
fn warningOf(context: &ViewContext<'_>, rule: &Rule) -> Option<String> {
    problemOf(rule)
        .map(|problem| ruleProblemText(context.language, problem))
        .or_else(|| riskOf(rule).map(|risk| ruleRiskText(context.language, &risk)))
}

impl ClaudePanel {
    pub(super) fn permissions(&mut self, ui: &mut Ui, context: &ViewContext<'_>) -> Option<ClaudeAction> {
        let ViewContext { palette, texts, .. } = *context;
        ui.add(Label::new(RichText::new(texts.permissionsHelp).color(palette.textMuted)).wrap());
        ui.add(Checkbox::new(&mut self.onlyWarnings, texts.onlyWarnings));
        let onlyWarnings = self.onlyWarnings;
        let mut action = None;
        ScrollArea::vertical().id_salt("permissions").auto_shrink([false, false]).show(ui, |ui| {
            ui.set_max_width(ui.available_width() - 14.0);
            // Los archivos de un mismo proyecto van seguidos.
            for files in self.permissionFiles.chunk_by(|a, b| a.project == b.project) {
                let title = match &files[0].project {
                    None => texts.personalAll.to_owned(),
                    Some(root) => root.file_name().unwrap_or(root.as_os_str()).to_string_lossy().into_owned(),
                };
                groupBox(ui, palette, &title, |ui| {
                    for (index, file) in files.iter().enumerate() {
                        if index > 0 {
                            ui.separator();
                        }
                        let found = ui.push_id(&file.path, |ui| ruleList(ui, context, file, onlyWarnings));
                        action = found.inner.or(action.take());
                    }
                });
            }
        });
        action
    }
}

fn ruleList(
    ui: &mut Ui,
    context: &ViewContext<'_>,
    file: &PermissionFile,
    onlyWarnings: bool,
) -> Option<ClaudeAction> {
    let ViewContext { palette, texts, home, .. } = *context;
    let mut action = None;
    ui.horizontal(|ui| {
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            let add = ui.add_enabled_ui(file.rules.is_some(), |ui| {
                button(ui, palette, texts.addRule, ButtonStyle::Outline)
            });
            if add.inner.clicked() {
                action = Some(ClaudeAction::AskPermission(file.clone()));
            }
            ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                let name = file.path.file_name().unwrap_or_default().to_string_lossy();
                let label = format!("{name} · {}", reachLabel(texts, file.reach));
                ui.add(Label::new(RichText::new(label).font(strongFont())).truncate())
                    .on_hover_text(displayPath(&file.path, home));
            });
        });
    });
    let Some(rules) = &file.rules else {
        ui.add(Label::new(RichText::new(texts.permissionsBroken).color(palette.danger)).wrap());
        return action;
    };
    if file.skipsAll {
        ui.add(Label::new(RichText::new(texts.skipsAllPermissions).color(palette.danger)).wrap());
    }
    let mut shown = 0;
    for (index, rule) in rules.iter().enumerate() {
        let warning = warningOf(context, rule);
        if onlyWarnings && warning.is_none() {
            continue;
        }
        shown += 1;
        ui.push_id(index, |ui| {
            ui.horizontal(|ui| {
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if button(ui, palette, texts.remove, ButtonStyle::Outline).clicked() {
                        action = Some(ClaudeAction::RemovePermission {
                            path: file.path.clone(),
                            rule: rule.clone(),
                        });
                    }
                    ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                        let color = match rule.decision {
                            Decision::Deny => palette.danger,
                            Decision::Ask => palette.textMuted,
                            Decision::Allow => palette.good,
                        };
                        let label = RichText::new(decisionLabel(texts, rule.decision)).color(color);
                        ui.allocate_ui_with_layout(
                            vec2(DECISION_WIDTH, ui.available_height()),
                            Layout::left_to_right(Align::Center),
                            |ui| {
                                ui.set_min_width(DECISION_WIDTH);
                                ui.label(label);
                            },
                        );
                        ui.add(Label::new(RichText::new(&rule.text).monospace()).truncate())
                            .on_hover_text(&rule.text);
                    });
                });
            });
            if let Some(warning) = warning {
                ui.add(Label::new(RichText::new(warning).color(palette.danger)).wrap());
            }
        });
    }
    if shown == 0 {
        let empty = if onlyWarnings { texts.noRuleWarnings } else { texts.noPermissionRules };
        ui.label(RichText::new(empty).color(palette.textMuted));
    }
    action
}
