//! Subagente y regla de permisos nuevos, prueba de activación y actualizaciones.

use eframe::egui::{Label, RichText, TextEdit, Ui};

use super::{AgentForm, DialogAction, DialogView, PermissionForm, TrialForm, UpdateState, levels};
use crate::core::claude::permissions::{Decision, Rule, problemOf, riskOf};
use crate::core::storage::files::displayPath;
use crate::ui::components::controls::{ButtonStyle, button, radio};
use crate::ui::i18n::{ruleProblemText, ruleRiskText, updateText};
use crate::ui::theme::bold;
use crate::ui::views::claude::decisionLabel;

impl DialogView<'_> {
    pub(super) fn agent(&self, ui: &mut Ui, form: &mut AgentForm) -> Option<DialogAction> {
        let texts = self.context.texts;
        self.title(ui, texts.agentTitle);
        ui.label(RichText::new(self.levelLabel(&form.level)).font(bold(13.0)));
        let entered = self.nameField(ui, &mut form.name);
        let label = ui.label(texts.description);
        let edit = TextEdit::multiline(&mut form.description)
            .id_salt("agentDescription")
            .desired_rows(3)
            .desired_width(f32::INFINITY);
        ui.add(edit).labelled_by(label.id);
        self.hint(ui, texts.agentDescriptionHelp);
        ui.checkbox(&mut form.readOnly, texts.agentReadOnly);
        self.showError(ui);
        let ready = !form.name.is_empty() && !form.description.trim().is_empty();
        self.footer(ui, texts.create, ButtonStyle::Primary, entered, ready)
            .map(|confirmed| if confirmed { DialogAction::CreateAgent } else { DialogAction::Close })
    }

    pub(super) fn permission(&self, ui: &mut Ui, form: &mut PermissionForm) -> Option<DialogAction> {
        let (texts, language) = (self.context.texts, self.context.language);
        self.title(ui, texts.permissionTitle);
        self.hint(ui, &displayPath(&form.path, self.context.home));
        ui.horizontal_wrapped(|ui| {
            for decision in Decision::ALL {
                let label = decisionLabel(texts, decision);
                if radio(ui, self.context.palette, label, form.decision == decision).clicked() {
                    form.decision = decision;
                }
            }
        });
        let label = ui.label(texts.permissionRule);
        let edit = TextEdit::singleline(&mut form.text)
            .id_salt("permissionRule")
            .hint_text("Bash(npm test *)")
            .desired_width(f32::INFINITY);
        ui.add(edit).labelled_by(label.id);
        self.hint(ui, texts.permissionRuleHelp);
        let rule = Rule { decision: form.decision, text: form.text.trim().to_owned() };
        let problem = problemOf(&rule);
        if !rule.text.is_empty() {
            let warning = problem
                .map(|problem| ruleProblemText(language, problem))
                .or_else(|| riskOf(&rule).map(|risk| ruleRiskText(language, &risk)));
            if let Some(warning) = warning {
                ui.add(Label::new(RichText::new(warning).color(self.context.palette.danger)).wrap());
            }
        }
        self.showError(ui);
        self.footer(ui, texts.add, ButtonStyle::Primary, false, problem.is_none()).map(|confirmed| {
            if confirmed {
                DialogAction::AddPermission { path: form.path.clone(), rule }
            } else {
                DialogAction::Close
            }
        })
    }

    /// Qué skill elegiría Claude para una petición.
    pub(super) fn trial(&self, ui: &mut Ui, form: &mut TrialForm) -> Option<DialogAction> {
        let texts = self.context.texts;
        self.title(ui, texts.trialTitle);
        ui.label(texts.trialHelp);
        let options = levels(self.config);
        let working = form.job.is_some();
        ui.add_enabled_ui(!working, |ui| {
            if options.len() > 1 {
                self.levelPicker(ui, &options, &mut form.level);
            }
            let label = ui.label(texts.trialRequest);
            let edit = TextEdit::multiline(&mut form.request)
                .id_salt("trialRequest")
                .hint_text(texts.trialHint)
                .desired_rows(3)
                .desired_width(f32::INFINITY);
            ui.add(edit).labelled_by(label.id);
        });
        self.hint(ui, texts.assistantCost);
        self.hint(ui, texts.trialPrivacy);
        let mut action = None;
        if let Some((choice, file)) = &form.result {
            ui.separator();
            let title = match &choice.skill {
                Some(name) => format!("{} /{name}", texts.trialChosen),
                None => texts.trialNone.to_owned(),
            };
            ui.add(Label::new(RichText::new(title).font(bold(13.0))).wrap());
            ui.add(Label::new(&choice.reason).wrap());
            if !choice.others.is_empty() {
                let others: Vec<String> = choice.others.iter().map(|name| format!("/{name}")).collect();
                ui.add(Label::new(format!("{} {}", texts.trialOthers, others.join(", "))).wrap());
            }
            if let Some(file) = file
                && button(ui, self.context.palette, texts.showInList, ButtonStyle::Outline).clicked()
            {
                action = Some(DialogAction::ShowSkill(file.clone()));
            }
        }
        self.showError(ui);
        if working {
            ui.horizontal(|ui| {
                ui.spinner();
                ui.label(texts.trialWorking);
            });
            return self.cancelFooter(ui);
        }
        let ready = !form.request.trim().is_empty();
        self.footer(ui, texts.trialStart, ButtonStyle::Primary, false, ready)
            .map(|confirmed| if confirmed { DialogAction::StartTrial } else { DialogAction::Close })
            .or(action)
    }

    pub(super) fn update(&self, ui: &mut Ui, state: &UpdateState) -> Option<DialogAction> {
        let texts = self.context.texts;
        self.title(ui, texts.updates);
        match state {
            UpdateState::Checking(_) => {
                ui.horizontal(|ui| {
                    ui.spinner();
                    ui.label(texts.updateChecking);
                });
                self.cancelFooter(ui)
            }
            UpdateState::Downloading { version, .. } => {
                ui.horizontal(|ui| {
                    ui.spinner();
                    ui.label(format!("{} {version}...", texts.updateDownloading));
                });
                self.cancelFooter(ui)
            }
            UpdateState::Done(result, edition) => {
                let (text, isNewer) = updateText(self.context.language, result);
                ui.add(Label::new(text).wrap());
                if !isNewer {
                    return self.closeFooter(ui);
                }
                if edition.is_some() {
                    self.hint(ui, texts.updateHelp);
                    let page = button(ui, self.context.palette, texts.updateNews, ButtonStyle::Outline);
                    self.showError(ui);
                    let confirmed = self.footer(ui, texts.updateInstall, ButtonStyle::Primary, false, true);
                    return confirmed
                        .map(|yes| if yes { DialogAction::DownloadUpdate } else { DialogAction::Close })
                        .or(page.clicked().then_some(DialogAction::OpenReleases));
                }
                self.footer(ui, texts.updateOpen, ButtonStyle::Primary, false, true)
                    .map(|confirmed| if confirmed { DialogAction::OpenReleases } else { DialogAction::Close })
            }
        }
    }
}
