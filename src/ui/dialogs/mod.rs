//! Ventanas modales. Cada una guarda sus propios datos hasta confirmar.

use std::path::Path;

use eframe::egui::{self, Id, Modal, RichText, ScrollArea, Ui};

use crate::core::skill::Skill;
use crate::core::skill::precedence::Outcome;
use crate::core::storage::config::Config;
use crate::core::storage::files::displayPath;
use crate::core::workspace::Level;
use crate::ui::components::controls::{ButtonStyle, button};
use crate::ui::context::ViewContext;
use crate::ui::i18n::{conflictText, originLabel};
use crate::ui::theme::bold;

mod add_dialogs;
mod claude_dialogs;
mod cleanup_dialog;
mod editor_dialogs;
mod form;
mod notes_dialog;
mod replace_dialog;
mod restore_dialog;
mod settings;
mod share_dialogs;
mod tool_dialogs;
mod types;

pub use types::{
    AddForm, AgentForm, BlocksForm, CleanupForm, Dialog, DialogAction, ImportForm, Leave, NameChange,
    NotesForm, NotesTab, PermissionForm, ReplaceForm, RestoreForm, RuleForm, TagsForm, TrialForm,
    UpdateState, UsageDetail,
};

/// Margen interior de los diálogos.
const DIALOG_MARGIN: i8 = 12;

pub struct DialogView<'a> {
    pub context: ViewContext<'a>,
    pub config: &'a Config,
    pub error: Option<&'a str>,
    pub dataDir: &'a Path,
}

fn levels(config: &Config) -> Vec<Level> {
    std::iter::once(Level::Personal).chain(config.projects.iter().cloned().map(Level::Project)).collect()
}

/// Ubicaciones a las que se puede llevar una skill: todas menos la suya.
fn destinations(config: &Config, skill: &Skill) -> Vec<Level> {
    let own = Level::of(&skill.origin);
    levels(config).into_iter().filter(|level| Some(level) != own.as_ref()).collect()
}

