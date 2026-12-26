use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use eframe::egui::{self, Align2, CentralPanel, Color32, Frame, Id, Key, Margin, Modifiers, RichText, Ui, ViewportCommand};

use super::card::{CardAction, CardContext};
use super::dialogs::{Dialog, DialogAction, DialogView, Leave, NameChange};
use super::editor::{Editor, EditorAction};
use super::gallery::{Filters, GalleryAction, GalleryView};
use super::texts::{Texts, errorText, textsFor};
use super::theme;
use crate::core::config::Config;
use crate::core::discovery::{Locations, scan};
use crate::core::error::{CoreError, CoreResult};
use crate::core::ops::{TrashFn, Workspace, newSkillText, systemTrash};
use crate::core::precedence::{Conflict, findConflicts};
use crate::core::skill::{Origin, Skill};

const LOGO: &[u8] = include_bytes!("../../assets/logo-128.png");

/// Llamadas al sistema, sustituibles en las pruebas.
#[derive(Clone, Copy)]
pub struct System {
    pub trash: TrashFn,
    pub openFolder: fn(&Path) -> std::io::Result<()>,
    pub pickFolder: fn() -> Option<PathBuf>,
}

impl System {
    pub fn real() -> Self {
        Self {
            trash: systemTrash,
            openFolder: |path| std::process::Command::new("explorer.exe").arg(path).spawn().map(|_| ()),
            pickFolder: || rfd::FileDialog::new().pick_folder(),
        }
    }
}

pub struct Paths {
    pub claudeDir: PathBuf,
    pub dataDir: PathBuf,
    /// Solo para mostrar `~` en las rutas.
    pub home: Option<PathBuf>,
}

struct Toast {
    text: String,
    isError: bool,
    until: Instant,
}

pub struct SkillDeckApp {
    workspace: Workspace,
    system: System,
    home: Option<PathBuf>,
    config: Config,
    skills: Vec<Skill>,
    conflicts: Vec<Vec<Conflict>>,
    filters: Filters,
    selected: Option<PathBuf>,
    editor: Option<Editor>,
    dialog: Option<Dialog>,
    dialogError: Option<String>,
    toast: Option<Toast>,
    logo: egui::TextureHandle,
    wasFocused: bool,
    allowClose: bool,
}

impl SkillDeckApp {
    pub fn new(ctx: &egui::Context, paths: Paths, system: System) -> Self {
        let config = Config::load(&paths.dataDir);
        theme::installFonts(ctx);
        theme::apply(ctx, config.theme);
        let mut app = Self {
            workspace: Workspace { claudeDir: paths.claudeDir, dataDir: paths.dataDir, trash: system.trash },
            system,
            home: paths.home,
            config,
            skills: Vec::new(),
            conflicts: Vec::new(),
            filters: Filters::default(),
            selected: None,
            editor: None,
            dialog: None,
            dialogError: None,
            toast: None,
            logo: loadLogo(ctx),
            wasFocused: true,
            allowClose: false,
        };
        app.refresh();
        app
    }

