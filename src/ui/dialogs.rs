//! Ventanas modales. Cada una guarda sus propios datos hasta confirmar.

use std::path::{Path, PathBuf};

use eframe::egui::{self, Align, ComboBox, Id, Key, Layout, Modal, RichText, Role, ScrollArea, TextEdit, Ui, WidgetInfo};

use super::card::{CardContext, originLabel};
use super::texts::conflictText;
use super::theme::{bold, regular};
use super::widgets::{ButtonStyle, button, chip};
use crate::core::config::{Config, Language, ThemeChoice};
use crate::core::files::displayPath;
use crate::core::ops::Level;
use crate::core::precedence::{Conflict, Outcome};
use crate::core::skill::Skill;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum NameChange {
    Duplicate,
    Rename,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Leave {
    ToGallery,
    Quit,
}

pub enum Dialog {
    New { name: String, description: String, level: usize },
    Name { skill: Skill, name: String, change: NameChange },
    Transfer { skill: Skill, level: usize, moving: bool },
    Delete { skill: Skill },
    Conflicts { skill: Skill, others: Vec<(Skill, Conflict)> },
    Unsaved { leave: Leave },
    ChangedOnDisk,
    Settings,
}

pub enum DialogAction {
    Close,
    Create { name: String, description: String, level: Level },
    ApplyName { skill: Skill, name: String, change: NameChange },
    Transfer { skill: Skill, level: Level, moving: bool },
    Delete { skill: Skill },
    Discard(Leave),
    ReplaceOnDisk,
    ReloadFromDisk,
    SetLanguage(Language),
    SetTheme(ThemeChoice),
    AddProject,
    RemoveProject(PathBuf),
    OpenBackups,
}

pub struct DialogView<'a> {
    pub context: CardContext<'a>,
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
            .frame(egui::Frame::popup(&ctx.global_style()).inner_margin(24.0).corner_radius(16).fill(self.context.palette.card))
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
            Dialog::New { name, description, level } => {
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
                let options = levels(self.config);
                self.levelPicker(ui, &options, level);
                self.showError(ui);
                self.footer(ui, texts.create, ButtonStyle::Primary, entered, !name.is_empty()).map(|confirmed| {
                    if confirmed {
                        DialogAction::Create {
                            name: name.clone(),
                            description: description.clone(),
                            level: options[(*level).min(options.len() - 1)].clone(),
                        }
                    } else {
                        DialogAction::Close
                    }
                })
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
                    if confirmed { DialogAction::Delete { skill: skill.clone() } } else { DialogAction::Close }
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
                self.footer(ui, texts.discard, ButtonStyle::Danger, false, true)
                    .map(|confirmed| if confirmed { DialogAction::Discard(*leave) } else { DialogAction::Close })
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
            Dialog::Settings => self.settings(ui),
        }
    }

    fn title(&self, ui: &mut Ui, text: &str) {
        ui.label(RichText::new(text).font(bold(21.0)));
        ui.add_space(4.0);
    }

    fn hint(&self, ui: &mut Ui, text: &str) {
        ui.label(RichText::new(text).font(regular(13.5)).color(self.context.palette.textMuted));
    }

    fn fieldLabel(&self, ui: &mut Ui, text: &str) {
        ui.label(RichText::new(text).font(bold(15.0)));
    }

    fn showError(&self, ui: &mut Ui) {
        if let Some(error) = self.error {
            ui.label(RichText::new(error).color(self.context.palette.danger));
        }
    }

    /// Campo de nombre; devuelve si se pulsó Intro.
    fn nameField(&self, ui: &mut Ui, name: &mut String) -> bool {
        self.fieldLabel(ui, self.context.texts.name);
        let response = ui.add(TextEdit::singleline(name).id_salt("name").desired_width(f32::INFINITY));
        // Foco inicial, solo la primera vez que aparece el diálogo.
        let focusedId = response.id.with("focused");
        if ui.memory(|memory| memory.focused().is_none()) && ui.data(|data| data.get_temp::<bool>(focusedId)).is_none() {
            response.request_focus();
            ui.data_mut(|data| data.insert_temp(focusedId, true));
        }
        self.hint(ui, self.context.texts.nameHelp);
        response.lost_focus() && ui.input(|input| input.key_pressed(Key::Enter))
    }

    fn levelPicker(&self, ui: &mut Ui, options: &[Level], selected: &mut usize) {
        self.fieldLabel(ui, self.context.texts.location);
        *selected = (*selected).min(options.len() - 1);
        let current = self.levelLabel(&options[*selected]);
        let response = ComboBox::from_id_salt("level")
            .width(ui.available_width())
            .selected_text(&current)
            .show_ui(ui, |ui| {
                for (index, level) in options.iter().enumerate() {
                    ui.selectable_value(selected, index, self.levelLabel(level));
                }
            })
            .response;
        response.widget_info(|| {
            WidgetInfo::labeled(Role::ComboBox, true, format!("{}: {current}", self.context.texts.location))
        });
    }

    fn levelLabel(&self, level: &Level) -> String {
        match level {
            Level::Personal => self.context.texts.personal.to_owned(),
            Level::Project(root) => displayPath(root, self.context.home),
        }
    }

    /// Botones de confirmar y cancelar: `Some(true)` si se confirma.
    fn footer(&self, ui: &mut Ui, confirm: &str, style: ButtonStyle, entered: bool, enabled: bool) -> Option<bool> {
        ui.add_space(8.0);
        let mut result = (entered && enabled).then_some(true);
        ui.with_layout(Layout::right_to_left(Align::Min), |ui| {
            let confirmButton =
                ui.add_enabled_ui(enabled, |ui| button(ui, self.context.palette, confirm, style)).inner;
            if confirmButton.clicked() {
                result = Some(true);
            }
            if button(ui, self.context.palette, self.context.texts.cancel, ButtonStyle::Outline).clicked() {
                result = Some(false);
            }
        });
        result
    }

    fn closeFooter(&self, ui: &mut Ui) -> Option<DialogAction> {
        ui.add_space(8.0);
        ui.with_layout(Layout::right_to_left(Align::Min), |ui| {
            button(ui, self.context.palette, self.context.texts.close, ButtonStyle::Primary)
                .clicked()
                .then_some(DialogAction::Close)
        })
        .inner
    }

    fn conflictRow(&self, ui: &mut Ui, skill: &Skill) {
        let origin = originLabel(self.context.texts, &skill.origin);
        ui.label(RichText::new(format!("{} · {origin}", skill.command)).font(bold(15.5)));
        self.hint(ui, &displayPath(&skill.file, self.context.home));
    }

    fn settings(&self, ui: &mut Ui) -> Option<DialogAction> {
        let CardContext { palette, texts, language, home } = self.context;
        let mut action = None;
        self.title(ui, texts.settings);
        self.fieldLabel(ui, texts.language);
        ui.horizontal(|ui| {
            for (value, label) in [(Language::Spanish, "Español"), (Language::English, "English")] {
                if chip(ui, palette, label, language == value).clicked() {
                    action = Some(DialogAction::SetLanguage(value));
                }
            }
        });
        self.fieldLabel(ui, texts.theme);
        ui.horizontal(|ui| {
            for (value, label) in [(ThemeChoice::Dark, texts.dark), (ThemeChoice::Light, texts.light)] {
                if chip(ui, palette, label, self.config.theme == value).clicked() {
                    action = Some(DialogAction::SetTheme(value));
                }
            }
        });
        self.fieldLabel(ui, texts.projects);
        if self.config.projects.is_empty() {
            self.hint(ui, texts.noProjects);
        }
        ScrollArea::vertical().max_height(180.0).show(ui, |ui| {
            for project in &self.config.projects {
                ui.push_id(project, |ui| {
                    ui.horizontal(|ui| {
                        if ui.button(texts.remove).clicked() {
                            action = Some(DialogAction::RemoveProject(project.clone()));
                        }
                        ui.add(egui::Label::new(displayPath(project, home)).truncate());
                    });
                });
            }
        });
        if !self.config.projects.is_empty() {
            self.hint(ui, texts.projectNote);
        }
        if button(ui, palette, texts.addProject, ButtonStyle::Outline).clicked() {
            action = Some(DialogAction::AddProject);
        }
        self.showError(ui);
        self.fieldLabel(ui, texts.backups);
        ui.horizontal(|ui| {
            if ui.button(texts.openFolder).clicked() {
                action = Some(DialogAction::OpenBackups);
            }
            ui.add(egui::Label::new(displayPath(&self.dataDir.join("backups"), home)).truncate());
        });
        ui.separator();
        self.hint(ui, &format!("SkillDeck {} · {}", env!("CARGO_PKG_VERSION"), texts.notOfficial));
        self.closeFooter(ui).or(action)
    }
}
