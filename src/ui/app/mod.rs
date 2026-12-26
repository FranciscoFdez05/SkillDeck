//! Estado de la aplicación y ciclo de dibujo. Las acciones de cada pantalla
//! están en los submódulos.

use std::path::PathBuf;

use eframe::egui::{self, CentralPanel, Frame, Key, Margin, Modifiers, Ui, ViewportCommand};

use super::context::ViewContext;
use super::dialogs::{Dialog, Leave};
use super::i18n::{Texts, textsFor};
use super::theme;
use super::views::editor::Editor;
use super::views::gallery::Filters;
use crate::core::claude::discovery::{Locations, scan};
use crate::core::skill::Skill;
use crate::core::skill::precedence::{Conflict, findConflicts};
use crate::core::skill::templates::Template;
use crate::core::storage::config::Config;
use crate::core::workspace::Workspace;

mod dialog_actions;
mod editor_actions;
mod gallery_actions;
mod system;
mod toast;

pub use system::System;
use toast::Toast;

const LOGO: &[u8] = include_bytes!("../../../assets/logo-128.png");

pub struct Paths {
    pub claudeDir: PathBuf,
    pub dataDir: PathBuf,
    /// Solo para mostrar `~` en las rutas.
    pub home: Option<PathBuf>,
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
        let frame = Frame::new().fill(palette.background).inner_margin(Margin {
            left: 24,
            right: 12,
            top: 18,
            bottom: 12,
        });
        CentralPanel::default()
            .frame(frame)
            .show(ui, |ui| if self.editor.is_some() { self.drawEditor(ui) } else { self.drawGallery(ui) });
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
        let (name, description) = (String::new(), String::new());
        self.openDialog(Dialog::New { name, description, level: 0, template: Template::Blank });
    }
}

/// Función suelta para no tomar prestada la aplicación entera al dibujar.
fn viewContext<'a>(config: &Config, home: Option<&'a PathBuf>) -> ViewContext<'a> {
    ViewContext {
        palette: theme::palette(config.theme),
        texts: textsFor(config.language),
        language: config.language,
        home,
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