    fn texts(&self) -> &'static Texts {
        textsFor(self.config.language)
    }

    /// Vuelve a leer las skills del disco.
    pub fn refresh(&mut self) {
        let locations =
            Locations { claudeDir: self.workspace.claudeDir.clone(), projects: self.config.projects.clone() };
        let result = scan(&locations);
        self.conflicts = findConflicts(&result.skills);
        self.skills = result.skills;
        if let Some(warning) = result.warnings.first() {
            self.notifyError(warning);
        }
    }

    fn notify(&mut self, text: impl Into<String>) {
        self.toast =
            Some(Toast { text: text.into(), isError: false, until: Instant::now() + Duration::from_secs(4) });
    }

    fn notifyError(&mut self, error: &CoreError) {
        let text = errorText(self.config.language, error);
        self.toast = Some(Toast { text, isError: true, until: Instant::now() + Duration::from_secs(9) });
    }

    fn openDialog(&mut self, dialog: Dialog) {
        self.dialogError = None;
        self.dialog = Some(dialog);
    }

    fn saveConfig(&mut self) {
        if let Err(error) = self.config.save(&self.workspace.dataDir) {
            self.notifyError(&error);
        }
    }

    pub fn draw(&mut self, ui: &mut Ui) {
        let ctx = ui.ctx().clone();
        self.handleWindow(&ctx);
        self.handleShortcuts(&ctx);

        let palette = theme::palette(self.config.theme);
        let frame = Frame::new().fill(palette.background).inner_margin(Margin { left: 24, right: 12, top: 18, bottom: 12 });
        CentralPanel::default().frame(frame).show(ui, |ui| {
            if self.editor.is_some() { self.drawEditor(ui) } else { self.drawGallery(ui) }
        });
        self.drawDialog(&ctx);
        self.drawToast(&ctx);
    }

    fn handleWindow(&mut self, ctx: &egui::Context) {
        let (focused, closing) =
            ctx.input(|input| (input.viewport().focused.unwrap_or(true), input.viewport().close_requested()));
        // Al volver a la ventana puede haber cambios hechos desde fuera.
        if focused && !self.wasFocused {
            self.refresh();
        }
        self.wasFocused = focused;
        let dirty = self.editor.as_ref().is_some_and(Editor::isDirty);
        if closing && dirty && !self.allowClose {
            ctx.send_viewport_cmd(ViewportCommand::CancelClose);
            self.openDialog(Dialog::Unsaved { leave: Leave::Quit });
        }
    }

    fn handleShortcuts(&mut self, ctx: &egui::Context) {
        if self.dialog.is_some() {
            return;
        }
        let pressed = |modifiers, key| ctx.input_mut(|input| input.consume_key(modifiers, key));
        if self.editor.is_some() {
            if pressed(Modifiers::COMMAND, Key::S) {
                self.saveEditor(false);
            }
        } else if pressed(Modifiers::COMMAND, Key::N) {
            self.openNewDialog();
        } else if pressed(Modifiers::NONE, Key::F5) {
            self.refresh();
        }
    }

    fn openNewDialog(&mut self) {
        self.openDialog(Dialog::New { name: String::new(), description: String::new(), level: 0 });
    }

    fn drawGallery(&mut self, ui: &mut Ui) {
        let view = GalleryView {
            context: CardContext {
                palette: theme::palette(self.config.theme),
                texts: textsFor(self.config.language),
                language: self.config.language,
                home: self.home.as_ref(),
            },
            skills: &self.skills,
            conflicts: &self.conflicts,
            selected: self.selected.as_ref(),
            logo: &self.logo,
        };
        match view.show(ui, &mut self.filters, &mut self.config.sortOrder) {
            None => {}
            Some(GalleryAction::NewSkill) => self.openNewDialog(),
            Some(GalleryAction::Settings) => self.openDialog(Dialog::Settings),
            Some(GalleryAction::SortChanged) => self.saveConfig(),
            Some(GalleryAction::Card(index, action)) => self.handleCard(ui.ctx(), index, action),
        }
    }

    fn handleCard(&mut self, ctx: &egui::Context, index: usize, action: CardAction) {
        let skill = self.skills[index].clone();
        self.selected = Some(skill.file.clone());
        match action {
            CardAction::Select => {}
            CardAction::Edit => match Editor::open(skill) {
                Ok(editor) => self.editor = Some(editor),
                Err(error) => self.notifyError(&error),
            },
            CardAction::OpenFolder => self.openFolder(&skill.folder),
            CardAction::CopyCommand => {
                ctx.copy_text(skill.command);
                self.notify(self.texts().commandCopied);
            }
            CardAction::Duplicate => {
                let name = self.freeName(&skill);
                self.openDialog(Dialog::Name { skill, name, change: NameChange::Duplicate });
            }
            CardAction::Rename => {
                let name = skill.shortName().to_owned();
                self.openDialog(Dialog::Name { skill, name, change: NameChange::Rename });
            }
            CardAction::Copy => self.openDialog(Dialog::Transfer { skill, level: 0, moving: false }),
            CardAction::Move => self.openDialog(Dialog::Transfer { skill, level: 0, moving: true }),
            CardAction::Toggle => self.toggle(&skill),
            CardAction::Delete => self.openDialog(Dialog::Delete { skill }),
            CardAction::ShowConflicts => {
                let others = self.conflicts[index]
                    .iter()
                    .map(|conflict| (self.skills[conflict.other].clone(), *conflict))
                    .collect();
                self.openDialog(Dialog::Conflicts { skill, others });
            }
        }
    }

    fn openFolder(&mut self, folder: &Path) {
        if let Err(error) = (self.system.openFolder)(folder) {
            self.notifyError(&CoreError::io(folder, error));
        }
    }

    /// Primer nombre libre con la forma `nombre-2`, `nombre-3`...
    fn freeName(&self, skill: &Skill) -> String {
        let base: String = skill.shortName().chars().take(56).collect();
        (2..)
            .map(|number| format!("{base}-{number}"))
            .find(|name| !self.skills.iter().any(|other| other.shortName() == name))
            .unwrap_or_default()
    }

    fn toggle(&mut self, skill: &Skill) {
        let result = self.workspace.setEnabled(skill, !skill.enabled);
        self.refresh();
        match result {
            Ok(()) => {
                let texts = self.texts();
                let mut text = if skill.enabled { texts.nowDisabled } else { texts.nowEnabled }.to_owned();
                // Los ajustes personales también valen dentro de los proyectos.
                let shared = skill.origin == Origin::Personal
                    && self
                        .skills
                        .iter()
                        .any(|other| matches!(other.origin, Origin::Project(_)) && other.key == skill.key);
                if shared {
                    text = format!("{text}. {}", texts.sharedKey);
                }
                self.notify(text);
            }
            Err(error) => self.notifyError(&error),
        }
    }

    fn drawEditor(&mut self, ui: &mut Ui) {
        let context = CardContext {
            palette: theme::palette(self.config.theme),
            texts: textsFor(self.config.language),
            language: self.config.language,
            home: self.home.as_ref(),
        };
        let Some(editor) = &mut self.editor else { return };
        match editor.show(ui, &context) {
            None => {}
            Some(EditorAction::Save) => self.saveEditor(false),
            Some(EditorAction::OpenFolder) => {
                let folder = editor.skill.folder.clone();
                self.openFolder(&folder);
            }
            Some(EditorAction::Back) => {
                if editor.isDirty() {
                    self.openDialog(Dialog::Unsaved { leave: Leave::ToGallery });
                } else {
                    self.editor = None;
                    self.refresh();
                }
            }
        }
    }

    fn saveEditor(&mut self, force: bool) {
        let Some(editor) = &mut self.editor else { return };
        if editor.skill.isReadOnly() || (!editor.isDirty() && !force) {
            return;
        }
        let result = self.workspace.saveText(&editor.skill, &editor.loaded, &editor.textToSave(), force);
        match result {
            Ok(contents) => {
                editor.markSaved(contents);
                self.dialog = None;
                self.refresh();
                self.notify(self.texts().saved);
            }
            Err(CoreError::ChangedOnDisk) => self.openDialog(Dialog::ChangedOnDisk),
            Err(error) => self.notifyError(&error),
        }
    }

    fn drawDialog(&mut self, ctx: &egui::Context) {
        let Some(mut dialog) = self.dialog.take() else { return };
        let view = DialogView {
            context: CardContext {
                palette: theme::palette(self.config.theme),
                texts: textsFor(self.config.language),
                language: self.config.language,
                home: self.home.as_ref(),
            },
            config: &self.config,
            error: self.dialogError.as_deref(),
            dataDir: &self.workspace.dataDir,
        };
        let action = view.show(ctx, &mut dialog);
        self.dialog = Some(dialog);
        if let Some(action) = action {
            self.handleDialog(ctx, action);
        }
    }

    fn handleDialog(&mut self, ctx: &egui::Context, action: DialogAction) {
        let texts = self.texts();
        match action {
            DialogAction::Close => self.dialog = None,
            DialogAction::Create { name, description, level } => {
                let result = self.workspace.create(&level, &name, &newSkillText(&name, &description));
                let created = result.as_ref().ok().cloned();
                self.finish(result.map(|_| ()), texts.created);
                // Se abre directamente para escribir las instrucciones.
                if let Some(skill) = self.skills.iter().find(|skill| Some(&skill.file) == created.as_ref()) {
                    self.selected = created;
                    self.editor = Editor::open(skill.clone()).ok();
                }
            }
            DialogAction::ApplyName { skill, name, change: NameChange::Duplicate } => {
                self.finish(self.workspace.duplicate(&skill, &name), texts.duplicated);
            }
            DialogAction::ApplyName { skill, name, change: NameChange::Rename } => {
                self.finish(self.workspace.rename(&skill, &name, &self.skills), texts.renamed);
            }
            DialogAction::Transfer { skill, level, moving: true } => {
                self.finish(self.workspace.moveTo(&skill, &level, &self.skills), texts.moved);
            }
            DialogAction::Transfer { skill, level, moving: false } => {
                self.finish(self.workspace.copyTo(&skill, &level), texts.copied);
            }
            DialogAction::Delete { skill } => self.finish(self.workspace.delete(&skill), texts.deleted),
            DialogAction::Discard(leave) => {
                self.dialog = None;
                self.editor = None;
                self.refresh();
                if leave == Leave::Quit {
                    self.allowClose = true;
                    ctx.send_viewport_cmd(ViewportCommand::Close);
                }
            }
            DialogAction::ReplaceOnDisk => self.saveEditor(true),
            DialogAction::ReloadFromDisk => {
                if let Some(editor) = &mut self.editor {
                    match Editor::open(editor.skill.clone()) {
                        Ok(reopened) => {
                            *editor = reopened;
                            self.dialog = None;
                        }
                        Err(error) => self.dialogError = Some(errorText(self.config.language, &error)),
                    }
                }
            }
            DialogAction::SetLanguage(language) => {
                self.config.language = language;
                self.saveConfig();
            }
            DialogAction::SetTheme(choice) => {
                self.config.theme = choice;
                theme::apply(ctx, choice);
                self.saveConfig();
            }
            DialogAction::AddProject => self.addProject(),
            DialogAction::RemoveProject(project) => {
                self.config.projects.retain(|other| *other != project);
                self.saveConfig();
                self.refresh();
            }
            DialogAction::OpenBackups => {
                let folder = self.workspace.dataDir.join("backups");
                let _ = std::fs::create_dir_all(&folder);
                self.openFolder(&folder);
            }
        }
    }

    /// Cierra el diálogo si salió bien; si no, deja el error a la vista.
    fn finish(&mut self, result: CoreResult<()>, success: &str) {
        self.refresh();
        match result {
            Ok(()) => {
                self.dialog = None;
                self.notify(success);
            }
            Err(error @ CoreError::Partial(_)) => {
                self.dialog = None;
                self.notifyError(&error);
            }
            Err(error) => self.dialogError = Some(errorText(self.config.language, &error)),
        }
    }

    fn addProject(&mut self) {
        let texts = self.texts();
        self.dialogError = None;
        let Some(project) = (self.system.pickFolder)() else { return };
        if project.join(".claude") == self.workspace.claudeDir {
            self.dialogError = Some(texts.projectIsHome.to_owned());
        } else if self.config.projects.contains(&project) {
            self.dialogError = Some(texts.projectRepeated.to_owned());
        } else {
            self.config.projects.push(project);
            self.saveConfig();
            self.refresh();
        }
    }

    fn drawToast(&mut self, ctx: &egui::Context) {
        let Some(toast) = &self.toast else { return };
        let now = Instant::now();
        if now >= toast.until {
            self.toast = None;
            return;
        }
        ctx.request_repaint_after(toast.until - now);
        let palette = theme::palette(self.config.theme);
        let textColor = if toast.isError { Color32::from_rgb(0xFF, 0xB9, 0xBD) } else { Color32::WHITE };
        egui::Area::new(Id::unique("toast"))
            .anchor(Align2::CENTER_BOTTOM, [0.0, -22.0])
            .order(egui::Order::Tooltip)
            .interactable(false)
            .show(ctx, |ui| {
                Frame::new()
                    .fill(Color32::from_rgb(0x22, 0x10, 0x29))
                    .stroke(egui::Stroke::new(1.0, palette.outline))
                    .corner_radius(12)
                    .inner_margin(Margin::symmetric(18, 11))
                    .show(ui, |ui| {
                        ui.set_max_width(560.0);
                        ui.label(RichText::new(&toast.text).color(textColor));
                    });
            });
    }
}

fn loadLogo(ctx: &egui::Context) -> egui::TextureHandle {
    let image = image::load_from_memory(LOGO).expect("el logo incluido es un PNG válido").to_rgba8();
    let size = [image.width() as usize, image.height() as usize];
    let pixels = egui::ColorImage::from_rgba_unmultiplied(size, image.as_raw());
    ctx.load_texture("logo", pixels, egui::TextureOptions::LINEAR)
}

impl eframe::App for SkillDeckApp {
    fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
        self.draw(ui);
    }
}
