//! Ventanas modales. Cada una guarda sus propios datos hasta confirmar.

use std::path::Path;

use eframe::egui::{self, Id, Modal, RichText, ScrollArea, TextEdit, Ui};

use crate::core::skill::Skill;
use crate::core::skill::precedence::Outcome;
use crate::core::storage::config::Config;
use crate::core::storage::files::displayPath;
use crate::core::workspace::Level;
use crate::ui::components::controls::{ButtonStyle, button};
use crate::ui::context::ViewContext;
use crate::ui::i18n::{conflictText, originLabel};
use crate::ui::theme::bold;

mod editor_dialogs;
mod form;
mod settings;
mod types;

pub use types::{Dialog, DialogAction, Leave, NameChange};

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
        let width = if matches!(dialog, Dialog::Settings | Dialog::Conflicts { .. }) { 560.0 } else { 440.0 };
        let maxWidth = ctx.content_rect().width() - 80.0;
        let modal = Modal::new(Id::unique("dialog"))
            .frame(
                egui::Frame::popup(&ctx.global_style())
                    .inner_margin(24.0)
                    .corner_radius(16)
                    .fill(self.context.palette.card),
            )
            .show(ctx, |ui| {
                ui.set_width(f32::min(width, maxWidth));
                self.content(ui, dialog)
            });
        let closing = modal.should_close();
        modal.inner.or(closing.then_some(DialogAction::Close))
    }

    fn content(&self, ui: &mut Ui, dialog: &mut Dialog) -> Option<DialogAction> {
        let texts = self.context.texts;
        match dialog {
            Dialog::New { name, description, level, template } => {
                self.title(ui, texts.newSkill);
                let entered = self.nameField(ui, name);
                self.fieldLabel(ui, texts.description);
                ui.add(
                    TextEdit::multiline(description)
                        .id_salt("description")
                        .desired_rows(3)
                        .desired_width(f32::INFINITY),
                );
                self.hint(ui, texts.descriptionHelp);
                self.templatePicker(ui, template);
                let options = levels(self.config);
                self.levelPicker(ui, &options, level);
                self.showError(ui);
                self.footer(ui, texts.create, ButtonStyle::Primary, entered, !name.is_empty()).map(
                    |confirmed| {
                        if confirmed {
                            DialogAction::Create {
                                name: name.clone(),
                                description: description.clone(),
                                level: options[(*level).min(options.len() - 1)].clone(),
                                template: *template,
                            }
                        } else {
                            DialogAction::Close
                        }
                    },
                )
            }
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
                ui.label(RichText::new(&skill.name).font(bold(16.0)));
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
                ui.label(RichText::new(&skill.name).font(bold(16.0)));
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
                ui.add_space(8.0);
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
            Dialog::Settings => self.settings(ui),
        }
    }

    fn conflictRow(&self, ui: &mut Ui, skill: &Skill) {
        let origin = originLabel(self.context.texts, &skill.origin);
        ui.label(RichText::new(format!("{} · {origin}", skill.command)).font(bold(15.5)));
        self.hint(ui, &displayPath(&skill.file, self.context.home));
    }
}