impl DialogView<'_> {
    pub fn show(&self, ctx: &egui::Context, dialog: &mut Dialog) -> Option<DialogAction> {
        let width = match dialog {
            Dialog::Add(_)
            | Dialog::Import(_)
            | Dialog::Replace(_)
            | Dialog::RestoreBackup(_)
            | Dialog::Cleanup(_)
            | Dialog::Blocks(_)
            | Dialog::Licenses => 620.0,
            Dialog::Notes(_) => 900.0,
            Dialog::Settings
            | Dialog::Conflicts { .. }
            | Dialog::Export { .. }
            | Dialog::Rule(_)
            | Dialog::Agent(_)
            | Dialog::Permission(_)
            | Dialog::Trial(_) => 480.0,
            _ => 400.0,
        };
        let maxWidth = ctx.content_rect().width() - 80.0;
        let modal = Modal::new(Id::unique("dialog"))
            .frame(
                egui::Frame::popup(&ctx.global_style())
                    .inner_margin(DIALOG_MARGIN)
                    .corner_radius(8)
                    .fill(self.context.palette.background),
            )
            .show(ctx, |ui| {
                ui.set_width(f32::min(width, maxWidth));
                self.content(ui, dialog)
            });
        // Lo escrito o lo que se está descargando no se pierde por pulsar fuera sin querer.
        let hasText = match dialog {
            Dialog::Add(form) => !form.content.trim().is_empty(),
            Dialog::Replace(form) => !form.content.trim().is_empty(),
            Dialog::Agent(form) => !form.description.trim().is_empty(),
            Dialog::Trial(form) => !form.request.trim().is_empty(),
            Dialog::Blocks(form) => form.result() != self.config.blocks,
            Dialog::Update(UpdateState::Downloading { .. }) => true,
            _ => false,
        };
        let closing = modal.should_close() && !hasText;
        modal.inner.or(closing.then_some(DialogAction::Close))
    }

    fn content(&self, ui: &mut Ui, dialog: &mut Dialog) -> Option<DialogAction> {
        let texts = self.context.texts;
        match dialog {
            Dialog::Add(form) => self.add(ui, form),
            Dialog::Name { skill, name, change } => {
                let label = if *change == NameChange::Rename { texts.rename } else { texts.duplicate };
                self.title(ui, &format!("{label}: {}", skill.name));
                let entered = self.nameField(ui, name);
                self.showError(ui);
                self.footer(ui, label, ButtonStyle::Primary, entered, !name.is_empty()).map(|confirmed| {
                    if confirmed {
                        DialogAction::ApplyName { skill: skill.clone(), name: name.clone(), change: *change }
                    } else {
                        DialogAction::Close
                    }
                })
            }
            Dialog::Transfer { skill, level, moving } => {
                let (title, confirm) =
                    if *moving { (texts.moveTo, texts.move_) } else { (texts.copyTo, texts.copy) };
                self.title(ui, title);
                ui.label(RichText::new(&skill.name).font(bold(13.0)));
                let options = destinations(self.config, skill);
                if options.is_empty() {
                    ui.label(texts.noDestinations);
                } else {
                    self.levelPicker(ui, &options, level);
                }
                self.showError(ui);
                self.footer(ui, confirm, ButtonStyle::Primary, false, !options.is_empty()).map(|confirmed| {
                    if confirmed {
                        let level = options[(*level).min(options.len() - 1)].clone();
                        DialogAction::Transfer { skill: skill.clone(), level, moving: *moving }
                    } else {
                        DialogAction::Close
                    }
                })
            }
            Dialog::Delete { skill } => {
                self.title(ui, texts.deleteQuestion);
                ui.label(RichText::new(&skill.name).font(bold(13.0)));
                self.hint(ui, &displayPath(skill.target(), self.context.home));
                ui.label(texts.deleteDetail);
                self.showError(ui);
                self.footer(ui, texts.delete, ButtonStyle::Danger, false, true).map(|confirmed| {
                    if confirmed {
                        DialogAction::Delete { skill: skill.clone() }
                    } else {
                        DialogAction::Close
                    }
                })
            }
            Dialog::DeleteDocument { document } => {
                self.title(ui, texts.deleteFileQuestion);
                self.hint(ui, &displayPath(&document.path, self.context.home));
                ui.label(texts.deleteDetail);
                self.showError(ui);
                self.footer(ui, texts.delete, ButtonStyle::Danger, false, true).map(|confirmed| {
                    if confirmed {
                        DialogAction::DeleteDocument(document.clone())
                    } else {
                        DialogAction::Close
                    }
                })
            }
            Dialog::InstallPlugin { plugin } => {
                self.title(ui, texts.installQuestion);
                ui.label(RichText::new(&plugin.id).font(bold(13.0)));
                ui.label(&plugin.description);
                ui.separator();
                ui.label(texts.installWarning);
                self.showError(ui);
                self.footer(ui, texts.install, ButtonStyle::Primary, false, true).map(|confirmed| {
                    if confirmed {
                        DialogAction::InstallPlugin(plugin.id.clone())
                    } else {
                        DialogAction::Close
                    }
                })
            }
            Dialog::Conflicts { skill, others } => {
                self.title(ui, texts.repeatedName);
                ui.label(texts.repeatedDetail);
                self.conflictRow(ui, skill);
                ScrollArea::vertical().max_height(320.0).show(ui, |ui| {
                    for (other, conflict) in others.iter() {
                        ui.separator();
                        self.conflictRow(ui, other);
                        let winner = if conflict.outcome == Outcome::Loses { other } else { &*skill };
                        let winner = originLabel(self.context.texts, &winner.origin);
                        ui.label(conflictText(self.context.language, conflict.rule, &winner));
                    }
                });
                self.closeFooter(ui)
            }
            Dialog::Unsaved { leave } => {
                self.title(ui, texts.unsavedQuestion);
                ui.label(texts.unsavedDetail);
                self.footer(ui, texts.discard, ButtonStyle::Danger, false, true).map(|confirmed| {
                    if confirmed { DialogAction::Discard(*leave) } else { DialogAction::Close }
                })
            }
            Dialog::ChangedOnDisk => {
                self.title(ui, texts.changedQuestion);
                ui.label(texts.changedDetail);
                self.showError(ui);
                let mut action = None;
                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    for (label, style, value) in [
                        (texts.reload, ButtonStyle::Outline, DialogAction::ReloadFromDisk),
                        (texts.replace, ButtonStyle::Danger, DialogAction::ReplaceOnDisk),
                        (texts.cancel, ButtonStyle::Outline, DialogAction::Close),
                    ] {
                        if button(ui, self.context.palette, label, style).clicked() {
                            action = Some(value);
                        }
                    }
                });
                action
            }
            Dialog::Assistant { wishes } => self.assistant(ui, wishes),
            Dialog::Restore => self.restore(ui),
            Dialog::Import(form) => self.import(ui, form),
            Dialog::Replace(form) => self.replaceContents(ui, form),
            Dialog::RestoreBackup(form) => self.restoreBackup(ui, form),
            Dialog::Cleanup(form) => self.cleanup(ui, form),
            Dialog::Rule(form) => self.rule(ui, form),
            Dialog::Agent(form) => self.agent(ui, form),
            Dialog::Permission(form) => self.permission(ui, form),
            Dialog::Trial(form) => self.trial(ui, form),
            Dialog::Update(state) => self.update(ui, state),
            Dialog::Blocks(form) => self.blocks(ui, form),
            Dialog::Notes(form) => self.notes(ui, form),
            Dialog::Export { skill, files } => self.export(ui, skill, files),
            Dialog::Tags(form) => self.tags(ui, form),
            Dialog::Usage { skill, detail } => self.usage(ui, skill, detail),
            Dialog::Settings => self.settings(ui),
            Dialog::About => self.about(ui),
            Dialog::Licenses => self.licenses(ui),
        }
    }

    fn conflictRow(&self, ui: &mut Ui, skill: &Skill) {
        let origin = originLabel(self.context.texts, &skill.origin);
        ui.label(RichText::new(format!("{} · {origin}", skill.command)).font(bold(13.0)));
        self.hint(ui, &displayPath(&skill.file, self.context.home));
    }
}
